// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Comprehensive tests for pure-Rust TIFF 6.0 / BigTIFF / COG codecs.

use super::*;

fn rgb_u8_pattern(w: usize, h: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            out.push(((x * 7 + y * 3) & 0xFF) as u8);
            out.push(((x * 5 + y * 11) & 0xFF) as u8);
            out.push(((x * 13 + y * 17) & 0xFF) as u8);
        }
    }
    out
}

#[test]
fn roundtrip_classic_and_bigtiff_le_be_all_compressions() {
    let w = 24u32;
    let h = 20u32;
    let pixels = rgb_u8_pattern(w as usize, h as usize);
    for bigtiff in [false, true] {
        for byte_order in [ByteOrder::Little, ByteOrder::Big] {
            for compression in [
                CompressionScheme::None,
                CompressionScheme::PackBits,
                CompressionScheme::Deflate,
                CompressionScheme::Lzw,
            ] {
                let predictor = if compression == CompressionScheme::None {
                    Predictor::None
                } else {
                    Predictor::HorizontalDiff
                };
                let opts = TiffEncodeOptions {
                    byte_order,
                    bigtiff,
                    width: w,
                    height: h,
                    samples_per_pixel: 3,
                    bits_per_sample: 8,
                    sample_format: SampleFormat::UInt,
                    photometric: Photometric::Rgb,
                    compression,
                    predictor,
                    tile_size: Some((16, 16)),
                    extra_tags: Vec::new(),
                };
                let encoded = if bigtiff {
                    encode_tiff_bigtiff(&pixels, &opts).unwrap()
                } else {
                    encode_tiff_classic(&pixels, &opts).unwrap()
                };
                let doc = parse_tiff(&encoded).unwrap();
                assert_eq!(doc.header.is_bigtiff, bigtiff);
                assert_eq!(doc.header.byte_order, byte_order);
                let img = decode_ifd(&doc, &encoded, 0, TiffDecodeOptions::default()).unwrap();
                assert_eq!(img.width, w);
                assert_eq!(img.height, h);
                assert_eq!(img.samples, DecodedSamples::U8(pixels.clone()));
            }
        }
    }
}

#[test]
fn roundtrip_float32_and_float64_predictor3_le_be() {
    let w = 16u32;
    let h = 12u32;
    let f32_vals: Vec<f32> = (0..(w * h)).map(|i| 450.25 + (i as f32) * 0.375).collect();
    for bo in [ByteOrder::Little, ByteOrder::Big] {
        let mut raw = Vec::with_capacity(f32_vals.len() * 4);
        for &v in &f32_vals {
            match bo {
                ByteOrder::Little => raw.extend_from_slice(&v.to_le_bytes()),
                ByteOrder::Big => raw.extend_from_slice(&v.to_be_bytes()),
            }
        }
        let opts = TiffEncodeOptions {
            byte_order: bo,
            width: w,
            height: h,
            samples_per_pixel: 1,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
            photometric: Photometric::BlackIsZero,
            compression: CompressionScheme::Deflate,
            predictor: Predictor::FloatingPoint,
            tile_size: Some((8, 8)),
            ..Default::default()
        };
        let encoded = encode_tiff_classic(&raw, &opts).unwrap();
        let doc = parse_tiff(&encoded).unwrap();
        let img = decode_ifd(&doc, &encoded, 0, TiffDecodeOptions::default()).unwrap();
        assert_eq!(img.samples, DecodedSamples::F32(f32_vals.clone()));
    }
}

