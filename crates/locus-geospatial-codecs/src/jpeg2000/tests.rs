// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Exhaustive unit tests for pure-Rust JPEG 2000 (`.jp2`/`.j2k`/`GeoJP2`/`GMLJP2`).

use super::*;
use crate::jpeg2000::ebcot_t1::{decode_codeblock, encode_codeblock, SubbandKind};
use crate::jpeg2000::ebcot_t2::{decode_packet, encode_packet, PacketBlockEntry};
use crate::jpeg2000::mq_coder::{MqContext, MqDecoder, MqEncoder};

#[test]
fn mq_coder_roundtrip_biased_and_alternating() {
    let patterns: Vec<Vec<u8>> = vec![
        vec![0; 256],
        vec![1; 256],
        (0..512).map(|i| ((i * 7 + (i >> 2)) & 1) as u8).collect(),
        (0..300).map(|i| if i % 9 == 0 { 1 } else { 0 }).collect(),
    ];
    for bits in patterns {
        let mut enc = MqEncoder::new();
        let mut ctx_e = MqContext::new(0, 0);
        for &b in &bits {
            enc.encode(&mut ctx_e, b);
        }
        let bytes = enc.flush();

        let mut dec = MqDecoder::new(&bytes);
        let mut ctx_d = MqContext::new(0, 0);
        let out: Vec<u8> = (0..bits.len()).map(|_| dec.decode(&mut ctx_d)).collect();
        assert_eq!(out, bits);
    }
}

#[test]
fn dwt_53_bit_exact_and_97_psnr() {
    for (w, h) in [(1usize, 1usize), (1, 17), (19, 1), (15, 13), (32, 32), (37, 29)] {
        let orig: Vec<i32> = (0..w * h).map(|i| ((i * 53) as i32 % 1000) - 500).collect();
        let mut work = orig.clone();
        dwt2d_53_forward(&mut work, w, h, 3);
        dwt2d_53_inverse(&mut work, w, h, 3);
        assert_eq!(work, orig, "5/3 mismatch for {w}x{h}");
    }

    let w = 32usize;
    let h = 32usize;
    let orig_f: Vec<f64> = (0..w * h)
        .map(|i| 128.0 + 60.0 * ((i % w) as f64 * 0.2).sin() * ((i / w) as f64 * 0.2).cos())
        .collect();
    let mut work = orig_f.clone();
    dwt2d_97_forward(&mut work, w, h, 3);
    let q = quantize_97(&work, 0.5);
    let mut dq = dequantize_97(&q, 0.5);
    dwt2d_97_inverse(&mut dq, w, h, 3);
    let mse: f64 = orig_f.iter().zip(&dq).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / (w * h) as f64;
    let psnr = 10.0 * (255.0 * 255.0 / mse.max(1e-9)).log10();
    assert!(psnr > 40.0, "expected high 9/7 PSNR, got {psnr:.2} dB");
}

#[test]
fn ebcot_t1_and_t2_roundtrip() {
    let w = 32usize;
    let h = 32usize;
    let coeffs: Vec<i32> = (0..w * h)
        .map(|i| if i % 5 == 0 { ((i * 19) as i32 % 255) - 127 } else { 0 })
        .collect();
    let enc = encode_codeblock(&coeffs, w, h, SubbandKind::Hh, 16);
    let dec = decode_codeblock(&enc.bytes, w, h, SubbandKind::Hh, 16, enc.zero_bitplanes, enc.num_passes).unwrap();
    assert_eq!(dec, coeffs);

    let pkt_in = vec![
        PacketBlockEntry { num_passes: enc.num_passes, zero_bitplanes: enc.zero_bitplanes, data: enc.bytes.clone() },
        PacketBlockEntry { num_passes: 0, zero_bitplanes: 0, data: Vec::new() },
    ];
    let raw_pkt = encode_packet(&pkt_in, 2, 1);
    let (pkt_out, consumed) = decode_packet(&raw_pkt, 2, 1, 2).unwrap();
    assert_eq!(consumed, raw_pkt.len());
    assert_eq!(pkt_out[0].data, enc.bytes);
    assert_eq!(pkt_out[1].num_passes, 0);
}

