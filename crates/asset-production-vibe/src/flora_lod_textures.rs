//! Flora LOD (`lod0`, `lod1`, `aboveground-lod1`, `lod2`) Bark & Foliage PBR Texture
//! Digest Preservation & Dual-Submesh Re-Sealer (`WP-03`, `WP-08`, `WP-11`).
//!
//! Ensures botanical LOD meshes never fall back to `base_color_texture == [0; 32]`
//! by binding `Submesh 0 = Bark` (`bark-{albedo,normal,orm}`, `OpacityMode::Opaque`) and
//! `Submesh 1 = Foliage` (`foliage-{albedo,normal,orm}`, `OpacityMode::Mask`,
//! `double_sided = true`, `wind_animated = true`) with valid `UV01`, `Tangents`, `MAT5`,
//! and Holographic 10D v2 (`HOLO` `0x0306`) sealing.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::container_10d::surface_reading::decode_surface_reading;
use qualia_core_db::container_10d::{
    attach_texture_coordinate_section, encode_mat5_section, encoded_len_mat5,
    material_container_counts, parse_section_table, read_material_section_into,
    read_texture_coordinate_section_into, AlignmentTier, Container10dHeader, MaterialRecord,
    OpacityMode, SectionInput, SectionType, SubmeshRange,
};
use qualia_core_db::q_hash;
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, decode_10d_mesh,
    upgrade_legacy_10d_to_holographic_v2, Compile10dExtras,
};

/// Dual-submesh botanical PBR texture SHA-256 digest set (`bark-*` + `foliage-*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloraPbrTextureDigests {
    pub bark_albedo: [u8; 32],
    pub bark_normal: [u8; 32],
    pub bark_orm: [u8; 32],
    pub foliage_albedo: [u8; 32],
    pub foliage_normal: [u8; 32],
    pub foliage_orm: [u8; 32],
}

impl FloraPbrTextureDigests {
    pub fn has_any(&self) -> bool {
        self.bark_albedo != [0; 32]
            || self.bark_normal != [0; 32]
            || self.bark_orm != [0; 32]
            || self.foliage_albedo != [0; 32]
            || self.foliage_normal != [0; 32]
            || self.foliage_orm != [0; 32]
    }

    /// Merge non-zero slots from `fallback` into `self` wherever `self` has `[0; 32]`.
    pub fn merge_missing_from(&mut self, fallback: &Self) {
        let fill = |dst: &mut [u8; 32], src: [u8; 32]| {
            if *dst == [0; 32] && src != [0; 32] {
                *dst = src;
            }
        };
        fill(&mut self.bark_albedo, fallback.bark_albedo);
        fill(&mut self.bark_normal, fallback.bark_normal);
        fill(&mut self.bark_orm, fallback.bark_orm);
        fill(&mut self.foliage_albedo, fallback.foliage_albedo);
        fill(&mut self.foliage_normal, fallback.foliage_normal);
        fill(&mut self.foliage_orm, fallback.foliage_orm);
    }
}

