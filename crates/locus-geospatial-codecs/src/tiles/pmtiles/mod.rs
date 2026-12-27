// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! PMTiles v3 cloud-native archive header, columnar SoA directory codec, Hilbert tile ID
//! addressing, bounded decompression (Gzip, Brotli, Zstd), and archive reader/writer.

mod archive;
#[cfg(test)]
mod tests;

pub use archive::{
    DEFAULT_MAX_DECOMPRESSED_BYTES, PmTilesWriteOptions, compress_pmtiles_gzip,
    decompress_pmtiles_payload, read_pmtiles_metadata, read_pmtiles_tile,
    read_pmtiles_tile_by_id, write_pmtiles_v3_archive, write_pmtiles_v3_zxy,
};

use serde::{Deserialize, Serialize};

/// Maximum entries permitted in a single decoded PMTiles v3 directory block.
pub const MAX_PMTILES_DIR_ENTRIES: usize = 1_000_000;

/// PMTiles v3 compression types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Compression {
    Unknown = 0,
    None = 1,
    Gzip = 2,
    Brotli = 3,
    Zstd = 4,
}

impl Compression {
    pub fn from_u8(b: u8) -> Self {
        match b {
            1 => Self::None,
            2 => Self::Gzip,
            3 => Self::Brotli,
            4 => Self::Zstd,
            _ => Self::Unknown,
        }
    }

    pub const fn to_u8(self) -> u8 {
        self as u8
    }
}

/// PMTiles v3 tile payload types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileType {
    Unknown = 0,
    Mvt = 1,
    Png = 2,
    Jpeg = 3,
    Webp = 4,
    Avif = 5,
}

impl TileType {
    pub fn from_u8(b: u8) -> Self {
        match b {
            1 => Self::Mvt,
            2 => Self::Png,
            3 => Self::Jpeg,
            4 => Self::Webp,
            5 => Self::Avif,
            _ => Self::Unknown,
        }
    }

    pub const fn to_u8(self) -> u8 {
        self as u8
    }
}

/// PMTiles v3 127-byte archive header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PmTilesHeader {
    pub root_dir_offset: u64,
    pub root_dir_len: u64,
    pub metadata_offset: u64,
    pub metadata_len: u64,
    pub leaf_dirs_offset: u64,
    pub leaf_dirs_len: u64,
    pub tile_data_offset: u64,
    pub tile_data_len: u64,
    pub addressed_tiles_count: u64,
    pub tile_entries_count: u64,
    pub tile_contents_count: u64,
    pub clustered: bool,
    pub internal_compression: Compression,
    pub tile_compression: Compression,
    pub tile_type: TileType,
    pub min_zoom: u8,
    pub max_zoom: u8,
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
    pub center_zoom: u8,
    pub center_lon: f64,
    pub center_lat: f64,
}

impl Default for PmTilesHeader {
    fn default() -> Self {
        Self {
            root_dir_offset: 127,
            root_dir_len: 0,
            metadata_offset: 127,
            metadata_len: 0,
            leaf_dirs_offset: 127,
            leaf_dirs_len: 0,
            tile_data_offset: 127,
            tile_data_len: 0,
            addressed_tiles_count: 0,
            tile_entries_count: 0,
            tile_contents_count: 0,
            clustered: true,
            internal_compression: Compression::Gzip,
            tile_compression: Compression::Gzip,
            tile_type: TileType::Mvt,
            min_zoom: 0,
            max_zoom: 14,
            min_lon: -180.0,
            min_lat: -85.05112878,
            max_lon: 180.0,
            max_lat: 85.05112878,
            center_zoom: 0,
            center_lon: 0.0,
            center_lat: 0.0,
        }
    }
}

