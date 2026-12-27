// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! DEM-Driven Channel-Conforming Watercourse Spline-Ribbon Generator & `.hmc` (`QBDL`) Bundler.
//!
//! Ingests a real GeoTIFF or `.f32` ELVIS LiDAR DEM via [`DemRasterInput`], runs
//! `terrain-erosion-solvers` priority-flood conditioning (`drainage_pyramid`) and hydrostatic
//! lake filling (`lacustrine_fill`) via [`extract_dem_hydrology`], and generates a continuous
//! channel-conforming water surface ribbon along the extracted thalweg spline:
//! - Monotonically non-increasing downstream hydraulic grade (`dy_water <= 0`);
//! - Left and right outer bank skirts tucked laterally underneath rising DEM riverbanks for
//!   hardware depth-buffer shoreline clipping;
//! - Per-vertex downstream flow vectors `(flow_dir_x, flow_dir_z)`, Manning flow speed
//!   `flow_speed_mps`, bed bathymetry `depth_m`, and signed lateral `shore_dist_m`;
//! - Packages 4 KB-aligned `.hmc` (`QBDL`) with TOC-inlined `EmfField.inline_envelope`
//!   (`epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012`).
//!
//! Fails closed when no DEM is supplied (zero `sin/cos/smoothstep` production terrain fallback).

#[cfg(test)]
mod tests;

use qualia_core_db::bundle::{
    BundleWriter, CommonsMaturityTier, OntologicalEntityRecord, OntologicalIndex, TierChunkEntry,
    WavebandCoverageDescriptor, WavebandDomain,
};
use qualia_core_db::container_10d::{
    MaterialRecord, OpacityMode, SubmeshRange, attach_material_section,
    attach_texture_coordinate_section,
};
use qualia_core_db::q_hash;
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{
    Compile10dExtras, compile_mesh_to_10d_with_extras_and_frames,
    upgrade_legacy_10d_to_holographic_v2,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::hmc_toc_metadata::{
    EmfFieldTocMeta, HmcTocEntryMeta, encode_enriched_hmc_entry_meta,
};
use crate::m64_domain_emitters::catchment_strata::{
    COTTER_BEND_AHD_DATUM_M, DemRasterInput, HydrologyNetwork, ThalwegStation,
    extract_dem_hydrology,
};

/// Authoritative per-vertex hydrodynamics & shoreline record for a DEM-derived watercourse ribbon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterRibbonVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Unit 2D downstream channel-tangent flow direction `(flow_x, flow_z)`.
    pub flow_dir_xz: [f32; 2],
    /// Local cross-sectional surface flow speed in `m/s`.
    pub flow_speed_mps: f32,
    /// Signed distance to lateral wet/dry bank (`> 0` open channel, `0` wet/dry edge, `< 0` tucked skirt).
    pub shore_dist_m: f32,
    /// Local water column depth `max(0, y_water - y_bed)` in metres.
    pub depth_m: f32,
}

/// Configuration for [`generate_dem_watercourse_ribbon`].
#[derive(Clone, Copy, Debug)]
pub struct CotterRiverRibbonConfig {
    /// Minimum longitudinal samples along the extracted thalweg (clamped to `>= 4`).
    pub longitudinal_steps: usize,
    /// Cross-channel subdivisions across `[left_skirt .. right_skirt]` (default `16`).
    pub cross_steps: usize,
    /// Lateral tuck distance (metres) extending outer bank vertices under rising DEM banks (default `0.8`).
    pub bank_skirt_tuck_m: f64,
    /// Vertical tuck drop (metres) on outer skirt vertices under steep terrain banks (default `0.06`).
    pub bank_skirt_drop_m: f64,
    /// Reference AHD vertical datum (metres) subtracted to produce scene-local `Y` coordinates.
    pub ahd_datum_m: f64,
    /// Minimum D8 flow accumulation cells to classify a channel cell.
    pub min_accum_cells: f32,
}

impl Default for CotterRiverRibbonConfig {
    fn default() -> Self {
        Self {
            longitudinal_steps: 150,
            cross_steps: 16,
            bank_skirt_tuck_m: 0.8,
            bank_skirt_drop_m: 0.06,
            ahd_datum_m: COTTER_BEND_AHD_DATUM_M,
            min_accum_cells: 6.0,
        }
    }
}

