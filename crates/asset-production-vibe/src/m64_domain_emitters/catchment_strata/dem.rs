// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! GeoTIFF and raw `.f32` ELVIS LiDAR DEM ingestion for catchment hydrology and `.m64` strata compilation.

use qualia_core_db::domains::geospatial::decode_geotiff_raster_into;

/// Maximum permitted DEM raster cell count (`16,777,216` cells = `64 MiB` of `f32` elevations).
pub const MAX_DEM_CELLS: usize = 4096 * 4096;

/// Validated floating-point Digital Elevation Model (DEM) raster in AHD metres.
///
/// Row index `rz = 0` corresponds to `origin_offset_m[1]` (`-Z` north/upstream) and advances
/// along `+Z`; column index `cx = 0` corresponds to `origin_offset_m[0]` (`-X` west) and advances
/// along `+X`.
#[derive(Clone, Debug, PartialEq)]
pub struct DemRasterInput {
    pub width: usize,
    pub height: usize,
    pub cell_size_m: f64,
    pub origin_offset_m: [f64; 2],
    pub elevations_m: Vec<f32>,
}

impl DemRasterInput {
    /// Constructs a validated DEM raster centered at `(0.0, 0.0)` in local `(x, z)` metres.
    pub fn from_elevation_samples(
        elevations_m: Vec<f32>,
        width: usize,
        height: usize,
        cell_size_m: f64,
    ) -> Result<Self, String> {
        if width < 3 || height < 3 {
            return Err(format!(
                "DEM dimensions {width}x{height} too small; hydrology requires at least 3x3 cells"
            ));
        }
        let expected = width
            .checked_mul(height)
            .filter(|&n| n <= MAX_DEM_CELLS)
            .ok_or_else(|| format!("DEM dimensions {width}x{height} exceed MAX_DEM_CELLS"))?;
        if elevations_m.len() != expected {
            return Err(format!(
                "DEM buffer length {} does not match {width}x{height} ({expected} cells)",
                elevations_m.len()
            ));
        }
        if !cell_size_m.is_finite() || !(0.05..=5_000.0).contains(&cell_size_m) {
            return Err(format!("Invalid DEM cell_size_m {cell_size_m}; expected 0.05..=5000.0"));
        }
        if elevations_m.iter().any(|v| !v.is_finite()) {
            return Err("DEM contains non-finite (NaN/Inf) elevation sample".into());
        }
        let span_x = (width as f64) * cell_size_m;
        let span_z = (height as f64) * cell_size_m;
        Ok(Self {
            width,
            height,
            cell_size_m,
            origin_offset_m: [-0.5 * span_x, -0.5 * span_z],
            elevations_m,
        })
    }

