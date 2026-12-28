//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Watertight `MSHL` v2 meshlet cluster DAG + hemi-octahedral `ImpostorAtlas` (`IMPO` v2)
//! far-LOD packaging over Slim Wire `.10d` Mode-A Archetypes.

use super::compile_10d_slim_wire::{
    encode_sealed_sections, has_verified_holo_0x0306, split_10d_slim_wire, SlimWireMetrics,
};
use bytemuck::Zeroable;
use qualia_core_db::container_10d::{
    attach_meshlet_dag_v2_section, build_watertight_mshl_v2_dag, decode_impostor_section_v2,
    encode_impostor_section_v2, hemi_octahedral_decode, impostor_v2_encoded_len,
    integrity::check_whole_file_crc32c, parse_section_table, read_meshlet_dag_v2_section,
    verify_cut_watertightness, AlignmentTier, Container10dHeader, ImpostorBlockCodec,
    ImpostorPlaneDescriptorV2, ImpostorPlaneInputV2, ImpostorPlaneKind, ImpostorSectionV2Header,
    SectionInput, SectionType, FLAG_DEPTH_IN_ALPHA, FLAG_HEMI_OCTAHEDRAL, FLAG_OCT32_NORMALS,
    FLAG_PBR_METALLIC_ROUGHNESS, IMPOSTOR_PLANE_FLAG_NONE, IMPOSTOR_SECTION_VERSION_V2, MAGIC_IMPO,
    MAX_IMPOSTOR_PLANES_V2, MSHL_VERSION_V2,
};
use qualia_core_db::render::assets::Mesh;

/// Options for packaging a Mode-A runtime Archetype `.10d` with `MSHL` v2, `ImpostorAtlas`, and slim wire.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeArchetypeOptions {
    pub impostor_grid_dim: u16,
    pub impostor_view_resolution: u16,
    pub enforce_non_render_cap: bool,
}

impl Default for RuntimeArchetypeOptions {
    fn default() -> Self {
        Self {
            impostor_grid_dim: 4,
            impostor_view_resolution: 16,
            enforce_non_render_cap: true,
        }
    }
}

/// Complete Mode-A runtime Archetype `.10d` + `.10d.offline-master` sidecar package.
#[derive(Debug, Clone)]
pub struct RuntimeArchetypePackage {
    pub runtime_10d: Vec<u8>,
    pub offline_master_sidecar: Vec<u8>,
    pub metrics: SlimWireMetrics,
    pub mshl_cluster_count: usize,
    pub mshl_lod0_watertight_cracks: usize,
    pub impostor_plane_count: usize,
}

fn compute_mesh_sphere_and_normals(mesh: &Mesh) -> ([f32; 3], f32, Vec<[f32; 3]>) {
    if mesh.positions.is_empty() {
        return ([0.0; 3], 1.0, Vec::new());
    }
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in &mesh.positions {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let center = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]), 0.5 * (lo[2] + hi[2])];
    let mut max_r2 = 1e-6f32;
    for p in &mesh.positions {
        let (dx, dy, dz) = (p[0] - center[0], p[1] - center[1], p[2] - center[2]);
        max_r2 = max_r2.max(dx * dx + dy * dy + dz * dz);
    }
    let mut normals = vec![[0.0f32; 3]; mesh.positions.len()];
    for tri in &mesh.triangles {
        let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if a >= mesh.positions.len() || b >= mesh.positions.len() || c >= mesh.positions.len() {
            continue;
        }
        let (p0, p1, p2) = (mesh.positions[a], mesh.positions[b], mesh.positions[c]);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for idx in [a, b, c] {
            normals[idx][0] += n[0];
            normals[idx][1] += n[1];
            normals[idx][2] += n[2];
        }
    }
    for n in &mut normals {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        *n = if l > 1e-6 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0, 1.0, 0.0] };
    }
    (center, max_r2.sqrt().max(1e-3), normals)
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn norm3(a: [f32; 3]) -> [f32; 3] {
    let l = dot3(a, a).sqrt();
    if l > 1e-6 { [a[0] / l, a[1] / l, a[2] / l] } else { [0.0, 1.0, 0.0] }
}

