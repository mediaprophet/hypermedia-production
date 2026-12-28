// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Bounded pure-Rust decompression (Gzip, Brotli, Zstd), recursive leaf directory traversal,
//! and spec-compliant PMTiles v3 archive builder.

use std::collections::HashMap;
use std::io::{Read, Write};

use super::{
    Compression, PmTilesEntry, PmTilesHeader, TileType, decode_pmtiles_directory_checked,
    encode_pmtiles_directory, encode_pmtiles_header, find_pmtiles_entry, parse_pmtiles_header,
    zxy_to_tile_id,
};

/// Default hard cap (`64 MiB`) on decompressed directory, metadata, or tile payloads.
pub const DEFAULT_MAX_DECOMPRESSED_BYTES: usize = 64 * 1024 * 1024;
const HARD_UPPER_DECOMPRESSED_CAP: usize = 256 * 1024 * 1024;
const MAX_LEAF_DIRECTORY_DEPTH: usize = 8;

fn read_bounded<R: Read>(
    reader: R,
    max_output_bytes: usize,
    codec_label: &str,
) -> Result<Vec<u8>, String> {
    let cap = max_output_bytes.min(HARD_UPPER_DECOMPRESSED_CAP);
    let mut limited = reader.take((cap as u64).saturating_add(1));
    let mut out = Vec::new();
    limited
        .read_to_end(&mut out)
        .map_err(|e| format!("PMTiles {codec_label} decompression failed: {e}"))?;
    if out.len() > cap {
        return Err(format!(
            "PMTiles {codec_label} decompressed payload exceeds cap of {cap} bytes"
        ));
    }
    Ok(out)
}

/// Decompresses a PMTiles v3 internal directory, metadata block, or tile payload using pure-Rust
/// Gzip, Brotli, or Zstandard decoders with a strict `max_output_bytes` bomb cap.
pub fn decompress_pmtiles_payload(
    bytes: &[u8],
    compression: Compression,
    max_output_bytes: usize,
) -> Result<Vec<u8>, String> {
    let cap = max_output_bytes.min(HARD_UPPER_DECOMPRESSED_CAP);
    match compression {
        Compression::None => {
            if bytes.len() > cap {
                return Err(format!(
                    "PMTiles uncompressed payload ({} bytes) exceeds cap of {cap} bytes",
                    bytes.len()
                ));
            }
            Ok(bytes.to_vec())
        }
        Compression::Gzip => {
            if bytes.is_empty() {
                return Err("PMTiles gzip payload is empty".into());
            }
            let dec = flate2::read::GzDecoder::new(bytes);
            read_bounded(dec, cap, "gzip")
        }
        Compression::Brotli => {
            if bytes.is_empty() {
                return Err("PMTiles brotli payload is empty".into());
            }
            #[cfg(feature = "pmtiles-brotli")]
            {
                let dec = brotli_decompressor::Decompressor::new(bytes, 4096);
                read_bounded(dec, cap, "brotli")
            }
            #[cfg(not(feature = "pmtiles-brotli"))]
            {
                let _ = cap;
                Err("PMTiles brotli codec disabled (enable feature `pmtiles-brotli`)".into())
            }
        }
        Compression::Zstd => {
            if bytes.is_empty() {
                return Err("PMTiles zstd payload is empty".into());
            }
            #[cfg(feature = "pmtiles-zstd")]
            {
                let dec = ruzstd::StreamingDecoder::new(bytes)
                    .map_err(|e| format!("PMTiles zstd stream header error: {e:?}"))?;
                read_bounded(dec, cap, "zstd")
            }
            #[cfg(not(feature = "pmtiles-zstd"))]
            {
                let _ = cap;
                Err("PMTiles zstd codec disabled (enable feature `pmtiles-zstd`)".into())
            }
        }
        Compression::Unknown => Err("PMTiles compression codec is Unknown (0)".into()),
    }
}