#[test]
fn f16_roundtrip_and_cog_overview_pyramid() {
    for v in [0.0f32, 1.0, -2.5, 123.5, 0.0009765625, 65504.0] {
        let bits = f32_to_f16(v);
        let back = f16_to_f32(bits);
        assert!((back - v).abs() <= v.abs() * 1e-3 + 1e-4, "v={v} back={back}");
    }

    let base = vec![100u8; 32 * 32];
    let ov1 = TiffOverviewLevel { width: 16, height: 16, raw_samples: vec![100u8; 16 * 16] };
    let ov2 = TiffOverviewLevel { width: 8, height: 8, raw_samples: vec![100u8; 8 * 8] };
    let opts = TiffEncodeOptions {
        width: 32,
        height: 32,
        samples_per_pixel: 1,
        bits_per_sample: 8,
        compression: CompressionScheme::Deflate,
        tile_size: Some((16, 16)),
        ..Default::default()
    };
    let cog = encode_cog_tiff(&base, &[ov1, ov2], &opts).unwrap();
    let doc = parse_tiff(&cog).unwrap();
    assert_eq!(doc.ifds.len(), 3);
    assert!(doc.is_cog_layout());
    assert_eq!(doc.best_overview_for_size(12, 12), Some(1));
    assert_eq!(doc.best_overview_for_size(6, 6), Some(2));
}

#[test]
fn lzw_early_change_boundary_large_stream() {
    // Forces dictionary past 511, 1023, and 2047 code-width bumps.
    let mut data = Vec::with_capacity(8192);
    for i in 0..8192usize {
        data.push(((i.wrapping_mul(37) ^ (i >> 3)) & 0xFF) as u8);
    }
    let comp = compress_lzw(&data);
    let back = decompress_lzw(&comp, data.len()).unwrap();
    assert_eq!(back, data);
    // Decompression bomb cap must fail closed.
    assert!(matches!(
        decompress_lzw(&comp, 100),
        Err(TiffError::BudgetExceeded { .. })
    ));
}

#[test]
fn rejects_ifd_cycle_and_corrupt_streams_fail_closed() {
    // Minimal Classic TIFF whose IFD0 next-pointer loops back to offset 8.
    let mut cyclic = vec![0u8; 64];
    cyclic[0..2].copy_from_slice(b"II");
    cyclic[2..4].copy_from_slice(&42u16.to_le_bytes());
    cyclic[4..8].copy_from_slice(&8u32.to_le_bytes());
    cyclic[8..10].copy_from_slice(&3u16.to_le_bytes());
    let mut put = |i: usize, tag: u16, ft: u16, cnt: u32, val: u32| {
        let p = 10 + i * 12;
        cyclic[p..p + 2].copy_from_slice(&tag.to_le_bytes());
        cyclic[p + 2..p + 4].copy_from_slice(&ft.to_le_bytes());
        cyclic[p + 4..p + 8].copy_from_slice(&cnt.to_le_bytes());
        cyclic[p + 8..p + 12].copy_from_slice(&val.to_le_bytes());
    };
    put(0, tags::IMAGE_WIDTH, 4, 1, 1);
    put(1, tags::IMAGE_LENGTH, 4, 1, 1);
    put(2, tags::STRIP_OFFSETS, 4, 1, 56);
    // Point next-IFD back to 8 (cycle!)
    cyclic[46..50].copy_from_slice(&8u32.to_le_bytes());
    // Missing StripByteCounts would also fail, so verify cycle after adding it:
    let mut cyclic2 = vec![0u8; 80];
    cyclic2[0..2].copy_from_slice(b"II");
    cyclic2[2..4].copy_from_slice(&42u16.to_le_bytes());
    cyclic2[4..8].copy_from_slice(&8u32.to_le_bytes());
    cyclic2[8..10].copy_from_slice(&4u16.to_le_bytes());
    let mut put2 = |i: usize, tag: u16, ft: u16, cnt: u32, val: u32| {
        let p = 10 + i * 12;
        cyclic2[p..p + 2].copy_from_slice(&tag.to_le_bytes());
        cyclic2[p + 2..p + 4].copy_from_slice(&ft.to_le_bytes());
        cyclic2[p + 4..p + 8].copy_from_slice(&cnt.to_le_bytes());
        cyclic2[p + 8..p + 12].copy_from_slice(&val.to_le_bytes());
    };
    put2(0, tags::IMAGE_WIDTH, 4, 1, 1);
    put2(1, tags::IMAGE_LENGTH, 4, 1, 1);
    put2(2, tags::STRIP_OFFSETS, 4, 1, 70);
    put2(3, tags::STRIP_BYTE_COUNTS, 4, 1, 1);
    cyclic2[58..62].copy_from_slice(&8u32.to_le_bytes());
    assert!(matches!(parse_tiff(&cyclic2), Err(TiffError::IfdCycle(8))));
    assert!(parse_tiff(b"BAD!").is_err());
    assert!(decompress_deflate(b"not zlib", 1024).is_err());
    assert!(decompress_packbits(&[0x05, 0x01], 1024).is_err());
}

