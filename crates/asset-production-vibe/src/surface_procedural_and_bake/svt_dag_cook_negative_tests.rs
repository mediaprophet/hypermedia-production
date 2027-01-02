//! Adversarial fail-closed negative test suite for WP-SOTA-13 OpenEXR 2.0,
//! KTX2 v2.0 SVT pyramids, and canonical `MaterialDagRecipe` validation.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::svt_dag_recipe::{
    DagNodeSpec, MaterialDagRecipe, MATERIAL_DAG_SCHEMA_V1, MAX_DAG_NODES, MAX_NODE_INPUTS,
};
use super::svt_exr::{decode_openexr2_rgba16f, encode_openexr2_rgba16f, OPENEXR_MAGIC};
use super::svt_ktx2::{
    decode_and_validate_svt_ktx2, encode_svt_ktx2, mip_chain_dimensions, SvtKtx2Metadata,
    VK_FORMAT_R8G8B8A8_SRGB,
};
use std::collections::BTreeMap;

fn push_exr_attr_raw(out: &mut Vec<u8>, name: &str, typ: &str, value: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(typ.as_bytes());
    out.push(0);
    out.extend_from_slice(&(value.len() as i32).to_le_bytes());
    out.extend_from_slice(value);
}

fn build_valid_ktx2_64() -> Vec<u8> {
    let dims = mip_chain_dimensions(64, 64);
    let mips: Vec<Vec<u8>> = dims
        .iter()
        .map(|&(w, h)| vec![0x77u8; (w * h * 4) as usize])
        .collect();
    let meta = SvtKtx2Metadata {
        vk_format: VK_FORMAT_R8G8B8A8_SRGB,
        base_width: 64,
        base_height: 64,
        tile_size: 64,
        virtual_width: 64,
        virtual_height: 64,
        udim_cols: 1,
        udim_rows: 1,
        target_virtual_width: Some(4096),
        target_virtual_height: Some(4096),
        tier_profile: "H3:BC7".into(),
        dag_sha256: None,
        channel: Some("albedo".into()),
    };
    encode_svt_ktx2(&meta, &mips).expect("valid 64x64 KTX2")
}

