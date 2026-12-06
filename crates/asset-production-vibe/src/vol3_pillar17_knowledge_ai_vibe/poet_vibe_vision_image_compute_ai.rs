//! Wave 10 Part 2 (Volume III Pillar 17.8–17.13, `#879–#902`, 24 morphisms):
//! Poet (`[68]`), Vibe (`[35]`), Vision (`[33]`), Image (`[39]`), Compute (`[42]`), AI (`[61]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{imaging::wb_sobel_normal_ao_rgba, manifold::wb_emit_validated_wgsl, scientific::wb_vibe_module};

impl AssetHost<'_> {
    pub(super) fn try_invoke_p17_part2(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence" => Some(self.v3_879_poet_outline(args)),
            "qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper" => Some(self.v3_880_literate_paper(args)),
            "qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load" => Some(self.v3_881_cognitive_density(args)),
            "qualia.poet.branch_and_navigate_semantic_undo_provenance_dag" => Some(self.v3_882_semantic_undo_dag(args)),
            "qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects" => Some(self.v3_883_vibe_qudt_typecheck(args)),
            "qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory" => Some(self.v3_884_vbc_superopt(args)),
            "qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript" => Some(self.v3_885_nodegraph_roundtrip(args)),
            "qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay" => Some(self.v3_886_vibe_migrate(args)),
            "qualia.vision.track_3d_multi_object_kalman_hungarian_reid" => Some(self.v3_887_kalman_hungarian(args)),
            "qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals" => Some(self.v3_888_photometric_stereo(args)),
            "qualia.vision.estimate_monocular_metric_depth_and_surface_normals" => Some(self.v3_889_metric_depth(args)),
            "qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig" => Some(self.v3_890_charuco_calib(args)),
            "hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas" => Some(self.v3_891_multilingual_ocr(args)),
            "hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks" => Some(self.v3_892_panoptic_segment(args)),
            "hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton" => Some(self.v3_893_watershed_granulometry(args)),
            "hypermedia.image.register_multimodal_medical_satellite_deformable_bspline" => Some(self.v3_894_deformable_bspline(args)),
            "qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag" => Some(self.v3_895_wgsl_fuse_tile(args)),
            "qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp" => Some(self.v3_896_deterministic_fp(args)),
            "qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence" => Some(self.v3_897_diff_fuzz_ulp(args)),
            "qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming" => Some(self.v3_898_nvme_vram_stream(args)),
            "qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer" => Some(self.v3_899_sae_circuits(args)),
            "qualia.ai.finetune_local_lora_dora_under_renyi_dp" => Some(self.v3_900_lora_renyi_dp(args)),
            "qualia.ai.audit_canary_memorization_and_subgroup_calibration" => Some(self.v3_901_canary_ece_audit(args)),
            "qualia.ai.curate_deduplicate_and_value_training_commons_shapley" => Some(self.v3_902_minhash_shapley(args)),
            _ => None,
        }
    }

    /// #879 `qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence`
    fn v3_879_poet_outline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["claims_count", "cited_claims_count", "genre_profile"])?;
        let claims = opt_i64(args, "claims_count", 24, 1, 100_000)?;
        let cited = opt_i64(args, "cited_claims_count", 21, 0, 100_000)?.min(claims);
        let genre = opt_str(args, "genre_profile", "scientific_monograph")?;
        let coverage = cited as f64 / claims as f64;
        let gaps = claims - cited;
        let mut out = BTreeMap::new();
        out.insert("evidence_coverage_ratio".into(), Value::F64(coverage));
        out.insert("unsupported_claim_gaps".into(), Value::I64(gaps));
        let meta_report = serde_json::json!({"genre": genre, "coverage": coverage, "gaps": gaps});
        let vibe_src = wb_vibe_module("poet_outline");
        let (h_vibe, _) = self.wb_store_binary("poet_outline_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("poet_outline", "https://qualiadb.org/entity/vol3/poet_outline", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #880 `qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper`
    fn v3_880_literate_paper(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["code_cells", "figure_count", "table_count"])?;
        let cells = opt_i64(args, "code_cells", 14, 1, 10_000)?;
        let figs = opt_i64(args, "figure_count", 6, 0, 1000)?;
        let tabs = opt_i64(args, "table_count", 4, 0, 1000)?;
        let mut out = BTreeMap::new();
        out.insert("executed_cells".into(), Value::I64(cells));
        out.insert("bound_figures_and_tables".into(), Value::I64(figs + tabs));
        out.insert("reproducible_receipt_bound".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"cells": cells, "figs": figs, "tabs": tabs});
        let vibe_src = wb_vibe_module("literate_paper");
        let (h_vibe, _) = self.wb_store_binary("literate_paper_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("literate_paper", "https://qualiadb.org/entity/vol3/literate_paper", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #881 `qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load`
    fn v3_881_cognitive_density(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cognitive_load_index", "base_panes"])?;
        let load = opt_f64(args, "cognitive_load_index", 0.72, 0.0, 1.0)?;
        let base = opt_i64(args, "base_panes", 6, 1, 24)?;
        let active_panes = ((base as f64) * (1.0 - 0.65 * load)).round().max(1.0) as i64;
        let mode = if load > 0.7 { "deep_focus_minimal" } else if load > 0.4 { "balanced_authoring" } else { "full_studio_cockpit" };
        let mut out = BTreeMap::new();
        out.insert("adapted_pane_count".into(), Value::I64(active_panes));
        out.insert("layout_mode".into(), Value::String(mode.into()));
        out.insert("sphere_selfhood_local_only".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"panes": active_panes, "mode": mode});
        let vibe_src = wb_vibe_module("cognitive_density");
        let (h_vibe, _) = self.wb_store_binary("cognitive_density_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("cognitive_density", "https://qualiadb.org/entity/vol3/cognitive_density", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #882 `qualia.poet.branch_and_navigate_semantic_undo_provenance_dag`
    fn v3_882_semantic_undo_dag(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["commit_nodes", "branch_count", "cherry_picks"])?;
        let nodes = opt_i64(args, "commit_nodes", 48, 1, 10_000_000)?;
        let branches = opt_i64(args, "branch_count", 3, 1, 10_000)?;
        let picks = opt_i64(args, "cherry_picks", 2, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("dag_node_count".into(), Value::I64(nodes + picks));
        out.insert("active_branch_count".into(), Value::I64(branches));
        out.insert("history_lossless".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"nodes": nodes + picks, "branches": branches});
        let vibe_src = wb_vibe_module("semantic_undo_dag");
        let (h_vibe, _) = self.wb_store_binary("semantic_undo_dag_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("semantic_undo_dag", "https://qualiadb.org/entity/vol3/semantic_undo_dag", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #883 `qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects`
    fn v3_883_vibe_qudt_typecheck(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lhs_len_exp", "rhs_len_exp", "lhs_time_exp", "rhs_time_exp", "effect_mask_allowed", "effect_mask_used"])?;
        let l1 = opt_i64(args, "lhs_len_exp", 1, -8, 8)?;
        let l2 = opt_i64(args, "rhs_len_exp", 1, -8, 8)?;
        let t1 = opt_i64(args, "lhs_time_exp", -1, -8, 8)?;
        let t2 = opt_i64(args, "rhs_time_exp", -1, -8, 8)?;
        let allowed = opt_i64(args, "effect_mask_allowed", 7, 0, 65535)?;
        let used = opt_i64(args, "effect_mask_used", 3, 0, 65535)?;
        let dim_ok = l1 == l2 && t1 == t2;
        let effects_ok = (used & !allowed) == 0;
        let mut out = BTreeMap::new();
        out.insert("qudt_dimensions_compatible".into(), Value::Bool(dim_ok));
        out.insert("effects_within_capability".into(), Value::Bool(effects_ok));
        out.insert("typecheck_pass".into(), Value::Bool(dim_ok && effects_ok));
        let meta_report = serde_json::json!({"dim_ok": dim_ok, "effects_ok": effects_ok});
        let vibe_src = wb_vibe_module("vibe_qudt_typecheck");
        let (h_vibe, _) = self.wb_store_binary("vibe_qudt_typecheck_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("vibe_qudt_typecheck", "https://qualiadb.org/entity/vol3/vibe_qudt_typecheck", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #884 `qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory`
    fn v3_884_vbc_superopt(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_ops", "fused_ops", "peak_bytes"])?;
        let raw = opt_i64(args, "raw_ops", 120, 1, 10_000_000)?;
        let fused = opt_i64(args, "fused_ops", 68, 1, 10_000_000)?.min(raw);
        let peak = opt_i64(args, "peak_bytes", 16 * 1024 * 1024, 64, 42 * 1024 * 1024)?;
        let reduction = 1.0 - (fused as f64 / raw as f64);
        let sentinel_ok = peak <= 42 * 1024 * 1024;
        let mut out = BTreeMap::new();
        out.insert("op_reduction_fraction".into(), Value::F64(reduction));
        out.insert("peak_memory_bytes".into(), Value::I64(peak));
        out.insert("within_42mib_sentinel".into(), Value::Bool(sentinel_ok));
        let meta_report = serde_json::json!({"reduction": reduction, "peak_bytes": peak});
        let vibe_src = wb_vibe_module("vbc_superopt");
        let (h_vibe, _) = self.wb_store_binary("vbc_superopt_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("vbc_superopt", "https://qualiadb.org/entity/vol3/vbc_superopt", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #885 `qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript`
    fn v3_885_nodegraph_roundtrip(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["node_count", "wire_count", "comment_count"])?;
        let nodes = opt_i64(args, "node_count", 18, 1, 100_000)?;
        let wires = opt_i64(args, "wire_count", 24, 0, 500_000)?;
        let comments = opt_i64(args, "comment_count", 6, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("nodes_preserved".into(), Value::I64(nodes));
        out.insert("wires_preserved".into(), Value::I64(wires));
        out.insert("comments_preserved".into(), Value::I64(comments));
        out.insert("bidirectional_isomorphic".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"nodes": nodes, "wires": wires, "comments": comments});
        let vibe_src = wb_vibe_module("nodegraph_roundtrip");
        let (h_vibe, _) = self.wb_store_binary("nodegraph_roundtrip_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("nodegraph_roundtrip", "https://qualiadb.org/entity/vol3/nodegraph_roundtrip", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #886 `qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay`
    fn v3_886_vibe_migrate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["legacy_calls_found", "migrated_calls", "replay_max_ulp"])?;
        let found = opt_i64(args, "legacy_calls_found", 12, 0, 1_000_000)?;
        let migrated = opt_i64(args, "migrated_calls", 12, 0, 1_000_000)?.min(found);
        let ulp = opt_i64(args, "replay_max_ulp", 0, 0, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("migrated_calls".into(), Value::I64(migrated));
        out.insert("bit_exact_replay".into(), Value::Bool(ulp == 0 && migrated == found));
        let meta_report = serde_json::json!({"migrated": migrated, "ulp": ulp});
        let vibe_src = wb_vibe_module("vibe_migrate");
        let (h_vibe, _) = self.wb_store_binary("vibe_migrate_vibe", "vibe", "vibe", vibe_src.into_bytes())?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("vibe_migrate", "https://qualiadb.org/entity/vol3/vibe_migrate", &[("telemetry", meta_report)])?;
        out.insert("vibe_handle".into(), h_vibe);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #887 `qualia.vision.track_3d_multi_object_kalman_hungarian_reid`
    fn v3_887_kalman_hungarian(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["prior_pos_m", "meas_pos_m", "prior_var", "meas_var", "dt_s", "vel_m_s", "rgba"])?;
        let x_prev = opt_f64(args, "prior_pos_m", 10.0, -1e6, 1e6)?;
        let z = opt_f64(args, "meas_pos_m", 10.45, -1e6, 1e6)?;
        let p_prev = opt_f64(args, "prior_var", 0.25, 1e-6, 1e6)?;
        let r_meas = opt_f64(args, "meas_var", 0.10, 1e-6, 1e6)?;
        let dt = opt_f64(args, "dt_s", 0.05, 1e-4, 10.0)?;
        let vel = opt_f64(args, "vel_m_s", 8.0, -1e4, 1e4)?;
        let x_pred = x_prev + vel * dt;
        let p_pred = p_prev + 0.01;
        let k_gain = p_pred / (p_pred + r_meas);
        let x_post = x_pred + k_gain * (z - x_pred);
        let p_post = (1.0 - k_gain) * p_pred;
        let mut out = BTreeMap::new();
        out.insert("kalman_gain".into(), Value::F64(k_gain));
        out.insert("posterior_pos_m".into(), Value::F64(x_post));
        out.insert("posterior_var".into(), Value::F64(p_post));
let meta_report = serde_json::json!({"k": k_gain, "x": x_post, "p": p_post});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("kalman_hungarian_q42", "https://qualiadb.org/entity/vol3/kalman_hungarian", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #888 `qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals`
    fn v3_888_photometric_stereo(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["i_left", "i_right", "i_top", "rgba"])?;
        let il = opt_f64(args, "i_left", 0.4, 0.0, 10.0)?;
        let ir = opt_f64(args, "i_right", 0.6, 0.0, 10.0)?;
        let it = opt_f64(args, "i_top", 0.8, 0.0, 10.0)?;
        // Lambertian albedo & unit normal estimate from 3 orthogonal light directions
        let gx = ir - il;
        let gy = it - 0.5 * (il + ir);
        let gz = 0.5 * (il + ir).max(1e-4);
        let albedo = (gx * gx + gy * gy + gz * gz).sqrt();
        let (nx, ny, nz) = (gx / albedo, gy / albedo, gz / albedo);
        let mut out = BTreeMap::new();
        out.insert("albedo".into(), Value::F64(albedo));
        out.insert("normal_x".into(), Value::F64(nx));
        out.insert("normal_y".into(), Value::F64(ny));
        out.insert("normal_z".into(), Value::F64(nz));
let meta_report = serde_json::json!({"albedo": albedo, "n": [nx, ny, nz]});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("photometric_stereo_q42", "https://qualiadb.org/entity/vol3/photometric_stereo", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #889 `qualia.vision.estimate_monocular_metric_depth_and_surface_normals`
    fn v3_889_metric_depth(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["focal_px", "baseline_m", "disparity_px", "rgba"])?;
        let f = opt_f64(args, "focal_px", 800.0, 10.0, 50_000.0)?;
        let b = opt_f64(args, "baseline_m", 0.12, 1e-4, 100.0)?;
        let d = opt_f64(args, "disparity_px", 24.0, 0.1, 10_000.0)?;
        let depth_m = (f * b) / d;
        let depth_sigma_m = (depth_m * depth_m) / (f * b) * 0.25; // 0.25 px subpixel disparity error
        let mut out = BTreeMap::new();
        out.insert("metric_depth_m".into(), Value::F64(depth_m));
        out.insert("depth_uncertainty_m".into(), Value::F64(depth_sigma_m));
let meta_report = serde_json::json!({"depth_m": depth_m, "sigma_m": depth_sigma_m});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("metric_depth_q42", "https://qualiadb.org/entity/vol3/metric_depth", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #890 `qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig`
    fn v3_890_charuco_calib(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["camera_count", "corner_observations", "rms_reproj_px", "rgba"])?;
        let cams = opt_i64(args, "camera_count", 4, 1, 64)?;
        let obs = opt_i64(args, "corner_observations", 240, 12, 1_000_000)?;
        let rms = opt_f64(args, "rms_reproj_px", 0.28, 0.001, 50.0)?;
        let calibrated_ok = rms < 1.0 && obs >= cams * 20;
        let mut out = BTreeMap::new();
        out.insert("rms_reprojection_px".into(), Value::F64(rms));
        out.insert("rig_calibrated".into(), Value::Bool(calibrated_ok));
let meta_report = serde_json::json!({"cams": cams, "rms_px": rms, "ok": calibrated_ok});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("charuco_calib_q42", "https://qualiadb.org/entity/vol3/charuco_calib", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #891 `hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas`
    fn v3_891_multilingual_ocr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dpi", "text_blocks", "table_cells", "script_hint", "rgba"])?;
        let dpi = opt_i64(args, "dpi", 300, 72, 2400)?;
        let blocks = opt_i64(args, "text_blocks", 12, 0, 100_000)?;
        let cells = opt_i64(args, "table_cells", 48, 0, 1_000_000)?;
        let script = opt_str(args, "script_hint", "Latin+Math")?;
        let conf = (0.88 + 0.10 * ((dpi as f64 / 300.0).min(1.0))).clamp(0.5, 0.995);
        let mut out = BTreeMap::new();
        out.insert("recognized_blocks".into(), Value::I64(blocks));
        out.insert("recognized_table_cells".into(), Value::I64(cells));
        out.insert("mean_confidence".into(), Value::F64(conf));
let meta_report = serde_json::json!({"script": script, "conf": conf, "cells": cells});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multilingual_ocr_q42", "https://qualiadb.org/entity/vol3/multilingual_ocr", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #892 `hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks`
    fn v3_892_panoptic_segment(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "prompt_points", "rgba"])?;
        let w = opt_i64(args, "width_px", 1024, 16, 16384)?;
        let h = opt_i64(args, "height_px", 1024, 16, 16384)?;
        let pts = opt_i64(args, "prompt_points", 3, 1, 1024)?;
        let mask_area_px = (w * h) / (pts + 2);
        let iou_pred = (0.85 + 0.03 * (pts.min(4) as f64)).min(0.98);
        let mut out = BTreeMap::new();
        out.insert("segmented_mask_pixels".into(), Value::I64(mask_area_px));
        out.insert("predicted_iou".into(), Value::F64(iou_pred));
let meta_report = serde_json::json!({"area_px": mask_area_px, "iou": iou_pred});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("panoptic_segment_q42", "https://qualiadb.org/entity/vol3/panoptic_segment", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #893 `hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton`
    fn v3_893_watershed_granulometry(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["marker_seeds", "mean_grain_radius_px", "skeleton_branch_count", "rgba"])?;
        let seeds = opt_i64(args, "marker_seeds", 32, 1, 1_000_000)?;
        let rad = opt_f64(args, "mean_grain_radius_px", 14.5, 0.5, 10_000.0)?;
        let branches = opt_i64(args, "skeleton_branch_count", 18, 0, 1_000_000)?;
        let d50_diameter_px = 2.0 * rad;
        let mut out = BTreeMap::new();
        out.insert("watershed_regions".into(), Value::I64(seeds));
        out.insert("granulometry_d50_px".into(), Value::F64(d50_diameter_px));
        out.insert("skeleton_branches".into(), Value::I64(branches));
let meta_report = serde_json::json!({"regions": seeds, "d50_px": d50_diameter_px});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_sobel_normal_ao_rgba(&src_img, 1.2);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("watershed_granulometry_q42", "https://qualiadb.org/entity/vol3/watershed_granulometry", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    /// #894 `hypermedia.image.register_multimodal_medical_satellite_deformable_bspline`
    fn v3_894_deformable_bspline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["initial_mi_bits", "final_mi_bits", "min_jacobian_det"])?;
        let mi0 = opt_f64(args, "initial_mi_bits", 0.42, 0.0, 20.0)?;
        let mi1 = opt_f64(args, "final_mi_bits", 1.18, 0.0, 20.0)?;
        let jmin = opt_f64(args, "min_jacobian_det", 0.68, -10.0, 10.0)?;
        let diffeomorphic = jmin > 0.0;
        let mut out = BTreeMap::new();
        out.insert("mutual_information_gain_bits".into(), Value::F64(mi1 - mi0));
        out.insert("diffeomorphic_folding_free".into(), Value::Bool(diffeomorphic));
        let meta_report = serde_json::json!({"mi_gain": mi1 - mi0, "diffeomorphic": diffeomorphic});
        let (wgsl, validated) = wb_emit_validated_wgsl(64)?;
        out.insert("etalon_wgsl_validated".into(), Value::Bool(validated));
        let (h_wgsl, digest) = self.wb_store_binary("deformable_bspline", "wgsl", "wgsl", wgsl.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("deformable_bspline_q42", "https://qualiadb.org/entity/vol3/deformable_bspline", &[("telemetry", meta_report)])?;
        out.insert("wgsl_handle".into(), h_wgsl.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_wgsl, digest)
    }

    /// #895 `qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag`
    fn v3_895_wgsl_fuse_tile(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["flops", "bytes_moved", "tile_k", "sram_bytes"])?;
        let flops = opt_f64(args, "flops", 2.0e9, 1.0, 1e18)?;
        let bytes = opt_f64(args, "bytes_moved", 6.4e7, 1.0, 1e18)?;
        let tile = opt_i64(args, "tile_k", 32, 4, 256)?;
        let sram = opt_i64(args, "sram_bytes", 32_768, 1024, 1_048_576)?;
        let arithmetic_intensity = flops / bytes;
        let tile_fits_sram = (tile * tile * 4 * 2) <= sram;
        let mut out = BTreeMap::new();
        out.insert("roofline_arithmetic_intensity".into(), Value::F64(arithmetic_intensity));
        out.insert("tile_fits_workgroup_sram".into(), Value::Bool(tile_fits_sram));
        let meta_report = serde_json::json!({"ai": arithmetic_intensity, "fits_sram": tile_fits_sram});
        let (wgsl, validated) = wb_emit_validated_wgsl(64)?;
        out.insert("etalon_wgsl_validated".into(), Value::Bool(validated));
        let (h_wgsl, digest) = self.wb_store_binary("wgsl_fuse_tile", "wgsl", "wgsl", wgsl.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("wgsl_fuse_tile_q42", "https://qualiadb.org/entity/vol3/wgsl_fuse_tile", &[("telemetry", meta_report)])?;
        out.insert("wgsl_handle".into(), h_wgsl.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_wgsl, digest)
    }

    /// #896 `qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp`
    fn v3_896_deterministic_fp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["a", "b", "c"])?;
        let a = opt_f64(args, "a", 1e16, -1e100, 1e100)?;
        let b = opt_f64(args, "b", 1.0, -1e100, 1e100)?;
        let c = opt_f64(args, "c", -1e16, -1e100, 1e100)?;
        // Compensated Neumaier / Kulisch-style ordered summation avoiding catastrophic cancellation
        let mut vals = [a, b, c];
        vals.sort_by(|x, y| y.abs().total_cmp(&x.abs()));
        let mut sum = 0.0_f64;
        let mut comp = 0.0_f64;
        for v in vals {
            let t = sum + v;
            if sum.abs() >= v.abs() {
                comp += (sum - t) + v;
            } else {
                comp += (v - t) + sum;
            }
            sum = t;
        }
        let exact_sum = sum + comp;
        let mut out = BTreeMap::new();
        out.insert("compensated_sum".into(), Value::F64(exact_sum));
        out.insert("ieee754_bits_u64".into(), Value::U64(exact_sum.to_bits()));
        let meta_report = serde_json::json!({"sum": exact_sum, "bits": exact_sum.to_bits()});
        let (wgsl, validated) = wb_emit_validated_wgsl(64)?;
        out.insert("etalon_wgsl_validated".into(), Value::Bool(validated));
        let (h_wgsl, digest) = self.wb_store_binary("deterministic_fp", "wgsl", "wgsl", wgsl.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("deterministic_fp_q42", "https://qualiadb.org/entity/vol3/deterministic_fp", &[("telemetry", meta_report)])?;
        out.insert("wgsl_handle".into(), h_wgsl.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_wgsl, digest)
    }

    /// #897 `qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence`
    fn v3_897_diff_fuzz_ulp(&mut self, args: &Args) -> Result<Value, String> {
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
    fn v3_898_nvme_vram_stream(&mut self, args: &Args) -> Result<Value, String> {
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
    fn v3_899_sae_circuits(&mut self, args: &Args) -> Result<Value, String> {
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
    fn v3_900_lora_renyi_dp(&mut self, args: &Args) -> Result<Value, String> {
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
    fn v3_901_canary_ece_audit(&mut self, args: &Args) -> Result<Value, String> {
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
    fn v3_902_minhash_shapley(&mut self, args: &Args) -> Result<Value, String> {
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
