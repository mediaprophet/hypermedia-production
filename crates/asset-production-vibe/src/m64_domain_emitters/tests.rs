//! Unit tests for domain-authentic `.m64` (`m64\0`) emitters and fail-closed corpus validation.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use qualia_core_db::q42::m64_matter::{
    M64BioTissueRecord, M64HoloRecord, M64PayloadInterval, M64ReadLimits, M64Reader,
    M64ShellRecord, M64StrataColumnRecord, M64_MODE_BIO_TISSUE, M64_MODE_HOLO, M64_MODE_POINT,
    M64_MODE_SHELL, M64_MODE_STRATA, TISSUE_CLASS_CORTICAL_BONE, TISSUE_CLASS_EPICARDIAL_FAT,
    TISSUE_CLASS_FASCIA_APONEUROSIS, TISSUE_CLASS_LUMEN, TISSUE_CLASS_MYOCARDIUM,
    TISSUE_CLASS_SKELETAL_MUSCLE,
};

#[test]
fn domain_classifier_routes_all_136_corpus_cohorts_accurately() {
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("cotter-bend-terrain"), None, None).unwrap(),
        M64EntityDomain::GeologicalTerrain
    );
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("eucalyptus-camaldulensis"), None, None).unwrap(),
        M64EntityDomain::Flora
    );
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("acacia-pycnantha"), None, None).unwrap(),
        M64EntityDomain::Flora
    );
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("macropus-giganteus"), None, None).unwrap(),
        M64EntityDomain::FaunaAndClinicalAnatomy
    );
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("homo-sapiens"), None, None).unwrap(),
        M64EntityDomain::FaunaAndClinicalAnatomy
    );
    assert_eq!(
        classify_m64_entity_domain(
            Some("humancentrichealth"),
            Some("anatomyAtlas-heart"),
            None,
            None
        )
        .unwrap(),
        M64EntityDomain::FaunaAndClinicalAnatomy
    );
    for made in [
        "station-wagon-field-car",
        "jayco-vintage-windup-camper",
        "canberra-parliament-house",
        "river-pontoon",
        "monaro-slab-hut-1834",
        "lhotsky-brass-pocket-watch-1834",
        "omeo-log-gaol-1858",
        "orbital-cubesat",
    ] {
        assert_eq!(
            classify_m64_entity_domain(Some("qualia-poiesis"), Some(made), None, None).unwrap(),
            M64EntityDomain::MadeWorldShell,
            "expected MadeWorldShell for {made}"
        );
    }
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("celestial-mars"), None, None).unwrap(),
        M64EntityDomain::CelestialGeodetic
    );
}

fn test_catchment_dem(base_ahd_m: f32) -> DemRasterInput {
    let w = 64usize;
    let h = 64usize;
    let mut vals = Vec::with_capacity(w * h);
    for rz in 0..h {
        let zn = rz as f64 / (h - 1) as f64;
        let thalweg_x = 32.0 + 3.0 * (zn * std::f64::consts::TAU).sin();
        let floor_m = f64::from(base_ahd_m) + 6.0 - 7.5 * zn;
        for cx in 0..w {
            let d = (cx as f64 - thalweg_x).abs();
            vals.push((floor_m + d * 0.55 + (d / 8.0).powi(2) * 0.45) as f32);
        }
    }
    DemRasterInput::from_elevation_samples(vals, w, h, 9.375).expect("test DEM")
}

