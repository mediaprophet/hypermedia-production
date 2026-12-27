//! WP-SOTA-19 Phase 2 — Unit, Integration & Adversarial Negative Tests (RAII Tempdirs).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::catalog::{
    load_ecopunk_hero_catalog, parse_maturity_block, req_f32, req_f32_arr,
    scan_prohibited_vocabulary, validate_hero_material, DEFAULT_ECOPUNK_FAMILIES,
    MIN_HERO_MATERIALS,
};
use super::compiler::{
    compile_hero_material_batch, compile_hero_material_to_hmc, compile_phase3_vertical_slice_hmc,
    FrozenCohortDescriptor, HeroCompileOptions,
};
use super::yaml_lite::parse_q42_yaml;
use crate::surface_procedural_and_bake::hmc_chronicle_packager::{
    CHRONICLE_PROVENANCE_ENTRY_KEY, PC_PAYDOWN_PROVENANCE_TAG,
};
use crate::surface_procedural_and_bake::svt_dag_recipe::HardwareDensityTier;
use crate::surface_procedural_and_bake::svt_exr::decode_openexr2_rgba16f;
use crate::surface_procedural_and_bake::svt_ktx2::decode_and_validate_svt_ktx2;
use qualia_core_db::bundle::{
    read_ontological_index_via_range, BundleReader, CommonsMaturityTier, CountingByteRangeReader,
    BUNDLE_PAGE_ALIGN_4096,
};
use qualia_core_db::container_10d::{
    decode_mat5_matter_emf_sidecar_into, Mat5MatterEmfBinding, Matter64Record,
    SpectralOpticalBands,
};
use qualia_core_db::render::asset_package::resolve_hmc_texture_resource;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

/// RAII temporary directory removed automatically on drop (zero leftover test artifacts).
struct TempDirGuard(PathBuf);

impl TempDirGuard {
    fn new(tag: &str) -> Self {
        let seq = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "wp_sota_19_{tag}_{}_{}_{}",
            std::process::id(),
            seq,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("create RAII temp dir");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ecopunk_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("ecopunk");
    assert!(
        root.join("materials").join("families").is_dir(),
        "Expected sibling ecopunk repo at {}",
        root.display()
    );
    root
}

#[test]
fn loads_and_validates_all_32_ecopunk_hero_materials_and_exact_family_counts() {
    let catalog = load_ecopunk_hero_catalog(&ecopunk_root()).expect("load 32 hero materials");
    assert!(catalog.materials.len() >= MIN_HERO_MATERIALS);
    assert_eq!(catalog.materials.len(), 32);
    assert_eq!(catalog.family_counts.len(), DEFAULT_ECOPUNK_FAMILIES.len());

    assert_eq!(catalog.family_counts.get("barks"), Some(&4));
    assert_eq!(catalog.family_counts.get("lithology_stone"), Some(&5));
    assert_eq!(catalog.family_counts.get("litter_soil"), Some(&4));
    assert_eq!(catalog.family_counts.get("foliage_flora"), Some(&4));
    assert_eq!(catalog.family_counts.get("water_ice"), Some(&3));
    assert_eq!(catalog.family_counts.get("timber_natural_fibers"), Some(&4));
    assert_eq!(catalog.family_counts.get("architectural_glass_metals"), Some(&8));

    let m1_count = catalog
        .materials
        .iter()
        .filter(|m| m.maturity.maturity_tier == CommonsMaturityTier::M1StructurallyAndCohortParameterized)
        .count();
    let m2_count = catalog
        .materials
        .iter()
        .filter(|m| m.maturity.maturity_tier == CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled)
        .count();
    assert_eq!(m1_count, 16);
    assert_eq!(m2_count, 16);

    // Every single material carries valid PC-PAYDOWN-1.0 ODRL and zero static loops.
    for mat in &catalog.materials {
        assert_eq!(mat.licensing_odrl.licence_class, PC_PAYDOWN_PROVENANCE_TAG);
        assert!(mat.licensing_odrl.perpetual_fees_prohibited);
        assert!(mat.licensing_odrl.free_for_natural_persons);
        assert!(mat.dag_qac_profile.qac_acoustic_profile.static_audio_loop_prohibited);
    }
}

#[test]
fn batch_compiles_all_7_families_and_full_32_manifest_with_immutable_master_and_range_read() {
    let catalog = load_ecopunk_hero_catalog(&ecopunk_root()).expect("load catalog");
    let tmp = TempDirGuard::new("batch_7_families");

    // Representative hero materials spanning all 7 families (including Black/White thermal pair).
    let representatives = [
        "eucalyptus_viminalis_ribbed_bark",
        "cotter_granodiorite_weathered",
        "eucalypt_dry_leaf_litter",
        "eucalyptus_glaucous_leaf_saponin",
        "clear_freshwater_river",
        "seasoned_ironbark_timber",
        "carbon_black_enamel_panel",
        "titanium_white_enamel_panel",
    ];

    let batch = compile_hero_material_batch(
        &catalog,
        Some(&representatives),
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H3),
    )
    .expect("compile representative batch");

