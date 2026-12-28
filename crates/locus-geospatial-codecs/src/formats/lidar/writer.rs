// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ASPRS LAS 1.4 & LAZ compressed writer helpers for round-trip codec verification and tooling.

#[cfg(feature = "lidar-laz")]
use super::laz::{LASZIP_RECORD_ID, LASZIP_USER_ID, build_laszip_vlr_for_format, compress_laz_stream};
use super::{LasPoint, min_record_len_for_format};
#[cfg(feature = "lidar-laz")]
use std::io::Cursor;

fn write_nul_ascii(s: &str, out: &mut [u8]) {
    let bytes = s.as_bytes();
    let n = bytes.len().min(out.len());
    out[..n].copy_from_slice(&bytes[..n]);
}

fn encode_vlr(user_id: &str, record_id: u16, description: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let data_len = u16::try_from(data.len())
        .map_err(|_| format!("LAS VLR payload ({} bytes) exceeds u16::MAX", data.len()))?;
    let mut out = vec![0u8; 54 + data.len()];
    write_nul_ascii(user_id, &mut out[2..18]);
    out[18..20].copy_from_slice(&record_id.to_le_bytes());
    out[20..22].copy_from_slice(&data_len.to_le_bytes());
    write_nul_ascii(description, &mut out[22..54]);
    out[54..].copy_from_slice(data);
    Ok(out)
}

fn compute_bounds(points: &[LasPoint]) -> ([f64; 3], [f64; 3], [f64; 3]) {
    if points.is_empty() {
        return ([0.0; 3], [0.0; 3], [0.0; 3]);
    }
    let mut min_p = [f64::INFINITY; 3];
    let mut max_p = [f64::NEG_INFINITY; 3];
    for p in points {
        min_p[0] = min_p[0].min(p.position.x);
        min_p[1] = min_p[1].min(p.position.y);
        min_p[2] = min_p[2].min(p.position.z);
        max_p[0] = max_p[0].max(p.position.x);
        max_p[1] = max_p[1].max(p.position.y);
        max_p[2] = max_p[2].max(p.position.z);
    }
    let offsets = [
        min_p[0].floor(),
        min_p[1].floor(),
        min_p[2].floor(),
    ];
    (min_p, max_p, offsets)
}

fn encode_point_records(
    points: &[LasPoint],
    base_fmt: u8,
    rec_len: usize,
    scale: f64,
    offsets: [f64; 3],
) -> Vec<u8> {
    let mut raw = vec![0u8; points.len() * rec_len];
    for (i, pt) in points.iter().enumerate() {
        let rec = &mut raw[i * rec_len..(i + 1) * rec_len];
        let qx = ((pt.position.x - offsets[0]) / scale).round() as i32;
        let qy = ((pt.position.y - offsets[1]) / scale).round() as i32;
        let qz = ((pt.position.z - offsets[2]) / scale).round() as i32;
        rec[0..4].copy_from_slice(&qx.to_le_bytes());
        rec[4..8].copy_from_slice(&qy.to_le_bytes());
        rec[8..12].copy_from_slice(&qz.to_le_bytes());
        rec[12..14].copy_from_slice(&pt.intensity.to_le_bytes());

        if base_fmt <= 3 {
            rec[14] = (pt.return_number & 0x07) | ((pt.number_of_returns & 0x07) << 3);
            rec[15] = (pt.classification & 0x1F) | ((pt.classification_flags & 0x07) << 5);
            rec[16] = pt.scan_angle as u8;
            rec[17] = pt.user_data;
            rec[18..20].copy_from_slice(&pt.point_source_id.to_le_bytes());
            match base_fmt {
                1 => {
                    rec[20..28].copy_from_slice(&pt.gps_time.unwrap_or(0.0).to_le_bytes());
                }
                2 => {
                    let (r, g, b) = pt.rgb.unwrap_or((0, 0, 0));
                    rec[20..22].copy_from_slice(&r.to_le_bytes());
                    rec[22..24].copy_from_slice(&g.to_le_bytes());
                    rec[24..26].copy_from_slice(&b.to_le_bytes());
                }
                3 => {
                    rec[20..28].copy_from_slice(&pt.gps_time.unwrap_or(0.0).to_le_bytes());
                    let (r, g, b) = pt.rgb.unwrap_or((0, 0, 0));
                    rec[28..30].copy_from_slice(&r.to_le_bytes());
                    rec[30..32].copy_from_slice(&g.to_le_bytes());
                    rec[32..34].copy_from_slice(&b.to_le_bytes());
                }
                _ => {}
            }
        } else {
            rec[14] = (pt.return_number & 0x0F) | ((pt.number_of_returns & 0x0F) << 4);
            rec[15] = (pt.classification_flags & 0x0F) | ((pt.scanner_channel & 0x03) << 4);
            rec[16] = pt.classification;
            rec[17] = pt.user_data;
            let raw_ang = (pt.scan_angle_deg / 0.006).round().clamp(-30_000.0, 30_000.0) as i16;
            rec[18..20].copy_from_slice(&raw_ang.to_le_bytes());
            rec[20..22].copy_from_slice(&pt.point_source_id.to_le_bytes());
            rec[22..30].copy_from_slice(&pt.gps_time.unwrap_or(0.0).to_le_bytes());
            if matches!(base_fmt, 7 | 8 | 10) {
                let (r, g, b) = pt.rgb.unwrap_or((0, 0, 0));
                rec[30..32].copy_from_slice(&r.to_le_bytes());
                rec[32..34].copy_from_slice(&g.to_le_bytes());
                rec[34..36].copy_from_slice(&b.to_le_bytes());
            }
            if matches!(base_fmt, 8 | 10) {
                rec[36..38].copy_from_slice(&pt.nir.unwrap_or(0).to_le_bytes());
            }
        }
    }
    raw
}

