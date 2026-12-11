//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Parameterized multi-scale geomorphology, little-endian millimeter DEM sampling,
//! lithology regimes, CSIRO SLGA 6-horizon subsurface cutaway cross-sections,
//! and LOD-stepped terrain sector mesh generation in East-North-Up (ENU) metric coordinates.
//!
//! Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
//! and Informatics Fiduciary duties ensuring scientific precision and geographic accuracy.

use crate::geodesy::Extent;
use crate::morphometry::DemGrid;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Millimetres-to-metres conversion factor (`0.001`).
pub const MM_TO_METRES: f64 = 0.001;

/// Local terrain curvature metrics evaluated in ENU metres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DemCurvature {
    /// Curvature along maximum slope direction (m^-1).
    pub profile: f64,
    /// Curvature perpendicular to maximum slope direction (m^-1).
    pub plan: f64,
    /// Mean curvature `-(d2z/de2 + d2z/dn2) * 0.5` (m^-1).
    pub mean: f64,
    /// Gaussian curvature `(d2z/de2 * d2z/dn2 - (d2z/dedn)^2)` (m^-2).
    pub gaussian: f64,
}

/// Borrowed view over a row-major little-endian `i32` millimetre elevation raster.
///
/// Coordinate convention (East-North-Up):
/// - Column `0` sits at `origin_easting_m` and advances eastward by `cell_size_m`.
/// - Row `0` sits at `origin_northing_m` and advances northward by `cell_size_m`.
/// - Elevations are stored as signed 32-bit little-endian integers in millimetres (`0.001 * mm`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DemMillimeterRasterRef<'a> {
    pub data_le_i32_mm: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size_m: f64,
    pub origin_easting_m: f64,
    pub origin_northing_m: f64,
}

impl<'a> DemMillimeterRasterRef<'a> {
    /// Creates a new borrowed view over a little-endian `i32` millimetre raster.
    #[inline]
    pub const fn new(
        data_le_i32_mm: &'a [u8],
        width: usize,
        height: usize,
        cell_size_m: f64,
        origin_easting_m: f64,
        origin_northing_m: f64,
    ) -> Self {
        Self {
            data_le_i32_mm,
            width,
            height,
            cell_size_m,
            origin_easting_m,
            origin_northing_m,
        }
    }

    /// Expected minimum byte length (`width * height * 4`), if representable.
    #[inline]
    pub fn expected_byte_len(&self) -> Option<usize> {
        self.width.checked_mul(self.height)?.checked_mul(4)
    }

    /// Returns `true` when dimensions, spacing, origin, and backing byte slice are valid.
    #[inline]
    pub fn is_valid(&self) -> bool {
        if self.width == 0
            || self.height == 0
            || !self.cell_size_m.is_finite()
            || self.cell_size_m <= 0.0
            || !self.origin_easting_m.is_finite()
            || !self.origin_northing_m.is_finite()
        {
            return false;
        }
        self.expected_byte_len()
            .is_some_and(|needed| self.data_le_i32_mm.len() >= needed)
    }

    /// Planar bounding extent `(min_easting_m, min_northing_m, max_easting_m, max_northing_m)`
    /// spanning grid node centres.
    #[inline]
    pub fn node_extent_m(&self) -> (f64, f64, f64, f64) {
        let span_e = self.width.saturating_sub(1) as f64 * self.cell_size_m;
        let span_n = self.height.saturating_sub(1) as f64 * self.cell_size_m;
        (
            self.origin_easting_m,
            self.origin_northing_m,
            self.origin_easting_m + span_e,
            self.origin_northing_m + span_n,
        )
    }

    /// Decodes a single cell `[col, row]` as raw little-endian `i32` millimetres.
    #[inline]
    pub fn cell_elevation_mm(&self, col: usize, row: usize) -> Option<i32> {
        if self.width == 0 || self.height == 0 || col >= self.width || row >= self.height {
            return None;
        }
        let cell_idx = row.checked_mul(self.width)?.checked_add(col)?;
        let byte_offset = cell_idx.checked_mul(4)?;
        let bytes = self.data_le_i32_mm.get(byte_offset..byte_offset + 4)?;
        Some(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Decodes a single cell `[col, row]` into metres (`0.001 * mm as f64`).
    #[inline]
    pub fn cell_elevation_m(&self, col: usize, row: usize) -> Option<f64> {
        self.cell_elevation_mm(col, row)
            .map(|mm| MM_TO_METRES * f64::from(mm))
    }

    /// Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`.
    /// Returns `None` if the raster is invalid or coordinates are non-finite.
    pub fn try_sample_elevation_m(&self, easting_m: f64, northing_m: f64) -> Option<f64> {
        if !self.is_valid() || !easting_m.is_finite() || !northing_m.is_finite() {
            return None;
        }
        let max_col = (self.width - 1) as f64;
        let max_row = (self.height - 1) as f64;
        let gx = ((easting_m - self.origin_easting_m) / self.cell_size_m).clamp(0.0, max_col);
        let gy = ((northing_m - self.origin_northing_m) / self.cell_size_m).clamp(0.0, max_row);

        let x0 = (gx.floor() as usize).min(self.width - 1);
        let y0 = (gy.floor() as usize).min(self.height - 1);
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);

        let fx = (gx - x0 as f64).clamp(0.0, 1.0);
        let fy = (gy - y0 as f64).clamp(0.0, 1.0);

        let h00 = self.cell_elevation_m(x0, y0)?;
        let h10 = self.cell_elevation_m(x1, y0)?;
        let h01 = self.cell_elevation_m(x0, y1)?;
        let h11 = self.cell_elevation_m(x1, y1)?;

        let hx0 = h00 + fx * (h10 - h00);
        let hx1 = h01 + fx * (h11 - h01);
        Some(hx0 + fy * (hx1 - hx0))
    }

    /// Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`, returning `0.0`
    /// if the raster is invalid or inputs are non-finite.
    #[inline]
    pub fn sample_elevation_m(&self, easting_m: f64, northing_m: f64) -> f64 {
        self.try_sample_elevation_m(easting_m, northing_m)
            .unwrap_or(0.0)
    }

    /// Evaluates surface gradient `(dz/deasting, dz/dnorthing)` in metres per metre using
    /// boundary-clamped central finite differences.
    pub fn sample_gradient(&self, easting_m: f64, northing_m: f64) -> (f64, f64) {
        if !self.is_valid() || !easting_m.is_finite() || !northing_m.is_finite() {
            return (0.0, 0.0);
        }
        let (min_e, min_n, max_e, max_n) = self.node_extent_m();
        let e = easting_m.clamp(min_e, max_e);
        let n = northing_m.clamp(min_n, max_n);
        let h = (0.25 * self.cell_size_m).max(1e-3);

        let e_lo = (e - h).clamp(min_e, max_e);
        let e_hi = (e + h).clamp(min_e, max_e);
        let n_lo = (n - h).clamp(min_n, max_n);
        let n_hi = (n + h).clamp(min_n, max_n);

        let de = e_hi - e_lo;
        let dn = n_hi - n_lo;

        let dz_de = if de > 1e-12 {
            (self.sample_elevation_m(e_hi, n) - self.sample_elevation_m(e_lo, n)) / de
        } else {
            0.0
        };
        let dz_dn = if dn > 1e-12 {
            (self.sample_elevation_m(e, n_hi) - self.sample_elevation_m(e, n_lo)) / dn
        } else {
            0.0
        };
        (dz_de, dz_dn)
    }

    /// Computes the upward-pointing unit surface normal `[nx_east, ny_north, nz_up]` in ENU space.
    pub fn sample_normal(&self, easting_m: f64, northing_m: f64) -> [f64; 3] {
        let (dz_de, dz_dn) = self.sample_gradient(easting_m, northing_m);
        let nx = -dz_de;
        let ny = -dz_dn;
        let nz = 1.0;
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-12);
        [nx / len, ny / len, nz / len]
    }

    /// Surface slope magnitude `sqrt((dz/de)^2 + (dz/dn)^2)` (rise/run).
    #[inline]
    pub fn sample_slope_ratio(&self, easting_m: f64, northing_m: f64) -> f64 {
        let (dz_de, dz_dn) = self.sample_gradient(easting_m, northing_m);
        dz_de.hypot(dz_dn)
    }

    /// Surface slope angle in degrees `[0, 90)`.
    #[inline]
    pub fn sample_slope_deg(&self, easting_m: f64, northing_m: f64) -> f64 {
        self.sample_slope_ratio(easting_m, northing_m)
            .atan()
            .to_degrees()
    }

    /// Downhill aspect angle in degrees clockwise from North (`0` = North, `90` = East, `-1.0` = flat).
    #[inline]
    pub fn sample_aspect_deg(&self, easting_m: f64, northing_m: f64) -> f64 {
        let (dz_de, dz_dn) = self.sample_gradient(easting_m, northing_m);
        if dz_de.abs() < 1e-12 && dz_dn.abs() < 1e-12 {
            -1.0
        } else {
            (-dz_de).atan2(-dz_dn).to_degrees().rem_euclid(360.0)
        }
    }

