//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Cubic Hermite 3D corridor alignment splines, civil cross-section benching,
//! prismoidal cut-and-fill earthworks mass-haul balance, thalweg culvert detection,
//! and instance-ready (`AREF`/`INST`) corridor actor placement in East-North-Up (ENU) coordinates.
//!
//! Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
//! and Informatics Fiduciary duties ensuring scientific precision and geographic accuracy.

use crate::corridor_geomorphology::{DemMillimeterRasterRef, LithologyRegime};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// 3D Hermite alignment control waypoint in ENU metres `[easting_m, northing_m, elevation_m]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorWaypoint {
    pub position_enu_m: [f64; 3],
    pub tangent_enu_m: [f64; 3],
}

impl CorridorWaypoint {
    #[inline]
    pub const fn new(position_enu_m: [f64; 3], tangent_enu_m: [f64; 3]) -> Self {
        Self {
            position_enu_m,
            tangent_enu_m,
        }
    }
}

/// Geometric alignment and superelevation design parameters for a [`CubicHermiteCorridorSpline`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorSplineConfig {
    /// Design vehicle speed in metres per second (default `22.22 m/s` ~ `80 km/h`).
    pub design_speed_mps: f64,
    /// Maximum crossfall superelevation ratio `tan(bank)` (default `0.08` = 8%).
    pub max_superelevation_rate: f64,
    /// Maximum design side-friction demand factor (default `0.14`).
    pub side_friction_max: f64,
    /// Gravitational acceleration in `m/s^2` (default `9.80665`).
    pub gravity_mps2: f64,
    /// Number of Gauss-Legendre arc-length table subdivisions per Hermite segment (default `64`).
    pub lut_steps_per_segment: usize,
}

impl Default for CorridorSplineConfig {
    fn default() -> Self {
        Self {
            design_speed_mps: 22.22,
            max_superelevation_rate: 0.08,
            side_friction_max: 0.14,
            gravity_mps2: 9.80665,
            lut_steps_per_segment: 64,
        }
    }
}

/// Evaluated kinematic and geometric state at a station along [`CubicHermiteCorridorSpline`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorSplineSample {
    pub arc_length_m: f64,
    pub segment_index: usize,
    pub local_u: f64,
    pub position_enu_m: [f64; 3],
    pub first_derivative: [f64; 3],
    pub second_derivative: [f64; 3],
    pub tangent_unit: [f64; 3],
    pub horizontal_tangent_unit: [f64; 2],
    /// Horizontal right-hand lateral unit vector `[ty, -tx]` perpendicular to travel direction.
    pub horizontal_right_unit: [f64; 2],
    /// Longitudinal grade `dz / ds_xy`.
    pub grade_ratio: f64,
    /// Signed plan curvature in `m^-1` (positive = curving left/CCW, negative = curving right/CW).
    pub horizontal_curvature_inv_m: f64,
    /// 3D Frenet-Serret curvature in `m^-1`.
    pub curvature_3d_inv_m: f64,
    /// Design superelevation crossfall ratio `e = tan(bank)`.
    pub superelevation_rate: f64,
    /// Superelevation bank angle in radians (positive raises the right/outer edge on a left turn).
    pub superelevation_bank_rad: f64,
}

/// Piecewise cubic Hermite 3D corridor centerline spline with exact Gauss-Legendre arc-length
/// parameterization, plan/3D curvature, and highway superelevation banking.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CubicHermiteCorridorSpline {
    waypoints: Vec<CorridorWaypoint>,
    config: CorridorSplineConfig,
    lut_steps_per_segment: usize,
    lut_arc_lengths_m: Vec<f64>,
    total_arc_length_m: f64,
}

impl CubicHermiteCorridorSpline {
    /// Constructs a validated [`CubicHermiteCorridorSpline`] from explicit 3D waypoints and tangents.
    pub fn new(
        waypoints: Vec<CorridorWaypoint>,
        config: CorridorSplineConfig,
    ) -> Result<Self, String> {
        if waypoints.len() < 2 {
            return Err("Corridor spline requires at least 2 waypoints".into());
        }
        for (i, wp) in waypoints.iter().enumerate() {
            if !wp.position_enu_m.iter().all(|v| v.is_finite())
                || !wp.tangent_enu_m.iter().all(|v| v.is_finite())
            {
                return Err(format!(
                    "Waypoint {i} contains non-finite coordinates or tangents"
                ));
            }
        }
        if !config.design_speed_mps.is_finite()
            || config.design_speed_mps < 0.0
            || !config.max_superelevation_rate.is_finite()
            || config.max_superelevation_rate < 0.0
            || !config.side_friction_max.is_finite()
            || config.side_friction_max < 0.0
            || !config.gravity_mps2.is_finite()
            || config.gravity_mps2 <= 0.0
        {
            return Err("Invalid corridor spline configuration parameters".into());
        }

        let steps = config.lut_steps_per_segment.max(8);
        let num_segs = waypoints.len() - 1;
        let mut lut_arc_lengths_m = Vec::with_capacity(num_segs * steps + 1);
        lut_arc_lengths_m.push(0.0);

        let mut accum_s = 0.0_f64;
        for seg_idx in 0..num_segs {
            let p0 = waypoints[seg_idx];
            let p1 = waypoints[seg_idx + 1];
            let mut seg_len = 0.0_f64;
            for step in 0..steps {
                let ua = step as f64 / steps as f64;
                let ub = (step + 1) as f64 / steps as f64;
                let ds = integrate_segment_arc_length(&p0, &p1, ua, ub);
                accum_s += ds;
                seg_len += ds;
                lut_arc_lengths_m.push(accum_s);
            }
            if seg_len < 1e-6 {
                return Err(format!(
                    "Corridor segment {seg_idx} has near-zero arc length"
                ));
            }
        }

        Ok(Self {
            waypoints,
            config,
            lut_steps_per_segment: steps,
            lut_arc_lengths_m,
            total_arc_length_m: accum_s,
        })
    }

    /// Constructs a smooth $C^1$ [`CubicHermiteCorridorSpline`] from 3D positions using Catmull-Rom
    /// interior tangents and chord endpoint tangents.
    pub fn from_positions(
        positions_enu_m: &[[f64; 3]],
        config: CorridorSplineConfig,
    ) -> Result<Self, String> {
        let n = positions_enu_m.len();
        if n < 2 {
            return Err("Corridor spline requires at least 2 positions".into());
        }
        let mut waypoints = Vec::with_capacity(n);
        for i in 0..n {
            let t = if i == 0 {
                sub3(positions_enu_m[1], positions_enu_m[0])
            } else if i + 1 == n {
                sub3(positions_enu_m[n - 1], positions_enu_m[n - 2])
            } else {
                scale3(sub3(positions_enu_m[i + 1], positions_enu_m[i - 1]), 0.5)
            };
            waypoints.push(CorridorWaypoint::new(positions_enu_m[i], t));
        }
        Self::new(waypoints, config)
    }

    /// Total 3D arc length of the corridor spline in metres.
    #[inline]
    pub fn total_arc_length_m(&self) -> f64 {
        self.total_arc_length_m
    }

    /// Number of cubic Hermite segments.
    #[inline]
    pub fn segment_count(&self) -> usize {
        self.waypoints.len() - 1
    }

    #[inline]
    pub fn waypoints(&self) -> &[CorridorWaypoint] {
        &self.waypoints
    }

    #[inline]
    pub fn config(&self) -> CorridorSplineConfig {
        self.config
    }

    /// Returns a vertically shifted copy of this spline with every waypoint elevation offset by
    /// `delta_z_m` metres (useful for cut/fill grade-line balancing).
    pub fn with_vertical_offset(&self, delta_z_m: f64) -> Self {
        let mut shifted = self.clone();
        if delta_z_m.is_finite() {
            for wp in &mut shifted.waypoints {
                wp.position_enu_m[2] += delta_z_m;
            }
        }
        shifted
    }

