//! PNG/JPEG -> Alpha-Coverage KTX2 v2.0 Mip-Pyramid Cooker for `.hmc` Chronicles (`WP-06`, `WP-11`, `WP-49`).
//!
//! Decodes embedded `.png`/`.jpg` textures via `qualia_core_db::render::texture_decode`,
//! generates sRGB-linear alpha-coverage RGBA8 mip chains (`AlphaMask { cutoff }`) for cutout
//! foliage/blossoms and physically filtered sRGB/normal/ORM mip chains for opaque maps, and
//! encodes Khronos KTX2 v2.0 containers ordered smallest-mip-first (`1×1` -> `mip 0`) so
//! `compute_ktx2_mip_prefixes` emits exact byte-range prefix lengths and SHA-256 digests.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::surface_procedural_and_bake::svt_ktx2::{
    mip_chain_dimensions, KTX2_MAGIC, VK_FORMAT_R8G8B8A8_SRGB, VK_FORMAT_R8G8B8A8_UNORM,
};
use qualia_core_db::container_10d::{
    material_container_counts, parse_mesh_header, parse_section_table, read_material_section_into,
    Container10dHeader, MaterialRecord, OpacityMode, SectionType, SubmeshRange,
};
use qualia_core_db::render::asset_package::HmcTextureResource;
use qualia_core_db::render::texture_decode::{decode_hmc_texture_rgba8, TextureDecodeLimits};
use std::collections::BTreeMap;

/// Filtering & color-space semantic for cooking an RGBA8 KTX2 mip pyramid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ktx2CookSemantic {
    /// sRGB color albedo/emissive with linear alpha average (`VK_FORMAT_R8G8B8A8_SRGB = 43`).
    ColorSrgb,
    /// Cutout foliage/blossom sRGB + binary-searched alpha-coverage preservation (`VK_FORMAT_R8G8B8A8_SRGB = 43`).
    AlphaMask { cutoff: f32 },
    /// Tangent-space normal map RGB renormalization (`VK_FORMAT_R8G8B8A8_UNORM = 37`).
    NormalRgba,
    /// Linear packed ORM (`R=AO, G=Roughness, B=Metallic`, `VK_FORMAT_R8G8B8A8_UNORM = 37`).
    LinearOrm,
}

impl Ktx2CookSemantic {
    pub const fn vk_format(self) -> u32 {
        match self {
            Self::ColorSrgb | Self::AlphaMask { .. } => VK_FORMAT_R8G8B8A8_SRGB,
            Self::NormalRgba | Self::LinearOrm => VK_FORMAT_R8G8B8A8_UNORM,
        }
    }

    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::ColorSrgb => "srgb_color",
            Self::AlphaMask { .. } => "alpha_mask_srgb",
            Self::NormalRgba => "normal_unorm",
            Self::LinearOrm => "orm_linear",
        }
    }
}

/// Canonical HMC entry key for a cooked KTX2 mip pyramid grouped by logical texture SHA-256
/// (`textures/ktx2/<logical_sha256_hex>/zstd.ktx2` on native, `rgba8.ktx2` on wasm32),
/// ensuring per-slot grouping in `hmc_zone_loader`.
pub fn cooked_ktx2_hmc_key(logical_sha256_hex: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        format!("textures/ktx2/{logical_sha256_hex}/zstd.ktx2")
    }
    #[cfg(target_arch = "wasm32")]
    {
        format!("textures/ktx2/{logical_sha256_hex}/rgba8.ktx2")
    }
}

/// Return `true` if `key` is a canonical `.hmc` KTX2 texture entry key (`textures/svt/...` or `textures/ktx2/...`).
pub fn is_canonical_hmc_ktx2_key(key: &str) -> bool {
    key.starts_with("textures/svt/") || key.starts_with("textures/ktx2/")
}

