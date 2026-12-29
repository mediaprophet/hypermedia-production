// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Full TIFF / BigTIFF strip and tile decoder supporting chunky & planar layouts,
//! all integer/float sample formats (`u8`..`u32`, `i8`..`i32`, `f16`/`f32`/`f64`),
//! photometric conversion (`Gray`, `RGB`, `Palette`, `CMYK`, `YCbCr`, multispectral),
//! and embedded JPEG2000-in-TIFF chunks.

use super::decompress::decompress_chunk;
use super::predictor::undo_predictor;
use super::{
    ByteOrder, CompressionScheme, Photometric, PlanarConfig, Predictor, SampleFormat,
    TiffDocument, TiffError, TiffIfd, DEFAULT_MAX_CHUNK_BYTES, DEFAULT_MAX_IMAGE_BYTES,
};

/// Resource caps enforced during TIFF decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TiffDecodeOptions {
    pub max_chunk_bytes: usize,
    pub max_image_bytes: usize,
}

impl Default for TiffDecodeOptions {
    fn default() -> Self {
        Self {
            max_chunk_bytes: DEFAULT_MAX_CHUNK_BYTES,
            max_image_bytes: DEFAULT_MAX_IMAGE_BYTES,
        }
    }
}

/// Typed decoded sample storage preserving native precision.
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedSamples {
    U8(Vec<u8>),
    U16(Vec<u16>),
    U32(Vec<u32>),
    I8(Vec<i8>),
    I16(Vec<i16>),
    I32(Vec<i32>),
    F32(Vec<f32>),
    F64(Vec<f64>),
}

