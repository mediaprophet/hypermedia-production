// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Spec-compliant LAZ (LASzip 1.2 & 1.4) VLR parser, validator, compressor, and decompressor.
//!
//! Delegates all LASzip chunk-table integer coding and item compression (`POINT10`, `GPSTIME11`,
//! `RGB12`, `POINT14`, `RGB14`, `RGBNIR14`, `WavePacket*`, and `Byte*` extra bytes) to pure-Rust
//! [`laz`] while enforcing fail-closed bounds, chunk-table, and item-size validation.

#[cfg(feature = "lidar-laz")]
use std::io::{Cursor, Seek, SeekFrom, Write};

#[cfg(feature = "lidar-laz")]
use laz::laszip::ChunkTable;
#[cfg(feature = "lidar-laz")]
use laz::{LasZipCompressor, LasZipDecompressor, LazVlr, LazVlrBuilder};

#[cfg(feature = "lidar-laz")]
use super::decode_single_las_record;
use super::{LasHeader, LasPoint, parse_las_vlrs};
#[cfg(feature = "lidar-laz")]
use super::min_record_len_for_format;

/// Standard LASzip VLR user ID.
pub const LASZIP_USER_ID: &str = "laszip encoded";
/// Standard LASzip VLR record ID.
pub const LASZIP_RECORD_ID: u16 = 22204;

#[cfg(feature = "lidar-laz")]
const MAX_LAZ_CHUNKS: usize = 1_000_000;
#[cfg(feature = "lidar-laz")]
const COMPRESSOR_POINTWISE: u16 = 1;
#[cfg(feature = "lidar-laz")]
const COMPRESSOR_POINTWISE_CHUNKED: u16 = 2;
#[cfg(feature = "lidar-laz")]
const COMPRESSOR_LAYERED_CHUNKED: u16 = 3;

/// Parsed LASzip VLR descriptor (`record_id = 22204`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaszipVlr {
    pub compressor: u16,
    pub coder: u16,
    pub version_major: u8,
    pub version_minor: u8,
    pub version_revision: u16,
    pub options: u32,
    pub chunk_size: u32,
    pub items: Vec<(u16, u16, u16)>,
}

/// Parses the `laszip encoded` (`record_id = 22204`) VLR metadata header and returns its raw payload slice.
fn parse_laszip_vlr_meta<'a>(
    bytes: &'a [u8],
    header: &LasHeader,
) -> Result<(LaszipVlr, Vec<u8>), String> {
    let vlrs = parse_las_vlrs(bytes, header)?;
    let vlr = vlrs
        .into_iter()
        .find(|v| v.user_id.eq_ignore_ascii_case(LASZIP_USER_ID) && v.record_id == LASZIP_RECORD_ID)
        .ok_or_else(|| "LAZ file missing required 'laszip encoded' VLR (record_id 22204)".to_string())?;
    let d = &vlr.data;
    if d.len() < 34 {
        return Err(format!("LASzip VLR truncated: {} < 34 bytes", d.len()));
    }
    let compressor = u16::from_le_bytes([d[0], d[1]]);
    let coder = u16::from_le_bytes([d[2], d[3]]);
    let version_major = d[4];
    let version_minor = d[5];
    let version_revision = u16::from_le_bytes([d[6], d[7]]);
    let options = u32::from_le_bytes([d[8], d[9], d[10], d[11]]);
    let chunk_size = u32::from_le_bytes([d[12], d[13], d[14], d[15]]);
    let num_items = u16::from_le_bytes([d[32], d[33]]) as usize;
    let table_end = num_items
        .checked_mul(6)
        .and_then(|n| n.checked_add(34))
        .ok_or_else(|| "LASzip VLR item descriptor length overflow".to_string())?;
    if table_end > d.len() {
        return Err("LASzip VLR item descriptor table truncated".into());
    }
    let mut items = Vec::with_capacity(num_items);
    for i in 0..num_items {
        let off = 34 + i * 6;
        items.push((
            u16::from_le_bytes([d[off], d[off + 1]]),
            u16::from_le_bytes([d[off + 2], d[off + 3]]),
            u16::from_le_bytes([d[off + 4], d[off + 5]]),
        ));
    }
    Ok((
        LaszipVlr {
            compressor,
            coder,
            version_major,
            version_minor,
            version_revision,
            options,
            chunk_size,
            items,
        },
        vlr.data,
    ))
}