/// Compresses bytes using pure-Rust Gzip (`flate2` `rust_backend`).
pub fn compress_pmtiles_gzip(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(bytes)
        .map_err(|e| format!("PMTiles gzip write failed: {e}"))?;
    enc.finish()
        .map_err(|e| format!("PMTiles gzip finish failed: {e}"))
}

fn slice_checked<'a>(archive: &'a [u8], offset: u64, len: u64, label: &str) -> Result<&'a [u8], String> {
    let start = usize::try_from(offset).map_err(|_| format!("PMTiles {label} offset overflow"))?;
    let count = usize::try_from(len).map_err(|_| format!("PMTiles {label} length overflow"))?;
    let end = start
        .checked_add(count)
        .ok_or_else(|| format!("PMTiles {label} range overflow"))?;
    archive
        .get(start..end)
        .ok_or_else(|| format!("PMTiles {label} range {start}..{end} out of archive bounds ({})", archive.len()))
}

/// Reads and decompresses the JSON metadata section of a PMTiles v3 archive.
pub fn read_pmtiles_metadata(
    archive: &[u8],
    max_output_bytes: usize,
) -> Result<Vec<u8>, String> {
    let header = parse_pmtiles_header(archive)
        .ok_or_else(|| "Invalid PMTiles v3 127-byte header".to_string())?;
    if header.metadata_len == 0 {
        return Ok(Vec::new());
    }
    let raw = slice_checked(
        archive,
        header.metadata_offset,
        header.metadata_len,
        "metadata",
    )?;
    decompress_pmtiles_payload(raw, header.internal_compression, max_output_bytes)
}

/// Looks up and decompresses a tile by Hilbert `tile_id`, traversing root and recursive leaf directories.
pub fn read_pmtiles_tile_by_id(
    archive: &[u8],
    tile_id: u64,
    max_output_bytes: usize,
) -> Result<Option<Vec<u8>>, String> {
    let header = parse_pmtiles_header(archive)
        .ok_or_else(|| "Invalid PMTiles v3 127-byte header".to_string())?;

    let mut dir_offset = header.root_dir_offset;
    let mut dir_len = header.root_dir_len;

    for _depth in 0..=MAX_LEAF_DIRECTORY_DEPTH {
        if dir_len == 0 {
            return Ok(None);
        }
        let raw_dir = slice_checked(archive, dir_offset, dir_len, "directory")?;
        let decompressed_dir =
            decompress_pmtiles_payload(raw_dir, header.internal_compression, max_output_bytes)?;
        let entries = decode_pmtiles_directory_checked(&decompressed_dir)?;
        let Some(matched) = find_pmtiles_entry(&entries, tile_id) else {
            return Ok(None);
        };

        if matched.run_length > 0 {
            let abs_off = header
                .tile_data_offset
                .checked_add(matched.offset)
                .ok_or_else(|| "PMTiles tile offset overflow".to_string())?;
            let raw_tile =
                slice_checked(archive, abs_off, u64::from(matched.length), "tile_data")?;
            let tile_bytes =
                decompress_pmtiles_payload(raw_tile, header.tile_compression, max_output_bytes)?;
            return Ok(Some(tile_bytes));
        }

        // Leaf directory traversal
        dir_offset = header
            .leaf_dirs_offset
            .checked_add(matched.offset)
            .ok_or_else(|| "PMTiles leaf directory offset overflow".to_string())?;
        dir_len = u64::from(matched.length);
    }

    Err("PMTiles leaf directory recursion depth exceeded".into())
}