/// Extract bark and foliage texture SHA-256 digests from a reference `<species>.10d` or `<species>-pbr.10d`.
pub fn extract_flora_textures_from_10d(reference_10d: &[u8]) -> Option<FloraPbrTextureDigests> {
    let mesh = decode_10d_mesh(reference_10d).ok()?;
    let index_count = u32::try_from(mesh.triangles.len().checked_mul(3)?).ok()?;
    let (mc, rc) = material_container_counts(reference_10d).ok()?;
    if mc == 0 || rc == 0 {
        return None;
    }
    let mut mats = vec![MaterialRecord::legacy_default(); mc];
    let mut ranges = vec![
        SubmeshRange {
            first_index: 0,
            index_count: 0,
            material_id: 0,
            semantic_id: 0,
        };
        rc
    ];
    let (got_m, _) =
        read_material_section_into(reference_10d, index_count, &mut mats, &mut ranges).ok()?;
    mats.truncate(got_m);

    let mut out = FloraPbrTextureDigests::default();
    for m in &mats {
        let has_tex = m.base_color_texture != [0; 32]
            || m.normal_texture != [0; 32]
            || m.metallic_roughness_texture != [0; 32];
        if !has_tex {
            continue;
        }
        let is_foliar = m.opacity_mode != OpacityMode::Opaque || m.wind_animated || m.double_sided;
        if is_foliar || (mats.len() == 1 && out.foliage_albedo == [0; 32]) {
            if out.foliage_albedo == [0; 32] {
                out.foliage_albedo = m.base_color_texture;
            }
            if out.foliage_normal == [0; 32] {
                out.foliage_normal = m.normal_texture;
            }
            if out.foliage_orm == [0; 32] {
                out.foliage_orm = if m.metallic_roughness_texture != [0; 32] {
                    m.metallic_roughness_texture
                } else {
                    m.occlusion_texture
                };
            }
        } else {
            if out.bark_albedo == [0; 32] {
                out.bark_albedo = m.base_color_texture;
            }
            if out.bark_normal == [0; 32] {
                out.bark_normal = m.normal_texture;
            }
            if out.bark_orm == [0; 32] {
                out.bark_orm = if m.metallic_roughness_texture != [0; 32] {
                    m.metallic_roughness_texture
                } else {
                    m.occlusion_texture
                };
            }
        }
    }
    out.has_any().then_some(out)
}

fn read_vertex_colors(bytes: &[u8], nv: usize) -> Option<Vec<[f32; 4]>> {
    let header = Container10dHeader::parse(bytes).ok()?;
    let descs = parse_section_table(bytes, &header).ok()?;
    for d in descs {
        if d.typ() == Some(SectionType::SurfaceReading) {
            let s = d.byte_offset as usize;
            let e = s.checked_add(d.byte_length as usize)?;
            let cols = decode_surface_reading(bytes.get(s..e)?)?;
            if cols.len() == nv {
                return Some(cols);
            }
        }
    }
    None
}

fn classify_foliar_triangle(
    tri: &[u32; 3],
    positions: &[[f32; 3]],
    colors: Option<&[[f32; 4]]>,
    y_min: f32,
    y_span: f32,
) -> bool {
    if let Some(cols) = colors {
        let mut g_dom = 0;
        for &vi in tri {
            if let Some(c) = cols.get(vi as usize) {
                // Chlorophyll green dominance or bright wattle/banksia blossom yellow-gold
                if (c[1] > c[0] * 1.06 && c[1] > c[2] * 1.12)
                    || (c[0] > 0.55 && c[1] > 0.48 && c[2] < 0.25)
                {
                    g_dom += 1;
                }
            }
        }
        if g_dom >= 2 {
            return true;
        }
        if g_dom == 0 {
            return false;
        }
    }
    let cy = (positions[tri[0] as usize][1]
        + positions[tri[1] as usize][1]
        + positions[tri[2] as usize][1])
        / 3.0;
    let rel_y = ((cy - y_min) / y_span.max(0.1)).clamp(0.0, 1.0);
    rel_y > 0.42
}

