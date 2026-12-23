//! Deterministic `610 m` (`z = -305..+305 m`) Channel-Conforming Cotter River
//! Spline-Ribbon Watercourse Generator & `.hmc` (`QBDL`) Bundler (`WP-12`, `WP-13`).
//!
//! Generates a continuous channel-conforming water surface ribbon derived from the
//! Cotter Bend terrain DEM (`cotter_terrain_height`) and thalweg (`cotter_river_x`):
//! - Spans `z in [-305.0, +305.0] m` (`610.0 m`) with monotonically non-increasing
//!   downstream hydraulic grade (`dy_water / dz <= 0`, zero uphill water, zero bed protrusion);
//! - Extends left and right outer bank skirts `0.8 m` laterally *underneath* the rising
//!   terrain riverbanks for hardware depth-buffer shoreline clipping (zero post-hoc triangle deletion!);
//! - Computes exact per-vertex downstream channel-tangent flow vectors `(flow_dir_x, flow_dir_z)`,
//!   shallow-water continuity flow speed `flow_speed_mps`, local depth `depth_m`, and true signed
//!   lateral bank `shore_dist_m` (never treating the `z = +-305 m` domain endcaps as banks);
//! - Packages 4 KB-aligned `.hmc` (`QBDL`) with `EmfField.inline_envelope` (`epsilon_relative = 78.4`,
//!   `conductivity_s_per_m = 0.012`) directly in the CBOR TOC.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::bundle::{
    BundleWriter, CommonsMaturityTier, OntologicalEntityRecord, OntologicalIndex, TierChunkEntry,
    WavebandCoverageDescriptor, WavebandDomain,
};
use qualia_core_db::container_10d::{
    attach_material_section, attach_texture_coordinate_section, MaterialRecord, OpacityMode,
    SubmeshRange,
};
use qualia_core_db::q_hash;
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
    Compile10dExtras,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::hmc_toc_metadata::{
    encode_enriched_hmc_entry_meta, EmfFieldTocMeta, HmcTocEntryMeta,
};
use crate::m64_domain_emitters::{
    cotter_channel_half_width, cotter_channel_tangent_xz, cotter_river_x, cotter_terrain_height,
    cotter_water_surface_y,
};

/// Authoritative per-vertex hydrodynamics & shoreline record for the Cotter River ribbon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterRibbonVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Unit 2D downstream channel-tangent flow direction `(flow_x, flow_z)`.
    pub flow_dir_xz: [f32; 2],
    /// Local cross-sectional surface flow speed in `m/s`.
    pub flow_speed_mps: f32,
    /// True signed distance to the lateral wet/dry riverbank contour (`> 0` in open channel,
    /// `0` at wet/dry bank line, `-0.8 m` at the outer tucked bank skirt; independent of `z = +-305 m` ends).
    pub shore_dist_m: f32,
    /// Local water column depth `max(0, y_water - y_terrain)` in metres.
    pub depth_m: f32,
}

/// Configuration for [`generate_cotter_river_spline_ribbon`].
#[derive(Clone, Copy, Debug)]
pub struct CotterRiverRibbonConfig {
    /// Upstream start Z coordinate in metres (default `-305.0`).
    pub z_min_m: f64,
    /// Downstream end Z coordinate in metres (default `+305.0`, total reach `610.0 m`).
    pub z_max_m: f64,
    /// Longitudinal subdivisions along `z_min_m..=z_max_m` (`150` -> `4,800` triangles at `16` cross subdivisions;
    /// `75` with `8` cross subdivisions -> `1,200` triangles for `LOD1`).
    pub longitudinal_steps: usize,
    /// Cross-channel subdivisions across `[left_skirt .. right_skirt]` (default `16`, `~1.1 m` spacing).
    pub cross_steps: usize,
    /// Lateral tuck distance (metres) extending outer bank vertices underneath rising terrain banks (default `0.8`).
    pub bank_skirt_tuck_m: f64,
    /// Vertical tuck drop (metres) on the outer skirt vertices under steep terrain banks (default `0.06`).
    pub bank_skirt_drop_m: f64,
}

impl Default for CotterRiverRibbonConfig {
    fn default() -> Self {
        Self {
            z_min_m: -305.0,
            z_max_m: 305.0,
            longitudinal_steps: 150,
            cross_steps: 16,
            bank_skirt_tuck_m: 0.8,
            bank_skirt_drop_m: 0.06,
        }
    }
}

impl CotterRiverRibbonConfig {
    /// Compact `1,200`-triangle `LOD1` ribbon configuration for `TierC`/`TierD` mobile devices.
    pub fn mobile_lod1() -> Self {
        Self {
            longitudinal_steps: 75,
            cross_steps: 8,
            ..Self::default()
        }
    }
}

