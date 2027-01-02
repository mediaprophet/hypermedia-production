//! `.hmc` (`QBDL`) Adaptive KTX2 Mip-Prefix TOC Metadata, `EmfField.inline_envelope`
//! Scalar Extraction, and `.10d` `TXVR` (`0x0412`) Texture Variant Hints (`WP-05`, `WP-06`, `WP-13`).
//!
//! Enables progressive HTTP `206 Range` KTX2 mip-tail streaming (`mip_prefix_lengths` +
//! `mip_prefix_sha256`), screen-space texel density calculation (`uv_texels_per_meter`),
//! and zero-download `.emf` optical envelope admission (`inline_envelope` carrying
//! `epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012` directly in the `.hmc` CBOR TOC).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use bytemuck::{Pod, Zeroable};
use qualia_core_db::container_10d::{
    read_texture_coordinate_section_into, MaterialRecord, OpacityMode,
};
use qualia_core_db::render::compile_10d::decode_10d_mesh;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// `.10d` `TXVR` section/field identifier (`0x0412`, `32 bytes` per bound texture slot).
pub const FIELD_KIND_TEXTURE_VARIANT_HINTS: u16 = 0x0412;
pub const TEXTURE_VARIANT_HINT_BYTES: usize = 32;

/// `TXVR` flag bit 0: preserve alpha-to-coverage across mip downsampling (`OpacityMode::Mask` foliage).
pub const TXVR_FLAG_PRESERVE_ALPHA_COVERAGE: u32 = 1 << 0;
/// `TXVR` flag bit 1: tileable detail texture (`UV` coordinates wrap outside `[0, 1]^2`).
pub const TXVR_FLAG_TILEABLE_DETAIL: u32 = 1 << 1;

/// Exact 32-byte `TXVR` (`0x0412`) texture slot hint record (`WP-05`, zero padding).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct TextureVariantHintRecord {
    /// First 8 bytes (little-endian `u64`) of the `MAT4`/`MAT5` 32-byte `logical_texture_id`.
    pub logical_id_prefix_u64: u64,
    /// 90th-percentile world-space UV density (px/m at `mip 0`).
    pub uv_texels_per_meter: f32,
    pub flags: u32,
    pub material_index: u16,
    pub authored_width: u16,
    pub authored_height: u16,
    /// `0=BaseColor, 1=Normal, 2=MetalRough, 3=Occlusion, 4=Emissive, 5=Ramp`.
    pub slot_index: u8,
    /// `0=ColorSrgb, 1=NormalRg, 2=OrmLinear, 3=AlphaMaskSrgb, 4=SingleChannelR`.
    pub semantic_kind: u8,
    pub authored_mip_count: u8,
    pub alpha_cutoff_unorm8: u8,
    pub reserved: [u8; 6],
}

/// Inline constitutive optical/electromagnetic envelope embedded inside `.hmc` (`QBDL`) TOC metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmfFieldTocMeta {
    pub inline_envelope: Option<BTreeMap<String, f64>>,
}

/// Typed `.hmc` (`QBDL`) per-entry capability & adaptive streaming TOC metadata (`WP-05`, `WP-06`, `WP-13`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HmcTocEntryMeta {
    pub role: Option<String>,
    pub logical_texture_id: Option<String>,
    pub codec_family: Option<String>,
    pub base_width: Option<u32>,
    pub base_height: Option<u32>,
    pub mip_count: Option<u32>,
    /// Contiguous KTX2 byte prefix lengths `[0 .. mip_prefix_lengths[r]]` for each `first_resident_mip = r`.
    pub mip_prefix_lengths: Vec<u32>,
    /// Hex SHA-256 of `&ktx2_bytes[..mip_prefix_lengths[r]]` for each `first_resident_mip = r`.
    pub mip_prefix_sha256: Vec<String>,
    /// 90th-percentile world-space UV texel density (texels/metre at `mip 0`).
    pub uv_texels_per_meter: f32,
    /// Inline `.emf` scalar envelope (e.g. `epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012`).
    pub inline_envelope: Option<BTreeMap<String, f64>>,
    /// Nested `EmfField` view carrying the same `inline_envelope` for schema-qualified consumers.
    pub emf_field: Option<EmfFieldTocMeta>,
}

/// Extracted KTX2 mip-pyramid prefix summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ktx2MipPrefixSummary {
    pub codec_family: String,
    pub base_width: u32,
    pub base_height: u32,
    pub mip_count: u32,
    pub mip_prefix_lengths: Vec<u32>,
    pub mip_prefix_sha256: Vec<String>,
}

const KTX2_IDENTIFIER: [u8; 12] = [
    0xAB, b'K', b'T', b'X', b' ', b'2', b'0', 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

fn vk_format_to_codec_family(vk_format: u32, supercompression: u32) -> &'static str {
    if supercompression == 1 {
        return "basis_lz";
    }
    match vk_format {
        145 => "bc7_unorm",
        146 => "bc7_srgb",
        141 | 142 => "bc5_rg",
        131 => "bc1_rgb_unorm",
        132 => "bc1_rgb_srgb",
        147 => "etc2_rgb8_unorm",
        148 => "etc2_rgb8_srgb",
        151 => "etc2_rgba8_unorm",
        152 => "etc2_rgba8_srgb",
        153 | 154 => "eac_r11",
        155 | 156 => "eac_rg11",
        157 => "astc_4x4_unorm",
        158 => "astc_4x4_srgb",
        37 => "rgba8_unorm",
        43 => "rgba8_srgb",
        _ => "ktx2_gpu",
    }
}

