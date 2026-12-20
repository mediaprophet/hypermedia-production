//! Unit tests for WP-SOTA-13 SVT KTX2 v2.0 pyramids, lossless 16-bit OpenEXR 2.0,
//! canonical MaterialDagRecipe Master preservation, and zero-seam O(tile_size^2) cooking.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::svt_dag_cook::{
    cook_dag_tile, cook_exr_16bit_layer, cook_svt_ktx2_pyramid, SvtPbrChannel, SvtTileRequest,
};
use super::svt_dag_recipe::{DagNodeSpec, HardwareDensityTier, MaterialDagRecipe, MATERIAL_DAG_SCHEMA_V1};
use super::svt_exr::{decode_openexr2_rgba16f, encode_openexr2_rgba16f, f16_bits_to_f32, f32_to_f16_bits};
use super::svt_ktx2::{
    decode_and_validate_svt_ktx2, encode_svt_ktx2, mip_chain_dimensions, SvtKtx2Metadata,
    VK_FORMAT_R8G8B8A8_SRGB,
};
use crate::{AssetHost, AssetWorkspace, ToolLimits};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn sample_granite_recipe(udim_cols: u32, udim_rows: u32) -> MaterialDagRecipe {
    let mut nodes = Vec::new();
    nodes.push(DagNodeSpec {
        id: "macro_noise".into(),
        op: "noise_perlin".into(),
        params: BTreeMap::from([("scale".into(), json!(4)), ("octaves".into(), json!(12))]),
        inputs: vec![],
    });
    nodes.push(DagNodeSpec {
        id: "cells".into(),
        op: "noise_voronoi".into(),
        params: BTreeMap::from([("scale".into(), json!(8))]),
        inputs: vec![],
    });
    nodes.push(DagNodeSpec {
        id: "height_mix".into(),
        op: "blend".into(),
        params: BTreeMap::from([("mode".into(), json!("multiply")), ("opacity".into(), json!(0.65))]),
        inputs: vec!["macro_noise".into(), "cells".into()],
    });
    nodes.push(DagNodeSpec {
        id: "warped".into(),
        op: "warp".into(),
        params: BTreeMap::from([("intensity".into(), json!(0.03))]),
        inputs: vec!["height_mix".into(), "macro_noise".into()],
    });
    nodes.push(DagNodeSpec {
        id: "albedo_col".into(),
        op: "gradient_map".into(),
        params: BTreeMap::from([
            ("low_color".into(), json!([0.14, 0.13, 0.12, 1.0])),
            ("high_color".into(), json!([0.78, 0.75, 0.70, 1.0])),
        ]),
        inputs: vec!["warped".into()],
    });
    nodes.push(DagNodeSpec {
        id: "nrm_node".into(),
        op: "normal".into(),
        params: BTreeMap::from([("intensity".into(), json!(3.5))]),
        inputs: vec!["warped".into()],
    });
    nodes.push(DagNodeSpec {
        id: "rough_node".into(),
        op: "levels".into(),
        params: BTreeMap::from([("out_low".into(), json!(0.65)), ("out_high".into(), json!(0.92))]),
        inputs: vec!["warped".into()],
    });
    nodes.push(DagNodeSpec {
        id: "ao_node".into(),
        op: "levels".into(),
        params: BTreeMap::from([("out_low".into(), json!(0.55)), ("out_high".into(), json!(1.0))]),
        inputs: vec!["warped".into()],
    });

    MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 1337,
        normal_convention: "opengl".into(),
        udim_cols,
        udim_rows,
        params: BTreeMap::new(),
        nodes,
        channel_bindings: BTreeMap::from([
            ("albedo".into(), "albedo_col".into()),
            ("normal".into(), "nrm_node".into()),
            ("height".into(), "warped".into()),
            ("roughness".into(), "rough_node".into()),
            ("ao".into(), "ao_node".into()),
        ]),
    }
}