/// Parses and validates the `laszip encoded` (`record_id = 22204`) VLR payload via [`laz::LazVlr`].
#[cfg(feature = "lidar-laz")]
pub(crate) fn parse_laszip_vlr_checked(
    bytes: &[u8],
    header: &LasHeader,
) -> Result<(LaszipVlr, LazVlr), String> {
    let (meta, raw) = parse_laszip_vlr_meta(bytes, header)?;
    let laz_vlr = LazVlr::from_buffer(&raw)
        .map_err(|e| format!("Invalid LASzip VLR payload (laz): {e}"))?;
    Ok((meta, laz_vlr))
}

/// Parses the `laszip encoded` (`record_id = 22204`) VLR payload from a LAZ file.
pub fn parse_laszip_vlr(bytes: &[u8], header: &LasHeader) -> Result<LaszipVlr, String> {
    #[cfg(feature = "lidar-laz")]
    {
        parse_laszip_vlr_checked(bytes, header).map(|(meta, _)| meta)
    }
    #[cfg(not(feature = "lidar-laz"))]
    {
        parse_laszip_vlr_meta(bytes, header).map(|(meta, _)| meta)
    }
}

/// Builds a spec-compliant [`laz::LazVlr`] and serialized record payload for `base_fmt` (`0..=3` or `6..=10`).
#[cfg(feature = "lidar-laz")]
pub(crate) fn build_laszip_vlr_for_format(
    base_fmt: u8,
    rec_len: u16,
    chunk_size: u32,
) -> Result<(LazVlr, Vec<u8>), String> {
    if chunk_size == 0 {
        return Err("LAZ chunk_size must be >= 1".into());
    }
    let min_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAZ base point format {base_fmt}"))?;
    let extra_bytes = usize::from(rec_len)
        .checked_sub(min_len)
        .ok_or_else(|| format!("LAZ point_record_len {rec_len} < minimum {min_len}"))?;
    let extra_u16 = u16::try_from(extra_bytes)
        .map_err(|_| "LAZ extra byte count exceeds u16::MAX".to_string())?;
    let laz_vlr = LazVlrBuilder::default()
        .with_point_format(base_fmt, extra_u16)
        .map_err(|e| format!("Unsupported LASzip point format {base_fmt}: {e}"))?
        .with_fixed_chunk_size(chunk_size)
        .build();
    let mut payload = Vec::with_capacity(34 + laz_vlr.items().len() * 6);
    laz_vlr
        .write_to(&mut payload)
        .map_err(|e| format!("Failed to serialize LASzip VLR: {e}"))?;
    Ok((laz_vlr, payload))
}

/// Compresses raw fixed-size LAS point records into `dst` positioned at `offset_to_points`.
///
/// The chunk-table offset written at the start of point data is absolute from byte `0` of `dst`,
/// matching the LASzip specification and `laz::LasZipDecompressor`.
#[cfg(feature = "lidar-laz")]
pub(crate) fn compress_laz_stream<W: Write + Seek + Send + Sync>(
    dst: &mut W,
    raw_points: &[u8],
    laz_vlr: LazVlr,
) -> Result<(), String> {
    let rec_len = usize::try_from(laz_vlr.items_size())
        .map_err(|_| "LASzip item size exceeds platform usize".to_string())?;
    if rec_len == 0 || raw_points.len() % rec_len != 0 {
        return Err(format!(
            "Raw point buffer length {} is not a multiple of LASzip record size {rec_len}",
            raw_points.len()
        ));
    }
    let mut compressor = LasZipCompressor::new(dst, laz_vlr)
        .map_err(|e| format!("Failed to initialize LASzip compressor: {e}"))?;
    compressor
        .compress_many(raw_points)
        .map_err(|e| format!("LASzip compression failed: {e}"))?;
    compressor
        .done()
        .map_err(|e| format!("LASzip finalization failed: {e}"))?;
    Ok(())
}