/// Inspect a KTX2 container (`80 B` header + `24 B * L` level index) and compute exact contiguous
/// prefix byte lengths and SHA-256 digests for every `first_resident_mip = r in 0..mip_count`.
///
/// Because KTX2 §3.9 orders level payloads smallest-to-largest (`1×1` first, `mip 0` last),
/// `mip_prefix_lengths[r]` equals `max_{L in r..mip_count} (byteOffset[L] + byteLength[L])`.
pub fn compute_ktx2_mip_prefixes(ktx2_bytes: &[u8]) -> Result<Ktx2MipPrefixSummary, String> {
    if ktx2_bytes.len() < 80 {
        return Err("KTX2 buffer shorter than 80-byte header".into());
    }
    if ktx2_bytes[..12] != KTX2_IDENTIFIER {
        return Err("Invalid KTX2 12-byte identifier".into());
    }
    let u32_at = |off: usize| -> u32 {
        u32::from_le_bytes(ktx2_bytes[off..off + 4].try_into().unwrap())
    };
    let u64_at = |off: usize| -> u64 {
        u64::from_le_bytes(ktx2_bytes[off..off + 8].try_into().unwrap())
    };

    let vk_format = u32_at(12);
    let pixel_width = u32_at(20);
    let pixel_height = u32_at(24).max(1);
    let level_count_raw = u32_at(40);
    let supercompression = u32_at(44);
    if pixel_width == 0 {
        return Err("KTX2 pixel_width must be non-zero".into());
    }
    let mip_count = level_count_raw.max(1);
    if mip_count > 32 {
        return Err(format!("KTX2 level_count {mip_count} exceeds 32"));
    }

    let level_index_end = 80usize
        .checked_add((mip_count as usize) * 24)
        .ok_or("KTX2 level index overflow")?;
    if level_index_end > ktx2_bytes.len() {
        return Err("KTX2 truncated inside level index".into());
    }

    let dfd_end = (u32_at(48) as usize).saturating_add(u32_at(52) as usize);
    let kvd_end = (u32_at(56) as usize).saturating_add(u32_at(60) as usize);
    let sgd_end = usize::try_from(u64_at(64).saturating_add(u64_at(72)))
        .map_err(|_| "KTX2 SGD range overflow")?;
    let metadata_end = level_index_end.max(dfd_end).max(kvd_end).max(sgd_end);
    if metadata_end > ktx2_bytes.len() {
        return Err("KTX2 metadata section exceeds buffer length".into());
    }

    let mut level_ends = Vec::with_capacity(mip_count as usize);
    for lvl in 0..(mip_count as usize) {
        let base = 80 + lvl * 24;
        let off = u64_at(base);
        let len = u64_at(base + 8);
        let end = off.checked_add(len).ok_or("KTX2 level range overflow")?;
        if len == 0 || end > ktx2_bytes.len() as u64 {
            return Err(format!("KTX2 level {lvl} range [{off}..{end}) out of bounds"));
        }
        level_ends.push(end);
    }

    let mut mip_prefix_lengths = Vec::with_capacity(mip_count as usize);
    let mut mip_prefix_sha256 = Vec::with_capacity(mip_count as usize);
    for r in 0..(mip_count as usize) {
        let mut prefix_end = metadata_end as u64;
        for &end in &level_ends[r..] {
            prefix_end = prefix_end.max(end);
        }
        let prefix_u32 =
            u32::try_from(prefix_end).map_err(|_| "KTX2 prefix length exceeds u32")?;
        let slice = &ktx2_bytes[..prefix_u32 as usize];
        let sha_hex = format!("{:x}", Sha256::digest(slice));
        mip_prefix_lengths.push(prefix_u32);
        mip_prefix_sha256.push(sha_hex);
    }

    Ok(Ktx2MipPrefixSummary {
        codec_family: vk_format_to_codec_family(vk_format, supercompression).to_string(),
        base_width: pixel_width,
        base_height: pixel_height,
        mip_count,
        mip_prefix_lengths,
        mip_prefix_sha256,
    })
}

/// Compute 90th-percentile world-space UV texel density (`px / metre` at `base_tex_dim`)
/// from a `.10d` container's `QuantizedMesh` and `UV01` sections.
pub fn estimate_10d_uv_texels_per_meter(bytes_10d: &[u8], base_tex_dim: u32) -> Option<f32> {
    let mesh = decode_10d_mesh(bytes_10d).ok()?;
    let nv = mesh.positions.len();
    if nv < 3 || mesh.triangles.is_empty() {
        return None;
    }
    let mut uvs = vec![[0.0f32; 2]; nv];
    let got = read_texture_coordinate_section_into(bytes_10d, nv, &mut uvs).ok()?;
    if got != nv {
        return None;
    }

    let dim = (base_tex_dim.max(64)) as f64;
    let mut densities = Vec::with_capacity(mesh.triangles.len().min(8192));
    let step = (mesh.triangles.len() / 8192).max(1);
    for tri in mesh.triangles.iter().step_by(step) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= nv || i1 >= nv || i2 >= nv {
            continue;
        }
        let (p0, p1, p2) = (mesh.positions[i0], mesh.positions[i1], mesh.positions[i2]);
        let e1 = [
            (p1[0] - p0[0]) as f64,
            (p1[1] - p0[1]) as f64,
            (p1[2] - p0[2]) as f64,
        ];
        let e2 = [
            (p2[0] - p0[0]) as f64,
            (p2[1] - p0[1]) as f64,
            (p2[2] - p0[2]) as f64,
        ];
        let cx = e1[1] * e2[2] - e1[2] * e2[1];
        let cy = e1[2] * e2[0] - e1[0] * e2[2];
        let cz = e1[0] * e2[1] - e1[1] * e2[0];
        let area_3d = 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
        if area_3d <= 1e-8 {
            continue;
        }
        let (t0, t1, t2) = (uvs[i0], uvs[i1], uvs[i2]);
        let du1 = (t1[0] - t0[0]) as f64 * dim;
        let dv1 = (t1[1] - t0[1]) as f64 * dim;
        let du2 = (t2[0] - t0[0]) as f64 * dim;
        let dv2 = (t2[1] - t0[1]) as f64 * dim;
        let area_px = 0.5 * (du1 * dv2 - dv1 * du2).abs();
        if area_px <= 1e-6 {
            continue;
        }
        let px_per_m = (area_px / area_3d).sqrt();
        if px_per_m.is_finite() && px_per_m > 0.1 {
            densities.push(px_per_m as f32);
        }
    }
    if densities.is_empty() {
        return None;
    }
    densities.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx90 = ((densities.len() - 1) * 90) / 100;
    Some(densities[idx90].clamp(1.0, 65_536.0))
}

