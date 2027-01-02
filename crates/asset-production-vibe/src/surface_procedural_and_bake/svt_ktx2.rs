// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust fail-closed encoder and validator for WP-SOTA-13 Tiled Sparse
//! Virtual Texturing (`KTX2` v2.0 mip pyramids with `qualia.svt.*` KVD),
//! wire-compatible with `etalon-render::texture_codec::svt_pyramid`.

use std::collections::BTreeMap;

/// Standard Khronos KTX2 12-byte file identifier.
pub const KTX2_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Maximum SVT virtual dimension supported by `etalon-render`.
pub const SVT_MAX_VIRTUAL_DIM: u32 = 16_384;

/// Vulkan format constants stored in KTX2 headers.
pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;
pub const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

/// KTX2 supercompression scheme identifiers.
pub const KTX2_SUPERCOMPRESSION_NONE: u32 = 0;
pub const KTX2_SUPERCOMPRESSION_ZSTD: u32 = 2;
pub(crate) const ZSTD_FRAME_MAGIC: [u8; 4] = [0x28, 0xB5, 0x2F, 0xFD];

/// Mandatory KTX2 Key-Value Data keys for Qualia Sparse Virtual Textures.
pub const KTX2_KVD_TILE_SIZE: &str = "qualia.svt.tile_size";
pub const KTX2_KVD_VIRTUAL_WIDTH: &str = "qualia.svt.virtual_width";
pub const KTX2_KVD_VIRTUAL_HEIGHT: &str = "qualia.svt.virtual_height";
pub const KTX2_KVD_UDIM_COLS: &str = "qualia.svt.udim_cols";
pub const KTX2_KVD_UDIM_ROWS: &str = "qualia.svt.udim_rows";
pub const KTX2_KVD_TARGET_VIRTUAL_WIDTH: &str = "qualia.svt.target_virtual_width";
pub const KTX2_KVD_TARGET_VIRTUAL_HEIGHT: &str = "qualia.svt.target_virtual_height";
pub const KTX2_KVD_TIER_PROFILE: &str = "qualia.svt.tier_profile";
pub const KTX2_KVD_DAG_SHA256: &str = "qualia.svt.dag_sha256";
pub const KTX2_KVD_CHANNEL: &str = "qualia.svt.channel";

/// Strict tile size invariant matching `etalon-render::texture_codec::svt_pyramid`.
#[inline]
pub const fn is_valid_svt_tile_size(tile_size: u32) -> bool {
    matches!(tile_size, 64 | 128 | 256)
}

/// Metadata describing a tiled Sparse Virtual Texture KTX2 mip pyramid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvtKtx2Metadata {
    pub vk_format: u32,
    pub base_width: u32,
    pub base_height: u32,
    pub tile_size: u32,
    /// Must equal `base_width` for strict `etalon-render` wire compliance.
    pub virtual_width: u32,
    /// Must equal `base_height` for strict `etalon-render` wire compliance.
    pub virtual_height: u32,
    pub udim_cols: u32,
    pub udim_rows: u32,
    /// Optional recipe target virtual resolution when encoding a smaller preview pyramid.
    pub target_virtual_width: Option<u32>,
    pub target_virtual_height: Option<u32>,
    pub tier_profile: String,
    pub dag_sha256: Option<String>,
    pub channel: Option<String>,
}

/// Validated KTX2 header + SVT key-value metadata returned by the fail-closed decoder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvtKtx2HeaderInfo {
    pub vk_format: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub level_count: u32,
    pub tile_size: u32,
    pub virtual_width: u32,
    pub virtual_height: u32,
    pub udim_cols: u32,
    pub udim_rows: u32,
    pub kvd: BTreeMap<String, String>,
    pub level_byte_lengths: Vec<u64>,
    pub level_byte_offsets: Vec<u64>,
    pub smallest_mip_first: bool,
}