/// Resolves and strictly validates the LASzip chunk table before streaming decompression.
///
/// `laz::LasZipDecompressor::new` ignores chunk-table read errors for fixed-size pointwise and
/// layered streams (for non-seekable readers), so validating the offset pointer, version, chunk
/// count, and arithmetic-coded byte sums explicitly guarantees fail-closed behavior.
#[cfg(feature = "lidar-laz")]
fn validate_chunk_table(
    bytes: &[u8],
    pts_start: usize,
    total_points: usize,
    laz_vlr: &LazVlr,
) -> Result<(), String> {
    let data_start = pts_start
        .checked_add(ChunkTable::OFFSET_SIZE)
        .ok_or_else(|| "LAZ chunk table pointer overflow".to_string())?;
    let ptr_bytes: [u8; 8] = bytes
        .get(pts_start..data_start)
        .ok_or_else(|| "LAZ point data truncated before 8-byte chunk table offset".to_string())?
        .try_into()
        .map_err(|_| "LAZ chunk table pointer slice error".to_string())?;
    let raw_ptr = i64::from_le_bytes(ptr_bytes);

    let table_offset_i64 = if raw_ptr > pts_start as i64 {
        raw_ptr
    } else if raw_ptr == -1 {
        if bytes.len() < data_start + 8 {
            return Err("LAZ stream missing trailing chunk table offset".into());
        }
        let tail: [u8; 8] = bytes[bytes.len() - 8..]
            .try_into()
            .map_err(|_| "LAZ trailing offset slice error".to_string())?;
        i64::from_le_bytes(tail)
    } else {
        return Err(format!("Invalid LAZ chunk table offset pointer {raw_ptr}"));
    };

    let table_offset = usize::try_from(table_offset_i64)
        .map_err(|_| "LAZ chunk table offset out of range".to_string())?;
    let table_hdr_end = table_offset
        .checked_add(8)
        .ok_or_else(|| "LAZ chunk table header overflow".to_string())?;
    if table_offset < data_start || table_hdr_end > bytes.len() {
        return Err(format!(
            "LAZ chunk table offset {table_offset} out of valid bounds [{data_start}..={}]",
            bytes.len().saturating_sub(8)
        ));
    }

    let table_version = u32::from_le_bytes(
        bytes[table_offset..table_offset + 4]
            .try_into()
            .map_err(|_| "LAZ chunk table version slice error")?,
    );
    if table_version != 0 {
        return Err(format!("Unsupported LAZ chunk table version {table_version}"));
    }
    let num_chunks = u32::from_le_bytes(
        bytes[table_offset + 4..table_offset + 8]
            .try_into()
            .map_err(|_| "LAZ chunk count slice error")?,
    ) as usize;
    if num_chunks > MAX_LAZ_CHUNKS {
        return Err(format!("LAZ chunk count {num_chunks} exceeds limit {MAX_LAZ_CHUNKS}"));
    }

    let variable_chunks = laz_vlr.uses_variable_size_chunks();
    if !variable_chunks {
        let cs = laz_vlr.chunk_size() as usize;
        if cs == 0 {
            return Err("LASzip VLR fixed chunk_size cannot be 0".into());
        }
        let expected_chunks = if total_points == 0 {
            0
        } else {
            total_points.div_ceil(cs)
        };
        if num_chunks != expected_chunks {
            return Err(format!(
                "LAZ chunk count mismatch: table declares {num_chunks}, expected {expected_chunks}"
            ));
        }
    }

    let mut table_cursor = Cursor::new(&bytes[table_offset..]);
    let table = ChunkTable::read(&mut table_cursor, variable_chunks)
        .map_err(|e| format!("Corrupt LASzip chunk table: {e}"))?;
    if table.len() != num_chunks {
        return Err(format!(
            "LAZ parsed chunk table length {} != declared {num_chunks}",
            table.len()
        ));
    }

    let mut sum_bytes: u64 = 0;
    let mut sum_points: u64 = 0;
    for entry in &table {
        sum_bytes = sum_bytes
            .checked_add(entry.byte_count)
            .ok_or_else(|| "LAZ chunk byte count sum overflow".to_string())?;
        if variable_chunks {
            sum_points = sum_points
                .checked_add(entry.point_count)
                .ok_or_else(|| "LAZ variable chunk point count overflow".to_string())?;
        }
    }
    let expected_stream_end = (data_start as u64)
        .checked_add(sum_bytes)
        .ok_or_else(|| "LAZ chunk stream end overflow".to_string())?;
    if expected_stream_end != table_offset as u64 {
        return Err(format!(
            "LAZ compressed stream length mismatch: chunks end at {expected_stream_end}, table at {table_offset}"
        ));
    }
    if variable_chunks && sum_points < total_points as u64 {
        return Err(format!(
            "LAZ variable chunk table covers only {sum_points} points, header declares {total_points}"
        ));
    }

    Ok(())
}