    /// Evaluates the spline on segment `seg_idx` at local parameter `u` in `[0, 1]`.
    pub fn sample_segment(&self, seg_idx: usize, u: f64) -> CorridorSplineSample {
        let last_seg = self.waypoints.len() - 2;
        let seg = seg_idx.min(last_seg);
        let uu = u.clamp(0.0, 1.0);
        let p0 = &self.waypoints[seg];
        let p1 = &self.waypoints[seg + 1];

        let pos = eval_hermite_pos(p0, p1, uu);
        let d1 = eval_hermite_d1(p0, p1, uu);
        let d2 = eval_hermite_d2(p0, p1, uu);

        let speed_3d = norm3(d1);
        let tangent_unit = if speed_3d > 1e-12 {
            scale3(d1, 1.0 / speed_3d)
        } else {
            [1.0, 0.0, 0.0]
        };

        let speed_xy = d1[0].hypot(d1[1]);
        let (hx, hy) = if speed_xy > 1e-12 {
            (d1[0] / speed_xy, d1[1] / speed_xy)
        } else {
            (1.0, 0.0)
        };
        let horizontal_tangent_unit = [hx, hy];
        let horizontal_right_unit = [hy, -hx];
        let grade_ratio = if speed_xy > 1e-12 {
            d1[2] / speed_xy
        } else {
            0.0
        };

        let horizontal_curvature_inv_m = if speed_xy > 1e-9 {
            (d1[0] * d2[1] - d1[1] * d2[0]) / speed_xy.powi(3)
        } else {
            0.0
        };

        let cross_d1_d2 = cross3(d1, d2);
        let curvature_3d_inv_m = if speed_3d > 1e-9 {
            norm3(cross_d1_d2) / speed_3d.powi(3)
        } else {
            0.0
        };

        let e_max = self.config.max_superelevation_rate.max(0.0);
        let f_max = self.config.side_friction_max.max(0.0);
        let superelevation_rate = if e_max > 0.0 && (e_max + f_max) > 1e-9 {
            let demand = (self.config.design_speed_mps
                * self.config.design_speed_mps
                * horizontal_curvature_inv_m)
                / self.config.gravity_mps2;
            let share = e_max / (e_max + f_max);
            (share * demand).clamp(-e_max, e_max)
        } else {
            0.0
        };
        let superelevation_bank_rad = superelevation_rate.atan();

        let base_lut_idx = seg * self.lut_steps_per_segment;
        let arc_length_m = if uu <= 0.0 {
            self.lut_arc_lengths_m[base_lut_idx]
        } else if uu >= 1.0 {
            self.lut_arc_lengths_m[base_lut_idx + self.lut_steps_per_segment]
        } else {
            let steps = self.lut_steps_per_segment as f64;
            let scaled = uu * steps;
            let sub = (scaled.floor() as usize).min(self.lut_steps_per_segment - 1);
            let ua = sub as f64 / steps;
            self.lut_arc_lengths_m[base_lut_idx + sub]
                + integrate_segment_arc_length(p0, p1, ua, uu)
        };

        CorridorSplineSample {
            arc_length_m,
            segment_index: seg,
            local_u: uu,
            position_enu_m: pos,
            first_derivative: d1,
            second_derivative: d2,
            tangent_unit,
            horizontal_tangent_unit,
            horizontal_right_unit,
            grade_ratio,
            horizontal_curvature_inv_m,
            curvature_3d_inv_m,
            superelevation_rate,
            superelevation_bank_rad,
        }
    }

    /// Evaluates the corridor spline at a target 3D arc length `arc_length_m` in `[0, total_arc_length_m]`.
    pub fn sample_at_arc_length(&self, arc_length_m: f64) -> CorridorSplineSample {
        let s = if arc_length_m.is_finite() {
            arc_length_m.clamp(0.0, self.total_arc_length_m)
        } else {
            0.0
        };

        if s <= 0.0 {
            return self.sample_segment(0, 0.0);
        }
        if s >= self.total_arc_length_m {
            let last_seg = self.waypoints.len() - 2;
            return self.sample_segment(last_seg, 1.0);
        }

        let pos_idx = self
            .lut_arc_lengths_m
            .partition_point(|&val| val <= s)
            .saturating_sub(1)
            .min(self.lut_arc_lengths_m.len() - 2);

        let s_lo = self.lut_arc_lengths_m[pos_idx];
        let s_hi = self.lut_arc_lengths_m[pos_idx + 1];
        let seg_idx = pos_idx / self.lut_steps_per_segment;
        let sub_idx = pos_idx % self.lut_steps_per_segment;

        let steps = self.lut_steps_per_segment as f64;
        let ua = sub_idx as f64 / steps;
        let ub = (sub_idx + 1) as f64 / steps;
        let target_ds = (s - s_lo).max(0.0);

        let p0 = &self.waypoints[seg_idx];
        let p1 = &self.waypoints[seg_idx + 1];

        let mut u = if (s_hi - s_lo) > 1e-12 {
            ua + ((target_ds / (s_hi - s_lo)).clamp(0.0, 1.0)) * (ub - ua)
        } else {
            ua
        };
        let mut lo_u = ua;
        let mut hi_u = ub;

        for _ in 0..4 {
            let cur_ds = integrate_segment_arc_length(p0, p1, ua, u);
            let err = cur_ds - target_ds;
            if err.abs() < 1e-9 {
                break;
            }
            if err < 0.0 {
                lo_u = u;
            } else {
                hi_u = u;
            }
            let deriv = norm3(eval_hermite_d1(p0, p1, u));
            let newton_u = if deriv > 1e-9 {
                u - err / deriv
            } else {
                0.5 * (lo_u + hi_u)
            };
            u = if newton_u > lo_u && newton_u < hi_u {
                newton_u
            } else {
                0.5 * (lo_u + hi_u)
            };
        }

        let mut out = self.sample_segment(seg_idx, u);
        out.arc_length_m = s;
        out
    }
}

/// Civil corridor cross-section template specification in metres and `H:V` batter ratios.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorCrossSectionSpec {
    pub carriageway_width_m: f64,
    pub shoulder_width_m: f64,
    pub cut_batter_slope_hv: f64,
    pub fill_batter_slope_hv: f64,
    pub drain_ditch_depth_m: f64,
}

impl Default for CorridorCrossSectionSpec {
    fn default() -> Self {
        Self {
            carriageway_width_m: 7.0,
            shoulder_width_m: 1.5,
            cut_batter_slope_hv: 0.75,
            fill_batter_slope_hv: 1.5,
            drain_ditch_depth_m: 0.45,
        }
    }
}

impl CorridorCrossSectionSpec {
    /// Half-width of the formed road platform including carriageway and shoulders (`m`).
    #[inline]
    pub fn formation_half_width_m(&self) -> f64 {
        0.5 * self.carriageway_width_m + self.shoulder_width_m
    }

    /// Validates positive widths and batter slope ratios.
    pub fn validate(&self) -> Result<(), String> {
        if !self.carriageway_width_m.is_finite() || self.carriageway_width_m <= 0.0 {
            return Err("carriageway_width_m must be finite and positive".into());
        }
        if !self.shoulder_width_m.is_finite() || self.shoulder_width_m < 0.0 {
            return Err("shoulder_width_m must be finite and non-negative".into());
        }
        if !self.cut_batter_slope_hv.is_finite() || self.cut_batter_slope_hv <= 0.0 {
            return Err("cut_batter_slope_hv must be finite and positive".into());
        }
        if !self.fill_batter_slope_hv.is_finite() || self.fill_batter_slope_hv <= 0.0 {
            return Err("fill_batter_slope_hv must be finite and positive".into());
        }
        if !self.drain_ditch_depth_m.is_finite() || self.drain_ditch_depth_m < 0.0 {
            return Err("drain_ditch_depth_m must be finite and non-negative".into());
        }
        Ok(())
    }
}

/// Configuration parameters controlling earthworks discretization, culvert detection,
/// and roadside structural actor placement.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorEarthworksConfig {
    pub station_spacing_m: f64,
    pub lateral_step_m: f64,
    pub max_daylight_search_m: f64,
    /// Compaction/shrinkage factor applied to fill volume when reporting `net_mass_haul_balance_m3`.
    pub soil_shrinkage_factor: f64,
    pub culvert_min_fill_cover_m: f64,
    pub culvert_min_thalweg_prominence_m: f64,
    pub culvert_min_spacing_m: f64,
    pub guardrail_fill_height_threshold_m: f64,
    pub guardrail_post_spacing_m: f64,
    pub retaining_wall_cut_height_threshold_m: f64,
    pub retaining_wall_segment_spacing_m: f64,
    pub bridge_fill_height_threshold_m: f64,
    pub milepost_interval_m: f64,
    pub lithology: Option<LithologyRegime>,
}

impl Default for CorridorEarthworksConfig {
    fn default() -> Self {
        Self {
            station_spacing_m: 5.0,
            lateral_step_m: 0.25,
            max_daylight_search_m: 60.0,
            soil_shrinkage_factor: 1.0,
            culvert_min_fill_cover_m: 0.40,
            culvert_min_thalweg_prominence_m: 0.20,
            culvert_min_spacing_m: 18.0,
            guardrail_fill_height_threshold_m: 1.20,
            guardrail_post_spacing_m: 5.0,
            retaining_wall_cut_height_threshold_m: 2.50,
            retaining_wall_segment_spacing_m: 5.0,
            bridge_fill_height_threshold_m: 7.50,
            milepost_interval_m: 100.0,
            lithology: None,
        }
    }
}