#[test]
fn svt_ktx2_roundtrip_and_fail_closed_validation() {
    let dims = mip_chain_dimensions(64, 64);
    assert_eq!(dims.len(), 7); // 64, 32, 16, 8, 4, 2, 1
    let mips: Vec<Vec<u8>> = dims
        .iter()
        .map(|&(w, h)| vec![0xAAu8; (w * h * 4) as usize])
        .collect();
    let meta = SvtKtx2Metadata {
        vk_format: VK_FORMAT_R8G8B8A8_SRGB,
        base_width: 64,
        base_height: 64,
        tile_size: 128,
        virtual_width: 64,
        virtual_height: 64,
        udim_cols: 2,
        udim_rows: 2,
        target_virtual_width: Some(16_384),
        target_virtual_height: Some(16_384),
        tier_profile: "H5:UASTC".into(),
        dag_sha256: Some("0".repeat(64)),
        channel: Some("albedo".into()),
    };
    let bytes = encode_svt_ktx2(&meta, &mips).expect("encode KTX2");
    let info = decode_and_validate_svt_ktx2(&bytes).expect("decode KTX2");
    assert_eq!(info.pixel_width, 64);
    assert_eq!(info.pixel_height, 64);
    assert_eq!(info.level_count, 7);
    assert_eq!(info.tile_size, 128);
    assert_eq!(info.virtual_width, 64);
    assert_eq!(info.virtual_height, 64);
    assert_eq!(info.udim_cols, 2);
    assert_eq!(info.udim_rows, 2);
    assert_eq!(
        info.kvd.get("qualia.svt.target_virtual_width").map(String::as_str),
        Some("16384")
    );

    // Fail-closed on corrupted magic and truncated payload.
    let mut bad_magic = bytes.clone();
    bad_magic[0] ^= 0xFF;
    assert!(decode_and_validate_svt_ktx2(&bad_magic).is_err());
    assert!(decode_and_validate_svt_ktx2(&bytes[..bytes.len() - 32]).is_err());
}

#[test]
fn openexr2_rgba16f_roundtrip_and_fail_closed_validation() {
    let samples = [0.0f32, 0.125, 0.5, 1.0, 2.75, 18.5, -0.25];
    for s in samples {
        let rt = f16_bits_to_f32(f32_to_f16_bits(s));
        assert!((rt - s).abs() < 1e-2, "f16 roundtrip failed for {s}: got {rt}");
    }
    let px = vec![
        [0.125, 0.5, 1.25, 0.75],
        [2.5, 0.0, 0.25, 1.0],
        [0.0, 0.75, 0.5, 0.25],
        [4.0, 2.0, 1.0, 0.5],
    ];
    let exr = encode_openexr2_rgba16f(2, 2, &px).expect("encode EXR");
    let decoded = decode_openexr2_rgba16f(&exr).expect("decode EXR");
    assert_eq!(decoded.width, 2);
    assert_eq!(decoded.height, 2);
    for (a, b) in px.iter().zip(decoded.pixels.iter()) {
        for c in 0..4 {
            assert!((a[c] - b[c]).abs() < 1e-3);
        }
    }
    let mut bad = exr.clone();
    bad[1] = 0x00;
    assert!(decode_openexr2_rgba16f(&bad).is_err());
}

#[test]
fn material_dag_recipe_canonical_determinism_and_cycle_rejection() {
    let r1 = sample_granite_recipe(1, 1);
    let mut r2 = r1.clone();
    r2.nodes.reverse();
    assert_eq!(r1.to_canonical_json_bytes().unwrap(), r2.to_canonical_json_bytes().unwrap());
    assert_eq!(r1.sha256_hex().unwrap(), r2.sha256_hex().unwrap());

    let parsed = MaterialDagRecipe::from_canonical_json_bytes(&r1.to_canonical_json_bytes().unwrap())
        .expect("parse canonical recipe");
    assert_eq!(parsed.sha256_hex().unwrap(), r1.sha256_hex().unwrap());

    // Cycle must fail closed.
    let cyclic = MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 1,
        normal_convention: "opengl".into(),
        udim_cols: 1,
        udim_rows: 1,
        params: BTreeMap::new(),
        nodes: vec![
            DagNodeSpec { id: "a".into(), op: "levels".into(), params: BTreeMap::new(), inputs: vec!["b".into()] },
            DagNodeSpec { id: "b".into(), op: "levels".into(), params: BTreeMap::new(), inputs: vec!["a".into()] },
        ],
        channel_bindings: BTreeMap::new(),
    };
    assert!(cyclic.validate().is_err());
}

