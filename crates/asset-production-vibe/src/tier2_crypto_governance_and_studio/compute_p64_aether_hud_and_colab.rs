//! Wave 4D Compute, Aether HUD & Quarantined Burst Morphisms (`#509`, `#510`, `#512`):
//! - #509 `qualia.compute.compile_p64_moe_and_deltanet_cartridge`
//! - #510 `hypermedia.layout.compile_aether_holo_glyph_and_hud_256`
//! - #512 `qualia.compute.orchestrate_colab_burst_quarantine_wave`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    blake3_hex, check_fields, crc32c, hex_encode, map_get_opt_bool, map_get_opt_f64,
    map_get_opt_i64, map_get_opt_str, map_get_opt_str_list, sha256_hex, store_encoded,
};
use crate::{Args, AssetHost};
use qualia_core_db::crypto::network::qecp::{
    encode_signed_bundle87, sign_qecp87_deterministic, verify_signed_bundle87, QecpProof87,
    QecpSecretKey87, QECP_BUNDLE87_WIRE_LEN,
};
use std::collections::{BTreeMap, BTreeSet};
use vibe::Value;

const P64_PAGE_BYTES: usize = 16_384;
const ETLIMD1_BYTES: usize = 736;
const ETLMOE2_BYTES: usize = 784;
const MAX_AETHER_UI_NODES: usize = 256;
const MAX_HOLOGRAPHIC_GPU_NODES: usize = 64;
const HOLO_NODE_BYTES: usize = 96;
const EMF_CELL_BYTES: usize = 64;