/// Decodes a LAZ 1.2/1.4 compressed file using pure-Rust [`laz`] with fail-closed validation.
#[cfg(feature = "lidar-laz")]
pub fn decode_laz_points_checked(
    bytes: &[u8],
    header: &LasHeader,
    max_points: usize,
) -> Result<Vec<LasPoint>, String> {
    if !header.is_laz_compressed {
        return Err("Header does not have LAZ compression bit (0x80) set".into());
    }
    let base_fmt = header.base_point_format();
    let min_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAZ base point format {base_fmt}"))?;
    let rec_len = usize::from(header.point_record_len);
    if rec_len < min_len {
        return Err(format!("LAZ point_record_len {rec_len} < minimum {min_len}"));
    }
    let total_points = usize::try_from(header.point_count)
        .map_err(|_| "LAZ point_count exceeds usize".to_string())?;
    if total_points > max_points {
        return Err(format!(
            "LAZ point_count {total_points} exceeds max_points cap {max_points}"
        ));
    }

    let (meta, laz_vlr) = parse_laszip_vlr_checked(bytes, header)?;
    if meta.coder != 0 {
        return Err(format!("Unsupported LASzip coder ID {}", meta.coder));
    }
    if !matches!(
        meta.compressor,
        COMPRESSOR_POINTWISE | COMPRESSOR_POINTWISE_CHUNKED | COMPRESSOR_LAYERED_CHUNKED
    ) {
        return Err(format!("Unsupported LASzip compressor type {}", meta.compressor));
    }
    if laz_vlr.items_size() as usize != rec_len {
        return Err(format!(
            "LASzip VLR item size ({}) != LAS header point_record_len ({rec_len})",
            laz_vlr.items_size()
        ));
    }
    let _ = total_points
        .checked_mul(rec_len)
        .ok_or_else(|| "LAZ decoded byte length overflow".to_string())?;

    let pts_start = header.offset_to_points as usize;
    if pts_start > bytes.len() {
        return Err("LAZ offset_to_points exceeds file length".into());
    }

    if matches!(
        meta.compressor,
        COMPRESSOR_POINTWISE_CHUNKED | COMPRESSOR_LAYERED_CHUNKED
    ) {
        validate_chunk_table(bytes, pts_start, total_points, &laz_vlr)?;
    }

    if total_points == 0 {
        return Ok(Vec::new());
    }

    let mut cur = Cursor::new(bytes);
    cur.seek(SeekFrom::Start(pts_start as u64))
        .map_err(|e| format!("Failed to seek to LAZ point stream: {e}"))?;
    let mut decompressor = LasZipDecompressor::new(cur, laz_vlr)
        .map_err(|e| format!("Failed to initialize LASzip decompressor: {e}"))?;

    let mut raw_rec = vec![0u8; rec_len];
    let mut points = Vec::with_capacity(total_points);
    for idx in 0..total_points {
        decompressor
            .decompress_one(&mut raw_rec)
            .map_err(|e| format!("LASzip decompression failed at point {idx}: {e}"))?;
        points.push(decode_single_las_record(&raw_rec, header)?);
    }

    Ok(points)
}

/// Fail-closed guard when `lidar-laz` feature is disabled.
#[cfg(not(feature = "lidar-laz"))]
pub fn decode_laz_points_checked(
    _bytes: &[u8],
    header: &LasHeader,
    _max_points: usize,
) -> Result<Vec<LasPoint>, String> {
    if !header.is_laz_compressed {
        return Err("Header does not have LAZ compression bit (0x80) set".into());
    }
    Err("LAZ codec disabled (enable feature `lidar-laz`)".into())
}