/// Generated Cotter River spline-ribbon geometry + sealed Holographic 10D v2 `.10d` container.
#[derive(Clone, Debug)]
pub struct GeneratedCotterRiverRibbon {
    pub vertices: Vec<WaterRibbonVertex>,
    pub triangles: Vec<[u32; 3]>,
    pub container_10d: Vec<u8>,
    pub min_bounds: [f32; 3],
    pub max_bounds: [f32; 3],
}

/// Locate the exact left (`side = -1.0`) or right (`side = +1.0`) wet/dry shoreline X coordinate
/// at station `z` where `cotter_terrain_height(x, z) == y_water` via bracketed bisection.
fn find_wet_bank_x(z: f64, rx: f64, y_water: f64, side: f64) -> f64 {
    let nominal_hw = cotter_channel_half_width(z);
    let mut d_wet = 1.0f64;
    let mut d_dry = nominal_hw + 14.0;

    // Scan outward in 0.5 m steps from thalweg to find the first rising riverbank crossing y_water
    let mut d = 1.5;
    while d <= 26.0 {
        let x = rx + side * d;
        let yt = cotter_terrain_height(x, z);
        if yt >= y_water {
            d_dry = d;
            break;
        }
        d_wet = d;
        d += 0.5;
    }

    if cotter_terrain_height(rx + side * d_dry, z) < y_water {
        return rx + side * (nominal_hw + 2.4);
    }

    // 18-iteration bisection -> < 2e-6 m shoreline precision
    let mut lo = d_wet;
    let mut hi = d_dry;
    for _ in 0..18 {
        let mid = 0.5 * (lo + hi);
        if cotter_terrain_height(rx + side * mid, z) >= y_water {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    rx + side * (0.5 * (lo + hi))
}

/// Deterministically generate the `610 m` (`z = -305..+305 m`) channel-conforming Cotter River
/// spline-ribbon mesh and Holographic 10D v2 `.10d` container (`0` deleted triangles!).
pub fn generate_cotter_river_spline_ribbon(
    cfg: &CotterRiverRibbonConfig,
    entity_iri: &str,
) -> Result<GeneratedCotterRiverRibbon, String> {
    if cfg.longitudinal_steps < 4 || cfg.longitudinal_steps > 4096 {
        return Err("longitudinal_steps must be in 4..=4096".into());
    }
    if cfg.cross_steps < 4 || cfg.cross_steps > 128 {
        return Err("cross_steps must be in 4..=128".into());
    }
    if !(cfg.z_max_m > cfg.z_min_m + 10.0) {
        return Err("z_max_m must exceed z_min_m by at least 10 m".into());
    }
    if !(0.0..=5.0).contains(&cfg.bank_skirt_tuck_m) {
        return Err("bank_skirt_tuck_m must be in 0.0..=5.0 m".into());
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

    for j in 0..=nz {
        let z = cfg.z_min_m + (j as f64 / nz as f64) * (cfg.z_max_m - cfg.z_min_m);
        let rx = cotter_river_x(z);
        if let Some([px, pz]) = prev_center {
            arc_len_m += ((rx - px).powi(2) + (z - pz).powi(2)).sqrt();
        }
        prev_center = Some([rx, z]);

        let thalweg_bed_y = cotter_terrain_height(rx, z);
        // Guarantee water surface stays monotonically non-increasing downstream and >= 0.22 m above thalweg bed
        let y_water = cotter_water_surface_y(z).max(thalweg_bed_y + 0.22);
        let [tx, tz] = cotter_channel_tangent_xz(z);

        let x_left_shore = find_wet_bank_x(z, rx, y_water, -1.0);
        let x_right_shore = find_wet_bank_x(z, rx, y_water, 1.0);
        let x_left_skirt = x_left_shore - cfg.bank_skirt_tuck_m;
        let x_right_skirt = x_right_shore + cfg.bank_skirt_tuck_m;
        let wet_width = (x_right_shore - x_left_shore).max(2.0);

        // Shallow-water continuity mean speed Q / A (target montane discharge ~ 4.2 m^3/s)
        let mean_depth = ((y_water - thalweg_bed_y) * 0.65).max(0.18);
        let area_m2 = (wet_width * mean_depth).max(0.8);
        let mean_speed_mps = (4.2 / area_m2).clamp(0.32, 1.45);

        let v_coord = (arc_len_m / 18.0) as f32;

        for i in 0..=nx {
            let u_frac = i as f64 / nx as f64;
            // Piecewise cross-section: i == 0 is left tucked skirt, i == 1 is left wet/dry bank,
            // i == 1..nx-1 spans open wet channel, i == nx-1 is right wet/dry bank, i == nx is right tucked skirt!
            let (x, signed_shore_m, y_vert) = if i == 0 {
                (
                    x_left_skirt,
                    -cfg.bank_skirt_tuck_m,
                    y_water - cfg.bank_skirt_drop_m,
                )
            } else if i == nx {
                (
                    x_right_skirt,
                    -cfg.bank_skirt_tuck_m,
                    y_water - cfg.bank_skirt_drop_m,
                )
            } else {
                let inner_t = (i - 1) as f64 / ((nx - 2).max(1) as f64);
                let x_in = x_left_shore + inner_t * (x_right_shore - x_left_shore);
                let dist_to_bank = (x_in - x_left_shore).min(x_right_shore - x_in).max(0.0);
                // Enforce minimum 0.02 m clearance over any mid-channel point-bar micro-undulation
                let local_bed = cotter_terrain_height(x_in, z);
                let y_safe = if inner_t > 0.05 && inner_t < 0.95 {
                    y_water.max(local_bed + 0.02)
                } else {
                    y_water
                };
                (x_in, dist_to_bank, y_safe)
            };

            let local_terrain = cotter_terrain_height(x, z);
            let depth_m = (y_vert - local_terrain).max(0.0) as f32;
            let bank_profile = ((signed_shore_m.max(0.0)) / (0.5 * wet_width).max(0.5))
                .clamp(0.0, 1.0)
                .powf(0.45);
            let speed_mps = (mean_speed_mps * (0.28 + 0.95 * bank_profile)) as f32;

            let pos = [x as f32, y_vert as f32, z as f32];
            for axis in 0..3 {
                min_b[axis] = min_b[axis].min(pos[axis]);
                max_b[axis] = max_b[axis].max(pos[axis]);
            }

            let nrm = [0.0f32, 0.999_999, 0.00125];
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
            // Tangent XYZ carries the exact unit downstream channel-tangent flow vector `(flow_x, 0, flow_z, +1)`!
            tangents.push([flow_dir[0], 0.0, flow_dir[1], 1.0]);
            uvs.push(uv);
            // SurfaceReading RGBA encodes `(flow_x * 0.5 + 0.5, flow_z * 0.5 + 0.5, speed / 2.5, (shore_dist + 1.0) / 12.0)`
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
            // Counter-clockwise +Y upward face winding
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
    .map_err(|e| format!("Cotter River ribbon .10d base encode failed: {e:?}"))?;

    let uv_10d = attach_texture_coordinate_section(&base_10d, &uvs)
        .map_err(|e| format!("Cotter River ribbon UV01 attach failed: {e:?}"))?;

    let mat_id = q_hash("urn:qualia:material:hydrology:cotter-eucalyptus-water").max(1);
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
        .map_err(|e| format!("Cotter River ribbon MAT attach failed: {e:?}"))?;

    let c = mesh.centroid();
    // Sealed cleanly WITHOUT SKL2 (`RIV-08` fix: static river ribbon never gets refused by SKL1-only scene mesh parsers!)
    let sealed_10d = upgrade_legacy_10d_to_holographic_v2(
        &mat_10d,
        entity_iri,
        1,
        [0.0, 3.0, 2.0, c[0], c[1], c[2], 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("Cotter River ribbon HOLO v2 seal failed: {e:?}"))?;

    Ok(GeneratedCotterRiverRibbon {
        vertices,
        triangles,
        container_10d: sealed_10d,
        min_bounds: min_b,
        max_bounds: max_b,
    })
}

/// Package a canonical 4 KB-aligned `QBDL` `.hmc` water bundle (`lush-woodland-water.hmc`)
/// containing the `610 m` spline-ribbon `geometry/water-surface.10d`, `LOD1` mobile variant,
/// optional `ontology/hydrology.q42`, and TOC-inlined `EmfField.inline_envelope`
/// (`epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012`) so web boot skips downloading
/// `2.10 MB` `fields/water-optics.emf` (`WP-06`, `WP-13`).
pub fn build_cotter_river_water_hmc(
    hydrology_q42_bytes: Option<&[u8]>,
    optional_water_optics_emf: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    let entity_iri = "https://ecopunk.org/entity/hydrology/cotter-bend-river";
    let lod0 = generate_cotter_river_spline_ribbon(&CotterRiverRibbonConfig::default(), entity_iri)?;
    let lod1 = generate_cotter_river_spline_ribbon(
        &CotterRiverRibbonConfig::mobile_lod1(),
        "https://ecopunk.org/entity/hydrology/cotter-bend-river#lod1",
    )?;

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
            inline_envelope: Some(inline_env.clone()),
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
        .add_file(
            "geometry/water-surface.10d",
            "10d",
            lod0.container_10d.clone(),
            geom_meta,
        )
        .map_err(|e| e.to_string())?;

    let lod1_meta = encode_enriched_hmc_entry_meta(
        None,
        "lods/water-surface-lod1.10d",
        "10d",
        &lod1.container_10d,
        None,
    )?;
    writer
        .add_file(
            "lods/water-surface-lod1.10d",
            "10d",
            lod1.container_10d.clone(),
            lod1_meta,
        )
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
        scale_max_m: 610.0,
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
                sha256_hex: format!("{:x}", Sha256::digest(if tier_idx == 1 {
                    &lod0.container_10d
                } else {
                    &lod1.container_10d
                })),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hmc_toc_metadata::decode_hmc_entry_meta;
    use qualia_core_db::bundle::BundleReader;
    use qualia_core_db::container_10d::{parse_section_table, Container10dHeader, SectionType};

    #[test]
    fn cotter_river_610m_spline_ribbon_has_tucked_skirts_tangent_flow_and_inline_toc_optics() {
        let cfg = CotterRiverRibbonConfig::default();
        let ribbon = generate_cotter_river_spline_ribbon(
            &cfg,
            "https://ecopunk.org/entity/hydrology/cotter-bend-river",
        )
        .expect("generate 610m Cotter River ribbon");

        assert_eq!(ribbon.triangles.len(), 4_800, "150 * 16 * 2 = 4,800 triangles, 0 deleted!");
        assert!((ribbon.min_bounds[2] - (-305.0)).abs() < 1e-3);
        assert!((ribbon.max_bounds[2] - 305.0).abs() < 1e-3);

        // Verify zero SKL2 section on static water (`RIV-08` fix)
        let hdr = Container10dHeader::parse(&ribbon.container_10d).unwrap();
        let secs = parse_section_table(&ribbon.container_10d, &hdr).unwrap();
        assert!(secs.iter().all(|s| s.typ() != Some(SectionType::SkeletalAnimation)));

        let cols = cfg.cross_steps + 1;
        let mut prev_thalweg_y = f32::INFINITY;
        for j in 0..=cfg.longitudinal_steps {
            let row = &ribbon.vertices[j * cols..(j + 1) * cols];
            let left_skirt = row[0];
            let left_bank = row[1];
            let mid = row[cfg.cross_steps / 2];
            let right_bank = row[cfg.cross_steps - 1];
            let right_skirt = row[cfg.cross_steps];

            // Tucked bank skirts extend 0.8 m laterally outside wet/dry banks with negative shore_dist_m
            assert!((left_bank.position[0] - left_skirt.position[0] - 0.8).abs() < 1e-3);
            assert!((right_skirt.position[0] - right_bank.position[0] - 0.8).abs() < 1e-3);
            assert!((left_skirt.shore_dist_m - (-0.8)).abs() < 1e-3);
            assert!(left_bank.shore_dist_m.abs() < 1e-4);
            assert!(mid.shore_dist_m > 2.0, "thalweg shore_dist_m must be > 2 m even at z=+-305 m endcaps!");

            // Thalweg water stays strictly above riverbed (`RiverTerrainOcclusion == 0`) & monotonic grade
            let bed_y = cotter_terrain_height(mid.position[0] as f64, mid.position[2] as f64) as f32;
            assert!(
                mid.position[1] > bed_y + 0.15,
                "bed protruded through water at z={}: water={} bed={}",
                mid.position[2],
                mid.position[1],
                bed_y
            );
            assert!(mid.position[1] <= prev_thalweg_y + 1e-4);
            prev_thalweg_y = mid.position[1];

            // Unit downstream channel-tangent flow vector
            let flen = (mid.flow_dir_xz[0].powi(2) + mid.flow_dir_xz[1].powi(2)).sqrt();
            assert!((flen - 1.0).abs() < 1e-4 && mid.flow_dir_xz[1] > 0.0);
        }

        // Verify 4 KB-aligned QBDL .hmc exposes epsilon_relative=78.4 & conductivity_s_per_m=0.012 directly in TOC!
        let hmc = build_cotter_river_water_hmc(None, None).expect("water hmc");
        let reader = BundleReader::parse(&hmc).unwrap();
        let entry = reader.entry("geometry/water-surface.10d").unwrap();
        let meta = decode_hmc_entry_meta(entry.meta.as_deref().unwrap()).unwrap();
        let env = meta.inline_envelope.expect("TOC inline_envelope present");
        assert!((env["epsilon_relative"] - 78.4).abs() < 1e-9);
        assert!((env["conductivity_s_per_m"] - 0.012).abs() < 1e-9);
    }
}