fn build_las14_header(
    vlr_count: u32,
    offset_to_points: u32,
    point_format_byte: u8,
    rec_len: u16,
    point_count: u64,
    scale: f64,
    offsets: [f64; 3],
    min_p: [f64; 3],
    max_p: [f64; 3],
    has_wkt_crs: bool,
) -> [u8; 375] {
    let mut hdr = [0u8; 375];
    hdr[0..4].copy_from_slice(b"LASF");
    if has_wkt_crs {
        // Global Encoding bit 4 = WKT CRS
        hdr[6..8].copy_from_slice(&0x0010u16.to_le_bytes());
    }
    hdr[24] = 1; // version major
    hdr[25] = 4; // version minor
    write_nul_ascii("locus-geospatial-codecs", &mut hdr[58..90]);
    hdr[94..96].copy_from_slice(&375u16.to_le_bytes());
    hdr[96..100].copy_from_slice(&offset_to_points.to_le_bytes());
    hdr[100..104].copy_from_slice(&vlr_count.to_le_bytes());
    hdr[104] = point_format_byte;
    hdr[105..107].copy_from_slice(&rec_len.to_le_bytes());
    let legacy_cnt = if point_format_byte & 0x7F >= 6 {
        0u32
    } else {
        point_count.min(u32::MAX as u64) as u32
    };
    hdr[107..111].copy_from_slice(&legacy_cnt.to_le_bytes());
    hdr[131..139].copy_from_slice(&scale.to_le_bytes());
    hdr[139..147].copy_from_slice(&scale.to_le_bytes());
    hdr[147..155].copy_from_slice(&scale.to_le_bytes());
    hdr[155..163].copy_from_slice(&offsets[0].to_le_bytes());
    hdr[163..171].copy_from_slice(&offsets[1].to_le_bytes());
    hdr[171..179].copy_from_slice(&offsets[2].to_le_bytes());
    hdr[179..187].copy_from_slice(&max_p[0].to_le_bytes());
    hdr[187..195].copy_from_slice(&min_p[0].to_le_bytes());
    hdr[195..203].copy_from_slice(&max_p[1].to_le_bytes());
    hdr[203..211].copy_from_slice(&min_p[1].to_le_bytes());
    hdr[211..219].copy_from_slice(&max_p[2].to_le_bytes());
    hdr[219..227].copy_from_slice(&min_p[2].to_le_bytes());
    hdr[247..255].copy_from_slice(&point_count.to_le_bytes());
    hdr
}