    assert_eq!(batch.compiled_materials.len(), representatives.len());

    // Verify full 32-material manifest JSON integrity.
    let manifest_val: serde_json::Value =
        serde_json::from_slice(&batch.catalog_manifest_json).expect("parse batch manifest");
    assert_eq!(manifest_val["total_catalog_materials"], 32);
    assert_eq!(manifest_val["compiled_count"], representatives.len());
    assert_eq!(manifest_val["licence_class"], PC_PAYDOWN_PROVENANCE_TAG);
    assert_eq!(manifest_val["materials"].as_array().unwrap().len(), 32);

    // Write each compiled .hmc to RAII tempdir and verify header-first byte-range readback,
    // 4 KB alignment, content-addressed resolve_hmc_texture_resource, KTX2 SVT validity,
    // MM64 round-trip, and PC-PAYDOWN-1.0 provenance.
    for compiled in &batch.compiled_materials {
        let out_path = tmp.path().join(format!("{}.hmc", compiled.material_id));
        std::fs::write(&out_path, &compiled.packed_hmc.bundle_bytes).expect("write hmc");
        let on_disk = std::fs::read(&out_path).expect("read hmc");

        // Header-first byte-range OntologicalIndex readback (hmc_ontological_index_range_read parity).
        let mut counting = CountingByteRangeReader::new(on_disk.as_slice());
        let range_read =
            read_ontological_index_via_range(&mut counting, 32_768).expect("range read index");
        assert!(
            counting.bytes_read() < on_disk.len() as u64,
            "Range read should not fetch entire .hmc bundle for {}",
            compiled.material_id
        );
        assert_eq!(range_read.index.tier_chunk_table.len(), 1);
        assert_eq!(
            range_read.index.tier_chunk_table[0].byte_offset % BUNDLE_PAGE_ALIGN_4096 as u64,
            0
        );

        let reader = BundleReader::parse(&on_disk).expect("parse QBDL bundle");
        let prov: serde_json::Value = serde_json::from_slice(
            reader
                .get(CHRONICLE_PROVENANCE_ENTRY_KEY)
                .expect("chronicle provenance"),
        )
        .expect("parse provenance json");
        assert_eq!(prov["licence_profile"], PC_PAYDOWN_PROVENANCE_TAG);

        // Verify canonical content-addressed texture resolution via `resolve_hmc_texture_resource`.
        let albedo_res = resolve_hmc_texture_resource(&reader, &compiled.albedo_ktx2_digest)
            .expect("resolve albedo ktx2 by digest");
        let normal_res = resolve_hmc_texture_resource(&reader, &compiled.normal_height_ktx2_digest)
            .expect("resolve normal_height ktx2 by digest");
        let orm_res = resolve_hmc_texture_resource(&reader, &compiled.orm_ktx2_digest)
            .expect("resolve orm ktx2 by digest");

        let ktx_info = decode_and_validate_svt_ktx2(albedo_res.bytes).expect("valid albedo ktx2");
        assert_eq!(ktx_info.pixel_width, 64);
        assert_eq!(
            ktx_info.kvd.get("qualia.svt.dag_sha256").map(String::as_str),
            Some(compiled.master_dag_sha256.as_str())
        );
        decode_and_validate_svt_ktx2(normal_res.bytes).expect("valid normal_height ktx2");
        decode_and_validate_svt_ktx2(orm_res.bytes).expect("valid orm ktx2");

        // Validate binary MM64 sidecar round-trip.
        let mm64_bytes = reader
            .get(&format!("materials/mm64/{}.mm64", compiled.material_id))
            .expect("mm64 sidecar");
        let mut decoded = [compiled.mm64_binding];
        assert_eq!(
            decode_mat5_matter_emf_sidecar_into(mm64_bytes, &mut decoded).expect("decode mm64"),
            1
        );
        assert_eq!(decoded[0], compiled.mm64_binding);
    }