fn validate_svt_metadata(meta: &SvtKtx2Metadata) -> Result<(), String> {
    if !matches!(meta.vk_format, VK_FORMAT_R8G8B8A8_UNORM | VK_FORMAT_R8G8B8A8_SRGB) {
        return Err(format!(
            "Unsupported SVT KTX2 vk_format {} (expected 37 or 43)",
            meta.vk_format
        ));
    }
    if meta.base_width == 0
        || meta.base_height == 0
        || meta.base_width > SVT_MAX_VIRTUAL_DIM
        || meta.base_height > SVT_MAX_VIRTUAL_DIM
    {
        return Err("SVT KTX2 base dimensions must be within 1..=16384".into());
    }
    if meta.virtual_width != meta.base_width || meta.virtual_height != meta.base_height {
        return Err(
            "SVT KTX2 virtual_width/virtual_height must match pixel base_width/base_height".into(),
        );
    }
    if !is_valid_svt_tile_size(meta.tile_size) {
        return Err("SVT KTX2 tile_size must be 64, 128, or 256".into());
    }
    if meta.udim_cols == 0 || meta.udim_cols > 16 || meta.udim_rows == 0 || meta.udim_rows > 16 {
        return Err("SVT KTX2 UDIM grid must be within 1..=16".into());
    }
    if let Some(tw) = meta.target_virtual_width {
        if tw == 0 || tw > SVT_MAX_VIRTUAL_DIM {
            return Err("SVT KTX2 target_virtual_width must be within 1..=16384".into());
        }
    }
    if let Some(th) = meta.target_virtual_height {
        if th == 0 || th > SVT_MAX_VIRTUAL_DIM {
            return Err("SVT KTX2 target_virtual_height must be within 1..=16384".into());
        }
    }
    Ok(())
}

