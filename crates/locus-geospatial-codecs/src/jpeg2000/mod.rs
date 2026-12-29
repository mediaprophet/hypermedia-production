// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust JPEG 2000 (`ISO/IEC 15444-1`) `.jp2` / `.j2k` / `GeoJP2` / `GMLJP2` codec.
//!
//! Includes real Annex C MQ arithmetic coding, reversible 5/3 integer lifting DWT,
//! irreversible 9/7 CDF floating-point lifting DWT, RCT/ICT color transforms,
//! EBCOT Tier-1 (3 coding passes, 19 contexts), EBCOT Tier-2 (tag-trees, all 5
//! progression orders), progressive resolution-level decoding (`decode_max_res_level`),
//! ISO BMFF `.jp2` box parsing/writing, `GeoJP2` UUID box embedding/delegation,
//! and `GMLJP2` XML CRS/grid extraction.

pub mod codestream;
pub mod color;
pub mod dwt;
pub mod ebcot_t1;
pub mod ebcot_t2;
pub mod encode;
pub mod jp2_boxes;
pub mod mq_coder;

#[cfg(test)]
mod tests;

pub use codestream::{decode_j2k, decode_j2k_or_jp2, parse_j2k_header, J2kHeader, J2kTilePart};
pub use color::{apply_ict, apply_rct, inverse_ict, inverse_rct};
pub use dwt::{
    dequantize_97, dwt2d_53_forward, dwt2d_53_inverse, dwt2d_97_forward, dwt2d_97_inverse,
    quantize_97,
};
pub use encode::{encode_j2k, encode_jp2, encode_jp2_with_geojp2};
pub use jp2_boxes::{
    build_jp2_container, parse_gmljp2_xml, parse_jp2_boxes, GmlJp2Metadata, Jp2BoxInfo,
    Jp2ColorSpace, Jp2Document, GEOJP2_UUID, JP2_SIGNATURE,
};

use std::fmt;

/// Default maximum decoded sample count (128M samples).
pub const DEFAULT_MAX_SAMPLES: usize = 128 * 1024 * 1024;

/// JPEG 2000 wavelet transform mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveletTransform {
    /// 9/7 irreversible CDF floating-point wavelet (lossy).
    Irreversible97,
    /// 5/3 reversible integer lifting wavelet (lossless).
    Reversible53,
}

/// ISO/IEC 15444-1 progression order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressionOrder {
    Lrcp = 0,
    Rlcp = 1,
    Rpcl = 2,
    Pcrl = 3,
    Cprl = 4,
}

impl ProgressionOrder {
    pub fn from_byte(b: u8) -> Result<Self, J2kError> {
        match b {
            0 => Ok(Self::Lrcp),
            1 => Ok(Self::Rlcp),
            2 => Ok(Self::Rpcl),
            3 => Ok(Self::Pcrl),
            4 => Ok(Self::Cprl),
            other => Err(J2kError::Unsupported(format!("progression order {other}"))),
        }
    }
}

/// Decode configuration options for `.j2k` and `.jp2` images.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct J2kDecodeOptions {
    /// Optional cap on resolution level (`0` = LL coarsest thumbnail, `None` = full resolution).
    pub decode_max_res_level: Option<u8>,
    /// Maximum total output samples across all components.
    pub max_samples: usize,
}

impl Default for J2kDecodeOptions {
    fn default() -> Self {
        Self {
            decode_max_res_level: None,
            max_samples: DEFAULT_MAX_SAMPLES,
        }
    }
}

/// Encode configuration options for `.j2k` and `.jp2` images.
#[derive(Debug, Clone, PartialEq)]
pub struct J2kEncodeOptions {
    pub width: u32,
    pub height: u32,
    pub num_components: u16,
    pub bit_depth: u8,
    pub signed: bool,
    pub reversible: bool,
    pub decomposition_levels: u8,
    pub tile_width: u32,
    pub tile_height: u32,
    pub codeblock_width_exp: u8,
    pub codeblock_height_exp: u8,
    pub progression_order: ProgressionOrder,
    pub use_mct: bool,
    /// Quantization step multiplier for irreversible 9/7 mode (`1.0` = high quality).
    pub quantization_step: f32,
    pub color_space: Jp2ColorSpace,
}

impl Default for J2kEncodeOptions {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            num_components: 1,
            bit_depth: 8,
            signed: false,
            reversible: true,
            decomposition_levels: 2,
            tile_width: 256,
            tile_height: 256,
            codeblock_width_exp: 4, // 64 px (exp + 2 = 6)
            codeblock_height_exp: 4,
            progression_order: ProgressionOrder::Lrcp,
            use_mct: true,
            quantization_step: 1.0,
            color_space: Jp2ColorSpace::Srgb,
        }
    }
}

/// Decoded single component plane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct J2kComponent {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub signed: bool,
    pub dx: u8,
    pub dy: u8,
    pub samples: Vec<i32>,
}

