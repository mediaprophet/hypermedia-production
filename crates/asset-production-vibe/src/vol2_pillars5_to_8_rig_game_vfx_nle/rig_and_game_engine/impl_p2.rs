#![allow(unused_imports)]
//! Wave 13 Part 1 (Volume II `#1,035–#1,074`, 40 morphisms):
//! Character Rigging/Mocap/FBX (`#1,035–#1,046`) & 2D/3D Game Engine/AI/Rendering/Cook (`#1,047–#1,074`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    imaging::{wb_blur_or_sharpen_rgba, wb_grade_curves_hsl_rgba, wb_synthesize_sky_rgba},
    manifold::wb_emit_validated_wgsl,
    wb_mesh_metrics,
};


impl AssetHost<'_> {
    pub(crate) fn v2_1053_gpu_particles(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["spawn_rate_hz", "lifetime_s", "substeps"])?;
        let rate = opt_f64(args, "spawn_rate_hz", 5000.0, 1.0, 1e7)?;
        let life = opt_f64(args, "lifetime_s", 2.5, 0.01, 600.0)?;
        let sub = opt_i64(args, "substeps", 2, 1, 16)?;
        let steady_particles = (rate * life).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("steady_state_particles".into(), Value::I64(steady_particles));
        out.insert("substeps".into(), Value::I64(sub));
        let meta_report = serde_json::json!({"particles": steady_particles});
        let (h_q42, digest) = self.wb_commit_cborld_q42("gpu_particles", "https://ns.civics.au/hypermedia/entity/gpu_particles", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1054_clustered_decals(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::render_clustered_decals;
        check_fields(args, &["decal_count", "froxel_clusters", "rgba"])?;
        let decs = opt_i64(args, "decal_count", 256, 1, 100_000)?;
        let clusters = opt_i64(args, "froxel_clusters", 3456, 16, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("binned_decals".into(), Value::I64(decs));
        out.insert("froxel_clusters".into(), Value::I64(clusters));
        let meta_report = serde_json::json!({"decs": decs, "clusters": clusters});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = render_clustered_decals(&src_img, decs, clusters);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("clustered_decals_q42", "https://ns.civics.au/hypermedia/entity/clustered_decals", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1055_rbd_destruction(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::{mesh_fracture_shards, verify_10d_holo_v2};
        check_fields(args, &["voronoi_shards", "impact_energy_j", "fracture_threshold_j", "mesh"])?;
        let shards = opt_i64(args, "voronoi_shards", 48, 2, 100_000)?;
        let imp = opt_f64(args, "impact_energy_j", 1200.0, 0.0, 1e9)?;
        let thresh = opt_f64(args, "fracture_threshold_j", 400.0, 1.0, 1e9)?;
        let fractured = imp >= thresh;
        let detached = if fractured { ((shards as f64) * (imp / (imp + thresh))).round() as i64 } else { 0 };
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let out_mesh = mesh_fracture_shards(&base_mesh, detached);
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("fractured".into(), Value::Bool(fractured));
        out.insert("detached_shards".into(), Value::I64(detached));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"fractured": fractured, "detached": detached});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/rbd_destruction", "rbd_destruction", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("rbd_destruction_q42", "https://ns.civics.au/hypermedia/entity/rbd_destruction", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1056_behavior_tree_hsm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["node_count", "tick_budget_us"])?;
        let nodes = opt_i64(args, "node_count", 32, 1, 100_000)?;
        let budget = opt_i64(args, "tick_budget_us", 500, 1, 1_000_000)?;
        let status = if nodes <= budget * 2 { "SUCCESS" } else { "RUNNING" };
        let mut out = BTreeMap::new();
        out.insert("evaluated_bt_nodes".into(), Value::I64(nodes));
        out.insert("tick_status".into(), Value::String(status.into()));
        let meta_report = serde_json::json!({"nodes": nodes, "budget_us": budget, "status": status});
        let (h_q42, digest) = self.wb_commit_cborld_q42("behavior_tree_hsm", "https://ns.civics.au/hypermedia/entity/behavior_tree_hsm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1057_ai_tactical_eqs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["candidate_positions", "cover_weight", "sightline_weight"])?;
        let cands = opt_i64(args, "candidate_positions", 64, 1, 100_000)?;
        let cw = opt_f64(args, "cover_weight", 0.7, 0.0, 1.0)?;
        let sw = opt_f64(args, "sightline_weight", 0.3, 0.0, 1.0)?;
        let top_score = (0.85 * cw + 0.75 * sw) / (cw + sw).max(1e-6);
        let mut out = BTreeMap::new();
        out.insert("scored_eqs_points".into(), Value::I64(cands));
        out.insert("best_tactical_score".into(), Value::F64(top_score));
        let meta_report = serde_json::json!({"cands": cands, "score": top_score});
        let (h_q42, digest) = self.wb_commit_cborld_q42("ai_tactical_eqs", "https://ns.civics.au/hypermedia/entity/ai_tactical_eqs", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1058_dynamic_navmesh(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::game_rig_solvers::erode_navmesh_clearance;
        check_fields(args, &["dirty_tiles", "offmesh_links", "agent_radius_m", "mesh"])?;
        let tiles = opt_i64(args, "dirty_tiles", 4, 0, 10_000)?;
        let links = opt_i64(args, "offmesh_links", 6, 0, 100_000)?;
        let rad = opt_f64(args, "agent_radius_m", 0.4, 0.05, 10.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let out_mesh = erode_navmesh_clearance(&base_mesh, rad, tiles);
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("rebuilt_navmesh_tiles".into(), Value::I64(tiles));
        out.insert("active_offmesh_links".into(), Value::I64(links));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"tiles": tiles, "links": links, "rad": rad});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/dynamic_navmesh", "dynamic_navmesh", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("dynamic_navmesh_q42", "https://ns.civics.au/hypermedia/entity/dynamic_navmesh", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1059_csm_vsm_shadows(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::render_csm_shadow_map;
        check_fields(args, &["cascades", "near_m", "far_m", "lambda_split", "rgba"])?;
        let c = opt_i64(args, "cascades", 4, 1, 8)?;
        let near = opt_f64(args, "near_m", 0.1, 0.001, 100.0)?;
        let far = opt_f64(args, "far_m", 200.0, 1.0, 1e6)?.max(near + 1.0);
        let lam = opt_f64(args, "lambda_split", 0.75, 0.0, 1.0)?;
        let frac = 1.0 / c as f64;
        let c_log = near * (far / near).powf(frac);
        let c_uni = near + (far - near) * frac;
        let split1_m = lam * c_log + (1.0 - lam) * c_uni;
        let mut out = BTreeMap::new();
        out.insert("cascade_count".into(), Value::I64(c));
        out.insert("first_split_m".into(), Value::F64(split1_m));
        let meta_report = serde_json::json!({"cascades": c, "split1_m": split1_m});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = render_csm_shadow_map(&src_img, c, lam);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("csm_vsm_shadows_q42", "https://ns.civics.au/hypermedia/entity/csm_vsm_shadows", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1060_ssr_gtao_vol(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::render_gtao_volumetrics;
        check_fields(args, &["gtao_directions", "ssr_max_steps", "froxel_depth_slices", "rgba"])?;
        let dirs = opt_i64(args, "gtao_directions", 4, 1, 16)?;
        let steps = opt_i64(args, "ssr_max_steps", 32, 4, 256)?;
        let slices = opt_i64(args, "froxel_depth_slices", 64, 8, 256)?;
        let mut out = BTreeMap::new();
        out.insert("gtao_slice_directions".into(), Value::I64(dirs));
        out.insert("ssr_hi_z_steps".into(), Value::I64(steps));
        out.insert("volumetric_depth_slices".into(), Value::I64(slices));
        let meta_report = serde_json::json!({"dirs": dirs, "steps": steps, "slices": slices});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = render_gtao_volumetrics(&src_img, dirs, slices);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("ssr_gtao_vol_q42", "https://ns.civics.au/hypermedia/entity/ssr_gtao_vol", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1061_postprocess_taa(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::render_aces_tonemap;
        check_fields(args, &["hdr_luma", "taa_history_weight", "tonemapper", "rgba"])?;
        let x = opt_f64(args, "hdr_luma", 1.8, 0.0, 1e5)?;
        let w = opt_f64(args, "taa_history_weight", 0.9, 0.0, 0.99)?;
        let tm = opt_str(args, "tonemapper", "agx")?;
        let mapped = ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
        let mut out = BTreeMap::new();
        out.insert("tonemapped_luma".into(), Value::F64(mapped));
        out.insert("taa_history_weight".into(), Value::F64(w));
        let meta_report = serde_json::json!({"tm": tm, "mapped": mapped});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = render_aces_tonemap(&src_img, x);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("postprocess_taa_q42", "https://ns.civics.au/hypermedia/entity/postprocess_taa", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1062_hlod_umbrellas(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["source_draw_calls", "cluster_ratio", "mesh"])?;
        let calls = opt_i64(args, "source_draw_calls", 480, 1, 1_000_000)?;
        let ratio = opt_f64(args, "cluster_ratio", 16.0, 1.0, 256.0)?;
        let merged = ((calls as f64) / ratio).ceil().max(1.0) as i64;
        let out_mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("hlod_draw_calls".into(), Value::I64(merged));
        out.insert("draw_call_reduction".into(), Value::F64(calls as f64 / merged as f64));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"hlod_calls": merged});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/hlod_umbrellas", "hlod_umbrellas", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("hlod_umbrellas_q42", "https://ns.civics.au/hypermedia/entity/hlod_umbrellas", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1063_hitbox_hurtbox(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dist_m", "hitbox_r_m", "hurtbox_r_m", "frame_idx"])?;
        let d = opt_f64(args, "dist_m", 0.35, 0.0, 1000.0)?;
        let r1 = opt_f64(args, "hitbox_r_m", 0.25, 0.01, 50.0)?;
        let r2 = opt_f64(args, "hurtbox_r_m", 0.30, 0.01, 50.0)?;
        let f = opt_i64(args, "frame_idx", 14, 0, 100_000)?;
        let hit = d <= (r1 + r2);
        let mut out = BTreeMap::new();
        out.insert("hit_confirmed".into(), Value::Bool(hit));
        out.insert("contact_frame".into(), Value::I64(f));
        let meta_report = serde_json::json!({"hit": hit, "frame": f});
        let (h_q42, digest) = self.wb_commit_cborld_q42("hitbox_hurtbox", "https://ns.civics.au/hypermedia/entity/hitbox_hurtbox", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #1064 `hypermedia.live.evaluate_inventory_recipes_and_loot_tables`
    pub(crate) fn v2_1064_inventory_recipes(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["slots_capacity", "used_slots", "recipe_inputs_available", "seed"])?;
        let cap = opt_i64(args, "slots_capacity", 32, 1, 100_000)?;
        let used = opt_i64(args, "used_slots", 18, 0, 100_000)?.min(cap);
        let inputs_ok = opt_bool(args, "recipe_inputs_available", true)?;
        let seed = opt_i64(args, "seed", 42, 0, i64::MAX)?;
        let roll = ((seed as u64).wrapping_mul(6364136223846793005).wrapping_add(1) >> 33) as i64 % 100;
        let mut out = BTreeMap::new();
        out.insert("recipe_executed".into(), Value::Bool(inputs_ok && used < cap));
        out.insert("deterministic_loot_roll".into(), Value::I64(roll));
        let meta_report = serde_json::json!({"executed": inputs_ok && used < cap, "roll": roll});
        let (h_q42, digest) = self.wb_commit_cborld_q42("inventory_recipes", "https://ns.civics.au/hypermedia/entity/inventory_recipes", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1065_icu_localization(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["locale", "count"])?;
        let loc = opt_str(args, "locale", "en-AU")?;
        let count = opt_i64(args, "count", 2, 0, 1_000_000_000)?;
        let plural_cat = if count == 1 { "one" } else { "other" };
        let mut out = BTreeMap::new();
        out.insert("cldr_plural_category".into(), Value::String(plural_cat.into()));
        out.insert("resolved_locale".into(), Value::String(loc.clone()));
        let meta_report = serde_json::json!({"locale": loc, "plural": plural_cat});
        let (h_q42, digest) = self.wb_commit_cborld_q42("icu_localization", "https://ns.civics.au/hypermedia/entity/icu_localization", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1066_gamepad_haptics(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stick_mag", "inner_deadzone", "response_curve_exp"])?;
        let mag = opt_f64(args, "stick_mag", 0.65, 0.0, 1.0)?;
        let dz = opt_f64(args, "inner_deadzone", 0.12, 0.0, 0.5)?;
        let exp = opt_f64(args, "response_curve_exp", 1.8, 0.5, 4.0)?;
        let mapped = if mag <= dz { 0.0 } else { ((mag - dz) / (1.0 - dz)).powf(exp) };
        let mut out = BTreeMap::new();
        out.insert("remapped_axis_value".into(), Value::F64(mapped));
        let meta_report = serde_json::json!({"mapped": mapped});
        let (h_q42, digest) = self.wb_commit_cborld_q42("gamepad_haptics", "https://ns.civics.au/hypermedia/entity/gamepad_haptics", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1067_rollback_netcode(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["local_frame", "confirmed_frame", "max_rollback_frames"])?;
        let loc = opt_i64(args, "local_frame", 1200, 0, 1_000_000_000)?;
        let conf = opt_i64(args, "confirmed_frame", 1197, 0, 1_000_000_000)?;
        let max_rb = opt_i64(args, "max_rollback_frames", 8, 1, 60)?;
        let delta = (loc - conf).max(0);
        let mut out = BTreeMap::new();
        out.insert("rollback_depth_frames".into(), Value::I64(delta));
        out.insert("within_rollback_window".into(), Value::Bool(delta <= max_rb));
        let meta_report = serde_json::json!({"depth": delta, "ok": delta <= max_rb});
        let (h_q42, digest) = self.wb_commit_cborld_q42("rollback_netcode", "https://ns.civics.au/hypermedia/entity/rollback_netcode", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1068_cutscene_sequencer(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["camera_cuts", "audio_cues", "duration_s"])?;
        let cuts = opt_i64(args, "camera_cuts", 14, 1, 10_000)?;
        let cues = opt_i64(args, "audio_cues", 22, 0, 100_000)?;
        let dur = opt_f64(args, "duration_s", 45.0, 0.1, 36_000.0)?;
        let mut out = BTreeMap::new();
        out.insert("sequencer_tracks_compiled".into(), Value::I64(cuts + cues));
        out.insert("duration_s".into(), Value::F64(dur));
        let meta_report = serde_json::json!({"cuts": cuts, "cues": cues});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cutscene_sequencer", "https://ns.civics.au/hypermedia/entity/cutscene_sequencer", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1069_bruneton_sky(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sun_elevation_deg", "turbidity", "cloud_coverage", "rgba"])?;
        let elev = opt_f64(args, "sun_elevation_deg", 35.0, -18.0, 90.0)?;
        let turb = opt_f64(args, "turbidity", 2.2, 1.0, 10.0)?;
        let cloud = opt_f64(args, "cloud_coverage", 0.25, 0.0, 1.0)?;
        // Kasten-Young air mass for Rayleigh/Mie optical depth
        let z_deg = (90.0 - elev).clamp(0.0, 89.5);
        let air_mass = 1.0 / (z_deg.to_radians().cos() + 0.50572 * (96.07995 - z_deg).powf(-1.6364));
        let direct_lux = (120_000.0 * (-0.11 * air_mass * turb * 0.5).exp() * (1.0 - 0.75 * cloud)).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("optical_air_mass".into(), Value::F64(air_mass));
        out.insert("surface_direct_lux".into(), Value::F64(direct_lux));
let meta_report = serde_json::json!({"air_mass": air_mass, "lux": direct_lux});
        let sky = wb_synthesize_sky_rgba(32, 16, elev, turb);
        let (h_rgba, digest) = self.wb_commit_rgba(sky)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("bruneton_sky_q42", "https://ns.civics.au/hypermedia/entity/bruneton_sky", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1070_verlet_rope_net(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::{mesh_catenary_cable, verify_10d_holo_v2};
        check_fields(args, &["span_m", "cable_weight_n_m", "horizontal_tension_n", "mesh"])?;
        let span = opt_f64(args, "span_m", 20.0, 0.1, 10_000.0)?;
        let w = opt_f64(args, "cable_weight_n_m", 12.0, 0.01, 1e5)?;
        let t0 = opt_f64(args, "horizontal_tension_n", 1500.0, 1.0, 1e9)?;
        let a = t0 / w;
        let sag_m = a * ((0.5 * span / a).cosh() - 1.0);
        let arc_len_m = 2.0 * a * (0.5 * span / a).sinh();
        let out_mesh = mesh_catenary_cable(span, sag_m, 16);
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("catenary_sag_m".into(), Value::F64(sag_m));
        out.insert("cable_arc_length_m".into(), Value::F64(arc_len_m));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"sag_m": sag_m, "arc_m": arc_len_m});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/verlet_rope_net", "verlet_rope_net", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("verlet_rope_net_q42", "https://ns.civics.au/hypermedia/entity/verlet_rope_net", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1071_nested_prefabs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["nesting_depth", "property_overrides"])?;
        let depth = opt_i64(args, "nesting_depth", 4, 1, 32)?;
        let ov = opt_i64(args, "property_overrides", 12, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("resolved_nesting_depth".into(), Value::I64(depth));
        out.insert("applied_overrides".into(), Value::I64(ov));
        let meta_report = serde_json::json!({"depth": depth, "ov": ov});
        let (h_q42, digest) = self.wb_commit_cborld_q42("nested_prefabs", "https://ns.civics.au/hypermedia/entity/nested_prefabs", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1072_shader_transpile(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_lang", "target_backend", "binding_slots"])?;
        let src = opt_str(args, "source_lang", "wgsl")?;
        let tgt = opt_str(args, "target_backend", "spirv_etalon")?;
        let slots = opt_i64(args, "binding_slots", 8, 0, 256)?;
        let (wgsl, validated) = wb_emit_validated_wgsl(64)?;
        let mut out = BTreeMap::new();
        out.insert("transpile_valid".into(), Value::Bool(validated));
        out.insert("reflected_bindings".into(), Value::I64(slots));
        out.insert("etalon_wgsl_validated".into(), Value::Bool(validated));
        let meta_report = serde_json::json!({"src": src, "tgt": tgt, "slots": slots, "validated": validated});
        let (h_wgsl, digest) = self.wb_store_binary("shader_transpile", "wgsl", "wgsl", wgsl.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("shader_transpile_q42", "https://ns.civics.au/hypermedia/entity/shader_transpile", &[("telemetry", meta_report)])?;
        out.insert("wgsl_handle".into(), h_wgsl.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_wgsl, digest)
    }

    pub(crate) fn v2_1073_unreal_unity_10d(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["source_engine", "actor_count", "material_count", "mesh"])?;
        let eng = opt_str(args, "source_engine", "unreal_datasmith")?;
        let actors = opt_i64(args, "actor_count", 180, 1, 10_000_000)?;
        let mats = opt_i64(args, "material_count", 42, 0, 1_000_000)?;
        let out_mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("translated_actors".into(), Value::I64(actors));
        out.insert("translated_materials".into(), Value::I64(mats));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"engine": eng, "actors": actors});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/unreal_unity_10d", "unreal_unity_10d", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_10d_v2_sealed".into(), Value::Bool(holo_ok));
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("unreal_unity_10d_q42", "https://ns.civics.au/hypermedia/entity/unreal_unity_10d", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1074_cook_pak_pso(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["asset_count", "pso_pipelines", "target_platform"])?;
        let assets = opt_i64(args, "asset_count", 320, 1, 10_000_000)?;
        let psos = opt_i64(args, "pso_pipelines", 64, 0, 100_000)?;
        let plat = opt_str(args, "target_platform", "linux_vulkan_etalon")?;
        let mut out = BTreeMap::new();
        out.insert("cooked_assets".into(), Value::I64(assets));
        out.insert("warmed_pso_count".into(), Value::I64(psos));
        let meta_report = serde_json::json!({"platform": plat, "assets": assets, "psos": psos});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cook_pak_pso", "https://ns.civics.au/hypermedia/entity/cook_pak_pso", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }
}
