// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ASPRS LAS 1.1–1.4 & spec-compliant LAZ (LASzip 1.2/1.4) point cloud codec.
//!
//! Supports:
//! - LAS 1.1, 1.2, 1.3, and 1.4 Public Header Blocks (including 64-bit extended point counts & EVLRs)
//! - Variable Length Records (VLRs) and Extended VLRs (EVLRs), including OGC CRS WKT (`record_id = 2112`/`2111`)
//! - Point data record formats `0–3` and LAS 1.4 extended formats `6–10`
//!   (4-bit return counts, extended classification flags, scanner channel, `0.006°` scan angle,
//!   GPS time `f64`, RGB `u16`, NIR `u16`)
//! - Pure-Rust spec-compliant LASzip (`laz`) chunk-table encoding/decoding (`POINT10`, `GPSTIME11`,
//!   `RGB12`, `POINT14`, `RGB14`, `RGBNIR14`) with fail-closed point-count and byte-bound validation.

mod laz;
#[cfg(test)]
mod tests;
mod writer;

pub use laz::{LASZIP_RECORD_ID, LASZIP_USER_ID, decode_laz_points_checked, parse_laszip_vlr};
pub use writer::{encode_las14_points, encode_laz_points};

use crate::geometry::Point3D;
use serde::{Deserialize, Serialize};

/// ASPRS LAS Public Header Block (supporting 1.1–1.4 and LAZ compression indicator bit `0x80`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LasHeader {
    pub version_major: u8,
    pub version_minor: u8,
    pub header_size: u16,
    pub offset_to_points: u32,
    pub number_of_vlrs: u32,
    pub point_format: u8,
    pub point_record_len: u16,
    pub point_count: u64,
    pub is_laz_compressed: bool,
    pub start_of_first_evlr: u64,
    pub number_of_evlrs: u32,
    pub scale_x: f64,
    pub scale_y: f64,
    pub scale_z: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub offset_z: f64,
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub min_z: f64,
    pub max_z: f64,
}

impl LasHeader {
    /// Returns the base ASPRS point format ID (`0..=10`) with the LAZ compression flag (`0x80`) cleared.
    #[inline]
    pub const fn base_point_format(&self) -> u8 {
        self.point_format & 0x7F
    }
}

/// A parsed ASPRS LAS/LAZ Variable Length Record (VLR) or Extended VLR (EVLR).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LasVlr {
    pub user_id: String,
    pub record_id: u16,
    pub description: String,
    pub data: Vec<u8>,
}

/// A parsed LiDAR point with spatial coordinates and LAS 1.1–1.4 attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LasPoint {
    pub position: Point3D,
    pub intensity: u16,
    pub return_number: u8,
    pub number_of_returns: u8,
    pub classification: u8,
    pub classification_flags: u8,
    pub scanner_channel: u8,
    pub scan_angle: i8,
    pub scan_angle_deg: f32,
    pub user_data: u8,
    pub point_source_id: u16,
    pub gps_time: Option<f64>,
    pub rgb: Option<(u16, u16, u16)>,
    pub nir: Option<u16>,
}

/// Minimum byte length for each supported ASPRS point data record format.
pub(crate) const fn min_record_len_for_format(base_fmt: u8) -> Option<usize> {
    match base_fmt {
        0 => Some(20),
        1 => Some(28),
        2 => Some(26),
        3 => Some(34),
        6 => Some(30),
        7 => Some(36),
        8 => Some(38),
        9 => Some(59),
        10 => Some(67),
        _ => None,
    }
}