#[test]
fn roundtrip_lossless_rgb_multitile_all_progression_orders() {
    let w = 40u32;
    let h = 36u32;
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            rgb.push(((x * 6 + y * 2) & 0xFF) as u8);
            rgb.push(((x * 3 + y * 7) & 0xFF) as u8);
            rgb.push(((x * 5 + y * 5 + 30) & 0xFF) as u8);
        }
    }
    for order in [
        ProgressionOrder::Lrcp,
        ProgressionOrder::Rlcp,
        ProgressionOrder::Rpcl,
        ProgressionOrder::Pcrl,
        ProgressionOrder::Cprl,
    ] {
        let opts = J2kEncodeOptions {
            width: w,
            height: h,
            num_components: 3,
            bit_depth: 8,
            signed: false,
            reversible: true,
            decomposition_levels: 2,
            tile_width: 24,
            tile_height: 20,
            progression_order: order,
            use_mct: true,
            ..Default::default()
        };
        let j2k = encode_j2k(&rgb, &opts).unwrap();
        let img = decode_j2k(&j2k, J2kDecodeOptions::default()).unwrap();
        assert_eq!(img.to_interleaved_u8(), rgb, "mismatch for order {order:?}");

        // Progressive overview decode (`decode_max_res_level = Some(0)`).
        let thumb = decode_j2k(
            &j2k,
            J2kDecodeOptions { decode_max_res_level: Some(0), ..Default::default() },
        )
        .unwrap();
        assert!(thumb.width < w && thumb.height < h);
    }
}

#[test]
fn roundtrip_lossless_16bit_signed_dem_and_lossy_97_psnr() {
    let w = 32u32;
    let h = 32u32;
    let mut dem_bytes = Vec::with_capacity((w * h * 2) as usize);
    let mut dem_i16 = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let elev = 450 + ((x as i16 - 16) * 8) + ((y as i16) * 5) - if x < 5 { 600 } else { 0 };
            dem_i16.push(elev);
            dem_bytes.extend_from_slice(&elev.to_le_bytes());
        }
    }
    let opts = J2kEncodeOptions {
        width: w,
        height: h,
        num_components: 1,
        bit_depth: 16,
        signed: true,
        reversible: true,
        decomposition_levels: 2,
        tile_width: 32,
        tile_height: 32,
        use_mct: false,
        ..Default::default()
    };
    let jp2 = encode_jp2(&dem_bytes, &opts).unwrap();
    let decoded = decode_jp2(&jp2, J2kDecodeOptions::default()).unwrap();
    let got: Vec<i16> = decoded.components[0].samples.iter().map(|&v| v as i16).collect();
    assert_eq!(got, dem_i16);

    // Lossy 9/7 RGB PSNR verification.
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            let base = (128.0 + 70.0 * (x as f64 * 0.25).sin() * (y as f64 * 0.25).cos()) as u8;
            rgb.push(base);
            rgb.push(base.saturating_add(15));
            rgb.push(base.saturating_sub(15));
        }
    }
    let lossy_opts = J2kEncodeOptions {
        width: w,
        height: h,
        num_components: 3,
        bit_depth: 8,
        reversible: false,
        decomposition_levels: 2,
        tile_width: w,
        tile_height: h,
        quantization_step: 1.0,
        ..Default::default()
    };
    let lossy = encode_j2k(&rgb, &lossy_opts).unwrap();
    let rec = decode_j2k(&lossy, J2kDecodeOptions::default()).unwrap().to_interleaved_u8();
    let mse: f64 = rgb.iter().zip(&rec).map(|(&a, &b)| (f64::from(a) - f64::from(b)).powi(2)).sum::<f64>() / rgb.len() as f64;
    let psnr = 10.0 * (255.0 * 255.0 / mse.max(1e-9)).log10();
    assert!(psnr > 32.0, "expected lossy 9/7 PSNR > 32 dB, got {psnr:.2}");
}