    /// Computes second-order profile, plan, mean, and Gaussian surface curvatures at `(easting_m, northing_m)`.
    pub fn sample_curvature(&self, easting_m: f64, northing_m: f64) -> DemCurvature {
        if !self.is_valid()
            || self.width < 3
            || self.height < 3
            || !easting_m.is_finite()
            || !northing_m.is_finite()
        {
            return DemCurvature::default();
        }
        let (min_e, min_n, max_e, max_n) = self.node_extent_m();
        let h = (0.5 * self.cell_size_m).max(1e-3);
        let e = easting_m.clamp(min_e + h, (max_e - h).max(min_e + h));
        let n = northing_m.clamp(min_n + h, (max_n - h).max(min_n + h));

        let z00 = self.sample_elevation_m(e, n);
        let z_e_pos = self.sample_elevation_m(e + h, n);
        let z_e_neg = self.sample_elevation_m(e - h, n);
        let z_n_pos = self.sample_elevation_m(e, n + h);
        let z_n_neg = self.sample_elevation_m(e, n - h);

        let z_pp = self.sample_elevation_m(e + h, n + h);
        let z_np = self.sample_elevation_m(e - h, n + h);
        let z_pn = self.sample_elevation_m(e + h, n - h);
        let z_nn = self.sample_elevation_m(e - h, n - h);

        let p = (z_e_pos - z_e_neg) / (2.0 * h);
        let q = (z_n_pos - z_n_neg) / (2.0 * h);
        let r = (z_e_pos - 2.0 * z00 + z_e_neg) / (h * h);
        let t = (z_n_pos - 2.0 * z00 + z_n_neg) / (h * h);
        let s = (z_pp - z_np - z_pn + z_nn) / (4.0 * h * h);

        let g2 = p * p + q * q;
        let mean = -0.5 * (r + t);
        let gaussian = r * t - s * s;

        if g2 < 1e-12 {
            return DemCurvature {
                profile: 0.0,
                plan: 0.0,
                mean,
                gaussian,
            };
        }

        let profile = -(r * p * p + 2.0 * s * p * q + t * q * q) / (g2 * (1.0 + g2).powf(1.5));
        let plan = (r * q * q - 2.0 * s * p * q + t * p * p) / g2.powf(1.5);
        DemCurvature {
            profile,
            plan,
            mean,
            gaussian,
        }
    }

    /// Converts this bottom-up millimetre DEM into a north-top `morphometry::DemGrid` in metres.
    pub fn to_dem_grid_top_down(&self) -> Option<DemGrid> {
        if !self.is_valid() {
            return None;
        }
        let mut elevations = Vec::with_capacity(self.width * self.height);
        for row_top in 0..self.height {
            let row_bottom = self.height - 1 - row_top;
            for col in 0..self.width {
                elevations.push(self.cell_elevation_m(col, row_bottom)?);
            }
        }
        let extent = Extent::new(
            self.origin_easting_m,
            self.origin_northing_m,
            self.origin_easting_m + (self.width as f64) * self.cell_size_m,
            self.origin_northing_m + (self.height as f64) * self.cell_size_m,
        );
        Some(DemGrid::new(
            self.width,
            self.height,
            self.cell_size_m,
            self.cell_size_m,
            extent,
            -9999.0,
            elevations,
        ))
    }
}

/// Owned millimetre elevation raster storing raw little-endian `i32` bytes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedDemMillimeterRaster {
    pub data_le_i32_mm: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cell_size_m: f64,
    pub origin_easting_m: f64,
    pub origin_northing_m: f64,
}

impl OwnedDemMillimeterRaster {
    /// Encodes a row-major slice of elevations in metres into an owned little-endian millimetre raster.
    pub fn from_elevations_m(
        elevations_m: &[f64],
        width: usize,
        height: usize,
        cell_size_m: f64,
        origin_easting_m: f64,
        origin_northing_m: f64,
    ) -> Option<Self> {
        let count = width.checked_mul(height)?;
        if count == 0
            || elevations_m.len() != count
            || !cell_size_m.is_finite()
            || cell_size_m <= 0.0
            || !origin_easting_m.is_finite()
            || !origin_northing_m.is_finite()
        {
            return None;
        }
        let data_le_i32_mm = encode_elevations_m_to_le_mm(elevations_m);
        Some(Self {
            data_le_i32_mm,
            width,
            height,
            cell_size_m,
            origin_easting_m,
            origin_northing_m,
        })
    }

    /// Borrows a zero-copy [`DemMillimeterRasterRef`] view over this owned buffer.
    #[inline]
    pub fn as_ref(&self) -> DemMillimeterRasterRef<'_> {
        DemMillimeterRasterRef::new(
            &self.data_le_i32_mm,
            self.width,
            self.height,
            self.cell_size_m,
            self.origin_easting_m,
            self.origin_northing_m,
        )
    }
}

/// Encodes elevation values in metres into little-endian `i32` millimetre bytes.
pub fn encode_elevations_m_to_le_mm(elevations_m: &[f64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(elevations_m.len() * 4);
    for &z_m in elevations_m {
        let mm = if z_m.is_finite() {
            (z_m * 1000.0)
                .round()
                .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
        } else {
            0
        };
        out.extend_from_slice(&mm.to_le_bytes());
    }
    out
}

/// Generates a deterministic analytical valley-and-ridge millimetre DEM raster for procedural
/// fallback and unit verification without external binary assets.
pub fn generate_analytical_valley_ridge_dem(
    width: usize,
    height: usize,
    cell_size_m: f64,
    origin_easting_m: f64,
    origin_northing_m: f64,
    base_valley_elevation_m: f64,
    lithology: LithologyRegime,
    seed: u64,
) -> OwnedDemMillimeterRaster {
    let w = width.max(2);
    let h = height.max(2);
    let step = if cell_size_m.is_finite() && cell_size_m > 0.0 {
        cell_size_m
    } else {
        1.0
    };
    let span_e = (w - 1) as f64 * step;
    let span_n = (h - 1) as f64 * step;
    let phase = ((seed & 0xFFFF) as f64) * 0.001_37;
    let bench_amp = lithology.cliff_step_benching_amplitude_m();

    let mut elevations_m = Vec::with_capacity(w * h);
    for row in 0..h {
        let northing = origin_northing_m + (row as f64) * step;
        let v_norm = if span_n > 0.0 {
            (northing - origin_northing_m) / span_n
        } else {
            0.0
        };
        let thalweg_e =
            origin_easting_m + 0.5 * span_e + 0.14 * span_e * (v_norm * 2.0 * PI + phase).sin();

        for col in 0..w {
            let easting = origin_easting_m + (col as f64) * step;
            let lat_dist = (easting - thalweg_e).abs();
            let norm_dist = (lat_dist / (0.45 * span_e.max(1.0))).clamp(0.0, 2.0);
            let valley_wall = norm_dist.powf(1.35) * 32.0;

            let ridge_spur = 3.2
                * ((easting * 0.055 + phase).sin() * (northing * 0.048 - phase).cos())
                * smoothstep_f64(0.12, 0.65, norm_dist);
            let bench_wave = if bench_amp > 1.0 {
                let raw = valley_wall / bench_amp;
                let idx = raw.floor();
                let frac = raw - idx;
                (idx + smoothstep_f64(0.25, 0.78, frac)) * bench_amp * 0.35 + valley_wall * 0.65
            } else {
                valley_wall
            };
            let longitudinal_grade = (1.0 - v_norm) * 4.5;
            let thalweg_cut = 2.5 * (-((lat_dist / (0.09 * span_e.max(1.0))).powi(2))).exp();
            let z_m = base_valley_elevation_m + longitudinal_grade + bench_wave + ridge_spur
                - thalweg_cut;
            elevations_m.push(z_m);
        }
    }

    OwnedDemMillimeterRaster::from_elevations_m(
        &elevations_m,
        w,
        h,
        step,
        origin_easting_m,
        origin_northing_m,
    )
    .expect("analytical valley-ridge dimensions are validated")
}

/// Fluvial channel, karst solution, and cobble point-bar modifiers associated with a [`LithologyRegime`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LithologyChannelModifiers {
    /// Amplitude of solution rillen/fluting along steep rock walls in metres.
    pub karst_solution_fluting_m: f64,
    /// Relative cobble point-bar aggradation amplitude on inner meander bends in metres.
    pub cobble_point_bar_aggradation_m: f64,
    /// Dimensionless plunge-pool hydraulic scour multiplier.
    pub plunge_pool_scour_factor: f64,
    /// Characteristic cobble diameter along point bars in metres.
    pub median_cobble_diameter_m: f64,
    /// Recommended maximum cut batter horizontal:vertical ratio in unweathered bedrock.
    pub bedrock_cut_batter_hv: f64,
}

/// Complete geotechnical and geomorphological specification for a [`LithologyRegime`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LithologyPhysicalSpec {
    pub regime: LithologyRegime,
    pub rock_density_kg_m3: f64,
    pub joint_spacing_m: f64,
    pub cliff_step_benching_amplitude_m: f64,
    pub talus_angle_of_repose_deg: f64,
    pub channel_modifiers: LithologyChannelModifiers,
    pub bedrock_dark_rgba: [f32; 4],
    pub bedrock_light_rgba: [f32; 4],
    pub dry_loam_rgba: [f32; 4],
    pub moist_riparian_rgba: [f32; 4],
    pub shingle_sand_rgba: [f32; 4],
}

/// Geological substrate regime governing rock mechanics, structural benching, soil depth,
/// and fluvial channel morphology.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LithologyRegime {
    GraniteBatholith,
    HawkesburySandstone,
    LimestoneKarst,
    ColumnarBasalt,
    AlluvialFloodplain,
}

impl LithologyRegime {
    /// All five supported lithology regimes.
    pub const ALL: [Self; 5] = [
        Self::GraniteBatholith,
        Self::HawkesburySandstone,
        Self::LimestoneKarst,
        Self::ColumnarBasalt,
        Self::AlluvialFloodplain,
    ];

    /// Canonical lithology rock bulk density in `kg/m^3`.
    #[inline]
    pub const fn rock_density_kg_m3(&self) -> f64 {
        match self {
            Self::GraniteBatholith => 2680.0,
            Self::HawkesburySandstone => 2320.0,
            Self::LimestoneKarst => 2710.0,
            Self::ColumnarBasalt => 2920.0,
            Self::AlluvialFloodplain => 1950.0,
        }
    }

    /// Mean structural discontinuity / rock joint spacing in metres.
    #[inline]
    pub const fn joint_spacing_m(&self) -> f64 {
        match self {
            Self::GraniteBatholith => 1.80,
            Self::HawkesburySandstone => 3.20,
            Self::LimestoneKarst => 0.95,
            Self::ColumnarBasalt => 0.45,
            Self::AlluvialFloodplain => 4.50,
        }
    }

