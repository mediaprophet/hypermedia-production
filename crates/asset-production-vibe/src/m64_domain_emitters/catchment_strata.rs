//! Authoritative Cotter Bend `catchment-600m.m64` `Mode 0x02` (`M64StrataColumnRecord`) Builder (`WP-12`, `WP-14`, `WP-15`).
//!
//! Anchored at Cotter Bend ACT `(-35.3240, 148.9480)` with true AHD river-pool datum
//! `elevation_datum = [531.40, 1.0]` and `M64LocalMetricHeader` `origin_offset_m = [-300.0, -531.40, -300.0]`
//! so `surface_elevation_mm` is strictly positive AHD millimetres (`~529,950..595,000 mm`, zero `-301.5 m`
//! subterranean corruption!) while `scene_y_m = surface_elevation_mm * 1e-3 - 531.40` matches `.10d`
//! terrain mesh coordinates to `< 1 mm`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::q42::m64_matter::{
    encode_hilbert3d_u64, M64ChunkDirectoryEntry, M64Header, M64LocalMetricHeader,
    M64StrataColumnRecord, COORD_FRAME_CARTESIAN_MICROMETER, LRM3_BLOCK_BYTES,
    M64_FLAG_LOCAL_METRIC_LRM3, M64_MODE_STRATA,
};

use super::{validate_domain_m64_bytes, M64EntityDomain};

/// Authoritative Cotter Bend ACT geodetic origin (`[latitude_deg, longitude_deg]`).
pub const COTTER_BEND_LAT_LON: [f64; 2] = [-35.3240, 148.9480];

/// Authoritative Cotter Bend river-pool AHD vertical datum in metres (`scene_y = ahd_m - 531.40`).
pub const COTTER_BEND_AHD_DATUM_M: f64 = 531.40;

#[inline]
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

#[inline]
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Authoritative S-meandering Cotter River thalweg X-centreline `river_x(z)` for `z in [-310, +310] m`.
#[inline]
pub fn cotter_river_x(z: f64) -> f64 {
    let oz = smoothstep(65.0, 125.0, z.abs());
    (z * 0.044).sin() * 10.0
        + (z * 0.095).sin() * 3.0
        + oz * ((z * 0.0175).sin() * 26.0 + (z * 0.0085 + 0.7).sin() * 14.0)
}

/// Analytical derivative `d(river_x)/dz` and normalized downstream 2D channel-tangent vector `(tx, tz)`.
///
/// Flow runs monotonically downstream from upstream `-Z` (`z = -305 m`) toward `+Z` (`z = +305 m`).
#[inline]
pub fn cotter_channel_tangent_xz(z: f64) -> [f64; 2] {
    let eps = 0.25;
    let dx_dz = (cotter_river_x(z + eps) - cotter_river_x(z - eps)) / (2.0 * eps);
    let len = (dx_dz * dx_dz + 1.0).sqrt();
    [dx_dz / len, 1.0 / len]
}

/// Local half-width of the active Cotter River wet channel at longitudinal station `z`.
#[inline]
pub fn cotter_channel_half_width(z: f64) -> f64 {
    let s = (z * 0.023 + 0.4).sin();
    4.8 + 2.0 * s * s
}

#[inline]
fn core_noise(x: f64, z: f64) -> f64 {
    (x * 0.11 + z * 0.07).sin() * 0.5
        + (x * 0.28 - z * 0.16).sin() * 0.22
        + (z * 0.39 + x * 0.2).cos() * 0.12
        + (x * 0.73 + z * 0.61).sin() * 0.05
}

#[inline]
fn core_height(x: f64, z: f64) -> f64 {
    let d = (x - cotter_river_x(z)).abs();
    let bank = 1.0 - (-(d / 9.0).powi(2)).exp();
    let bank_ch = 1.0 - (-(d / 6.5).powi(2)).exp();
    let valley = 0.35 + bank * (2.4 + (x.abs() - 15.0).max(0.0) * 0.22);
    let mountain = ((-z - 25.0) / 65.0).max(0.0).powf(1.4)
        * (7.0 + 12.0 * (x * 0.055 + 1.2).sin().powi(2));
    let channel_gap = 1.0 - smoothstep(-34.0, -48.0, z) * (1.0 - bank_ch);
    let m_masked = mountain * channel_gap;
    valley + m_masked + core_noise(x, z) * bank * (1.4 + m_masked * 0.17)
        - (-d * d / 16.0).exp() * 1.4
}