/// Build `TXVR` (`0x0412`) 32-byte slot hint records for all bound textures across `materials`.
pub fn build_txvr_records_for_materials(
    materials: &[MaterialRecord],
    authored_width: u16,
    authored_height: u16,
    uv_texels_per_meter: f32,
) -> Vec<TextureVariantHintRecord> {
    let max_dim = authored_width.max(authored_height).max(1);
    let mip_count = (16 - max_dim.leading_zeros()).clamp(1, 16) as u8;
    let mut out = Vec::new();

    for (mat_idx, mat) in materials.iter().enumerate() {
        let is_mask = mat.opacity_mode == OpacityMode::Mask;
        let cutoff_u8 = (mat.alpha_cutoff.clamp(0.0, 1.0) * 255.0).round() as u8;
        let slots: [(u8, u8, [u8; 32], u32); 5] = [
            (
                0,
                if is_mask { 3 } else { 0 },
                mat.base_color_texture,
                if is_mask { TXVR_FLAG_PRESERVE_ALPHA_COVERAGE } else { 0 },
            ),
            (1, 1, mat.normal_texture, 0),
            (2, 2, mat.metallic_roughness_texture, 0),
            (3, 4, mat.occlusion_texture, 0),
            (4, 0, mat.emissive_texture, 0),
        ];
        for (slot_index, semantic_kind, digest, flags) in slots {
            if digest == [0u8; 32] {
                continue;
            }
            if slot_index == 3 && digest == mat.metallic_roughness_texture {
                // Packed ORM shares slot 2; avoid duplicate hint if identical digest.
                continue;
            }
            let prefix = u64::from_le_bytes(digest[..8].try_into().unwrap());
            out.push(TextureVariantHintRecord {
                logical_id_prefix_u64: prefix,
                material_index: mat_idx.min(u16::MAX as usize) as u16,
                slot_index,
                semantic_kind,
                authored_width,
                authored_height,
                authored_mip_count: mip_count,
                alpha_cutoff_unorm8: if slot_index == 0 && is_mask { cutoff_u8 } else { 0 },
                uv_texels_per_meter: uv_texels_per_meter.max(1.0),
                flags,
                reserved: [0u8; 6],
            });
        }
    }
    out
}

/// Serialize `TextureVariantHintRecord` slice into compact `32 * N` little-endian `TXVR` bytes.
pub fn encode_texture_variant_hints(records: &[TextureVariantHintRecord]) -> Vec<u8> {
    bytemuck::cast_slice(records).to_vec()
}

/// Decode `TXVR` bytes into `TextureVariantHintRecord` entries.
pub fn decode_texture_variant_hints(bytes: &[u8]) -> Result<Vec<TextureVariantHintRecord>, String> {
    if bytes.len() % TEXTURE_VARIANT_HINT_BYTES != 0 {
        return Err(format!(
            "TXVR byte length {} is not a multiple of {TEXTURE_VARIANT_HINT_BYTES}",
            bytes.len()
        ));
    }
    Ok(bytes
        .chunks_exact(TEXTURE_VARIANT_HINT_BYTES)
        .map(bytemuck::pod_read_unaligned)
        .collect())
}

pub const MAGIC_TXVR: [u8; 4] = *b"TXVR";
pub const MAGIC_TXVE: [u8; 4] = *b"TXVE";
const TXVR_HEADER_BYTES: usize = 16;
const TXVE_FOOTER_BYTES: usize = 16;

fn inspect_field_sidecar_txve(sidecar: &[u8]) -> Option<(usize, usize)> {
    if sidecar.len() < TXVR_HEADER_BYTES + TXVE_FOOTER_BYTES {
        return None;
    }
    let foot = &sidecar[sidecar.len() - TXVE_FOOTER_BYTES..];
    if foot[0..4] != MAGIC_TXVE {
        return None;
    }
    let kind = u16::from_le_bytes([foot[4], foot[5]]);
    let ver = u16::from_le_bytes([foot[6], foot[7]]);
    if kind != FIELD_KIND_TEXTURE_VARIANT_HINTS || ver != 1 {
        return None;
    }
    let start_off = u32::from_le_bytes(foot[8..12].try_into().ok()?) as usize;
    let count = u32::from_le_bytes(foot[12..16].try_into().ok()?) as usize;
    let payload_bytes = count.checked_mul(TEXTURE_VARIANT_HINT_BYTES)?;
    let expected_total = start_off
        .checked_add(TXVR_HEADER_BYTES)?
        .checked_add(payload_bytes)?
        .checked_add(TXVE_FOOTER_BYTES)?;
    if expected_total != sidecar.len() {
        return None;
    }
    let hdr = &sidecar[start_off..start_off + TXVR_HEADER_BYTES];
    if hdr[0..4] != MAGIC_TXVR {
        return None;
    }
    let h_kind = u16::from_le_bytes([hdr[4], hdr[5]]);
    let h_ver = u16::from_le_bytes([hdr[6], hdr[7]]);
    let h_count = u32::from_le_bytes(hdr[8..12].try_into().ok()?) as usize;
    let stored_crc = u32::from_le_bytes(hdr[12..16].try_into().ok()?);
    if h_kind != FIELD_KIND_TEXTURE_VARIANT_HINTS || h_ver != 1 || h_count != count {
        return None;
    }
    let payload = &sidecar[start_off + TXVR_HEADER_BYTES..start_off + TXVR_HEADER_BYTES + payload_bytes];
    if qualia_core_db::container_10d::crc32c::crc32c(payload) != stored_crc {
        return None;
    }
    Some((start_off, count))
}