/// Parses a PMTiles v3 header from a `>= 127`-byte slice.
pub fn parse_pmtiles_header(bytes: &[u8]) -> Option<PmTilesHeader> {
    if bytes.len() < 127 || &bytes[0..7] != b"PMTiles" || bytes[7] != 3 {
        return None;
    }

    let read_u64 = |idx: usize| -> Option<u64> {
        let b: [u8; 8] = bytes.get(idx..idx + 8)?.try_into().ok()?;
        Some(u64::from_le_bytes(b))
    };
    let read_i32 = |idx: usize| -> Option<i32> {
        let b: [u8; 4] = bytes.get(idx..idx + 4)?.try_into().ok()?;
        Some(i32::from_le_bytes(b))
    };

    Some(PmTilesHeader {
        root_dir_offset: read_u64(8)?,
        root_dir_len: read_u64(16)?,
        metadata_offset: read_u64(24)?,
        metadata_len: read_u64(32)?,
        leaf_dirs_offset: read_u64(40)?,
        leaf_dirs_len: read_u64(48)?,
        tile_data_offset: read_u64(56)?,
        tile_data_len: read_u64(64)?,
        addressed_tiles_count: read_u64(72)?,
        tile_entries_count: read_u64(80)?,
        tile_contents_count: read_u64(88)?,
        clustered: bytes[96] == 1,
        internal_compression: Compression::from_u8(bytes[97]),
        tile_compression: Compression::from_u8(bytes[98]),
        tile_type: TileType::from_u8(bytes[99]),
        min_zoom: bytes[100],
        max_zoom: bytes[101],
        min_lon: (read_i32(102)? as f64) / 1e7,
        min_lat: (read_i32(106)? as f64) / 1e7,
        max_lon: (read_i32(110)? as f64) / 1e7,
        max_lat: (read_i32(114)? as f64) / 1e7,
        center_zoom: bytes[118],
        center_lon: (read_i32(119)? as f64) / 1e7,
        center_lat: (read_i32(123)? as f64) / 1e7,
    })
}

#[inline]
fn deg_to_e7(deg: f64) -> i32 {
    if !deg.is_finite() {
        return 0;
    }
    (deg.clamp(-180.0, 180.0) * 1e7).round() as i32
}

/// Encodes a [`PmTilesHeader`] into its exact 127-byte PMTiles v3 binary representation.
pub fn encode_pmtiles_header(header: &PmTilesHeader) -> [u8; 127] {
    let mut out = [0u8; 127];
    out[0..7].copy_from_slice(b"PMTiles");
    out[7] = 3;
    out[8..16].copy_from_slice(&header.root_dir_offset.to_le_bytes());
    out[16..24].copy_from_slice(&header.root_dir_len.to_le_bytes());
    out[24..32].copy_from_slice(&header.metadata_offset.to_le_bytes());
    out[32..40].copy_from_slice(&header.metadata_len.to_le_bytes());
    out[40..48].copy_from_slice(&header.leaf_dirs_offset.to_le_bytes());
    out[48..56].copy_from_slice(&header.leaf_dirs_len.to_le_bytes());
    out[56..64].copy_from_slice(&header.tile_data_offset.to_le_bytes());
    out[64..72].copy_from_slice(&header.tile_data_len.to_le_bytes());
    out[72..80].copy_from_slice(&header.addressed_tiles_count.to_le_bytes());
    out[80..88].copy_from_slice(&header.tile_entries_count.to_le_bytes());
    out[88..96].copy_from_slice(&header.tile_contents_count.to_le_bytes());
    out[96] = u8::from(header.clustered);
    out[97] = header.internal_compression.to_u8();
    out[98] = header.tile_compression.to_u8();
    out[99] = header.tile_type.to_u8();
    out[100] = header.min_zoom;
    out[101] = header.max_zoom;
    out[102..106].copy_from_slice(&deg_to_e7(header.min_lon).to_le_bytes());
    out[106..110].copy_from_slice(&deg_to_e7(header.min_lat).to_le_bytes());
    out[110..114].copy_from_slice(&deg_to_e7(header.max_lon).to_le_bytes());
    out[114..118].copy_from_slice(&deg_to_e7(header.max_lat).to_le_bytes());
    out[118] = header.center_zoom;
    out[119..123].copy_from_slice(&deg_to_e7(header.center_lon).to_le_bytes());
    out[123..127].copy_from_slice(&deg_to_e7(header.center_lat).to_le_bytes());
    out
}

/// A PMTiles v3 directory entry mapping a Hilbert tile ID to a byte range.
///
/// When `run_length == 0`, the entry points to a sub-directory relative to `leaf_dirs_offset`.
/// When `run_length >= 1`, the entry addresses tiles `[tile_id .. tile_id + run_length)` relative to `tile_data_offset`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmTilesEntry {
    pub tile_id: u64,
    pub offset: u64,
    pub length: u32,
    pub run_length: u32,
}

