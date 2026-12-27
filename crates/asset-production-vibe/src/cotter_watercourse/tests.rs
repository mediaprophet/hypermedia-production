// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Unit tests for DEM-driven (GeoTIFF & `.f32`) watercourse extraction, priority-flood/D8 routing,
//! fail-closed missing-DEM guards, and `.hmc` TOC optics packaging.

use super::*;
use crate::hmc_toc_metadata::decode_hmc_entry_meta;
use qualia_core_db::bundle::BundleReader;
use qualia_core_db::container_10d::{Container10dHeader, SectionType, parse_section_table};

/// Builds a synthetic V-shaped valley DEM fixture strictly inside `#[cfg(test)]`
/// with a meandering trough descending from north (`rz=0`) to south (`rz=h-1`) plus an interior sink.
fn build_test_valley_elevations_m(w: usize, h: usize) -> Vec<f32> {
    let mut vals = Vec::with_capacity(w * h);
    for rz in 0..h {
        let zn = rz as f64 / (h - 1) as f64;
        let thalweg_x = (w as f64) * 0.5 + 4.0 * (zn * std::f64::consts::TAU).sin();
        let valley_floor_m = 540.0 - 9.0 * zn;
        for cx in 0..w {
            let d = (cx as f64 - thalweg_x).abs();
            let bank_m = d * 0.65 + (d / 6.0).powi(2) * 0.35;
            let mut z = valley_floor_m + bank_m;
            // Carve a small interior depression sink to verify priority-flood filling
            if rz == h / 2 && (cx as f64 - thalweg_x).abs() < 1.0 {
                z -= 2.5;
            }
            vals.push(z as f32);
        }
    }
    vals
}

/// Builds a valid uncompressed little-endian IEEE-754 Float32 GeoTIFF fixture with `ModelPixelScaleTag`
/// (`33550`) and `ModelTiepointTag` (`33922`).
fn encode_test_f32_geotiff(samples: &[f32], w: u32, h: u32, cell_size_m: f64) -> Vec<u8> {
    let strip_bytes = samples.len() * 4;
    let ifd_offset = 8u32;
    let num_entries = 11u16;
    let after_ifd = ifd_offset as usize + 2 + usize::from(num_entries) * 12 + 4;
    let scale_off = after_ifd as u32;
    let tie_off = scale_off + 24;
    let strip_off = tie_off + 48;

    let mut out = vec![0u8; strip_off as usize + strip_bytes];
    out[0..4].copy_from_slice(b"II\x2A\x00");
    out[4..8].copy_from_slice(&ifd_offset.to_le_bytes());

    let mut epos = ifd_offset as usize;
    out[epos..epos + 2].copy_from_slice(&num_entries.to_le_bytes());
    epos += 2;

    let mut write_tag = |tag: u16, ty: u16, count: u32, val: u32| {
        out[epos..epos + 2].copy_from_slice(&tag.to_le_bytes());
        out[epos + 2..epos + 4].copy_from_slice(&ty.to_le_bytes());
        out[epos + 4..epos + 8].copy_from_slice(&count.to_le_bytes());
        out[epos + 8..epos + 12].copy_from_slice(&val.to_le_bytes());
        epos += 12;
    };

    write_tag(256, 4, 1, w); // ImageWidth
    write_tag(257, 4, 1, h); // ImageLength
    write_tag(258, 3, 1, 32); // BitsPerSample
    write_tag(259, 3, 1, 1); // Compression = Uncompressed
    write_tag(262, 3, 1, 1); // Photometric = BlackIsZero
    write_tag(273, 4, 1, strip_off); // StripOffsets
    write_tag(277, 3, 1, 1); // SamplesPerPixel
    write_tag(278, 4, 1, h); // RowsPerStrip
    write_tag(279, 4, 1, strip_bytes as u32); // StripByteCounts
    write_tag(339, 3, 1, 3); // SampleFormat = IEEE Float
    write_tag(33550, 12, 3, scale_off); // ModelPixelScaleTag (DOUBLE[3])
    // Note: next-IFD pointer remains 0

    let so = scale_off as usize;
    out[so..so + 8].copy_from_slice(&cell_size_m.to_le_bytes());
    out[so + 8..so + 16].copy_from_slice(&cell_size_m.to_le_bytes());
    out[so + 16..so + 24].copy_from_slice(&1.0f64.to_le_bytes());

    let st = strip_off as usize;
    for (i, &s) in samples.iter().enumerate() {
        out[st + i * 4..st + (i + 1) * 4].copy_from_slice(&s.to_le_bytes());
    }
    out
}