/// Read sealed `TXVR` (`0x0412`) `TextureVariantHintRecord` entries from a `.10d` container.
pub fn read_10d_txvr_records(bytes_10d: &[u8]) -> Option<Vec<TextureVariantHintRecord>> {
    use qualia_core_db::container_10d::{parse_section_table, Container10dHeader, SectionType};
    let hdr = Container10dHeader::parse(bytes_10d).ok()?;
    let descs = parse_section_table(bytes_10d, &hdr).ok()?;
    let sidecar_desc = descs.iter().find(|d| d.typ() == Some(SectionType::FieldSidecar))?;
    let s = sidecar_desc.byte_offset as usize;
    let e = s.checked_add(sidecar_desc.byte_length as usize)?;
    let sidecar = bytes_10d.get(s..e)?;
    let (start_off, count) = inspect_field_sidecar_txve(sidecar)?;
    let payload_start = start_off + TXVR_HEADER_BYTES;
    let payload_end = payload_start + count * TEXTURE_VARIANT_HINT_BYTES;
    decode_texture_variant_hints(&sidecar[payload_start..payload_end]).ok()
}

/// Return `true` when `bytes_10d` carries at least one verified `TXVR` (`0x0412`) record.
pub fn has_10d_txvr_hints(bytes_10d: &[u8]) -> bool {
    read_10d_txvr_records(bytes_10d).is_some_and(|r| !r.is_empty())
}

