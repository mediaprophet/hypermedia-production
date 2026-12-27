// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! DEM-driven `Mode 0x02` (`M64StrataColumnRecord`) catchment strata builder.
//!
//! Replaces hardcoded `sin/cos/smoothstep` terrain and river formulas with real GeoTIFF / `.f32`
//! ELVIS LiDAR DEM ingestion feeding `terrain-erosion-solvers` priority-flood conditioning
//! (`drainage_pyramid`) and hydrostatic lake filling (`lacustrine_fill`).
//! Fails closed when no DEM is supplied.

pub mod dem;
pub mod hydrology;

pub use dem::{DemRasterInput, MAX_DEM_CELLS};
pub use hydrology::{HydrologyNetwork, ThalwegStation, extract_dem_hydrology};

use qualia_core_db::q42::m64_matter::{
    COORD_FRAME_CARTESIAN_MICROMETER, LRM3_BLOCK_BYTES, M64ChunkDirectoryEntry, M64Header,
    M64LocalMetricHeader, M64StrataColumnRecord, M64_FLAG_LOCAL_METRIC_LRM3, M64_MODE_STRATA,
    encode_hilbert3d_u64,
};

use super::{M64EntityDomain, validate_domain_m64_bytes};

/// Authoritative Cotter Bend ACT geodetic anchor (`[latitude_deg, longitude_deg]`).
pub const COTTER_BEND_LAT_LON: [f64; 2] = [-35.3240, 148.9480];

/// Authoritative Cotter Bend river-pool AHD vertical datum in metres (`scene_y = ahd_m - 531.40`).
pub const COTTER_BEND_AHD_DATUM_M: f64 = 531.40;

/// Configuration for [`build_catchment_strata_m64_from_dem`].
#[derive(Clone, Debug)]
pub struct CotterCatchmentM64Config {
    /// Span of the catchment in metres (default `600.0`, covering `[-300, +300] m` on X and Z).
    pub valley_span_m: f64,
    /// Number of `64x64` spatial chunks per axis (`1..=16`).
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
    /// Resolve region-accurate GDA2020 `[lat_deg, lon_deg]` and positive AHD vertical datum (metres).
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

fn build_strata_cell_from_hydrology(
    x: f64,
    z: f64,
    dem: &DemRasterInput,
    hydro: &HydrologyNetwork,
    ahd_datum_m: f64,
) -> M64StrataColumnRecord {
    let ahd_elev_m = dem.sample_bilinear_m(x, z);
    let mut rec = M64StrataColumnRecord::default();
    rec.surface_elevation_mm = (ahd_elev_m * 1000.0).round() as i32;

    let gx = (((x - dem.origin_offset_m[0]) / dem.cell_size_m).floor() as isize)
        .clamp(0, (dem.width - 1) as isize) as usize;
    let gz = (((z - dem.origin_offset_m[1]) / dem.cell_size_m).floor() as isize)
        .clamp(0, (dem.height - 1) as isize) as usize;
    let h_idx = gz * hydro.width + gx;

    let depth_m = hydro.water_depth_m[h_idx] as f64;
    if hydro.channel_mask[h_idx] && depth_m > 0.01 {
        let depth_mm = (depth_m * 1000.0).round().clamp(15.0, 65_000.0) as u16;
        let vel = hydro.velocity_xz_mps[h_idx];
        let speed_mm_s = ((vel[0] * vel[0] + vel[1] * vel[1]).sqrt() * 1000.0).clamp(0.0, 32_000.0);
        rec.surface_fluid_depth_mm = depth_mm;
        rec.water_table_depth_mm = 0;
        rec.fluid_velocity_xy = [
            (vel[0] * 1000.0).round().clamp(-32_000.0, 32_000.0) as i16,
            (vel[1] * 1000.0).round().clamp(-32_000.0, 32_000.0) as i16,
        ];
        rec.fluid_sediment_load_ppm = (14.0 + 22.0 * (speed_mm_s / 1450.0).min(2.0)).round() as u16;
        rec.surface_roughness_mm = 72;
        rec.layer_thickness_mm = [80, 220, 1850, 1400, 2400, 12000];
        rec.layer_lut_index = [3, 3, 4, 5, 5, 6];
        rec.layer_moisture_pct = [255, 255, 250, 220, 140, 24];
        rec.layer_compaction_pct = [145, 165, 190, 210, 235, 255];
        rec.bulk_shear_strength_kpa = 115;
        rec.angle_of_repose_deg10 = 385;
        rec.gpr_dielectric_perm_x100 = 2850;
        rec.acoustic_p_wave_m_s = 2150;
    } else {
        let phreatic_mm = ((ahd_elev_m - ahd_datum_m).max(0.05) * 650.0)
            .round()
            .clamp(50.0, 18_000.0) as u16;
        let is_riparian = hydro.lake_shore_mask[h_idx] > 0.05
            || hydro.flow_accumulation[h_idx] >= (hydro.max_accumulation_cells * 0.08).max(2.0);
        let root_cohesion_kpa: u16 = if is_riparian { 22 } else { 11 };

        rec.water_table_depth_mm = phreatic_mm;
        rec.surface_fluid_depth_mm = 0;
        rec.fluid_velocity_xy = [0, 0];
        rec.fluid_sediment_load_ppm = 0;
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

    rec.update_crc();
    rec
}

/// Compiles a real GeoTIFF / `.f32` DEM into a validated `Mode 0x02` (`M64StrataColumnRecord`)
/// catchment container using `terrain-erosion-solvers` hydrology extraction.
pub fn build_catchment_strata_m64_from_dem(
    cfg: &CotterCatchmentM64Config,
    dem: &DemRasterInput,
) -> Result<Vec<u8>, String> {
    if cfg.chunks_per_axis == 0 || cfg.chunks_per_axis > 16 {
        return Err("chunks_per_axis must be in 1..=16".into());
    }
    if !(10.0..=50_000.0).contains(&cfg.valley_span_m) {
        return Err("valley_span_m must be in 10..=50000".into());
    }
    if !(0.5..=9000.0).contains(&cfg.ahd_datum_m) {
        return Err("ahd_datum_m must be positive AHD elevation in 0.5..=9000 m".into());
    }

    let min_accum = ((dem.width * dem.height) as f32 * 0.02).max(3.0);
    let hydro = extract_dem_hydrology(dem, min_accum, None)?;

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

    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 4;
    lrm3.coord_frame_kind = COORD_FRAME_CARTESIAN_MICROMETER;
    let anchor_uri = format!(
        "https://ecopunk.org/entity/catchment/gda2020/{:.4}_{:.4}_{:.2}m",
        cfg.origin_lat_lon[0], cfg.origin_lat_lon[1], cfg.ahd_datum_m
    );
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
                    let rec = build_strata_cell_from_hydrology(x, z, dem, &hydro, cfg.ahd_datum_m);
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
                srid_geodetic_code: 7844,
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

/// Fail-closed legacy entrypoint: refuses to synthesize hardcoded `sin/cos/smoothstep` terrain.
///
/// Supply a real GeoTIFF or `.f32` ELVIS LiDAR DEM via [`build_catchment_strata_m64_from_dem`].
pub fn build_cotter_bend_catchment_m64(_cfg: &CotterCatchmentM64Config) -> Result<Vec<u8>, String> {
    Err(
        "Missing required DEM input: hardcoded sin/cos terrain fallback has been retired. \
         Call build_catchment_strata_m64_from_dem(cfg, &dem) with a real GeoTIFF or .f32 ELVIS LiDAR DEM."
            .into(),
    )
}