impl CotterRiverRibbonConfig {
    /// Compact `LOD1` configuration for mobile/edge devices.
    pub fn mobile_lod1() -> Self {
        Self {
            longitudinal_steps: 75,
            cross_steps: 8,
            ..Self::default()
        }
    }
}

/// Generated watercourse spline-ribbon geometry, extracted DEM hydrology summary, and sealed `.10d` bytes.
#[derive(Clone, Debug)]
pub struct GeneratedCotterRiverRibbon {
    pub vertices: Vec<WaterRibbonVertex>,
    pub triangles: Vec<[u32; 3]>,
    pub container_10d: Vec<u8>,
    pub min_bounds: [f32; 3],
    pub max_bounds: [f32; 3],
}

/// Linearly interpolates a [`ThalwegStation`] along normalized arc parameter `u in [0, 1]`.
fn interpolate_thalweg(stations: &[ThalwegStation], u: f64) -> ThalwegStation {
    let max_idx = (stations.len() - 1) as f64;
    let f = (u.clamp(0.0, 1.0)) * max_idx;
    let i0 = f.floor() as usize;
    let i1 = (i0 + 1).min(stations.len() - 1);
    let t = f - (i0 as f64);
    let a = stations[i0];
    let b = stations[i1];
    let lerp = |x: f64, y: f64| x + (y - x) * t;
    let dx = lerp(a.flow_dir_xz[0], b.flow_dir_xz[0]);
    let dz = lerp(a.flow_dir_xz[1], b.flow_dir_xz[1]);
    let dlen = (dx * dx + dz * dz).sqrt().max(1e-6);
    ThalwegStation {
        grid_x: a.grid_x,
        grid_z: a.grid_z,
        world_x_m: lerp(a.world_x_m, b.world_x_m),
        world_z_m: lerp(a.world_z_m, b.world_z_m),
        bed_elevation_m: lerp(a.bed_elevation_m, b.bed_elevation_m),
        water_surface_m: lerp(a.water_surface_m, b.water_surface_m),
        depth_m: lerp(a.depth_m, b.depth_m),
        bank_half_width_left_m: lerp(a.bank_half_width_left_m, b.bank_half_width_left_m),
        bank_half_width_right_m: lerp(a.bank_half_width_right_m, b.bank_half_width_right_m),
        flow_dir_xz: [dx / dlen, dz / dlen],
        flow_speed_mps: lerp(a.flow_speed_mps, b.flow_speed_mps),
        accumulation_cells: a.accumulation_cells + (b.accumulation_cells - a.accumulation_cells) * (t as f32),
    }
}

