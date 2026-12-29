// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Unit tests for GeoTIFF 1.1 metadata, CRS transforms, COG range planning, and resampling.

use super::*;
use crate::tiff::{
    parse_tiff, CompressionScheme, Photometric, Predictor, SampleFormat, TiffDecodeOptions,
    TiffEncodeOptions, TiffOverviewLevel,
};

#[test]
fn geotiff_cog_roundtrip_with_geokeys_nodata_and_ranges() {
    let w = 32u32;
    let h = 32u32;
    let elev: Vec<f32> = (0..(w * h))
        .map(|i| if i == 0 { -9999.0 } else { 500.0 + (i as f32) * 0.5 })
        .collect();
    let mut raw = Vec::with_capacity(elev.len() * 4);
    for &v in &elev {
        raw.extend_from_slice(&v.to_le_bytes());
    }
    let ov_raw: Vec<u8> = (0..(16 * 16)).flat_map(|_| 550.0f32.to_le_bytes()).collect();

    let mut meta = GeoTiffMetadata::north_up(7855, false, 670_000.0, 6_080_320.0, 10.0, 10.0, Some(-9999.0));
    meta.geo_keys.insert(geokeys::key_ids::GT_CITATION, GeoKeyValue::Text("GDA2020 / MGA zone 55".into()));
    meta.geo_keys.insert(geokeys::key_ids::GEOG_LINEAR_UNITS, GeoKeyValue::Doubles(vec![1.0, 0.5]));

    let opts = TiffEncodeOptions {
        width: w,
        height: h,
        samples_per_pixel: 1,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
        photometric: Photometric::BlackIsZero,
        compression: CompressionScheme::Deflate,
        predictor: Predictor::FloatingPoint,
        tile_size: Some((16, 16)),
        ..Default::default()
    };
    let bytes = encode_geotiff_cog(
        &raw,
        &[TiffOverviewLevel { width: 16, height: 16, raw_samples: ov_raw }],
        &opts,
        &meta,
    )
    .unwrap();

    let raster = decode_geotiff(&bytes, 0, TiffDecodeOptions::default()).unwrap();
    assert!(raster.is_cog_layout);
    assert_eq!(raster.overview_count, 1);
    assert_eq!(raster.metadata.epsg_code, Some(7855));
    assert_eq!(raster.metadata.gdal_nodata, Some(-9999.0));
    assert_eq!(raster.metadata.citation(), Some("GDA2020 / MGA zone 55"));
    assert_eq!(
        raster.metadata.geo_keys.get(&geokeys::key_ids::GEOG_LINEAR_UNITS),
        Some(&GeoKeyValue::Doubles(vec![1.0, 0.5]))
    );
    assert_eq!(raster.bounds(), [670_000.0, 6_080_000.0, 670_320.0, 6_080_320.0]);
    assert_eq!(raster.samples, DecodedSamples::F32(elev));

    // HTTP 206 Byte-Range planning for top-left tile only.
    let doc = parse_tiff(&bytes).unwrap();
    let plan = plan_cog_http_ranges(
        &doc.ifds[0],
        &raster.transform,
        [670_010.0, 6_080_250.0, 670_100.0, 6_080_310.0],
        0,
        1_000_000,
    )
    .unwrap();
    assert_eq!(plan.tiles.len(), 1);
    assert_eq!(plan.tiles[0].0, 0);
    assert_eq!(plan.tiles[0].1, 0);
    assert!(plan.coalesced_ranges[0].http_header_value().starts_with("bytes="));
}

#[test]
fn pixel_is_point_and_crs_transforms_roundtrip_sub_mm() {
    let mut meta = GeoTiffMetadata::north_up(4326, true, 148.95, -35.32, 0.001, 0.001, None);
    meta.raster_type = RasterType::PixelIsPoint;
    let gt = GeoTransform::from_metadata(&meta).unwrap();
    // Per OGC GeoTIFF 1.1, pixel_to_crs(0, 0) returns the exact tiepoint (a, d).
    let (x, y) = gt.pixel_to_crs(0.0, 0.0);
    assert!((x - 148.95).abs() < 1e-12);
    assert!((y - -35.32).abs() < 1e-12);
    let (col, row) = gt.crs_to_pixel(x, y).unwrap();
    assert!(col.abs() < 1e-9);
    assert!(row.abs() < 1e-9);

    // GDA2020 (7844) <-> MGA55 (7855) same-datum round-trip (Canberra / Cotter region)
    let (lon, lat) = (148.9516, -35.3250);
    let (e, n) = crs_to_epsg_transform(lon, lat, 7844, 7855).unwrap();
    let (lon2, lat2) = crs_to_epsg_transform(e, n, 7855, 7844).unwrap();
    assert!((lon - lon2).abs() < 1e-9);
    assert!((lat - lat2).abs() < 1e-9);

    // Implicit cross-datum WGS84 (4326) <-> GDA2020 (7844 / 7855) must fail closed.
    assert!(matches!(
        crs_to_epsg_transform(lon, lat, 4326, 7844),
        Err(GeoTiffError::UnsupportedDatumTransform { src_epsg: 4326, dst_epsg: 7844 })
    ));
    assert!(matches!(
        crs_to_epsg_transform(e, n, 7855, 4326),
        Err(GeoTiffError::UnsupportedDatumTransform { src_epsg: 7855, dst_epsg: 4326 })
    ));

    // WebMercator (3857) <-> UTM South 56 (32756) round-trip
    let (mx, my) = crs_to_epsg_transform(151.2093, -33.8688, 4326, 3857).unwrap();
    let (ue, un) = crs_to_epsg_transform(mx, my, 3857, 32756).unwrap();
    let (lon3, lat3) = epsg_to_lonlat(ue, un, 32756).unwrap();
    assert!((lon3 - 151.2093).abs() < 1e-8);
    assert!((lat3 - -33.8688).abs() < 1e-8);
}