/// Bake a geometry-derived hemi-octahedral `IMPO` v2 far-LOD atlas and attach `SectionType::ImpostorAtlas`
/// (`19`) into `container_10d`, preserving all existing sections (including `HOLO 0x0306` and `MSHL` v2).
pub fn attach_impostor_atlas_v2_section(
    container_10d: &[u8],
    mesh: &Mesh,
    grid_dim: u16,
    view_resolution: u16,
) -> Result<Vec<u8>, String> {
    if !(2..=16).contains(&grid_dim) {
        return Err(format!("Impostor grid_dim {grid_dim} out of range 2..=16"));
    }
    if !(4..=64).contains(&view_resolution) {
        return Err(format!("Impostor view_resolution {view_resolution} out of range 4..=64"));
    }
    check_whole_file_crc32c(container_10d).map_err(|e| format!("10d CRC-32C failed: {e}"))?;
    let header = Container10dHeader::parse(container_10d).map_err(|e| format!("10d header: {e}"))?;
    let descs = parse_section_table(container_10d, &header).map_err(|e| format!("10d table: {e}"))?;

    let (center, radius, normals) = compute_mesh_sphere_and_normals(mesh);
    let gd = usize::from(grid_dim);
    let vr = usize::from(view_resolution);
    let atlas_side = gd * vr;
    let plane_bytes = atlas_side * atlas_side * 4;
    let mut g0_depth = vec![0u8; plane_bytes];
    let mut g1_norm = vec![128u8; plane_bytes];
    let mut z_buf = vec![f32::NEG_INFINITY; atlas_side * atlas_side];
    let inv_r = 1.0 / radius;

    for gy in 0..gd {
        for gx in 0..gd {
            let view_dir = norm3(hemi_octahedral_decode([
                (gx as f32 + 0.5) / gd as f32,
                (gy as f32 + 0.5) / gd as f32,
            ]));
            let up_hint = if view_dir[1].abs() > 0.92 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
            let right = norm3(cross3(up_hint, view_dir));
            let up = norm3(cross3(view_dir, right));

            for (pos, nrm) in mesh.positions.iter().zip(normals.iter()) {
                let rel = [
                    (pos[0] - center[0]) * inv_r,
                    (pos[1] - center[1]) * inv_r,
                    (pos[2] - center[2]) * inv_r,
                ];
                let lx = (((dot3(rel, right) * 0.5 + 0.5).clamp(0.0, 1.0) * (vr - 1) as f32).round()
                    as usize)
                    .min(vr - 1);
                let ly = (((dot3(rel, up) * 0.5 + 0.5).clamp(0.0, 1.0) * (vr - 1) as f32).round()
                    as usize)
                    .min(vr - 1);
                let depth = dot3(rel, view_dir);
                let idx = (gy * vr + ly) * atlas_side + (gx * vr + lx);
                if depth >= z_buf[idx] {
                    z_buf[idx] = depth;
                    let d_u8 = ((depth * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                    let shade = (dot3(*nrm, view_dir).clamp(0.15, 1.0) * 220.0).round() as u8;
                    let off = idx * 4;
                    g0_depth[off..off + 4].copy_from_slice(&[shade, shade, shade, d_u8.max(1)]);
                    g1_norm[off..off + 4].copy_from_slice(&[
                        ((nrm[0] * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                        ((nrm[1] * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                        ((nrm[2] * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                        192,
                    ]);
                }
            }
        }
    }

    let planes = [
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::G0DepthCoverage,
            codec: ImpostorBlockCodec::RawRgba8,
            res_scale_num: 1,
            res_scale_den: 1,
            plane_split_flags: IMPOSTOR_PLANE_FLAG_NONE,
            uncompressed_len_u32: g0_depth.len() as u32,
            bytes: &g0_depth,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::G1OctNormalRoughness,
            codec: ImpostorBlockCodec::RawRgba8,
            res_scale_num: 1,
            res_scale_den: 1,
            plane_split_flags: IMPOSTOR_PLANE_FLAG_NONE,
            uncompressed_len_u32: g1_norm.len() as u32,
            bytes: &g1_norm,
        },
    ];
    let impo_len = impostor_v2_encoded_len(&planes).map_err(|e| format!("IMPO v2 len: {e}"))?;
    let mut impo_buf = vec![0u8; impo_len];
    let impo_hdr = ImpostorSectionV2Header {
        magic: MAGIC_IMPO,
        version: IMPOSTOR_SECTION_VERSION_V2,
        flags: FLAG_HEMI_OCTAHEDRAL
            | FLAG_DEPTH_IN_ALPHA
            | FLAG_OCT32_NORMALS
            | FLAG_PBR_METALLIC_ROUGHNESS,
        crop_wh: [view_resolution, view_resolution],
        grid_dim,
        view_resolution,
        sphere_center: center,
        sphere_radius: radius,
        wind_trunk_stiffness: 1.0,
        wind_phase_height: 0.0,
        total_payload_bytes: 0,
        epistemic_class: 0,
        band_validity_mask: 0x01,
        plane_count: planes.len() as u8,
        reserved_u8: 0,
        emf_companion_blake3: [0u8; 32],
        reserved: [0u8; 48],
    };
    let written_impo = encode_impostor_section_v2(&impo_hdr, &planes, &mut impo_buf)
        .map_err(|e| format!("IMPO v2 encode: {e}"))?;
    impo_buf.truncate(written_impo);

    let mut verify_descs = [ImpostorPlaneDescriptorV2::zeroed(); MAX_IMPOSTOR_PLANES_V2];
    let (_, decoded_planes) = decode_impostor_section_v2(&impo_buf, &mut verify_descs)
        .map_err(|e| format!("IMPO v2 self-verify: {e}"))?;
    if decoded_planes != 2 {
        return Err(format!("Expected 2 IMPO v2 planes, decoded {decoded_planes}"));
    }

    let mut sections: Vec<SectionInput<'_>> = Vec::with_capacity(descs.len() + 1);
    for desc in descs {
        let typ = desc.typ().ok_or("Invalid section type in container")?;
        if typ == SectionType::ImpostorAtlas {
            continue;
        }
        let start = desc.byte_offset as usize;
        let end = start + desc.byte_length as usize;
        sections.push(SectionInput {
            section_type: typ,
            alignment_tier: desc.tier().ok_or("Invalid alignment tier in container")?,
            stride: desc.stride,
            element_count: desc.element_count,
            payload: &container_10d[start..end],
        });
    }
    sections.push(SectionInput {
        section_type: SectionType::ImpostorAtlas,
        alignment_tier: AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &impo_buf,
    });
    encode_sealed_sections(&header, &sections)
}

/// Package a Mode-A Archetype `.10d` into a slim runtime delivery container carrying
/// watertight `MSHL` v2 meshlets, `ImpostorAtlas` far LODs, and mandatory `HOLO 0x0306`,
/// splitting offline `Topology` + `SpatialIndex` into `.10d.offline-master`.
pub fn package_runtime_archetype_10d(
    master_10d: &[u8],
    mesh: &Mesh,
    opts: &RuntimeArchetypeOptions,
) -> Result<RuntimeArchetypePackage, String> {
    if !has_verified_holo_0x0306(master_10d)? {
        return Err("Master archetype .10d requires mandatory HOLO 0x0306 sealing".into());
    }
    let cohorts = vec![0u32; mesh.triangles.len()];
    let dag = build_watertight_mshl_v2_dag(&mesh.positions, &mesh.triangles, &cohorts, 1)
        .map_err(|e| format!("MSHL v2 DAG build failed: {e:?}"))?;
    let lod0_indices: Vec<usize> = dag
        .clusters
        .iter()
        .enumerate()
        .filter(|(_, c)| c.lod_level == 0)
        .map(|(i, _)| i)
        .collect();
    let watertight = verify_cut_watertightness(&dag, &mesh.triangles, &lod0_indices);
    if watertight.unmatched_seam_cracks != 0 {
        return Err(format!(
            "MSHL v2 LOD0 cut is not watertight ({} unmatched seam cracks)",
            watertight.unmatched_seam_cracks
        ));
    }
    let with_mshl = attach_meshlet_dag_v2_section(master_10d, &dag)
        .map_err(|e| format!("MSHL v2 attach failed: {e:?}"))?;
    let decoded_dag = read_meshlet_dag_v2_section(&with_mshl)
        .map_err(|e| format!("MSHL v2 verify failed: {e:?}"))?;
    if decoded_dag.version != MSHL_VERSION_V2 {
        return Err(format!("Expected MSHL v2, got version {}", decoded_dag.version));
    }

    let with_impo = attach_impostor_atlas_v2_section(
        &with_mshl,
        mesh,
        opts.impostor_grid_dim,
        opts.impostor_view_resolution,
    )?;
    let split = split_10d_slim_wire(&with_impo, opts.enforce_non_render_cap)?;
    Ok(RuntimeArchetypePackage {
        runtime_10d: split.runtime_10d,
        offline_master_sidecar: split.offline_master_sidecar,
        metrics: split.metrics,
        mshl_cluster_count: decoded_dag.clusters.len(),
        mshl_lod0_watertight_cracks: watertight.unmatched_seam_cracks,
        impostor_plane_count: 2,
    })
}