/// Looks up and decompresses a `(z, x, y)` tile from a PMTiles v3 archive using the default `64 MiB` cap.
pub fn read_pmtiles_tile(
    archive: &[u8],
    z: u8,
    x: u32,
    y: u32,
) -> Result<Option<Vec<u8>>, String> {
    let tile_id = zxy_to_tile_id(z, x, y);
    read_pmtiles_tile_by_id(archive, tile_id, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Options for [`write_pmtiles_v3_archive`] and [`write_pmtiles_v3_zxy`].
#[derive(Clone, Debug)]
pub struct PmTilesWriteOptions {
    pub tile_type: TileType,
    pub internal_compression: Compression,
    pub tile_compression: Compression,
    pub min_zoom: u8,
    pub max_zoom: u8,
    /// `[min_lon, min_lat, max_lon, max_lat]` in degrees WGS84.
    pub bounds_wsen: [f64; 4],
    /// `(center_lon, center_lat, center_zoom)`.
    pub center_lon_lat_zoom: (f64, f64, u8),
    pub metadata_json: Vec<u8>,
    /// If `> 0` and total tile entries exceed `max_root_entries`, emits a root directory pointing to leaf directories.
    pub max_root_entries: usize,
}

impl Default for PmTilesWriteOptions {
    fn default() -> Self {
        Self {
            tile_type: TileType::Mvt,
            internal_compression: Compression::Gzip,
            tile_compression: Compression::Gzip,
            min_zoom: 0,
            max_zoom: 14,
            bounds_wsen: [-180.0, -85.05112878, 180.0, 85.05112878],
            center_lon_lat_zoom: (0.0, 0.0, 0),
            metadata_json: b"{}".to_vec(),
            max_root_entries: 0,
        }
    }
}

fn encode_with_compression(bytes: &[u8], compression: Compression) -> Result<Vec<u8>, String> {
    match compression {
        Compression::None => Ok(bytes.to_vec()),
        Compression::Gzip => compress_pmtiles_gzip(bytes),
        other => Err(format!(
            "PMTiles writer supports Compression::None or Compression::Gzip, got {other:?}"
        )),
    }
}

/// Builds a spec-compliant PMTiles v3 archive (`127 B` header + columnar SoA root/leaf directories + metadata + tile data).
pub fn write_pmtiles_v3_archive(
    tiles: &[(u64, Vec<u8>)],
    options: &PmTilesWriteOptions,
) -> Result<Vec<u8>, String> {
    if options.min_zoom > options.max_zoom {
        return Err("PMTiles min_zoom cannot exceed max_zoom".into());
    }

    let mut sorted: Vec<(u64, &[u8])> = tiles.iter().map(|(id, b)| (*id, b.as_slice())).collect();
    sorted.sort_by_key(|(id, _)| *id);
    for pair in sorted.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(format!("Duplicate PMTiles tile_id {}", pair[0].0));
        }
    }

    let mut tile_data = Vec::new();
    let mut content_dedup: HashMap<Vec<u8>, (u64, u32)> = HashMap::new();
    let mut entries: Vec<PmTilesEntry> = Vec::new();
    let mut unique_contents = 0u64;

    for (tile_id, raw_payload) in sorted {
        if raw_payload.is_empty() {
            return Err(format!("Tile {tile_id} has empty payload"));
        }
        let stored_payload = encode_with_compression(raw_payload, options.tile_compression)?;
        let (offset, length) = if let Some(&existing) = content_dedup.get(&stored_payload) {
            existing
        } else {
            let off = tile_data.len() as u64;
            let len = u32::try_from(stored_payload.len())
                .map_err(|_| "Tile payload exceeds u32".to_string())?;
            tile_data.extend_from_slice(&stored_payload);
            content_dedup.insert(stored_payload, (off, len));
            unique_contents += 1;
            (off, len)
        };

        if let Some(last) = entries.last_mut() {
            if last.offset == offset
                && last.length == length
                && last.tile_id + u64::from(last.run_length) == tile_id
            {
                last.run_length = last
                    .run_length
                    .checked_add(1)
                    .ok_or_else(|| "PMTiles run_length overflow".to_string())?;
                continue;
            }
        }
        entries.push(PmTilesEntry {
            tile_id,
            offset,
            length,
            run_length: 1,
        });
    }

    let (root_dir_bytes, leaf_dirs_bytes) =
        if options.max_root_entries > 0 && entries.len() > options.max_root_entries {
            let leaf_chunk_size = entries.len().div_ceil(options.max_root_entries).max(1);
            let mut leaf_blob = Vec::new();
            let mut root_entries = Vec::new();
            for chunk in entries.chunks(leaf_chunk_size) {
                let raw_leaf = encode_pmtiles_directory(chunk)?;
                let comp_leaf = encode_with_compression(&raw_leaf, options.internal_compression)?;
                let leaf_off = leaf_blob.len() as u64;
                let leaf_len = u32::try_from(comp_leaf.len())
                    .map_err(|_| "Leaf directory exceeds u32".to_string())?;
                leaf_blob.extend_from_slice(&comp_leaf);
                root_entries.push(PmTilesEntry {
                    tile_id: chunk[0].tile_id,
                    offset: leaf_off,
                    length: leaf_len,
                    run_length: 0,
                });
            }
            let raw_root = encode_pmtiles_directory(&root_entries)?;
            let comp_root = encode_with_compression(&raw_root, options.internal_compression)?;
            (comp_root, leaf_blob)
        } else {
            let raw_root = encode_pmtiles_directory(&entries)?;
            let comp_root = encode_with_compression(&raw_root, options.internal_compression)?;
            (comp_root, Vec::new())
        };

    let metadata_bytes = if options.metadata_json.is_empty() {
        encode_with_compression(b"{}", options.internal_compression)?
    } else {
        encode_with_compression(&options.metadata_json, options.internal_compression)?
    };

    let root_dir_offset = 127u64;
    let root_dir_len = root_dir_bytes.len() as u64;
    let metadata_offset = root_dir_offset + root_dir_len;
    let metadata_len = metadata_bytes.len() as u64;
    let leaf_dirs_offset = metadata_offset + metadata_len;
    let leaf_dirs_len = leaf_dirs_bytes.len() as u64;
    let tile_data_offset = leaf_dirs_offset + leaf_dirs_len;
    let tile_data_len = tile_data.len() as u64;

    let header = PmTilesHeader {
        root_dir_offset,
        root_dir_len,
        metadata_offset,
        metadata_len,
        leaf_dirs_offset,
        leaf_dirs_len,
        tile_data_offset,
        tile_data_len,
        addressed_tiles_count: tiles.len() as u64,
        tile_entries_count: entries.len() as u64,
        tile_contents_count: unique_contents,
        clustered: true,
        internal_compression: options.internal_compression,
        tile_compression: options.tile_compression,
        tile_type: options.tile_type,
        min_zoom: options.min_zoom,
        max_zoom: options.max_zoom,
        min_lon: options.bounds_wsen[0],
        min_lat: options.bounds_wsen[1],
        max_lon: options.bounds_wsen[2],
        max_lat: options.bounds_wsen[3],
        center_zoom: options.center_lon_lat_zoom.2,
        center_lon: options.center_lon_lat_zoom.0,
        center_lat: options.center_lon_lat_zoom.1,
    };

    let header_bytes = encode_pmtiles_header(&header);
    let total_len = usize::try_from(tile_data_offset + tile_data_len)
        .map_err(|_| "PMTiles archive size overflow".to_string())?;
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(&header_bytes);
    out.extend_from_slice(&root_dir_bytes);
    out.extend_from_slice(&metadata_bytes);
    out.extend_from_slice(&leaf_dirs_bytes);
    out.extend_from_slice(&tile_data);
    Ok(out)
}

/// Convenience builder accepting `(z, x, y, payload_bytes)` tuples and sorting by Hilbert `tile_id`.
pub fn write_pmtiles_v3_zxy(
    tiles: &[(u8, u32, u32, Vec<u8>)],
    options: &PmTilesWriteOptions,
) -> Result<Vec<u8>, String> {
    let converted: Vec<(u64, Vec<u8>)> = tiles
        .iter()
        .map(|(z, x, y, data)| (zxy_to_tile_id(*z, *x, *y), data.clone()))
        .collect();
    write_pmtiles_v3_archive(&converted, options)
}