/// Compute expected mip chain dimensions from `(width, height)` down to `1x1`.
pub fn mip_chain_dimensions(width: u32, height: u32) -> Vec<(u32, u32)> {
    let mut dims = Vec::new();
    let (mut w, mut h) = (width.max(1), height.max(1));
    loop {
        dims.push((w, h));
        if w == 1 && h == 1 {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    dims
}

/// Encode a standard Khronos KTX2 v2.0 mip pyramid (`level 0` base down to `1x1`)
/// carrying mandatory `qualia.svt.*` key-value metadata compatible with `etalon-render`.
pub fn encode_svt_ktx2(meta: &SvtKtx2Metadata, mip_levels: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    validate_svt_metadata(meta)?;
    let expected_dims = mip_chain_dimensions(meta.base_width, meta.base_height);
    if mip_levels.len() != expected_dims.len() {
        return Err(format!(
            "SVT KTX2 requires full mip chain ({} levels for {}x{}), got {}",
            expected_dims.len(),
            meta.base_width,
            meta.base_height,
            mip_levels.len()
        ));
    }
    for (idx, ((w, h), data)) in expected_dims.iter().zip(mip_levels.iter()).enumerate() {
        let expected_bytes = (*w as usize)
            .checked_mul(*h as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or("SVT KTX2 mip size overflow")?;
        if data.len() != expected_bytes {
            return Err(format!(
                "SVT KTX2 mip {idx} ({w}x{h}) expected {expected_bytes} bytes, got {}",
                data.len()
            ));
        }
    }

    // Minimal valid Khronos Basic Data Format Descriptor (v2, 4 channels RGBA8 UNORM/sRGB).
    let mut dfd = Vec::with_capacity(92);
    let dfd_total: u32 = 92;
    dfd.extend_from_slice(&dfd_total.to_le_bytes());
    dfd.extend_from_slice(&0u16.to_le_bytes());
    dfd.extend_from_slice(&0u16.to_le_bytes());
    dfd.extend_from_slice(&2u16.to_le_bytes());
    dfd.extend_from_slice(&88u16.to_le_bytes());
    let transfer = if meta.vk_format == VK_FORMAT_R8G8B8A8_SRGB {
        2u8
    } else {
        1u8
    };
    dfd.extend_from_slice(&[1, 1, transfer, 0]);
    dfd.extend_from_slice(&[0, 0, 0, 0]);
    dfd.extend_from_slice(&[4, 0, 0, 0, 0, 0, 0, 0]);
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
    debug_assert_eq!(dfd.len(), dfd_total as usize);

    // Deterministic sorted Key-Value Data entries (KTX2 requires UTF-8 lexicographic order).
    let mut kvd_map = BTreeMap::new();
    kvd_map.insert(KTX2_KVD_TILE_SIZE.to_string(), meta.tile_size.to_string());
    kvd_map.insert(
        KTX2_KVD_VIRTUAL_WIDTH.to_string(),
        meta.virtual_width.to_string(),
    );
    kvd_map.insert(
        KTX2_KVD_VIRTUAL_HEIGHT.to_string(),
        meta.virtual_height.to_string(),
    );
    kvd_map.insert(KTX2_KVD_UDIM_COLS.to_string(), meta.udim_cols.to_string());
    kvd_map.insert(KTX2_KVD_UDIM_ROWS.to_string(), meta.udim_rows.to_string());
    kvd_map.insert(KTX2_KVD_TIER_PROFILE.to_string(), meta.tier_profile.clone());
    if let Some(tw) = meta.target_virtual_width {
        kvd_map.insert(KTX2_KVD_TARGET_VIRTUAL_WIDTH.to_string(), tw.to_string());
    }
    if let Some(th) = meta.target_virtual_height {
        kvd_map.insert(KTX2_KVD_TARGET_VIRTUAL_HEIGHT.to_string(), th.to_string());
    }
    if let Some(sha) = &meta.dag_sha256 {
        kvd_map.insert(KTX2_KVD_DAG_SHA256.to_string(), sha.clone());
    }
    if let Some(ch) = &meta.channel {
        kvd_map.insert(KTX2_KVD_CHANNEL.to_string(), ch.clone());
    }

    let mut kvd = Vec::new();
    for (k, v) in &kvd_map {
        let entry_len = k.len() + 1 + v.len() + 1;
        kvd.extend_from_slice(&(entry_len as u32).to_le_bytes());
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
                .map_err(|e| format!("SVT KTX2 Zstd compress failed: {e}"))?;
            compressed.push(z);
        }
        (KTX2_SUPERCOMPRESSION_ZSTD, compressed)
    };
    #[cfg(target_arch = "wasm32")]
    let (supercompression_scheme, stored_levels): (u32, Vec<Vec<u8>>) =
        (KTX2_SUPERCOMPRESSION_NONE, mip_levels.to_vec());

    let use_padding = supercompression_scheme == KTX2_SUPERCOMPRESSION_NONE;
    let header_and_index = 80usize + (level_count as usize) * 24;
    let dfd_offset = header_and_index as u32;
    let dfd_len = dfd.len() as u32;
    let kvd_offset = dfd_offset + dfd_len;
    let kvd_len = kvd.len() as u32;
    // Khronos KTX2 spec §3.10: supercompressed schemes must have zero padding bytes
    // between metadata end and the first mip, and between consecutive mip levels.
    let mut data_cursor = if use_padding {
        ((kvd_offset + kvd_len) as usize + 15) & !15
    } else {
        (kvd_offset + kvd_len) as usize
    };

    let mut offsets = vec![(0u64, 0u64, 0u64); stored_levels.len()];
    for lvl in (0..stored_levels.len()).rev() {
        let comp_len = stored_levels[lvl].len() as u64;
        let uncomp_len = mip_levels[lvl].len() as u64;
        offsets[lvl] = (data_cursor as u64, comp_len, uncomp_len);
        data_cursor += stored_levels[lvl].len();
        if use_padding {
            data_cursor = (data_cursor + 15) & !15;
        }
    }

    let mut out = Vec::with_capacity(data_cursor);
    out.extend_from_slice(&KTX2_MAGIC);
    out.extend_from_slice(&meta.vk_format.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&meta.base_width.to_le_bytes());
    out.extend_from_slice(&meta.base_height.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&level_count.to_le_bytes());
    out.extend_from_slice(&supercompression_scheme.to_le_bytes());
    out.extend_from_slice(&dfd_offset.to_le_bytes());
    out.extend_from_slice(&dfd_len.to_le_bytes());
    out.extend_from_slice(&kvd_offset.to_le_bytes());
    out.extend_from_slice(&kvd_len.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    debug_assert_eq!(out.len(), 80);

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
        debug_assert_eq!(out.len() as u64, offsets[lvl].0);
        out.extend_from_slice(&stored_levels[lvl]);
        if use_padding {
            while out.len() % 16 != 0 {
                out.push(0);
            }
        }
    }
    Ok(out)
}

/// Fail-closed validator and header parser for Qualia SVT KTX2 v2.0 pyramids.
pub fn decode_and_validate_svt_ktx2(bytes: &[u8]) -> Result<SvtKtx2HeaderInfo, String> {
    if bytes.len() < 80 || bytes[..12] != KTX2_MAGIC {
        return Err("Invalid KTX2 magic header".into());
    }
    let rd_u32 = |off: usize| -> u32 { u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) };
    let rd_u64 = |off: usize| -> u64 { u64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()) };

    let vk_format = rd_u32(12);
    let type_size = rd_u32(16);
    let pixel_width = rd_u32(20);
    let pixel_height = rd_u32(24);
    let pixel_depth = rd_u32(28);
    let layer_count = rd_u32(32);
    let face_count = rd_u32(36);
    let level_count = rd_u32(40);
    let supercompression = rd_u32(44);
    let dfd_off = rd_u32(48) as usize;
    let dfd_len = rd_u32(52) as usize;
    let kvd_off = rd_u32(56) as usize;
    let kvd_len = rd_u32(60) as usize;
    let sgd_off = rd_u64(64);
    let sgd_len = rd_u64(72);

    if !matches!(vk_format, VK_FORMAT_R8G8B8A8_UNORM | VK_FORMAT_R8G8B8A8_SRGB) {
        return Err(format!("Unsupported KTX2 vk_format {vk_format} (expected 37 or 43)"));
    }
    if type_size != 1
        || pixel_depth != 0
        || layer_count != 0
        || face_count != 1
        || !matches!(supercompression, KTX2_SUPERCOMPRESSION_NONE | KTX2_SUPERCOMPRESSION_ZSTD)
        || sgd_off != 0
        || sgd_len != 0
    {
        return Err("Unsupported KTX2 header flags (requires 2D uncompressed or Zstd RGBA8, faceCount=1)".into());
    }
    if pixel_width == 0
        || pixel_height == 0
        || pixel_width > SVT_MAX_VIRTUAL_DIM
        || pixel_height > SVT_MAX_VIRTUAL_DIM
    {
        return Err("Invalid KTX2 pixel dimensions (must be within 1..=16384)".into());
    }
    let expected_dims = mip_chain_dimensions(pixel_width, pixel_height);
    if level_count as usize != expected_dims.len() {
        return Err(format!(
            "KTX2 level_count {level_count} does not match expected full mip chain ({})",
            expected_dims.len()
        ));
    }

    let idx_bytes = (level_count as usize)
        .checked_mul(24)
        .ok_or("KTX2 level index overflow")?;
    let idx_end = 80usize
        .checked_add(idx_bytes)
        .filter(|&e| e <= bytes.len())
        .ok_or("KTX2 level index out of bounds")?;
    let dfd_end = dfd_off
        .checked_add(dfd_len)
        .filter(|&e| dfd_len >= 4 && dfd_off >= idx_end && e <= bytes.len())
        .ok_or("KTX2 DFD missing or out of bounds")?;
    let kvd_end = kvd_off
        .checked_add(kvd_len)
        .filter(|&e| kvd_len > 0 && kvd_off >= idx_end && e <= bytes.len())
        .ok_or("KTX2 KVD missing or out of bounds")?;
    if dfd_off < kvd_end && kvd_off < dfd_end {
        return Err("KTX2 DFD and KVD byte ranges overlap".into());
    }
    let metadata_end = dfd_end.max(kvd_end) as u64;

    let mut level_byte_lengths = Vec::with_capacity(level_count as usize);
    let mut level_byte_offsets = Vec::with_capacity(level_count as usize);
    let mut level_ranges: Vec<(u64, u64)> = Vec::with_capacity(level_count as usize);
    for (lvl, &(mw, mh)) in expected_dims.iter().enumerate() {
        let base = 80 + lvl * 24;
        let off = rd_u64(base);
        let len = rd_u64(base + 8);
        let uncomp_len = rd_u64(base + 16);
        let expected_len = u64::from(mw)
            .checked_mul(u64::from(mh))
            .and_then(|p| p.checked_mul(4))
            .ok_or("KTX2 mip byte length overflow")?;
        if supercompression == KTX2_SUPERCOMPRESSION_NONE {
            if len != expected_len || uncomp_len != len {
                return Err(format!(
                    "KTX2 mip {lvl} byte length mismatch (got {len}/{uncomp_len}, expected {expected_len})"
                ));
            }
        } else {
            if len == 0 || uncomp_len != expected_len {
                return Err(format!(
                    "KTX2 Zstd mip {lvl} byte length mismatch (got {len}/{uncomp_len}, expected uncompressed {expected_len})"
                ));
            }
        }
        if off < metadata_end || (supercompression == KTX2_SUPERCOMPRESSION_NONE && off % 4 != 0) {
            return Err(format!("KTX2 mip {lvl} offset {off} invalid or unaligned"));
        }
        let end = off
            .checked_add(len)
            .filter(|&e| e <= bytes.len() as u64)
            .ok_or_else(|| format!("KTX2 mip level {lvl} byte range out of bounds"))?;
        if supercompression == KTX2_SUPERCOMPRESSION_ZSTD {
            let payload = &bytes[off as usize..end as usize];
            if payload.len() < 4 || payload[..4] != ZSTD_FRAME_MAGIC {
                return Err(format!("KTX2 Zstd mip {lvl} missing Zstd frame magic"));
            }
        }
        level_byte_lengths.push(len);
        level_byte_offsets.push(off);
        level_ranges.push((off, end));
    }
    let smallest_mip_first = level_byte_offsets.windows(2).all(|w| w[0] > w[1]);
    if !smallest_mip_first {
        return Err("KTX2 mip levels must be ordered smallest-mip-first for Range streaming".into());
    }
    level_ranges.sort_by_key(|&(start, _)| start);
    if supercompression == KTX2_SUPERCOMPRESSION_ZSTD {
        if let Some(&(first_start, _)) = level_ranges.first() {
            if first_start != metadata_end {
                return Err("KTX2 Zstd forbids padding between metadata and first mip level".into());
            }
        }
    }
    for pair in level_ranges.windows(2) {
        if pair[0].1 > pair[1].0 {
            return Err("KTX2 mip level byte ranges overlap".into());
        }
        if supercompression == KTX2_SUPERCOMPRESSION_ZSTD && pair[0].1 != pair[1].0 {
            return Err("KTX2 Zstd forbids padding between consecutive mip levels".into());
        }
    }

    // Strict KVD parsing: fail closed on trailing bytes, non-zero padding, or duplicate keys.
    let mut kvd = BTreeMap::new();
    let kvd_slice = &bytes[kvd_off..kvd_end];
    let mut pos = 0usize;
    while pos < kvd_slice.len() {
        let len_end = pos
            .checked_add(4)
            .filter(|&e| e <= kvd_slice.len())
            .ok_or("KTX2 KVD trailing truncated bytes")?;
        let entry_len = u32::from_le_bytes(kvd_slice[pos..len_end].try_into().unwrap()) as usize;
        pos = len_end;
        let entry_end = pos
            .checked_add(entry_len)
            .filter(|&e| entry_len > 0 && e <= kvd_slice.len())
            .ok_or("KTX2 KVD entry length out of bounds")?;
        let entry = &kvd_slice[pos..entry_end];
        let nul = entry
            .iter()
            .position(|&b| b == 0)
            .ok_or("KTX2 KVD entry missing key terminator")?;
        let key = std::str::from_utf8(&entry[..nul])
            .map_err(|_| "KTX2 KVD key is not valid UTF-8")?
            .to_string();
        let val_raw = &entry[nul + 1..];
        let val_trimmed = val_raw.strip_suffix(&[0]).unwrap_or(val_raw);
        let val = std::str::from_utf8(val_trimmed)
            .map_err(|_| "KTX2 KVD value is not valid UTF-8")?
            .to_string();
        if kvd.insert(key.clone(), val).is_some() {
            return Err(format!("Duplicate KTX2 KVD key '{key}'"));
        }
        pos = entry_end;
        while pos % 4 != 0 {
            if pos >= kvd_slice.len() || kvd_slice[pos] != 0 {
                return Err("KTX2 KVD alignment padding missing or non-zero".into());
            }
            pos += 1;
        }
    }

    let parse_kvd_u32 = |key: &str| -> Result<u32, String> {
        let s = kvd
            .get(key)
            .ok_or_else(|| format!("KTX2 missing mandatory SVT metadata key '{key}'"))?;
        s.parse::<u32>()
            .map_err(|_| format!("KTX2 SVT metadata key '{key}' is not a valid u32"))
    };
    let tile_size = parse_kvd_u32(KTX2_KVD_TILE_SIZE)?;
    let virtual_width = parse_kvd_u32(KTX2_KVD_VIRTUAL_WIDTH)?;
    let virtual_height = parse_kvd_u32(KTX2_KVD_VIRTUAL_HEIGHT)?;
    let udim_cols = parse_kvd_u32(KTX2_KVD_UDIM_COLS)?;
    let udim_rows = parse_kvd_u32(KTX2_KVD_UDIM_ROWS)?;
    if !is_valid_svt_tile_size(tile_size) {
        return Err("KTX2 qualia.svt.tile_size must be 64, 128, or 256".into());
    }
    if virtual_width != pixel_width || virtual_height != pixel_height {
        return Err("KTX2 SVT virtual_width/virtual_height must match pixel dimensions".into());
    }
    if udim_cols == 0 || udim_cols > 16 || udim_rows == 0 || udim_rows > 16 {
        return Err("KTX2 SVT UDIM grid must be within 1..=16".into());
    }

    Ok(SvtKtx2HeaderInfo {
        vk_format,
        pixel_width,
        pixel_height,
        level_count,
        tile_size,
        virtual_width,
        virtual_height,
        udim_cols,
        udim_rows,
        kvd,
        level_byte_lengths,
        level_byte_offsets,
        smallest_mip_first,
    })
}