/// Re-bind `bark-{albedo,normal,orm}` (`Submesh 0`) and `foliage-{albedo,normal,orm}` (`Submesh 1`)
/// texture digests onto a flora LOD `.10d` container (`lod0`, `lod1`, `aboveground-lod1`, `lod2`),
/// preserving or synthesizing `UV01` + `Tangents` and sealing canonical `MAT5` + `HOLO` (`0x0306`).
pub fn preserve_flora_lod_textures_10d(
    lod_10d_bytes: &[u8],
    entity_iri: &str,
    digests: &FloraPbrTextureDigests,
) -> Result<Vec<u8>, String> {
    if !digests.has_any() {
        return Err("FloraPbrTextureDigests must supply at least one bark or foliage texture digest".into());
    }
    let mesh = decode_10d_mesh(lod_10d_bytes)
        .map_err(|e| format!("Failed decoding flora LOD .10d mesh: {e:?}"))?;
    let nv = mesh.positions.len();
    let nt = mesh.triangles.len();
    if nv < 3 || nt == 0 {
        return Err("Flora LOD .10d mesh is empty".into());
    }

    let colors = read_vertex_colors(lod_10d_bytes, nv);
    let mut existing_uvs = vec![[0.0f32; 2]; nv];
    let has_uvs =
        read_texture_coordinate_section_into(lod_10d_bytes, nv, &mut existing_uvs).ok() == Some(nv);

    // Partition triangles into WoodyStem (Submesh 0) and FoliarCard (Submesh 1).
    let y_span = (mesh.max[1] - mesh.min[1]).max(0.1);
    let mut stem_tris = Vec::new();
    let mut foliar_tris = Vec::new();

    let existing_split = material_container_counts(lod_10d_bytes)
        .ok()
        .filter(|&(mc, rc)| mc >= 2 && rc == 2)
        .and_then(|(mc, rc)| {
            let mut mats = vec![MaterialRecord::legacy_default(); mc];
            let mut ranges = vec![
                SubmeshRange {
                    first_index: 0,
                    index_count: 0,
                    material_id: 0,
                    semantic_id: 0,
                };
                rc
            ];
            read_material_section_into(lod_10d_bytes, (nt * 3) as u32, &mut mats, &mut ranges)
                .ok()?;
            ranges.sort_by_key(|r| r.first_index);
            let split_tri = (ranges[0].index_count as usize) / 3;
            (split_tri > 0 && split_tri < nt).then_some(split_tri)
        });

    if let Some(split_tri) = existing_split {
        stem_tris.extend_from_slice(&mesh.triangles[..split_tri]);
        foliar_tris.extend_from_slice(&mesh.triangles[split_tri..]);
    } else {
        for tri in &mesh.triangles {
            if classify_foliar_triangle(
                tri,
                &mesh.positions,
                colors.as_deref(),
                mesh.min[1],
                y_span,
            ) {
                foliar_tris.push(*tri);
            } else {
                stem_tris.push(*tri);
            }
        }
    }

    let mut ordered_tris = Vec::with_capacity(nt);
    let stem_count = stem_tris.len();
    let foliar_count = foliar_tris.len();
    ordered_tris.extend(stem_tris);
    ordered_tris.extend(foliar_tris);

    let ordered_mesh = Mesh {
        positions: mesh.positions.clone(),
        triangles: ordered_tris,
        min: mesh.min,
        max: mesh.max,
    };

    // Synthesize clean cylindrical/card UVs if the legacy LOD lacked UV01.
    let uvs: Vec<[f32; 2]> = if has_uvs {
        existing_uvs
    } else {
        let mut is_foliar_v = vec![false; nv];
        for tri in &ordered_mesh.triangles[stem_count..] {
            for &vi in tri {
                if (vi as usize) < nv {
                    is_foliar_v[vi as usize] = true;
                }
            }
        }
        let mut gen_uv = vec![[0.0f32; 2]; nv];
        for (i, p) in ordered_mesh.positions.iter().enumerate() {
            if !is_foliar_v[i] {
                let angle = p[2].atan2(p[0]);
                let u = (angle / std::f32::consts::TAU + 0.5).clamp(0.0, 1.0);
                let v = ((p[1] - ordered_mesh.min[1]) / 1.5).rem_euclid(1.0);
                gen_uv[i] = [u, v];
            } else {
                let corner = match i % 4 {
                    0 => [0.08, 0.08],
                    1 => [0.92, 0.08],
                    2 => [0.92, 0.92],
                    _ => [0.08, 0.92],
                };
                gen_uv[i] = corner;
            }
        }
        gen_uv
    };

    // Smooth normals + orthogonalized tangents
    let mut normals = vec![[0.0f32; 3]; nv];
    for tri in &ordered_mesh.triangles {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let (p0, p1, p2) = (
            ordered_mesh.positions[i0],
            ordered_mesh.positions[i1],
            ordered_mesh.positions[i2],
        );
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let c = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for &idx in &[i0, i1, i2] {
            normals[idx][0] += c[0];
            normals[idx][1] += c[1];
            normals[idx][2] += c[2];
        }
    }
    let mut tangents = Vec::with_capacity(nv);
    for n in &mut normals {
        let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if nl > 1e-8 {
            n[0] /= nl;
            n[1] /= nl;
            n[2] /= nl;
        } else {
            *n = [0.0, 1.0, 0.0];
        }
        let ax = if n[0].abs() < 0.85 {
            [1.0f32, 0.0, 0.0]
        } else {
            [0.0f32, 0.0, 1.0]
        };
        let dot = n[0] * ax[0] + n[1] * ax[1] + n[2] * ax[2];
        let (tx, ty, tz) = (ax[0] - dot * n[0], ax[1] - dot * n[1], ax[2] - dot * n[2]);
        let tl = (tx * tx + ty * ty + tz * tz).sqrt().max(1e-8);
        tangents.push([tx / tl, ty / tl, tz / tl, 1.0]);
    }

    let base_bytes = compile_mesh_to_10d_with_extras_and_frames(
        &ordered_mesh,
        &[],
        None,
        Compile10dExtras {
            topology: false,
            spatial_index: true,
        },
        colors.as_deref(),
        Some(&normals),
        Some(&tangents),
    )
    .map_err(|e| format!("Flora LOD base .10d compile: {e:?}"))?;

    let with_uv = attach_texture_coordinate_section(&base_bytes, &uvs)
        .map_err(|e| format!("Flora LOD UV01 attach: {e:?}"))?;

    let id_bark = q_hash("urn:qualia:material:botanical:bark").max(1);
    let mut id_foliage = q_hash("urn:qualia:material:botanical:foliage-atlas").max(2);
    if id_foliage == id_bark {
        id_foliage = id_bark.wrapping_add(1);
    }
    let sem_id = q_hash(entity_iri);

    // Never cross-substitute opaque bark onto OpacityMode::Mask foliage cards or vice versa.
    let bark_albedo = digests.bark_albedo;
    let foliage_albedo = digests.foliage_albedo;

    let bark_mat = MaterialRecord {
        id: id_bark,
        opacity_mode: OpacityMode::Opaque,
        double_sided: false,
        wind_animated: false,
        multiply_vertex_color: colors.is_some(),
        base_color: [1.0, 1.0, 1.0, 1.0],
        roughness: 0.86,
        metallic: 0.0,
        base_color_texture: bark_albedo,
        normal_texture: digests.bark_normal,
        metallic_roughness_texture: digests.bark_orm,
        occlusion_texture: digests.bark_orm,
        ..MaterialRecord::legacy_default()
    };
    let foliage_mat = MaterialRecord {
        id: id_foliage,
        opacity_mode: OpacityMode::Mask,
        double_sided: true,
        wind_animated: true,
        multiply_vertex_color: colors.is_some(),
        alpha_cutoff: 0.42,
        base_color: [1.0, 1.0, 1.0, 1.0],
        roughness: 0.56,
        metallic: 0.0,
        subsurface_weight: 0.38,
        subsurface_radius_rgb: [0.35, 0.85, 0.18],
        base_color_texture: foliage_albedo,
        normal_texture: digests.foliage_normal,
        metallic_roughness_texture: digests.foliage_orm,
        occlusion_texture: digests.foliage_orm,
        ..MaterialRecord::legacy_default()
    };

    let mut mats = Vec::new();
    let mut ranges = Vec::new();
    if stem_count > 0 {
        mats.push(bark_mat);
        ranges.push(SubmeshRange {
            first_index: 0,
            index_count: (stem_count * 3) as u32,
            material_id: id_bark,
            semantic_id: sem_id,
        });
    }
    if foliar_count > 0 {
        mats.push(foliage_mat);
        ranges.push(SubmeshRange {
            first_index: (stem_count * 3) as u32,
            index_count: (foliar_count * 3) as u32,
            material_id: id_foliage,
            semantic_id: sem_id,
        });
    }
    mats.sort_by_key(|m| m.id);

    let total_indices = (nt * 3) as u32;
    let mat5_cap = encoded_len_mat5(mats.len(), ranges.len())
        .ok_or("Flora LOD MAT5 length overflow")?;
    let mut mat5_buf = vec![0u8; mat5_cap];
    let written = encode_mat5_section(&mats, &ranges, total_indices, &mut mat5_buf)
        .map_err(|e| format!("Flora LOD MAT5 encode: {e:?}"))?;
    mat5_buf.truncate(written);

    let c = ordered_mesh.centroid();
    let holo_base = upgrade_legacy_10d_to_holographic_v2(
        &with_uv,
        entity_iri,
        1,
        [0.0, 3.0, 2.0, c[0], c[1], c[2], 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("Flora LOD HOLO v2 seal: {e:?}"))?;

    // Replace or append SectionType::Materials AFTER HOLO v2 upgrade so MAT5 is always preserved
    // even when foliar_count == 0 (single-submesh stem/root LODs).
    let hdr = Container10dHeader::parse(&holo_base).map_err(|e| format!("{e:?}"))?;
    let descs = parse_section_table(&holo_base, &hdr).map_err(|e| format!("{e:?}"))?;
    let mut inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descs.len() + 1);
    for d in descs {
        let st = d.typ().ok_or("unknown section type")?;
        if st == SectionType::Materials {
            continue;
        }
        let tier = d.tier().ok_or("unknown alignment tier")?;
        let s = d.byte_offset as usize;
        let e = s + d.byte_length as usize;
        inputs.push(SectionInput {
            section_type: st,
            alignment_tier: tier,
            stride: d.stride,
            element_count: d.element_count,
            payload: &holo_base[s..e],
        });
    }
    inputs.push(SectionInput {
        section_type: SectionType::Materials,
        alignment_tier: AlignmentTier::CacheLine,
        stride: 0,
        element_count: 0,
        payload: &mat5_buf,
    });
    let mut out_10d = vec![0u8; holo_base.len() + mat5_buf.len() + 4096];
    let out_len = qualia_core_db::container_10d::encode_container(&hdr, &inputs, &mut out_10d)
        .map_err(|e| format!("Flora LOD container encode: {e:?}"))?;
    out_10d.truncate(out_len);
    qualia_core_db::container_10d::seal_whole_file_crc32c(&mut out_10d);

    let (with_txvr, _) = crate::hmc_toc_metadata::seal_10d_txvr_hints(&out_10d, 2048)?;
    Ok(with_txvr)
}