#[inline]
fn outer_height(x: f64, z: f64) -> f64 {
    let rx = cotter_river_x(z);
    let dx = x - rx;
    let d = dx.abs();
    let bend = -(z * 0.044).sin() * 0.45 - (z * 0.0175).sin() * 0.55;
    let bend_mag = clamp(bend.abs(), 0.0, 1.0);
    let w_ch = cotter_channel_half_width(z);
    let cut_side = (dx * (-bend)) / (d + 3.0);
    let bank_scale = w_ch + 3.2 - 1.6 * cut_side;
    let channel_t = smoothstep(2.0, bank_scale + 4.8, d);
    let bed_y = -0.50 - 0.95 * bend_mag + 0.12 * (z * 0.19).sin();
    let point_bar =
        (-cut_side).max(0.0) * (-((d - (w_ch + 1.8)) / 3.4).powi(2)).exp() * 0.95;

    let t1 = 1.95 + 0.55 * smoothstep(w_ch + 2.0, w_ch + 9.0, d);
    let t2 = t1 + 2.15 * smoothstep(24.0, 35.0, d);
    let flood_micro = 0.20 * (x * 0.07 + z * 0.05).sin() + 0.10 * (x * 0.15 - z * 0.11).cos();
    let floodplain_y = t2 + flood_micro;

    let slope_d = clamp((d - 46.0) / 220.0, 0.0, 1.25);
    let woodland_base = 21.0 * slope_d.powf(1.15);
    let woodland_undulation = (2.5 * (x * 0.021 + 0.4).sin() * (z * 0.019 - 0.3).cos()
        + 1.3 * (x * 0.047 - z * 0.039).sin()
        + 0.55 * core_noise(x * 0.55, z * 0.55))
        * smoothstep(32.0, 75.0, d);

    let n_rise = smoothstep(-95.0, -280.0, z);
    let n_ridge_profile = 40.0
        * n_rise.powf(1.22)
        * (0.78 + 0.22 * (x * 0.018 + 1.1).sin() * (x * 0.009).cos());
    let n_terrace = n_ridge_profile
        + 1.9 * (n_ridge_profile * 0.55).sin() * n_rise * smoothstep(45.0, 90.0, d);

    let e_headland_x = smoothstep(115.0, 275.0, x);
    let e_headland_z = smoothstep(-140.0, 40.0, z) * (1.0 - 0.35 * smoothstep(200.0, 300.0, z));
    let e_headland =
        30.0 * e_headland_x * e_headland_z * (0.82 + 0.18 * (z * 0.025 - 0.5).cos());
    let e_bench = e_headland + 1.5 * (e_headland * 0.6).sin() * e_headland_x;

    let g_z_line = -55.0 + (x + 75.0) * 0.72;
    let g_dist = (z - g_z_line).abs();
    let g_along = smoothstep(-68.0, -120.0, x) * (1.0 - smoothstep(-245.0, -295.0, x));
    let g_carve = 10.5 * g_along * (-(g_dist / 26.0).powi(2)).exp();
    let g_flank = 5.0 * g_along * (-((g_dist - 42.0) / 18.0).powi(2)).exp();

    let slope_y = woodland_base + woodland_undulation + n_terrace + e_bench - g_carve + g_flank;
    let land_y = floodplain_y + slope_y.max(0.0) * smoothstep(38.0, 72.0, d);
    bed_y + point_bar + (land_y - bed_y - point_bar) * channel_t
}

