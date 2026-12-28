// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Round-trip and fail-closed unit tests for LAS 1.2/1.4 formats 0/3/6/7/8, CRS WKT VLRs, and
//! spec-compliant pure-Rust LASzip (`laz`) compression.

use super::*;
#[cfg(feature = "lidar-laz")]
use std::io::Cursor;

const GDA2020_MGA55_WKT: &str =
    r#"PROJCS["GDA2020 / MGA zone 55",AUTHORITY["EPSG","7855"]]"#;

fn sample_points(count: usize) -> Vec<LasPoint> {
    (0..count)
        .map(|i| {
            let t = i as f64;
            LasPoint {
                position: Point3D::new(677_120.5 + t * 0.45, 6_089_450.25 + t * 0.3, 531.4 + t * 0.08),
                intensity: (1200 + (i * 37) % 5000) as u16,
                return_number: ((i % 4) + 1) as u8,
                number_of_returns: 4,
                classification: if i % 5 == 0 { 2 } else { 5 }, // Ground (2) / High Veg (5)
                classification_flags: (i % 7) as u8,
                scanner_channel: (i % 3) as u8,
                scan_angle: -12 + (i % 25) as i8,
                scan_angle_deg: -12.0 + (i % 25) as f32 * 0.75,
                user_data: (i % 255) as u8,
                point_source_id: (10 + i % 7) as u16,
                gps_time: Some(452_100.0 + t * 0.002),
                rgb: Some((
                    (12_000 + i * 100) as u16,
                    (28_000 + i * 50) as u16,
                    (9_500 + i * 80) as u16,
                )),
                nir: Some((41_000 + i * 33) as u16),
            }
        })
        .collect()
}

/// Builds a genuine 227-byte LAS 1.2 LAZ file (formats 0..=3) directly via `laz` APIs.
#[cfg(feature = "lidar-laz")]
fn build_las12_laz_fixture(points: &[LasPoint], base_fmt: u8, chunk_size: u32) -> Vec<u8> {
    let rec_len = min_record_len_for_format(base_fmt).expect("supported format");
    let scale = 0.001f64;
    let ox = 677_120.0f64;
    let oy = 6_089_450.0f64;
    let oz = 531.0f64;

    let items = ::laz::LazItemRecordBuilder::default_for_point_format_id(base_fmt, 0)
        .expect("default LASzip items");
    let laz_vlr = ::laz::LazVlrBuilder::new(items)
        .with_fixed_chunk_size(chunk_size)
        .build();
    let mut vlr_payload = Vec::new();
    laz_vlr.write_to(&mut vlr_payload).expect("write LazVlr");

    let mut vlr_rec = vec![0u8; 54 + vlr_payload.len()];
    vlr_rec[2..2 + LASZIP_USER_ID.len()].copy_from_slice(LASZIP_USER_ID.as_bytes());
    vlr_rec[18..20].copy_from_slice(&LASZIP_RECORD_ID.to_le_bytes());
    vlr_rec[20..22].copy_from_slice(&(vlr_payload.len() as u16).to_le_bytes());
    let desc = ::laz::LazVlr::DESCRIPTION.as_bytes();
    vlr_rec[22..22 + desc.len()].copy_from_slice(desc);
    vlr_rec[54..].copy_from_slice(&vlr_payload);

    let offset_to_points = 227u32 + vlr_rec.len() as u32;
    let mut hdr = [0u8; 227];
    hdr[0..4].copy_from_slice(b"LASF");
    hdr[24] = 1;
    hdr[25] = 2;
    hdr[94..96].copy_from_slice(&227u16.to_le_bytes());
    hdr[96..100].copy_from_slice(&offset_to_points.to_le_bytes());
    hdr[100..104].copy_from_slice(&1u32.to_le_bytes());
    hdr[104] = base_fmt | 0x80;
    hdr[105..107].copy_from_slice(&(rec_len as u16).to_le_bytes());
    hdr[107..111].copy_from_slice(&(points.len() as u32).to_le_bytes());
    hdr[131..139].copy_from_slice(&scale.to_le_bytes());
    hdr[139..147].copy_from_slice(&scale.to_le_bytes());
    hdr[147..155].copy_from_slice(&scale.to_le_bytes());
    hdr[155..163].copy_from_slice(&ox.to_le_bytes());
    hdr[163..171].copy_from_slice(&oy.to_le_bytes());
    hdr[171..179].copy_from_slice(&oz.to_le_bytes());

    let mut raw_pts = vec![0u8; points.len() * rec_len];
    for (i, pt) in points.iter().enumerate() {
        let rec = &mut raw_pts[i * rec_len..(i + 1) * rec_len];
        rec[0..4].copy_from_slice(&(((pt.position.x - ox) / scale).round() as i32).to_le_bytes());
        rec[4..8].copy_from_slice(&(((pt.position.y - oy) / scale).round() as i32).to_le_bytes());
        rec[8..12].copy_from_slice(&(((pt.position.z - oz) / scale).round() as i32).to_le_bytes());
        rec[12..14].copy_from_slice(&pt.intensity.to_le_bytes());
        rec[14] = (pt.return_number & 0x07) | ((pt.number_of_returns & 0x07) << 3);
        rec[15] = (pt.classification & 0x1F) | ((pt.classification_flags & 0x07) << 5);
        rec[16] = pt.scan_angle as u8;
        rec[17] = pt.user_data;
        rec[18..20].copy_from_slice(&pt.point_source_id.to_le_bytes());
        if base_fmt == 3 {
            rec[20..28].copy_from_slice(&pt.gps_time.unwrap_or(0.0).to_le_bytes());
            let (r, g, b) = pt.rgb.unwrap_or((0, 0, 0));
            rec[28..30].copy_from_slice(&r.to_le_bytes());
            rec[30..32].copy_from_slice(&g.to_le_bytes());
            rec[32..34].copy_from_slice(&b.to_le_bytes());
        }
    }

    let mut out = Vec::new();
    out.extend_from_slice(&hdr);
    out.extend_from_slice(&vlr_rec);
    let mut cursor = Cursor::new(out);
    cursor.set_position(u64::from(offset_to_points));
    let mut comp = ::laz::LasZipCompressor::new(&mut cursor, laz_vlr).expect("LasZipCompressor");
    comp.compress_many(&raw_pts).expect("compress LAS 1.2 points");
    comp.done().expect("finalize LAS 1.2 LAZ");
    drop(comp);
    cursor.into_inner()
}