/// Return `true` if `bytes_10d` lacks a `Materials` section or every `MaterialRecord` has
/// `base_color_texture == [0; 32]` (untextured LOD candidate eligible for sibling donor rebinding).
pub fn container_10d_missing_material_textures(bytes_10d: &[u8]) -> bool {
    let Ok(mesh) = decode_10d_mesh(bytes_10d) else {
        return false;
    };
    let Some(index_count) = mesh
        .triangles
        .len()
        .checked_mul(3)
        .and_then(|n| u32::try_from(n).ok())
    else {
        return false;
    };
    let Ok((mc, rc)) = material_container_counts(bytes_10d) else {
        return true;
    };
    if mc == 0 || rc == 0 {
        return true;
    }
    let mut mats = vec![MaterialRecord::legacy_default(); mc];
    let mut ranges = vec![
        SubmeshRange {
            first_index: 0,
            index_count: 0,
            material_id: 0,
            semantic_id: 0,
        };
        rc
    ];
    let Ok((got_m, _)) = read_material_section_into(bytes_10d, index_count, &mut mats, &mut ranges)
    else {
        return true;
    };
    mats[..got_m]
        .iter()
        .all(|m| m.base_color_texture == [0u8; 32])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untextured_flora_lod_rebinds_dual_submesh_bark_and_foliage_digests() {
        let positions = vec![
            // Trunk base quad (brown vertex color)
            [-0.2, 0.0, 0.0],
            [0.2, 0.0, 0.0],
            [0.15, 2.5, 0.0],
            [-0.15, 2.5, 0.0],
            // Canopy leaf card (chlorophyll green vertex color)
            [-0.8, 5.0, 0.2],
            [0.8, 5.0, 0.2],
            [0.8, 6.4, -0.2],
            [-0.8, 6.4, -0.2],
        ];
        let triangles = vec![[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
        let colors = vec![
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
        ];
        let mesh = Mesh {
            positions,
            triangles,
            min: [-0.8, 0.0, -0.2],
            max: [0.8, 6.4, 0.2],
        };
        let untextured_lod1 = compile_mesh_to_10d_with_extras_and_frames(
            &mesh,
            &[],
            None,
            Compile10dExtras::default(),
            Some(&colors),
            None,
            None,
        )
        .unwrap();

        let digests = FloraPbrTextureDigests {
            bark_albedo: [0x71; 32],
            bark_normal: [0x72; 32],
            bark_orm: [0x73; 32],
            foliage_albedo: [0x31; 32],
            foliage_normal: [0xBD; 32],
            foliage_orm: [0xC1; 32],
        };

        let rebound = preserve_flora_lod_textures_10d(
            &untextured_lod1,
            "https://ecopunk.org/entity/taxa/eucalyptus-camaldulensis#aboveground-lod1",
            &digests,
        )
        .expect("rebind flora LOD textures");

        let extracted = extract_flora_textures_from_10d(&rebound).expect("extract textures");
        assert_eq!(extracted, digests);

        let (mc, rc) = material_container_counts(&rebound).unwrap();
        assert_eq!((mc, rc), (2, 2));
        let mut mats = vec![MaterialRecord::legacy_default(); 2];
        let mut ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            2
        ];
        read_material_section_into(&rebound, 12, &mut mats, &mut ranges).unwrap();
        assert!(mats.iter().all(|m| m.base_color_texture != [0; 32]));
        assert!(mats.iter().any(|m| m.opacity_mode == OpacityMode::Mask && m.wind_animated));
        assert!(mats.iter().any(|m| m.opacity_mode == OpacityMode::Opaque));
    }

    #[test]
    fn zero_channel_does_not_cross_substitute_bark_and_foliage_albedo() {
        let positions = vec![
            [-0.2, 0.0, 0.0],
            [0.2, 0.0, 0.0],
            [0.15, 2.5, 0.0],
            [-0.15, 2.5, 0.0],
            [-0.8, 5.0, 0.2],
            [0.8, 5.0, 0.2],
            [0.8, 6.4, -0.2],
            [-0.8, 6.4, -0.2],
        ];
        let triangles = vec![[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
        let colors = vec![
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.42, 0.30, 0.21, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
            [0.18, 0.52, 0.22, 1.0],
        ];
        let mesh = Mesh {
            positions,
            triangles,
            min: [-0.8, 0.0, -0.2],
            max: [0.8, 6.4, 0.2],
        };
        let untextured = compile_mesh_to_10d_with_extras_and_frames(
            &mesh,
            &[],
            None,
            Compile10dExtras::default(),
            Some(&colors),
            None,
            None,
        )
        .unwrap();

        let bark_only = FloraPbrTextureDigests {
            bark_albedo: [0x71; 32],
            ..FloraPbrTextureDigests::default()
        };
        let out_bark = preserve_flora_lod_textures_10d(&untextured, "urn:test:bark-only", &bark_only).unwrap();
        let mut mats = vec![MaterialRecord::legacy_default(); 2];
        let mut ranges = vec![
            SubmeshRange { first_index: 0, index_count: 0, material_id: 0, semantic_id: 0 };
            2
        ];
        read_material_section_into(&out_bark, 12, &mut mats, &mut ranges).unwrap();
        let bark_m = mats.iter().find(|m| m.opacity_mode == OpacityMode::Opaque).unwrap();
        let leaf_m = mats.iter().find(|m| m.opacity_mode == OpacityMode::Mask).unwrap();
        assert_eq!(bark_m.base_color_texture, [0x71; 32]);
        assert_eq!(leaf_m.base_color_texture, [0; 32], "bark must not substitute onto leaf cards");

        let leaf_only = FloraPbrTextureDigests {
            foliage_albedo: [0x31; 32],
            ..FloraPbrTextureDigests::default()
        };
        let out_leaf = preserve_flora_lod_textures_10d(&untextured, "urn:test:leaf-only", &leaf_only).unwrap();
        read_material_section_into(&out_leaf, 12, &mut mats, &mut ranges).unwrap();
        let bark_m = mats.iter().find(|m| m.opacity_mode == OpacityMode::Opaque).unwrap();
        let leaf_m = mats.iter().find(|m| m.opacity_mode == OpacityMode::Mask).unwrap();
        assert_eq!(leaf_m.base_color_texture, [0x31; 32]);
        assert_eq!(bark_m.base_color_texture, [0; 32], "foliage cutout must not substitute onto bark");
    }
}