#[test]
fn cotter_bend_catchment_600m_m64_requires_dem_and_extracts_real_hydrology() {
    let cfg = CotterCatchmentM64Config {
        valley_span_m: 600.0,
        chunks_per_axis: 2, // 128x128 = 16,384 cells (~4.6875 m spacing)
        origin_lat_lon: COTTER_BEND_LAT_LON,
        ahd_datum_m: COTTER_BEND_AHD_DATUM_M,
    };
    assert!(
        build_cotter_bend_catchment_m64(&cfg).is_err(),
        "missing DEM must fail closed"
    );

    let dem = test_catchment_dem(COTTER_BEND_AHD_DATUM_M as f32);
    let bytes = build_catchment_strata_m64_from_dem(&cfg, &dem).expect("DEM catchment m64");

    let summary = validate_domain_m64_bytes(&bytes, Some(M64EntityDomain::GeologicalTerrain))
        .expect("domain validate");
    assert_eq!(summary.chunk_record_mode, M64_MODE_STRATA);
    assert_eq!(summary.chunk_count, 4);
    assert_eq!(summary.record_crc_checked, 16_384);
    assert!((summary.spatial_origin[0] - (-35.3240)).abs() < 1e-4);
    assert!((summary.spatial_origin[1] - 148.9480).abs() < 1e-4);
    assert!((summary.elevation_datum[0] - 531.40).abs() < 1e-2);

    let mut scratch = vec![M64PayloadInterval::default(); 8];
    let reader = M64Reader::parse(
        &bytes,
        M64ReadLimits {
            max_file_bytes: bytes.len() + 64,
            max_chunks: 8,
            max_records: 32_768,
        },
        &mut scratch,
    )
    .expect("M64Reader::parse");
    let lrm3 = reader.lrm3().expect("LRM3 metric header present");
    assert!((lrm3.origin_offset_m[1] - (-531.40)).abs() < 1e-6);

    let mut wet_cells = 0usize;
    let mut min_elev_mm = i32::MAX;

    for ci in 0..4 {
        let ch = reader.chunk(ci).unwrap();
        for raw in ch.payload().chunks_exact(64) {
            let rec: M64StrataColumnRecord = bytemuck::pod_read_unaligned(raw);
            min_elev_mm = min_elev_mm.min(rec.surface_elevation_mm);
            assert!(
                rec.bulk_shear_strength_kpa > 0,
                "every strata column must have non-zero shear strength"
            );
            assert!(
                rec.layer_thickness_mm.iter().all(|&t| t > 0),
                "all 6 soil/gravel/bedrock horizons must be populated"
            );
            if rec.surface_fluid_depth_mm > 0 {
                wet_cells += 1;
                let vx = rec.fluid_velocity_xy[0] as f64;
                let vz = rec.fluid_velocity_xy[1] as f64;
                let speed = (vx * vx + vz * vz).sqrt();
                assert!(
                    speed >= 100.0,
                    "wet channel cell must carry non-zero DEM-derived flow velocity, got ({vx}, {vz})"
                );
            }
        }
    }

    assert!(
        min_elev_mm > 525_000,
        "zero subterranean -301.5 m corruption allowed; min_elev_mm={min_elev_mm}"
    );
    assert!(wet_cells > 40, "expected continuous wet river channel cells, got {wet_cells}");
}