    // Verify Master DAG SHA-256 remains 100% immutable across H0, H3, and H5 (EXR16) cooks.
    let black = catalog.get("carbon_black_enamel_panel").unwrap();
    let h0 = compile_hero_material_to_hmc(
        black,
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H0),
    )
    .expect("compile H0");
    let h3 = compile_hero_material_to_hmc(
        black,
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H3),
    )
    .expect("compile H3");
    let h5 = compile_hero_material_to_hmc(
        black,
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H5),
    )
    .expect("compile H5");
    assert_eq!(h0.master_dag_sha256, h3.master_dag_sha256);
    assert_eq!(h3.master_dag_sha256, h5.master_dag_sha256);
    assert!(h0.exr16_digest.is_none());
    let exr_digest = h5.exr16_digest.expect("H5 EXR16 digest");
    let h5_reader = BundleReader::parse(&h5.packed_hmc.bundle_bytes).expect("parse H5 bundle");
    let exr_res = resolve_hmc_texture_resource(&h5_reader, &exr_digest)
        .expect("resolve H5 EXR16 master by digest");
    let exr_img = decode_openexr2_rgba16f(exr_res.bytes).expect("decode H5 EXR16");
    assert_eq!(exr_img.width, 64);
    assert_eq!(exr_img.height, 64);
}

#[test]
fn compiles_and_validates_phase3_reference_vertical_slice_cohorts_qac_and_thermal_mm64() {
    let catalog = load_ecopunk_hero_catalog(&ecopunk_root()).expect("load catalog");
    let tmp = TempDirGuard::new("phase3_vertical_slice");

    let compiled = compile_phase3_vertical_slice_hmc(
        &catalog,
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H3),
    )
    .expect("compile Phase 3 vertical slice");

    // 5 Eucalyptus STEM-E CohortDescriptors with strictly decreasing EI proportional to r^4.
    assert_eq!(compiled.cohort_descriptors.len(), 5);
    assert_eq!(core::mem::size_of::<FrozenCohortDescriptor>(), 32);
    for w in compiled.cohort_descriptors.windows(2) {
        assert!(w[0].flexural_rigidity_ei > w[1].flexural_rigidity_ei);
        assert!(w[0].diameter_max_m > w[1].diameter_max_m);
    }
    assert!(compiled.cohort_descriptors[0].flexural_rigidity_ei > 1.0e7);
    assert!(compiled.cohort_descriptors[4].flexural_rigidity_ei < 1.0e-3);

    // Black vs. White solar-heated & wind-cooled MM64 pair + liquid water.
    assert_eq!(compiled.thermal_mm64_bindings.len(), 3);
    let blk = compiled.thermal_mm64_bindings[0];
    let wht = compiled.thermal_mm64_bindings[1];
    let h2o = compiled.thermal_mm64_bindings[2];
    assert!((blk.emf_wave_state.solar_band_absorptance - 0.95).abs() < 0.02);
    assert!((wht.emf_wave_state.solar_band_absorptance - 0.187).abs() < 0.02);
    assert!((blk.matter64.thermal_emissivity_lwir - 0.94).abs() < 1e-4);
    assert!((wht.matter64.thermal_emissivity_lwir - 0.93).abs() < 1e-4);
    assert!((h2o.emf_wave_state.refractive_index_real - 1.333).abs() < 1e-3);

    // Verify zero static audio loops and descriptor integrity.
    let desc: serde_json::Value =
        serde_json::from_slice(&compiled.descriptor_json).expect("parse vertical slice json");
    assert_eq!(desc["cohort_count"], 5);
    assert_eq!(desc["static_loops"], 0);
    assert_eq!(desc["foliar_qac_flutter"]["static_audio_loop_prohibited"], true);

    // Write to RAII tempdir and verify range read + multi-scale Assistive Micro Lens meronymy.
    let hmc_path = tmp.path().join("phase3_reference_vertical_slice.hmc");
    std::fs::write(&hmc_path, &compiled.packed_hmc.bundle_bytes).expect("write slice hmc");
    let on_disk = std::fs::read(&hmc_path).expect("read slice hmc");

    let mut counting = CountingByteRangeReader::new(on_disk.as_slice());
    // Real KTX2 SVT texture parcels across 7 materials enlarge the QBDL footer beyond 32 KiB;
    // keep a tight 128 KiB cap (32x below the 4 MiB HMC discovery budget).
    let read = read_ontological_index_via_range(&mut counting, 131_072).expect("range read slice");
    assert_eq!(read.index.structural_cohorts.len(), 5);
    assert!(!read.index.select_meronymy_for_micro_lens(50.0).is_empty());
    assert!(!read.index.select_meronymy_for_micro_lens(2.0e-3).is_empty());
    assert!(!read.index.select_meronymy_for_micro_lens(1.0e-5).is_empty());

    // Round-trip MM64 from inside the sealed .hmc bundle.
    let reader = BundleReader::parse(&on_disk).expect("parse slice bundle");
    let mm64_in_hmc = reader
        .get("vertical_slice/thermal_benchmark.mm64")
        .expect("thermal_benchmark.mm64");
    let mut decoded = [Mat5MatterEmfBinding::from_preset(
        1,
        &qualia_core_db::container_10d::WaveMatterPreset::carbon_black_enamel_panel(),
    ); 3];
    assert_eq!(
        decode_mat5_matter_emf_sidecar_into(mm64_in_hmc, &mut decoded).expect("decode slice mm64"),
        3
    );
    assert_eq!(decoded.as_slice(), compiled.thermal_mm64_bindings.as_slice());
}