/// Encodes points into an uncompressed ASPRS LAS 1.4 binary buffer (`point_format` `0–3` or `6–10`).
pub fn encode_las14_points(
    points: &[LasPoint],
    point_format: u8,
    crs_wkt: Option<&str>,
) -> Result<Vec<u8>, String> {
    let base_fmt = point_format & 0x7F;
    let rec_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAS point format {base_fmt}"))?;
    let mut vlrs = Vec::new();
    let mut vlr_count = 0u32;
    if let Some(wkt) = crs_wkt {
        let mut payload = wkt.as_bytes().to_vec();
        payload.push(0);
        vlrs.extend_from_slice(&encode_vlr("LASF_Projection", 2112, "OGC WKT CRS", &payload)?);
        vlr_count += 1;
    }

    let offset_to_points = 375u32
        .checked_add(vlrs.len() as u32)
        .ok_or_else(|| "LAS header+VLR overflow".to_string())?;
    let scale = 0.001f64;
    let (min_p, max_p, offsets) = compute_bounds(points);
    let hdr = build_las14_header(
        vlr_count,
        offset_to_points,
        base_fmt,
        rec_len as u16,
        points.len() as u64,
        scale,
        offsets,
        min_p,
        max_p,
        crs_wkt.is_some(),
    );
    let raw_pts = encode_point_records(points, base_fmt, rec_len, scale, offsets);
    let mut out = Vec::with_capacity(hdr.len() + vlrs.len() + raw_pts.len());
    out.extend_from_slice(&hdr);
    out.extend_from_slice(&vlrs);
    out.extend_from_slice(&raw_pts);
    Ok(out)
}

/// Encodes points into a spec-compliant chunked LASzip (`laz`) LAZ 1.4 binary buffer (`point_format` `0–3` or `6–10`).
#[cfg(feature = "lidar-laz")]
pub fn encode_laz_points(
    points: &[LasPoint],
    point_format: u8,
    chunk_size: u32,
    crs_wkt: Option<&str>,
) -> Result<Vec<u8>, String> {
    if chunk_size == 0 {
        return Err("LAZ chunk_size must be >= 1".into());
    }
    let base_fmt = point_format & 0x7F;
    let rec_len = min_record_len_for_format(base_fmt)
        .ok_or_else(|| format!("Unsupported LAZ point format {base_fmt}"))?;

    let mut vlrs = Vec::new();
    let mut vlr_count = 0u32;
    if let Some(wkt) = crs_wkt {
        let mut payload = wkt.as_bytes().to_vec();
        payload.push(0);
        vlrs.extend_from_slice(&encode_vlr("LASF_Projection", 2112, "OGC WKT CRS", &payload)?);
        vlr_count += 1;
    }
    let (laz_vlr, laz_payload) = build_laszip_vlr_for_format(base_fmt, rec_len as u16, chunk_size)?;
    vlrs.extend_from_slice(&encode_vlr(
        LASZIP_USER_ID,
        LASZIP_RECORD_ID,
        laz::LazVlr::DESCRIPTION,
        &laz_payload,
    )?);
    vlr_count += 1;

    let offset_to_points = 375u32
        .checked_add(vlrs.len() as u32)
        .ok_or_else(|| "LAZ header+VLR overflow".to_string())?;
    let scale = 0.001f64;
    let (min_p, max_p, offsets) = compute_bounds(points);
    let hdr = build_las14_header(
        vlr_count,
        offset_to_points,
        base_fmt | 0x80,
        rec_len as u16,
        points.len() as u64,
        scale,
        offsets,
        min_p,
        max_p,
        crs_wkt.is_some(),
    );
    let raw_pts = encode_point_records(points, base_fmt, rec_len, scale, offsets);

    let mut buf = Vec::with_capacity(hdr.len() + vlrs.len() + raw_pts.len() / 2 + 64);
    buf.extend_from_slice(&hdr);
    buf.extend_from_slice(&vlrs);
    let mut cursor = Cursor::new(buf);
    cursor.set_position(u64::from(offset_to_points));
    compress_laz_stream(&mut cursor, &raw_pts, laz_vlr)?;
    Ok(cursor.into_inner())
}

/// Fail-closed guard when `lidar-laz` feature is disabled.
#[cfg(not(feature = "lidar-laz"))]
pub fn encode_laz_points(
    _points: &[LasPoint],
    _point_format: u8,
    _chunk_size: u32,
    _crs_wkt: Option<&str>,
) -> Result<Vec<u8>, String> {
    Err("LAZ codec disabled (enable feature `lidar-laz`)".into())
}