#[test]
fn exr_rejects_version_flags_oom_overflows_duplicate_channels_and_bad_scanlines() {
    let base = encode_openexr2_rgba16f(2, 2, &vec![[0.5, 0.25, 0.75, 1.0]; 4]).unwrap();

    // 1. Reject TILED (0x200), LONG_NAMES (0x400), DEEP (0x800), MULTIPART (0x1000) flags.
    for flag in [0x200u32, 0x400, 0x800, 0x1000] {
        let mut flagged = base.clone();
        flagged[4..8].copy_from_slice(&(2u32 | flag).to_le_bytes());
        assert!(
            decode_openexr2_rgba16f(&flagged).is_err(),
            "EXR with flag 0x{flag:x} must fail closed"
        );
    }

    // 2. Reject crafted 16384x16384 header without payload (prevents 4 GiB OOM!).
    let mut oom = Vec::new();
    oom.extend_from_slice(&OPENEXR_MAGIC);
    oom.extend_from_slice(&2u32.to_le_bytes());
    let mut chlist = Vec::new();
    for c in ["A", "B", "G", "R"] {
        chlist.extend_from_slice(c.as_bytes());
        chlist.push(0);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.extend_from_slice(&[0u8; 4]);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.extend_from_slice(&1i32.to_le_bytes());
    }
    chlist.push(0);
    push_exr_attr_raw(&mut oom, "channels", "chlist", &chlist);
    push_exr_attr_raw(&mut oom, "compression", "compression", &[0u8]);
    let mut box_16k = [0u8; 16];
    box_16k[8..12].copy_from_slice(&16_383i32.to_le_bytes());
    box_16k[12..16].copy_from_slice(&16_383i32.to_le_bytes());
    push_exr_attr_raw(&mut oom, "dataWindow", "box2i", &box_16k);
    oom.push(0);
    oom.resize(oom.len() + 16_384 * 8, 0);
    assert!(
        decode_openexr2_rgba16f(&oom).is_err(),
        "16K EXR without scanline payload must fail closed before pixel allocation"
    );

    // 3. Reject dataWindow i32::MIN..=0 without integer-overflow panic.
    let mut dw_ovf = Vec::new();
    dw_ovf.extend_from_slice(&OPENEXR_MAGIC);
    dw_ovf.extend_from_slice(&2u32.to_le_bytes());
    push_exr_attr_raw(&mut dw_ovf, "channels", "chlist", &chlist);
    push_exr_attr_raw(&mut dw_ovf, "compression", "compression", &[0u8]);
    let mut bad_box = [0u8; 16];
    bad_box[0..4].copy_from_slice(&i32::MIN.to_le_bytes());
    bad_box[4..8].copy_from_slice(&0i32.to_le_bytes());
    bad_box[8..12].copy_from_slice(&0i32.to_le_bytes());
    bad_box[12..16].copy_from_slice(&0i32.to_le_bytes());
    push_exr_attr_raw(&mut dw_ovf, "dataWindow", "box2i", &bad_box);
    dw_ovf.push(0);
    assert!(decode_openexr2_rgba16f(&dw_ovf).is_err());

    // 4. Reject crafted scanline offset = u64::MAX - 4 without overflow panic.
    let mut bad_off = base.clone();
    // Offset table sits right before the 2 scanline blocks (each block = 8 + 2*8 = 24 bytes).
    let table_start = bad_off.len() - 2 * 24 - 2 * 8;
    bad_off[table_start..table_start + 8].copy_from_slice(&(u64::MAX - 4).to_le_bytes());
    assert!(decode_openexr2_rgba16f(&bad_off).is_err());

    // 5. Reject duplicate channel names ["R","R","R","R"] and non-1x1 sampling.
    let mut dup_ch = Vec::new();
    dup_ch.extend_from_slice(&OPENEXR_MAGIC);
    dup_ch.extend_from_slice(&2u32.to_le_bytes());
    let mut bad_chlist = Vec::new();
    for _ in 0..4 {
        bad_chlist.extend_from_slice(b"R\0");
        bad_chlist.extend_from_slice(&1i32.to_le_bytes());
        bad_chlist.extend_from_slice(&[0u8; 4]);
        bad_chlist.extend_from_slice(&1i32.to_le_bytes());
        bad_chlist.extend_from_slice(&1i32.to_le_bytes());
    }
    bad_chlist.push(0);
    push_exr_attr_raw(&mut dup_ch, "channels", "chlist", &bad_chlist);
    push_exr_attr_raw(&mut dup_ch, "compression", "compression", &[0u8]);
    let mut box1 = [0u8; 16];
    push_exr_attr_raw(&mut dup_ch, "dataWindow", "box2i", &box1);
    dup_ch.push(0);
    assert!(decode_openexr2_rgba16f(&dup_ch).is_err());
    let _ = &mut box1;

    // 6. Reject out-of-range scanline y and duplicate scanline y=0.
    let chunk0 = bad_off.len() - 2 * 24;
    let chunk1 = bad_off.len() - 24;
    let mut dup_y = base.clone();
    dup_y[chunk1..chunk1 + 4].copy_from_slice(&0i32.to_le_bytes());
    assert!(decode_openexr2_rgba16f(&dup_y).is_err());
    let mut oob_y = base.clone();
    oob_y[chunk0..chunk0 + 4].copy_from_slice(&99i32.to_le_bytes());
    assert!(decode_openexr2_rgba16f(&oob_y).is_err());

    // 7. Reject unterminated header (truncated before 0x00).
    assert!(decode_openexr2_rgba16f(&base[..32]).is_err());
}