#[inline]
fn natural_height(x: f64, z: f64) -> f64 {
    let r = (x * x + z * z).sqrt();
    let s_outer = smoothstep(68.0, 112.0, r);
    let c = core_height(x, z);
    if s_outer <= 0.0 {
        c
    } else {
        let o = outer_height(x, z);
        c + (o - c) * s_outer
    }
}

/// Exact scene-local elevation `y` (metres relative to `531.40 m AHD`) matching `site/world/terrain.js`.
#[inline]
pub fn cotter_terrain_height(x: f64, z: f64) -> f64 {
    let camp_level = natural_height(-22.0, 28.0);
    let d = ((x + 22.0).powi(2) + (z - 28.0).powi(2)).sqrt();
    let t = clamp((d - 8.0) / 5.0, 0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    camp_level + (natural_height(x, z) - camp_level) * s
}

/// Monotonically non-increasing downstream hydraulic grade `y_water(z)` (metres in scene-local frame)
/// spanning `z in [-305, +305] m`.
///
/// Satisfies `dy_water / dz <= 0` (never flows uphill) while maintaining continuous wet depth
/// (`>= 0.22 m` over riffle crests, `~0.60 m` through the core bridge/camp reach, and `~1.15 m`
/// in outer meander pools including Community Grounds `z = +148 m`).
#[inline]
pub fn cotter_water_surface_y(z: f64) -> f64 {
    let zc = clamp(z, -305.0, 305.0);
    // Gentle downstream hydraulic slope (~0.85 m drop across 610 m = 0.00139 m/m gradient)
    // anchored around ~0.58 m at z = 0 so both core (-68..+68 m, thalweg ~ -1.05 m) and outer
    // reaches (thalweg ~ -0.50..-1.45 m) stay continuously submerged without flooding terraces.
    let base_grade = 0.58 - 0.00125 * zc;
    // Mild pool-riffle step modulation whose derivative is bounded <= 0 everywhere:
    // d/dz [ -0.00125*z - 0.012*sin(0.035*z) ] = -0.00125 - 0.00042*cos(...) <= -0.00083 < 0!
    base_grade - 0.012 * (0.035 * zc).sin()
}

#[inline]
fn point_to_segment_dist(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let vx = bx - ax;
    let vz = bz - az;
    let len2 = vx * vx + vz * vz;
    if len2 <= 1e-9 {
        return ((px - ax).powi(2) + (pz - az).powi(2)).sqrt();
    }
    let t = clamp(((px - ax) * vx + (pz - az) * vz) / len2, 0.0, 1.0);
    let qx = ax + t * vx;
    let qz = az + t * vz;
    ((px - qx).powi(2) + (pz - qz).powi(2)).sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoadSurfaceKind {
    Natural,
    BitumenCorridor,
    CompactedGravelApron,
}

/// Classify whether `(x, z)` lies on the sealed Cotter Road corridor or Community Grounds
/// (`CG_TERRACE_ANCHOR = (52.0, 148.0)`) / Campsite (`(-22.0, 28.0)`) gravel loop apron (`WP-12`, `WP-16`).
fn classify_road_and_community_grounds(x: f64, z: f64) -> (RoadSurfaceKind, bool) {
    // Sealed access corridor segments linking southern entry -> Campsite turnout -> Bridge -> Community Grounds (52, 148) -> northern exit
    let bridge_x = cotter_river_x(4.0);
    let corridor_pts = [
        (-48.0, -285.0),
        (-34.0, -120.0),
        (-28.0, -24.0),
        (bridge_x - 10.0, 4.0),
        (bridge_x + 10.0, 4.0),
        (36.0, 78.0),
        (52.0, 148.0),
        (68.0, 285.0),
    ];
    let mut min_road_d = f64::INFINITY;
    for pair in corridor_pts.windows(2) {
        let d = point_to_segment_dist(x, z, pair[0].0, pair[0].1, pair[1].0, pair[1].1);
        if d < min_road_d {
            min_road_d = d;
        }
    }
    let camp_spur_d = point_to_segment_dist(x, z, -28.0, -4.0, -22.0, 28.0);
    let cg_dist = ((x - 52.0).powi(2) + (z - 148.0).powi(2)).sqrt();
    let camp_dist = ((x + 22.0).powi(2) + (z - 28.0).powi(2)).sqrt();
    // OGC MUDDI buried water/power/fibre utility conduit corridor across Community Grounds
    let has_muddi_conduit = cg_dist <= 38.0 || min_road_d <= 5.5;

    if min_road_d <= 3.6 {
        (RoadSurfaceKind::BitumenCorridor, has_muddi_conduit)
    } else if camp_spur_d <= 3.2 || (cg_dist <= 32.0 && cg_dist >= 8.0) || camp_dist <= 11.5 || min_road_d <= 5.2 {
        (RoadSurfaceKind::CompactedGravelApron, has_muddi_conduit)
    } else {
        (RoadSurfaceKind::Natural, false)
    }
}

/// Configuration for [`build_cotter_bend_catchment_m64`].
#[derive(Clone, Debug)]
pub struct CotterCatchmentM64Config {
    /// Span of the valley in metres (default `600.0`, covering `[-300, +300] m` on X and Z).
    pub valley_span_m: f64,
    /// Number of `64×64` spatial chunks per axis (`1` -> `64×64` single-chunk `262,400 B` overview;
    /// `4` -> `256×256`; `10` -> `640×640` ~`0.9375 m` high-density valley chunks).
    pub chunks_per_axis: usize,
    /// Geodetic anchor `[lat_deg, lon_deg]` (default [`COTTER_BEND_LAT_LON`]).
    pub origin_lat_lon: [f64; 2],
    /// AHD datum in metres (default [`COTTER_BEND_AHD_DATUM_M`] = `531.40`).
    pub ahd_datum_m: f64,
}

impl Default for CotterCatchmentM64Config {
    fn default() -> Self {
        Self {
            valley_span_m: 600.0,
            chunks_per_axis: 1,
            origin_lat_lon: COTTER_BEND_LAT_LON,
            ahd_datum_m: COTTER_BEND_AHD_DATUM_M,
        }
    }
}

impl CotterCatchmentM64Config {
    /// Resolve region-accurate GDA2020 `[lat_deg, lon_deg]` and positive AHD vertical datum (metres)
    /// for Australian catchment, river, coastal, and marine-terrace terrain repositories.
    pub fn for_terrain_slug(slug: &str) -> Self {
        let norm = slug.trim().to_ascii_lowercase();
        let (origin_lat_lon, ahd_datum_m) = match norm.as_str() {
            "canberra-basin-terrain" => ([-35.2809, 149.1300], 578.0),
            "lake-burley-griffin-water" => ([-35.2910, 149.1290], 556.0),
            "alpine-boulder-river"
            | "snowy-high-country-terrain"
            | "snowy-catchment"
            | "talbingo-catchment"
            | "livingstone-creek" => ([-36.4550, 148.2630], 1480.0),
            "fnq-daintree-coral-terrain" => ([-16.2500, 145.4180], 42.0),
            "coral-sea-lagoon-estuary" => ([-16.4800, 145.4600], 8.5),
            "northern-rivers-caldera-terrain" => ([-28.3960, 153.2650], 185.0),
            "wilsons-brunswick-river" => ([-28.5390, 153.5510], 14.0),
            "nullarbor-bunda-karri-terrain" => ([-31.6500, 129.1000], 75.0),
            "sandstone-harbour-coast-terrain" => ([-33.8568, 151.2153], 28.0),
            "harbour-tasman-swell" => ([-33.8300, 151.2800], 6.5),
            "seq-noosa-wallum-terrain" => ([-26.3880, 153.0920], 18.0),
            "subtropical-tidal-estuary" => ([-26.3900, 153.0600], 5.5),
            "southern-ocean-cliff-surf" => ([-38.6600, 143.1000], 24.0),
            _ => (COTTER_BEND_LAT_LON, COTTER_BEND_AHD_DATUM_M),
        };
        Self {
            valley_span_m: 600.0,
            chunks_per_axis: 1,
            origin_lat_lon,
            ahd_datum_m,
        }
    }
}

fn build_cotter_strata_cell(x: f64, z: f64, ahd_datum_m: f64) -> M64StrataColumnRecord {
    let scene_y = cotter_terrain_height(x, z);
    let ahd_elev_m = ahd_datum_m + scene_y;
    let water_y = cotter_water_surface_y(z);
    let rx = cotter_river_x(z);
    let d_thalweg = (x - rx).abs();
    let half_w = cotter_channel_half_width(z) + 3.2;

    let mut rec = M64StrataColumnRecord::default();
    rec.surface_elevation_mm = (ahd_elev_m * 1000.0).round() as i32;

    // Coupled 1D/2D channel hydrology (`Q = A * v_bar`, target baseflow ~ 4.2 m^3/s)
    let raw_depth_m = if d_thalweg <= half_w + 4.0 && water_y > scene_y {
        water_y - scene_y
    } else {
        0.0
    };

    if raw_depth_m > 0.01 {
        let depth_mm = (raw_depth_m * 1000.0).round().clamp(15.0, 65000.0) as u16;
        rec.surface_fluid_depth_mm = depth_mm;
        rec.water_table_depth_mm = 0;
        let [tx, tz] = cotter_channel_tangent_xz(z);
        // Manning's velocity profile v ~ h^(2/3) * S^(1/2), faster in constriction riffles (0.25..1.45 m/s)
        let center_weight = (1.0 - (d_thalweg / (half_w + 2.5)).powi(2)).clamp(0.22, 1.0);
        let riffle_boost = if raw_depth_m < 0.55 { 1.32 } else { 0.88 };
        let speed_mm_s = (780.0 * raw_depth_m.powf(0.45) * center_weight * riffle_boost)
            .clamp(250.0, 1450.0);
        rec.fluid_velocity_xy = [
            (tx * speed_mm_s).round().clamp(-32000.0, 32000.0) as i16,
            (tz * speed_mm_s).round().clamp(-32000.0, 32000.0) as i16,
        ];
        rec.fluid_sediment_load_ppm = (14.0 + 22.0 * (speed_mm_s / 1450.0)).round() as u16;
        rec.surface_roughness_mm = 72; // Alluvial cobble/boulder bed
        // Benthic cobble-gravel over saprolite & Silurian granite/dacite bedrock
        rec.layer_thickness_mm = [80, 220, 1850, 1400, 2400, 12000];
        rec.layer_lut_index = [3, 3, 4, 5, 5, 6];
        rec.layer_moisture_pct = [255, 255, 250, 220, 140, 24];
        rec.layer_compaction_pct = [145, 165, 190, 210, 235, 255];
        rec.bulk_shear_strength_kpa = 115;
        rec.angle_of_repose_deg10 = 385;
        rec.gpr_dielectric_perm_x100 = 2850;
        rec.acoustic_p_wave_m_s = 2150;
    } else {
        let (road_kind, has_muddi) = classify_road_and_community_grounds(x, z);
        let phreatic_mm = ((scene_y - water_y).max(0.05) * 650.0)
            .round()
            .clamp(50.0, 18000.0) as u16;
        rec.water_table_depth_mm = phreatic_mm;
        rec.surface_fluid_depth_mm = 0;
        rec.fluid_velocity_xy = [0, 0];
        rec.fluid_sediment_load_ppm = 0;

        match road_kind {
            RoadSurfaceKind::BitumenCorridor => {
                rec.surface_roughness_mm = 4;
                rec.layer_thickness_mm = [65, 280, 450, 900, 2200, 12000];
                rec.layer_lut_index = [12, 11, 3, 4, 5, 6]; // Bitumen wearing course + DGB20 crushed rock roadbase
                rec.layer_moisture_pct = [12, 32, 64, 96, 72, 16];
                rec.layer_compaction_pct = [250, 245, 225, 200, 230, 255];
                rec.bulk_shear_strength_kpa = 950;
                rec.angle_of_repose_deg10 = 450;
                rec.gpr_dielectric_perm_x100 = 520;
                rec.acoustic_p_wave_m_s = 2750;
            }
            RoadSurfaceKind::CompactedGravelApron => {
                rec.surface_roughness_mm = 16;
                rec.layer_thickness_mm = [180, 360, 800, 1100, 2200, 12000];
                rec.layer_lut_index = [11, 3, 2, 4, 5, 6]; // Compacted gravel terrace / loop apron
                rec.layer_moisture_pct = [38, 72, 110, 115, 76, 16];
                rec.layer_compaction_pct = [228, 215, 185, 195, 230, 255];
                rec.bulk_shear_strength_kpa = 210;
                rec.angle_of_repose_deg10 = 395;
                rec.gpr_dielectric_perm_x100 = 610;
                rec.acoustic_p_wave_m_s = 2240;
            }
            RoadSurfaceKind::Natural => {
                // ASC 3rd Ed. Rudosol / Tenosol (riparian terrace) -> Kurosol / Dermosol (woodland slopes)
                let is_riparian = d_thalweg < 36.0;
                let root_cohesion_kpa: u16 = if is_riparian { 22 } else { 11 };
                rec.surface_roughness_mm = if is_riparian { 34 } else { 28 };
                rec.layer_thickness_mm = if is_riparian {
                    [380, 620, 1950, 1300, 2100, 11000]
                } else {
                    [290, 940, 650, 1450, 2600, 12000]
                };
                rec.layer_lut_index = [1, 2, 3, 4, 5, 6];
                let moist0 = if is_riparian { 156 } else { 78 };
                rec.layer_moisture_pct = [moist0, 142, 168, 124, 68, 14];
                rec.layer_compaction_pct = [48, 96, 158, 188, 226, 255];
                rec.bulk_shear_strength_kpa = 52 + root_cohesion_kpa;
                rec.angle_of_repose_deg10 = if is_riparian { 335 } else { 355 };
                rec.gpr_dielectric_perm_x100 = if is_riparian { 1120 } else { 710 };
                rec.acoustic_p_wave_m_s = 1880;
            }
        }
        if has_muddi {
            // Bit 7 on sub-base layer 2 marks OGC MUDDI protected buried water/power/fibre conduit envelope
            rec.layer_artefact_mask[2] |= 1 << 7;
        }
    }

    rec.update_crc();
    rec
}

/// Compile the authoritative Cotter Bend `catchment-600m.m64` (`Mode 0x02`) container.
pub fn build_cotter_bend_catchment_m64(cfg: &CotterCatchmentM64Config) -> Result<Vec<u8>, String> {
    if cfg.chunks_per_axis == 0 || cfg.chunks_per_axis > 16 {
        return Err("chunks_per_axis must be in 1..=16".into());
    }
    if !(10.0..=50_000.0).contains(&cfg.valley_span_m) {
        return Err("valley_span_m must be in 10..=50000".into());
    }
    if !(0.5..=9000.0).contains(&cfg.ahd_datum_m) {
        return Err("ahd_datum_m must be positive AHD elevation in 0.5..=9000 m".into());
    }

    let cpa = cfg.chunks_per_axis;
    let chunk_count = cpa * cpa;
    let grid_side = cpa * 64;
    let cell_spacing_m = cfg.valley_span_m / (grid_side as f64);
    let half_span = cfg.valley_span_m * 0.5;

    let dir_offset = 64 + LRM3_BLOCK_BYTES;
    let payload_start = dir_offset + chunk_count * 64;
    let chunk_payload_bytes = 4096 * 64;
    let total_file_size = payload_start + chunk_count * chunk_payload_bytes;

    let mut buffer = vec![0u8; total_file_size];

    // Write LRM3 local metric header encoding exact scene_local_y_offset_m = -ahd_datum_m
    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 4;
    lrm3.coord_frame_kind = COORD_FRAME_CARTESIAN_MICROMETER;
    let is_cotter_default = (cfg.origin_lat_lon[0] - COTTER_BEND_LAT_LON[0]).abs() < 1e-6
        && (cfg.origin_lat_lon[1] - COTTER_BEND_LAT_LON[1]).abs() < 1e-6
        && (cfg.ahd_datum_m - COTTER_BEND_AHD_DATUM_M).abs() < 1e-3;
    let anchor_uri = if is_cotter_default {
        "https://ecopunk.org/entity/catchment/cotter-bend-600m".to_string()
    } else {
        format!(
            "https://ecopunk.org/entity/catchment/gda2020/{:.4}_{:.4}_{:.2}m",
            cfg.origin_lat_lon[0], cfg.origin_lat_lon[1], cfg.ahd_datum_m
        )
    };
    lrm3.anchor_did_hash = qualia_core_db::q_hash(&anchor_uri);
    lrm3.origin_offset_m = [-half_span, -cfg.ahd_datum_m, -half_span];
    lrm3.anisotropic_scale_um = [
        (cell_spacing_m * 1_000_000.0) as f32,
        1000.0,
        (cell_spacing_m * 1_000_000.0) as f32,
    ];
    let span_mm = (cfg.valley_span_m * 1000.0).round() as i32;
    lrm3.bbox_min_um = [-span_mm / 2, 0, -span_mm / 2];
    lrm3.bbox_max_um = [span_mm / 2, 700_000, span_mm / 2];
    lrm3.update_crc();
    buffer[64..dir_offset].copy_from_slice(bytemuck::bytes_of(&lrm3));

    for cz in 0..cpa {
        for cx in 0..cpa {
            let chunk_idx = cz * cpa + cx;
            let chunk_off = payload_start + chunk_idx * chunk_payload_bytes;

            for lz in 0..64usize {
                let gz = cz * 64 + lz;
                let z = -half_span + (gz as f64 + 0.5) * cell_spacing_m;
                for lx in 0..64usize {
                    let gx = cx * 64 + lx;
                    let x = -half_span + (gx as f64 + 0.5) * cell_spacing_m;
                    let rec = build_cotter_strata_cell(x, z, cfg.ahd_datum_m);
                    let rec_off = chunk_off + (lz * 64 + lx) * 64;
                    buffer[rec_off..rec_off + 64].copy_from_slice(bytemuck::bytes_of(&rec));
                }
            }

            let digest = blake3::hash(&buffer[chunk_off..chunk_off + chunk_payload_bytes]);
            let mut uuid = [0u8; 16];
            uuid.copy_from_slice(&digest.as_bytes()[..16]);

            let mut entry = M64ChunkDirectoryEntry {
                chunk_uuid: uuid,
                spatial_hilbert_index: encode_hilbert3d_u64(cx as u32, cz as u32, 0, 4),
                byte_offset: chunk_off as u64,
                byte_length: chunk_payload_bytes as u32,
                record_count: 4096,
                srid_geodetic_code: 7844, // GDA2020 geographic / ACT Cotter Bend
                lut_bank_epoch_id: 1,
                chunk_record_mode: M64_MODE_STRATA,
                compression_flags: 0,
                bao_root_hash_prefix: [0u8; 12],
                entry_crc32c: 0,
            };
            entry.update_crc();
            let entry_off = dir_offset + chunk_idx * 64;
            buffer[entry_off..entry_off + 64].copy_from_slice(bytemuck::bytes_of(&entry));
        }
    }

    let mut header = M64Header::default();
    header.total_file_size = total_file_size as u64;
    header.spatial_origin = [cfg.origin_lat_lon[0] as f32, cfg.origin_lat_lon[1] as f32];
    header.elevation_datum = [cfg.ahd_datum_m as f32, 1.0];
    header.chunk_table_offset = dir_offset as u64;
    header.chunk_count = chunk_count as u64;
    header.container_flags = M64_FLAG_LOCAL_METRIC_LRM3 as u32;
    header.update_crc();
    buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));

    validate_domain_m64_bytes(&buffer, Some(M64EntityDomain::GeologicalTerrain))?;
    Ok(buffer)
}