/// Parses an ASPRS LAS/LAZ Public Header Block from raw file bytes.
pub fn parse_las_header(bytes: &[u8]) -> Option<LasHeader> {
    if bytes.len() < 227 || &bytes[0..4] != b"LASF" {
        return None;
    }

    let version_major = bytes[24];
    let version_minor = bytes[25];
    let header_size = u16::from_le_bytes(bytes.get(94..96)?.try_into().ok()?);
    let offset_to_points = u32::from_le_bytes(bytes.get(96..100)?.try_into().ok()?);
    let number_of_vlrs = u32::from_le_bytes(bytes.get(100..104)?.try_into().ok()?);
    let raw_point_format = bytes[104];
    let is_laz_compressed = (raw_point_format & 0x80) != 0;
    let point_record_len = u16::from_le_bytes(bytes.get(105..107)?.try_into().ok()?);
    let legacy_point_count = u32::from_le_bytes(bytes.get(107..111)?.try_into().ok()?) as u64;

    let scale_x = f64::from_le_bytes(bytes.get(131..139)?.try_into().ok()?);
    let scale_y = f64::from_le_bytes(bytes.get(139..147)?.try_into().ok()?);
    let scale_z = f64::from_le_bytes(bytes.get(147..155)?.try_into().ok()?);

    let offset_x = f64::from_le_bytes(bytes.get(155..163)?.try_into().ok()?);
    let offset_y = f64::from_le_bytes(bytes.get(163..171)?.try_into().ok()?);
    let offset_z = f64::from_le_bytes(bytes.get(171..179)?.try_into().ok()?);

    let max_x = f64::from_le_bytes(bytes.get(179..187)?.try_into().ok()?);
    let min_x = f64::from_le_bytes(bytes.get(187..195)?.try_into().ok()?);
    let max_y = f64::from_le_bytes(bytes.get(195..203)?.try_into().ok()?);
    let min_y = f64::from_le_bytes(bytes.get(203..211)?.try_into().ok()?);
    let max_z = f64::from_le_bytes(bytes.get(211..219)?.try_into().ok()?);
    let min_z = f64::from_le_bytes(bytes.get(219..227)?.try_into().ok()?);

    let (start_of_first_evlr, number_of_evlrs, extended_point_count) =
        if version_minor >= 4 && bytes.len() >= 255 {
            let evlr_off = u64::from_le_bytes(bytes.get(235..243)?.try_into().ok()?);
            let evlr_cnt = u32::from_le_bytes(bytes.get(243..247)?.try_into().ok()?);
            let ext_cnt = u64::from_le_bytes(bytes.get(247..255)?.try_into().ok()?);
            (evlr_off, evlr_cnt, ext_cnt)
        } else {
            (0, 0, 0)
        };

    let point_count = if version_minor >= 4 && extended_point_count > 0 {
        extended_point_count
    } else {
        legacy_point_count
    };

    Some(LasHeader {
        version_major,
        version_minor,
        header_size,
        offset_to_points,
        number_of_vlrs,
        point_format: raw_point_format,
        point_record_len,
        point_count,
        is_laz_compressed,
        start_of_first_evlr,
        number_of_evlrs,
        scale_x,
        scale_y,
        scale_z,
        offset_x,
        offset_y,
        offset_z,
        min_x,
        max_x,
        min_y,
        max_y,
        min_z,
        max_z,
    })
}

fn trim_nul_ascii(raw: &[u8]) -> String {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..end]).trim().to_string()
}

/// Parses all Variable Length Records (VLRs) between `header.header_size` and `header.offset_to_points`,
/// plus any Extended VLRs (EVLRs) on LAS 1.4 files.
pub fn parse_las_vlrs(bytes: &[u8], header: &LasHeader) -> Result<Vec<LasVlr>, String> {
    let mut vlrs = Vec::new();
    let mut pos = usize::from(header.header_size);
    let end_limit = (header.offset_to_points as usize).min(bytes.len());

    for i in 0..header.number_of_vlrs {
        let hdr_end = pos
            .checked_add(54)
            .ok_or_else(|| "LAS VLR offset overflow".to_string())?;
        if hdr_end > end_limit {
            return Err(format!("LAS VLR {i} header truncated before offset_to_points"));
        }
        let user_id = trim_nul_ascii(&bytes[pos + 2..pos + 18]);
        let record_id = u16::from_le_bytes([bytes[pos + 18], bytes[pos + 19]]);
        let rec_len = u16::from_le_bytes([bytes[pos + 20], bytes[pos + 21]]) as usize;
        let description = trim_nul_ascii(&bytes[pos + 22..pos + 54]);
        let data_end = hdr_end
            .checked_add(rec_len)
            .ok_or_else(|| "LAS VLR payload overflow".to_string())?;
        if data_end > end_limit {
            return Err(format!("LAS VLR {i} payload truncated before offset_to_points"));
        }
        vlrs.push(LasVlr {
            user_id,
            record_id,
            description,
            data: bytes[hdr_end..data_end].to_vec(),
        });
        pos = data_end;
    }

    if header.version_minor >= 4 && header.number_of_evlrs > 0 && header.start_of_first_evlr > 0 {
        let mut epos = usize::try_from(header.start_of_first_evlr)
            .map_err(|_| "LAS 1.4 EVLR offset overflow".to_string())?;
        for i in 0..header.number_of_evlrs {
            let hdr_end = epos
                .checked_add(60)
                .ok_or_else(|| "LAS 1.4 EVLR header overflow".to_string())?;
            if hdr_end > bytes.len() {
                return Err(format!("LAS 1.4 EVLR {i} header truncated"));
            }
            let user_id = trim_nul_ascii(&bytes[epos + 2..epos + 18]);
            let record_id = u16::from_le_bytes([bytes[epos + 18], bytes[epos + 19]]);
            let rec_len = u64::from_le_bytes(
                bytes[epos + 20..epos + 28]
                    .try_into()
                    .map_err(|_| "EVLR length error")?,
            );
            let rec_len_usize =
                usize::try_from(rec_len).map_err(|_| "EVLR payload exceeds memory space")?;
            let description = trim_nul_ascii(&bytes[epos + 28..epos + 60]);
            let data_end = hdr_end
                .checked_add(rec_len_usize)
                .ok_or_else(|| "LAS 1.4 EVLR payload overflow".to_string())?;
            if data_end > bytes.len() {
                return Err(format!("LAS 1.4 EVLR {i} payload truncated"));
            }
            vlrs.push(LasVlr {
                user_id,
                record_id,
                description,
                data: bytes[hdr_end..data_end].to_vec(),
            });
            epos = data_end;
        }
    }

    Ok(vlrs)
}