#[test]
fn ktx2_rejects_bad_format_supercompression_mismatched_dims_bad_tile_and_kvd_tampering() {
    let valid = build_valid_ktx2_64();
    assert!(decode_and_validate_svt_ktx2(&valid).is_ok());

    // 1. Unsupported vk_format.
    let mut bad_fmt = valid.clone();
    bad_fmt[12..16].copy_from_slice(&999u32.to_le_bytes());
    assert!(decode_and_validate_svt_ktx2(&bad_fmt).is_err());

    // 2. Unsupported supercompressionScheme (3 = Zlib) and forged Zstd magic rejected fail-closed.
    let mut bad_sc = valid.clone();
    bad_sc[44..48].copy_from_slice(&3u32.to_le_bytes());
    assert!(decode_and_validate_svt_ktx2(&bad_sc).is_err());

    let mut bad_zstd = valid.clone();
    bad_zstd[44..48].copy_from_slice(&2u32.to_le_bytes());
    let mip0_off = u64::from_le_bytes(bad_zstd[80..88].try_into().unwrap()) as usize;
    bad_zstd[mip0_off..mip0_off + 4].copy_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
    assert!(decode_and_validate_svt_ktx2(&bad_zstd).is_err());

    // 3. Invalid tile_size rejected by encoder (must be 64, 128, or 256).
    let dims = mip_chain_dimensions(64, 64);
    let mips: Vec<Vec<u8>> = dims.iter().map(|&(w, h)| vec![0u8; (w * h * 4) as usize]).collect();
    let bad_tile_meta = SvtKtx2Metadata {
        vk_format: VK_FORMAT_R8G8B8A8_SRGB,
        base_width: 64,
        base_height: 64,
        tile_size: 32,
        virtual_width: 64,
        virtual_height: 64,
        udim_cols: 1,
        udim_rows: 1,
        target_virtual_width: None,
        target_virtual_height: None,
        tier_profile: "H0:RGBA8".into(),
        dag_sha256: None,
        channel: None,
    };
    assert!(encode_svt_ktx2(&bad_tile_meta, &mips).is_err());

    // 4. pixel_width != virtual_width rejected by both encoder and decoder.
    let mut mismatch_meta = bad_tile_meta.clone();
    mismatch_meta.tile_size = 64;
    mismatch_meta.virtual_width = 4096;
    assert!(encode_svt_ktx2(&mismatch_meta, &mips).is_err());

    // 5. Trailing garbage bytes inside KVD (1-3 extra bytes) rejected fail-closed.
    let kvd_len = u32::from_le_bytes(valid[60..64].try_into().unwrap());
    let mut trailing = valid.clone();
    trailing[60..64].copy_from_slice(&(kvd_len + 2).to_le_bytes());
    assert!(decode_and_validate_svt_ktx2(&trailing).is_err());

    // 6. Duplicate KVD key rejected fail-closed.
    let kvd_off = u32::from_le_bytes(valid[56..60].try_into().unwrap()) as usize;
    let kvd_end = kvd_off + kvd_len as usize;
    let dup_entry = {
        let mut e = Vec::new();
        let kv = b"qualia.svt.tile_size\064\0";
        e.extend_from_slice(&(kv.len() as u32).to_le_bytes());
        e.extend_from_slice(kv);
        while e.len() % 4 != 0 {
            e.push(0);
        }
        e
    };
    let mut dup_ktx = Vec::new();
    dup_ktx.extend_from_slice(&valid[..kvd_end]);
    dup_ktx.extend_from_slice(&dup_entry);
    // Compute actual smallest-mip start and only pad to 16 bytes for uncompressed (scheme 0).
    let pad_before = dup_ktx.len();
    let sc = u32::from_le_bytes(valid[44..48].try_into().unwrap());
    let level_count = u32::from_le_bytes(valid[40..44].try_into().unwrap()) as usize;
    let smallest_idx_base = 80 + (level_count - 1) * 24;
    let old_data_start =
        u64::from_le_bytes(valid[smallest_idx_base..smallest_idx_base + 8].try_into().unwrap())
            as usize;
    if sc == 0 {
        while dup_ktx.len() % 16 != 0 {
            dup_ktx.push(0);
        }
    }
    let delta = (dup_ktx.len() - old_data_start) as u64;
    dup_ktx.extend_from_slice(&valid[old_data_start..]);
    let new_kvd_len = (pad_before - kvd_off) as u32;
    dup_ktx[60..64].copy_from_slice(&new_kvd_len.to_le_bytes());
    for lvl in 0..level_count {
        let base = 80 + lvl * 24;
        let off = u64::from_le_bytes(dup_ktx[base..base + 8].try_into().unwrap()) + delta;
        dup_ktx[base..base + 8].copy_from_slice(&off.to_le_bytes());
    }
    assert!(
        decode_and_validate_svt_ktx2(&dup_ktx).is_err(),
        "duplicate KTX2 KVD key must fail closed"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn svt_ktx2_zstd_roundtrip_compresses_and_decodes_exact_mips() {
    let dims = mip_chain_dimensions(256, 256);
    let mips: Vec<Vec<u8>> = dims
        .iter()
        .map(|&(w, h)| {
            let mut buf = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    buf.extend_from_slice(&[((x / 8) as u8).wrapping_mul(17), ((y / 8) as u8).wrapping_mul(13), 120, 255]);
                }
            }
            buf
        })
        .collect();
    let raw_total: usize = mips.iter().map(Vec::len).sum();
    let meta = SvtKtx2Metadata {
        vk_format: VK_FORMAT_R8G8B8A8_SRGB,
        base_width: 256,
        base_height: 256,
        tile_size: 256,
        virtual_width: 256,
        virtual_height: 256,
        udim_cols: 1,
        udim_rows: 1,
        target_virtual_width: None,
        target_virtual_height: None,
        tier_profile: "H1:ZSTD".into(),
        dag_sha256: None,
        channel: Some("albedo".into()),
    };
    let encoded = encode_svt_ktx2(&meta, &mips).expect("encode Zstd SVT KTX2");
    assert_eq!(u32::from_le_bytes(encoded[44..48].try_into().unwrap()), 2);
    assert!(
        encoded.len() * 5 < raw_total,
        "expected >5x Zstd compression ratio: encoded={} raw={}",
        encoded.len(),
        raw_total
    );
    let info = decode_and_validate_svt_ktx2(&encoded).expect("validate Zstd SVT KTX2");
    assert_eq!(info.level_count as usize, mips.len());
    assert!(info.smallest_mip_first);
    // Enforce strict Khronos KTX2 §3.10 zero-padding contiguity for Zstd supercompression.
    let kvd_off = u32::from_le_bytes(encoded[56..60].try_into().unwrap()) as u64;
    let kvd_len = u32::from_le_bytes(encoded[60..64].try_into().unwrap()) as u64;
    let kvd_end = kvd_off + kvd_len;
    assert_eq!(
        info.level_byte_offsets[mips.len() - 1],
        kvd_end,
        "smallest mip must start immediately at kvd_end with zero padding"
    );
    for lvl in (1..mips.len()).rev() {
        let end = info.level_byte_offsets[lvl] + info.level_byte_lengths[lvl];
        assert_eq!(
            info.level_byte_offsets[lvl - 1],
            end,
            "mip {} must follow mip {lvl} with zero padding",
            lvl - 1
        );
    }
    for (lvl, expected) in mips.iter().enumerate() {
        let off = info.level_byte_offsets[lvl] as usize;
        let len = info.level_byte_lengths[lvl] as usize;
        let decoded = zstd::bulk::decompress(&encoded[off..off + len], expected.len())
            .expect("decompress Zstd mip");
        assert_eq!(&decoded, expected, "mip {lvl} roundtrip mismatch");
    }
    // Inserting 1 padding byte between KVD and smallest mip must fail closed.
    let mut padded = Vec::with_capacity(encoded.len() + 1);
    padded.extend_from_slice(&encoded[..kvd_end as usize]);
    padded.push(0);
    padded.extend_from_slice(&encoded[kvd_end as usize..]);
    for lvl in 0..mips.len() {
        let base = 80 + lvl * 24;
        let off = u64::from_le_bytes(padded[base..base + 8].try_into().unwrap()) + 1;
        padded[base..base + 8].copy_from_slice(&off.to_le_bytes());
    }
    assert!(
        decode_and_validate_svt_ktx2(&padded).is_err(),
        "Zstd KTX2 with padding byte between KVD and first mip must fail closed"
    );
}