#[test]
fn geojp2_and_gmljp2_metadata_roundtrip() {
    let w = 16u32;
    let h = 16u32;
    let gray = vec![120u8; (w * h) as usize];
    let dummy_geotiff = b"II\x2a\x00\x08\x00\x00\x00GEOJP2_TEST".to_vec();
    let gml_xml = r#"<gml:FeatureCollection xmlns:gml="http://www.opengis.net/gml">
      <gml:boundedBy>
        <gml:Envelope srsName="urn:ogc:def:crs:EPSG::7855">
          <gml:lowerCorner>670000.0 6080000.0</gml:lowerCorner>
          <gml:upperCorner>670160.0 6080160.0</gml:upperCorner>
        </gml:Envelope>
      </gml:boundedBy>
      <gml:RectifiedGrid srsName="http://www.opengis.net/def/crs/EPSG/0/7855">
        <gml:origin><gml:Point><gml:pos>670000.0 6080160.0</gml:pos></gml:Point></gml:origin>
        <gml:offsetVector>10.0 0.0</gml:offsetVector>
        <gml:offsetVector>0.0 -10.0</gml:offsetVector>
      </gml:RectifiedGrid>
    </gml:FeatureCollection>"#;

    let opts = J2kEncodeOptions {
        width: w,
        height: h,
        num_components: 1,
        bit_depth: 8,
        reversible: true,
        tile_width: w,
        tile_height: h,
        ..Default::default()
    };
    let jp2 = encode_jp2_with_geojp2(&gray, &opts, Some(&dummy_geotiff), Some(gml_xml)).unwrap();
    let img = decode_jp2(&jp2, J2kDecodeOptions::default()).unwrap();
    assert_eq!(img.geojp2_geotiff.as_deref(), Some(dummy_geotiff.as_slice()));
    let gml = img.gmljp2.as_ref().expect("gmljp2 parsed");
    assert_eq!(gml.epsg_code, Some(7855));
    assert_eq!(gml.lower_corner, Some([670000.0, 6080000.0]));
    assert_eq!(gml.upper_corner, Some([670160.0, 6080160.0]));
    assert_eq!(gml.origin, Some([670000.0, 6080160.0]));
    assert_eq!(gml.offset_vectors, vec![[10.0, 0.0], [0.0, -10.0]]);
    assert_eq!(img.to_interleaved_u8(), gray);

    // Fail-closed invalid signatures.
    assert!(decode_jp2(b"NOTJP2", J2kDecodeOptions::default()).is_err());
    assert!(decode_j2k(b"\x00\x00\x00\x00", J2kDecodeOptions::default()).is_err());
}

#[test]
fn ebcot_t2_lblock_large_block_and_budget_cap() {
    let big = vec![0x5Au8; 70_000];
    let pkt_in = vec![
        PacketBlockEntry { num_passes: 5, zero_bitplanes: 2, data: big.clone() },
        PacketBlockEntry { num_passes: 1, zero_bitplanes: 0, data: vec![0x11, 0x22] },
    ];
    let raw = encode_packet(&pkt_in, 2, 1);
    let (pkt_out, consumed) = decode_packet(&raw, 2, 1, 2).unwrap();
    assert_eq!(consumed, raw.len());
    assert_eq!(pkt_out[0].num_passes, 5);
    assert_eq!(pkt_out[0].zero_bitplanes, 2);
    assert_eq!(pkt_out[0].data, big);
    assert_eq!(pkt_out[1].data, vec![0x11, 0x22]);

    // Allocation cap must fail closed before TagTree allocation.
    assert!(matches!(
        decode_packet(&[0x00], 1024, 1024, 1),
        Err(J2kError::BudgetExceeded { .. })
    ));
    assert!(decode_packet(&[0x00], 2, 1, 3).is_err());
}

#[test]
fn j2k_rejects_invalid_origin_cb_area_and_oob_tile_index() {
    let opts = J2kEncodeOptions {
        width: 16, height: 16, num_components: 1, bit_depth: 8, reversible: true,
        decomposition_levels: 1, tile_width: 16, tile_height: 16, ..Default::default()
    };
    let valid = encode_j2k(&vec![42u8; 256], &opts).unwrap();

    // SIZ starts at offset 4 (marker 2 + Lsiz 2). XTOsiz is at seg offset 26 (file offset 32).
    let mut bad_xto = valid.clone();
    bad_xto[32..36].copy_from_slice(&16u32.to_be_bytes());
    assert!(parse_j2k_header(&bad_xto).is_err());

    // COD marker (0xFF52): locate and set cbw_exp=5 (128), cbh_exp=4 (64) -> area 8192 > 4096.
    let mut bad_cb = valid.clone();
    let cod_pos = bad_cb.windows(2).position(|w| w == [0xFF, 0x52]).unwrap();
    bad_cb[cod_pos + 4 + 6] = 5;
    bad_cb[cod_pos + 4 + 7] = 4;
    assert!(parse_j2k_header(&bad_cb).is_err());
    assert!(decode_codeblock(&[0x01], 128, 64, SubbandKind::Ll, 8, 0, 1).is_err());

    // SOT marker (0xFF90): set tile_index (Isot) = 5 >= 1*1.
    let mut bad_tile = valid.clone();
    let sot_pos = bad_tile.windows(2).position(|w| w == [0xFF, 0x90]).unwrap();
    bad_tile[sot_pos + 4..sot_pos + 6].copy_from_slice(&5u16.to_be_bytes());
    assert!(decode_j2k(&bad_tile, J2kDecodeOptions::default()).is_err());
}