#[test]
fn las14_formats_6_7_8_and_crs_wkt_vlr_roundtrip() {
    let pts = sample_points(32);

    for fmt in [6u8, 7u8, 8u8] {
        let bytes = encode_las14_points(&pts, fmt, Some(GDA2020_MGA55_WKT))
            .expect("encode LAS 1.4");
        let wkt = parse_las_crs_wkt(&bytes).expect("parse OGC CRS WKT VLR");
        assert_eq!(wkt, GDA2020_MGA55_WKT);

        let (hdr, decoded) = parse_las_or_laz_points_checked(&bytes, 1024)
            .expect("decode LAS 1.4");
        assert_eq!(hdr.version_major, 1);
        assert_eq!(hdr.version_minor, 4);
        assert_eq!(hdr.base_point_format(), fmt);
        assert!(!hdr.is_laz_compressed);
        assert_eq!(decoded.len(), pts.len());

        for (src, dst) in pts.iter().zip(&decoded) {
            assert!((src.position.x - dst.position.x).abs() < 0.002);
            assert!((src.position.y - dst.position.y).abs() < 0.002);
            assert!((src.position.z - dst.position.z).abs() < 0.002);
            assert_eq!(src.intensity, dst.intensity);
            assert_eq!(src.return_number, dst.return_number);
            assert_eq!(src.number_of_returns, dst.number_of_returns);
            assert_eq!(src.classification, dst.classification);
            assert_eq!(src.classification_flags, dst.classification_flags);
            assert_eq!(src.scanner_channel, dst.scanner_channel);
            assert!((src.scan_angle_deg - dst.scan_angle_deg).abs() <= 0.006);
            assert_eq!(src.point_source_id, dst.point_source_id);
            assert_eq!(src.gps_time, dst.gps_time);
            assert_eq!(dst.rgb, if fmt >= 7 { src.rgb } else { None });
            assert_eq!(dst.nir, if fmt == 8 { src.nir } else { None });
        }
    }
}

#[cfg(feature = "lidar-laz")]
#[test]
fn laz12_formats_0_and_3_real_laszip_vlr_and_roundtrip() {
    let pts = sample_points(95);

    for fmt in [0u8, 3u8] {
        let laz_bytes = build_las12_laz_fixture(&pts, fmt, 32);
        let hdr = parse_las_header(&laz_bytes).expect("parse LAS 1.2 header");
        assert_eq!(hdr.version_minor, 2);
        assert!(hdr.is_laz_compressed);

        // Verify standard LASzip VLR (record_id = 22204) parses through both LazVlr::read_from and from_buffer
        let vlrs = parse_las_vlrs(&laz_bytes, &hdr).expect("parse VLRs");
        let laz_vlr_raw = vlrs
            .iter()
            .find(|v| v.user_id.eq_ignore_ascii_case(LASZIP_USER_ID) && v.record_id == 22204)
            .expect("find record_id 22204");
        let vlr_from_read = ::laz::LazVlr::read_from(laz_vlr_raw.data.as_slice())
            .expect("LazVlr::read_from");
        let vlr_from_buf = ::laz::LazVlr::from_buffer(&laz_vlr_raw.data)
            .expect("LazVlr::from_buffer");
        assert_eq!(vlr_from_read, vlr_from_buf);
        assert_eq!(vlr_from_buf.items_size() as usize, usize::from(hdr.point_record_len));

        let (dec_hdr, decoded) = parse_las_or_laz_points_checked(&laz_bytes, 1024)
            .expect("decode LAS 1.2 LAZ via real laz");
        assert_eq!(dec_hdr.base_point_format(), fmt);
        assert_eq!(decoded.len(), pts.len());
        for (src, dst) in pts.iter().zip(&decoded) {
            assert!((src.position.x - dst.position.x).abs() < 0.002);
            assert!((src.position.y - dst.position.y).abs() < 0.002);
            assert!((src.position.z - dst.position.z).abs() < 0.002);
            assert_eq!(src.classification, dst.classification);
            assert_eq!(src.classification_flags, dst.classification_flags);
            if fmt == 3 {
                assert_eq!(src.gps_time, dst.gps_time);
                assert_eq!(src.rgb, dst.rgb);
            } else {
                assert_eq!(dst.gps_time, None);
                assert_eq!(dst.rgb, None);
            }
        }
    }
}

