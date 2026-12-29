// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust TIFF 6.0 and BigTIFF (`43`) parser, decoder, and encoder.
//!
//! Supports Little-Endian (`II`) and Big-Endian (`MM`), Classic TIFF (`42`) and
//! BigTIFF (`43`), strips and tiles, chunky and planar layouts, overview pyramids
//! with cycle detection, sample formats (`u8`/`u16`/`u32`/`i8`/`i16`/`i32`/`f16`/`f32`/`f64`),
//! photometric interpretations (`Gray`, `RGB`, `Palette`, `CMYK`, `YCbCr`, multispectral),
//! compressions (Uncompressed, LZW with TIFF early-change, Deflate, PackBits, Zstd,
//! JPEG2000-in-TIFF), and predictors (`1`, `2`, `3`).

pub mod decode;
pub mod decompress;
pub mod encode;
pub mod ifd;
pub mod predictor;

#[cfg(test)]
mod tests;

pub use decode::{
    decode_ifd, decode_strip_or_tile, f16_to_f32, f32_to_f16, DecodedSamples, TiffDecodeOptions,
    TiffDecodedImage,
};
pub use decompress::{
    compress_chunk, compress_deflate, compress_lzw, compress_packbits, decompress_chunk,
    decompress_deflate, decompress_lzw, decompress_packbits, decompress_zstd,
};
pub use encode::{encode_cog_tiff, encode_tiff_bigtiff, encode_tiff_classic, ExtraTag, TiffEncodeOptions, TiffOverviewLevel};
pub use ifd::{
    ByteOrder, IfdEntry, TiffFieldType, TiffHeader, TiffIfd, MAX_IFD_DEPTH, MAX_IFD_ENTRIES,
    MAX_TILE_OR_STRIP_COUNT,
};
pub use predictor::{apply_predictor, undo_predictor};

use std::fmt;

/// Default maximum decompressed bytes allowed per single strip or tile (128 MiB).
pub const DEFAULT_MAX_CHUNK_BYTES: usize = 128 * 1024 * 1024;
/// Default maximum decoded image bytes allowed across a full IFD (512 MiB).
pub const DEFAULT_MAX_IMAGE_BYTES: usize = 512 * 1024 * 1024;

/// Common TIFF 6.0 / BigTIFF / GeoTIFF tag identifiers.
pub mod tags {
    pub const NEW_SUBFILE_TYPE: u16 = 254;
    pub const IMAGE_WIDTH: u16 = 256;
    pub const IMAGE_LENGTH: u16 = 257;
    pub const BITS_PER_SAMPLE: u16 = 258;
    pub const COMPRESSION: u16 = 259;
    pub const PHOTOMETRIC_INTERPRETATION: u16 = 262;
    pub const STRIP_OFFSETS: u16 = 273;
    pub const ORIENTATION: u16 = 274;
    pub const SAMPLES_PER_PIXEL: u16 = 277;
    pub const ROWS_PER_STRIP: u16 = 278;
    pub const STRIP_BYTE_COUNTS: u16 = 279;
    pub const PLANAR_CONFIGURATION: u16 = 284;
    pub const PREDICTOR: u16 = 317;
    pub const COLOR_MAP: u16 = 320;
    pub const TILE_WIDTH: u16 = 322;
    pub const TILE_LENGTH: u16 = 323;
    pub const TILE_OFFSETS: u16 = 324;
    pub const TILE_BYTE_COUNTS: u16 = 325;
    pub const EXTRA_SAMPLES: u16 = 338;
    pub const SAMPLE_FORMAT: u16 = 339;
    pub const YCBCR_COEFFICIENTS: u16 = 529;
    pub const YCBCR_SUBSAMPLING: u16 = 530;
    pub const YCBCR_POSITIONING: u16 = 531;
    pub const MODEL_PIXEL_SCALE: u16 = 33550;
    pub const MODEL_TIEPOINT: u16 = 33922;
    pub const MODEL_TRANSFORMATION: u16 = 34264;
    pub const GEO_KEY_DIRECTORY: u16 = 34735;
    pub const GEO_DOUBLE_PARAMS: u16 = 34736;
    pub const GEO_TEXT_PARAMS: u16 = 34737;
    pub const GDAL_METADATA: u16 = 42112;
    pub const GDAL_NODATA: u16 = 42113;
}