    /// Characteristic structural cliff-step benching amplitude in metres.
    #[inline]
    pub const fn cliff_step_benching_amplitude_m(&self) -> f64 {
        match self {
            Self::GraniteBatholith => 1.40,
            Self::HawkesburySandstone => 4.20,
            Self::LimestoneKarst => 2.80,
            Self::ColumnarBasalt => 3.10,
            Self::AlluvialFloodplain => 0.35,
        }
    }

    /// Talus scree angle of repose in degrees.
    #[inline]
    pub const fn talus_angle_of_repose_deg(&self) -> f64 {
        match self {
            Self::GraniteBatholith => 37.0,
            Self::HawkesburySandstone => 34.5,
            Self::LimestoneKarst => 38.5,
            Self::ColumnarBasalt => 36.0,
            Self::AlluvialFloodplain => 28.0,
        }
    }

    /// Fluvial channel, karst solution, and cobble point-bar modifiers for this lithology.
    #[inline]
    pub const fn channel_modifiers(&self) -> LithologyChannelModifiers {
        match self {
            Self::GraniteBatholith => LithologyChannelModifiers {
                karst_solution_fluting_m: 0.10,
                cobble_point_bar_aggradation_m: 0.65,
                plunge_pool_scour_factor: 1.10,
                median_cobble_diameter_m: 0.22,
                bedrock_cut_batter_hv: 0.25,
            },
            Self::HawkesburySandstone => LithologyChannelModifiers {
                karst_solution_fluting_m: 0.28,
                cobble_point_bar_aggradation_m: 0.48,
                plunge_pool_scour_factor: 1.35,
                median_cobble_diameter_m: 0.16,
                bedrock_cut_batter_hv: 0.35,
            },
            Self::LimestoneKarst => LithologyChannelModifiers {
                karst_solution_fluting_m: 0.85,
                cobble_point_bar_aggradation_m: 0.35,
                plunge_pool_scour_factor: 1.40,
                median_cobble_diameter_m: 0.19,
                bedrock_cut_batter_hv: 0.30,
            },
            Self::ColumnarBasalt => LithologyChannelModifiers {
                karst_solution_fluting_m: 0.12,
                cobble_point_bar_aggradation_m: 0.55,
                plunge_pool_scour_factor: 1.25,
                median_cobble_diameter_m: 0.25,
                bedrock_cut_batter_hv: 0.25,
            },
            Self::AlluvialFloodplain => LithologyChannelModifiers {
                karst_solution_fluting_m: 0.0,
                cobble_point_bar_aggradation_m: 1.25,
                plunge_pool_scour_factor: 0.85,
                median_cobble_diameter_m: 0.09,
                bedrock_cut_batter_hv: 1.50,
            },
        }
    }

    /// Returns the full physical specification and mineral/biomantle palette for this regime.
    pub const fn physical_spec(&self) -> LithologyPhysicalSpec {
        let (
            bedrock_dark_rgba,
            bedrock_light_rgba,
            dry_loam_rgba,
            moist_riparian_rgba,
            shingle_sand_rgba,
        ) = match self {
            Self::GraniteBatholith => (
                [0.36, 0.34, 0.32, 1.0],
                [0.56, 0.53, 0.49, 1.0],
                [0.35, 0.39, 0.22, 1.0],
                [0.21, 0.43, 0.19, 1.0],
                [0.68, 0.60, 0.46, 1.0],
            ),
            Self::HawkesburySandstone => (
                [0.64, 0.46, 0.30, 1.0],
                [0.82, 0.65, 0.44, 1.0],
                [0.44, 0.38, 0.25, 1.0],
                [0.24, 0.38, 0.20, 1.0],
                [0.84, 0.75, 0.58, 1.0],
            ),
            Self::LimestoneKarst => (
                [0.54, 0.55, 0.56, 1.0],
                [0.78, 0.77, 0.74, 1.0],
                [0.42, 0.32, 0.22, 1.0],
                [0.22, 0.42, 0.21, 1.0],
                [0.70, 0.66, 0.58, 1.0],
            ),
            Self::ColumnarBasalt => (
                [0.24, 0.23, 0.26, 1.0],
                [0.38, 0.35, 0.34, 1.0],
                [0.46, 0.44, 0.28, 1.0],
                [0.20, 0.42, 0.22, 1.0],
                [0.62, 0.58, 0.52, 1.0],
            ),
            Self::AlluvialFloodplain => (
                [0.44, 0.42, 0.39, 1.0],
                [0.62, 0.59, 0.54, 1.0],
                [0.34, 0.37, 0.21, 1.0],
                [0.19, 0.39, 0.18, 1.0],
                [0.76, 0.70, 0.56, 1.0],
            ),
        };
        LithologyPhysicalSpec {
            regime: *self,
            rock_density_kg_m3: self.rock_density_kg_m3(),
            joint_spacing_m: self.joint_spacing_m(),
            cliff_step_benching_amplitude_m: self.cliff_step_benching_amplitude_m(),
            talus_angle_of_repose_deg: self.talus_angle_of_repose_deg(),
            channel_modifiers: self.channel_modifiers(),
            bedrock_dark_rgba,
            bedrock_light_rgba,
            dry_loam_rgba,
            moist_riparian_rgba,
            shingle_sand_rgba,
        }
    }
}

/// Six standard CSIRO Soil and Landscape Grid of Australia (SLGA) subsurface horizons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SlgaSoilHorizonCode {
    OOrganic,
    A1Topsoil,
    A2Eluvial,
    B2IlluvialClay,
    CSaprolite,
    RBedrock,
}

impl SlgaSoilHorizonCode {
    /// Ordered top-to-bottom stratigraphic sequence of all six SLGA horizons.
    pub const ALL: [Self; 6] = [
        Self::OOrganic,
        Self::A1Topsoil,
        Self::A2Eluvial,
        Self::B2IlluvialClay,
        Self::CSaprolite,
        Self::RBedrock,
    ];

    /// Standard horizon mnemonic code (`O`, `A1`, `A2`, `B2`, `C`, `R`).
    #[inline]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::OOrganic => "O",
            Self::A1Topsoil => "A1",
            Self::A2Eluvial => "A2",
            Self::B2IlluvialClay => "B2",
            Self::CSaprolite => "C",
            Self::RBedrock => "R",
        }
    }

    /// Zero-based stratigraphic index `0..6` from surface (`OOrganic = 0`) to bedrock (`RBedrock = 5`).
    #[inline]
    pub const fn horizon_index(&self) -> usize {
        match self {
            Self::OOrganic => 0,
            Self::A1Topsoil => 1,
            Self::A2Eluvial => 2,
            Self::B2IlluvialClay => 3,
            Self::CSaprolite => 4,
            Self::RBedrock => 5,
        }
    }

    /// Nominal RGBA cutaway tint modulated by parent [`LithologyRegime`].
    #[inline]
    pub const fn rgba_for_lithology(&self, lithology: LithologyRegime) -> [f32; 4] {
        match self {
            Self::OOrganic => [0.19, 0.15, 0.11, 1.0],
            Self::A1Topsoil => [0.36, 0.26, 0.17, 1.0],
            Self::A2Eluvial => match lithology {
                LithologyRegime::HawkesburySandstone => [0.82, 0.74, 0.56, 1.0],
                _ => [0.76, 0.68, 0.52, 1.0],
            },
            Self::B2IlluvialClay => match lithology {
                LithologyRegime::LimestoneKarst => [0.74, 0.28, 0.14, 1.0],
                LithologyRegime::ColumnarBasalt => [0.68, 0.26, 0.14, 1.0],
                _ => [0.78, 0.33, 0.16, 1.0],
            },
            Self::CSaprolite => match lithology {
                LithologyRegime::GraniteBatholith => [0.64, 0.56, 0.40, 1.0],
                LithologyRegime::AlluvialFloodplain => [0.60, 0.53, 0.39, 1.0],
                _ => [0.56, 0.49, 0.36, 1.0],
            },
            Self::RBedrock => lithology.physical_spec().bedrock_dark_rgba,
        }
    }

    /// Typical horizon bulk density in `kg/m^3` under the specified lithology.
    #[inline]
    pub const fn typical_bulk_density_kg_m3(&self, lithology: LithologyRegime) -> f64 {
        match self {
            Self::OOrganic => 650.0,
            Self::A1Topsoil => 1220.0,
            Self::A2Eluvial => 1440.0,
            Self::B2IlluvialClay => 1580.0,
            Self::CSaprolite => 1880.0,
            Self::RBedrock => lithology.rock_density_kg_m3(),
        }
    }
}

/// Elevation interval for one soil or bedrock horizon within a [`SlgaSixHorizonProfile`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlgaHorizonLayer {
    pub horizon: SlgaSoilHorizonCode,
    pub z_top_m: f64,
    pub z_bottom_m: f64,
    pub thickness_m: f64,
    pub rgba: [f32; 4],
}

/// Monotonic 6-horizon CSIRO SLGA stratigraphic column at a planar coordinate.
///
/// Guarantees across all six horizons `k in 0..6`:
/// - `layers[k].z_top_m >= layers[k].z_bottom_m`
/// - `layers[k].z_bottom_m == layers[k + 1].z_top_m` for `k in 0..5`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlgaSixHorizonProfile {
    pub easting_m: f64,
    pub northing_m: f64,
    pub surface_z_m: f64,
    pub base_z_m: f64,
    pub lithology: LithologyRegime,
    pub layers: [SlgaHorizonLayer; 6],
}