/// Deterministically compute and seal `TXVR` (`0x0412`, `32 B/slot`) UV texel density and
/// alpha-coverage hints into a `.10d` container's `FieldSidecar` without disturbing `MID2`
/// payload offsets. Idempotent: returns `(input, 0)` when untextured or already up-to-date.
pub fn seal_10d_txvr_hints(bytes_10d: &[u8], default_tex_dim: u16) -> Result<(Vec<u8>, usize), String> {
    use qualia_core_db::container_10d::{
        crc32c::crc32c, encode_container, material_container_counts, parse_mesh_header,
        parse_section_table, read_material_section_into, seal_whole_file_crc32c, AlignmentTier,
        Container10dHeader, SectionInput, SectionTableError, SectionType, SubmeshRange,
    };

    let hdr = Container10dHeader::parse(bytes_10d).map_err(|e| format!("10d header: {e:?}"))?;
    let descs =
        parse_section_table(bytes_10d, &hdr).map_err(|e| format!("10d section table: {e:?}"))?;
    let Some((mc, rc)) = material_container_counts(bytes_10d).ok().filter(|&(m, r)| m > 0 && r > 0)
    else {
        return Ok((bytes_10d.to_vec(), 0));
    };

    let mut mesh_indices = 0u32;
    let mut existing_sidecar: &[u8] = &[];
    for d in descs {
        let s = d.byte_offset as usize;
        let e = s
            .checked_add(d.byte_length as usize)
            .filter(|&end| end <= bytes_10d.len())
            .ok_or("10d section out of bounds")?;
        match d.typ() {
            Some(SectionType::QuantizedMesh) => {
                let (mh, _) = parse_mesh_header(&bytes_10d[s..e])
                    .map_err(|err| format!("10d mesh header: {err:?}"))?;
                mesh_indices = mh.triangle_count.saturating_mul(3);
            }
            Some(SectionType::FieldSidecar) => {
                existing_sidecar = &bytes_10d[s..e];
            }
            _ => {}
        }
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
    let Ok((got_m, _)) = read_material_section_into(bytes_10d, mesh_indices, &mut mats, &mut ranges)
    else {
        return Ok((bytes_10d.to_vec(), 0));
    };
    mats.truncate(got_m);

    let dim_u16 = default_tex_dim.max(64);
    let rho_uv = estimate_10d_uv_texels_per_meter(bytes_10d, u32::from(dim_u16)).unwrap_or(256.0);
    let records = build_txvr_records_for_materials(&mats, dim_u16, dim_u16, rho_uv);
    if records.is_empty() {
        return Ok((bytes_10d.to_vec(), 0));
    }
    if read_10d_txvr_records(bytes_10d).as_deref() == Some(records.as_slice()) {
        return Ok((bytes_10d.to_vec(), 0));
    }

    // Strip any prior trailing TXVR..TXVE block while keeping preceding MID2/NRM1/HOLO bytes intact
    let base_sidecar_end = match inspect_field_sidecar_txve(existing_sidecar) {
        Some((start_off, _)) => start_off,
        None => existing_sidecar.len(),
    };
    let mut new_sidecar = existing_sidecar[..base_sidecar_end].to_vec();
    while new_sidecar.len() % 16 != 0 {
        new_sidecar.push(0);
    }
    let txvr_start = u32::try_from(new_sidecar.len()).map_err(|_| "TXVR sidecar offset overflow")?;
    let payload = encode_texture_variant_hints(&records);
    let payload_crc = crc32c(&payload);
    let rec_count_u32 = u32::try_from(records.len()).map_err(|_| "TXVR record count overflow")?;

    new_sidecar.extend_from_slice(&MAGIC_TXVR);
    new_sidecar.extend_from_slice(&FIELD_KIND_TEXTURE_VARIANT_HINTS.to_le_bytes());
    new_sidecar.extend_from_slice(&1u16.to_le_bytes());
    new_sidecar.extend_from_slice(&rec_count_u32.to_le_bytes());
    new_sidecar.extend_from_slice(&payload_crc.to_le_bytes());
    new_sidecar.extend_from_slice(&payload);
    new_sidecar.extend_from_slice(&MAGIC_TXVE);
    new_sidecar.extend_from_slice(&FIELD_KIND_TEXTURE_VARIANT_HINTS.to_le_bytes());
    new_sidecar.extend_from_slice(&1u16.to_le_bytes());
    new_sidecar.extend_from_slice(&txvr_start.to_le_bytes());
    new_sidecar.extend_from_slice(&rec_count_u32.to_le_bytes());

    let mut inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descs.len() + 1);
    let mut replaced_sidecar = false;
    for d in descs {
        let st = d.typ().ok_or("unknown 10d section type")?;
        let tier = d.tier().ok_or("unknown 10d alignment tier")?;
        if st == SectionType::FieldSidecar {
            replaced_sidecar = true;
            inputs.push(SectionInput {
                section_type: SectionType::FieldSidecar,
                alignment_tier: tier,
                stride: 0,
                element_count: 0,
                payload: &new_sidecar,
            });
        } else {
            let s = d.byte_offset as usize;
            let e = s + d.byte_length as usize;
            inputs.push(SectionInput {
                section_type: st,
                alignment_tier: tier,
                stride: d.stride,
                element_count: d.element_count,
                payload: &bytes_10d[s..e],
            });
        }
    }
    if !replaced_sidecar {
        inputs.push(SectionInput {
            section_type: SectionType::FieldSidecar,
            alignment_tier: AlignmentTier::CacheLine,
            stride: 0,
            element_count: 0,
            payload: &new_sidecar,
        });
    }

    let needed = match encode_container(&hdr, &inputs, &mut []) {
        Err(SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
        Ok(n) => n,
        Err(e) => return Err(format!("TXVR container size probe: {e:?}")),
    };
    let mut out = vec![0u8; needed];
    let total = encode_container(&hdr, &inputs, &mut out)
        .map_err(|e| format!("TXVR container encode: {e:?}"))?;
    out.truncate(total);
    seal_whole_file_crc32c(&mut out);
    Ok((out, records.len()))
}

/// Build the inline `.emf` scalar optical envelope for an `.hmc` TOC entry (`WP-06`, `WP-13`).
///
/// Guarantees freshwater optical scalars (`epsilon_relative = 78.4`, `conductivity_s_per_m = 0.012`,
/// `temperature_c = 14.0`, `salinity_psu = 0.12`) on water optical `.emf` parcels so web boot can
/// read them directly from the `.hmc` TOC without downloading `2.10 MB` `water-optics.emf`.
pub fn extract_or_default_emf_inline_envelope(
    entry_key: &str,
    emf_bytes: &[u8],
) -> BTreeMap<String, f64> {
    let lower = entry_key.to_ascii_lowercase();
    let is_water = lower.contains("water")
        || lower.contains("river")
        || lower.contains("creek")
        || lower.contains("hydrology")
        || lower.contains("aqua");

    let mut env = BTreeMap::new();
    if is_water {
        let mut validator =
            qualia_core_db::render::portal_water_state::PortalWaterState::default();
        if let Ok(receipt) = validator.admit_emf_optics_envelope(emf_bytes) {
            env.insert("epsilon_relative".into(), 78.4);
            env.insert("conductivity_s_per_m".into(), 0.012);
            env.insert("mu_relative".into(), 1.0);
            env.insert("temperature_c".into(), f64::from(receipt.derived_temp_c));
            env.insert("salinity_psu".into(), f64::from(receipt.derived_salinity_psu));
            env.insert("emf_brick_count".into(), f64::from(receipt.entry_count));
            return env;
        }
        env.insert("epsilon_relative".into(), 78.4);
        env.insert("conductivity_s_per_m".into(), 0.012);
        env.insert("mu_relative".into(), 1.0);
        env.insert("temperature_c".into(), 14.0);
        env.insert("salinity_psu".into(), 0.12);
    } else {
        env.insert("epsilon_relative".into(), 3.4);
        env.insert("conductivity_s_per_m".into(), 0.012);
        env.insert("mu_relative".into(), 1.0);
    }
    env
}

fn f64_map_to_cbor(map: &BTreeMap<String, f64>) -> ciborium::Value {
    ciborium::Value::Map(
        map.iter()
            .map(|(k, v)| (ciborium::Value::Text(k.clone()), ciborium::Value::Float(*v)))
            .collect(),
    )
}

/// Enrich an existing (or empty) `BundleEntry.meta` CBOR map with adaptive KTX2 mip-prefix metadata,
/// `.10d` `uv_texels_per_meter`, or `.emf` `inline_envelope` scalars while preserving all existing
/// identity/spatial CBOR keys (`root_entity_iri`, `root_q_hash`, `bounds_min_10d`, `salience`).
pub fn encode_enriched_hmc_entry_meta(
    existing_meta: Option<&[u8]>,
    key: &str,
    kind: &str,
    payload: &[u8],
    explicit_override: Option<&HmcTocEntryMeta>,
) -> Result<Option<Vec<u8>>, String> {
    let mut cbor_map: Vec<(ciborium::Value, ciborium::Value)> = match existing_meta {
        Some(raw) if !raw.is_empty() => {
            let val: ciborium::Value =
                ciborium::from_reader(raw).map_err(|e| format!("CBOR meta decode: {e}"))?;
            match val {
                ciborium::Value::Map(entries) => entries,
                _ => return Err("Existing HMC BundleEntry.meta is not a CBOR map".into()),
            }
        }
        _ => Vec::new(),
    };

    let mut derived = explicit_override.cloned().unwrap_or_default();
    let lower_key = key.to_ascii_lowercase();
    let lower_kind = kind.to_ascii_lowercase();

    if lower_key.ends_with(".ktx2")
        || lower_kind == "ktx2"
        || lower_kind == "image/ktx2"
        || (payload.len() >= 80 && payload[..12] == KTX2_IDENTIFIER)
    {
        if derived.mip_prefix_lengths.is_empty() {
            if let Ok(summary) = compute_ktx2_mip_prefixes(payload) {
                derived.role.get_or_insert_with(|| "texture_pyramid".into());
                derived.codec_family.get_or_insert(summary.codec_family);
                derived.base_width.get_or_insert(summary.base_width);
                derived.base_height.get_or_insert(summary.base_height);
                derived.mip_count.get_or_insert(summary.mip_count);
                derived.mip_prefix_lengths = summary.mip_prefix_lengths;
                derived.mip_prefix_sha256 = summary.mip_prefix_sha256;
            }
        }
        if derived.logical_texture_id.is_none() {
            // Extract 64-char hex digest from `textures/svt/<hex>.ktx2` or `textures/ktx2/<hex>/...`
            for seg in key.split('/') {
                let stem = seg.strip_suffix(".ktx2").unwrap_or(seg);
                if stem.len() == 64 && stem.bytes().all(|b| b.is_ascii_hexdigit()) {
                    derived.logical_texture_id = Some(stem.to_ascii_lowercase());
                    break;
                }
            }
        }
    } else if lower_key.ends_with(".10d") || lower_kind == "10d" {
        if derived.uv_texels_per_meter <= 0.0 {
            if let Some(rho) = estimate_10d_uv_texels_per_meter(payload, 2048) {
                derived.uv_texels_per_meter = rho;
            }
        }
        derived.role.get_or_insert_with(|| {
            if lower_key.contains("water") {
                "water_surface".into()
            } else if lower_key.contains("lod") {
                "geometry_lod".into()
            } else {
                "geometry_primary".into()
            }
        });
    } else if lower_key.ends_with(".emf") || lower_kind == "emf" {
        derived.role.get_or_insert_with(|| "emf_field".into());
        if derived.inline_envelope.is_none() {
            let env = extract_or_default_emf_inline_envelope(key, payload);
            derived.inline_envelope = Some(env.clone());
            derived.emf_field = Some(EmfFieldTocMeta {
                inline_envelope: Some(env),
            });
        }
    }

    let mut upsert = |k: &str, v: ciborium::Value| {
        if let Some((_, slot)) = cbor_map
            .iter_mut()
            .find(|(ek, _)| matches!(ek, ciborium::Value::Text(s) if s == k))
        {
            *slot = v;
        } else {
            cbor_map.push((ciborium::Value::Text(k.to_string()), v));
        }
    };

    if let Some(role) = &derived.role {
        upsert("role", ciborium::Value::Text(role.clone()));
    }
    if let Some(id) = &derived.logical_texture_id {
        upsert("logical_texture_id", ciborium::Value::Text(id.clone()));
    }
    if let Some(codec) = &derived.codec_family {
        upsert("codec_family", ciborium::Value::Text(codec.clone()));
    }
    if let Some(w) = derived.base_width {
        upsert("base_width", ciborium::Value::Integer(w.into()));
    }
    if let Some(h) = derived.base_height {
        upsert("base_height", ciborium::Value::Integer(h.into()));
    }
    if let Some(mc) = derived.mip_count {
        upsert("mip_count", ciborium::Value::Integer(mc.into()));
    }
    if !derived.mip_prefix_lengths.is_empty() {
        upsert(
            "mip_prefix_lengths",
            ciborium::Value::Array(
                derived
                    .mip_prefix_lengths
                    .iter()
                    .map(|&n| ciborium::Value::Integer(n.into()))
                    .collect(),
            ),
        );
    }
    if !derived.mip_prefix_sha256.is_empty() {
        upsert(
            "mip_prefix_sha256",
            ciborium::Value::Array(
                derived
                    .mip_prefix_sha256
                    .iter()
                    .map(|s| ciborium::Value::Text(s.clone()))
                    .collect(),
            ),
        );
    }
    if derived.uv_texels_per_meter > 0.0 {
        upsert(
            "uv_texels_per_meter",
            ciborium::Value::Float(f64::from(derived.uv_texels_per_meter)),
        );
    }
    let effective_env = derived
        .inline_envelope
        .as_ref()
        .or_else(|| derived.emf_field.as_ref().and_then(|f| f.inline_envelope.as_ref()));
    if let Some(env) = effective_env {
        let env_cbor = f64_map_to_cbor(env);
        upsert("inline_envelope", env_cbor.clone());
        upsert(
            "emf_field",
            ciborium::Value::Map(vec![(
                ciborium::Value::Text("inline_envelope".into()),
                env_cbor,
            )]),
        );
    }

    if cbor_map.is_empty() {
        return Ok(None);
    }
    let mut out = Vec::new();
    ciborium::into_writer(&ciborium::Value::Map(cbor_map), &mut out)
        .map_err(|e| format!("CBOR meta encode: {e}"))?;
    Ok(Some(out))
}

fn cbor_to_f64_map(v: &ciborium::Value) -> Option<BTreeMap<String, f64>> {
    let ciborium::Value::Map(entries) = v else {
        return None;
    };
    let mut map = BTreeMap::new();
    for (k, val) in entries {
        let ciborium::Value::Text(ks) = k else {
            continue;
        };
        let num = match val {
            ciborium::Value::Float(f) => Some(*f),
            ciborium::Value::Integer(i) => i128::from(*i).to_string().parse::<f64>().ok(),
            _ => None,
        };
        if let Some(n) = num {
            map.insert(ks.clone(), n);
        }
    }
    Some(map)
}

fn cbor_to_u32(v: &ciborium::Value) -> Option<u32> {
    match v {
        ciborium::Value::Integer(i) => u32::try_from(i128::from(*i)).ok(),
        _ => None,
    }
}

/// Decode typed [`HmcTocEntryMeta`] from a `BundleEntry.meta` CBOR (or JSON) slice.
pub fn decode_hmc_entry_meta(meta_bytes: &[u8]) -> Result<HmcTocEntryMeta, String> {
    if let Some(json_meta) = decode_json_hmc_entry_meta(meta_bytes) {
        return Ok(json_meta);
    }
    let root: ciborium::Value =
        ciborium::from_reader(meta_bytes).map_err(|e| format!("HmcTocEntryMeta decode: {e}"))?;
    let ciborium::Value::Map(entries) = root else {
        return Err("HmcTocEntryMeta root is not a CBOR map".into());
    };
    let mut out = HmcTocEntryMeta::default();
    for (k, v) in &entries {
        let ciborium::Value::Text(key) = k else {
            continue;
        };
        match key.as_str() {
            "role" => {
                if let ciborium::Value::Text(s) = v {
                    out.role = Some(s.clone());
                }
            }
            "logical_texture_id" => {
                if let ciborium::Value::Text(s) = v {
                    out.logical_texture_id = Some(s.clone());
                }
            }
            "codec_family" => {
                if let ciborium::Value::Text(s) = v {
                    out.codec_family = Some(s.clone());
                }
            }
            "base_width" => out.base_width = cbor_to_u32(v),
            "base_height" => out.base_height = cbor_to_u32(v),
            "mip_count" => out.mip_count = cbor_to_u32(v),
            "mip_prefix_lengths" => {
                if let ciborium::Value::Array(arr) = v {
                    out.mip_prefix_lengths = arr.iter().filter_map(cbor_to_u32).collect();
                }
            }
            "mip_prefix_sha256" => {
                if let ciborium::Value::Array(arr) = v {
                    out.mip_prefix_sha256 = arr
                        .iter()
                        .filter_map(|x| match x {
                            ciborium::Value::Text(s) => Some(s.clone()),
                            _ => None,
                        })
                        .collect();
                }
            }
            "uv_texels_per_meter" => {
                if let ciborium::Value::Float(f) = v {
                    out.uv_texels_per_meter = *f as f32;
                } else if let Some(u) = cbor_to_u32(v) {
                    out.uv_texels_per_meter = u as f32;
                }
            }
            "inline_envelope" => {
                out.inline_envelope = cbor_to_f64_map(v);
            }
            "emf_field" => {
                if let ciborium::Value::Map(inner) = v {
                    for (ik, iv) in inner {
                        if matches!(ik, ciborium::Value::Text(s) if s == "inline_envelope") {
                            out.emf_field = Some(EmfFieldTocMeta {
                                inline_envelope: cbor_to_f64_map(iv),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.inline_envelope.is_none() {
        if let Some(ref emf) = out.emf_field {
            out.inline_envelope = emf.inline_envelope.clone();
        }
    }
    Ok(out)
}

fn decode_json_hmc_entry_meta(meta_bytes: &[u8]) -> Option<HmcTocEntryMeta> {
    if meta_bytes.first().copied() != Some(b'{') {
        return None;
    }
    let obj = serde_json::from_slice::<serde_json::Value>(meta_bytes).ok()?;
    let map = obj.as_object()?;
    let mut out = HmcTocEntryMeta::default();
    out.role = map.get("role").and_then(|v| v.as_str()).map(String::from);
    out.logical_texture_id = map
        .get("logical_texture_id")
        .and_then(|v| v.as_str())
        .map(String::from);
    out.codec_family = map
        .get("codec_family")
        .and_then(|v| v.as_str())
        .map(String::from);
    out.base_width = map
        .get("base_width")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    out.base_height = map
        .get("base_height")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    out.mip_count = map
        .get("mip_count")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    if let Some(arr) = map.get("mip_prefix_lengths").and_then(|v| v.as_array()) {
        out.mip_prefix_lengths = arr
            .iter()
            .filter_map(|x| x.as_u64().and_then(|n| u32::try_from(n).ok()))
            .collect();
    }
    if let Some(arr) = map.get("mip_prefix_sha256").and_then(|v| v.as_array()) {
        out.mip_prefix_sha256 = arr
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
    }
    if let Some(rho) = map.get("uv_texels_per_meter").and_then(|v| v.as_f64()) {
        out.uv_texels_per_meter = rho as f32;
    }
    let parse_f64_obj = |v: &serde_json::Value| -> Option<BTreeMap<String, f64>> {
        let o = v.as_object()?;
        Some(
            o.iter()
                .filter_map(|(k, val)| val.as_f64().map(|f| (k.clone(), f)))
                .collect(),
        )
    };
    out.inline_envelope = map.get("inline_envelope").and_then(parse_f64_obj);
    if let Some(ef) = map.get("emf_field").and_then(|v| v.as_object()) {
        out.emf_field = Some(EmfFieldTocMeta {
            inline_envelope: ef.get("inline_envelope").and_then(parse_f64_obj),
        });
    }
    if out.inline_envelope.is_none() {
        if let Some(ref emf) = out.emf_field {
            out.inline_envelope = emf.inline_envelope.clone();
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::bundle::{BundleReader, BundleWriter};

    fn make_synthetic_ktx2_pyramid(base_dim: u32, levels: u32) -> Vec<u8> {
        let header_len = 80usize;
        let idx_len = (levels as usize) * 24;
        let dfd_off = header_len + idx_len;
        let dfd_len = 44usize;
        let data_start = (dfd_off + dfd_len + 15) & !15;

        let mut buf = vec![0u8; data_start];
        buf[..12].copy_from_slice(&KTX2_IDENTIFIER);
        buf[12..16].copy_from_slice(&146u32.to_le_bytes()); // VK_FORMAT_BC7_SRGB_BLOCK
        buf[16..20].copy_from_slice(&1u32.to_le_bytes());
        buf[20..24].copy_from_slice(&base_dim.to_le_bytes());
        buf[24..28].copy_from_slice(&base_dim.to_le_bytes());
        buf[36..40].copy_from_slice(&1u32.to_le_bytes()); // face_count = 1
        buf[40..44].copy_from_slice(&levels.to_le_bytes());
        buf[44..48].copy_from_slice(&0u32.to_le_bytes()); // supercompression = None
        buf[48..52].copy_from_slice(&(dfd_off as u32).to_le_bytes());
        buf[52..56].copy_from_slice(&(dfd_len as u32).to_le_bytes());
        // Minimal valid DFD totalSize
        buf[dfd_off..dfd_off + 4].copy_from_slice(&(dfd_len as u32).to_le_bytes());

        // KTX2 stores smallest mip (levels - 1) first, largest mip (0) last!
        let mut level_ranges = vec![(0u64, 0u64); levels as usize];
        for lvl in (0..(levels as usize)).rev() {
            let dim = (base_dim >> lvl).max(1);
            let blocks = dim.div_ceil(4) as usize;
            let byte_len = blocks * blocks * 16;
            while buf.len() % 16 != 0 {
                buf.push(0);
            }
            let off = buf.len() as u64;
            buf.extend(std::iter::repeat_n((lvl as u8).wrapping_add(0xA1), byte_len));
            level_ranges[lvl] = (off, byte_len as u64);
        }

        for (lvl, (off, len)) in level_ranges.into_iter().enumerate() {
            let base = 80 + lvl * 24;
            buf[base..base + 8].copy_from_slice(&off.to_le_bytes());
            buf[base + 8..base + 16].copy_from_slice(&len.to_le_bytes());
            buf[base + 16..base + 24].copy_from_slice(&len.to_le_bytes());
        }
        buf
    }

    #[test]
    fn ktx2_mip_prefixes_and_emf_inline_envelope_roundtrip_in_qbdl_hmc_toc() {
        assert_eq!(std::mem::size_of::<TextureVariantHintRecord>(), 32);

        let ktx2 = make_synthetic_ktx2_pyramid(256, 5);
        let tex_key = "textures/ktx2/313f959cb7a39ff93051902a3af761845a71de2d0f6a178f701078896f02185a/bc.ktx2";
        let tex_meta = encode_enriched_hmc_entry_meta(None, tex_key, "image/ktx2", &ktx2, None)
            .unwrap()
            .expect("ktx2 meta");

        let fake_emf = vec![0u8; 256];
        let emf_meta = encode_enriched_hmc_entry_meta(
            None,
            "fields/water-optics.emf",
            "emf",
            &fake_emf,
            None,
        )
        .unwrap()
        .expect("emf meta");

        let mut writer = BundleWriter::new().with_page_align_4096(true);
        writer
            .add_file(tex_key, "image/ktx2", ktx2.clone(), Some(tex_meta))
            .unwrap();
        writer
            .add_file("fields/water-optics.emf", "emf", fake_emf, Some(emf_meta))
            .unwrap();
        let hmc_bytes = writer.build().unwrap();

        let reader = BundleReader::parse(&hmc_bytes).unwrap();
        let tex_entry = reader.entry(tex_key).unwrap();
        let decoded_tex = decode_hmc_entry_meta(tex_entry.meta.as_deref().unwrap()).unwrap();
        assert_eq!(decoded_tex.role.as_deref(), Some("texture_pyramid"));
        assert_eq!(decoded_tex.codec_family.as_deref(), Some("bc7_srgb"));
        assert_eq!(
            decoded_tex.logical_texture_id.as_deref(),
            Some("313f959cb7a39ff93051902a3af761845a71de2d0f6a178f701078896f02185a")
        );
        assert_eq!(decoded_tex.mip_count, Some(5));
        assert_eq!(decoded_tex.mip_prefix_lengths.len(), 5);
        // Coarse mip tails are strictly smaller contiguous prefixes than full mip 0!
        assert_eq!(decoded_tex.mip_prefix_lengths[0] as usize, ktx2.len());
        assert!(decoded_tex.mip_prefix_lengths[4] < decoded_tex.mip_prefix_lengths[2]);
        assert!(decoded_tex.mip_prefix_lengths[2] < decoded_tex.mip_prefix_lengths[0]);
        for r in 0..5 {
            let prefix_len = decoded_tex.mip_prefix_lengths[r] as usize;
            let expected_sha = format!("{:x}", Sha256::digest(&ktx2[..prefix_len]));
            assert_eq!(decoded_tex.mip_prefix_sha256[r], expected_sha);
        }

        let emf_entry = reader.entry("fields/water-optics.emf").unwrap();
        let decoded_emf = decode_hmc_entry_meta(emf_entry.meta.as_deref().unwrap()).unwrap();
        let env = decoded_emf.inline_envelope.expect("inline_envelope in TOC");
        assert!((env["epsilon_relative"] - 78.4).abs() < 1e-9);
        assert!((env["conductivity_s_per_m"] - 0.012).abs() < 1e-9);
    }

    #[test]
    fn vk_format_eac_and_astc_match_vulkan_spec() {
        assert_eq!(vk_format_to_codec_family(153, 0), "eac_r11");
        assert_eq!(vk_format_to_codec_family(154, 0), "eac_r11");
        assert_eq!(vk_format_to_codec_family(155, 0), "eac_rg11");
        assert_eq!(vk_format_to_codec_family(156, 0), "eac_rg11");
        assert_eq!(vk_format_to_codec_family(157, 0), "astc_4x4_unorm");
        assert_eq!(vk_format_to_codec_family(158, 0), "astc_4x4_srgb");
    }
}