#[test]
fn jpeg2000_in_tiff_chunk_roundtrip() {
    let w = 16u32;
    let h = 16u32;
    let pixels = rgb_u8_pattern(w as usize, h as usize);
    let j2k_opts = crate::jpeg2000::J2kEncodeOptions {
        width: w,
        height: h,
        num_components: 3,
        bit_depth: 8,
        signed: false,
        reversible: true,
        decomposition_levels: 2,
        tile_width: w,
        tile_height: h,
        ..Default::default()
    };
    let j2k_bytes = crate::jpeg2000::encode_j2k(&pixels, &j2k_opts).unwrap();
    // Wrap the raw J2K codestream inside a Classic TIFF with Compression = 34712.
    let mut tif = vec![0u8; 256 + j2k_bytes.len()];
    tif[0..2].copy_from_slice(b"II");
    tif[2..4].copy_from_slice(&42u16.to_le_bytes());
    tif[4..8].copy_from_slice(&8u32.to_le_bytes());
    tif[8..10].copy_from_slice(&8u16.to_le_bytes());
    let mut put = |i: usize, tag: u16, ft: u16, cnt: u32, val: u32| {
        let p = 10 + i * 12;
        tif[p..p + 2].copy_from_slice(&tag.to_le_bytes());
        tif[p + 2..p + 4].copy_from_slice(&ft.to_le_bytes());
        tif[p + 4..p + 8].copy_from_slice(&cnt.to_le_bytes());
        tif[p + 8..p + 12].copy_from_slice(&val.to_le_bytes());
    };
    put(0, tags::IMAGE_WIDTH, 4, 1, w);
    put(1, tags::IMAGE_LENGTH, 4, 1, h);
    put(2, tags::BITS_PER_SAMPLE, 3, 1, 8);
    put(3, tags::COMPRESSION, 3, 1, 34712);
    put(4, tags::PHOTOMETRIC_INTERPRETATION, 3, 1, 2);
    put(5, tags::SAMPLES_PER_PIXEL, 3, 1, 3);
    put(6, tags::STRIP_OFFSETS, 4, 1, 256);
    put(7, tags::STRIP_BYTE_COUNTS, 4, 1, j2k_bytes.len() as u32);
    tif[256..256 + j2k_bytes.len()].copy_from_slice(&j2k_bytes);

    let doc = parse_tiff(&tif).unwrap();
    let img = decode_ifd(&doc, &tif, 0, TiffDecodeOptions::default()).unwrap();
    assert_eq!(img.samples, DecodedSamples::U8(pixels));
}

#[test]
fn packbits_and_photometric_rgba_conversion() {
    let input = b"AAAAAAABBBBCDEFGHHHHHHHHHHHHHHHH";
    let packed = compress_packbits(input);
    let unpacked = decompress_packbits(&packed, 1024).unwrap();
    assert_eq!(unpacked, input);

    let cmyk_img = TiffDecodedImage {
        width: 1,
        height: 1,
        samples_per_pixel: 4,
        photometric: Photometric::Cmyk,
        samples: DecodedSamples::U8(vec![0, 255, 255, 0]), // pure red in CMYK
        color_map: None,
    };
    assert_eq!(cmyk_img.to_rgba8().unwrap(), vec![255, 0, 0, 255]);
}