impl SlgaSixHorizonProfile {
    /// Nominal unweathered-to-surface soil/saprolite thicknesses `[O, A1, A2, B2, C]` in metres.
    #[inline]
    pub const fn nominal_regolith_thicknesses_m(lithology: LithologyRegime) -> [f64; 5] {
        match lithology {
            LithologyRegime::GraniteBatholith => [0.05, 0.14, 0.22, 0.45, 1.60],
            LithologyRegime::HawkesburySandstone => [0.04, 0.10, 0.34, 0.28, 0.65],
            LithologyRegime::LimestoneKarst => [0.06, 0.16, 0.12, 0.72, 0.55],
            LithologyRegime::ColumnarBasalt => [0.07, 0.22, 0.14, 0.85, 0.90],
            LithologyRegime::AlluvialFloodplain => [0.08, 0.30, 0.35, 0.95, 1.40],
        }
    }

    /// Evaluates a strictly monotonic 6-horizon SLGA profile at `(easting_m, northing_m)`
    /// given surface elevation `surface_z_m`, terrain slope `slope_ratio`, parent `lithology`,
    /// and bottom floor elevation `cutaway_base_z_m`.
    pub fn evaluate_at(
        easting_m: f64,
        northing_m: f64,
        surface_z_m: f64,
        slope_ratio: f64,
        lithology: LithologyRegime,
        cutaway_base_z_m: f64,
    ) -> Self {
        let surf_z = if surface_z_m.is_finite() {
            surface_z_m
        } else {
            0.0
        };
        let requested_base = if cutaway_base_z_m.is_finite() {
            cutaway_base_z_m
        } else {
            surf_z - 6.0
        };
        let base_z = requested_base.min(surf_z);
        let column_depth = (surf_z - base_z).max(0.0);

        let slope_clean = if slope_ratio.is_finite() {
            slope_ratio.abs()
        } else {
            0.0
        };
        // Steep hillslopes retain thinner organic/soil mantles and shallower saprolite.
        let slope_attenuation = (1.0 - (slope_clean / 1.35).clamp(0.0, 0.82)).clamp(0.18, 1.0);
        let base_thicknesses = Self::nominal_regolith_thicknesses_m(lithology);

        let mut cum_depths = [0.0_f64; 6];
        for i in 0..5 {
            let lateral_wave =
                1.0 + 0.14 * (easting_m * 0.09 + northing_m * 0.07 + (i as f64) * 1.15).sin();
            let t_i = (base_thicknesses[i] * slope_attenuation * lateral_wave).max(0.01);
            cum_depths[i + 1] = cum_depths[i] + t_i;
        }

        // Scale regolith thicknesses proportionally if the cutaway floor sits close to the surface
        // so all six horizons remain monotonically ordered with positive bedrock at the base.
        let regolith_total = cum_depths[5];
        let max_regolith_allowed = column_depth * 0.82;
        if regolith_total > max_regolith_allowed && regolith_total > 1e-9 {
            let scale = max_regolith_allowed / regolith_total;
            for d in &mut cum_depths[1..=5] {
                *d *= scale;
            }
        }

        let mut z_bounds = [surf_z; 7];
        z_bounds[0] = surf_z;
        z_bounds[6] = base_z;
        for i in 1..=5 {
            let candidate = surf_z - cum_depths[i];
            z_bounds[i] = candidate.clamp(base_z, z_bounds[i - 1]);
        }

        let make_layer = |idx: usize| -> SlgaHorizonLayer {
            let horizon = SlgaSoilHorizonCode::ALL[idx];
            let z_top = z_bounds[idx];
            let z_bot = z_bounds[idx + 1];
            SlgaHorizonLayer {
                horizon,
                z_top_m: z_top,
                z_bottom_m: z_bot,
                thickness_m: (z_top - z_bot).max(0.0),
                rgba: horizon.rgba_for_lithology(lithology),
            }
        };

        let layers = [
            make_layer(0),
            make_layer(1),
            make_layer(2),
            make_layer(3),
            make_layer(4),
            make_layer(5),
        ];

        Self {
            easting_m,
            northing_m,
            surface_z_m: surf_z,
            base_z_m: base_z,
            lithology,
            layers,
        }
    }

    /// Verifies monotonic boundary invariants (`z_top >= z_bottom` and exact adjacency).
    pub fn is_monotonic(&self) -> bool {
        for i in 0..6 {
            let layer = &self.layers[i];
            if !layer.z_top_m.is_finite()
                || !layer.z_bottom_m.is_finite()
                || layer.z_top_m < layer.z_bottom_m
            {
                return false;
            }
            if i < 5 && (layer.z_bottom_m - self.layers[i + 1].z_top_m).abs() > 1e-11 {
                return false;
            }
        }
        true
    }
}

/// Index range metadata for one horizon inside a [`SubsurfaceCutawayMesh`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutawayHorizonSlice {
    pub horizon: SlgaSoilHorizonCode,
    pub quad_start: usize,
    pub quad_count: usize,
    pub triangle_index_start: usize,
    pub triangle_index_count: usize,
}

/// Cross-section subsurface mesh along an arbitrary 2D polyline transect with 6 SLGA strata bands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubsurfaceCutawayMesh {
    pub transect_points_xy: Vec<[f64; 2]>,
    pub station_distances_m: Vec<f64>,
    pub profiles: Vec<SlgaSixHorizonProfile>,
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub uvs: Vec<[f64; 2]>,
    pub quads: Vec<[u32; 4]>,
    pub triangle_indices: Vec<u32>,
    pub horizon_slices: Vec<CutawayHorizonSlice>,
}

/// Builds a 6-horizon [`SubsurfaceCutawayMesh`] cross-section along an arbitrary 2D transect polyline
/// `transect_xy`, subdividing each segment into `samples_per_segment` strips and emitting both
/// quad indices and counter-clockwise triangle strip indices.
pub fn build_subsurface_cutaway_along_transect<F>(
    transect_xy: &[[f64; 2]],
    samples_per_segment: usize,
    lithology: LithologyRegime,
    base_z_m: Option<f64>,
    min_bedrock_thickness_m: f64,
    sample_surface_z: F,
) -> SubsurfaceCutawayMesh
where
    F: Fn(f64, f64) -> f64,
{
    if transect_xy.len() < 2 {
        return SubsurfaceCutawayMesh::default();
    }

    let steps = samples_per_segment.max(1);
    let mut sampled_xy: Vec<[f64; 2]> = Vec::with_capacity((transect_xy.len() - 1) * steps + 1);
    let mut station_distances_m = Vec::with_capacity((transect_xy.len() - 1) * steps + 1);
    let mut accum_dist = 0.0_f64;

    for pair in transect_xy.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];
        if !p0[0].is_finite() || !p0[1].is_finite() || !p1[0].is_finite() || !p1[1].is_finite() {
            continue;
        }
        let seg_len = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
        if seg_len < 1e-12 {
            continue;
        }
        let start_step = if sampled_xy.is_empty() { 0 } else { 1 };
        for s in start_step..=steps {
            let t = s as f64 / steps as f64;
            let e = p0[0] + t * (p1[0] - p0[0]);
            let n = p0[1] + t * (p1[1] - p0[1]);
            if let Some(&prev) = sampled_xy.last() {
                accum_dist += (e - prev[0]).hypot(n - prev[1]);
            }
            sampled_xy.push([e, n]);
            station_distances_m.push(accum_dist);
        }
    }

    if sampled_xy.len() < 2 {
        return SubsurfaceCutawayMesh::default();
    }

    let total_len = station_distances_m.last().copied().unwrap_or(1.0).max(1e-6);
    let n_stations = sampled_xy.len();

    let mut surface_zs = Vec::with_capacity(n_stations);
    let mut slopes = Vec::with_capacity(n_stations);
    let mut min_surf_z = f64::INFINITY;

    let grad_eps = 0.5_f64;
    for &[e, n] in &sampled_xy {
        let z = sample_surface_z(e, n);
        let z_clean = if z.is_finite() { z } else { 0.0 };
        if z_clean < min_surf_z {
            min_surf_z = z_clean;
        }
        let dz_de = (sample_surface_z(e + grad_eps, n) - sample_surface_z(e - grad_eps, n))
            / (2.0 * grad_eps);
        let dz_dn = (sample_surface_z(e, n + grad_eps) - sample_surface_z(e, n - grad_eps))
            / (2.0 * grad_eps);
        let slope = if dz_de.is_finite() && dz_dn.is_finite() {
            dz_de.hypot(dz_dn)
        } else {
            0.0
        };
        surface_zs.push(z_clean);
        slopes.push(slope);
    }

    let min_bedrock = if min_bedrock_thickness_m.is_finite() && min_bedrock_thickness_m > 0.0 {
        min_bedrock_thickness_m
    } else {
        4.0
    };
    let resolved_base_z = match base_z_m {
        Some(b) if b.is_finite() => b.min(min_surf_z - 0.1),
        _ => min_surf_z - min_bedrock - 3.5,
    };

    let mut profiles = Vec::with_capacity(n_stations);
    for i in 0..n_stations {
        let [e, n] = sampled_xy[i];
        profiles.push(SlgaSixHorizonProfile::evaluate_at(
            e,
            n,
            surface_zs[i],
            slopes[i],
            lithology,
            resolved_base_z,
        ));
    }

    let mut positions = Vec::with_capacity((n_stations - 1) * 6 * 4);
    let mut normals = Vec::with_capacity((n_stations - 1) * 6 * 4);
    let mut colors = Vec::with_capacity((n_stations - 1) * 6 * 4);
    let mut uvs = Vec::with_capacity((n_stations - 1) * 6 * 4);
    let mut quads = Vec::with_capacity((n_stations - 1) * 6);
    let mut triangle_indices = Vec::with_capacity((n_stations - 1) * 6 * 6);
    let mut horizon_slices = Vec::with_capacity(6);

    let depth_fracs = [0.0_f64, 0.06, 0.16, 0.30, 0.54, 0.78, 1.0];

    for h_idx in 0..6 {
        let quad_start = quads.len();
        let tri_start = triangle_indices.len();
        let horizon = SlgaSoilHorizonCode::ALL[h_idx];
        let v_top = depth_fracs[h_idx];
        let v_bot = depth_fracs[h_idx + 1];

        for s_idx in 0..(n_stations - 1) {
            let p0 = sampled_xy[s_idx];
            let p1 = sampled_xy[s_idx + 1];
            let de = p1[0] - p0[0];
            let dn = p1[1] - p0[1];
            let seg_len = de.hypot(dn);
            if seg_len < 1e-9 {
                continue;
            }
            let tx = de / seg_len;
            let ty = dn / seg_len;
            // Right-hand outward normal in XY plane: fwd x up = (ty, -tx, 0)
            let norm = [ty, -tx, 0.0];

            let l0 = &profiles[s_idx].layers[h_idx];
            let l1 = &profiles[s_idx + 1].layers[h_idx];
            let col = l0.rgba;

            let u0 = station_distances_m[s_idx] / total_len;
            let u1 = station_distances_m[s_idx + 1] / total_len;

            let base_v = positions.len() as u32;
            positions.push([p0[0], p0[1], l0.z_top_m]);
            normals.push(norm);
            colors.push(col);
            uvs.push([u0, v_top]);

            positions.push([p0[0], p0[1], l0.z_bottom_m]);
            normals.push(norm);
            colors.push(col);
            uvs.push([u0, v_bot]);

            positions.push([p1[0], p1[1], l1.z_bottom_m]);
            normals.push(norm);
            colors.push(col);
            uvs.push([u1, v_bot]);

            positions.push([p1[0], p1[1], l1.z_top_m]);
            normals.push(norm);
            colors.push(col);
            uvs.push([u1, v_top]);

            let (i_tl, i_bl, i_br, i_tr) = (base_v, base_v + 1, base_v + 2, base_v + 3);
            quads.push([i_tl, i_bl, i_br, i_tr]);
            triangle_indices.extend_from_slice(&[i_tl, i_bl, i_br, i_tl, i_br, i_tr]);
        }

        horizon_slices.push(CutawayHorizonSlice {
            horizon,
            quad_start,
            quad_count: quads.len() - quad_start,
            triangle_index_start: tri_start,
            triangle_index_count: triangle_indices.len() - tri_start,
        });
    }

    SubsurfaceCutawayMesh {
        transect_points_xy: sampled_xy,
        station_distances_m,
        profiles,
        positions,
        normals,
        colors,
        uvs,
        quads,
        triangle_indices,
        horizon_slices,
    }
}