#[test]
fn resample_bilinear_and_bicubic_linear_ramp() {
    let src: Vec<f64> = (0..4).flat_map(|y| (0..4).map(move |x| (x * 10 + y * 20) as f64)).collect();
    let bi = resample_grid(&src, 4, 4, 8, 8, ResampleKernel::Bilinear, None).unwrap();
    let bc = resample_grid(&src, 4, 4, 8, 8, ResampleKernel::Bicubic, None).unwrap();
    assert_eq!(bi.len(), 64);
    assert_eq!(bc.len(), 64);
    assert!(bi[0].is_finite() && bc[35].is_finite());
    assert!(bc.iter().zip(&bi).all(|(a, b)| (a - b).abs() < 15.0));
}

#[test]
fn geokey_text_params_preserve_raw_byte_offsets_across_invalid_utf8() {
    use crate::tiff::{encode_tiff_classic, ifd::TiffFieldType, tags, ExtraTag};
    // First string has invalid UTF-8 byte 0xFF ("A\xFF|"), length 3 at offset 0.
    // Second string is "GDA2020|", length 8 at raw byte offset 3.
    let text_payload = b"A\xFF|GDA2020|\0".to_vec();
    let mut dir_bytes = Vec::new();
    for w in [1u16, 1, 0, 2, geokeys::key_ids::GT_CITATION, tags::GEO_TEXT_PARAMS, 3, 0, geokeys::key_ids::PCS_CITATION, tags::GEO_TEXT_PARAMS, 8, 3] {
        dir_bytes.extend_from_slice(&w.to_le_bytes());
    }
    let opts = TiffEncodeOptions {
        width: 1,
        height: 1,
        samples_per_pixel: 1,
        bits_per_sample: 8,
        extra_tags: vec![
            ExtraTag { tag: tags::GEO_KEY_DIRECTORY, field_type: TiffFieldType::Short, count: 12, payload: dir_bytes },
            ExtraTag { tag: tags::GEO_TEXT_PARAMS, field_type: TiffFieldType::Utf8Text, count: text_payload.len() as u64, payload: text_payload },
        ],
        ..Default::default()
    };
    let bytes = encode_tiff_classic(&[0u8], &opts).unwrap();
    let doc = parse_tiff(&bytes).unwrap();
    let meta = parse_geotiff_metadata(&doc.ifds[0], &bytes).unwrap();
    assert_eq!(meta.geo_keys.get(&geokeys::key_ids::PCS_CITATION), Some(&GeoKeyValue::Text("GDA2020".into())));
}

#[test]
fn geotiff_utf8_and_utf16_international_citations_roundtrip() {
    use crate::tiff::{encode_tiff_classic, ifd::TiffFieldType, tags, ExtraTag};
    let citation = "Ngunnawal Country · 測地系 · نظام الإحداثيات";
    let gdal_xml = "<GDALMetadata><Item name=\"note\">日本語·العربية·한국어</Item></GDALMetadata>";
    let mut xml_utf16le = vec![0xFFu8, 0xFEu8];
    for u in gdal_xml.encode_utf16().chain(core::iter::once(0u16)) {
        xml_utf16le.extend_from_slice(&u.to_le_bytes());
    }
    let mut meta = GeoTiffMetadata::north_up(7855, false, 670_000.0, 6_080_320.0, 10.0, 10.0, None);
    meta.geo_keys.insert(geokeys::key_ids::GT_CITATION, GeoKeyValue::Text(citation.into()));
    let mut extra_tags = build_geotiff_extra_tags(&meta, crate::tiff::ByteOrder::Little);
    extra_tags.push(ExtraTag {
        tag: tags::GDAL_METADATA,
        field_type: TiffFieldType::Utf8Text,
        count: xml_utf16le.len() as u64,
        payload: xml_utf16le,
    });
    let opts = TiffEncodeOptions {
        width: 1, height: 1, samples_per_pixel: 1, bits_per_sample: 8, extra_tags, ..Default::default()
    };
    let bytes = encode_tiff_classic(&[42u8], &opts).unwrap();
    let doc = parse_tiff(&bytes).unwrap();
    let parsed = parse_geotiff_metadata(&doc.ifds[0], &bytes).unwrap();
    assert_eq!(parsed.citation(), Some(citation));
    assert_eq!(parsed.gdal_metadata_xml.as_deref(), Some(gdal_xml));
}