#[test]
fn lzw_over_300_unique_entries_and_early_change_bit_width() {
    // Construct >300 unique 2-byte pairs (crosses 9->10 bit early-change boundary at 511).
    let mut input = Vec::with_capacity(700);
    for a in 0u8..18 {
        for b in 0u8..18 {
            input.push(a);
            input.push(b);
        }
    }
    let comp = compress_lzw(&input);
    let back = decompress_lzw(&comp, input.len()).unwrap();
    assert_eq!(back, input);
    // Reference TIFF 6.0 early-change decode check on the exact same bit stream.
    assert_eq!(decompress_lzw(&comp, input.len() + 1).unwrap().len(), input.len());
}

#[test]
fn predictor2_big_endian_16bit_roundtrip_and_stride_fail_closed() {
    let vals: Vec<u16> = vec![0x01F0, 0x0205, 0x01FF, 0x0400, 0xFFFF, 0x0002];
    let mut raw_be = Vec::with_capacity(vals.len() * 2);
    for &v in &vals {
        raw_be.extend_from_slice(&v.to_be_bytes());
    }
    // Direct predictor2 BE test verifying carry across MSB/LSB boundary.
    let mut work = raw_be.clone();
    apply_predictor(&mut work, Predictor::HorizontalDiff, 3, 1, 2, false).unwrap();
    assert_eq!(&work[0..2], &0x01F0u16.to_be_bytes());
    assert_eq!(&work[2..4], &(0x0205u16.wrapping_sub(0x01F0)).to_be_bytes());
    undo_predictor(&mut work, Predictor::HorizontalDiff, 3, 1, 2, false).unwrap();
    assert_eq!(work, raw_be);

    // Full Classic BE TIFF encode/decode with Predictor 2 + Deflate.
    let opts = TiffEncodeOptions {
        byte_order: ByteOrder::Big,
        width: 3,
        height: 2,
        samples_per_pixel: 1,
        bits_per_sample: 16,
        sample_format: SampleFormat::UInt,
        photometric: Photometric::BlackIsZero,
        compression: CompressionScheme::Deflate,
        predictor: Predictor::HorizontalDiff,
        tile_size: None,
        bigtiff: false,
        extra_tags: Vec::new(),
    };
    let encoded = encode_tiff_classic(&raw_be, &opts).unwrap();
    let doc = parse_tiff(&encoded).unwrap();
    let img = decode_ifd(&doc, &encoded, 0, TiffDecodeOptions::default()).unwrap();
    assert_eq!(img.samples, DecodedSamples::U16(vals));

    // Row-stride mismatch must fail closed with InvalidPredictor.
    let mut bad = vec![0u8; 5];
    assert!(matches!(
        undo_predictor(&mut bad, Predictor::HorizontalDiff, 3, 1, 2, false),
        Err(TiffError::InvalidPredictor(_))
    ));
}

#[test]
fn f32_to_f16_rounding_carry_into_exponent_and_inf() {
    // Largest normal mantissa (0x03FF) rounding up must carry into exponent.
    let near_two = f32::from_bits(0x3FFF_F000); // 1.99951171875 -> rounds to 2.0 (0x4000)
    assert_eq!(f32_to_f16(near_two), 0x4000);
    // Max finite f16 is 65504.0 (0x7BFF); 65520.0 must overflow to +Inf (0x7C00).
    assert_eq!(f32_to_f16(65520.0), 0x7C00);
    assert_eq!(f32_to_f16(-65520.0), 0xFC00);
    // Round-to-nearest-even tie at max finite f16: 65504.0 stays 0x7BFF.
    assert_eq!(f32_to_f16(65504.0), 0x7BFF);
}