    /// Parses a raw little-endian IEEE-754 `.f32` ELVIS LiDAR DEM buffer.
    pub fn from_f32_le_bytes(
        bytes: &[u8],
        width: usize,
        height: usize,
        cell_size_m: f64,
    ) -> Result<Self, String> {
        let expected_cells = width
            .checked_mul(height)
            .filter(|&n| n <= MAX_DEM_CELLS)
            .ok_or_else(|| format!("DEM dimensions {width}x{height} exceed MAX_DEM_CELLS"))?;
        let expected_bytes = expected_cells
            .checked_mul(4)
            .ok_or_else(|| "DEM byte size overflow".to_string())?;
        if bytes.len() != expected_bytes {
            return Err(format!(
                "Raw .f32 DEM byte length {} != expected {expected_bytes} for {width}x{height}",
                bytes.len()
            ));
        }
        let mut samples = Vec::with_capacity(expected_cells);
        for chunk in bytes.chunks_exact(4) {
            samples.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Self::from_elevation_samples(samples, width, height, cell_size_m)
    }

    /// Parses a little-endian uncompressed GeoTIFF DEM using QualiaDB's native reader
    /// (`qualia_core_db::domains::geospatial::decode_geotiff_raster_into`).
    pub fn from_geotiff_bytes(bytes: &[u8]) -> Result<Self, String> {
        let (width, height) = read_tiff_dimensions_le(bytes)?;
        let expected = width
            .checked_mul(height)
            .filter(|&n| n <= MAX_DEM_CELLS)
            .ok_or_else(|| format!("GeoTIFF DEM dimensions {width}x{height} exceed MAX_DEM_CELLS"))?;
        let mut samples = vec![0.0f32; expected];
        let info = decode_geotiff_raster_into(bytes, &mut samples)
            .map_err(|e| format!("GeoTIFF DEM decode failed: {e:?}"))?;
        if info.sample_count != expected {
            return Err(format!(
                "GeoTIFF decoded sample_count {} != expected {expected}",
                info.sample_count
            ));
        }
        let cell_size_m = if info.cell_size_m.is_finite() && (0.05..=5_000.0).contains(&info.cell_size_m) {
            info.cell_size_m
        } else {
            return Err(format!(
                "GeoTIFF missing or out-of-range metric cell_size_m ({})",
                info.cell_size_m
            ));
        };
        Self::from_elevation_samples(samples, info.width, info.height, cell_size_m)
    }

    /// Returns `(min_elevation_m, max_elevation_m)` across the DEM grid.
    pub fn elevation_bounds_m(&self) -> (f32, f32) {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for &h in &self.elevations_m {
            lo = lo.min(h);
            hi = hi.max(h);
        }
        (lo, hi)
    }

    /// Returns total elevation relief `max_m - min_m` across the DEM grid.
    pub fn elevation_delta_m(&self) -> f32 {
        let (lo, hi) = self.elevation_bounds_m();
        (hi - lo).max(0.0)
    }

    /// Returns local world `(x_m, z_m)` center coordinate of grid cell `(cx, rz)`.
    #[inline]
    pub fn cell_center_xz(&self, cx: usize, rz: usize) -> [f64; 2] {
        [
            self.origin_offset_m[0] + (cx as f64 + 0.5) * self.cell_size_m,
            self.origin_offset_m[1] + (rz as f64 + 0.5) * self.cell_size_m,
        ]
    }

    /// Bilinearly samples the DEM elevation (AHD metres) at local `(x_m, z_m)`.
    pub fn sample_bilinear_m(&self, x_m: f64, z_m: f64) -> f64 {
        let fx_raw = (x_m - self.origin_offset_m[0]) / self.cell_size_m - 0.5;
        let fz_raw = (z_m - self.origin_offset_m[1]) / self.cell_size_m - 0.5;
        let max_x = (self.width - 1) as f64;
        let max_z = (self.height - 1) as f64;
        let fx = fx_raw.clamp(0.0, max_x);
        let fz = fz_raw.clamp(0.0, max_z);

        let x0 = fx.floor() as usize;
        let z0 = fz.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let z1 = (z0 + 1).min(self.height - 1);
        let tx = fx - (x0 as f64);
        let tz = fz - (z0 as f64);

        let h00 = f64::from(self.elevations_m[z0 * self.width + x0]);
        let h10 = f64::from(self.elevations_m[z0 * self.width + x1]);
        let h01 = f64::from(self.elevations_m[z1 * self.width + x0]);
        let h11 = f64::from(self.elevations_m[z1 * self.width + x1]);

        let hx0 = h00 + (h10 - h00) * tx;
        let hx1 = h01 + (h11 - h01) * tx;
        hx0 + (hx1 - hx0) * tz
    }
}

fn read_tiff_dimensions_le(bytes: &[u8]) -> Result<(usize, usize), String> {
    if bytes.len() < 8 || &bytes[0..4] != b"II\x2A\x00" {
        return Err("GeoTIFF DEM requires little-endian classic TIFF header ('II*\\0')".into());
    }
    let ifd_off = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let count_slice = bytes
        .get(ifd_off..ifd_off + 2)
        .ok_or_else(|| "Truncated GeoTIFF IFD header".to_string())?;
    let num_entries = u16::from_le_bytes([count_slice[0], count_slice[1]]) as usize;
    let table_end = ifd_off
        .checked_add(2)
        .and_then(|v| v.checked_add(num_entries * 12))
        .ok_or_else(|| "GeoTIFF IFD offset overflow".to_string())?;
    if table_end > bytes.len() {
        return Err("Truncated GeoTIFF IFD entry table".into());
    }

    let mut width = 0usize;
    let mut height = 0usize;
    for i in 0..num_entries {
        let e = &bytes[ifd_off + 2 + i * 12..ifd_off + 2 + (i + 1) * 12];
        let tag = u16::from_le_bytes([e[0], e[1]]);
        let ty = u16::from_le_bytes([e[2], e[3]]);
        let val = if ty == 3 {
            u16::from_le_bytes([e[8], e[9]]) as usize
        } else {
            u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize
        };
        if tag == 256 {
            width = val;
        } else if tag == 257 {
            height = val;
        }
    }
    if width < 3 || height < 3 {
        return Err(format!("Invalid GeoTIFF DEM dimensions {width}x{height}"));
    }
    Ok((width, height))
}