#[test]
fn zero_seam_tile_continuity_across_512_to_16384_and_udim() {
    let recipe = sample_granite_recipe(2, 2);
    let tile_size = 64u32;

    for res in [512u32, 2048, 4096, 8192, 16_384] {
        let t00 = cook_dag_tile(
            &recipe,
            &SvtTileRequest {
                virtual_width: res,
                virtual_height: res,
                mip: 0,
                tile_x: 0,
                tile_y: 0,
                tile_size,
                udim_u: 0,
                udim_v: 0,
            },
        )
        .expect("tile (0,0)");
        let t10 = cook_dag_tile(
            &recipe,
            &SvtTileRequest {
                virtual_width: res,
                virtual_height: res,
                mip: 0,
                tile_x: 1,
                tile_y: 0,
                tile_size,
                udim_u: 0,
                udim_v: 0,
            },
        )
        .expect("tile (1,0)");
        let t01 = cook_dag_tile(
            &recipe,
            &SvtTileRequest {
                virtual_width: res,
                virtual_height: res,
                mip: 0,
                tile_x: 0,
                tile_y: 1,
                tile_size,
                udim_u: 0,
                udim_v: 0,
            },
        )
        .expect("tile (0,1)");

        // Compare stitched (t00 | t10) against a single double-wide 128x128 tile covering BOTH!
        let combined = cook_dag_tile(
            &recipe,
            &SvtTileRequest {
                virtual_width: res,
                virtual_height: res,
                mip: 0,
                tile_x: 0,
                tile_y: 0,
                tile_size: tile_size * 2,
                udim_u: 0,
                udim_v: 0,
            },
        )
        .expect("combined 2x2 tile");

        // Every pixel across horizontal seam (x = tile_size-1 | tile_size) and vertical seam
        // (y = tile_size-1 | tile_size) MUST be bit-identical to the un-tiled reference!
        let w2 = (tile_size * 2) as usize;
        let w1 = tile_size as usize;
        for y in 0..w1 {
            for x in 0..w1 {
                assert_eq!(t00.albedo_rgba8[y * w1 + x], combined.albedo_rgba8[y * w2 + x]);
                assert_eq!(t10.albedo_rgba8[y * w1 + x], combined.albedo_rgba8[y * w2 + (w1 + x)]);
                assert_eq!(t01.albedo_rgba8[y * w1 + x], combined.albedo_rgba8[(w1 + y) * w2 + x]);
                assert_eq!(
                    t00.normal_height_rgba8[y * w1 + x],
                    combined.normal_height_rgba8[y * w2 + x]
                );
                assert_eq!(
                    t10.normal_height_rgba8[y * w1 + x],
                    combined.normal_height_rgba8[y * w2 + (w1 + x)]
                );
                assert_eq!(t10.orm_rgba8[y * w1 + x], combined.orm_rgba8[y * w2 + (w1 + x)]);
            }
        }
        // Verify height is faithfully packed into normal_height.a (`MAT5_FLAG_NORMAL_ALPHA_HEIGHT`)
        // and carries real micro-height variation even in a 64x64 slice of a 16384^2 virtual texture.
        let min_a = t00.normal_height_rgba8.iter().map(|p| p[3]).min().unwrap();
        let max_a = t00.normal_height_rgba8.iter().map(|p| p[3]).max().unwrap();
        assert!(max_a > min_a, "height must vary in normal_height.a at {res} (range {min_a}..={max_a})");
        for (nh, lin) in t00.normal_height_rgba8.iter().zip(t00.linear_hdr_rgba.iter()) {
            let expected = (lin[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            assert_eq!(nh[3], expected, "normal_height.a must exactly pack linear height at {res}");
        }
    }

    // Verify UDIM (1, 0) produces distinct tile content from UDIM (0, 0) at 16384^2.
    let u0 = cook_dag_tile(
        &recipe,
        &SvtTileRequest {
            virtual_width: 16_384,
            virtual_height: 16_384,
            mip: 0,
            tile_x: 0,
            tile_y: 0,
            tile_size: 64,
            udim_u: 0,
            udim_v: 0,
        },
    )
    .unwrap();
    let u1 = cook_dag_tile(
        &recipe,
        &SvtTileRequest {
            virtual_width: 16_384,
            virtual_height: 16_384,
            mip: 0,
            tile_x: 0,
            tile_y: 0,
            tile_size: 64,
            udim_u: 1,
            udim_v: 0,
        },
    )
    .unwrap();
    assert_ne!(u0.albedo_rgba8, u1.albedo_rgba8);
}

#[test]
fn vibe_cook_material_graph_emits_master_dag_svt_ktx2_exr_and_16k_tile() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    let graph = Value::Record(BTreeMap::from([(
        "nodes".into(),
        Value::List(vec![
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("n1".into())),
                ("op".into(), Value::String("noise_perlin".into())),
                (
                    "params".into(),
                    Value::Record(BTreeMap::from([
                        ("scale".into(), Value::U64(4)),
                        ("octaves".into(), Value::U64(10)),
                    ])),
                ),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("nrm".into())),
                ("op".into(), Value::String("normal".into())),
                ("inputs".into(), Value::List(vec![Value::String("n1".into())])),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("out_albedo".into())),
                ("op".into(), Value::String("output".into())),
                ("inputs".into(), Value::List(vec![Value::String("n1".into())])),
                ("params".into(), Value::Record(BTreeMap::from([("usage".into(), Value::String("albedo".into()))]))),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("out_normal".into())),
                ("op".into(), Value::String("output".into())),
                ("inputs".into(), Value::List(vec![Value::String("nrm".into())])),
                ("params".into(), Value::Record(BTreeMap::from([("usage".into(), Value::String("normal".into()))]))),
            ])),
        ]),
    )]));

    // 1. Phone H0 preview cook preserving Master DAG + SVT KTX2 pyramids + 16-bit EXR.
    let h0 = host
        .invoke(
            "hypermedia.surface.cook_material_graph",
            &Value::Record(BTreeMap::from([
                ("graph".into(), graph.clone()),
                ("resolution".into(), Value::U64(64)),
                ("seed".into(), Value::U64(99)),
                ("preserve_dag_recipe".into(), Value::Bool(true)),
                ("emit_svt_pyramid".into(), Value::Bool(true)),
                ("emit_exr_16bit".into(), Value::Bool(true)),
                ("svt_virtual_width".into(), Value::U64(4096)),
                ("svt_virtual_height".into(), Value::U64(4096)),
                ("svt_tier_profile".into(), Value::String(HardwareDensityTier::H3.tier_profile().into())),
            ])),
        )
        .expect("H0 cook with SVT/EXR/DAG");
    let Value::Record(h0_rec) = &h0 else { panic!("expected record") };
    let h0_sha = match h0_rec.get("dag_sha256") {
        Some(Value::String(s)) => s.clone(),
        _ => panic!("missing dag_sha256"),
    };
    let deps = match h0_rec.get("dependencies") {
        Some(Value::List(d)) => d,
        _ => panic!("missing dependencies"),
    };
    // 1 DAG JSON + 3 SVT KTX2 pyramids (albedo/normal_height/orm) + 1 EXR = 5 dependencies
    assert_eq!(deps.len(), 5);

    // 2. Cinema H5 16384^2 tile cook of the EXACT SAME graph -> IDENTICAL Master DAG SHA-256!
    let h5 = host
        .invoke(
            "hypermedia.surface.cook_material_graph",
            &Value::Record(BTreeMap::from([
                ("graph".into(), graph),
                ("seed".into(), Value::U64(99)),
                ("preserve_dag_recipe".into(), Value::Bool(true)),
                ("emit_exr_16bit".into(), Value::Bool(true)),
                (
                    "tile_request".into(),
                    Value::Record(BTreeMap::from([
                        ("virtual_width".into(), Value::U64(16_384)),
                        ("virtual_height".into(), Value::U64(16_384)),
                        ("mip".into(), Value::U64(0)),
                        ("tile_x".into(), Value::U64(3)),
                        ("tile_y".into(), Value::U64(5)),
                        ("tile_size".into(), Value::U64(64)),
                    ])),
                ),
            ])),
        )
        .expect("H5 16K tile cook");
    let Value::Record(h5_rec) = &h5 else { panic!("expected record") };
    let h5_sha = match h5_rec.get("dag_sha256") {
        Some(Value::String(s)) => s.clone(),
        _ => panic!("missing dag_sha256"),
    };
    assert_eq!(h0_sha, h5_sha, "H0 and H5 cooks MUST share identical Master DAG SHA-256");

    // 3. Direct pyramid + EXR helpers produce etalon-compatible files.
    let recipe = sample_granite_recipe(1, 1);
    let ktx = cook_svt_ktx2_pyramid(&recipe, 64, 4096, 4096, 64, "H3:BC7", SvtPbrChannel::NormalHeight)
        .expect("cook KTX2 pyramid");
    let kinfo = decode_and_validate_svt_ktx2(&ktx).expect("validate KTX2 pyramid");
    assert_eq!(kinfo.pixel_width, 64);
    assert_eq!(kinfo.virtual_width, 64);
    assert_eq!(
        kinfo.kvd.get("qualia.svt.target_virtual_width").map(String::as_str),
        Some("4096")
    );
    assert_eq!(kinfo.kvd.get("qualia.svt.channel").map(String::as_str), Some("normal_height"));

    let exr = cook_exr_16bit_layer(&recipe, 64, 64, 64, 0, 0).expect("cook EXR");
    let decoded_exr = decode_openexr2_rgba16f(&exr).expect("decode EXR");
    assert_eq!((decoded_exr.width, decoded_exr.height), (64, 64));
}