/// Asset slot roles for roadside and civil infrastructure actors along the corridor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CorridorActorRole {
    Guardrail,
    Culvert,
    BridgeAbutment,
    RetainingWall,
    Milepost,
}

impl CorridorActorRole {
    /// Canonical `.10d` `AREF` archetype slot key associated with this civil asset role.
    #[inline]
    pub const fn default_archetype_slot_key(&self) -> &'static str {
        match self {
            Self::Guardrail => "corridor/guardrail_wbeam_post",
            Self::Culvert => "corridor/culvert_reinforced_pipe",
            Self::BridgeAbutment => "corridor/bridge_abutment_pier",
            Self::RetainingWall => "corridor/retaining_wall_crib",
            Self::Milepost => "corridor/milepost_marker",
        }
    }
}

/// `AREF`/`INST`-ready transform and asset slot descriptor for a corridor structure or marker.
///
/// Transform fields follow the `.10d` 3D Projective Geometric Algebra ($\mathcal{G}_{3,0,1}$)
/// conventions:
/// - `pga_rotor`: `[s, e23, e31, e12]` unit rotation rotor.
/// - `pga_motor`: `[s, e23, e31, e12, e01, e02, e03, e0123]` full rigid motor encoding
///   rotation followed by world ENU translation `position_enu_m`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorActorPlacement {
    pub role: CorridorActorRole,
    pub archetype_slot_key: String,
    pub entity_id_hash: u64,
    pub station_arc_length_m: f64,
    pub lateral_offset_m: f64,
    pub position_enu_m: [f64; 3],
    pub yaw_rad: f64,
    pub pitch_rad: f64,
    pub roll_rad: f64,
    pub scale_xyz: [f64; 3],
    pub pga_rotor: [f64; 4],
    pub pga_motor: [f64; 8],
}

impl CorridorActorPlacement {
    /// Constructs a [`CorridorActorPlacement`] with exact $\mathcal{G}_{3,0,1}$ PGA rotor and motor
    /// derived from ENU Euler angles `(yaw_rad, pitch_rad, roll_rad)` and `position_enu_m`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        role: CorridorActorRole,
        station_arc_length_m: f64,
        lateral_offset_m: f64,
        position_enu_m: [f64; 3],
        yaw_rad: f64,
        pitch_rad: f64,
        roll_rad: f64,
        scale_xyz: [f64; 3],
        ordinal: usize,
    ) -> Self {
        let q = euler_enu_to_quat_wxyz(yaw_rad, pitch_rad, roll_rad);
        let [rw, rx, ry, rz] = q;
        let [tx, ty, tz] = position_enu_m;

        // Dual part D = 0.5 * T * R in dual-quaternion representation
        let dw = -0.5 * (tx * rx + ty * ry + tz * rz);
        let dx = 0.5 * (tx * rw + ty * rz - tz * ry);
        let dy = 0.5 * (-tx * rz + ty * rw + tz * rx);
        let dz = 0.5 * (tx * ry - ty * rx + tz * rw);

        let pga_rotor = [rw, rx, ry, rz];
        let pga_motor = [rw, rx, ry, rz, -dx, -dy, -dz, dw];

        let slot = role.default_archetype_slot_key().to_string();
        let entity_id_hash =
            compute_actor_entity_hash(&slot, station_arc_length_m, lateral_offset_m, ordinal);

        Self {
            role,
            archetype_slot_key: slot,
            entity_id_hash,
            station_arc_length_m,
            lateral_offset_m,
            position_enu_m,
            yaw_rad,
            pitch_rad,
            roll_rad,
            scale_xyz,
            pga_rotor,
            pga_motor,
        }
    }

    /// Transforms a local 3D point into ENU world space using `self.pga_motor`.
    pub fn transform_local_point(&self, local: [f64; 3]) -> [f64; 3] {
        transform_point_by_pga_motor(&self.pga_motor, local)
    }
}

/// Detected cross-drainage thalweg minimum crossing under the corridor formation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CulvertCrossingCandidate {
    pub station_arc_length_m: f64,
    pub centerline_enu_m: [f64; 3],
    pub inlet_enu_m: [f64; 3],
    pub outlet_enu_m: [f64; 3],
    pub cover_depth_m: f64,
    pub valley_prominence_m: f64,
    pub recommended_diameter_m: f64,
    pub cross_slope_ratio: f64,
    pub requires_bridge_span: bool,
}

/// Cross-sectional earthworks metrics at one corridor station.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorridorStationEarthworks {
    pub station_arc_length_m: f64,
    pub centerline_enu_m: [f64; 3],
    pub ground_center_z_m: f64,
    pub superelevation_bank_rad: f64,
    pub cut_area_m2: f64,
    pub fill_area_m2: f64,
    pub left_cut_height_m: f64,
    pub right_cut_height_m: f64,
    pub left_fill_height_m: f64,
    pub right_fill_height_m: f64,
    pub left_daylight_enu_m: [f64; 3],
    pub right_daylight_enu_m: [f64; 3],
    pub left_daylight_clamped: bool,
    pub right_daylight_clamped: bool,
    pub cumulative_cut_volume_m3: f64,
    pub cumulative_fill_volume_m3: f64,
    pub cumulative_mass_haul_m3: f64,
}

/// Complete prismoidal earthworks, daylight toe geometry, thalweg culvert diagnostics,
/// and instance-ready actor placements for a graded corridor alignment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CutAndFillEarthworksResult {
    pub total_arc_length_m: f64,
    pub total_cut_volume_m3: f64,
    pub total_fill_volume_m3: f64,
    pub trapezoidal_cut_volume_m3: f64,
    pub trapezoidal_fill_volume_m3: f64,
    /// Unfactored balance `total_cut_volume_m3 - total_fill_volume_m3`.
    pub raw_net_balance_m3: f64,
    /// Mass-haul balance `total_cut_volume_m3 - total_fill_volume_m3 * soil_shrinkage_factor`.
    pub net_mass_haul_balance_m3: f64,
    pub stations: Vec<CorridorStationEarthworks>,
    pub left_daylight_toe_polyline: Vec<[f64; 3]>,
    pub right_daylight_toe_polyline: Vec<[f64; 3]>,
    pub culvert_candidates: Vec<CulvertCrossingCandidate>,
    pub actor_placements: Vec<CorridorActorPlacement>,
}

#[derive(Clone, Copy, Debug)]
struct SideSolve {
    daylight_dist_m: f64,
    daylight_enu_m: [f64; 3],
    cut_height_m: f64,
    fill_height_m: f64,
    is_cut: bool,
    clamped: bool,
}

#[derive(Clone, Copy, Debug)]
struct CrossSectionEval {
    sample: CorridorSplineSample,
    ground_center_z_m: f64,
    cut_area_m2: f64,
    fill_area_m2: f64,
    left: SideSolve,
    right: SideSolve,
}

/// Solves cut-and-fill corridor benching, prismoidal earthworks volumes, mass-haul balance,
/// daylight toe polylines, thalweg culvert candidates, and actor placements against a
/// [`DemMillimeterRasterRef`].
pub fn solve_corridor_cut_and_fill_dem(
    spline: &CubicHermiteCorridorSpline,
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    dem: &DemMillimeterRasterRef<'_>,
) -> Result<CutAndFillEarthworksResult, String> {
    if !dem.is_valid() {
        return Err("Invalid DemMillimeterRasterRef provided to corridor solver".into());
    }
    solve_corridor_cut_and_fill(spline, section, config, |e, n| dem.sample_elevation_m(e, n))
}