/// Convenience wrapper generating a 6-horizon [`SubsurfaceCutawayMesh`] directly from a [`DemMillimeterRasterRef`].
pub fn build_subsurface_cutaway_from_dem(
    dem: &DemMillimeterRasterRef<'_>,
    transect_xy: &[[f64; 2]],
    samples_per_segment: usize,
    lithology: LithologyRegime,
    base_z_m: Option<f64>,
    min_bedrock_thickness_m: f64,
) -> SubsurfaceCutawayMesh {
    build_subsurface_cutaway_along_transect(
        transect_xy,
        samples_per_segment,
        lithology,
        base_z_m,
        min_bedrock_thickness_m,
        |e, n| dem.sample_elevation_m(e, n),
    )
}

/// Configuration for generating a [`MultiScaleTerrainSectorMesh`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeomorphSectorConfig {
    pub seed: u64,
    pub lithology: LithologyRegime,
    pub origin_easting_m: f64,
    pub origin_northing_m: f64,
    pub width_m: f64,
    pub length_m: f64,
    pub base_grid_resolution: usize,
    /// Level-of-detail stride exponent (`0` = full resolution, `1` = 1/2, `2` = 1/4, ...).
    pub lod_level: u8,
    pub water_elevation_m: f64,
    pub river_thalweg_amplitude_m: f64,
    pub river_thalweg_wavelength_m: f64,
    pub river_half_width_m: f64,
    pub river_depth_m: f64,
    pub plunge_pool_northing_m: Option<f64>,
    pub plunge_pool_depth_m: f64,
    pub plunge_pool_radius_m: f64,
    pub relief_amplitude_m: f64,
    pub include_cutaway_skirt: bool,
    pub cutaway_base_z_m: Option<f64>,
    pub min_bedrock_thickness_m: f64,
}

impl Default for GeomorphSectorConfig {
    fn default() -> Self {
        Self {
            seed: 0x5441_4C42_494E_474F,
            lithology: LithologyRegime::GraniteBatholith,
            origin_easting_m: 0.0,
            origin_northing_m: 0.0,
            width_m: 128.0,
            length_m: 128.0,
            base_grid_resolution: 64,
            lod_level: 0,
            water_elevation_m: 405.0,
            river_thalweg_amplitude_m: 12.0,
            river_thalweg_wavelength_m: 90.0,
            river_half_width_m: 14.0,
            river_depth_m: 3.6,
            plunge_pool_northing_m: None,
            plunge_pool_depth_m: 2.4,
            plunge_pool_radius_m: 9.0,
            relief_amplitude_m: 14.0,
            include_cutaway_skirt: true,
            cutaway_base_z_m: None,
            min_bedrock_thickness_m: 6.0,
        }
    }
}

/// Detailed geomorphological elevation breakdown at one `(easting_m, northing_m)` location.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeomorphSample {
    pub elevation_m: f64,
    pub thalweg_easting_m: f64,
    pub signed_river_offset_m: f64,
    pub channel_depth_m: f64,
    pub point_bar_lift_m: f64,
    pub plunge_pool_scour_m: f64,
    pub is_submerged: bool,
}

/// Placement descriptor for an imbricated riparian cobble point-bar cluster sample.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CobblePointBarSite {
    pub position_enu_m: [f64; 3],
    pub radius_m: f64,
    pub yaw_rad: f64,
    pub imbrication_pitch_rad: f64,
    pub is_anchor_ledge: bool,
}

/// Vertex and index slice span inside a [`MultiScaleTerrainSectorMesh`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshSliceRange {
    pub vertex_start: usize,
    pub vertex_count: usize,
    pub index_start: usize,
    pub index_count: usize,
}

/// Multi-scale geomorphological terrain mesh with normals, UVs, optional 6-horizon SLGA
/// cutaway skirt, cobble point-bar sites, and bathymetric metrics.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MultiScaleTerrainSectorMesh {
    pub lod_level: u8,
    pub grid_cols: usize,
    pub grid_rows: usize,
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub uvs: Vec<[f64; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub triangle_indices: Vec<u32>,
    pub terrain_slice: MeshSliceRange,
    pub cutaway_skirt_slice: Option<MeshSliceRange>,
    pub cutaway_skirt: Option<SubsurfaceCutawayMesh>,
    pub point_bar_cobble_sites: Vec<CobblePointBarSite>,
    pub water_elevation_m: f64,
    pub min_elevation_m: f64,
    pub max_elevation_m: f64,
    pub thalweg_min_elevation_m: f64,
    pub plunge_pool_min_elevation_m: f64,
}

impl MultiScaleTerrainSectorMesh {
    /// Converts ENU `[f64; 3]` positions to local `[f32; 3]` positions relative to `origin_enu_m`
    /// for single-precision GPU upload without catastrophic cancellation at planetary coordinates.
    pub fn to_local_f32_positions(&self, origin_enu_m: [f64; 3]) -> Vec<[f32; 3]> {
        self.positions
            .iter()
            .map(|p| {
                [
                    (p[0] - origin_enu_m[0]) as f32,
                    (p[1] - origin_enu_m[1]) as f32,
                    (p[2] - origin_enu_m[2]) as f32,
                ]
            })
            .collect()
    }
}

/// Evaluates the meandering river thalweg easting at a given `northing_m`.
#[inline]
pub fn sample_thalweg_easting_m(config: &GeomorphSectorConfig, northing_m: f64) -> f64 {
    let phase = ((config.seed & 0xFFFF) as f64) * 0.001_91;
    let center_e = config.origin_easting_m + 0.5 * config.width_m;
    let wave_len = config.river_thalweg_wavelength_m.max(8.0);
    let k = 2.0 * PI / wave_len;
    let rel_n = northing_m - config.origin_northing_m;
    center_e
        + config.river_thalweg_amplitude_m * (rel_n * k + phase).sin()
        + 0.32 * config.river_thalweg_amplitude_m * (rel_n * 2.0 * k - 0.5 * phase).cos()
}

/// Evaluates second derivative `d2e/dn2` of the meandering river thalweg at `northing_m`.
#[inline]
fn sample_thalweg_second_deriv(config: &GeomorphSectorConfig, northing_m: f64) -> f64 {
    let phase = ((config.seed & 0xFFFF) as f64) * 0.001_91;
    let wave_len = config.river_thalweg_wavelength_m.max(8.0);
    let k = 2.0 * PI / wave_len;
    let rel_n = northing_m - config.origin_northing_m;
    -config.river_thalweg_amplitude_m * k * k * (rel_n * k + phase).sin()
        - 0.32
            * config.river_thalweg_amplitude_m
            * (2.0 * k)
            * (2.0 * k)
            * (rel_n * 2.0 * k - 0.5 * phase).cos()
}