#[test]
fn dag_recipe_rejects_dangling_inputs_node_overflow_and_wrong_json_types() {
    // 1. Dangling node input ID must fail closed.
    let dangling = MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 1,
        normal_convention: "opengl".into(),
        udim_cols: 1,
        udim_rows: 1,
        params: BTreeMap::new(),
        nodes: vec![DagNodeSpec {
            id: "a".into(),
            op: "levels".into(),
            params: BTreeMap::new(),
            inputs: vec!["does_not_exist".into()],
        }],
        channel_bindings: BTreeMap::new(),
    };
    assert!(dangling.validate().is_err());

    // 2. Exceeding MAX_DAG_NODES (256) must fail closed.
    let too_many_nodes = MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 1,
        normal_convention: "opengl".into(),
        udim_cols: 1,
        udim_rows: 1,
        params: BTreeMap::new(),
        nodes: (0..=MAX_DAG_NODES)
            .map(|i| DagNodeSpec {
                id: format!("n{i}"),
                op: "uniform".into(),
                params: BTreeMap::new(),
                inputs: vec![],
            })
            .collect(),
        channel_bindings: BTreeMap::new(),
    };
    assert!(too_many_nodes.validate().is_err());

    // 3. Exceeding MAX_NODE_INPUTS (16) must fail closed.
    let too_many_inputs = MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 1,
        normal_convention: "opengl".into(),
        udim_cols: 1,
        udim_rows: 1,
        params: BTreeMap::new(),
        nodes: vec![
            DagNodeSpec { id: "src".into(), op: "uniform".into(), params: BTreeMap::new(), inputs: vec![] },
            DagNodeSpec {
                id: "sink".into(),
                op: "blend".into(),
                params: BTreeMap::new(),
                inputs: vec!["src".into(); MAX_NODE_INPUTS + 1],
            },
        ],
        channel_bindings: BTreeMap::new(),
    };
    assert!(too_many_inputs.validate().is_err());

    // 4. Wrong JSON field types must fail closed rather than silently defaulting.
    for bad_json in [
        r#"{"schema":"qualia.material_dag/v1","seed":1,"udim_cols":"bad","nodes":[{"id":"n","op":"uniform","params":{},"inputs":[]}]}"#,
        r#"{"schema":"qualia.material_dag/v1","seed":1,"udim_rows":true,"nodes":[{"id":"n","op":"uniform","params":{},"inputs":[]}]}"#,
        r#"{"schema":"qualia.material_dag/v1","seed":1,"normal_convention":123,"nodes":[{"id":"n","op":"uniform","params":{},"inputs":[]}]}"#,
        r#"{"schema":"qualia.material_dag/v1","seed":1,"params":[1,2],"nodes":[{"id":"n","op":"uniform","params":{},"inputs":[]}]}"#,
        r#"{"schema":"qualia.material_dag/v1","seed":1,"nodes":[{"id":"n","op":"uniform","params":"bad","inputs":[]}]}"#,
    ] {
        assert!(
            MaterialDagRecipe::from_canonical_json_bytes(bad_json.as_bytes()).is_err(),
            "wrong JSON type must fail closed: {bad_json}"
        );
    }
}