/// Sample data format (`SampleFormat` tag 339).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    UInt,
    Int,
    Float,
    Undefined,
}

impl SampleFormat {
    pub fn from_tag(tag: u16) -> Self {
        match tag {
            1 => Self::UInt,
            2 => Self::Int,
            3 => Self::Float,
            _ => Self::Undefined,
        }
    }

    pub fn to_tag(self) -> u16 {
        match self {
            Self::UInt => 1,
            Self::Int => 2,
            Self::Float => 3,
            Self::Undefined => 4,
        }
    }
}

/// Photometric interpretation (`PhotometricInterpretation` tag 262).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Photometric {
    WhiteIsZero,
    BlackIsZero,
    Rgb,
    Palette,
    TransparencyMask,
    Cmyk,
    YCbCr,
    Other(u16),
}

impl Photometric {
    pub fn from_tag(tag: u16) -> Self {
        match tag {
            0 => Self::WhiteIsZero,
            1 => Self::BlackIsZero,
            2 => Self::Rgb,
            3 => Self::Palette,
            4 => Self::TransparencyMask,
            5 => Self::Cmyk,
            6 => Self::YCbCr,
            other => Self::Other(other),
        }
    }

    pub fn to_tag(self) -> u16 {
        match self {
            Self::WhiteIsZero => 0,
            Self::BlackIsZero => 1,
            Self::Rgb => 2,
            Self::Palette => 3,
            Self::TransparencyMask => 4,
            Self::Cmyk => 5,
            Self::YCbCr => 6,
            Self::Other(v) => v,
        }
    }
}

/// TIFF compression scheme (`Compression` tag 259).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionScheme {
    None,
    Lzw,
    Deflate,
    OldDeflate,
    PackBits,
    Zstd,
    Jpeg2000,
    Other(u16),
}

impl CompressionScheme {
    pub fn from_tag(tag: u16) -> Self {
        match tag {
            1 => Self::None,
            5 => Self::Lzw,
            8 => Self::Deflate,
            32946 => Self::OldDeflate,
            32773 => Self::PackBits,
            50000 => Self::Zstd,
            34712 | 33003 | 33004 | 33005 => Self::Jpeg2000,
            other => Self::Other(other),
        }
    }

    pub fn to_tag(self) -> u16 {
        match self {
            Self::None => 1,
            Self::Lzw => 5,
            Self::Deflate => 8,
            Self::OldDeflate => 32946,
            Self::PackBits => 32773,
            Self::Zstd => 50000,
            Self::Jpeg2000 => 34712,
            Self::Other(v) => v,
        }
    }
}

/// TIFF horizontal predictor (`Predictor` tag 317).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predictor {
    None,
    HorizontalDiff,
    FloatingPoint,
    Other(u16),
}

impl Predictor {
    pub fn from_tag(tag: u16) -> Self {
        match tag {
            1 => Self::None,
            2 => Self::HorizontalDiff,
            3 => Self::FloatingPoint,
            other => Self::Other(other),
        }
    }

    pub fn to_tag(self) -> u16 {
        match self {
            Self::None => 1,
            Self::HorizontalDiff => 2,
            Self::FloatingPoint => 3,
            Self::Other(v) => v,
        }
    }
}

/// TIFF planar configuration (`PlanarConfiguration` tag 284).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarConfig {
    Chunky,
    Planar,
}

impl PlanarConfig {
    pub fn from_tag(tag: u16) -> Result<Self, TiffError> {
        match tag {
            1 => Ok(Self::Chunky),
            2 => Ok(Self::Planar),
            other => Err(TiffError::Unsupported(format!("PlanarConfiguration {other}"))),
        }
    }