#[test]
fn adversarial_negative_gates_fail_closed_on_physics_maturity_odrl_mat5_qac_and_vocab() {
    let catalog = load_ecopunk_hero_catalog(&ecopunk_root()).expect("load catalog");
    let base = catalog.get("carbon_black_enamel_panel").unwrap();

    // 1. Energy conservation violation (rho + tau + alpha > 1.0)
    let mut bad_energy = base.clone();
    bad_energy.optical_bands = SpectralOpticalBands {
        rho_band: [0.50; 8],
        tau_band: [0.0; 8],
        alpha_band: [0.60; 8],
    };
    assert!(validate_hero_material(&bad_energy).is_err());

    // 2. M2 legacy HEX fallback violation
    let mut bad_hex = base.clone();
    bad_hex.maturity.maturity_tier = CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled;
    bad_hex.maturity.uses_legacy_hex_color_fallback = true;
    assert!(validate_hero_material(&bad_hex).is_err());

    // 3. M2 AI self-attestation violation
    let mut bad_ai = base.clone();
    bad_ai.maturity.maturity_tier = CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled;
    bad_ai.maturity.attested_solely_by_probabilistic_agent = true;
    assert!(validate_hero_material(&bad_ai).is_err());

    // 4. Missing / invalid PC-PAYDOWN-1.0 ODRL metadata
    let mut bad_odrl = base.clone();
    bad_odrl.licensing_odrl.licence_class = "PROPRIETARY-PERPETUAL".into();
    assert!(validate_hero_material(&bad_odrl).is_err());

    let mut bad_fees = base.clone();
    bad_fees.licensing_odrl.perpetual_fees_prohibited = false;
    assert!(validate_hero_material(&bad_fees).is_err());

    // 5. Unphysical negative mass_density (rho) and thermal_capacity (c_p)
    let mut bad_rho = base.clone();
    bad_rho.matter64 = Matter64Record {
        mass_density: -50.0,
        ..base.matter64
    };
    assert!(validate_hero_material(&bad_rho).is_err());

    let mut bad_cp = base.clone();
    bad_cp.matter64 = Matter64Record {
        thermal_capacity: -100.0,
        ..base.matter64
    };
    assert!(validate_hero_material(&bad_cp).is_err());

    // 6. Kirchhoff LWIR mismatch
    let mut bad_kirch = base.clone();
    bad_kirch.matter64.thermal_emissivity_lwir = 0.25;
    assert!(validate_hero_material(&bad_kirch).is_err());

    // 7. Invalid Mat5LayerParams (roughness > 1, ior < 1, conflicting height source flags)
    let mut bad_rough = base.clone();
    bad_rough.mat5.base_roughness = 1.25;
    assert!(validate_hero_material(&bad_rough).is_err());

    let mut bad_ior = base.clone();
    bad_ior.mat5.ior = 0.75;
    assert!(validate_hero_material(&bad_ior).is_err());

    let mut bad_height_flags = base.clone();
    bad_height_flags.mat5.normal_alpha_height = true;
    bad_height_flags.mat5.occlusion_red_height = true;
    assert!(validate_hero_material(&bad_height_flags).is_err());

    // 8. Invalid .qac fields (static loop, CPU readback, negative gain/Strouhal, damping drift)
    let mut bad_qac = base.clone();
    bad_qac
        .dag_qac_profile
        .qac_acoustic_profile
        .static_audio_loop_prohibited = false;
    assert!(validate_hero_material(&bad_qac).is_err());

    let mut bad_readback = base.clone();
    bad_readback
        .dag_qac_profile
        .qac_acoustic_profile
        .zero_cpu_readback_required = false;
    assert!(validate_hero_material(&bad_readback).is_err());

    let mut bad_strouhal = base.clone();
    bad_strouhal
        .dag_qac_profile
        .qac_acoustic_profile
        .strouhal_number = -0.1;
    assert!(validate_hero_material(&bad_strouhal).is_err());

    let mut bad_gain = base.clone();
    bad_gain
        .dag_qac_profile
        .qac_acoustic_profile
        .kinetic_energy_to_spl_gain = 0.0;
    assert!(validate_hero_material(&bad_gain).is_err());

    // 9. Prohibited vocabulary firewall
    assert!(scan_prohibited_vocabulary(&["self-", "sov", "ereign"].concat(), "test").is_err());
    assert!(scan_prohibited_vocabulary(&["3D ", "Asset"].concat(), "test").is_err());
    assert!(scan_prohibited_vocabulary(&["owl:same", "As"].concat(), "test").is_err());
    assert!(scan_prohibited_vocabulary(&["owl:Th", "ing"].concat(), "test").is_err());
}

