// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Cloud-Optimized GeoTIFF (COG) HTTP `206` Byte-Range tile-window planner
//! and bilinear/bicubic grid resampling.

use crate::tiff::TiffIfd;

use super::transform::GeoTransform;
use super::GeoTiffError;

/// Inclusive HTTP `Range: bytes=start-end_inclusive` fetch request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end_inclusive: u64,
}

impl ByteRange {
    pub fn len(&self) -> u64 {
        self.end_inclusive.saturating_sub(self.start).saturating_add(1)
    }

    pub fn is_empty(&self) -> bool {
        self.end_inclusive < self.start
    }

    pub fn http_header_value(&self) -> String {
        format!("bytes={}-{}", self.start, self.end_inclusive)
    }
}

/// Complete HTTP `206` Range fetch plan for reading a CRS bbox window from a remote COG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CogRangePlan {
    pub ifd_index: usize,
    pub tiles: Vec<(u32, u32, ByteRange)>,
    pub coalesced_ranges: Vec<ByteRange>,
    pub total_bytes: u64,
}

/// Return the standard initial HTTP `206` header probe range (`bytes=0-16383`) to read COG IFDs.
pub fn plan_cog_header_probe(probe_bytes: u64) -> ByteRange {
    let len = probe_bytes.max(16_384);
    ByteRange {
        start: 0,
        end_inclusive: len - 1,
    }
}

/// Plan minimal HTTP `206` byte ranges for tiles intersecting `bbox = [min_x, min_y, max_x, max_y]`,
/// coalescing adjacent or near-adjacent ranges within `coalesce_gap_bytes`.
pub fn plan_cog_http_ranges(
    ifd: &TiffIfd,
    transform: &GeoTransform,
    bbox: [f64; 4],
    coalesce_gap_bytes: u64,
    max_total_bytes: u64,
) -> Result<CogRangePlan, GeoTiffError> {
    if !ifd.is_tiled || ifd.chunk_width == 0 || ifd.chunk_height == 0 {
        return Err(GeoTiffError::InvalidGrid("COG range planning requires a tiled IFD".into()));
    }
    let min_x = bbox[0].min(bbox[2]);
    let max_x = bbox[0].max(bbox[2]);
    let min_y = bbox[1].min(bbox[3]);
    let max_y = bbox[1].max(bbox[3]);

    let corners = [
        transform.crs_to_pixel(min_x, min_y)?,
        transform.crs_to_pixel(max_x, min_y)?,
        transform.crs_to_pixel(min_x, max_y)?,
        transform.crs_to_pixel(max_x, max_y)?,
    ];
    let px_min = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let px_max = corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
    let py_min = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let py_max = corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);

    if px_max < 0.0 || px_min >= f64::from(ifd.width) || py_max < 0.0 || py_min >= f64::from(ifd.height) {
        return Ok(CogRangePlan {
            ifd_index: ifd.index,
            tiles: Vec::new(),
            coalesced_ranges: Vec::new(),
            total_bytes: 0,
        });
    }

    let across = ifd.chunks_across();
    let down = ifd.chunks_down();
    let c0 = ((px_min.max(0.0).floor() as u32) / ifd.chunk_width).min(across - 1);
    let c1 = (((px_max.min(f64::from(ifd.width - 1)).max(0.0)).floor() as u32) / ifd.chunk_width).min(across - 1);
    let r0 = ((py_min.max(0.0).floor() as u32) / ifd.chunk_height).min(down - 1);
    let r1 = (((py_max.min(f64::from(ifd.height - 1)).max(0.0)).floor() as u32) / ifd.chunk_height).min(down - 1);

    let mut tiles = Vec::new();
    let mut raw_ranges = Vec::new();
    for r in r0..=r1 {
        for c in c0..=c1 {
            let idx = (r * across + c) as usize;
            let off = *ifd
                .data_offsets
                .get(idx)
                .ok_or_else(|| GeoTiffError::InvalidGrid(format!("missing tile offset {idx}")))?;
            let cnt = *ifd
                .data_byte_counts
                .get(idx)
                .ok_or_else(|| GeoTiffError::InvalidGrid(format!("missing tile count {idx}")))?;
            if cnt == 0 {
                continue;
            }
            let br = ByteRange {
                start: off,
                end_inclusive: off + cnt - 1,
            };
            tiles.push((c, r, br));
            raw_ranges.push(br);
        }
    }

    raw_ranges.sort_by_key(|r| r.start);
    let mut coalesced: Vec<ByteRange> = Vec::new();
    for r in raw_ranges {
        if let Some(last) = coalesced.last_mut() {
            if r.start <= last.end_inclusive.saturating_add(1).saturating_add(coalesce_gap_bytes) {
                last.end_inclusive = last.end_inclusive.max(r.end_inclusive);
                continue;
            }
        }
        coalesced.push(r);
    }

    let total_bytes: u64 = coalesced.iter().map(ByteRange::len).sum();
    if total_bytes > max_total_bytes {
        return Err(GeoTiffError::ByteBudgetExceeded {
            requested: total_bytes as usize,
            limit: max_total_bytes as usize,
        });
    }

    Ok(CogRangePlan {
        ifd_index: ifd.index,
        tiles,
        coalesced_ranges: coalesced,
        total_bytes,
    })
}