/// Return `true` if `key` / `kind` is an embedded raster PNG/JPEG candidate (excluding unreferenced showcase screenshots).
pub fn is_cookable_raster_entry(
    key: &str,
    kind: &str,
    sha256_bytes: &[u8; 32],
    referenced_mat_digests: &BTreeMap<[u8; 32], Ktx2CookSemantic>,
) -> bool {
    let lower_k = key.to_ascii_lowercase();
    let lower_kind = kind.to_ascii_lowercase();
    let is_png_or_jpg = lower_k.ends_with(".png")
        || lower_k.ends_with(".jpg")
        || lower_k.ends_with(".jpeg")
        || matches!(
            lower_kind.as_str(),
            "png" | "jpg" | "jpeg" | "image/png" | "image/jpeg"
        );
    if !is_png_or_jpg {
        return false;
    }
    if referenced_mat_digests.contains_key(sha256_bytes) {
        return true;
    }
    if lower_k.starts_with("textures/") {
        return true;
    }
    // Skip non-texture showcase screenshots unless referenced by a .10d MaterialRecord
    if lower_k.contains("turnaround")
        || lower_k.contains("spectral-slice")
        || lower_k.contains("preview")
        || lower_k.contains("relief")
        || lower_k.contains("thumbnail")
    {
        return false;
    }
    lower_k.contains("texture")
        || !lower_k.contains('/')
        || lower_k.contains("albedo")
        || lower_k.contains("normal")
        || lower_k.contains("orm")
        || lower_k.contains("rough")
        || lower_k.contains("foliage")
        || lower_k.contains("bark")
        || lower_k.contains("pelage")
        || lower_k.contains("diffuse")
        || lower_k.contains("emissive")
        || lower_k.contains("height")
        || lower_k.contains("metal")
        || lower_k.contains("bump")
        || lower_k.contains("colour")
        || lower_k.contains("color")
}

/// Inspect `.10d` `MAT4`/`MAT5` material records to map referenced texture SHA-256 digests to their [`Ktx2CookSemantic`].
pub fn collect_10d_material_texture_semantics(
    bytes_10d: &[u8],
    out: &mut BTreeMap<[u8; 32], Ktx2CookSemantic>,
) {
    let Ok(hdr) = Container10dHeader::parse(bytes_10d) else {
        return;
    };
    let Ok(descs) = parse_section_table(bytes_10d, &hdr) else {
        return;
    };
    let mut mesh_indices = 0u32;
    for d in descs {
        if d.typ() == Some(SectionType::QuantizedMesh) {
            let s = d.byte_offset as usize;
            let e = s.saturating_add(d.byte_length as usize);
            if let Some(slice) = bytes_10d.get(s..e) {
                if let Ok((mh, _)) = parse_mesh_header(slice) {
                    mesh_indices = mh.triangle_count.saturating_mul(3);
                }
            }
        }
    }
    let Ok((mc, rc)) = material_container_counts(bytes_10d) else {
        return;
    };
    if mc == 0 || rc == 0 {
        return;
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
        return;
    };
    for mat in &mats[..got_m] {
        if mat.base_color_texture != [0; 32] {
            let sem = if mat.opacity_mode == OpacityMode::Mask {
                Ktx2CookSemantic::AlphaMask {
                    cutoff: mat.alpha_cutoff.clamp(0.05, 0.95),
                }
            } else {
                Ktx2CookSemantic::ColorSrgb
            };
            out.insert(mat.base_color_texture, sem);
        }
        if mat.emissive_texture != [0; 32] {
            out.entry(mat.emissive_texture)
                .or_insert(Ktx2CookSemantic::ColorSrgb);
        }
        if mat.normal_texture != [0; 32] {
            out.insert(mat.normal_texture, Ktx2CookSemantic::NormalRgba);
        }
        if mat.metallic_roughness_texture != [0; 32] {
            out.insert(mat.metallic_roughness_texture, Ktx2CookSemantic::LinearOrm);
        }
        if mat.occlusion_texture != [0; 32] {
            out.entry(mat.occlusion_texture)
                .or_insert(Ktx2CookSemantic::LinearOrm);
        }
    }
}

/// Infer [`Ktx2CookSemantic`] from entry key and decoded RGBA8 alpha statistics when unreferenced.
pub fn infer_cook_semantic(
    key: &str,
    explicit: Option<Ktx2CookSemantic>,
    rgba8: &[u8],
) -> Ktx2CookSemantic {
    if let Some(sem) = explicit {
        return sem;
    }
    let lower = key.to_ascii_lowercase();
    if lower.contains("normal") {
        return Ktx2CookSemantic::NormalRgba;
    }
    if lower.contains("orm") || lower.contains("rough") || lower.contains("metal") {
        return Ktx2CookSemantic::LinearOrm;
    }
    let total_px = rgba8.len() / 4;
    if total_px > 0 {
        let masked_px = rgba8.chunks_exact(4).filter(|p| p[3] < 245).count();
        if lower.contains("foliage")
            || lower.contains("leaf")
            || (masked_px * 20 >= total_px && masked_px < total_px)
        {
            return Ktx2CookSemantic::AlphaMask { cutoff: 0.45 };
        }
    }
    Ktx2CookSemantic::ColorSrgb
}