#[test]
fn fail_closed_yaml_lite_f32_overflow_and_maturity_citation_parsing() {
    // Duplicate root mapping key must fail closed.
    assert!(parse_q42_yaml("a: 1\na: 2\n").is_err());

    // Duplicate sequence inline-mapping key must fail closed.
    assert!(parse_q42_yaml("items:\n  - id: 1\n    id: 2\n").is_err());

    // Multi-document `---` stream must fail closed.
    assert!(parse_q42_yaml("---\na: 1\n---\nb: 2\n").is_err());

    // Trailing content after `...` document end must fail closed.
    assert!(parse_q42_yaml("a: 1\n...\nb: 2\n").is_err());

    // Unclosed `[...`, unclosed quotes, and unsupported `{...}` flow maps must fail closed.
    assert!(parse_q42_yaml("arr: [1, 2\n").is_err());
    assert!(parse_q42_yaml("s: \"unclosed\n").is_err());
    assert!(parse_q42_yaml("s: 'unclosed\n").is_err());
    assert!(parse_q42_yaml("obj: {a: 1}\n").is_err());

    // f64 > f32::MAX overflow to f32::INFINITY must fail closed in req_f32 and req_f32_arr.
    let overflow_obj = serde_json::json!({
        "big": 1.0e40_f64,
        "arr": [1.0, 1.0e40_f64, 0.0],
    });
    let map = overflow_obj.as_object().unwrap();
    assert!(req_f32(map, "big", "test").is_err());
    assert!(req_f32_arr::<3>(map, "arr", "test").is_err());

    // Non-array or non-string empirical_citations must fail closed (zero silent drops).
    let bad_cit_type = serde_json::json!({
        "maturity_tier": "M2",
        "attested_solely_by_probabilistic_agent": false,
        "uses_legacy_hex_color_fallback": false,
        "empirical_citations": "not-an-array",
    });
    assert!(parse_maturity_block(bad_cit_type.as_object().unwrap(), "test").is_err());

    let bad_cit_elem = serde_json::json!({
        "maturity_tier": "M2",
        "attested_solely_by_probabilistic_agent": false,
        "uses_legacy_hex_color_fallback": false,
        "empirical_citations": ["Valid Citation", 42],
    });
    assert!(parse_maturity_block(bad_cit_elem.as_object().unwrap(), "test").is_err());
}