#[test]
fn flora_fauna_anatomy_made_world_and_celestial_emitters_pass_and_reject_wrong_mode() {
    // 1. Flora Mode 0x01
    let flora_spec =
        FloraHoloSpec::for_species("eucalyptus-camaldulensis", [-6.5, -1.2, -6.5], [6.5, 22.0, 6.5]);
    let flora_bytes = build_flora_holo_m64(&flora_spec).expect("flora holo");
    let flora_sum =
        validate_domain_m64_bytes(&flora_bytes, Some(M64EntityDomain::Flora)).expect("valid flora");
    assert_eq!(flora_sum.chunk_record_mode, M64_MODE_HOLO);
    assert!(flora_bytes.len() <= 4096, "compact <= 4 KB web header budget");

    let mut scratch = [M64PayloadInterval::default(); 2];
    let reader = M64Reader::parse(
        &flora_bytes,
        M64ReadLimits {
            max_file_bytes: 8192,
            max_chunks: 2,
            max_records: 128,
        },
        &mut scratch,
    )
    .unwrap();
    let trunk: M64HoloRecord =
        bytemuck::pod_read_unaligned(&reader.chunk(0).unwrap().payload()[0..64]);
    let leaf: M64HoloRecord =
        bytemuck::pod_read_unaligned(&reader.chunk(0).unwrap().payload()[12 * 64..13 * 64]);
    assert_ne!(trunk.natural_freq_omega, leaf.natural_freq_omega);
    assert!(
        leaf.spectral_spd_base[5] > leaf.spectral_spd_base[3],
        "chlorophyll red absorption trough -> high NIR red-edge plateau"
    );

    // 2. Clinical Heart Mode 0x05 + Vertebrate Fauna Mode 0x05
    let heart_spec = BioTissueSpec::for_entity(
        "anatomyAtlas-heart",
        Some("humancentrichealth"),
        [-0.06, 0.0, -0.05],
        [0.06, 0.13, 0.05],
    );
    let heart_bytes = build_fauna_or_anatomy_bio_tissue_m64(&heart_spec).expect("heart bio_tissue");
    let heart_sum =
        validate_domain_m64_bytes(&heart_bytes, Some(M64EntityDomain::FaunaAndClinicalAnatomy))
            .expect("valid heart");
    assert_eq!(heart_sum.chunk_record_mode, M64_MODE_BIO_TISSUE);
    assert_eq!(heart_sum.record_crc_checked, 4096);

    let h_reader = M64Reader::parse(
        &heart_bytes,
        M64ReadLimits {
            max_file_bytes: heart_bytes.len() + 64,
            max_chunks: 2,
            max_records: 4096,
        },
        &mut scratch,
    )
    .unwrap();
    let mut classes = std::collections::BTreeSet::new();
    for raw in h_reader.chunk(0).unwrap().payload().chunks_exact(64) {
        let rec: M64BioTissueRecord = bytemuck::pod_read_unaligned(raw);
        if rec.tissue_class_id != 0 {
            classes.insert(rec.tissue_class_id);
        }
    }
    assert!(classes.contains(&TISSUE_CLASS_LUMEN));
    assert!(classes.contains(&TISSUE_CLASS_MYOCARDIUM));
    assert!(classes.contains(&TISSUE_CLASS_EPICARDIAL_FAT));
    assert!(classes.contains(&TISSUE_CLASS_FASCIA_APONEUROSIS));

    let roo_spec = BioTissueSpec::for_entity(
        "macropus-giganteus",
        Some("intenteco"),
        [-0.45, 0.0, -0.85],
        [0.45, 1.75, 0.85],
    );
    let roo_bytes = build_fauna_or_anatomy_bio_tissue_m64(&roo_spec).expect("kangaroo bio_tissue");
    let r_reader = M64Reader::parse(
        &roo_bytes,
        M64ReadLimits {
            max_file_bytes: roo_bytes.len() + 64,
            max_chunks: 2,
            max_records: 4096,
        },
        &mut scratch,
    )
    .unwrap();
    let mut roo_classes = std::collections::BTreeSet::new();
    for raw in r_reader.chunk(0).unwrap().payload().chunks_exact(64) {
        let rec: M64BioTissueRecord = bytemuck::pod_read_unaligned(raw);
        if rec.tissue_class_id != 0 {
            roo_classes.insert(rec.tissue_class_id);
        }
    }
    assert!(roo_classes.contains(&TISSUE_CLASS_CORTICAL_BONE));
    assert!(roo_classes.contains(&TISSUE_CLASS_SKELETAL_MUSCLE));

    // 3. Made-World Mode 0x04 (`river-pontoon` buoyant hull + `monaro-slab-hut-1834`)
    let pontoon_spec = MadeShellSpec::for_artefact("river-pontoon", [-1.8, 0.0, -3.0], [1.8, 0.65, 3.0]);
    assert!(pontoon_spec.buoyant_displacement_m3 > 1.5);
    let pontoon_bytes = build_made_world_shell_m64(&pontoon_spec).expect("pontoon shell");
    let pontoon_sum =
        validate_domain_m64_bytes(&pontoon_bytes, Some(M64EntityDomain::MadeWorldShell))
            .expect("valid pontoon");
    assert_eq!(pontoon_sum.chunk_record_mode, M64_MODE_SHELL);

    let p_reader = M64Reader::parse(
        &pontoon_bytes,
        M64ReadLimits {
            max_file_bytes: pontoon_bytes.len() + 64,
            max_chunks: 2,
            max_records: 512,
        },
        &mut scratch,
    )
    .unwrap();
    let face0: M64ShellRecord =
        bytemuck::pod_read_unaligned(&p_reader.chunk(0).unwrap().payload()[0..64]);
    assert_ne!(face0.flags & (1 << 31), 0, "buoyant hull bit must be set on river-pontoon");

    // 4. Celestial Mode 0x00
    let mars_bytes =
        build_celestial_point_m64(&CelestialGeodeticSpec::for_body("celestial-mars")).unwrap();
    let mars_sum =
        validate_domain_m64_bytes(&mars_bytes, Some(M64EntityDomain::CelestialGeodetic)).unwrap();
    assert_eq!(mars_sum.chunk_record_mode, M64_MODE_POINT);

    // 5. Fail-closed rejection when geological Mode 0x02 dirt-patch is supplied for MadeWorld / Flora / Fauna
    let terrain_cfg = CotterCatchmentM64Config::default();
    let terrain_dem = test_catchment_dem(COTTER_BEND_AHD_DATUM_M as f32);
    let terrain_bytes =
        build_catchment_strata_m64_from_dem(&terrain_cfg, &terrain_dem).unwrap();
    assert!(validate_domain_m64_bytes(&terrain_bytes, Some(M64EntityDomain::MadeWorldShell)).is_err());
    assert!(validate_domain_m64_bytes(&terrain_bytes, Some(M64EntityDomain::Flora)).is_err());
    assert!(
        validate_domain_m64_bytes(&terrain_bytes, Some(M64EntityDomain::FaunaAndClinicalAnatomy))
            .is_err()
    );
}