#[test]
fn j2k_qcd_style1_derived_and_truncated_style2_rejected() {
    let opts = J2kEncodeOptions {
        width: 16, height: 16, num_components: 1, bit_depth: 8, reversible: false,
        decomposition_levels: 2, tile_width: 16, tile_height: 16, quantization_step: 1.0,
        ..Default::default()
    };
    let lossy = encode_j2k(&vec![100u8; 256], &opts).unwrap();
    let hdr = parse_j2k_header(&lossy).unwrap();
    assert_eq!(hdr.quant_style, 2);
    assert_eq!(hdr.quant_step_table.len(), 7); // 1 LL + 2 * 3 detail subbands

    // Patch QCD into style 1 (scalar derived) with Lqcd=5 and exp=2, mant=0 (step=0.25 at LL).
    let qcd_pos = lossy.windows(2).position(|w| w == [0xFF, 0x5C]).unwrap();
    let old_len = u16::from_be_bytes([lossy[qcd_pos + 2], lossy[qcd_pos + 3]]) as usize;
    let mut style1 = Vec::new();
    style1.extend_from_slice(&lossy[..qcd_pos + 2]);
    style1.extend_from_slice(&5u16.to_be_bytes());
    style1.push((2u8 << 5) | 1);
    style1.extend_from_slice(&(2u16 << 11).to_be_bytes());
    style1.extend_from_slice(&lossy[qcd_pos + 2 + old_len..]);
    let hdr1 = parse_j2k_header(&style1).unwrap();
    assert_eq!(hdr1.quant_style, 1);
    assert_eq!(hdr1.quant_step_table.len(), 7);
    assert!((hdr1.quant_step_table[0] - 0.25).abs() < 1e-12);
    assert!((hdr1.quant_step_table[4] - 0.5).abs() < 1e-12);

    // Style 2 with only 1 SPqcd entry must be rejected as truncated.
    let mut bad_style2 = style1;
    bad_style2[qcd_pos + 4] = (2u8 << 5) | 2;
    assert!(parse_j2k_header(&bad_style2).is_err());
}

#[test]
fn dwt_53_extreme_i32_and_97_unit_dc_gain() {
    let extreme = vec![i32::MAX, i32::MIN, i32::MAX - 1, i32::MIN + 1, 0, i32::MAX, i32::MIN, 42];
    let mut work = extreme.clone();
    dwt2d_53_forward(&mut work, 4, 2, 2);
    dwt2d_53_inverse(&mut work, 4, 2, 2);
    assert_eq!(work, extreme);

    let dc = vec![100.0f64; 16 * 16];
    let mut fwd = dc.clone();
    dwt2d_97_forward(&mut fwd, 16, 16, 2);
    // Unit DC gain: LL subband stays 100.0, detail subbands stay 0.0.
    assert!((fwd[0] - 100.0).abs() < 1e-9);
    assert!(fwd[15].abs() < 1e-9);
    dwt2d_97_inverse(&mut fwd, 16, 16, 2);
    assert!(fwd.iter().zip(&dc).all(|(a, b)| (a - b).abs() < 1e-9));
}