impl DecodedSamples {
    pub fn len(&self) -> usize {
        match self {
            Self::U8(v) => v.len(),
            Self::U16(v) => v.len(),
            Self::U32(v) => v.len(),
            Self::I8(v) => v.len(),
            Self::I16(v) => v.len(),
            Self::I32(v) => v.len(),
            Self::F32(v) => v.len(),
            Self::F64(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn to_f64_vec(&self) -> Vec<f64> {
        match self {
            Self::U8(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::U16(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::U32(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::I8(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::I16(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::I32(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::F32(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Self::F64(v) => v.clone(),
        }
    }

    pub fn to_f32_vec(&self) -> Vec<f32> {
        match self {
            Self::U8(v) => v.iter().map(|&x| f32::from(x)).collect(),
            Self::U16(v) => v.iter().map(|&x| f32::from(x)).collect(),
            Self::U32(v) => v.iter().map(|&x| x as f32).collect(),
            Self::I8(v) => v.iter().map(|&x| f32::from(x)).collect(),
            Self::I16(v) => v.iter().map(|&x| f32::from(x)).collect(),
            Self::I32(v) => v.iter().map(|&x| x as f32).collect(),
            Self::F32(v) => v.clone(),
            Self::F64(v) => v.iter().map(|&x| x as f32).collect(),
        }
    }
}

/// Decoded TIFF image preserving interleaved (`pixel-major`) sample layout.
#[derive(Debug, Clone)]
pub struct TiffDecodedImage {
    pub width: u32,
    pub height: u32,
    pub samples_per_pixel: u16,
    pub photometric: Photometric,
    pub samples: DecodedSamples,
    pub color_map: Option<Vec<u16>>,
}

impl TiffDecodedImage {
    /// Converts decoded samples to tightly packed 8-bit RGBA pixels.
    pub fn to_rgba8(&self) -> Result<Vec<u8>, TiffError> {
        let px_count = (self.width as usize)
            .checked_mul(self.height as usize)
            .ok_or_else(|| TiffError::OutOfBounds("RGBA pixel count overflow".into()))?;
        let spp = usize::from(self.samples_per_pixel);
        let f = self.samples.to_f64_vec();
        if f.len() < px_count * spp {
            return Err(TiffError::OutOfBounds("sample buffer shorter than image".into()));
        }
        let max_val = match &self.samples {
            DecodedSamples::U8(_) => 255.0,
            DecodedSamples::U16(_) => 65535.0,
            DecodedSamples::U32(_) => u32::MAX as f64,
            DecodedSamples::I8(_) => 127.0,
            DecodedSamples::I16(_) => 32767.0,
            DecodedSamples::I32(_) => i32::MAX as f64,
            DecodedSamples::F32(_) | DecodedSamples::F64(_) => 1.0,
        };
        let to_u8 = |v: f64| -> u8 {
            if !v.is_finite() { 0 } else { (v / max_val * 255.0).round().clamp(0.0, 255.0) as u8 }
        };

        let mut out = vec![255u8; px_count * 4];
        for p in 0..px_count {
            let s = p * spp;
            let d = p * 4;
            match self.photometric {
                Photometric::WhiteIsZero => {
                    let g = 255 - to_u8(f[s]);
                    out[d..d + 3].copy_from_slice(&[g, g, g]);
                    if spp >= 2 { out[d + 3] = to_u8(f[s + 1]); }
                }
                Photometric::BlackIsZero | Photometric::TransparencyMask | Photometric::Other(_) => {
                    let g = to_u8(f[s]);
                    out[d..d + 3].copy_from_slice(&[g, g, g]);
                    if spp >= 2 { out[d + 3] = to_u8(f[s + 1]); }
                }
                Photometric::Rgb => {
                    let r = to_u8(f[s]);
                    let g = to_u8(f[s + if spp > 1 { 1 } else { 0 }]);
                    let b = to_u8(f[s + if spp > 2 { 2 } else { 0 }]);
                    let a = if spp >= 4 { to_u8(f[s + 3]) } else { 255 };
                    out[d..d + 4].copy_from_slice(&[r, g, b, a]);
                }
                Photometric::Palette => {
                    let idx = f[s].round().max(0.0) as usize;
                    if let Some(cmap) = &self.color_map {
                        let n = cmap.len() / 3;
                        if idx < n {
                            out[d] = (cmap[idx] >> 8) as u8;
                            out[d + 1] = (cmap[n + idx] >> 8) as u8;
                            out[d + 2] = (cmap[2 * n + idx] >> 8) as u8;
                        }
                    }
                }
                Photometric::Cmyk => {
                    let c = (f[s] / max_val).clamp(0.0, 1.0);
                    let m = (f[s + 1.min(spp - 1)] / max_val).clamp(0.0, 1.0);
                    let y = (f[s + 2.min(spp - 1)] / max_val).clamp(0.0, 1.0);
                    let k = if spp >= 4 { (f[s + 3] / max_val).clamp(0.0, 1.0) } else { 0.0 };
                    out[d] = ((1.0 - c) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                    out[d + 1] = ((1.0 - m) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                    out[d + 2] = ((1.0 - y) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                }
                Photometric::YCbCr => {
                    let yy = f[s] / max_val * 255.0;
                    let cb = f[s + 1.min(spp - 1)] / max_val * 255.0 - 128.0;
                    let cr = f[s + 2.min(spp - 1)] / max_val * 255.0 - 128.0;
                    out[d] = (yy + 1.402 * cr).round().clamp(0.0, 255.0) as u8;
                    out[d + 1] = (yy - 0.344_136 * cb - 0.714_136 * cr).round().clamp(0.0, 255.0) as u8;
                    out[d + 2] = (yy + 1.772 * cb).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        Ok(out)
    }
}

/// Convert IEEE-754 binary16 bits to `f32`.
#[inline]
pub fn f16_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exp = u32::from((bits >> 10) & 0x1F);
    let mant = u32::from(bits & 0x03FF);
    if exp == 0 {
        if mant == 0 {
            f32::from_bits(sign)
        } else {
            let mut m = mant;
            let mut e = -14i32;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03FF;
            let f_exp = ((e + 127) as u32) << 23;
            f32::from_bits(sign | f_exp | (m << 13))
        }
    } else if exp == 31 {
        f32::from_bits(sign | (0xFF << 23) | (mant << 13))
    } else {
        let f_exp = (exp + 112) << 23;
        f32::from_bits(sign | f_exp | (mant << 13))
    }
}

/// Convert `f32` to IEEE-754 binary16 bits (round-to-nearest-even).
#[inline]
pub fn f32_to_f16(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;
    if exp == 255 {
        return sign | 0x7C00 | if mant != 0 { 0x0200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7C00;
    }
    if e <= 0 {
        if e < -10 { return sign; }
        let shift = 1 - e;
        let full = mant | 0x0080_0000;
        let m = full >> shift;
        let round_bit = (m >> 12) & 1;
        let sticky = (m & 0x0FFF) != 0 || (full & ((1u32 << shift) - 1)) != 0;
        let mut h_mant = (m >> 13) as u16;
        if round_bit != 0 && (sticky || (h_mant & 1) != 0) { h_mant += 1; }
        return sign | h_mant;
    }
    let round_bit = (mant >> 12) & 1;
    let sticky = (mant & 0x0FFF) != 0;
    let mut h_mant = (mant >> 13) as u16;
    let mut h_exp = e as u16;
    if round_bit != 0 && (sticky || (h_mant & 1) != 0) {
        h_mant += 1;
        if h_mant == 0x0400 {
            h_mant = 0;
            h_exp += 1;
            if h_exp >= 31 { return sign | 0x7C00; }
        }
    }
    sign | (h_exp << 10) | h_mant
}

/// Decode a single raw strip or tile by index into decompressed, un-predicted bytes.
pub fn decode_strip_or_tile(
    data: &[u8],
    ifd: &TiffIfd,
    chunk_idx: usize,
    options: TiffDecodeOptions,
) -> Result<Vec<u8>, TiffError> {
    let off = *ifd
        .data_offsets
        .get(chunk_idx)
        .ok_or_else(|| TiffError::OutOfBounds(format!("chunk index {chunk_idx}")))?;
    let cnt = *ifd
        .data_byte_counts
        .get(chunk_idx)
        .ok_or_else(|| TiffError::OutOfBounds(format!("chunk byte count {chunk_idx}")))?;
    let start = usize::try_from(off).map_err(|_| TiffError::OutOfBounds("chunk offset".into()))?;
    let len = usize::try_from(cnt).map_err(|_| TiffError::OutOfBounds("chunk len".into()))?;
    let end = start.checked_add(len).ok_or_else(|| TiffError::OutOfBounds("chunk end".into()))?;
    let raw = data
        .get(start..end)
        .ok_or_else(|| TiffError::OutOfBounds(format!("chunk {start}..{end} > {}", data.len())))?;

    let bps = ifd.bytes_per_sample(0);
    let spp = if ifd.planar_config == PlanarConfig::Planar { 1 } else { usize::from(ifd.samples_per_pixel) };

    if ifd.compression == CompressionScheme::Jpeg2000 {
        let j2k = crate::jpeg2000::decode_j2k_or_jp2(raw, crate::jpeg2000::J2kDecodeOptions::default())
            .map_err(|e| TiffError::Jpeg2000(e.to_string()))?;
        return pack_j2k_chunk(&j2k, ifd.byte_order, bps, spp);
    }

    let mut decoded = decompress_chunk(ifd.compression, raw, options.max_chunk_bytes)?;
    if ifd.predictor != Predictor::None {
        let chunk_w = ifd.chunk_width as usize;
        let row_bytes = chunk_w.checked_mul(spp).and_then(|v| v.checked_mul(bps))
            .ok_or_else(|| TiffError::InvalidPredictor("row stride overflow".into()))?;
        if row_bytes == 0 || decoded.len() % row_bytes != 0 {
            return Err(TiffError::InvalidPredictor(format!(
                "buffer length {} not multiple of row stride {row_bytes}", decoded.len()
            )));
        }
        undo_predictor(&mut decoded, ifd.predictor, chunk_w, spp, bps, ifd.byte_order == ByteOrder::Little)?;
    }
    Ok(decoded)
}

fn pack_j2k_chunk(img: &crate::jpeg2000::J2kImage, bo: ByteOrder, bps: usize, expected_spp: usize) -> Result<Vec<u8>, TiffError> {
    let (w, h, comps) = (img.width as usize, img.height as usize, img.components.len());
    if comps != expected_spp {
        return Err(TiffError::Jpeg2000(format!("J2K components {comps} != TIFF samples_per_pixel {expected_spp}")));
    }
    let cap = w.checked_mul(h).and_then(|v| v.checked_mul(comps)).and_then(|v| v.checked_mul(bps))
        .ok_or_else(|| TiffError::OutOfBounds("JPEG2000 chunk byte size overflow".into()))?;
    let mut out = Vec::with_capacity(cap);
    for y in 0..h {
        for x in 0..w {
            for c in &img.components {
                let idx = y * (c.width as usize) + x;
                let v = c.samples.get(idx).copied().unwrap_or(0);
                match bps {
                    1 => out.push(v.clamp(0, 255) as u8),
                    2 => bo.write_u16(&mut out, v.clamp(i32::from(i16::MIN), 65535) as u16),
                    4 => bo.write_u32(&mut out, v as u32),
                    _ => {
                        return Err(TiffError::Unsupported(format!(
                            "JPEG2000-in-TIFF bps={bps}"
                        )));
                    }
                }
            }
        }
    }
    Ok(out)
}

/// Decode an entire IFD into interleaved native-typed samples.
pub fn decode_ifd(
    doc: &TiffDocument,
    data: &[u8],
    ifd_index: usize,
    options: TiffDecodeOptions,
) -> Result<TiffDecodedImage, TiffError> {
    let ifd = doc
        .ifds
        .get(ifd_index)
        .ok_or_else(|| TiffError::OutOfBounds(format!("IFD index {ifd_index}")))?;
    let w = ifd.width as usize;
    let h = ifd.height as usize;
    let spp = usize::from(ifd.samples_per_pixel);
    let bps = ifd.bytes_per_sample(0);
    let fmt = ifd.sample_format(0);
    let out_bps = if fmt == SampleFormat::Float && bps == 2 { 4 } else { bps };
    let total_samples = w
        .checked_mul(h)
        .and_then(|v| v.checked_mul(spp))
        .ok_or_else(|| TiffError::OutOfBounds("image sample count overflow".into()))?;
    let total_bytes = total_samples
        .checked_mul(out_bps)
        .ok_or_else(|| TiffError::OutOfBounds("image byte size overflow".into()))?;
    if total_bytes > options.max_image_bytes {
        return Err(TiffError::BudgetExceeded {
            requested: total_bytes,
            limit: options.max_image_bytes,
        });
    }

    let mut raw_interleaved = vec![0u8; total_samples * bps];
    let chunks_across = ifd.chunks_across() as usize;
    let chunks_down = ifd.chunks_down() as usize;
    let chunks_per_plane = chunks_across * chunks_down;
    let cw = ifd.chunk_width as usize;
    let ch = ifd.chunk_height as usize;

    match ifd.planar_config {
        PlanarConfig::Chunky => {
            for cy in 0..chunks_down {
                for cx in 0..chunks_across {
                    let idx = cy * chunks_across + cx;
                    let chunk = decode_strip_or_tile(data, ifd, idx, options)?;
                    let copy_w = (w - cx * cw).min(cw);
                    let copy_h = (h - cy * ch).min(ch);
                    let src_stride = cw * spp * bps;
                    for ry in 0..copy_h {
                        let dst_y = cy * ch + ry;
                        let dst_off = (dst_y * w + cx * cw) * spp * bps;
                        let src_off = ry * src_stride;
                        let n = copy_w * spp * bps;
                        if src_off + n > chunk.len() {
                            return Err(TiffError::Truncated(format!(
                                "chunk {idx} row {ry} truncated"
                            )));
                        }
                        raw_interleaved[dst_off..dst_off + n]
                            .copy_from_slice(&chunk[src_off..src_off + n]);
                    }
                }
            }
        }
        PlanarConfig::Planar => {
            for s in 0..spp {
                for cy in 0..chunks_down {
                    for cx in 0..chunks_across {
                        let idx = s * chunks_per_plane + cy * chunks_across + cx;
                        let chunk = decode_strip_or_tile(data, ifd, idx, options)?;
                        let copy_w = (w - cx * cw).min(cw);
                        let copy_h = (h - cy * ch).min(ch);
                        for ry in 0..copy_h {
                            let dst_y = cy * ch + ry;
                            for rx in 0..copy_w {
                                let dst_x = cx * cw + rx;
                                let src_off = (ry * cw + rx) * bps;
                                let dst_off = ((dst_y * w + dst_x) * spp + s) * bps;
                                if src_off + bps > chunk.len() {
                                    return Err(TiffError::Truncated(format!(
                                        "planar chunk {idx} truncated"
                                    )));
                                }
                                raw_interleaved[dst_off..dst_off + bps]
                                    .copy_from_slice(&chunk[src_off..src_off + bps]);
                            }
                        }
                    }
                }
            }
        }
    }

    let samples = unpack_samples(&raw_interleaved, ifd.byte_order, fmt, bps)?;
    Ok(TiffDecodedImage {
        width: ifd.width,
        height: ifd.height,
        samples_per_pixel: ifd.samples_per_pixel,
        photometric: ifd.photometric,
        samples,
        color_map: ifd.color_map.clone(),
    })
}

fn unpack_samples(
    raw: &[u8],
    bo: ByteOrder,
    fmt: SampleFormat,
    bps: usize,
) -> Result<DecodedSamples, TiffError> {
    match (fmt, bps) {
        (SampleFormat::UInt | SampleFormat::Undefined, 1) => Ok(DecodedSamples::U8(raw.to_vec())),
        (SampleFormat::UInt | SampleFormat::Undefined, 2) => Ok(DecodedSamples::U16(
            raw.chunks_exact(2)
                .map(|b| if bo == ByteOrder::Little { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) })
                .collect(),
        )),
        (SampleFormat::UInt | SampleFormat::Undefined, 4) => Ok(DecodedSamples::U32(
            raw.chunks_exact(4)
                .map(|b| if bo == ByteOrder::Little { u32::from_le_bytes(b.try_into().unwrap()) } else { u32::from_be_bytes(b.try_into().unwrap()) })
                .collect(),
        )),
        (SampleFormat::Int, 1) => Ok(DecodedSamples::I8(raw.iter().map(|&b| b as i8).collect())),
        (SampleFormat::Int, 2) => Ok(DecodedSamples::I16(
            raw.chunks_exact(2)
                .map(|b| if bo == ByteOrder::Little { i16::from_le_bytes([b[0], b[1]]) } else { i16::from_be_bytes([b[0], b[1]]) })
                .collect(),
        )),
        (SampleFormat::Int, 4) => Ok(DecodedSamples::I32(
            raw.chunks_exact(4)
                .map(|b| if bo == ByteOrder::Little { i32::from_le_bytes(b.try_into().unwrap()) } else { i32::from_be_bytes(b.try_into().unwrap()) })
                .collect(),
        )),
        (SampleFormat::Float, 2) => Ok(DecodedSamples::F32(
            raw.chunks_exact(2)
                .map(|b| {
                    let bits = if bo == ByteOrder::Little { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) };
                    f16_to_f32(bits)
                })
                .collect(),
        )),
        (SampleFormat::Float, 4) => Ok(DecodedSamples::F32(
            raw.chunks_exact(4)
                .map(|b| {
                    let bits = if bo == ByteOrder::Little { u32::from_le_bytes(b.try_into().unwrap()) } else { u32::from_be_bytes(b.try_into().unwrap()) };
                    f32::from_bits(bits)
                })
                .collect(),
        )),
        (SampleFormat::Float, 8) => Ok(DecodedSamples::F64(
            raw.chunks_exact(8)
                .map(|b| {
                    if bo == ByteOrder::Little { f64::from_le_bytes(b.try_into().unwrap()) } else { f64::from_be_bytes(b.try_into().unwrap()) }
                })
                .collect(),
        )),
        _ => Err(TiffError::Unsupported(format!(
            "sample format {fmt:?} with {bps} bytes/sample"
        ))),
    }
}