/// Solves cut-and-fill corridor benching, exact prismoidal earthworks volumes (`m^3`),
/// mass-haul balance, daylight toe polylines, culvert crossing candidates at thalweg minima,
/// and `AREF`/`INST`-ready [`CorridorActorPlacement`] records against any terrain height function.
pub fn solve_corridor_cut_and_fill<F>(
    spline: &CubicHermiteCorridorSpline,
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    sample_ground_z_m: F,
) -> Result<CutAndFillEarthworksResult, String>
where
    F: Fn(f64, f64) -> f64,
{
    section.validate()?;
    if !config.station_spacing_m.is_finite() || config.station_spacing_m <= 0.0 {
        return Err("station_spacing_m must be finite and positive".into());
    }
    if !config.lateral_step_m.is_finite() || config.lateral_step_m <= 0.0 {
        return Err("lateral_step_m must be finite and positive".into());
    }
    if !config.max_daylight_search_m.is_finite() || config.max_daylight_search_m <= 0.0 {
        return Err("max_daylight_search_m must be finite and positive".into());
    }
    if !config.soil_shrinkage_factor.is_finite() || config.soil_shrinkage_factor <= 0.0 {
        return Err("soil_shrinkage_factor must be finite and positive".into());
    }

    let total_len = spline.total_arc_length_m();
    let num_intervals = (total_len / config.station_spacing_m).ceil().max(1.0) as usize;
    let num_stations = num_intervals + 1;

    let mut evals = Vec::with_capacity(num_stations);
    for i in 0..num_stations {
        let s = (i as f64 / num_intervals as f64) * total_len;
        let sample = spline.sample_at_arc_length(s);
        evals.push(evaluate_cross_section(
            sample,
            section,
            config,
            &sample_ground_z_m,
        ));
    }

    let mut stations = Vec::with_capacity(num_stations);
    let mut left_daylight_toe_polyline = Vec::with_capacity(num_stations);
    let mut right_daylight_toe_polyline = Vec::with_capacity(num_stations);

    let mut total_cut = 0.0_f64;
    let mut total_fill = 0.0_f64;
    let mut trap_cut = 0.0_f64;
    let mut trap_fill = 0.0_f64;

    for i in 0..num_stations {
        if i > 0 {
            let s_prev = evals[i - 1].sample.arc_length_m;
            let s_curr = evals[i].sample.arc_length_m;
            let ds = (s_curr - s_prev).max(0.0);
            let s_mid = 0.5 * (s_prev + s_curr);
            let mid_sample = spline.sample_at_arc_length(s_mid);
            let mid_eval = evaluate_cross_section(mid_sample, section, config, &sample_ground_z_m);

            // Simpson / 3-point prismoidal integration over [s_prev, s_curr]
            let dv_cut_prism = (ds / 6.0)
                * (evals[i - 1].cut_area_m2 + 4.0 * mid_eval.cut_area_m2 + evals[i].cut_area_m2);
            let dv_fill_prism = (ds / 6.0)
                * (evals[i - 1].fill_area_m2 + 4.0 * mid_eval.fill_area_m2 + evals[i].fill_area_m2);

            total_cut += dv_cut_prism.max(0.0);
            total_fill += dv_fill_prism.max(0.0);

            trap_cut += (0.5 * ds * (evals[i - 1].cut_area_m2 + evals[i].cut_area_m2)).max(0.0);
            trap_fill += (0.5 * ds * (evals[i - 1].fill_area_m2 + evals[i].fill_area_m2)).max(0.0);
        }

        let ev = &evals[i];
        let cum_mass = total_cut - total_fill * config.soil_shrinkage_factor;
        stations.push(CorridorStationEarthworks {
            station_arc_length_m: ev.sample.arc_length_m,
            centerline_enu_m: ev.sample.position_enu_m,
            ground_center_z_m: ev.ground_center_z_m,
            superelevation_bank_rad: ev.sample.superelevation_bank_rad,
            cut_area_m2: ev.cut_area_m2,
            fill_area_m2: ev.fill_area_m2,
            left_cut_height_m: ev.left.cut_height_m,
            right_cut_height_m: ev.right.cut_height_m,
            left_fill_height_m: ev.left.fill_height_m,
            right_fill_height_m: ev.right.fill_height_m,
            left_daylight_enu_m: ev.left.daylight_enu_m,
            right_daylight_enu_m: ev.right.daylight_enu_m,
            left_daylight_clamped: ev.left.clamped,
            right_daylight_clamped: ev.right.clamped,
            cumulative_cut_volume_m3: total_cut,
            cumulative_fill_volume_m3: total_fill,
            cumulative_mass_haul_m3: cum_mass,
        });
        left_daylight_toe_polyline.push(ev.left.daylight_enu_m);
        right_daylight_toe_polyline.push(ev.right.daylight_enu_m);
    }

    let culvert_candidates = detect_thalweg_culverts(section, config, &evals, &sample_ground_z_m);

    let actor_placements = generate_corridor_actor_placements(
        spline,
        section,
        config,
        &evals,
        &culvert_candidates,
        &sample_ground_z_m,
    );

    let raw_net_balance_m3 = total_cut - total_fill;
    let net_mass_haul_balance_m3 = total_cut - total_fill * config.soil_shrinkage_factor;

    Ok(CutAndFillEarthworksResult {
        total_arc_length_m: total_len,
        total_cut_volume_m3: total_cut,
        total_fill_volume_m3: total_fill,
        trapezoidal_cut_volume_m3: trap_cut,
        trapezoidal_fill_volume_m3: trap_fill,
        raw_net_balance_m3,
        net_mass_haul_balance_m3,
        stations,
        left_daylight_toe_polyline,
        right_daylight_toe_polyline,
        culvert_candidates,
        actor_placements,
    })
}

fn design_elevation_at_offset(
    center_z: f64,
    bank_tan: f64,
    half_road: f64,
    ditch_depth: f64,
    ditch_half_w: f64,
    cut_batter_hv: f64,
    fill_batter_hv: f64,
    left_is_cut: bool,
    right_is_cut: bool,
    offset_m: f64,
) -> f64 {
    if offset_m.abs() <= half_road {
        return center_z + offset_m * bank_tan;
    }

    let (is_cut, sign, dist_past) = if offset_m < 0.0 {
        (left_is_cut, -1.0, -offset_m - half_road)
    } else {
        (right_is_cut, 1.0, offset_m - half_road)
    };
    let z_edge = center_z + sign * half_road * bank_tan;

    if is_cut {
        if ditch_half_w > 1e-9 && dist_past <= ditch_half_w {
            let t = dist_past / ditch_half_w;
            z_edge - ditch_depth * t
        } else {
            let d_batter = (dist_past - ditch_half_w).max(0.0);
            (z_edge - ditch_depth) + d_batter / cut_batter_hv
        }
    } else {
        z_edge - dist_past / fill_batter_hv
    }
}

fn solve_side_daylight<F>(
    center: [f64; 3],
    right_xy: [f64; 2],
    bank_tan: f64,
    half_road: f64,
    sign: f64,
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    sample_ground_z_m: &F,
) -> SideSolve
where
    F: Fn(f64, f64) -> f64,
{
    let edge_offset = sign * half_road;
    let edge_e = center[0] + right_xy[0] * edge_offset;
    let edge_n = center[1] + right_xy[1] * edge_offset;
    let z_edge = center[2] + edge_offset * bank_tan;
    let z_ground_edge = clean_finite(sample_ground_z_m(edge_e, edge_n), z_edge);

    let is_cut = z_ground_edge > z_edge;
    let ditch_depth = section.drain_ditch_depth_m.max(0.0);
    let ditch_half_w = if ditch_depth > 1e-6 {
        (1.5 * ditch_depth).max(0.4)
    } else {
        0.0
    };

    let cut_slope_hv = config
        .lithology
        .map(|l| {
            section
                .cut_batter_slope_hv
                .max(l.channel_modifiers().bedrock_cut_batter_hv)
        })
        .unwrap_or(section.cut_batter_slope_hv);

    let eval_design_past = |d: f64| -> f64 {
        if is_cut {
            if ditch_half_w > 1e-9 && d <= ditch_half_w {
                z_edge - ditch_depth * (d / ditch_half_w)
            } else {
                (z_edge - ditch_depth) + (d - ditch_half_w).max(0.0) / cut_slope_hv
            }
        } else {
            z_edge - d / section.fill_batter_slope_hv
        }
    };

    let eval_ground_past = |d: f64| -> f64 {
        let off = sign * (half_road + d);
        let ge = center[0] + right_xy[0] * off;
        let gn = center[1] + right_xy[1] * off;
        clean_finite(sample_ground_z_m(ge, gn), z_edge)
    };

    // Difference f(d) = z_design(d) - z_ground(d):
    // In cut: starts <= 0 at edge, crosses >= 0 at daylight catch point.
    // In fill: starts >= 0 at edge, crosses <= 0 at fill toe point.
    let step = config.lateral_step_m.min(0.5);
    let max_d = config.max_daylight_search_m;
    let n_steps = (max_d / step).ceil().max(1.0) as usize;

    let mut d_prev = 0.0_f64;
    let mut f_prev = eval_design_past(0.0) - eval_ground_past(0.0);
    let mut found_d = None;

    for k in 1..=n_steps {
        let d_curr = ((k as f64) * step).min(max_d);
        let f_curr = eval_design_past(d_curr) - eval_ground_past(d_curr);
        let crossed = if is_cut {
            f_curr >= 0.0 && d_curr >= ditch_half_w
        } else {
            f_curr <= 0.0
        };
        if crossed {
            let mut lo = d_prev;
            let mut hi = d_curr;
            let mut f_lo = f_prev;
            for _ in 0..16 {
                let mid = 0.5 * (lo + hi);
                let f_mid = eval_design_past(mid) - eval_ground_past(mid);
                let same_side = if is_cut { f_mid < 0.0 } else { f_mid > 0.0 };
                if same_side && (f_lo < 0.0) == (f_mid < 0.0) {
                    lo = mid;
                    f_lo = f_mid;
                } else {
                    hi = mid;
                }
            }
            found_d = Some(0.5 * (lo + hi));
            break;
        }
        d_prev = d_curr;
        f_prev = f_curr;
    }

    let (daylight_dist_m, clamped) = match found_d {
        Some(d) => (d, false),
        None => (max_d, true),
    };

    let day_off = sign * (half_road + daylight_dist_m);
    let day_e = center[0] + right_xy[0] * day_off;
    let day_n = center[1] + right_xy[1] * day_off;
    let day_z = eval_ground_past(daylight_dist_m);

    let cut_height_m = if is_cut {
        (day_z - z_edge).max(0.0)
    } else {
        0.0
    };
    let fill_height_m = if !is_cut {
        (z_edge - day_z).max(0.0)
    } else {
        0.0
    };

    SideSolve {
        daylight_dist_m,
        daylight_enu_m: [day_e, day_n, day_z],
        cut_height_m,
        fill_height_m,
        is_cut,
        clamped,
    }
}

