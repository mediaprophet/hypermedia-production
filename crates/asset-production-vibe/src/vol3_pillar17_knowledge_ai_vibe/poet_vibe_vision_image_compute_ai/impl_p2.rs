#![allow(unused_imports)]
//! Wave 10 Part 2 (Volume III Pillar 17.8–17.13, `#879–#902`, 24 morphisms):
//! Poet (`[68]`), Vibe (`[35]`), Vision (`[33]`), Image (`[39]`), Compute (`[42]`), AI (`[61]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::super::{check_fields, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{imaging::wb_sobel_normal_ao_rgba, manifold::wb_emit_validated_wgsl, scientific::wb_vibe_module};


impl AssetHost<'_> {
    /// #897 `qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence`
    pub(crate) fn v3_897_diff_fuzz_ulp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cpu_val", "gpu_val", "max_allowed_ulp"])?;
        let cpu = opt_f64(args, "cpu_val", 1.0000000000000002, -1e100, 1e100)?;
        let gpu = opt_f64(args, "gpu_val", 1.0, -1e100, 1e100)?;
        let max_ulp = opt_i64(args, "max_allowed_ulp", 4, 0, 1_000_000)?;
        let ulp_diff = cpu.to_bits().abs_diff(gpu.to_bits()) as i64;
        let equivalent = ulp_diff <= max_ulp;
        let mut out = BTreeMap::new();
        out.insert("ulp_divergence".into(), Value::I64(ulp_diff));
        out.insert("equivalence_pass".into(), Value::Bool(equivalent));
        self.emit_json("diff_fuzz_ulp", serde_json::json!({"ulp": ulp_diff, "pass": equivalent}), out)
    }

    /// #898 `qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming`
    pub(crate) fn v3_898_nvme_vram_stream(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dataset_gib", "vram_budget_gib", "nvme_gb_s"])?;
        let ds = opt_f64(args, "dataset_gib", 128.0, 0.01, 1_000_000.0)?;
        let vram = opt_f64(args, "vram_budget_gib", 8.0, 0.25, 1024.0)?;
        let bw = opt_f64(args, "nvme_gb_s", 6.5, 0.1, 200.0)?;
        // Double-buffered staging uses half of VRAM budget per active tile
        let tile_gib = 0.5 * vram;
        let tile_passes = (ds / tile_gib).ceil() as i64;
        let stream_time_s = (ds * 1.073741824) / bw;
        let mut out = BTreeMap::new();
        out.insert("double_buffered_tiles".into(), Value::I64(tile_passes));
        out.insert("estimated_stream_time_s".into(), Value::F64(stream_time_s));
        self.emit_json("nvme_vram_stream", serde_json::json!({"tiles": tile_passes, "time_s": stream_time_s}), out)
    }

    /// #899 `qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer`
    pub(crate) fn v3_899_sae_circuits(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sae_dict_size", "active_l0_features", "clamp_strength"])?;
        let dict_n = opt_i64(args, "sae_dict_size", 16_384, 64, 10_000_000)?;
        let l0 = opt_i64(args, "active_l0_features", 48, 1, 100_000)?;
        let clamp = opt_f64(args, "clamp_strength", 1.5, -10.0, 10.0)?;
        let sparsity = 1.0 - (l0 as f64 / dict_n as f64);
        let mut out = BTreeMap::new();
        out.insert("sae_feature_sparsity".into(), Value::F64(sparsity));
        out.insert("active_circuit_features".into(), Value::I64(l0));
        out.insert("steering_clamp_applied".into(), Value::F64(clamp));
        self.emit_json("sae_circuits", serde_json::json!({"sparsity": sparsity, "l0": l0, "clamp": clamp}), out)
    }

    /// #900 `qualia.ai.finetune_local_lora_dora_under_renyi_dp`
    pub(crate) fn v3_900_lora_renyi_dp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lora_rank", "model_dim", "noise_multiplier_sigma", "steps", "delta"])?;
        let r = opt_i64(args, "lora_rank", 8, 1, 256)?;
        let d = opt_i64(args, "model_dim", 2048, 64, 65_536)?;
        let sigma = opt_f64(args, "noise_multiplier_sigma", 1.2, 0.1, 100.0)?;
        let steps = opt_i64(args, "steps", 100, 1, 1_000_000)? as f64;
        let delta = opt_f64(args, "delta", 1e-5, 1e-12, 0.1)?;
        // Gaussian mechanism Renyi DP epsilon conversion at optimal order alpha = 1 + sqrt(2*ln(1/delta)) * sigma / sqrt(steps)
        let alpha = (1.0 + (2.0 * (1.0 / delta).ln()).sqrt() * sigma / steps.sqrt()).max(2.0);
        let rdp = steps * alpha / (2.0 * sigma * sigma);
        let epsilon = rdp + (1.0 / delta).ln() / (alpha - 1.0);
        let adapter_params = 2 * d * r;
        let mut out = BTreeMap::new();
        out.insert("adapter_param_count".into(), Value::I64(adapter_params));
        out.insert("dp_epsilon_spent".into(), Value::F64(epsilon));
        out.insert("dp_delta".into(), Value::F64(delta));
        self.emit_json("lora_renyi_dp", serde_json::json!({"params": adapter_params, "eps": epsilon, "delta": delta}), out)
    }

    /// #901 `qualia.ai.audit_canary_memorization_and_subgroup_calibration`
    pub(crate) fn v3_901_canary_ece_audit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["canary_rank", "space_size", "bin_conf", "bin_acc"])?;
        let rank = opt_f64(args, "canary_rank", 5000.0, 1.0, 1e15)?;
        let space = opt_f64(args, "space_size", 1_000_000.0, 10.0, 1e18)?;
        let conf = opt_f64(args, "bin_conf", 0.85, 0.0, 1.0)?;
        let acc = opt_f64(args, "bin_acc", 0.82, 0.0, 1.0)?;
        // Carlini exposure = log2(|R|) - log2(rank)
        let exposure_bits = (space.log2() - rank.log2()).max(0.0);
        let ece = (conf - acc).abs();
        let mut out = BTreeMap::new();
        out.insert("canary_exposure_bits".into(), Value::F64(exposure_bits));
        out.insert("subgroup_ece".into(), Value::F64(ece));
        out.insert("memorization_safe".into(), Value::Bool(exposure_bits < 10.0));
        self.emit_json("canary_ece_audit", serde_json::json!({"exposure_bits": exposure_bits, "ece": ece}), out)
    }

    /// #902 `qualia.ai.curate_deduplicate_and_value_training_commons_shapley`
    pub(crate) fn v3_902_minhash_shapley(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_shards", "duplicate_fraction", "validation_gain", "contributor_count"])?;
        let shards = opt_i64(args, "raw_shards", 1000, 1, 100_000_000)?;
        let dup = opt_f64(args, "duplicate_fraction", 0.22, 0.0, 0.99)?;
        let gain = opt_f64(args, "validation_gain", 0.14, -1.0, 1.0)?;
        let contrib = opt_i64(args, "contributor_count", 10, 1, 1_000_000)?;
        let unique_shards = ((shards as f64) * (1.0 - dup)).round() as i64;
        let mean_shapley = gain / contrib as f64;
        let mut out = BTreeMap::new();
        out.insert("deduplicated_shards".into(), Value::I64(unique_shards));
        out.insert("mean_data_shapley_value".into(), Value::F64(mean_shapley));
        self.emit_json("minhash_shapley", serde_json::json!({"unique": unique_shards, "shapley": mean_shapley}), out)
    }
}