pub(crate) fn read_varint(bytes: &[u8], offset: &mut usize) -> Option<u64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *offset < bytes.len() {
        let byte = bytes[*offset];
        *offset += 1;
        if shift == 63 && byte > 1 {
            return None;
        }
        result |= ((byte & 0x7f) as u64) << shift;
        if (byte & 0x80) == 0 {
            return Some(result);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
    None
}

pub(crate) fn write_varint(mut val: u64, out: &mut Vec<u8>) {
    while val >= 0x80 {
        out.push(((val as u8) & 0x7f) | 0x80);
        val >>= 7;
    }
    out.push(val as u8);
}

/// Decodes an uncompressed PMTiles v3 columnar Structure-of-Arrays (SoA) directory fail-closed.
///
/// Columnar wire layout per PMTiles v3 specification §3.3:
/// `num_entries`, `N` delta-varint `tile_id`s, `N` `run_length` varints,
/// `N` `length` varints, and `N` `offset` varints (`0` => contiguous run `prev.offset + prev.length`,
/// `>= 1` => explicit `raw - 1`).
pub fn decode_pmtiles_directory_checked(bytes: &[u8]) -> Result<Vec<PmTilesEntry>, String> {
    if bytes.is_empty() {
        return Err("PMTiles v3 directory buffer is empty".into());
    }
    let mut pos = 0usize;
    let n_u64 = read_varint(bytes, &mut pos)
        .ok_or_else(|| "Truncated num_entries varint in PMTiles v3 directory".to_string())?;
    let n = usize::try_from(n_u64)
        .ok()
        .filter(|&count| count <= MAX_PMTILES_DIR_ENTRIES)
        .ok_or_else(|| format!("PMTiles v3 directory num_entries {n_u64} exceeds limit"))?;
    if n == 0 {
        return Ok(Vec::new());
    }

    let mut entries = vec![
        PmTilesEntry {
            tile_id: 0,
            offset: 0,
            length: 0,
            run_length: 0,
        };
        n
    ];

    let mut last_id = 0u64;
    for (i, entry) in entries.iter_mut().enumerate() {
        let delta = read_varint(bytes, &mut pos)
            .ok_or_else(|| format!("Truncated tile_id delta at entry {i}"))?;
        if i > 0 && delta == 0 {
            return Err(format!("Non-increasing PMTiles v3 tile_id delta 0 at entry {i}"));
        }
        last_id = last_id
            .checked_add(delta)
            .ok_or_else(|| format!("PMTiles v3 tile_id overflow at entry {i}"))?;
        entry.tile_id = last_id;
    }

    for (i, entry) in entries.iter_mut().enumerate() {
        let rl = read_varint(bytes, &mut pos)
            .ok_or_else(|| format!("Truncated run_length at entry {i}"))?;
        entry.run_length =
            u32::try_from(rl).map_err(|_| format!("run_length overflow at entry {i}"))?;
    }

    for (i, entry) in entries.iter_mut().enumerate() {
        let len = read_varint(bytes, &mut pos)
            .ok_or_else(|| format!("Truncated length at entry {i}"))?;
        if len == 0 {
            return Err(format!("PMTiles v3 entry {i} has invalid zero length"));
        }
        entry.length = u32::try_from(len).map_err(|_| format!("length overflow at entry {i}"))?;
    }

    for i in 0..n {
        let raw_off = read_varint(bytes, &mut pos)
            .ok_or_else(|| format!("Truncated offset varint at entry {i}"))?;
        entries[i].offset = if raw_off == 0 {
            if i == 0 {
                return Err("PMTiles v3 entry 0 cannot use contiguous raw offset 0".into());
            }
            entries[i - 1]
                .offset
                .checked_add(u64::from(entries[i - 1].length))
                .ok_or_else(|| format!("PMTiles v3 contiguous offset overflow at entry {i}"))?
        } else {
            raw_off - 1
        };
    }

    Ok(entries)
}

/// Decodes an uncompressed PMTiles v3 columnar SoA directory into entries (returning empty `Vec` on malformed bytes).
pub fn decode_pmtiles_directory(bytes: &[u8]) -> Vec<PmTilesEntry> {
    decode_pmtiles_directory_checked(bytes).unwrap_or_default()
}

/// Encodes sorted [`PmTilesEntry`] records into an uncompressed PMTiles v3 columnar SoA directory.
pub fn encode_pmtiles_directory(entries: &[PmTilesEntry]) -> Result<Vec<u8>, String> {
    if entries.len() > MAX_PMTILES_DIR_ENTRIES {
        return Err("PMTiles v3 directory entry count exceeds limit".into());
    }
    let mut out = Vec::with_capacity(entries.len() * 8 + 8);
    write_varint(entries.len() as u64, &mut out);
    if entries.is_empty() {
        return Ok(out);
    }

    let mut prev_id = 0u64;
    for (i, entry) in entries.iter().enumerate() {
        if entry.length == 0 {
            return Err(format!("PMTiles v3 entry {i} cannot encode zero byte length"));
        }
        if i > 0 && entry.tile_id <= prev_id {
            return Err(format!(
                "PMTiles v3 entries must be strictly ascending by tile_id (index {i}: {} <= {})",
                entry.tile_id, prev_id
            ));
        }
        write_varint(entry.tile_id - prev_id, &mut out);
        prev_id = entry.tile_id;
    }

    for entry in entries {
        write_varint(u64::from(entry.run_length), &mut out);
    }

    for entry in entries {
        write_varint(u64::from(entry.length), &mut out);
    }

    for (i, entry) in entries.iter().enumerate() {
        if i > 0 {
            let contiguous = entries[i - 1]
                .offset
                .checked_add(u64::from(entries[i - 1].length));
            if contiguous == Some(entry.offset) {
                write_varint(0, &mut out);
                continue;
            }
        }
        let encoded_off = entry
            .offset
            .checked_add(1)
            .ok_or_else(|| "PMTiles v3 offset overflow".to_string())?;
        write_varint(encoded_off, &mut out);
    }

    Ok(out)
}

/// Binary search lookup of `tile_id` in a sorted PMTiles v3 directory slice.
///
/// Returns either the matching tile entry (`run_length > 0` covering `tile_id`) or the containing
/// leaf directory pointer (`run_length == 0` with greatest `entry.tile_id <= tile_id`).
pub fn find_pmtiles_entry(entries: &[PmTilesEntry], tile_id: u64) -> Option<PmTilesEntry> {
    let idx = entries.partition_point(|e| e.tile_id <= tile_id);
    if idx == 0 {
        return None;
    }
    let candidate = entries[idx - 1];
    if candidate.run_length == 0 {
        Some(candidate)
    } else if tile_id < candidate.tile_id.saturating_add(u64::from(candidate.run_length)) {
        Some(candidate)
    } else {
        None
    }
}

/// Converts `(zoom, x, y)` tile coordinates to PMTiles v3 Hilbert pyramid tile ID.
pub fn zxy_to_tile_id(z: u8, x: u32, y: u32) -> u64 {
    if z == 0 {
        return 0;
    }
    let z_clamped = z.min(26);
    let mut acc = 0u64;
    for i in 0..z_clamped {
        acc += 1u64 << (2 * u32::from(i));
    }
    let n = 1u64 << u32::from(z_clamped);
    acc + hilbert_xy2d(n, u64::from(x), u64::from(y))
}

/// Converts a PMTiles v3 Hilbert pyramid `tile_id` back into `(zoom, x, y)` coordinates.
pub fn tile_id_to_zxy(tile_id: u64) -> Option<(u8, u32, u32)> {
    let mut acc = 0u64;
    for z in 0u8..=26 {
        let num_tiles = 1u64 << (2 * u32::from(z));
        if tile_id < acc + num_tiles {
            let d = tile_id - acc;
            let n = 1u64 << u32::from(z);
            let (x, y) = hilbert_d2xy(n, d);
            return Some((z, x as u32, y as u32));
        }
        acc += num_tiles;
    }
    None
}

fn hilbert_xy2d(n: u64, mut x: u64, mut y: u64) -> u64 {
    let mask = n.saturating_sub(1);
    x &= mask;
    y &= mask;
    let mut d = 0u64;
    let mut s = n / 2;
    while s > 0 {
        let rx = u64::from((x & s) > 0);
        let ry = u64::from((y & s) > 0);
        d += s * s * ((3 * rx) ^ ry);
        rot(n, &mut x, &mut y, rx, ry);
        s /= 2;
    }
    d
}

fn hilbert_d2xy(n: u64, d: u64) -> (u64, u64) {
    let mut x = 0u64;
    let mut y = 0u64;
    let mut t = d;
    let mut s = 1u64;
    while s < n {
        let rx = 1 & (t / 2);
        let ry = 1 & (t ^ rx);
        rot(s, &mut x, &mut y, rx, ry);
        x += s * rx;
        y += s * ry;
        t /= 4;
        s *= 2;
    }
    (x, y)
}

fn rot(n: u64, x: &mut u64, y: &mut u64, rx: u64, ry: u64) {
    if ry == 0 {
        if rx == 1 {
            *x = n.saturating_sub(1).saturating_sub(*x);
            *y = n.saturating_sub(1).saturating_sub(*y);
        }
        std::mem::swap(x, y);
    }
}