fn evaluate_cross_section<F>(
    sample: CorridorSplineSample,
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    sample_ground_z_m: &F,
) -> CrossSectionEval
where
    F: Fn(f64, f64) -> f64,
{
    let center = sample.position_enu_m;
    let right_xy = sample.horizontal_right_unit;
    let bank_tan = sample.superelevation_bank_rad.tan();
    let half_road = section.formation_half_width_m();
    let ground_center_z_m = clean_finite(sample_ground_z_m(center[0], center[1]), center[2]);

    let left = solve_side_daylight(
        center,
        right_xy,
        bank_tan,
        half_road,
        -1.0,
        section,
        config,
        sample_ground_z_m,
    );
    let right = solve_side_daylight(
        center,
        right_xy,
        bank_tan,
        half_road,
        1.0,
        section,
        config,
        sample_ground_z_m,
    );

    let ditch_depth = section.drain_ditch_depth_m.max(0.0);
    let ditch_half_w = if ditch_depth > 1e-6 {
        (1.5 * ditch_depth).max(0.4)
    } else {
        0.0
    };
    let cut_slope_hv = config
        .lithology
        .map(|l| {
            section
                .cut_batter_slope_hv
                .max(l.channel_modifiers().bedrock_cut_batter_hv)
        })
        .unwrap_or(section.cut_batter_slope_hv);

    // Piecewise spans so breakpoints at -half_road, ditch toe, and +half_road land on exact nodes
    let mut span_edges = Vec::with_capacity(8);
    span_edges.push(-(half_road + left.daylight_dist_m));
    if left.is_cut && ditch_half_w > 1e-9 && left.daylight_dist_m > ditch_half_w {
        span_edges.push(-(half_road + ditch_half_w));
    }
    span_edges.push(-half_road);
    span_edges.push(half_road);
    if right.is_cut && ditch_half_w > 1e-9 && right.daylight_dist_m > ditch_half_w {
        span_edges.push(half_road + ditch_half_w);
    }
    span_edges.push(half_road + right.daylight_dist_m);

    let mut cut_area_m2 = 0.0_f64;
    let mut fill_area_m2 = 0.0_f64;

    for pair in span_edges.windows(2) {
        let w_start = pair[0];
        let w_end = pair[1];
        let span = w_end - w_start;
        if span <= 1e-9 {
            continue;
        }
        let sub_steps = (span / config.lateral_step_m).ceil().max(2.0) as usize;
        let dw = span / sub_steps as f64;

        let eval_diff = |w: f64| -> f64 {
            let z_design = design_elevation_at_offset(
                center[2],
                bank_tan,
                half_road,
                ditch_depth,
                ditch_half_w,
                cut_slope_hv,
                section.fill_batter_slope_hv,
                left.is_cut,
                right.is_cut,
                w,
            );
            let ge = center[0] + right_xy[0] * w;
            let gn = center[1] + right_xy[1] * w;
            let z_ground = clean_finite(sample_ground_z_m(ge, gn), z_design);
            z_ground - z_design
        };

        let mut prev_diff = eval_diff(w_start);
        for k in 1..=sub_steps {
            let w_curr = w_start + (k as f64) * dw;
            let curr_diff = eval_diff(w_curr);

            if prev_diff >= 0.0 && curr_diff >= 0.0 {
                cut_area_m2 += 0.5 * (prev_diff + curr_diff) * dw;
            } else if prev_diff <= 0.0 && curr_diff <= 0.0 {
                fill_area_m2 += 0.5 * ((-prev_diff) + (-curr_diff)) * dw;
            } else {
                let denom = prev_diff.abs() + curr_diff.abs();
                let frac = if denom > 1e-12 {
                    prev_diff.abs() / denom
                } else {
                    0.5
                };
                let dw_a = frac * dw;
                let dw_b = (1.0 - frac) * dw;
                if prev_diff > 0.0 {
                    cut_area_m2 += 0.5 * prev_diff * dw_a;
                    fill_area_m2 += 0.5 * (-curr_diff) * dw_b;
                } else {
                    fill_area_m2 += 0.5 * (-prev_diff) * dw_a;
                    cut_area_m2 += 0.5 * curr_diff * dw_b;
                }
            }
            prev_diff = curr_diff;
        }
    }

    CrossSectionEval {
        sample,
        ground_center_z_m,
        cut_area_m2,
        fill_area_m2,
        left,
        right,
    }
}