#[test]
fn ebcot_t2_multilayer_lblock_persistence_and_cumulative_decode() {
    use crate::jpeg2000::codestream::{MARKER_COD, MARKER_EOC, MARKER_QCD, MARKER_SIZ, MARKER_SOC, MARKER_SOD, MARKER_SOT};
    use crate::jpeg2000::ebcot_t2::{decode_packet_layer, encode_packet_layer, PacketLayerState};

    // 1. Direct PacketLayerState persistence across 2 layers: block 0 bumps Lblock > 3 in layer 0
    //    and layer 1 must reuse that persisted Lblock; block 1 first enters in layer 1.
    let big0 = vec![0xA5u8; 512]; // forces Lblock > 3 with num_passes=1 (needs 10 bits)
    let cont0 = vec![0x3Cu8; 64];
    let first1 = vec![0x7Eu8; 16];
    let mut enc_st = PacketLayerState::try_new(2, 1, 2).unwrap();
    let pkt0 = encode_packet_layer(
        &[
            PacketBlockEntry { num_passes: 1, zero_bitplanes: 1, data: big0.clone() },
            PacketBlockEntry { num_passes: 0, zero_bitplanes: 0, data: Vec::new() },
        ],
        0,
        &mut enc_st,
    );
    let lb_after_l0 = enc_st.lblock(0);
    assert!(lb_after_l0 > 3, "expected Lblock increment after 512B block, got {lb_after_l0}");
    let pkt1 = encode_packet_layer(
        &[
            PacketBlockEntry { num_passes: 2, zero_bitplanes: 1, data: cont0.clone() },
            PacketBlockEntry { num_passes: 1, zero_bitplanes: 2, data: first1.clone() },
        ],
        1,
        &mut enc_st,
    );

    let mut dec_st = PacketLayerState::try_new(2, 1, 2).unwrap();
    let (d0, c0) = decode_packet_layer(&pkt0, 0, 2, &mut dec_st).unwrap();
    assert_eq!(c0, pkt0.len());
    assert_eq!(dec_st.lblock(0), lb_after_l0);
    assert_eq!(d0[0].data, big0);
    assert_eq!(d0[1].num_passes, 0);
    let (d1, c1) = decode_packet_layer(&pkt1, 1, 2, &mut dec_st).unwrap();
    assert_eq!(c1, pkt1.len());
    assert_eq!(d1[0].data, cont0);
    assert_eq!(d1[0].zero_bitplanes, 1);
    assert_eq!(d1[1].data, first1);
    assert_eq!(d1[1].zero_bitplanes, 2);

    // 2. End-to-end 2-layer J2K codestream decode verifying cumulative T1 pass assembly.
    let (w, h) = (8usize, 8usize);
    let coeffs: Vec<i32> = (0..w * h).map(|i| ((i as i32) * 3) - 90).collect();
    let enc = encode_codeblock(&coeffs, w, h, SubbandKind::Ll, 14);
    assert!(enc.num_passes >= 2 && enc.bytes.len() >= 2);
    let split = enc.bytes.len() / 2;
    let p0 = 1u8;
    let p1 = enc.num_passes - p0;
    let mut tile_body = Vec::new();
    let mut t_st = PacketLayerState::try_new(1, 1, 1).unwrap();
    tile_body.extend_from_slice(&encode_packet_layer(
        &[PacketBlockEntry { num_passes: p0, zero_bitplanes: enc.zero_bitplanes, data: enc.bytes[..split].to_vec() }],
        0, &mut t_st,
    ));
    tile_body.extend_from_slice(&encode_packet_layer(
        &[PacketBlockEntry { num_passes: p1, zero_bitplanes: enc.zero_bitplanes, data: enc.bytes[split..].to_vec() }],
        1, &mut t_st,
    ));
    let mut cs = Vec::new();
    cs.extend_from_slice(&MARKER_SOC.to_be_bytes());
    cs.extend_from_slice(&MARKER_SIZ.to_be_bytes());
    cs.extend_from_slice(&41u16.to_be_bytes());
    cs.extend_from_slice(&0u16.to_be_bytes());
    cs.extend_from_slice(&(w as u32).to_be_bytes());
    cs.extend_from_slice(&(h as u32).to_be_bytes());
    cs.extend_from_slice(&[0u8; 8]);
    cs.extend_from_slice(&(w as u32).to_be_bytes());
    cs.extend_from_slice(&(h as u32).to_be_bytes());
    cs.extend_from_slice(&[0u8; 8]);
    cs.extend_from_slice(&1u16.to_be_bytes());
    cs.extend_from_slice(&[7, 1, 1]);
    cs.extend_from_slice(&MARKER_COD.to_be_bytes());
    cs.extend_from_slice(&12u16.to_be_bytes());
    cs.extend_from_slice(&[0, 0, 0, 2, 0, 0, 4, 4, 0, 1]); // num_layers = 2, 0 DWT levels, 5/3
    cs.extend_from_slice(&MARKER_QCD.to_be_bytes());
    cs.extend_from_slice(&4u16.to_be_bytes());
    cs.extend_from_slice(&[(2 << 5), 8 << 3]);
    cs.extend_from_slice(&MARKER_SOT.to_be_bytes());
    cs.extend_from_slice(&10u16.to_be_bytes());
    cs.extend_from_slice(&0u16.to_be_bytes());
    cs.extend_from_slice(&((14 + tile_body.len()) as u32).to_be_bytes());
    cs.extend_from_slice(&[0, 1]);
    cs.extend_from_slice(&MARKER_SOD.to_be_bytes());
    cs.extend_from_slice(&tile_body);
    cs.extend_from_slice(&MARKER_EOC.to_be_bytes());
    let img = decode_j2k(&cs, J2kDecodeOptions::default()).unwrap();
    let expected: Vec<i32> = coeffs.iter().map(|&v| (v + 128).clamp(0, 255)).collect();
    assert_eq!(img.components[0].samples, expected);
}