#[inline]
fn srgb_to_linear(u: u8) -> f32 {
    let c = f32::from(u) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_u8(l: f32) -> u8 {
    let c = l.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn downsample_one_mip(
    base_rgba: &[u8],
    base_w: u32,
    base_h: u32,
    prev_rgba: &[u8],
    prev_w: u32,
    prev_h: u32,
    dst_w: u32,
    dst_h: u32,
    semantic: Ktx2CookSemantic,
) -> Vec<u8> {
    let mut dst = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    let mut raw_alpha = if matches!(semantic, Ktx2CookSemantic::AlphaMask { .. }) {
        Vec::with_capacity((dst_w as usize) * (dst_h as usize))
    } else {
        Vec::new()
    };

    let sx_scale = prev_w as f32 / dst_w as f32;
    let sy_scale = prev_h as f32 / dst_h as f32;

    for dy in 0..dst_h {
        let by0 = dy as f32 * sy_scale;
        let by1 = (dy + 1) as f32 * sy_scale;
        let y0 = by0.floor() as u32;
        let y1 = (by1.ceil() as u32).min(prev_h);

        for dx in 0..dst_w {
            let bx0 = dx as f32 * sx_scale;
            let bx1 = (dx + 1) as f32 * sx_scale;
            let x0 = bx0.floor() as u32;
            let x1 = (bx1.ceil() as u32).min(prev_w);

            let mut acc = [0.0f32; 4];
            let mut w_sum = 0.0f32;
            for sy in y0..y1 {
                let wy = (by1.min((sy + 1) as f32) - by0.max(sy as f32)).max(0.0);
                for sx in x0..x1 {
                    let wx = (bx1.min((sx + 1) as f32) - bx0.max(sx as f32)).max(0.0);
                    let w = wx * wy;
                    if w <= 0.0 {
                        continue;
                    }
                    let si = ((sy as usize) * (prev_w as usize) + (sx as usize)) * 4;
                    let p = &prev_rgba[si..si + 4];
                    match semantic {
                        Ktx2CookSemantic::ColorSrgb | Ktx2CookSemantic::AlphaMask { .. } => {
                            acc[0] += srgb_to_linear(p[0]) * w;
                            acc[1] += srgb_to_linear(p[1]) * w;
                            acc[2] += srgb_to_linear(p[2]) * w;
                            acc[3] += (f32::from(p[3]) / 255.0) * w;
                        }
                        Ktx2CookSemantic::NormalRgba => {
                            acc[0] += (f32::from(p[0]) / 127.5 - 1.0) * w;
                            acc[1] += (f32::from(p[1]) / 127.5 - 1.0) * w;
                            acc[2] += (f32::from(p[2]) / 127.5 - 1.0) * w;
                            acc[3] += (f32::from(p[3]) / 255.0) * w;
                        }
                        Ktx2CookSemantic::LinearOrm => {
                            for c in 0..4 {
                                acc[c] += (f32::from(p[c]) / 255.0) * w;
                            }
                        }
                    }
                    w_sum += w;
                }
            }
            let inv = if w_sum > 1e-8 { 1.0 / w_sum } else { 0.0 };
            let di = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            match semantic {
                Ktx2CookSemantic::ColorSrgb => {
                    dst[di] = linear_to_srgb_u8(acc[0] * inv);
                    dst[di + 1] = linear_to_srgb_u8(acc[1] * inv);
                    dst[di + 2] = linear_to_srgb_u8(acc[2] * inv);
                    dst[di + 3] = ((acc[3] * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
                Ktx2CookSemantic::AlphaMask { .. } => {
                    dst[di] = linear_to_srgb_u8(acc[0] * inv);
                    dst[di + 1] = linear_to_srgb_u8(acc[1] * inv);
                    dst[di + 2] = linear_to_srgb_u8(acc[2] * inv);
                    raw_alpha.push((acc[3] * inv).clamp(0.0, 1.0));
                }
                Ktx2CookSemantic::NormalRgba => {
                    let (mut nx, mut ny, mut nz) = (acc[0] * inv, acc[1] * inv, acc[2] * inv);
                    let len = (nx * nx + ny * ny + nz * nz).sqrt();
                    if len > 1e-6 {
                        nx /= len;
                        ny /= len;
                        nz /= len;
                    } else {
                        nx = 0.0;
                        ny = 0.0;
                        nz = 1.0;
                    }
                    dst[di] = ((nx * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                    dst[di + 1] = ((ny * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                    dst[di + 2] = ((nz * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                    dst[di + 3] = ((acc[3] * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
                Ktx2CookSemantic::LinearOrm => {
                    for c in 0..4 {
                        dst[di + c] = ((acc[c] * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                }
            }
        }
    }

    // Preserve authored base-level alpha-cutoff coverage fraction (matching etalon-render cpu_mips).
    if let Ktx2CookSemantic::AlphaMask { cutoff } = semantic {
        let base_px = ((base_w as usize) * (base_h as usize)).max(1);
        let base_cov = base_rgba
            .chunks_exact(4)
            .filter(|p| f32::from(p[3]) / 255.0 >= cutoff)
            .count();
        let target_cov = (base_cov as f64 / base_px as f64) * (raw_alpha.len() as f64);
        let mut lo = 0.0f32;
        let mut hi = 8.0f32;
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            let cnt = raw_alpha
                .iter()
                .filter(|&&a| ((a * mid).clamp(0.0, 1.0) * 255.0).round() / 255.0 >= cutoff)
                .count() as f64;
            if cnt > target_cov {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let scale = 0.5 * (lo + hi);
        for (i, &a) in raw_alpha.iter().enumerate() {
            dst[i * 4 + 3] = ((a * scale).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    dst
}

fn encode_rgba8_ktx2_mip_pyramid(
    width: u32,
    height: u32,
    semantic: Ktx2CookSemantic,
    logical_sha256_hex: &str,
    mip_levels: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    let vk_format = semantic.vk_format();
    let mut dfd = Vec::with_capacity(92);
    dfd.extend_from_slice(&92u32.to_le_bytes());
    dfd.extend_from_slice(&0u16.to_le_bytes());
    dfd.extend_from_slice(&0u16.to_le_bytes());
    dfd.extend_from_slice(&2u16.to_le_bytes());
    dfd.extend_from_slice(&88u16.to_le_bytes());
    let transfer = if vk_format == VK_FORMAT_R8G8B8A8_SRGB { 2u8 } else { 1u8 };
    dfd.extend_from_slice(&[1, 1, transfer, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]);
    for ch in 0u8..4 {
        let bit_offset = u16::from(ch) * 8;
        let channel_id = if ch == 3 { 15u8 } else { ch };
        dfd.extend_from_slice(&bit_offset.to_le_bytes());
        dfd.push(7);
        dfd.push(channel_id);
        dfd.extend_from_slice(&[0, 0, 0, 0]);
        dfd.extend_from_slice(&0u32.to_le_bytes());
        dfd.extend_from_slice(&255u32.to_le_bytes());
    }

    let mut kvd_map = BTreeMap::new();
    kvd_map.insert("qualia.logical_texture_id", logical_sha256_hex);
    kvd_map.insert("qualia.mip_semantic", semantic.as_tag());
    let mut kvd = Vec::new();
    for (k, v) in kvd_map {
        let len = k.len() + 1 + v.len() + 1;
        kvd.extend_from_slice(&(len as u32).to_le_bytes());
        kvd.extend_from_slice(k.as_bytes());
        kvd.push(0);
        kvd.extend_from_slice(v.as_bytes());
        kvd.push(0);
        while kvd.len() % 4 != 0 {
            kvd.push(0);
        }
    }

    let level_count = mip_levels.len() as u32;
    #[cfg(not(target_arch = "wasm32"))]
    let (supercompression_scheme, stored_levels): (u32, Vec<Vec<u8>>) = {
        let mut compressed = Vec::with_capacity(mip_levels.len());
        for raw in mip_levels {
            let z = zstd::bulk::compress(raw, 6)
                .map_err(|e| format!("HMC KTX2 Zstd compress failed: {e}"))?;
            compressed.push(z);
        }
        (
            crate::surface_procedural_and_bake::svt_ktx2::KTX2_SUPERCOMPRESSION_ZSTD,
            compressed,
        )
    };
    #[cfg(target_arch = "wasm32")]
    let (supercompression_scheme, stored_levels): (u32, Vec<Vec<u8>>) = (
        crate::surface_procedural_and_bake::svt_ktx2::KTX2_SUPERCOMPRESSION_NONE,
        mip_levels.to_vec(),
    );

    let use_padding = supercompression_scheme == crate::surface_procedural_and_bake::svt_ktx2::KTX2_SUPERCOMPRESSION_NONE;
    let dfd_off = (80 + (level_count as usize) * 24) as u32;
    let dfd_len = dfd.len() as u32;
    let kvd_off = dfd_off + dfd_len;
    let kvd_len = kvd.len() as u32;
    // Khronos KTX2 spec §3.10: supercompressed schemes must have zero padding bytes
    // between metadata end and the first mip, and between consecutive mip levels.
    let mut cursor = if use_padding {
        ((kvd_off + kvd_len) as usize + 15) & !15
    } else {
        (kvd_off + kvd_len) as usize
    };

    let mut offsets = vec![(0u64, 0u64, 0u64); stored_levels.len()];
    for lvl in (0..stored_levels.len()).rev() {
        let comp_len = stored_levels[lvl].len() as u64;
        let uncomp_len = mip_levels[lvl].len() as u64;
        offsets[lvl] = (cursor as u64, comp_len, uncomp_len);
        cursor += stored_levels[lvl].len();
        if use_padding {
            cursor = (cursor + 15) & !15;
        }
    }

    let mut out = Vec::with_capacity(cursor);
    out.extend_from_slice(&KTX2_MAGIC);
    out.extend_from_slice(&vk_format.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&level_count.to_le_bytes());
    out.extend_from_slice(&supercompression_scheme.to_le_bytes());
    out.extend_from_slice(&dfd_off.to_le_bytes());
    out.extend_from_slice(&dfd_len.to_le_bytes());
    out.extend_from_slice(&kvd_off.to_le_bytes());
    out.extend_from_slice(&kvd_len.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());

    for &(off, comp_len, uncomp_len) in &offsets {
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&comp_len.to_le_bytes());
        out.extend_from_slice(&uncomp_len.to_le_bytes());
    }
    out.extend_from_slice(&dfd);
    out.extend_from_slice(&kvd);
    if use_padding {
        while out.len() % 16 != 0 {
            out.push(0);
        }
    }
    for lvl in (0..stored_levels.len()).rev() {
        out.extend_from_slice(&stored_levels[lvl]);
        if use_padding {
            while out.len() % 16 != 0 {
                out.push(0);
            }
        }
    }
    Ok(out)
}

/// Decode a PNG or JPEG byte buffer, generate its full RGBA8 mip chain (preserving alpha-cutoff
/// coverage for foliage masks), and encode a Khronos KTX2 v2.0 mip-pyramid container.
pub fn cook_png_or_jpeg_to_ktx2_pyramid(
    entry_key: &str,
    mime_or_kind: &str,
    image_bytes: &[u8],
    sha256_bytes: &[u8; 32],
    logical_sha256_hex: &str,
    explicit_semantic: Option<Ktx2CookSemantic>,
) -> Result<Vec<u8>, String> {
    let lower_k = entry_key.to_ascii_lowercase();
    let lower_kind = mime_or_kind.to_ascii_lowercase();
    let mime = if image_bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || lower_k.ends_with(".png")
        || lower_kind.contains("png")
    {
        "image/png"
    } else if image_bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || lower_k.ends_with(".jpg")
        || lower_k.ends_with(".jpeg")
        || lower_kind.contains("jp")
    {
        "image/jpeg"
    } else {
        return Err(format!("Unsupported raster format for '{entry_key}'"));
    };

    let resource = HmcTextureResource {
        digest: *sha256_bytes,
        mime_type: mime,
        bytes: image_bytes,
    };
    let (base_rgba, info) = decode_hmc_texture_rgba8(&resource, TextureDecodeLimits::default())
        .map_err(|e| format!("decode '{entry_key}': {e}"))?;

    let semantic = infer_cook_semantic(entry_key, explicit_semantic, &base_rgba);
    let dims = mip_chain_dimensions(info.width, info.height);
    let mut mips = Vec::with_capacity(dims.len());
    mips.push(base_rgba);

    for lvl in 1..dims.len() {
        let (pw, ph) = dims[lvl - 1];
        let (dw, dh) = dims[lvl];
        let next = downsample_one_mip(
            &mips[0],
            info.width,
            info.height,
            &mips[lvl - 1],
            pw,
            ph,
            dw,
            dh,
            semantic,
        );
        mips.push(next);
    }

    encode_rgba8_ktx2_mip_pyramid(info.width, info.height, semantic, logical_sha256_hex, &mips)
}