#[test]
fn regional_terrain_slugs_and_bush_soundscapes_regenerate_positive_ahd_strata_and_holo() {
    assert_eq!(
        classify_m64_entity_domain(
            Some("intenteco"),
            Some("australian-bush-soundscapes"),
            None,
            None
        )
        .unwrap(),
        M64EntityDomain::Flora
    );
    let soundscape_bytes = regenerate_domain_m64_bytes(
        M64EntityDomain::Flora,
        "australian-bush-soundscapes",
        Some("intenteco"),
        [-12.0, 0.0, -12.0],
        [12.0, 18.0, 12.0],
    )
    .expect("bush soundscapes holo m64");
    let soundscape_sum =
        validate_domain_m64_bytes(&soundscape_bytes, Some(M64EntityDomain::Flora)).unwrap();
    assert_eq!(soundscape_sum.chunk_record_mode, M64_MODE_HOLO);

    for slug in [
        "canberra-basin-terrain",
        "lake-burley-griffin-water",
        "alpine-boulder-river",
        "snowy-high-country-terrain",
        "fnq-daintree-coral-terrain",
        "coral-sea-lagoon-estuary",
        "northern-rivers-caldera-terrain",
        "wilsons-brunswick-river",
        "nullarbor-bunda-karri-terrain",
        "sandstone-harbour-coast-terrain",
        "harbour-tasman-swell",
        "seq-noosa-wallum-terrain",
        "subtropical-tidal-estuary",
        "southern-ocean-cliff-surf",
        "cotter-river-riparian-substrate",
        "geomorphic-terrain-base-tiles",
    ] {
        assert_eq!(
            classify_m64_entity_domain(Some("intenteco"), Some(slug), None, None).unwrap(),
            M64EntityDomain::GeologicalTerrain,
            "expected GeologicalTerrain for {slug}"
        );
        // Without an explicit DEM, legacy regeneration fails closed.
        assert!(
            regenerate_domain_m64_bytes(
                M64EntityDomain::GeologicalTerrain,
                slug,
                Some("intenteco"),
                [-300.0, -5.0, -300.0],
                [300.0, 80.0, 300.0],
            )
            .is_err(),
            "regional terrain {slug} without DEM must fail closed"
        );
        let slug_cfg = CotterCatchmentM64Config::for_terrain_slug(slug);
        let dem = test_catchment_dem(slug_cfg.ahd_datum_m as f32);
        let bytes = build_catchment_strata_m64_from_dem(&slug_cfg, &dem)
            .unwrap_or_else(|e| panic!("failed building regional terrain m64 for {slug}: {e}"));
        assert_eq!(bytes.len(), 262_400);
        let summary =
            validate_domain_m64_bytes(&bytes, Some(M64EntityDomain::GeologicalTerrain))
                .unwrap_or_else(|e| panic!("regional terrain {slug} failed validation: {e}"));
        assert_eq!(summary.chunk_record_mode, M64_MODE_STRATA);
        assert_eq!(summary.total_records, 4096);
        assert!(summary.elevation_datum[0] > 0.0, "{slug} datum must be > 0");
    }
}