#[cfg(feature = "lidar-laz")]
#[test]
fn laz14_formats_7_and_8_roundtrip_and_fail_closed_validation() {
    let pts = sample_points(125);

    for fmt in [7u8, 8u8] {
        let raw_las = encode_las14_points(&pts, fmt, Some(GDA2020_MGA55_WKT)).unwrap();
        let laz_bytes = encode_laz_points(&pts, fmt, 32, Some(GDA2020_MGA55_WKT))
            .expect("encode multi-chunk LAZ 1.4");
        assert!(
            laz_bytes.len() < raw_las.len(),
            "LAZ fmt {fmt} ({} B) should compress smaller than raw LAS ({} B)",
            laz_bytes.len(),
            raw_las.len()
        );

        let (hdr, decoded) = parse_las_or_laz_points_checked(&laz_bytes, 1024)
            .expect("decode LAZ 1.4");
        assert!(hdr.is_laz_compressed);
        assert_eq!(hdr.base_point_format(), fmt);
        assert_eq!(decoded.len(), pts.len());
        assert_eq!(parse_las_crs_wkt(&laz_bytes).as_deref(), Some(GDA2020_MGA55_WKT));

        // Verify VLR record_id 22204 is parseable directly by ::laz::LazVlr::from_buffer
        let vlrs = parse_las_vlrs(&laz_bytes, &hdr).unwrap();
        let vlr_data = &vlrs.iter().find(|v| v.record_id == 22204).unwrap().data;
        let parsed_vlr = ::laz::LazVlr::from_buffer(vlr_data).expect("standard LazVlr");
        assert_eq!(parsed_vlr.chunk_size(), 32);

        for (src, dst) in pts.iter().zip(&decoded) {
            assert!((src.position.x - dst.position.x).abs() < 0.002);
            assert!((src.position.y - dst.position.y).abs() < 0.002);
            assert!((src.position.z - dst.position.z).abs() < 0.002);
            assert_eq!(src.classification, dst.classification);
            assert_eq!(src.rgb, dst.rgb);
            assert_eq!(src.gps_time, dst.gps_time);
            assert_eq!(dst.nir, if fmt == 8 { src.nir } else { None });
        }

        // Fail-closed checks on the encoded archive
        assert!(parse_las_or_laz_points_checked(&laz_bytes, 10).is_err());
        assert!(parse_las_or_laz_points_checked(&laz_bytes[..laz_bytes.len() - 16], 1024).is_err());

        let ptr_off = hdr.offset_to_points as usize;
        let mut bad_ptr = laz_bytes.clone();
        bad_ptr[ptr_off..ptr_off + 8].copy_from_slice(&999_999u64.to_le_bytes());
        assert!(parse_las_or_laz_points_checked(&bad_ptr, 1024).is_err());

        let table_off = i64::from_le_bytes(laz_bytes[ptr_off..ptr_off + 8].try_into().unwrap()) as usize;
        let mut bad_table_ver = laz_bytes.clone();
        bad_table_ver[table_off..table_off + 4].copy_from_slice(&9u32.to_le_bytes());
        assert!(parse_las_or_laz_points_checked(&bad_table_ver, 1024).is_err());

        let mut bad_chunk_count = laz_bytes.clone();
        bad_chunk_count[table_off + 4..table_off + 8].copy_from_slice(&99u32.to_le_bytes());
        assert!(parse_las_or_laz_points_checked(&bad_chunk_count, 1024).is_err());

        // Corrupt the arithmetic-coded chunk table bytes so ChunkTable::read or stream sum fails
        let mut bad_table_body = laz_bytes.clone();
        if table_off + 10 < bad_table_body.len() {
            bad_table_body[table_off + 8] ^= 0xFF;
            bad_table_body[table_off + 9] ^= 0xFF;
            assert!(parse_las_or_laz_points_checked(&bad_table_body, 1024).is_err());
        }
    }

    // Empty (0-point) LAZ archive round-trips cleanly
    let empty_laz = encode_laz_points(&[], 7, 32, None).expect("encode empty LAZ");
    let (empty_hdr, empty_pts) = parse_las_or_laz_points_checked(&empty_laz, 16)
        .expect("decode empty LAZ");
    assert_eq!(empty_hdr.point_count, 0);
    assert!(empty_pts.is_empty());
}