#[test]
fn missing_dem_fails_closed_for_watercourse_and_catchment() {
    assert!(
        generate_cotter_river_spline_ribbon(
            &CotterRiverRibbonConfig::default(),
            "https://ecopunk.org/entity/hydrology/cotter-bend-river"
        )
        .is_err()
    );
    assert!(build_cotter_river_water_hmc(None, None).is_err());
    assert!(
        crate::m64_domain_emitters::build_cotter_bend_catchment_m64(
            &crate::m64_domain_emitters::CotterCatchmentM64Config::default()
        )
        .is_err()
    );
}

#[test]
fn geotiff_and_f32_dem_drive_channel_extraction_and_water_hmc() {
    let w = 48usize;
    let h = 64usize;
    let cell_m = 4.0f64;
    let samples = build_test_valley_elevations_m(w, h);

    // 1. Raw .f32 ELVIS DEM ingestion
    let mut f32_bytes = Vec::with_capacity(samples.len() * 4);
    for &s in &samples {
        f32_bytes.extend_from_slice(&s.to_le_bytes());
    }
    let dem_f32 = DemRasterInput::from_f32_le_bytes(&f32_bytes, w, h, cell_m)
        .expect("parse raw .f32 DEM");
    assert!(
        dem_f32.elevation_delta_m() > 10.0,
        "DEM must carry real non-zero elevation relief"
    );

    // 2. GeoTIFF DEM ingestion
    let geotiff = encode_test_f32_geotiff(&samples, w as u32, h as u32, cell_m);
    let dem_tif = DemRasterInput::from_geotiff_bytes(&geotiff).expect("parse GeoTIFF DEM");
    assert_eq!(dem_tif.width, w);
    assert_eq!(dem_tif.height, h);
    assert!((dem_tif.elevation_delta_m() - dem_f32.elevation_delta_m()).abs() < 1e-3);

    // 3. Hydrology extraction verifies priority-flood filled the interior sink & traced thalweg
    let hydro = extract_dem_hydrology(&dem_tif, 6.0, None).expect("extract DEM hydrology");
    assert!(hydro.thalweg.len() >= 10, "expected continuous thalweg spline");
    assert!(hydro.max_accumulation_cells > 20.0);
    let mut prev_wy = f64::INFINITY;
    for st in &hydro.thalweg {
        assert!(
            st.water_surface_m <= prev_wy + 1e-4,
            "thalweg water surface must be non-increasing downstream"
        );
        prev_wy = st.water_surface_m;
    }

    // 4. Ribbon generation + .hmc packaging
    let cfg = CotterRiverRibbonConfig {
        longitudinal_steps: 40,
        cross_steps: 10,
        ..CotterRiverRibbonConfig::default()
    };
    let ribbon = generate_dem_watercourse_ribbon(
        &dem_tif,
        &cfg,
        "https://ecopunk.org/entity/hydrology/cotter-bend-river",
    )
    .expect("generate DEM watercourse ribbon");
    assert_eq!(ribbon.triangles.len(), 40 * 10 * 2);

    let hdr = Container10dHeader::parse(&ribbon.container_10d).unwrap();
    let secs = parse_section_table(&ribbon.container_10d, &hdr).unwrap();
    assert!(secs.iter().all(|s| s.typ() != Some(SectionType::SkeletalAnimation)));

    let cols = cfg.cross_steps + 1;
    let mid = ribbon.vertices[(cfg.longitudinal_steps / 2) * cols + cfg.cross_steps / 2];
    assert!(mid.shore_dist_m > 0.0);
    assert!(mid.flow_speed_mps > 0.1);
    let flen = (mid.flow_dir_xz[0].powi(2) + mid.flow_dir_xz[1].powi(2)).sqrt();
    assert!((flen - 1.0).abs() < 1e-3);

    let hmc = build_dem_watercourse_hmc(&dem_tif, &cfg, None, None).expect("DEM water hmc");
    let reader = BundleReader::parse(&hmc).unwrap();
    let entry = reader.entry("geometry/water-surface.10d").unwrap();
    let meta = decode_hmc_entry_meta(entry.meta.as_deref().unwrap()).unwrap();
    let env = meta.inline_envelope.expect("TOC inline_envelope present");
    assert!((env["epsilon_relative"] - 78.4).abs() < 1e-9);
    assert!((env["conductivity_s_per_m"] - 0.012).abs() < 1e-9);
}
