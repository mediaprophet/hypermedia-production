// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust GeoTIFF 1.1 (`OGC 19-008r4`) parser, CRS transform engine, COG HTTP `206`
//! byte-range planner, bilinear/bicubic grid resampler, and GeoTIFF COG encoder.

pub mod cog;
pub mod geokeys;
pub mod transform;

#[cfg(test)]
mod tests;

pub use cog::{
    plan_cog_header_probe, plan_cog_http_ranges, resample_grid, ByteRange, CogRangePlan,
    ResampleKernel,
};
pub use geokeys::{
    build_geotiff_extra_tags, parse_geotiff_metadata, GeoKeyValue, GeoTiffMetadata, RasterType,
};
pub use transform::{
    crs_to_epsg_transform, epsg_to_lonlat, lonlat_to_epsg, GeoTransform,
};

use std::fmt;

use crate::tiff::{
    decode_ifd, encode_cog_tiff, parse_tiff, DecodedSamples, TiffDecodeOptions,
    TiffEncodeOptions, TiffError, TiffOverviewLevel,
};

/// Fully decoded GeoTIFF 1.1 raster with georeferencing metadata and pixel-to-CRS transform.
#[derive(Debug, Clone)]
pub struct GeoTiffRaster {
    pub width: u32,
    pub height: u32,
    pub samples_per_pixel: u16,
    pub samples: DecodedSamples,
    pub metadata: GeoTiffMetadata,
    pub transform: GeoTransform,
    pub is_cog_layout: bool,
    pub overview_count: usize,
}

impl GeoTiffRaster {
    /// Returns `[west, south, east, north]` bounds in the raster's native CRS.
    pub fn bounds(&self) -> [f64; 4] {
        let (x0, y0) = self.transform.pixel_to_crs(0.0, 0.0);
        let (x1, y1) = self.transform.pixel_to_crs(f64::from(self.width), 0.0);
        let (x2, y2) = self.transform.pixel_to_crs(0.0, f64::from(self.height));
        let (x3, y3) = self
            .transform
            .pixel_to_crs(f64::from(self.width), f64::from(self.height));
        let min_x = x0.min(x1).min(x2).min(x3);
        let max_x = x0.max(x1).max(x2).max(x3);
        let min_y = y0.min(y1).min(y2).min(y3);
        let max_y = y0.max(y1).max(y2).max(y3);
        [min_x, min_y, max_x, max_y]
    }
}

/// Errors produced by GeoTIFF parsing, CRS transforms, or COG planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoTiffError {
    Tiff(String),
    MissingGeoreferencing,
    InvalidGeoKeys(String),
    SingularTransform,
    UnsupportedCrs(u32),
    UnsupportedDatumTransform { src_epsg: u32, dst_epsg: u32 },
    InvalidGrid(String),
    ByteBudgetExceeded { requested: usize, limit: usize },
}

impl From<TiffError> for GeoTiffError {
    fn from(err: TiffError) -> Self {
        Self::Tiff(err.to_string())
    }
}

impl fmt::Display for GeoTiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tiff(m) => write!(f, "GeoTIFF TIFF error: {m}"),
            Self::MissingGeoreferencing => write!(f, "GeoTIFF missing model scale/tiepoint or transform"),
            Self::InvalidGeoKeys(m) => write!(f, "invalid GeoKey directory: {m}"),
            Self::SingularTransform => write!(f, "singular GeoTIFF affine transform"),
            Self::UnsupportedCrs(code) => write!(f, "unsupported EPSG CRS code {code}"),
            Self::UnsupportedDatumTransform { src_epsg, dst_epsg } => {
                write!(f, "unsupported cross-datum transform EPSG:{src_epsg} -> EPSG:{dst_epsg}")
            }
            Self::InvalidGrid(m) => write!(f, "invalid GeoTIFF grid: {m}"),
            Self::ByteBudgetExceeded { requested, limit } => {
                write!(f, "GeoTIFF budget exceeded ({requested} > {limit})")
            }
        }
    }
}

impl std::error::Error for GeoTiffError {}

/// Decode a GeoTIFF 1.1 / BigTIFF / COG file (IFD0 or specified overview index).
pub fn decode_geotiff(
    data: &[u8],
    ifd_index: usize,
    options: TiffDecodeOptions,
) -> Result<GeoTiffRaster, GeoTiffError> {
    let doc = parse_tiff(data)?;
    let ifd = doc
        .ifds
        .get(ifd_index)
        .ok_or_else(|| GeoTiffError::Tiff(format!("IFD index {ifd_index} out of bounds")))?;
    let meta_base = parse_geotiff_metadata(&doc.ifds[0], data)?;
    let mut transform = GeoTransform::from_metadata(&meta_base)?;
    if ifd_index > 0 {
        let sx = f64::from(doc.ifds[0].width) / f64::from(ifd.width);
        let sy = f64::from(doc.ifds[0].height) / f64::from(ifd.height);
        transform = transform.scaled(sx, sy);
    }
    let decoded = decode_ifd(&doc, data, ifd_index, options)?;
    Ok(GeoTiffRaster {
        width: decoded.width,
        height: decoded.height,
        samples_per_pixel: decoded.samples_per_pixel,
        samples: decoded.samples,
        metadata: meta_base,
        transform,
        is_cog_layout: doc.is_cog_layout(),
        overview_count: doc.ifds.len().saturating_sub(1),
    })
}

/// Encode a GeoTIFF 1.1 tiled Cloud-Optimized GeoTIFF (COG) with GeoKeys, scale, tiepoint, and optional nodata.
pub fn encode_geotiff_cog(
    raw_samples: &[u8],
    overviews: &[TiffOverviewLevel],
    base_opts: &TiffEncodeOptions,
    metadata: &GeoTiffMetadata,
) -> Result<Vec<u8>, GeoTiffError> {
    let mut opts = base_opts.clone();
    opts.extra_tags.extend(build_geotiff_extra_tags(metadata, opts.byte_order));
    Ok(encode_cog_tiff(raw_samples, overviews, &opts)?)
}