fn detect_thalweg_culverts<F>(
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    evals: &[CrossSectionEval],
    sample_ground_z_m: &F,
) -> Vec<CulvertCrossingCandidate>
where
    F: Fn(f64, f64) -> f64,
{
    let n = evals.len();
    if n < 3 {
        return Vec::new();
    }

    let half_road = section.formation_half_width_m();
    let look_span = ((20.0 / config.station_spacing_m).ceil() as usize).max(2);
    let mut raw_candidates = Vec::new();

    let mut i = 1usize;
    while i + 1 < n {
        let z_prev = evals[i - 1].ground_center_z_m;
        let z_curr = evals[i].ground_center_z_m;

        if z_curr < z_prev {
            // Walk across any flat trough plateau
            let mut j = i;
            while j + 1 < n && (evals[j + 1].ground_center_z_m - z_curr).abs() <= 1e-6 {
                j += 1;
            }
            if j + 1 < n && evals[j + 1].ground_center_z_m > z_curr {
                let mid_idx = (i + j) / 2;
                let ev = &evals[mid_idx];
                let cover_depth_m = ev.sample.position_enu_m[2] - ev.ground_center_z_m;

                // Measure local valley prominence relative to neighboring high shoulders
                let lo = mid_idx.saturating_sub(look_span);
                let hi = (mid_idx + look_span).min(n - 1);
                let left_max = evals[lo..=mid_idx]
                    .iter()
                    .map(|e| e.ground_center_z_m)
                    .fold(f64::NEG_INFINITY, f64::max);
                let right_max = evals[mid_idx..=hi]
                    .iter()
                    .map(|e| e.ground_center_z_m)
                    .fold(f64::NEG_INFINITY, f64::max);
                let valley_prominence_m = (left_max.min(right_max) - ev.ground_center_z_m).max(0.0);

                if cover_depth_m >= config.culvert_min_fill_cover_m
                    && valley_prominence_m >= config.culvert_min_thalweg_prominence_m
                {
                    let c = ev.sample.position_enu_m;
                    let rxy = ev.sample.horizontal_right_unit;
                    let probe_off = half_road + 3.0;
                    let z_left = clean_finite(
                        sample_ground_z_m(c[0] - rxy[0] * probe_off, c[1] - rxy[1] * probe_off),
                        ev.ground_center_z_m,
                    );
                    let z_right = clean_finite(
                        sample_ground_z_m(c[0] + rxy[0] * probe_off, c[1] + rxy[1] * probe_off),
                        ev.ground_center_z_m,
                    );

                    // Water drains from higher bank (inlet) to lower bank (outlet)
                    let (in_sign, out_sign, z_in, z_out) = if z_left >= z_right {
                        (-1.0, 1.0, z_left, z_right)
                    } else {
                        (1.0, -1.0, z_right, z_left)
                    };

                    let cross_w = half_road + 1.5;
                    let inlet_enu_m = [
                        c[0] + rxy[0] * (in_sign * cross_w),
                        c[1] + rxy[1] * (in_sign * cross_w),
                        z_in.min(ev.sample.position_enu_m[2] - 0.25),
                    ];
                    let outlet_enu_m = [
                        c[0] + rxy[0] * (out_sign * cross_w),
                        c[1] + rxy[1] * (out_sign * cross_w),
                        z_out.min(inlet_enu_m[2]),
                    ];
                    let cross_slope_ratio = (inlet_enu_m[2] - outlet_enu_m[2]) / (2.0 * cross_w);
                    let recommended_diameter_m =
                        (0.60 + 0.22 * valley_prominence_m).clamp(0.60, 2.40);
                    let requires_bridge_span =
                        cover_depth_m >= config.bridge_fill_height_threshold_m;

                    raw_candidates.push(CulvertCrossingCandidate {
                        station_arc_length_m: ev.sample.arc_length_m,
                        centerline_enu_m: [c[0], c[1], ev.ground_center_z_m],
                        inlet_enu_m,
                        outlet_enu_m,
                        cover_depth_m,
                        valley_prominence_m,
                        recommended_diameter_m,
                        cross_slope_ratio,
                        requires_bridge_span,
                    });
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }

    // Deduplicate closely spaced candidates, keeping the deepest thalweg cover within min spacing
    let mut filtered: Vec<CulvertCrossingCandidate> = Vec::new();
    for cand in raw_candidates {
        if let Some(last) = filtered.last_mut() {
            if (cand.station_arc_length_m - last.station_arc_length_m).abs()
                < config.culvert_min_spacing_m
            {
                if cand.cover_depth_m > last.cover_depth_m {
                    *last = cand;
                }
                continue;
            }
        }
        filtered.push(cand);
    }
    filtered
}

fn generate_corridor_actor_placements<F>(
    spline: &CubicHermiteCorridorSpline,
    section: &CorridorCrossSectionSpec,
    config: &CorridorEarthworksConfig,
    evals: &[CrossSectionEval],
    culverts: &[CulvertCrossingCandidate],
    sample_ground_z_m: &F,
) -> Vec<CorridorActorPlacement>
where
    F: Fn(f64, f64) -> f64,
{
    let mut actors = Vec::new();
    let mut ordinal = 0usize;
    let half_road = section.formation_half_width_m();
    let guardrail_offset = 0.5 * section.carriageway_width_m + 0.5 * section.shoulder_width_m;
    let total_len = spline.total_arc_length_m();

    // 1. Guardrails along steep embankment fill edges and retaining walls along high cuts
    let mut last_guardrail_s = [-f64::INFINITY; 2];
    let mut last_wall_s = [-f64::INFINITY; 2];

    for ev in evals {
        let s = ev.sample.arc_length_m;
        let c = ev.sample.position_enu_m;
        let txy = ev.sample.horizontal_tangent_unit;
        let rxy = ev.sample.horizontal_right_unit;
        let yaw = txy[1].atan2(txy[0]);
        let pitch = ev.sample.grade_ratio.atan();
        let roll = ev.sample.superelevation_bank_rad;
        let bank_tan = roll.tan();

        let sides = [
            (
                0usize,
                -1.0_f64,
                ev.left.fill_height_m,
                ev.left.cut_height_m,
            ),
            (
                1usize,
                1.0_f64,
                ev.right.fill_height_m,
                ev.right.cut_height_m,
            ),
        ];

        for (side_idx, sign, fill_h, cut_h) in sides {
            if fill_h >= config.guardrail_fill_height_threshold_m
                && (s - last_guardrail_s[side_idx]) >= config.guardrail_post_spacing_m - 1e-6
            {
                let lat = sign * guardrail_offset;
                let pos = [
                    c[0] + rxy[0] * lat,
                    c[1] + rxy[1] * lat,
                    c[2] + lat * bank_tan,
                ];
                actors.push(CorridorActorPlacement::new(
                    CorridorActorRole::Guardrail,
                    s,
                    lat,
                    pos,
                    yaw,
                    pitch,
                    roll,
                    [config.guardrail_post_spacing_m, 0.25, 0.78],
                    ordinal,
                ));
                ordinal += 1;
                last_guardrail_s[side_idx] = s;
            }

            if cut_h >= config.retaining_wall_cut_height_threshold_m
                && (s - last_wall_s[side_idx]) >= config.retaining_wall_segment_spacing_m - 1e-6
            {
                let lat = sign * (half_road + 0.5);
                let pe = c[0] + rxy[0] * lat;
                let pn = c[1] + rxy[1] * lat;
                let pz = c[2] + lat * bank_tan - section.drain_ditch_depth_m;
                let wall_h = cut_h.min(6.0).max(1.2);
                actors.push(CorridorActorPlacement::new(
                    CorridorActorRole::RetainingWall,
                    s,
                    lat,
                    [pe, pn, pz],
                    yaw,
                    pitch,
                    0.0,
                    [config.retaining_wall_segment_spacing_m, 0.65, wall_h],
                    ordinal,
                ));
                ordinal += 1;
                last_wall_s[side_idx] = s;
            }
        }
    }

    // 2. Culverts and deep-gorge BridgeAbutments at detected thalweg minima
    for culv in culverts {
        let pipe_dir = [
            culv.outlet_enu_m[0] - culv.inlet_enu_m[0],
            culv.outlet_enu_m[1] - culv.inlet_enu_m[1],
            culv.outlet_enu_m[2] - culv.inlet_enu_m[2],
        ];
        let pipe_len = norm3(pipe_dir).max(half_road * 2.0);
        let cross_yaw = pipe_dir[1].atan2(pipe_dir[0]);
        let horiz_len = pipe_dir[0].hypot(pipe_dir[1]).max(1e-6);
        let cross_pitch = (pipe_dir[2] / horiz_len).atan();
        let mid_pos = [
            0.5 * (culv.inlet_enu_m[0] + culv.outlet_enu_m[0]),
            0.5 * (culv.inlet_enu_m[1] + culv.outlet_enu_m[1]),
            0.5 * (culv.inlet_enu_m[2] + culv.outlet_enu_m[2]),
        ];

        actors.push(CorridorActorPlacement::new(
            CorridorActorRole::Culvert,
            culv.station_arc_length_m,
            0.0,
            mid_pos,
            cross_yaw,
            cross_pitch,
            0.0,
            [
                pipe_len,
                culv.recommended_diameter_m,
                culv.recommended_diameter_m,
            ],
            ordinal,
        ));
        ordinal += 1;

        if culv.requires_bridge_span {
            let half_span = (culv.cover_depth_m * 1.4).clamp(8.0, 28.0);
            for s_abut in [
                (culv.station_arc_length_m - half_span).max(0.0),
                (culv.station_arc_length_m + half_span).min(total_len),
            ] {
                let ab_sample = spline.sample_at_arc_length(s_abut);
                let ab_yaw = ab_sample.horizontal_tangent_unit[1]
                    .atan2(ab_sample.horizontal_tangent_unit[0]);
                actors.push(CorridorActorPlacement::new(
                    CorridorActorRole::BridgeAbutment,
                    s_abut,
                    0.0,
                    ab_sample.position_enu_m,
                    ab_yaw,
                    0.0,
                    ab_sample.superelevation_bank_rad,
                    [2.4, half_road * 2.1, culv.cover_depth_m.clamp(3.0, 14.0)],
                    ordinal,
                ));
                ordinal += 1;
            }
        }
    }

    // 3. Chainage Mileposts along right shoulder
    let mp_interval = if config.milepost_interval_m.is_finite() && config.milepost_interval_m > 0.0
    {
        config.milepost_interval_m
    } else {
        100.0
    };
    let mut s_mp = 0.0_f64;
    while s_mp <= total_len + 1e-6 {
        let clamped_s = s_mp.min(total_len);
        let sp = spline.sample_at_arc_length(clamped_s);
        let lat = half_road - 0.25;
        let pe = sp.position_enu_m[0] + sp.horizontal_right_unit[0] * lat;
        let pn = sp.position_enu_m[1] + sp.horizontal_right_unit[1] * lat;
        let pz = clean_finite(sample_ground_z_m(pe, pn), sp.position_enu_m[2])
            .max(sp.position_enu_m[2] + lat * sp.superelevation_bank_rad.tan());
        let yaw = sp.horizontal_tangent_unit[1].atan2(sp.horizontal_tangent_unit[0]) + 0.5 * PI;

        actors.push(CorridorActorPlacement::new(
            CorridorActorRole::Milepost,
            clamped_s,
            lat,
            [pe, pn, pz],
            yaw,
            0.0,
            0.0,
            [0.14, 0.08, 1.10],
            ordinal,
        ));
        ordinal += 1;
        s_mp += mp_interval;
    }

    actors
}

#[inline]
fn clean_finite(v: f64, fallback: f64) -> f64 {
    if v.is_finite() { v } else { fallback }
}

#[inline]
fn eval_hermite_pos(p0: &CorridorWaypoint, p1: &CorridorWaypoint, u: f64) -> [f64; 3] {
    let u2 = u * u;
    let u3 = u2 * u;
    let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
    let h10 = u3 - 2.0 * u2 + u;
    let h01 = -2.0 * u3 + 3.0 * u2;
    let h11 = u3 - u2;
    [
        h00 * p0.position_enu_m[0]
            + h10 * p0.tangent_enu_m[0]
            + h01 * p1.position_enu_m[0]
            + h11 * p1.tangent_enu_m[0],
        h00 * p0.position_enu_m[1]
            + h10 * p0.tangent_enu_m[1]
            + h01 * p1.position_enu_m[1]
            + h11 * p1.tangent_enu_m[1],
        h00 * p0.position_enu_m[2]
            + h10 * p0.tangent_enu_m[2]
            + h01 * p1.position_enu_m[2]
            + h11 * p1.tangent_enu_m[2],
    ]
}

#[inline]
fn eval_hermite_d1(p0: &CorridorWaypoint, p1: &CorridorWaypoint, u: f64) -> [f64; 3] {
    let u2 = u * u;
    let h00 = 6.0 * u2 - 6.0 * u;
    let h10 = 3.0 * u2 - 4.0 * u + 1.0;
    let h01 = -6.0 * u2 + 6.0 * u;
    let h11 = 3.0 * u2 - 2.0 * u;
    [
        h00 * p0.position_enu_m[0]
            + h10 * p0.tangent_enu_m[0]
            + h01 * p1.position_enu_m[0]
            + h11 * p1.tangent_enu_m[0],
        h00 * p0.position_enu_m[1]
            + h10 * p0.tangent_enu_m[1]
            + h01 * p1.position_enu_m[1]
            + h11 * p1.tangent_enu_m[1],
        h00 * p0.position_enu_m[2]
            + h10 * p0.tangent_enu_m[2]
            + h01 * p1.position_enu_m[2]
            + h11 * p1.tangent_enu_m[2],
    ]
}

#[inline]
fn eval_hermite_d2(p0: &CorridorWaypoint, p1: &CorridorWaypoint, u: f64) -> [f64; 3] {
    let h00 = 12.0 * u - 6.0;
    let h10 = 6.0 * u - 4.0;
    let h01 = -12.0 * u + 6.0;
    let h11 = 6.0 * u - 2.0;
    [
        h00 * p0.position_enu_m[0]
            + h10 * p0.tangent_enu_m[0]
            + h01 * p1.position_enu_m[0]
            + h11 * p1.tangent_enu_m[0],
        h00 * p0.position_enu_m[1]
            + h10 * p0.tangent_enu_m[1]
            + h01 * p1.position_enu_m[1]
            + h11 * p1.tangent_enu_m[1],
        h00 * p0.position_enu_m[2]
            + h10 * p0.tangent_enu_m[2]
            + h01 * p1.position_enu_m[2]
            + h11 * p1.tangent_enu_m[2],
    ]
}

/// 5-point Gauss-Legendre quadrature of `||P'(u)||` over `[ua, ub]`.
fn integrate_segment_arc_length(
    p0: &CorridorWaypoint,
    p1: &CorridorWaypoint,
    ua: f64,
    ub: f64,
) -> f64 {
    const NODES: [f64; 5] = [
        -0.906_179_845_938_664,
        -0.538_469_310_105_683_1,
        0.0,
        0.538_469_310_105_683_1,
        0.906_179_845_938_664,
    ];
    const WEIGHTS: [f64; 5] = [
        0.236_926_885_056_189_1,
        0.478_628_670_499_366_5,
        0.568_888_888_888_888_9,
        0.478_628_670_499_366_5,
        0.236_926_885_056_189_1,
    ];
    let mid = 0.5 * (ua + ub);
    let half = 0.5 * (ub - ua);
    if half.abs() < 1e-15 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..5 {
        let u = mid + half * NODES[i];
        let speed = norm3(eval_hermite_d1(p0, p1, u));
        sum += WEIGHTS[i] * speed;
    }
    sum * half
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn norm3(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn quat_mul_wxyz(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// Converts ENU intrinsic `(yaw_rad around +Z, pitch_rad around -Y, roll_rad around -X for right-up bank)`
/// into a unit quaternion `[w, x, y, z]`.
fn euler_enu_to_quat_wxyz(yaw_rad: f64, pitch_rad: f64, roll_rad: f64) -> [f64; 4] {
    let (sy, cy) = (0.5 * yaw_rad).sin_cos();
    let (sp, cp) = (0.5 * pitch_rad).sin_cos();
    let (sr, cr) = (0.5 * roll_rad).sin_cos();

    let q_yaw = [cy, 0.0, 0.0, sy];
    let q_pitch = [cp, 0.0, -sp, 0.0];
    let q_roll = [cr, -sr, 0.0, 0.0];

    let q = quat_mul_wxyz(quat_mul_wxyz(q_yaw, q_pitch), q_roll);
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        .sqrt()
        .max(1e-12);
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// Applies rigid $\mathcal{G}_{3,0,1}$ PGA motor `[s, e23, e31, e12, e01, e02, e03, e0123]`
/// to a 3D point.
pub fn transform_point_by_pga_motor(motor: &[f64; 8], p: [f64; 3]) -> [f64; 3] {
    let [rw, rx, ry, rz, e01, e02, e03, e0123] = *motor;
    let (dw, dx, dy, dz) = (e0123, -e01, -e02, -e03);

    // Rotate vector via R * p * R^*
    let vx = p[0];
    let vy = p[1];
    let vz = p[2];
    let tx = 2.0 * (ry * vz - rz * vy);
    let ty = 2.0 * (rz * vx - rx * vz);
    let tz = 2.0 * (rx * vy - ry * vx);
    let rot_x = vx + rw * tx + (ry * tz - rz * ty);
    let rot_y = vy + rw * ty + (rz * tx - rx * tz);
    let rot_z = vz + rw * tz + (rx * ty - ry * tx);

    // Extract translation T = 2 * D * R^*
    let trans_x = 2.0 * (dx * rw - dw * rx + dz * ry - dy * rz);
    let trans_y = 2.0 * (dy * rw - dz * rx - dw * ry + dx * rz);
    let trans_z = 2.0 * (dz * rw + dy * rx - dx * ry - dw * rz);

    [rot_x + trans_x, rot_y + trans_y, rot_z + trans_z]
}

/// Deterministic 64-bit FNV-1a entity identity hash for `INST` batch indexing.
fn compute_actor_entity_hash(
    slot_key: &str,
    station_arc_length_m: f64,
    lateral_offset_m: f64,
    ordinal: usize,
) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(slot_key.as_bytes());
    feed(&(station_arc_length_m.round() as i64).to_le_bytes());
    feed(&((lateral_offset_m * 100.0).round() as i64).to_le_bytes());
    feed(&(ordinal as u64).to_le_bytes());
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corridor_geomorphology::{LithologyRegime, generate_analytical_valley_ridge_dem};

    #[test]
    fn test_cubic_hermite_spline_arc_length_curvature_and_superelevation() {
        // 1. Straight 100 m east-west spline
        let straight = CubicHermiteCorridorSpline::from_positions(
            &[[0.0, 0.0, 10.0], [50.0, 0.0, 10.0], [100.0, 0.0, 10.0]],
            CorridorSplineConfig::default(),
        )
        .expect("straight spline failed");
        assert!((straight.total_arc_length_m() - 100.0).abs() < 1e-6);

        let mid = straight.sample_at_arc_length(50.0);
        assert!((mid.position_enu_m[0] - 50.0).abs() < 1e-6);
        assert!(mid.horizontal_curvature_inv_m.abs() < 1e-9);
        assert!(mid.superelevation_bank_rad.abs() < 1e-9);
        assert!((mid.horizontal_tangent_unit[0] - 1.0).abs() < 1e-9);
        assert!((mid.horizontal_right_unit[1] - (-1.0)).abs() < 1e-9);

        // 2. Curved spline turning left (East -> North)
        let r = 80.0_f64;
        let k = 4.0 * (2.0_f64.sqrt() - 1.0) / 3.0; // cubic Bezier-to-Hermite circle scale
        let curved = CubicHermiteCorridorSpline::new(
            vec![
                CorridorWaypoint::new([r, 0.0, 100.0], [0.0, 3.0 * k * r, 0.0]),
                CorridorWaypoint::new([0.0, r, 104.0], [-3.0 * k * r, 0.0, 0.0]),
            ],
            CorridorSplineConfig::default(),
        )
        .expect("curved spline failed");

        let expected_arc = 0.5 * PI * r;
        let approx_arc_2d =
            (curved.total_arc_length_m() * curved.total_arc_length_m() - 16.0).sqrt();
        assert!(
            (approx_arc_2d - expected_arc).abs() < 0.25,
            "Quarter-circle arc mismatch: got {approx_arc_2d}, expected {expected_arc}"
        );

        let mid_c = curved.sample_at_arc_length(0.5 * curved.total_arc_length_m());
        assert!(mid_c.horizontal_curvature_inv_m > 0.005);
        assert!(mid_c.superelevation_bank_rad > 0.0);
        assert!(
            mid_c.superelevation_bank_rad <= curved.config().max_superelevation_rate.atan() + 1e-9
        );
    }

    #[test]
    fn test_prismoidal_earthworks_exact_volume_and_non_negativity() {
        // Pure cut trench over flat ground at z = 100.0 with road at z = 98.0 (depth = 2.0 m),
        // zero drain ditch for clean analytical check.
        let spline = CubicHermiteCorridorSpline::from_positions(
            &[[0.0, 0.0, 98.0], [100.0, 0.0, 98.0]],
            CorridorSplineConfig::default(),
        )
        .unwrap();
        let section = CorridorCrossSectionSpec {
            carriageway_width_m: 8.0,
            shoulder_width_m: 1.0,    // total formation width = 10.0 m
            cut_batter_slope_hv: 1.0, // 1H:1V -> top width = 10 + 2*2 = 14.0 m
            fill_batter_slope_hv: 1.5,
            drain_ditch_depth_m: 0.0,
        };
        let config = CorridorEarthworksConfig {
            station_spacing_m: 10.0,
            lateral_step_m: 0.25,
            ..Default::default()
        };

        let cut_res = solve_corridor_cut_and_fill(&spline, &section, &config, |_e, _n| 100.0)
            .expect("cut solve failed");
        // Analytical trapezoidal area = 0.5 * (10 + 14) * 2 = 24.0 m^2; Volume over 100 m = 2400.0 m^3
        assert!(
            (cut_res.total_cut_volume_m3 - 2400.0).abs() < 1e-3,
            "Cut volume got {}",
            cut_res.total_cut_volume_m3
        );
        assert!(cut_res.total_fill_volume_m3.abs() < 1e-6);
        assert!(cut_res.net_mass_haul_balance_m3 > 0.0);

        // Pure fill embankment over flat ground at z = 96.0 (fill height = 2.0 m, 1.5H:1V -> top 10, base 16)
        let fill_res = solve_corridor_cut_and_fill(&spline, &section, &config, |_e, _n| 96.0)
            .expect("fill solve failed");
        // Analytical trapezoidal area = 0.5 * (10 + 16) * 2 = 26.0 m^2; Volume = 2600.0 m^3
        assert!(
            (fill_res.total_fill_volume_m3 - 2600.0).abs() < 1e-3,
            "Fill volume got {}",
            fill_res.total_fill_volume_m3
        );
        assert!(fill_res.total_cut_volume_m3.abs() < 1e-6);
        assert!(fill_res.net_mass_haul_balance_m3 < 0.0);

        // Zero earthworks on matching ground
        let zero_res = solve_corridor_cut_and_fill(&spline, &section, &config, |_e, _n| 98.0)
            .expect("zero solve failed");
        assert!(zero_res.total_cut_volume_m3 >= 0.0);
        assert!(zero_res.total_fill_volume_m3 >= 0.0);
        assert!(zero_res.total_cut_volume_m3 < 1e-6);
        assert!(zero_res.total_fill_volume_m3 < 1e-6);
    }

    #[test]
    fn test_mass_haul_balance_shift_under_grade_raise_and_lower() {
        let dem_owned = generate_analytical_valley_ridge_dem(
            48,
            48,
            4.0,
            0.0,
            0.0,
            405.0,
            LithologyRegime::GraniteBatholith,
            15,
        );
        let dem = dem_owned.as_ref();

        let base_spline = CubicHermiteCorridorSpline::from_positions(
            &[
                [40.0, 20.0, 412.0],
                [95.0, 85.0, 412.0],
                [140.0, 155.0, 412.0],
            ],
            CorridorSplineConfig::default(),
        )
        .unwrap();
        let raised_spline = base_spline.with_vertical_offset(3.5);
        let lowered_spline = base_spline.with_vertical_offset(-3.5);

        let section = CorridorCrossSectionSpec::default();
        let config = CorridorEarthworksConfig::default();

        let base = solve_corridor_cut_and_fill_dem(&base_spline, &section, &config, &dem).unwrap();
        let raised =
            solve_corridor_cut_and_fill_dem(&raised_spline, &section, &config, &dem).unwrap();
        let lowered =
            solve_corridor_cut_and_fill_dem(&lowered_spline, &section, &config, &dem).unwrap();

        assert!(base.total_cut_volume_m3 >= 0.0);
        assert!(base.total_fill_volume_m3 >= 0.0);
        assert_eq!(base.left_daylight_toe_polyline.len(), base.stations.len());
        assert_eq!(base.right_daylight_toe_polyline.len(), base.stations.len());

        // Raising grade lowers cut volume, increases fill volume, shifts mass-haul downward
        assert!(raised.total_fill_volume_m3 > base.total_fill_volume_m3);
        assert!(raised.total_cut_volume_m3 < base.total_cut_volume_m3);
        assert!(raised.net_mass_haul_balance_m3 < base.net_mass_haul_balance_m3);

        // Lowering grade increases cut volume, reduces fill volume, shifts mass-haul upward
        assert!(lowered.total_cut_volume_m3 > base.total_cut_volume_m3);
        assert!(lowered.total_fill_volume_m3 < base.total_fill_volume_m3);
        assert!(lowered.net_mass_haul_balance_m3 > base.net_mass_haul_balance_m3);
    }

    #[test]
    fn test_thalweg_culvert_detection_and_actor_placements() {
        // Terrain with two clear valleys (at x=60 and x=160, deepest gorge at x=160)
        // plus high cut ridges near x=10 and x=210, sloped gently upward toward +Y so inlet/outlet differ.
        let terrain_fn = |e: f64, n: f64| -> f64 {
            let v1 = 6.0 * (-((e - 60.0) / 14.0).powi(2)).exp();
            let v2 = 12.0 * (-((e - 160.0) / 16.0).powi(2)).exp();
            let ridge_l = 4.5 * (-((e - 15.0) / 12.0).powi(2)).exp();
            let ridge_r = 4.5 * (-((e - 205.0) / 12.0).powi(2)).exp();
            let cross_slope = 0.06 * n;
            102.0 - v1 - v2 + ridge_l + ridge_r + cross_slope
        };

        let spline = CubicHermiteCorridorSpline::from_positions(
            &[[0.0, 0.0, 101.0], [110.0, 0.0, 101.0], [220.0, 0.0, 101.0]],
            CorridorSplineConfig::default(),
        )
        .unwrap();
        let section = CorridorCrossSectionSpec::default();
        let config = CorridorEarthworksConfig {
            station_spacing_m: 4.0,
            milepost_interval_m: 50.0,
            ..Default::default()
        };

        let res = solve_corridor_cut_and_fill(&spline, &section, &config, terrain_fn)
            .expect("corridor solve failed");

        assert!(
            res.culvert_candidates.len() >= 2,
            "Expected at least 2 thalweg culverts, got {}",
            res.culvert_candidates.len()
        );
        for c in &res.culvert_candidates {
            assert!(c.cover_depth_m > 0.4);
            assert!(c.inlet_enu_m[2] >= c.outlet_enu_m[2]);
        }
        // Deepest valley at x=160 (ground ~90 vs road 101 -> ~11 m fill) triggers bridge span
        assert!(
            res.culvert_candidates
                .iter()
                .any(|c| c.requires_bridge_span)
        );

        // Verify all 5 actor roles are populated and their PGA motors transform cleanly
        let has_role = |r: CorridorActorRole| res.actor_placements.iter().any(|a| a.role == r);
        assert!(has_role(CorridorActorRole::Guardrail));
        assert!(has_role(CorridorActorRole::Culvert));
        assert!(has_role(CorridorActorRole::BridgeAbutment));
        assert!(has_role(CorridorActorRole::RetainingWall));
        assert!(has_role(CorridorActorRole::Milepost));

        for actor in &res.actor_placements {
            let r_norm_sq = actor.pga_rotor.iter().map(|x| x * x).sum::<f64>();
            assert!((r_norm_sq - 1.0).abs() < 1e-9);
            let mapped = actor.transform_local_point([0.0, 0.0, 0.0]);
            for k in 0..3 {
                assert!((mapped[k] - actor.position_enu_m[k]).abs() < 1e-6);
            }
        }
    }
}