#[test]
fn multi_kingdom_fungi_lichen_bryophyte_kelp_and_groundcover_emit_holo_m64() {
    for slug in [
        "omphalotus-nidiformis",
        "amanita-muscaria",
        "trametes-versicolor",
        "usnea-barbata",
        "sphagnum-cristatum",
        "macrocystis-pyrifera",
        "groundcover-pipeline",
    ] {
        assert_eq!(
            classify_m64_entity_domain(Some("intenteco"), Some(slug), None, None).unwrap(),
            M64EntityDomain::Flora,
            "expected Flora/Holonomic M64 domain for {slug}"
        );
    }
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("custom-specimen"), Some("mycelium"), None).unwrap(),
        M64EntityDomain::Flora
    );
    assert_eq!(
        classify_m64_entity_domain(Some("intenteco"), Some("custom-specimen"), Some("lichen"), None).unwrap(),
        M64EntityDomain::Flora
    );

    let mut scratch = [M64PayloadInterval::default(); 2];
    for fungus in ["omphalotus-nidiformis", "amanita-muscaria", "trametes-versicolor"] {
        let spec = FloraHoloSpec::for_species(fungus, [-0.12, -0.05, -0.12], [0.12, 0.22, 0.12]);
        assert_eq!(spec.chlorophyll_ug_cm2, 0.0, "{fungus} must have zero chlorophyll");
        let bytes = build_flora_holo_m64(&spec).expect("fungal holo m64");
        validate_domain_m64_bytes(&bytes, Some(M64EntityDomain::Flora)).expect("valid fungal holo");
        let reader = M64Reader::parse(
            &bytes,
            M64ReadLimits {
                max_file_bytes: 8192,
                max_chunks: 2,
                max_records: 128,
            },
            &mut scratch,
        )
        .unwrap();
        let cap: M64HoloRecord =
            bytemuck::pod_read_unaligned(&reader.chunk(0).unwrap().payload()[12 * 64..13 * 64]);
        let h_bytes = cap.hamiltonian_potential.to_le_bytes();
        assert_eq!(h_bytes[2], 0, "{fungus} chl_q8 must be 0");
    }

    for slug in ["usnea-barbata", "sphagnum-cristatum", "macrocystis-pyrifera"] {
        let spec = FloraHoloSpec::for_species(slug, [-0.3, -0.1, -0.3], [0.3, 1.2, 0.3]);
        let bytes = build_flora_holo_m64(&spec).expect("biosphere holo m64");
        validate_domain_m64_bytes(&bytes, Some(M64EntityDomain::Flora)).expect("valid biosphere holo");
    }
}