/// Evaluates the multi-scale geomorphological terrain elevation and fluvial features
/// at `(easting_m, northing_m)`.
pub fn sample_geomorph_sector_elevation_m(
    dem: Option<&DemMillimeterRasterRef<'_>>,
    config: &GeomorphSectorConfig,
    easting_m: f64,
    northing_m: f64,
) -> GeomorphSample {
    let thalweg_e = sample_thalweg_easting_m(config, northing_m);
    let signed_dx = easting_m - thalweg_e;
    let dist_river = signed_dx.abs();

    let half_w = config.river_half_width_m.max(1.0);
    let mods = config.lithology.channel_modifiers();

    // Meander bend curvature: positive when curving east (+E), negative when curving west (-E).
    let d2e_dn2 = sample_thalweg_second_deriv(config, northing_m);
    // Outer cut bank has signed_dx * (-d2e_dn2) > 0; inner point-bar has opposite sign.
    let bend_bias = (signed_dx * (-d2e_dn2) * 35.0).clamp(-1.0, 1.0);

    // 1. Primary river channel trough + outer cut-bank scour amplification
    let channel_gaussian = (-((dist_river / half_w).powi(2))).exp();
    let scour_mod = 1.0 + 0.18 * bend_bias.max(0.0);
    let channel_depth = config.river_depth_m * scour_mod * channel_gaussian;

    // 2. Cobble point-bar shelf on inner meander bends (`0.42 * half_w .. 1.05 * half_w`)
    let inner_weight = (0.5 - 0.5 * bend_bias).clamp(0.10, 1.0);
    let bar_ring = (-(((dist_river - 0.68 * half_w) / (0.28 * half_w)).powi(2))).exp();
    let point_bar_lift = mods.cobble_point_bar_aggradation_m * inner_weight * bar_ring;

    // 3. Plunge-pool bathymetric depression along thalweg
    let pool_n = config
        .plunge_pool_northing_m
        .unwrap_or(config.origin_northing_m + 0.5 * config.length_m);
    let pool_e = sample_thalweg_easting_m(config, pool_n);
    let pool_r = (easting_m - pool_e).hypot(northing_m - pool_n);
    let pool_rad = config.plunge_pool_radius_m.max(1.0);
    let plunge_pool_scour = config.plunge_pool_depth_m
        * mods.plunge_pool_scour_factor
        * (-((pool_r / pool_rad).powi(2))).exp();

    // 4. Valley wall mask suppresses fractal/spur noise inside active river bed
    let valley_wall_mask = smoothstep_f64(0.55 * half_w, 1.85 * half_w, dist_river);
    let fbm = fbm_2d(easting_m * 0.032, northing_m * 0.032, 4, config.seed);
    let micro_noise = value_noise_2d(
        easting_m * 0.14,
        northing_m * 0.14,
        config.seed ^ 0xA5A5_5A5A,
    );

    // Lithology-specific structural benches and karst solution fluting on valley walls
    let bench_amp = config.lithology.cliff_step_benching_amplitude_m();
    let wall_dist = (dist_river - 0.75 * half_w).max(0.0);
    let raw_wall =
        (wall_dist / (0.5 * config.width_m.max(10.0))).powf(1.22) * config.relief_amplitude_m;
    let litho_relief = match config.lithology {
        LithologyRegime::HawkesburySandstone | LithologyRegime::ColumnarBasalt => {
            let phase = raw_wall / bench_amp.max(0.5);
            let idx = phase.floor();
            let frac = phase - idx;
            (idx + smoothstep_f64(0.20, 0.80, frac)) * bench_amp
        }
        LithologyRegime::LimestoneKarst => {
            let rillen = mods.karst_solution_fluting_m
                * (easting_m * 0.45 + northing_m * 0.12).sin()
                * valley_wall_mask;
            raw_wall * 1.15 + rillen
        }
        LithologyRegime::GraniteBatholith => {
            raw_wall + 0.35 * bench_amp * (fbm * PI).sin() * valley_wall_mask
        }
        LithologyRegime::AlluvialFloodplain => raw_wall * 0.55,
    };

    let base_surface = if let Some(raster) = dem {
        let center_z = raster.sample_elevation_m(easting_m, northing_m);
        let span = (2.0 * raster.cell_size_m).max(1.0);
        let mean_z = 0.25
            * (raster.sample_elevation_m(easting_m - span, northing_m)
                + raster.sample_elevation_m(easting_m + span, northing_m)
                + raster.sample_elevation_m(easting_m, northing_m - span)
                + raster.sample_elevation_m(easting_m, northing_m + span));
        let high_pass = (center_z - mean_z) * 0.35 * valley_wall_mask;
        center_z
            + high_pass
            + (0.28 * fbm + 0.08 * micro_noise)
                * config.relief_amplitude_m
                * 0.20
                * valley_wall_mask
    } else {
        let v_norm = if config.length_m > 0.0 {
            ((northing_m - config.origin_northing_m) / config.length_m).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let valley_floor_slope = (1.0 - v_norm) * 1.8;
        let gully_wave = ((northing_m - config.origin_northing_m) * 0.16 + 0.4 * fbm).sin();
        let gully_incision = (1.0 - gully_wave.abs()).powi(3) * valley_wall_mask * 1.4;
        config.water_elevation_m
            + 0.75
            + valley_floor_slope
            + litho_relief
            + (1.6 * fbm + 0.45 * micro_noise) * valley_wall_mask
            - gully_incision
    };

    let elevation_m = base_surface - channel_depth + point_bar_lift - plunge_pool_scour;
    GeomorphSample {
        elevation_m,
        thalweg_easting_m: thalweg_e,
        signed_river_offset_m: signed_dx,
        channel_depth_m: channel_depth,
        point_bar_lift_m: point_bar_lift,
        plunge_pool_scour_m: plunge_pool_scour,
        is_submerged: elevation_m < config.water_elevation_m,
    }
}

/// Builds a LOD-stepped [`MultiScaleTerrainSectorMesh`] with upward ENU normals, UVs,
/// river channel / cobble point-bar / plunge-pool bathymetric sculpting, and an optional
/// 6-horizon CSIRO SLGA cutaway skirt along the south border.
pub fn build_geomorph_sector_mesh(
    dem: Option<&DemMillimeterRasterRef<'_>>,
    config: &GeomorphSectorConfig,
) -> MultiScaleTerrainSectorMesh {
    let lod_step = 1usize << (config.lod_level.min(6) as usize);
    let grid_cols = (config.base_grid_resolution.max(2) / lod_step).max(2);
    let grid_rows = (config.base_grid_resolution.max(2) / lod_step).max(2);

    let width_m = if config.width_m.is_finite() && config.width_m > 0.0 {
        config.width_m
    } else {
        64.0
    };
    let length_m = if config.length_m.is_finite() && config.length_m > 0.0 {
        config.length_m
    } else {
        64.0
    };

    let v_count = (grid_cols + 1) * (grid_rows + 1);
    let mut positions = Vec::with_capacity(v_count);
    let mut normals = Vec::with_capacity(v_count);
    let mut uvs = Vec::with_capacity(v_count);
    let mut colors = Vec::with_capacity(v_count);
    let mut triangle_indices = Vec::with_capacity(grid_cols * grid_rows * 6);

    let spec = config.lithology.physical_spec();
    let eps = (width_m.min(length_m) / grid_cols as f64 * 0.25).clamp(0.1, 1.0);

    let mut min_elev = f64::INFINITY;
    let mut max_elev = f64::NEG_INFINITY;
    let mut thalweg_min = f64::INFINITY;
    let mut plunge_pool_min = f64::INFINITY;

    let pool_n = config
        .plunge_pool_northing_m
        .unwrap_or(config.origin_northing_m + 0.5 * length_m);
    let pool_e = sample_thalweg_easting_m(config, pool_n);
    let pool_rad = config.plunge_pool_radius_m.max(1.0);

    for r in 0..=grid_rows {
        let v = r as f64 / grid_rows as f64;
        let northing = config.origin_northing_m + v * length_m;
        for c in 0..=grid_cols {
            let u = c as f64 / grid_cols as f64;
            let easting = config.origin_easting_m + u * width_m;

            let sample = sample_geomorph_sector_elevation_m(dem, config, easting, northing);
            let z = sample.elevation_m;
            if z < min_elev {
                min_elev = z;
            }
            if z > max_elev {
                max_elev = z;
            }
            if sample.signed_river_offset_m.abs() <= config.river_half_width_m * 0.5
                && z < thalweg_min
            {
                thalweg_min = z;
            }
            if (easting - pool_e).hypot(northing - pool_n) <= pool_rad && z < plunge_pool_min {
                plunge_pool_min = z;
            }

            let z_e_pos = sample_geomorph_sector_elevation_m(dem, config, easting + eps, northing)
                .elevation_m;
            let z_e_neg = sample_geomorph_sector_elevation_m(dem, config, easting - eps, northing)
                .elevation_m;
            let z_n_pos = sample_geomorph_sector_elevation_m(dem, config, easting, northing + eps)
                .elevation_m;
            let z_n_neg = sample_geomorph_sector_elevation_m(dem, config, easting, northing - eps)
                .elevation_m;

            let dz_de = (z_e_pos - z_e_neg) / (2.0 * eps);
            let dz_dn = (z_n_pos - z_n_neg) / (2.0 * eps);
            let nlen = (dz_de * dz_de + dz_dn * dz_dn + 1.0).sqrt().max(1e-12);
            let norm = [-dz_de / nlen, -dz_dn / nlen, 1.0 / nlen];
            let slope = 1.0 - norm[2];

            let col = classify_terrain_rgba(
                z,
                config.water_elevation_m,
                slope,
                sample.point_bar_lift_m,
                &spec,
                easting,
                northing,
                config.seed,
            );

            positions.push([easting, northing, z]);
            normals.push(norm);
            uvs.push([u, v]);
            colors.push(col);
        }
    }

    let stride = grid_cols + 1;
    for r in 0..grid_rows {
        for c in 0..grid_cols {
            let i00 = (r * stride + c) as u32;
            let i10 = (r * stride + c + 1) as u32;
            let i01 = ((r + 1) * stride + c) as u32;
            let i11 = ((r + 1) * stride + c + 1) as u32;
            // Counter-clockwise winding viewed from +Z Up: (i00, i10, i11) and (i00, i11, i01)
            triangle_indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
        }
    }

    let terrain_slice = MeshSliceRange {
        vertex_start: 0,
        vertex_count: positions.len(),
        index_start: 0,
        index_count: triangle_indices.len(),
    };

    // Sample clustered imbricated point-bar cobble sites on inner meander bends
    let mut point_bar_cobble_sites = Vec::new();
    let bar_clusters = 12usize;
    let cobble_base_r = spec.channel_modifiers.median_cobble_diameter_m * 0.5;
    for c_idx in 0..bar_clusters {
        let t = (c_idx as f64 + 0.5) / bar_clusters as f64;
        let nc = config.origin_northing_m + t * length_m;
        let te = sample_thalweg_easting_m(config, nc);
        let d2e = sample_thalweg_second_deriv(config, nc);
        // Inner bend lies toward the center of curvature (same sign as d2e_dn2)
        let inner_sign = if d2e >= 0.0 { 1.0 } else { -1.0 };
        let ec = te + inner_sign * config.river_half_width_m * 0.68;

        let stones = 6 + (c_idx % 4);
        for s in 0..stones {
            let h0 = hash21_f64((c_idx * 13 + s) as f64, config.seed as f64);
            let h1 = hash21_f64((c_idx * 29 + s * 7) as f64, (config.seed ^ 0x5555) as f64);
            let ang = (s as f64) * 2.399_963;
            let spread = config.river_half_width_m * (0.08 + 0.20 * h0.sqrt());
            let se = (ec + ang.cos() * spread * 0.85)
                .clamp(config.origin_easting_m, config.origin_easting_m + width_m);
            let sn = (nc + ang.sin() * spread * 1.15).clamp(
                config.origin_northing_m,
                config.origin_northing_m + length_m,
            );
            let sample = sample_geomorph_sector_elevation_m(dem, config, se, sn);
            if sample.elevation_m <= config.water_elevation_m + 1.25 {
                let is_anchor = s == 0;
                let radius = if is_anchor {
                    cobble_base_r * (1.8 + 0.8 * h1)
                } else {
                    cobble_base_r * (0.65 + 0.75 * h1)
                };
                point_bar_cobble_sites.push(CobblePointBarSite {
                    position_enu_m: [se, sn, sample.elevation_m],
                    radius_m: radius,
                    yaw_rad: ang,
                    imbrication_pitch_rad: 0.14,
                    is_anchor_ledge: is_anchor,
                });
            }
        }
    }

    // Optional 6-horizon CSIRO SLGA cutaway skirt along the south boundary (`northing = origin_northing_m`)
    let (cutaway_skirt, cutaway_skirt_slice) = if config.include_cutaway_skirt {
        let south_transect = [
            [config.origin_easting_m, config.origin_northing_m],
            [config.origin_easting_m + width_m, config.origin_northing_m],
        ];
        let skirt = build_subsurface_cutaway_along_transect(
            &south_transect,
            grid_cols,
            config.lithology,
            config.cutaway_base_z_m,
            config.min_bedrock_thickness_m,
            |e, n| sample_geomorph_sector_elevation_m(dem, config, e, n).elevation_m,
        );
        let v_start = positions.len();
        let i_start = triangle_indices.len();
        let v_offset = v_start as u32;
        positions.extend_from_slice(&skirt.positions);
        normals.extend_from_slice(&skirt.normals);
        uvs.extend_from_slice(&skirt.uvs);
        colors.extend_from_slice(&skirt.colors);
        for &idx in &skirt.triangle_indices {
            triangle_indices.push(v_offset + idx);
        }
        let slice = MeshSliceRange {
            vertex_start: v_start,
            vertex_count: skirt.positions.len(),
            index_start: i_start,
            index_count: skirt.triangle_indices.len(),
        };
        (Some(skirt), Some(slice))
    } else {
        (None, None)
    };

    MultiScaleTerrainSectorMesh {
        lod_level: config.lod_level,
        grid_cols,
        grid_rows,
        positions,
        normals,
        uvs,
        colors,
        triangle_indices,
        terrain_slice,
        cutaway_skirt_slice,
        cutaway_skirt,
        point_bar_cobble_sites,
        water_elevation_m: config.water_elevation_m,
        min_elevation_m: min_elev,
        max_elevation_m: max_elev,
        thalweg_min_elevation_m: if thalweg_min.is_finite() {
            thalweg_min
        } else {
            min_elev
        },
        plunge_pool_min_elevation_m: if plunge_pool_min.is_finite() {
            plunge_pool_min
        } else {
            min_elev
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn classify_terrain_rgba(
    z: f64,
    water_z: f64,
    slope: f64,
    point_bar_lift: f64,
    spec: &LithologyPhysicalSpec,
    e: f64,
    n: f64,
    seed: u64,
) -> [f32; 4] {
    let dist_water = z - water_z;
    let n_var = (0.92 + 0.08 * value_noise_2d(e * 0.18, n * 0.18, seed)) as f32;

    if dist_water < -0.45 {
        let depth_atten = (1.0 - ((-dist_water - 0.45) * 0.14).clamp(0.0, 0.50)) as f32;
        [
            0.36 * depth_atten,
            0.34 * depth_atten,
            0.28 * depth_atten,
            1.0,
        ]
    } else if dist_water < 0.55 || point_bar_lift > 0.22 {
        let wet_t = smoothstep_f64(-0.45, 0.55, dist_water) as f32;
        let damp = 0.74 + 0.26 * wet_t;
        [
            spec.shingle_sand_rgba[0] * damp * n_var,
            spec.shingle_sand_rgba[1] * damp * n_var,
            spec.shingle_sand_rgba[2] * damp * n_var,
            1.0,
        ]
    } else if slope > 0.25 {
        let rock_t = smoothstep_f64(0.25, 0.44, slope) as f32;
        let strata = (0.5 + 0.5 * (z * 1.4).sin()) as f32;
        let rk = [
            spec.bedrock_dark_rgba[0] * (1.0 - strata) + spec.bedrock_light_rgba[0] * strata,
            spec.bedrock_dark_rgba[1] * (1.0 - strata) + spec.bedrock_light_rgba[1] * strata,
            spec.bedrock_dark_rgba[2] * (1.0 - strata) + spec.bedrock_light_rgba[2] * strata,
        ];
        [
            spec.dry_loam_rgba[0] * n_var * (1.0 - rock_t) + rk[0] * rock_t,
            spec.dry_loam_rgba[1] * n_var * (1.0 - rock_t) + rk[1] * rock_t,
            spec.dry_loam_rgba[2] * n_var * (1.0 - rock_t) + rk[2] * rock_t,
            1.0,
        ]
    } else if dist_water < 2.2 {
        let bank_t = smoothstep_f64(0.55, 2.2, dist_water) as f32;
        [
            (spec.shingle_sand_rgba[0] * 0.8 * (1.0 - bank_t)
                + spec.moist_riparian_rgba[0] * bank_t)
                * n_var,
            (spec.shingle_sand_rgba[1] * 0.8 * (1.0 - bank_t)
                + spec.moist_riparian_rgba[1] * bank_t)
                * n_var,
            (spec.shingle_sand_rgba[2] * 0.8 * (1.0 - bank_t)
                + spec.moist_riparian_rgba[2] * bank_t)
                * n_var,
            1.0,
        ]
    } else {
        let dry_t = smoothstep_f64(2.2, 8.0, dist_water) as f32;
        [
            (spec.moist_riparian_rgba[0] * (1.0 - dry_t) + spec.dry_loam_rgba[0] * dry_t) * n_var,
            (spec.moist_riparian_rgba[1] * (1.0 - dry_t) + spec.dry_loam_rgba[1] * dry_t) * n_var,
            (spec.moist_riparian_rgba[2] * (1.0 - dry_t) + spec.dry_loam_rgba[2] * dry_t) * n_var,
            1.0,
        ]
    }
}

#[inline]
fn smoothstep_f64(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hash21_f64(x: f64, y: f64) -> f64 {
    let p3x = (x * 0.1031).fract();
    let p3y = (y * 0.1030).fract();
    let p3z = (x * 0.0973 + y * 0.1099).fract();
    let dot = p3x * (p3y + 33.33) + p3y * (p3z + 33.33) + p3z * (p3x + 33.33);
    ((p3x + p3y + dot) * (p3z + dot)).fract().abs()
}

#[inline]
fn lattice_hash(ix: i64, iy: i64, seed: u64) -> f64 {
    let mut h = (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (iy as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ seed.wrapping_mul(0x94D0_49BB_1331_11EB);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    let unit = ((h >> 11) as f64) / ((1u64 << 53) as f64);
    unit * 2.0 - 1.0
}

fn value_noise_2d(x: f64, y: f64, seed: u64) -> f64 {
    let ix = x.floor() as i64;
    let iy = y.floor() as i64;
    let fx = x - (ix as f64);
    let fy = y - (iy as f64);
    let ux = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
    let uy = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);

    let v00 = lattice_hash(ix, iy, seed);
    let v10 = lattice_hash(ix + 1, iy, seed);
    let v01 = lattice_hash(ix, iy + 1, seed);
    let v11 = lattice_hash(ix + 1, iy + 1, seed);

    let x0 = v00 + ux * (v10 - v00);
    let x1 = v01 + ux * (v11 - v01);
    x0 + uy * (x1 - x0)
}

fn fbm_2d(x: f64, y: f64, octaves: usize, seed: u64) -> f64 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for oct in 0..octaves {
        sum += amp * value_noise_2d(x * freq, y * freq, seed ^ ((oct as u64) * 0x517C_C1B7));
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dem_le_i32_decoding_and_bilinear_continuity() {
        // Construct a 5x5 tilted plane z(e, n) = 100.0 + 2.0 * (e - 1000) + 3.0 * (n - 2000),
        // with one negative cell tested separately.
        let width = 5usize;
        let height = 5usize;
        let cell_size_m = 10.0;
        let origin_e = 1000.0;
        let origin_n = 2000.0;

        let mut elev_m = Vec::with_capacity(width * height);
        for row in 0..height {
            for col in 0..width {
                let dx = (col as f64) * cell_size_m;
                let dy = (row as f64) * cell_size_m;
                elev_m.push(100.0 + 2.0 * dx + 3.0 * dy);
            }
        }
        let bytes = encode_elevations_m_to_le_mm(&elev_m);
        let dem =
            DemMillimeterRasterRef::new(&bytes, width, height, cell_size_m, origin_e, origin_n);
        assert!(dem.is_valid());

        // Exact grid node match: col=2 (dx=20), row=3 (dy=30) -> 100 + 40 + 90 = 230.0 m
        assert_eq!(dem.cell_elevation_mm(2, 3), Some(230_000));
        assert!((dem.cell_elevation_m(2, 3).unwrap() - 230.0).abs() < 1e-9);

        // Bilinear interpolation on a linear plane must be exact at arbitrary interior point
        let sample_e = origin_e + 13.7;
        let sample_n = origin_n + 26.4;
        let expected_z = 100.0 + 2.0 * 13.7 + 3.0 * 26.4;
        let got_z = dem.sample_elevation_m(sample_e, sample_n);
        assert!(
            (got_z - expected_z).abs() < 1e-6,
            "Bilinear mismatch: got {got_z}, expected {expected_z}"
        );

        // Continuity across cell edge (e = origin_e + 20.0)
        let left_z = dem.sample_elevation_m(origin_e + 20.0 - 1e-6, origin_n + 15.0);
        let right_z = dem.sample_elevation_m(origin_e + 20.0 + 1e-6, origin_n + 15.0);
        assert!((left_z - right_z).abs() < 1e-4);

        // Surface normal on z = 100 + 2e + 3n should be [-2, -3, 1] / sqrt(14)
        let norm = dem.sample_normal(sample_e, sample_n);
        let inv_s14 = 1.0 / 14.0_f64.sqrt();
        assert!((norm[0] - (-2.0 * inv_s14)).abs() < 1e-6);
        assert!((norm[1] - (-3.0 * inv_s14)).abs() < 1e-6);
        assert!((norm[2] - inv_s14).abs() < 1e-6);

        // Negative elevation LE decoding check
        let neg_bytes = encode_elevations_m_to_le_mm(&[-12.345, 0.0, 5.5, 10.0]);
        let neg_dem = DemMillimeterRasterRef::new(&neg_bytes, 2, 2, 1.0, 0.0, 0.0);
        assert_eq!(neg_dem.cell_elevation_mm(0, 0), Some(-12_345));
        assert!((neg_dem.cell_elevation_m(0, 0).unwrap() - (-12.345)).abs() < 1e-9);

        // Truncated buffer safely returns None / invalid without panic
        let trunc = DemMillimeterRasterRef::new(
            &bytes[..10],
            width,
            height,
            cell_size_m,
            origin_e,
            origin_n,
        );
        assert!(!trunc.is_valid());
        assert_eq!(trunc.try_sample_elevation_m(origin_e, origin_n), None);
    }

    #[test]
    fn test_analytical_valley_ridge_dem_and_demgrid_bridge() {
        let owned = generate_analytical_valley_ridge_dem(
            32,
            32,
            4.0,
            500_000.0,
            6_060_000.0,
            405.5,
            LithologyRegime::GraniteBatholith,
            42,
        );
        let dem = owned.as_ref();
        assert!(dem.is_valid());
        let mid_z = dem.sample_elevation_m(500_000.0 + 62.0, 6_060_000.0 + 62.0);
        let wall_z = dem.sample_elevation_m(500_000.0 + 4.0, 6_060_000.0 + 62.0);
        assert!(
            wall_z > mid_z,
            "Valley ridge should rise above thalweg: wall={wall_z}, mid={mid_z}"
        );

        let grid = dem
            .to_dem_grid_top_down()
            .expect("DemGrid conversion failed");
        assert_eq!(grid.width, 32);
        assert_eq!(grid.height, 32);
    }

    #[test]
    fn test_lithology_regime_properties() {
        for regime in LithologyRegime::ALL {
            let spec = regime.physical_spec();
            assert!(spec.rock_density_kg_m3 > 1500.0);
            assert!(spec.joint_spacing_m > 0.1);
            assert!(spec.cliff_step_benching_amplitude_m > 0.0);
            assert!(spec.talus_angle_of_repose_deg > 20.0 && spec.talus_angle_of_repose_deg < 45.0);
            assert!(spec.channel_modifiers.plunge_pool_scour_factor > 0.5);
            assert!(spec.channel_modifiers.cobble_point_bar_aggradation_m > 0.1);
        }
        assert!(
            LithologyRegime::HawkesburySandstone.cliff_step_benching_amplitude_m()
                > LithologyRegime::AlluvialFloodplain.cliff_step_benching_amplitude_m()
        );
        assert!(
            LithologyRegime::LimestoneKarst
                .channel_modifiers()
                .karst_solution_fluting_m
                > LithologyRegime::GraniteBatholith
                    .channel_modifiers()
                    .karst_solution_fluting_m
        );
    }

    #[test]
    fn test_slga_six_horizon_monotonicity_across_lithologies() {
        let lithologies = [
            LithologyRegime::GraniteBatholith,
            LithologyRegime::HawkesburySandstone,
            LithologyRegime::LimestoneKarst,
        ];
        let slopes = [0.0, 0.35, 1.15];
        let base_zs = [400.0, 449.2]; // normal deep column and shallow 0.8m column

        for &lith in &lithologies {
            for &slope in &slopes {
                for &base_z in &base_zs {
                    let prof =
                        SlgaSixHorizonProfile::evaluate_at(120.0, 85.0, 450.0, slope, lith, base_z);
                    assert!(
                        prof.is_monotonic(),
                        "Monotonicity violated for {:?}, slope={slope}, base={base_z}",
                        lith
                    );
                    assert_eq!(prof.layers[0].horizon, SlgaSoilHorizonCode::OOrganic);
                    assert_eq!(prof.layers[5].horizon, SlgaSoilHorizonCode::RBedrock);
                    assert!((prof.layers[0].z_top_m - 450.0).abs() < 1e-9);
                    assert!((prof.layers[5].z_bottom_m - base_z).abs() < 1e-9);
                    for layer in &prof.layers {
                        assert!(layer.z_top_m >= layer.z_bottom_m);
                        assert!(layer.thickness_m >= 0.0);
                    }
                }
            }
        }
    }

    #[test]
    fn test_subsurface_cutaway_along_diagonal_transect() {
        let owned = generate_analytical_valley_ridge_dem(
            32,
            32,
            4.0,
            0.0,
            0.0,
            410.0,
            LithologyRegime::HawkesburySandstone,
            99,
        );
        let dem = owned.as_ref();
        let transect = [[8.0, 12.0], [64.0, 56.0], [118.0, 110.0]];
        let cutaway = build_subsurface_cutaway_from_dem(
            &dem,
            &transect,
            10,
            LithologyRegime::HawkesburySandstone,
            Some(395.0),
            5.0,
        );

        assert_eq!(cutaway.horizon_slices.len(), 6);
        assert_eq!(cutaway.positions.len(), cutaway.normals.len());
        assert_eq!(cutaway.positions.len(), cutaway.colors.len());
        assert_eq!(cutaway.positions.len(), cutaway.uvs.len());
        assert!(!cutaway.quads.is_empty());
        assert_eq!(cutaway.triangle_indices.len(), cutaway.quads.len() * 6);

        for prof in &cutaway.profiles {
            assert!(prof.is_monotonic());
        }
        for &idx in &cutaway.triangle_indices {
            assert!((idx as usize) < cutaway.positions.len());
        }
        for n in &cutaway.normals {
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-9);
            assert!(n[2].abs() < 1e-12);
        }
    }

    #[test]
    fn test_multiscale_terrain_sector_lod_and_bathymetry() {
        let owned = generate_analytical_valley_ridge_dem(
            40,
            40,
            3.5,
            0.0,
            0.0,
            405.5,
            LithologyRegime::LimestoneKarst,
            7,
        );
        let dem = owned.as_ref();

        let cfg0 = GeomorphSectorConfig {
            lithology: LithologyRegime::LimestoneKarst,
            base_grid_resolution: 32,
            lod_level: 0,
            water_elevation_m: 405.0,
            include_cutaway_skirt: true,
            ..Default::default()
        };
        let cfg1 = GeomorphSectorConfig {
            lod_level: 1,
            ..cfg0.clone()
        };
        let cfg2 = GeomorphSectorConfig {
            lod_level: 2,
            ..cfg0.clone()
        };

        let m0 = build_geomorph_sector_mesh(Some(&dem), &cfg0);
        let m1 = build_geomorph_sector_mesh(Some(&dem), &cfg1);
        let m2 = build_geomorph_sector_mesh(Some(&dem), &cfg2);

        assert!(m0.terrain_slice.vertex_count > m1.terrain_slice.vertex_count);
        assert!(m1.terrain_slice.vertex_count > m2.terrain_slice.vertex_count);
        assert!(m0.terrain_slice.index_count > m1.terrain_slice.index_count);
        assert!(m0.cutaway_skirt_slice.is_some());
        assert!(m0.cutaway_skirt.is_some());
        assert!(!m0.point_bar_cobble_sites.is_empty());

        // Bathymetric channel and plunge pool dip cleanly below water level
        assert!(m0.thalweg_min_elevation_m < cfg0.water_elevation_m);
        assert!(m0.plunge_pool_min_elevation_m <= m0.thalweg_min_elevation_m);

        // Verify terrain vertex normals point upward (+Z) and indices stay in bounds
        for i in 0..m0.terrain_slice.vertex_count {
            let n = m0.normals[i];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-6);
            assert!(n[2] > 0.0);
        }
        for &idx in &m0.triangle_indices {
            assert!((idx as usize) < m0.positions.len());
        }
    }
}