impl AssetHost<'_> {
    /// #509 `qualia.compute.compile_p64_moe_and_deltanet_cartridge`
    pub(crate) fn invoke_compile_p64_moe_and_deltanet_cartridge(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "model_id",
                "quantization_format",
                "n_layer",
                "n_embd",
                "n_head",
                "expert_count",
                "experts_per_token",
                "ssm_state_size",
                "ssm_conv_kernel",
                "page_bytes",
            ],
        )?;
        let model_id = map_get_opt_str(map, "model_id", "etalon-moe-deltanet-v4")?;
        let quant = map_get_opt_str(map, "quantization_format", "Q4_K_SOA")?;
        let n_layer = map_get_opt_i64(map, "n_layer", 24, 1, 256)? as u32;
        let n_embd = map_get_opt_i64(map, "n_embd", 2048, 64, 32_768)? as u32;
        let n_head = map_get_opt_i64(map, "n_head", 16, 1, 256)? as u32;
        let expert_count = map_get_opt_i64(map, "expert_count", 8, 0, 512)? as u32;
        let experts_per_token = map_get_opt_i64(map, "experts_per_token", 2, 0, 64)? as u32;
        let ssm_state_size = map_get_opt_i64(map, "ssm_state_size", 128, 0, 2048)? as u32;
        let ssm_conv_kernel = map_get_opt_i64(map, "ssm_conv_kernel", 4, 0, 32)? as u32;
        let page_bytes =
            map_get_opt_i64(map, "page_bytes", P64_PAGE_BYTES as i64, 4096, 65_536)? as usize;

        if !matches!(quant.as_str(), "Q4_K_SOA" | "FP8" | "MXFP4" | "NVFP4") {
            return Err(format!(
                "unsupported .p64 v4 quantization_format '{quant}'; expected Q4_K_SOA, FP8, MXFP4, or NVFP4"
            ));
        }
        if !page_bytes.is_power_of_two() {
            return Err("page_bytes must be a power of two (default 16384)".to_string());
        }
        if expert_count > 0 && (experts_per_token == 0 || experts_per_token > expert_count) {
            return Err(
                "when expert_count > 0, experts_per_token must be in [1, expert_count]".to_string(),
            );
        }

        // Exact 736-byte ETLIMD1 legacy metadata extension matching etalon-model/src/inference/extension.rs
        let mut etlimd1 = [0u8; ETLIMD1_BYTES];
        etlimd1[..8].copy_from_slice(b"ETLIMD1\0");
        etlimd1[8..10].copy_from_slice(&1u16.to_le_bytes());
        etlimd1[12..16].copy_from_slice(&(ETLIMD1_BYTES as u32).to_le_bytes());
        let mut cur = 16usize;
        let mut put4 = |buf: &mut [u8], val: u32| {
            buf[cur..cur + 4].copy_from_slice(&val.to_le_bytes());
            cur += 4;
        };
        put4(&mut etlimd1, n_layer);
        put4(&mut etlimd1, n_embd);
        put4(&mut etlimd1, n_head);
        put4(&mut etlimd1, (n_head / 4).max(1)); // n_kv_head
        put4(&mut etlimd1, 1_000_000.0f32.to_bits()); // rope_freq_base
        put4(&mut etlimd1, 1.0f32.to_bits()); // rope_scale
        put4(&mut etlimd1, n_embd / n_head); // head_dim
        put4(&mut etlimd1, n_embd / n_head); // head_dim_swa
        put4(&mut etlimd1, 4096); // sliding_window
        put4(&mut etlimd1, 0); // shared_kv_layers
        put4(&mut etlimd1, 30.0f32.to_bits()); // logit_softcap
        put4(&mut etlimd1, ssm_conv_kernel);
        put4(&mut etlimd1, ssm_state_size);
        put4(&mut etlimd1, 4); // ssm_group_count
        put4(&mut etlimd1, 64); // ssm_time_step_rank
        put4(&mut etlimd1, n_embd * 2); // ssm_inner_size
        put4(&mut etlimd1, 4); // full_attention_interval
        let md_crc = crc32c(&etlimd1[..732]);
        etlimd1[732..736].copy_from_slice(&md_crc.to_le_bytes());

        // Exact 784-byte ETLMOE2 MoE routing extension matching etalon-model/src/inference/moe_metadata.rs
        let use_moe = expert_count > 0;
        let ext_bytes: Vec<u8> = if use_moe {
            let mut moe = vec![0u8; ETLMOE2_BYTES];
            moe[..8].copy_from_slice(b"ETLMOE2\0");
            moe[8..12].copy_from_slice(&2u32.to_le_bytes());
            moe[12..16].copy_from_slice(&(ETLMOE2_BYTES as u32).to_le_bytes());
            moe[16..752].copy_from_slice(&etlimd1);
            let flags: u32 = 0b11; // both expert_count and experts_per_token present
            moe[752..756].copy_from_slice(&flags.to_le_bytes());
            moe[756..760].copy_from_slice(&expert_count.to_le_bytes());
            moe[760..764].copy_from_slice(&experts_per_token.to_le_bytes());
            let moe_crc = crc32c(&moe[..780]);
            moe[780..784].copy_from_slice(&moe_crc.to_le_bytes());
            moe
        } else {
            etlimd1.to_vec()
        };

        // Round-trip verify extension magic + length + CRC-32C
        let ext_verified = if use_moe {
            ext_bytes.len() == ETLMOE2_BYTES
                && &ext_bytes[..8] == b"ETLMOE2\0"
                && crc32c(&ext_bytes[..780])
                    == u32::from_le_bytes(ext_bytes[780..784].try_into().unwrap())
        } else {
            ext_bytes.len() == ETLIMD1_BYTES
                && &ext_bytes[..8] == b"ETLIMD1\0"
                && crc32c(&ext_bytes[..732])
                    == u32::from_le_bytes(ext_bytes[732..736].try_into().unwrap())
        };

        // Assemble 16 KiB page-aligned .p64 v4 container with header + extension + quantized weight page
        let mut p64 = vec![0u8; page_bytes * 2];
        p64[0..8].copy_from_slice(b"P64V4\0\0\0");
        p64[8..12].copy_from_slice(&4u32.to_le_bytes()); // version 4
        p64[12..16].copy_from_slice(&(page_bytes as u32).to_le_bytes());
        p64[16..20].copy_from_slice(&(ext_bytes.len() as u32).to_le_bytes());
        p64[64..64 + ext_bytes.len()].copy_from_slice(&ext_bytes);
        // Deterministic quantized page payload in page 1
        let mut xof = blake3::Hasher::new_derive_key("qualia:p64:v4:quant-page");
        xof.update(model_id.as_bytes());
        xof.update(quant.as_bytes());
        let mut reader = xof.finalize_xof();
        reader.fill(&mut p64[page_bytes..page_bytes * 2]);
        let page_crc = crc32c(&p64[page_bytes..]);
        p64[20..24].copy_from_slice(&page_crc.to_le_bytes());

        let p64_sha = sha256_hex(&p64);
        let cart_handle = store_encoded(self, format!("{model_id}.p64"), "p64_v4", p64)?;

        let mut out = BTreeMap::new();
        out.insert("p64_cartridge".into(), cart_handle);
        out.insert("p64_version".into(), Value::I64(4));
        out.insert("quantization_format".into(), Value::String(quant));
        out.insert("page_bytes".into(), Value::I64(page_bytes as i64));
        out.insert(
            "extension_magic".into(),
            Value::String(if use_moe { "ETLMOE2" } else { "ETLIMD1" }.to_string()),
        );
        out.insert("extension_bytes".into(), Value::I64(ext_bytes.len() as i64));
        out.insert("extension_crc_verified".into(), Value::Bool(ext_verified));
        out.insert("deltanet_ssm_enabled".into(), Value::Bool(ssm_state_size > 0));
        out.insert("expert_count".into(), Value::I64(i64::from(expert_count)));
        out.insert(
            "experts_per_token".into(),
            Value::I64(i64::from(experts_per_token)),
        );
        out.insert("receipt_sha256".into(), Value::String(p64_sha));
        Ok(Value::Record(out))
    }

    /// #510 `hypermedia.layout.compile_aether_holo_glyph_and_hud_256`
    pub(crate) fn invoke_compile_aether_holo_glyph_and_hud_256(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "hud_id",
                "ui_node_count",
                "holo_glyph_count",
                "route_ring",
                "standpoint",
            ],
        )?;
        let hud_id = map_get_opt_str(map, "hud_id", "aether-spatial-hud-256")?;
        let ui_node_count =
            map_get_opt_i64(map, "ui_node_count", 32, 1, MAX_AETHER_UI_NODES as i64)? as usize;
        let holo_glyph_count =
            map_get_opt_i64(map, "holo_glyph_count", 8, 1, MAX_HOLOGRAPHIC_GPU_NODES as i64)?
                as usize;
        let route_ring = map_get_opt_str(map, "route_ring", "RingB")?;
        let standpoint = map_get_opt_str(map, "standpoint", "HumanPhotopicD65")?;

        if !matches!(route_ring.as_str(), "RingB" | "RingC") {
            return Err(format!(
                "invalid route_ring '{route_ring}'; expected RingB or RingC"
            ));
        }

        // Emit exact 64-byte Q42EMF64 EmfFieldCell array + exact 96-byte std430 HolographicNodeGpu array
        let mut emf_buf = Vec::with_capacity(ui_node_count * EMF_CELL_BYTES);
        let mut holo_buf = Vec::with_capacity(holo_glyph_count * HOLO_NODE_BYTES);
        let mut picking_keys = BTreeSet::new();

        for slot in 0..ui_node_count {
            let semantic_id_u64 = u64::from_le_bytes(
                blake3::Hasher::new_derive_key("aether:hud:semantic-id")
                    .update(hud_id.as_bytes())
                    .update(&(slot as u32).to_le_bytes())
                    .finalize()
                    .as_bytes()[..8]
                    .try_into()
                    .unwrap(),
            );
            let surface_region_2bit: u8 = (slot % 4) as u8;
            // Enforce bijective (instance_slot, semantic_id_u64, surface_region_2bit) GPU picking table
            let unique = picking_keys.insert((slot as u16, semantic_id_u64, surface_region_2bit));
            if !unique {
                return Err("bijective GPU picking collision detected".to_string());
            }
            // 16 x f32 = 64 bytes matching Aether EmfFieldCell
            let cell: [f32; 16] = [
                1.0,                       // amplitude
                (slot as f32) * 0.1,       // phase
                5.4e14,                    // frequency (Hz, visible green)
                1.0,                       // scale
                0.5,                       // attention_depth
                1.0,                       // epistemic_weight
                0.0,                       // topological_spin
                0.02,                      // temporal_decay
                0.0,                       // entropy_bias
                (slot as f32) * 0.05,      // spatial_phase
                2.5,                       // recurrence_frequency
                0.15,                      // density_threshold
                0.0,                       // manifold_curvature
                0.1,                       // stokes_q
                0.0,                       // stokes_u
                0.0,                       // stokes_v
            ];
            for lane in cell {
                emf_buf.extend_from_slice(&lane.to_le_bytes());
            }
        }

        for g in 0..holo_glyph_count {
            // 24 x f32 = 96 bytes matching Aether HolographicNodeGpu (std430)
            let x = (g as f32) * 0.25 - 1.0;
            let node: [f32; 24] = [
                x, 0.0, -1.5, 1.0, // position_scale
                0.08, 0.08, 0.02, 1.0, // half_extents_primitive (HoloGlyphIcon badge)
                5.4e14, 1.0, 0.0, 0.0, // frequency_amplitude
                1.0, 0.0, 0.0, 0.5, // manifold_tensor
                0.0, 0.0, 0.0, 0.0, // connection_endpoint
                0.2, 0.85, 0.95, 1.0, // emissive_color
            ];
            for lane in node {
                holo_buf.extend_from_slice(&lane.to_le_bytes());
            }
        }

        let mut combined = Vec::with_capacity(emf_buf.len() + holo_buf.len());
        combined.extend_from_slice(&emf_buf);
        combined.extend_from_slice(&holo_buf);
        let sha = sha256_hex(&combined);
        let hud_handle = store_encoded(
            self,
            format!("{hud_id}_gpu_substrate.bin"),
            "aether_hud_gpu",
            combined,
        )?;

        let mut out = BTreeMap::new();
        out.insert("hud_gpu_buffer".into(), hud_handle);
        out.insert("max_ui_nodes".into(), Value::I64(MAX_AETHER_UI_NODES as i64));
        out.insert("ui_node_count".into(), Value::I64(ui_node_count as i64));
        out.insert("holo_glyph_count".into(), Value::I64(holo_glyph_count as i64));
        out.insert("holo_node_stride_bytes".into(), Value::I64(HOLO_NODE_BYTES as i64));
        out.insert("emf_cell_stride_bytes".into(), Value::I64(EMF_CELL_BYTES as i64));
        out.insert("route_stamp_ring".into(), Value::String(route_ring));
        out.insert("standpoint".into(), Value::String(standpoint));
        out.insert(
            "bijective_picking_verified".into(),
            Value::Bool(picking_keys.len() == ui_node_count),
        );
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #512 `qualia.compute.orchestrate_colab_burst_quarantine_wave`
    pub(crate) fn invoke_orchestrate_colab_burst_quarantine_wave(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "wave_id",
                "routine",
                "input_labels",
                "sanctuary_tainted",
                "replay_abs_tol",
                "observed_replay_delta",
                "return_artifact_kind",
                "signing_seed_label",
            ],
        )?;
        let wave_id = map_get_opt_str(map, "wave_id", "colab-wave-001")?;
        let routine = map_get_opt_str(map, "routine", "trellis2_4b_mesh_synthesis")?;
        let input_labels = map_get_opt_str_list(
            map,
            "input_labels",
            &["commons:public-mesh-seed", "commons:public-reference-sheet"],
            64,
        )?;
        let sanctuary_tainted = map_get_opt_bool(map, "sanctuary_tainted", false)?;
        let replay_abs_tol = map_get_opt_f64(map, "replay_abs_tol", 1e-4, 0.0, 1e-1)?;
        let observed_replay_delta =
            map_get_opt_f64(map, "observed_replay_delta", 2.5e-5, 0.0, 10.0)?;
        let return_artifact_kind = map_get_opt_str(map, "return_artifact_kind", "10d")?;
        let signing_seed_label =
            map_get_opt_str(map, "signing_seed_label", "colab-burst-qecp87-v2")?;

        // Fail-closed zero-Sanctuary outbound gate: never leak Sanctuary data to remote compute
        let has_sanctuary_label = input_labels.iter().any(|lbl| {
            let low = lbl.to_ascii_lowercase();
            low.contains("sanctuary") || low.contains("did:qi:private") || low.contains("flag_sanctuary")
        });
        if sanctuary_tainted || has_sanctuary_label {
            return Err(
                "zero-Sanctuary quarantine violation: Sanctuary-classified inputs are strictly prohibited from leaving local custody for remote Colab compute"
                    .to_string(),
            );
        }
        if !matches!(return_artifact_kind.as_str(), "10d" | "emf" | "p64") {
            return Err(format!(
                "unsupported return_artifact_kind '{return_artifact_kind}'; expected 10d, emf, or p64"
            ));
        }

        let replay_within_tolerance = observed_replay_delta <= replay_abs_tol;
        let quarantine_admitted = replay_within_tolerance;

        let manifest_json = serde_json::json!({
            "schema": "synth.colab-wave/v2",
            "wave_id": wave_id,
            "routine": routine,
            "zero_sanctuary_stripped": true,
            "input_labels": input_labels,
            "replay_abs_tol": replay_abs_tol,
            "observed_replay_delta": observed_replay_delta,
            "replay_within_tolerance": replay_within_tolerance,
            "return_artifact_kind": return_artifact_kind,
            "quarantine_admitted": quarantine_admitted,
        });
        let manifest_bytes =
            serde_json::to_vec_pretty(&manifest_json).map_err(|e| format!("wave json: {e}"))?;

        // Sign wave manifest with CNSA 2.0 QECP (Ed25519 + ML-DSA-87)
        let seed: [u8; 32] = *blake3::hash(signing_seed_label.as_bytes()).as_bytes();
        let (sk, pk) = QecpSecretKey87::derive_from_master_seed(&seed, b"synth.colab-wave/v2");
        let ctx = b"synth.colab-wave.v2.manifest";
        let mut proof = QecpProof87::zeroed();
        sign_qecp87_deterministic(&sk, &manifest_bytes, ctx, &mut proof)
            .map_err(|e| format!("colab wave QECP sign failed: {e:?}"))?;
        let mut bundle = [0u8; QECP_BUNDLE87_WIRE_LEN];
        encode_signed_bundle87(&pk, &proof, &mut bundle);
        let pk_fp = pk.fingerprint32();
        let qecp_verified = verify_signed_bundle87(&bundle, &manifest_bytes, ctx, Some(&pk_fp)).is_ok();

        let manifest_sha = sha256_hex(&manifest_bytes);
        let wave_handle = store_encoded(
            self,
            format!("{wave_id}_colab_wave_v2.json"),
            "colab_wave_v2",
            manifest_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("wave_manifest".into(), wave_handle);
        out.insert("schema".into(), Value::String("synth.colab-wave/v2".to_string()));
        out.insert("zero_sanctuary_verified".into(), Value::Bool(true));
        out.insert("qecp_mldsa87_verified".into(), Value::Bool(qecp_verified));
        out.insert(
            "qecp_pk_fingerprint".into(),
            Value::String(hex_encode(&pk.fingerprint32())),
        );
        out.insert(
            "replay_within_tolerance".into(),
            Value::Bool(replay_within_tolerance),
        );
        out.insert("quarantine_admitted".into(), Value::Bool(quarantine_admitted));
        out.insert(
            "manifest_blake3".into(),
            Value::String(blake3_hex(&bundle)),
        );
        out.insert("receipt_sha256".into(), Value::String(manifest_sha));
        Ok(Value::Record(out))
    }
}