    pub fn to_tag(self) -> u16 {
        match self {
            Self::Chunky => 1,
            Self::Planar => 2,
        }
    }
}

/// Parsed TIFF / BigTIFF document holding the header and all IFDs in pyramid order.
#[derive(Debug, Clone)]
pub struct TiffDocument {
    pub header: TiffHeader,
    pub ifds: Vec<TiffIfd>,
}

impl TiffDocument {
    /// Returns `true` when all IFD tables and tag arrays precede the earliest tile/strip payload.
    pub fn is_cog_layout(&self) -> bool {
        if self.ifds.is_empty() {
            return false;
        }
        let max_ifd_end = self.ifds.iter().map(|i| i.ifd_end_offset).max().unwrap_or(0);
        let mut min_data = u64::MAX;
        for ifd in &self.ifds {
            if !ifd.is_tiled {
                return false;
            }
            for &off in &ifd.data_offsets {
                if off > 0 && off < min_data {
                    min_data = off;
                }
            }
        }
        min_data != u64::MAX && max_ifd_end <= min_data
    }

    /// Selects the coarsest IFD whose width or height is at least the requested target dimensions.
    pub fn best_overview_for_size(&self, target_w: u32, target_h: u32) -> Option<usize> {
        if self.ifds.is_empty() {
            return None;
        }
        let mut best_idx = 0usize;
        let mut best_pixels = u64::from(self.ifds[0].width) * u64::from(self.ifds[0].height);
        for (idx, ifd) in self.ifds.iter().enumerate() {
            if ifd.width >= target_w && ifd.height >= target_h {
                let pixels = u64::from(ifd.width) * u64::from(ifd.height);
                if pixels <= best_pixels {
                    best_idx = idx;
                    best_pixels = pixels;
                }
            }
        }
        Some(best_idx)
    }
}

/// Errors produced by TIFF / BigTIFF parsing, decoding, or encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TiffError {
    InvalidMagic,
    Truncated(String),
    IfdCycle(u64),
    IfdDepthExceeded(usize),
    InvalidIfdEntry(String),
    MissingTag(u16),
    BudgetExceeded { requested: usize, limit: usize },
    CorruptStream(String),
    InvalidPredictor(String),
    Unsupported(String),
    OutOfBounds(String),
    EncodeError(String),
    Jpeg2000(String),
}

impl fmt::Display for TiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "invalid TIFF/BigTIFF magic header"),
            Self::Truncated(m) => write!(f, "truncated TIFF data: {m}"),
            Self::IfdCycle(off) => write!(f, "TIFF IFD chain cycle detected at offset {off}"),
            Self::IfdDepthExceeded(d) => write!(f, "TIFF IFD chain exceeds max depth {d}"),
            Self::InvalidIfdEntry(m) => write!(f, "invalid TIFF IFD entry: {m}"),
            Self::MissingTag(t) => write!(f, "missing required TIFF tag {t}"),
            Self::BudgetExceeded { requested, limit } => {
                write!(f, "TIFF byte budget exceeded ({requested} > {limit})")
            }
            Self::CorruptStream(m) => write!(f, "corrupt TIFF compressed stream: {m}"),
            Self::InvalidPredictor(m) => write!(f, "invalid TIFF predictor: {m}"),
            Self::Unsupported(m) => write!(f, "unsupported TIFF feature: {m}"),
            Self::OutOfBounds(m) => write!(f, "TIFF offset/index out of bounds: {m}"),
            Self::EncodeError(m) => write!(f, "TIFF encode error: {m}"),
            Self::Jpeg2000(m) => write!(f, "embedded JPEG2000 error: {m}"),
        }
    }
}

impl std::error::Error for TiffError {}

/// Parse a Classic TIFF (`42`) or BigTIFF (`43`) document header and full IFD chain.
pub fn parse_tiff(data: &[u8]) -> Result<TiffDocument, TiffError> {
    let header = TiffHeader::parse(data)?;
    let ifds = ifd::parse_ifd_chain(data, &header)?;
    Ok(TiffDocument { header, ifds })
}