/// Extracts the OGC Coordinate System WKT string (`LASF_Projection`, `record_id = 2112` or `2111`)
/// from a LAS/LAZ file's VLRs or EVLRs.
pub fn parse_las_crs_wkt(bytes: &[u8]) -> Option<String> {
    let header = parse_las_header(bytes)?;
    let vlrs = parse_las_vlrs(bytes, &header).ok()?;
    for target_id in [2112u16, 2111u16] {
        if let Some(vlr) = vlrs
            .iter()
            .find(|v| v.user_id.eq_ignore_ascii_case("LASF_Projection") && v.record_id == target_id)
        {
            let s = trim_nul_ascii(&vlr.data);
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

#[inline]
fn read_u16_le(rec: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([rec[off], rec[off + 1]])
}

#[inline]
fn read_i16_le(rec: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([rec[off], rec[off + 1]])
}

#[inline]
fn read_i32_le(rec: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([rec[off], rec[off + 1], rec[off + 2], rec[off + 3]])
}

#[inline]
fn read_f64_le(rec: &[u8], off: usize) -> f64 {
    f64::from_le_bytes([
        rec[off],
        rec[off + 1],
        rec[off + 2],
        rec[off + 3],
        rec[off + 4],
        rec[off + 5],
        rec[off + 6],
        rec[off + 7],
    ])
}

/// Decodes a single uncompressed LAS point record (Formats `0–3` and `6–10`).
pub(crate) fn decode_single_las_record(rec: &[u8], header: &LasHeader) -> Result<LasPoint, String> {
    let base_fmt = header.base_point_format();
    let min_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAS point record format {base_fmt}"))?;
    if rec.len() < min_len {
        return Err(format!(
            "LAS format {base_fmt} record too short: {} < {min_len} bytes",
            rec.len()
        ));
    }

    let x = f64::from(read_i32_le(rec, 0)) * header.scale_x + header.offset_x;
    let y = f64::from(read_i32_le(rec, 4)) * header.scale_y + header.offset_y;
    let z = f64::from(read_i32_le(rec, 8)) * header.scale_z + header.offset_z;
    let intensity = read_u16_le(rec, 12);

    if base_fmt <= 3 {
        let flags = rec[14];
        let return_number = flags & 0x07;
        let number_of_returns = (flags >> 3) & 0x07;
        let classification_byte = rec[15];
        let classification = classification_byte & 0x1F;
        let classification_flags = classification_byte >> 5;
        let scan_angle = rec[16] as i8;
        let user_data = rec[17];
        let point_source_id = read_u16_le(rec, 18);

        let (gps_time, rgb) = match base_fmt {
            1 => (Some(read_f64_le(rec, 20)), None),
            2 => (
                None,
                Some((read_u16_le(rec, 20), read_u16_le(rec, 22), read_u16_le(rec, 24))),
            ),
            3 => (
                Some(read_f64_le(rec, 20)),
                Some((read_u16_le(rec, 28), read_u16_le(rec, 30), read_u16_le(rec, 32))),
            ),
            _ => (None, None),
        };

        Ok(LasPoint {
            position: Point3D::new(x, y, z),
            intensity,
            return_number,
            number_of_returns,
            classification,
            classification_flags,
            scanner_channel: 0,
            scan_angle,
            scan_angle_deg: f32::from(scan_angle),
            user_data,
            point_source_id,
            gps_time,
            rgb,
            nir: None,
        })
    } else {
        // ASPRS LAS 1.4 extended formats 6–10
        let ret_byte = rec[14];
        let return_number = ret_byte & 0x0F;
        let number_of_returns = (ret_byte >> 4) & 0x0F;
        let flags_byte = rec[15];
        let classification_flags = flags_byte & 0x0F;
        let scanner_channel = (flags_byte >> 4) & 0x03;
        let classification = rec[16];
        let user_data = rec[17];
        let scan_angle_raw = read_i16_le(rec, 18);
        let scan_angle_deg = f32::from(scan_angle_raw) * 0.006;
        let scan_angle = scan_angle_deg.round().clamp(-128.0, 127.0) as i8;
        let point_source_id = read_u16_le(rec, 20);
        let gps_time = Some(read_f64_le(rec, 22));

        let rgb = if matches!(base_fmt, 7 | 8 | 10) {
            Some((read_u16_le(rec, 30), read_u16_le(rec, 32), read_u16_le(rec, 34)))
        } else {
            None
        };
        let nir = if matches!(base_fmt, 8 | 10) {
            Some(read_u16_le(rec, 36))
        } else {
            None
        };

        Ok(LasPoint {
            position: Point3D::new(x, y, z),
            intensity,
            return_number,
            number_of_returns,
            classification,
            classification_flags,
            scanner_channel,
            scan_angle,
            scan_angle_deg,
            user_data,
            point_source_id,
            gps_time,
            rgb,
            nir,
        })
    }
}

/// Decodes points from uncompressed LAS bytes (Formats `0–3` and `6–10`).
///
/// For LAZ compressed files or fail-closed bounds checking, use [`parse_las_or_laz_points_checked`].
pub fn parse_las_points(bytes: &[u8], header: &LasHeader, max_points: usize) -> Vec<LasPoint> {
    if header.is_laz_compressed {
        return decode_laz_points_checked(bytes, header, max_points).unwrap_or_default();
    }
    let rec_len = header.point_record_len as usize;
    let base_fmt = header.base_point_format();
    let Some(min_len) = min_record_len_for_format(base_fmt) else {
        return Vec::new();
    };
    if rec_len < min_len {
        return Vec::new();
    }

    let mut offset = header.offset_to_points as usize;
    let count = usize::try_from(header.point_count)
        .unwrap_or(max_points)
        .min(max_points);
    let mut points = Vec::with_capacity(count.min(65_536));

    for _ in 0..count {
        let Some(rec_end) = offset.checked_add(rec_len) else {
            break;
        };
        let Some(rec) = bytes.get(offset..rec_end) else {
            break;
        };
        let Ok(pt) = decode_single_las_record(rec, header) else {
            break;
        };
        points.push(pt);
        offset = rec_end;
    }

    points
}

/// Fail-closed LAS 1.1–1.4 & LAZ reader verifying header, point record length, chunk table, and bounds.
pub fn parse_las_or_laz_points_checked(
    bytes: &[u8],
    max_points: usize,
) -> Result<(LasHeader, Vec<LasPoint>), String> {
    let header = parse_las_header(bytes)
        .ok_or_else(|| "Invalid ASPRS LAS/LAZ header block".to_string())?;
    let base_fmt = header.base_point_format();
    let min_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAS/LAZ point format {base_fmt}"))?;
    let rec_len = usize::from(header.point_record_len);
    if rec_len < min_len {
        return Err(format!(
            "LAS/LAZ point_record_len {rec_len} is smaller than minimum {min_len} for format {base_fmt}"
        ));
    }

    if header.is_laz_compressed {
        let points = decode_laz_points_checked(bytes, &header, max_points)?;
        return Ok((header, points));
    }

    let count = usize::try_from(header.point_count)
        .map_err(|_| "LAS point_count exceeds platform usize".to_string())?;
    if count > max_points {
        return Err(format!(
            "LAS point_count {count} exceeds caller budget max_points {max_points}"
        ));
    }
    let total_payload = count
        .checked_mul(rec_len)
        .ok_or_else(|| "LAS point payload size overflow".to_string())?;
    let start = header.offset_to_points as usize;
    let end = start
        .checked_add(total_payload)
        .ok_or_else(|| "LAS point payload offset overflow".to_string())?;
    if end > bytes.len() {
        return Err(format!(
            "LAS point payload truncated: expected {end} bytes, file has {}",
            bytes.len()
        ));
    }

    let mut points = Vec::with_capacity(count);
    for i in 0..count {
        let rec_off = start + i * rec_len;
        let pt = decode_single_las_record(&bytes[rec_off..rec_off + rec_len], &header)?;
        points.push(pt);
    }

    Ok((header, points))
}