/// Resampling kernel for projecting GeoTIFF rasters into uniform DEM/ortho grids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleKernel {
    Nearest,
    Bilinear,
    Bicubic,
}

#[inline]
fn cubic_catmull_rom(t: f64, p0: f64, p1: f64, p2: f64, p3: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Resample a single-band floating-point raster grid `(src, src_w, src_h)` to `(dst_w, dst_h)`
/// using nearest-neighbor, bilinear, or bicubic (Catmull-Rom) interpolation, respecting `nodata`.
pub fn resample_grid(
    src: &[f64],
    src_w: usize,
    src_h: usize,
    dst_w: usize,
    dst_h: usize,
    kernel: ResampleKernel,
    nodata: Option<f64>,
) -> Result<Vec<f64>, GeoTiffError> {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 || src.len() != src_w * src_h {
        return Err(GeoTiffError::InvalidGrid("invalid resample grid dimensions".into()));
    }
    let is_nodata = |v: f64| -> bool {
        !v.is_finite() || nodata.is_some_and(|nd| (v - nd).abs() <= 1e-9)
    };
    let fetch = |x: isize, y: isize| -> f64 {
        let cx = x.clamp(0, src_w as isize - 1) as usize;
        let cy = y.clamp(0, src_h as isize - 1) as usize;
        src[cy * src_w + cx]
    };

    let mut out = Vec::with_capacity(dst_w * dst_h);
    let sx = src_w as f64 / dst_w as f64;
    let sy = src_h as f64 / dst_h as f64;
    for dy in 0..dst_h {
        let fy = (dy as f64 + 0.5) * sy - 0.5;
        for dx in 0..dst_w {
            let fx = (dx as f64 + 0.5) * sx - 0.5;
            let val = match kernel {
                ResampleKernel::Nearest => fetch(fx.round() as isize, fy.round() as isize),
                ResampleKernel::Bilinear => {
                    let x0 = fx.floor() as isize;
                    let y0 = fy.floor() as isize;
                    let tx = fx - x0 as f64;
                    let ty = fy - y0 as f64;
                    let v00 = fetch(x0, y0);
                    let v10 = fetch(x0 + 1, y0);
                    let v01 = fetch(x0, y0 + 1);
                    let v11 = fetch(x0 + 1, y0 + 1);
                    if [v00, v10, v01, v11].iter().any(|&v| is_nodata(v)) {
                        nodata.unwrap_or(f64::NAN)
                    } else {
                        let a = v00 * (1.0 - tx) + v10 * tx;
                        let b = v01 * (1.0 - tx) + v11 * tx;
                        a * (1.0 - ty) + b * ty
                    }
                }
                ResampleKernel::Bicubic => {
                    let x0 = fx.floor() as isize;
                    let y0 = fy.floor() as isize;
                    let tx = fx - x0 as f64;
                    let ty = fy - y0 as f64;
                    let mut rows = [0.0f64; 4];
                    let mut bad = false;
                    for ry in 0..4 {
                        let p0 = fetch(x0 - 1, y0 + ry as isize - 1);
                        let p1 = fetch(x0, y0 + ry as isize - 1);
                        let p2 = fetch(x0 + 1, y0 + ry as isize - 1);
                        let p3 = fetch(x0 + 2, y0 + ry as isize - 1);
                        if [p0, p1, p2, p3].iter().any(|&v| is_nodata(v)) {
                            bad = true;
                            break;
                        }
                        rows[ry] = cubic_catmull_rom(tx, p0, p1, p2, p3);
                    }
                    if bad {
                        nodata.unwrap_or(f64::NAN)
                    } else {
                        cubic_catmull_rom(ty, rows[0], rows[1], rows[2], rows[3])
                    }
                }
            };
            out.push(val);
        }
    }
    Ok(out)
}