/// Generates a continuous channel-conforming watercourse ribbon mesh and sealed Holographic 10D v2
/// `.10d` container directly from a real GeoTIFF / `.f32` DEM and its extracted hydrology.
pub fn generate_dem_watercourse_ribbon(
    dem: &DemRasterInput,
    cfg: &CotterRiverRibbonConfig,
    entity_iri: &str,
) -> Result<GeneratedCotterRiverRibbon, String> {
    if cfg.longitudinal_steps < 4 || cfg.longitudinal_steps > 4096 {
        return Err("longitudinal_steps must be in 4..=4096".into());
    }
    if cfg.cross_steps < 4 || cfg.cross_steps > 128 {
        return Err("cross_steps must be in 4..=128".into());
    }
    if !(0.0..=5.0).contains(&cfg.bank_skirt_tuck_m) {
        return Err("bank_skirt_tuck_m must be in 0.0..=5.0 m".into());
    }

    let min_acc = cfg
        .min_accum_cells
        .max(2.0)
        .min(((dem.width * dem.height) as f32) * 0.25);
    let hydro: HydrologyNetwork = extract_dem_hydrology(dem, min_acc, None)?;
    if hydro.thalweg.len() < 2 {
        return Err("Extracted DEM thalweg contains fewer than 2 stations".into());
    }

    let nz = cfg.longitudinal_steps;
    let nx = cfg.cross_steps;
    let v_count = (nz + 1) * (nx + 1);
    let t_count = nz * nx * 2;

    let mut vertices = Vec::with_capacity(v_count);
    let mut positions = Vec::with_capacity(v_count);
    let mut normals = Vec::with_capacity(v_count);
    let mut tangents = Vec::with_capacity(v_count);
    let mut uvs = Vec::with_capacity(v_count);
    let mut flow_colors = Vec::with_capacity(v_count);

    let mut min_b = [f32::INFINITY; 3];
    let mut max_b = [f32::NEG_INFINITY; 3];
    let mut arc_len_m = 0.0f64;
    let mut prev_center: Option<[f64; 2]> = None;
    let mut prev_water_local_y = f64::INFINITY;

    for j in 0..=nz {
        let u = j as f64 / nz as f64;
        let st = interpolate_thalweg(&hydro.thalweg, u);
        if let Some([px, pz]) = prev_center {
            arc_len_m += ((st.world_x_m - px).powi(2) + (st.world_z_m - pz).powi(2)).sqrt();
        }
        prev_center = Some([st.world_x_m, st.world_z_m]);

        let [tx, tz] = st.flow_dir_xz;
        // Perpendicular unit normal pointing toward right bank (+side)
        let lat_x = -tz;
        let lat_z = tx;

        let bed_local_y = st.bed_elevation_m - cfg.ahd_datum_m;
        let water_local_y = (st.water_surface_m - cfg.ahd_datum_m)
            .min(prev_water_local_y)
            .max(bed_local_y + 0.16);
        prev_water_local_y = prev_water_local_y.min(water_local_y);

        let hw_l = st.bank_half_width_left_m.max(1.0);
        let hw_r = st.bank_half_width_right_m.max(1.0);
        let wet_width = hw_l + hw_r;
        let v_coord = (arc_len_m / 18.0) as f32;

        for i in 0..=nx {
            let u_frac = i as f64 / nx as f64;
            let (lat_offset, signed_shore_m, y_vert) = if i == 0 {
                (
                    -(hw_l + cfg.bank_skirt_tuck_m),
                    -cfg.bank_skirt_tuck_m,
                    water_local_y - cfg.bank_skirt_drop_m,
                )
            } else if i == nx {
                (
                    hw_r + cfg.bank_skirt_tuck_m,
                    -cfg.bank_skirt_tuck_m,
                    water_local_y - cfg.bank_skirt_drop_m,
                )
            } else {
                let inner_t = (i - 1) as f64 / ((nx - 2).max(1) as f64);
                let off = -hw_l + inner_t * wet_width;
                let dist_to_bank = (off + hw_l).min(hw_r - off).max(0.0);
                let local_bed_y = dem.sample_bilinear_m(
                    st.world_x_m + lat_x * off,
                    st.world_z_m + lat_z * off,
                ) - cfg.ahd_datum_m;
                let y_safe = if inner_t > 0.05 && inner_t < 0.95 {
                    water_local_y.max(local_bed_y + 0.02)
                } else {
                    water_local_y
                };
                (off, dist_to_bank, y_safe)
            };

            let wx = st.world_x_m + lat_x * lat_offset;
            let wz = st.world_z_m + lat_z * lat_offset;
            let local_bed = dem.sample_bilinear_m(wx, wz) - cfg.ahd_datum_m;
            let depth_m = (y_vert - local_bed).max(0.0) as f32;
            let bank_profile = ((signed_shore_m.max(0.0)) / (0.5 * wet_width).max(0.5))
                .clamp(0.0, 1.0)
                .powf(0.45);
            let speed_mps = (st.flow_speed_mps * (0.28 + 0.95 * bank_profile)) as f32;

            let pos = [wx as f32, y_vert as f32, wz as f32];
            for axis in 0..3 {
                min_b[axis] = min_b[axis].min(pos[axis]);
                max_b[axis] = max_b[axis].max(pos[axis]);
            }

            let nrm = [0.0f32, 1.0, 0.0];
            let uv = [u_frac as f32, v_coord];
            let flow_dir = [tx as f32, tz as f32];

            vertices.push(WaterRibbonVertex {
                position: pos,
                normal: nrm,
                uv,
                flow_dir_xz: flow_dir,
                flow_speed_mps: speed_mps,
                shore_dist_m: signed_shore_m as f32,
                depth_m,
            });
            positions.push(pos);
            normals.push(nrm);
            tangents.push([flow_dir[0], 0.0, flow_dir[1], 1.0]);
            uvs.push(uv);
            flow_colors.push([
                (flow_dir[0] * 0.5 + 0.5).clamp(0.0, 1.0),
                (flow_dir[1] * 0.5 + 0.5).clamp(0.0, 1.0),
                (speed_mps / 2.5).clamp(0.0, 1.0),
                ((signed_shore_m as f32 + 1.0) / 12.0).clamp(0.0, 1.0),
            ]);
        }
    }

    let cols = (nx + 1) as u32;
    let mut triangles = Vec::with_capacity(t_count);
    for j in 0..(nz as u32) {
        for i in 0..(nx as u32) {
            let a = j * cols + i;
            let b = a + cols;
            triangles.push([a, b, a + 1]);
            triangles.push([a + 1, b, b + 1]);
        }
    }

    let mesh = Mesh {
        positions,
        triangles: triangles.clone(),
        min: min_b,
        max: max_b,
    };

    let base_10d = compile_mesh_to_10d_with_extras_and_frames(
        &mesh,
        &[],
        None,
        Compile10dExtras {
            topology: false,
            spatial_index: true,
        },
        Some(&flow_colors),
        Some(&normals),
        Some(&tangents),
    )
    .map_err(|e| format!("Watercourse ribbon .10d base encode failed: {e:?}"))?;

    let uv_10d = attach_texture_coordinate_section(&base_10d, &uvs)
        .map_err(|e| format!("Watercourse ribbon UV01 attach failed: {e:?}"))?;

    let mat_id = q_hash("urn:qualia:material:hydrology:dem-watercourse").max(1);
    let water_mat = MaterialRecord {
        id: mat_id,
        opacity_mode: OpacityMode::Blend,
        double_sided: true,
        wind_animated: false,
        base_color: [0.11, 0.16, 0.09, 0.68],
        roughness: 0.12,
        metallic: 0.04,
        ior: 1.333,
        transmission_weight: 0.88,
        ..MaterialRecord::legacy_default()
    };
    let range = SubmeshRange {
        first_index: 0,
        index_count: (triangles.len() * 3) as u32,
        material_id: mat_id,
        semantic_id: q_hash(entity_iri),
    };
    let mat_10d = attach_material_section(&uv_10d, &[water_mat], &[range], range.index_count)
        .map_err(|e| format!("Watercourse ribbon MAT attach failed: {e:?}"))?;

    let c = mesh.centroid();
    let sealed_10d = upgrade_legacy_10d_to_holographic_v2(
        &mat_10d,
        entity_iri,
        1,
        [0.0, 3.0, 2.0, c[0], c[1], c[2], 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("Watercourse ribbon HOLO v2 seal failed: {e:?}"))?;

    Ok(GeneratedCotterRiverRibbon {
        vertices,
        triangles,
        container_10d: sealed_10d,
        min_bounds: min_b,
        max_bounds: max_b,
    })
}

/// Fail-closed legacy entrypoint: refuses to generate a river ribbon without a real DEM.
pub fn generate_cotter_river_spline_ribbon(
    _cfg: &CotterRiverRibbonConfig,
    _entity_iri: &str,
) -> Result<GeneratedCotterRiverRibbon, String> {
    Err(
        "Missing required DEM input: hardcoded sin/cos river ribbon fallback has been retired. \
         Call generate_dem_watercourse_ribbon(&dem, cfg, entity_iri) with a real GeoTIFF or .f32 DEM."
            .into(),
    )
}

/// Packages a 4 KB-aligned `QBDL` `.hmc` water bundle derived from a real GeoTIFF / `.f32` DEM
/// with TOC-inlined `EmfField.inline_envelope` (`epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012`).
pub fn build_dem_watercourse_hmc(
    dem: &DemRasterInput,
    cfg: &CotterRiverRibbonConfig,
    hydrology_q42_bytes: Option<&[u8]>,
    optional_water_optics_emf: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    let entity_iri = "https://ecopunk.org/entity/hydrology/cotter-bend-river";
    let lod0 = generate_dem_watercourse_ribbon(dem, cfg, entity_iri)?;
    let lod1_cfg = CotterRiverRibbonConfig {
        longitudinal_steps: (cfg.longitudinal_steps / 2).max(8),
        cross_steps: (cfg.cross_steps / 2).max(4),
        ..*cfg
    };
    let lod1 = generate_dem_watercourse_ribbon(dem, &lod1_cfg, &format!("{entity_iri}#lod1"))?;

    let mut inline_env = BTreeMap::new();
    inline_env.insert("epsilon_relative".into(), 78.4);
    inline_env.insert("conductivity_s_per_m".into(), 0.012);
    inline_env.insert("mu_relative".into(), 1.0);
    inline_env.insert("temperature_c".into(), 14.0);
    inline_env.insert("salinity_psu".into(), 0.12);

    let geom_meta_override = HmcTocEntryMeta {
        role: Some("water_surface".into()),
        inline_envelope: Some(inline_env.clone()),
        emf_field: Some(EmfFieldTocMeta {
            inline_envelope: Some(inline_env),
        }),
        ..HmcTocEntryMeta::default()
    };

    let mut writer = BundleWriter::new().with_page_align_4096(true);
    let geom_meta = encode_enriched_hmc_entry_meta(
        None,
        "geometry/water-surface.10d",
        "10d",
        &lod0.container_10d,
        Some(&geom_meta_override),
    )?;
    writer
        .add_file("geometry/water-surface.10d", "10d", lod0.container_10d.clone(), geom_meta)
        .map_err(|e| e.to_string())?;

    let lod1_meta = encode_enriched_hmc_entry_meta(
        None,
        "lods/water-surface-lod1.10d",
        "10d",
        &lod1.container_10d,
        None,
    )?;
    writer
        .add_file("lods/water-surface-lod1.10d", "10d", lod1.container_10d.clone(), lod1_meta)
        .map_err(|e| e.to_string())?;

    if let Some(q42) = hydrology_q42_bytes {
        writer
            .add_file("ontology/hydrology.q42", "q42", q42.to_vec(), None)
            .map_err(|e| e.to_string())?;
    }
    if let Some(emf) = optional_water_optics_emf {
        let emf_meta =
            encode_enriched_hmc_entry_meta(None, "fields/water-optics.emf", "emf", emf, None)?;
        writer
            .add_file("fields/water-optics.emf", "emf", emf.to_vec(), emf_meta)
            .map_err(|e| e.to_string())?;
    }

    let planned = writer.planned_entries().map_err(|e| e.to_string())?;
    let mut index = OntologicalIndex::new(
        "did:q42:chronicle:cotter-bend-river",
        CommonsMaturityTier::M1StructurallyAndCohortParameterized,
    );
    index.entities.push(OntologicalEntityRecord {
        uri: entity_iri.into(),
        kind: "STEP".into(),
        scale_min_m: 0.25,
        scale_max_m: (dem.width.max(dem.height) as f64) * dem.cell_size_m,
        cohort_ids: Vec::new(),
    });
    for (tier_idx, key) in [
        (1u8, "geometry/water-surface.10d"),
        (3u8, "lods/water-surface-lod1.10d"),
    ] {
        if let Some(e) = planned.iter().find(|p| p.key == key) {
            index.tier_chunk_table.push(TierChunkEntry {
                uri: entity_iri.into(),
                tier: tier_idx,
                entry_key: e.key.clone(),
                byte_offset: e.offset,
                byte_length: e.length,
                sha256_hex: format!(
                    "{:x}",
                    Sha256::digest(if tier_idx == 1 {
                        &lod0.container_10d
                    } else {
                        &lod1.container_10d
                    })
                ),
            });
        }
    }
    index.waveband_coverage.push(WavebandCoverageDescriptor {
        wave_domain: WavebandDomain::ElectromagneticEmf,
        min_freq_hz: 3.7e14,
        max_freq_hz: 7.9e14,
        representation: "inline_envelope(epsilon_relative=78.4,conductivity_s_per_m=0.012)".into(),
        provenance_uri: entity_iri.into(),
    });
    writer.add_ontological_index(&index).map_err(|e| e.to_string())?;
    writer.build().map_err(|e| e.to_string())
}

/// Fail-closed legacy entrypoint: refuses to bundle a watercourse `.hmc` without a real DEM.
pub fn build_cotter_river_water_hmc(
    _hydrology_q42_bytes: Option<&[u8]>,
    _optional_water_optics_emf: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    Err(
        "Missing required DEM input: hardcoded sin/cos river fallback has been retired. \
         Call build_dem_watercourse_hmc(&dem, &cfg, q42, emf) with a real GeoTIFF or .f32 DEM."
            .into(),
    )
}