/// Decoded JPEG 2000 image with optional container metadata.
#[derive(Debug, Clone)]
pub struct J2kImage {
    pub width: u32,
    pub height: u32,
    pub components: Vec<J2kComponent>,
    pub wavelet: WaveletTransform,
    pub progression_order: ProgressionOrder,
    pub decomposition_levels: u8,
    pub color_space: Jp2ColorSpace,
    pub icc_profile: Option<Vec<u8>>,
    pub geojp2_geotiff: Option<Vec<u8>>,
    pub gmljp2: Option<GmlJp2Metadata>,
}

impl J2kImage {
    /// Converts interleaved pixel-major samples to tightly packed `u8` (valid for 8-bit images).
    pub fn to_interleaved_u8(&self) -> Vec<u8> {
        let w = self.width as usize;
        let h = self.height as usize;
        let n = self.components.len();
        let mut out = Vec::with_capacity(w * h * n);
        for y in 0..h {
            for x in 0..w {
                for c in &self.components {
                    let sx = (x / usize::from(c.dx.max(1))).min(c.width.saturating_sub(1) as usize);
                    let sy = (y / usize::from(c.dy.max(1))).min(c.height.saturating_sub(1) as usize);
                    let v = c.samples[sy * c.width as usize + sx];
                    let shift = c.bit_depth.saturating_sub(8);
                    let u = if shift > 0 { v >> shift } else { v };
                    out.push(u.clamp(0, 255) as u8);
                }
            }
        }
        out
    }

    /// Converts 1/3/4-component image to tightly packed RGBA8 bytes.
    pub fn to_rgba8(&self) -> Result<Vec<u8>, J2kError> {
        if self.components.is_empty() {
            return Err(J2kError::CorruptCodestream("zero components".into()));
        }
        let w = self.width as usize;
        let h = self.height as usize;
        let n = self.components.len();
        let mut out = vec![255u8; w * h * 4];
        let sample_u8 = |c: &J2kComponent, x: usize, y: usize| -> u8 {
            let sx = (x / usize::from(c.dx.max(1))).min(c.width.saturating_sub(1) as usize);
            let sy = (y / usize::from(c.dy.max(1))).min(c.height.saturating_sub(1) as usize);
            let mut v = c.samples[sy * c.width as usize + sx];
            if c.signed {
                v += 1 << (c.bit_depth.saturating_sub(1));
            }
            let max_v = ((1i32 << c.bit_depth.min(16)) - 1).max(1);
            ((v as f64 / max_v as f64) * 255.0).round().clamp(0.0, 255.0) as u8
        };
        for y in 0..h {
            for x in 0..w {
                let d = (y * w + x) * 4;
                if n == 1 {
                    let g = sample_u8(&self.components[0], x, y);
                    out[d..d + 3].copy_from_slice(&[g, g, g]);
                } else if n == 2 {
                    let g = sample_u8(&self.components[0], x, y);
                    out[d..d + 4].copy_from_slice(&[g, g, g, sample_u8(&self.components[1], x, y)]);
                } else {
                    out[d] = sample_u8(&self.components[0], x, y);
                    out[d + 1] = sample_u8(&self.components[1], x, y);
                    out[d + 2] = sample_u8(&self.components[2], x, y);
                    if n >= 4 {
                        out[d + 3] = sample_u8(&self.components[3], x, y);
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Errors returned by JPEG 2000 container or codestream operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum J2kError {
    InvalidMagic,
    Truncated(String),
    CorruptBox(String),
    CorruptCodestream(String),
    BudgetExceeded { requested: usize, limit: usize },
    Unsupported(String),
    EncodeError(String),
}

impl fmt::Display for J2kError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "invalid JP2/J2K signature"),
            Self::Truncated(m) => write!(f, "truncated JP2/J2K data: {m}"),
            Self::CorruptBox(m) => write!(f, "corrupt JP2 box: {m}"),
            Self::CorruptCodestream(m) => write!(f, "corrupt J2K codestream: {m}"),
            Self::BudgetExceeded { requested, limit } => {
                write!(f, "J2K budget exceeded ({requested} > {limit})")
            }
            Self::Unsupported(m) => write!(f, "unsupported JP2/J2K feature: {m}"),
            Self::EncodeError(m) => write!(f, "J2K encode error: {m}"),
        }
    }
}

impl std::error::Error for J2kError {}

/// Inspect a `.jp2` container (boxes, `colr`, `GeoJP2`, `GMLJP2`, and codestream header) without full decode.
pub fn inspect_jp2(data: &[u8]) -> Result<Jp2Document<'_>, J2kError> {
    jp2_boxes::parse_jp2_boxes(data)
}

/// Decode a `.jp2` container file including `GeoJP2` / `GMLJP2` metadata extraction.
pub fn decode_jp2(data: &[u8], options: J2kDecodeOptions) -> Result<J2kImage, J2kError> {
    let doc = jp2_boxes::parse_jp2_boxes(data)?;
    let cs = doc
        .codestream
        .ok_or_else(|| J2kError::CorruptBox("JP2 missing `jp2c` codestream box".into()))?;
    let mut img = codestream::decode_j2k(cs, options)?;
    img.color_space = doc.color_space;
    img.icc_profile = doc.icc_profile;
    img.geojp2_geotiff = doc.geojp2_geotiff;
    img.gmljp2 = doc.gmljp2;
    Ok(img)
}
