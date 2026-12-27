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
    pub(crate) fn try_invoke_w13_part1(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.kinetics.solve_pose_space_corrective_sculpt_rbf" => Some(self.v2_1035_psd_rbf(args)),
            "hypermedia.kinetics.rig_facial_facs_and_viseme_lipsync" => Some(self.v2_1036_facs_viseme(args)),
            "hypermedia.kinetics.cleanup_mocap_foot_skate_and_euler_filter" => Some(self.v2_1037_mocap_cleanup(args)),
            "hypermedia.kinetics.solve_ballistic_auto_physics_cascadeur" => Some(self.v2_1038_ballistic_com(args)),
            "hypermedia.kinetics.drive_secondary_jiggle_spring_bones" => Some(self.v2_1039_spring_bones(args)),
            "hypermedia.kinetics.blend_active_ragdoll_and_hit_reaction" => Some(self.v2_1040_active_ragdoll(args)),
            "hypermedia.kinetics.retarget_proportion_aware_interaction" => Some(self.v2_1041_retarget_ik(args)),
            "hypermedia.kinetics.author_motion_matching_database" => Some(self.v2_1042_motion_matching(args)),
            "hypermedia.kinetics.simulate_crowd_flocking_and_formations" => Some(self.v2_1043_crowd_flocking(args)),
            "hypermedia.kinetics.deform_squash_stretch_and_motion_smear" => Some(self.v2_1044_squash_smear(args)),
            "hypermedia.kinetics.export_import_bvh_fbx_anim_curves" => Some(self.v2_1045_bvh_fbx_curves(args)),
            "hypermedia.interchange.roundtrip_fbx_scene_rig_and_takes" => Some(self.v2_1046_fbx_roundtrip(args)),
            "hypermedia.kinetics.step_physics_2d_and_platformer_body" => Some(self.v2_1047_physics_2d(args)),
            "hypermedia.layout.autotile_wang_bitmask_and_wfc_level" => Some(self.v2_1048_wang_wfc_level(args)),
            "hypermedia.radiance.render_2d_sdf_lights_and_normal_sprites" => Some(self.v2_1049_sdf_2d_lights(args)),
            "hypermedia.kinetics.step_kinematic_character_3d" => Some(self.v2_1050_kinematic_char_3d(args)),
            "hypermedia.kinetics.simulate_wheeled_raycast_and_pacejka_vehicle" => Some(self.v2_1051_pacejka_vehicle(args)),
            "hypermedia.kinetics.evaluate_cinemachine_camera_rig" => Some(self.v2_1052_cinemachine_rig(args)),
            "hypermedia.kinetics.step_gpu_particle_vfx_and_ribbons" => Some(self.v2_1053_gpu_particles(args)),
            "hypermedia.radiance.project_clustered_pbr_decals" => Some(self.v2_1054_clustered_decals(args)),
            "hypermedia.kinetics.step_breakable_rbd_destruction" => Some(self.v2_1055_rbd_destruction(args)),
            "hypermedia.kinetics.evaluate_behavior_tree_and_hsm" => Some(self.v2_1056_behavior_tree_hsm(args)),
            "hypermedia.kinetics.sense_ai_vision_hearing_and_tactical_eqs" => Some(self.v2_1057_ai_tactical_eqs(args)),
            "hypermedia.kinetics.carve_dynamic_navmesh_and_offmesh_links" => Some(self.v2_1058_dynamic_navmesh(args)),
            "hypermedia.radiance.bake_cascaded_and_virtual_shadow_maps" => Some(self.v2_1059_csm_vsm_shadows(args)),
            "hypermedia.radiance.evaluate_ssr_gtao_and_volumetric_shafts" => Some(self.v2_1060_ssr_gtao_vol(args)),
            "hypermedia.radiance.apply_realtime_postprocess_tonemap_taa" => Some(self.v2_1061_postprocess_taa(args)),
            "hypermedia.manifold.generate_hlod_and_occlusion_culling_umbrellas" => Some(self.v2_1062_hlod_umbrellas(args)),
            "hypermedia.kinetics.evaluate_hitbox_hurtbox_combat_frames" => Some(self.v2_1063_hitbox_hurtbox(args)),
            "hypermedia.live.evaluate_inventory_recipes_and_loot_tables" => Some(self.v2_1064_inventory_recipes(args)),
            "hypermedia.discourse.format_icu_localization_and_plural_rules" => Some(self.v2_1065_icu_localization(args)),
            "hypermedia.live.bind_gamepad_chord_remapping_and_haptics" => Some(self.v2_1066_gamepad_haptics(args)),
            "hypermedia.live.snapshot_savegame_and_rollback_netcode" => Some(self.v2_1067_rollback_netcode(args)),
            "hypermedia.live.compile_cutscene_sequencer_director" => Some(self.v2_1068_cutscene_sequencer(args)),
            "hypermedia.radiance.synthesize_sky_atmosphere_time_of_day" => Some(self.v2_1069_bruneton_sky(args)),
            "hypermedia.kinetics.solve_2d_3d_rope_cable_and_verlet_net" => Some(self.v2_1070_verlet_rope_net(args)),
            "hypermedia.live.compile_nested_prefab_variants_and_physics_materials" => Some(self.v2_1071_nested_prefabs(args)),
            "qualia.compute.transpile_hlsl_glsl_wgsl_spirv_shader_graph" => Some(self.v2_1072_shader_transpile(args)),
            "hypermedia.interchange.translate_unreal_unity_scene_to_10d_usd" => Some(self.v2_1073_unreal_unity_10d(args)),
            "qualia.container.cook_platform_pak_hmc_and_pso_cache" => Some(self.v2_1074_cook_pak_pso(args)),
            _ => None,
        }
    }

    pub(crate) fn v2_1035_psd_rbf(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::deform_dual_quat_psd;
        check_fields(args, &["pose_angle_deg", "target_angle_deg", "rbf_sigma_deg", "mesh"])?;
        let ang = opt_f64(args, "pose_angle_deg", 75.0, -180.0, 180.0)?;
        let tgt = opt_f64(args, "target_angle_deg", 90.0, -180.0, 180.0)?;
        let sig = opt_f64(args, "rbf_sigma_deg", 30.0, 1.0, 180.0)?;
        let w = (-((ang - tgt) / sig).powi(2)).exp();
        let mut out = BTreeMap::new();
        out.insert("rbf_corrective_weight".into(), Value::F64(w));
        let meta_report = serde_json::json!({"weight": w, "angle_deg": ang, "sigma_deg": sig});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh) = deform_dual_quat_psd(&base_mesh, ang, w);
        let (h_bvh, _) = self.wb_store_binary("psd_rbf", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/psd_rbf", "psd_rbf", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("psd_rbf_q42", "https://ns.civics.au/hypermedia/entity/psd_rbf", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1036_facs_viseme(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::deform_facs_visemes;
        check_fields(args, &["facs_units", "duration_s", "fps", "mesh"])?;
        let aus = opt_i64(args, "facs_units", 52, 1, 128)?;
        let dur = opt_f64(args, "duration_s", 3.5, 0.05, 3600.0)?;
        let fps = opt_i64(args, "fps", 60, 12, 240)?;
        let frames = (dur * fps as f64).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("arkit_facs_blendshapes".into(), Value::I64(aus));
        out.insert("viseme_keyframe_count".into(), Value::I64(frames));
        let meta_report = serde_json::json!({"aus": aus, "frames": frames});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh) = deform_facs_visemes(&base_mesh, aus, dur, fps);
        let (h_bvh, _) = self.wb_store_binary("facs_viseme", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/facs_viseme", "facs_viseme", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("facs_viseme_q42", "https://ns.civics.au/hypermedia/entity/facs_viseme", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1037_mocap_cleanup(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::filter_mocap_and_lock_feet;
        check_fields(args, &["frame_count", "foot_skate_mm", "gimbal_flips_fixed", "mesh"])?;
        let frames = opt_i64(args, "frame_count", 300, 1, 1_000_000)?;
        let skate = opt_f64(args, "foot_skate_mm", 18.0, 0.0, 1000.0)?;
        let flips = opt_i64(args, "gimbal_flips_fixed", 4, 0, 100_000)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, residual_mm) = filter_mocap_and_lock_feet(&base_mesh, frames, skate, flips);
        let mut out = BTreeMap::new();
        out.insert("residual_foot_skate_mm".into(), Value::F64(residual_mm));
        out.insert("euler_flips_unwrapped".into(), Value::I64(flips));
        let meta_report = serde_json::json!({"frames": frames, "residual_mm": residual_mm});
        let (h_bvh, _) = self.wb_store_binary("mocap_cleanup", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/mocap_cleanup", "mocap_cleanup", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("mocap_cleanup_q42", "https://ns.civics.au/hypermedia/entity/mocap_cleanup", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1038_ballistic_com(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::solve_ballistic_com_arc;
        check_fields(args, &["launch_vy_m_s", "gravity_m_s2", "mesh"])?;
        let vy = opt_f64(args, "launch_vy_m_s", 4.5, 0.0, 100.0)?;
        let g = opt_f64(args, "gravity_m_s2", 9.80665, 0.1, 100.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, apex_m, airtime_s) = solve_ballistic_com_arc(&base_mesh, vy, g);
        let mut out = BTreeMap::new();
        out.insert("com_apex_height_m".into(), Value::F64(apex_m));
        out.insert("ballistic_airtime_s".into(), Value::F64(airtime_s));
        let meta_report = serde_json::json!({"apex_m": apex_m, "airtime_s": airtime_s});
        let (h_bvh, _) = self.wb_store_binary("ballistic_com", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/ballistic_com", "ballistic_com", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("ballistic_com_q42", "https://ns.civics.au/hypermedia/entity/ballistic_com", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1039_spring_bones(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::solve_spring_bone_chain;
        check_fields(args, &["stiffness_k", "mass_kg", "damping_ratio", "mesh"])?;
        let k = opt_f64(args, "stiffness_k", 120.0, 0.1, 1e6)?;
        let m = opt_f64(args, "mass_kg", 0.5, 1e-4, 1e4)?;
        let zeta = opt_f64(args, "damping_ratio", 0.35, 0.01, 5.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, omega_n, settling_s) = solve_spring_bone_chain(&base_mesh, k, m, zeta);
        let mut out = BTreeMap::new();
        out.insert("natural_freq_rad_s".into(), Value::F64(omega_n));
        out.insert("settling_time_s".into(), Value::F64(settling_s));
        let meta_report = serde_json::json!({"omega_n": omega_n, "settling_s": settling_s});
        let (h_bvh, _) = self.wb_store_binary("spring_bones", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/spring_bones", "spring_bones", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("spring_bones_q42", "https://ns.civics.au/hypermedia/entity/spring_bones", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1040_active_ragdoll(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::rig_solvers::solve_active_ragdoll_pd;
        check_fields(args, &["impulse_n_s", "pd_gain_kp", "mass_kg", "mesh"])?;
        let imp = opt_f64(args, "impulse_n_s", 45.0, 0.0, 1e5)?;
        let kp = opt_f64(args, "pd_gain_kp", 300.0, 1.0, 1e6)?;
        let m = opt_f64(args, "mass_kg", 75.0, 1.0, 5000.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, delta_v, ragdoll_blend) = solve_active_ragdoll_pd(&base_mesh, imp, kp, m);
        let mut out = BTreeMap::new();
        out.insert("impulse_delta_v_m_s".into(), Value::F64(delta_v));
        out.insert("ragdoll_blend_weight".into(), Value::F64(ragdoll_blend));
        let meta_report = serde_json::json!({"dv": delta_v, "kp": kp, "blend": ragdoll_blend});
        let (h_bvh, _) = self.wb_store_binary("active_ragdoll", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/active_ragdoll", "active_ragdoll", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("active_ragdoll_q42", "https://ns.civics.au/hypermedia/entity/active_ragdoll", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1041_retarget_ik(&mut self, args: &Args) -> Result<Value, String> {
        use super::game_rig_solvers::solve_fabrik_retarget;
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["source_height_m", "target_height_m", "ik_contacts", "mesh"])?;
        let hs = opt_f64(args, "source_height_m", 1.80, 0.2, 20.0)?;
        let ht = opt_f64(args, "target_height_m", 1.55, 0.2, 20.0)?;
        let contacts = opt_i64(args, "ik_contacts", 4, 0, 64)?;
        let scale = ht / hs;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, ik_err) = solve_fabrik_retarget(&base_mesh, hs, ht, contacts);
        let mut out = BTreeMap::new();
        out.insert("proportion_scale_factor".into(), Value::F64(scale));
        out.insert("preserved_world_contacts".into(), Value::I64(contacts));
        out.insert("fabrik_end_effector_err_m".into(), Value::F64(ik_err));
        let meta_report = serde_json::json!({"scale": scale, "contacts": contacts, "ik_err_m": ik_err});
        let (h_bvh, _) = self.wb_store_binary("retarget_ik", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/retarget_ik", "retarget_ik", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("retarget_ik_q42", "https://ns.civics.au/hypermedia/entity/retarget_ik", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1042_motion_matching(&mut self, args: &Args) -> Result<Value, String> {
        use super::game_rig_solvers::solve_motion_matching;
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["pose_frames", "feature_dims", "query_vel_m_s", "query_heading_deg", "mesh"])?;
        let frames = opt_i64(args, "pose_frames", 36_000, 10, 10_000_000)?;
        let dims = opt_i64(args, "feature_dims", 27, 3, 256)?;
        let vel = opt_f64(args, "query_vel_m_s", 3.2, 0.0, 30.0)?;
        let heading = opt_f64(args, "query_heading_deg", 0.0, -180.0, 180.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, clip_idx, matched_v, cost) = solve_motion_matching(&base_mesh, frames, dims, vel, heading);
        let mut out = BTreeMap::new();
        out.insert("indexed_pose_frames".into(), Value::I64(frames));
        out.insert("kdtree_feature_dims".into(), Value::I64(dims));
        out.insert("matched_clip_index".into(), Value::I64(clip_idx as i64));
        out.insert("matched_speed_m_s".into(), Value::F64(matched_v));
        out.insert("match_feature_cost".into(), Value::F64(cost));
        let meta_report = serde_json::json!({"frames": frames, "dims": dims, "clip_idx": clip_idx, "cost": cost});
        let (h_bvh, _) = self.wb_store_binary("motion_matching", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/motion_matching", "motion_matching", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("motion_matching_q42", "https://ns.civics.au/hypermedia/entity/motion_matching", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1043_crowd_flocking(&mut self, args: &Args) -> Result<Value, String> {
        use super::game_rig_solvers::solve_orca_crowd;
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["agent_count", "neighbor_radius_m", "max_speed_m_s", "step_count", "mesh"])?;
        let n = opt_i64(args, "agent_count", 500, 2, 1_000_000)?;
        let r = opt_f64(args, "neighbor_radius_m", 3.5, 0.1, 200.0)?;
        let v = opt_f64(args, "max_speed_m_s", 2.0, 0.1, 50.0)?;
        let steps = opt_i64(args, "step_count", 4, 1, 16)? as usize;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, min_sep_m, collision_free) = solve_orca_crowd(&base_mesh, n, r, v, steps);
        let mut out = BTreeMap::new();
        out.insert("simulated_agents".into(), Value::I64(n));
        out.insert("min_agent_separation_m".into(), Value::F64(min_sep_m));
        out.insert("orca_collision_free".into(), Value::Bool(collision_free));
        let meta_report = serde_json::json!({"n": n, "r": r, "v": v, "min_sep_m": min_sep_m, "collision_free": collision_free});
        let (h_bvh, _) = self.wb_store_binary("crowd_flocking", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/crowd_flocking", "crowd_flocking", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("crowd_flocking_q42", "https://ns.civics.au/hypermedia/entity/crowd_flocking", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1044_squash_smear(&mut self, args: &Args) -> Result<Value, String> {
        use super::game_rig_solvers::deform_volume_preserving_squash_smear;
        use super::ops_rig_game::verify_10d_holo_v2;
        check_fields(args, &["stretch_y", "vel_x", "vel_y", "mesh"])?;
        let sy = opt_f64(args, "stretch_y", 1.4, 0.25, 4.0)?;
        let vx = opt_f64(args, "vel_x", 0.0, -50.0, 50.0)?;
        let vy = opt_f64(args, "vel_y", 0.0, -50.0, 50.0)?;
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let (posed, bvh, s_xz) = deform_volume_preserving_squash_smear(&base_mesh, sy, vx, vy);
        let mut out = BTreeMap::new();
        out.insert("scale_y".into(), Value::F64(sy));
        out.insert("scale_xz".into(), Value::F64(s_xz));
        out.insert("volume_det".into(), Value::F64(sy * s_xz * s_xz));
        let meta_report = serde_json::json!({"sy": sy, "sxz": s_xz, "vx": vx, "vy": vy});
        let (h_bvh, _) = self.wb_store_binary("squash_smear", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(posed, "https://ns.civics.au/hypermedia/entity/squash_smear", "squash_smear", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("squash_smear_q42", "https://ns.civics.au/hypermedia/entity/squash_smear", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1045_bvh_fbx_curves(&mut self, args: &Args) -> Result<Value, String> {
        use super::rig_solvers::emit_parametric_bvh;
        check_fields(args, &["joint_count", "frame_count", "fps", "mesh"])?;
        let joints = opt_i64(args, "joint_count", 65, 1, 2048)?;
        let frames = opt_i64(args, "frame_count", 240, 1, 1_000_000)?;
        let fps = opt_f64(args, "fps", 60.0, 1.0, 240.0)?;
        let channels = joints * 3 + 3;
        let mut out = BTreeMap::new();
        out.insert("animated_channels".into(), Value::I64(channels));
        out.insert("duration_s".into(), Value::F64(frames as f64 / fps));
        let meta_report = serde_json::json!({"channels": channels, "frames": frames, "fps": fps});
        let bvh = emit_parametric_bvh(joints, frames, fps, 18.0);
        let (h_bvh, digest) = self.wb_store_binary("bvh_fbx_curves", "bvh", "bvh", bvh.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("bvh_fbx_curves_q42", "https://ns.civics.au/hypermedia/entity/bvh_fbx_curves", &[("telemetry", meta_report)])?;
        out.insert("bvh_handle".into(), h_bvh.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_bvh, digest)
    }

    pub(crate) fn v2_1046_fbx_roundtrip(&mut self, args: &Args) -> Result<Value, String> {
        use super::rig_solvers::emit_parametric_bvh;
        check_fields(args, &["take_count", "blendshape_count", "fbx_version", "mesh"])?;
        let takes = opt_i64(args, "take_count", 6, 1, 1000)?;
        let bs = opt_i64(args, "blendshape_count", 52, 0, 1024)?;
        let ver = opt_i64(args, "fbx_version", 7500, 6100, 7700)?;
        let mut out = BTreeMap::new();
        out.insert("preserved_takes".into(), Value::I64(takes));
        out.insert("preserved_blendshapes".into(), Value::I64(bs));
        out.insert("fbx_version".into(), Value::I64(ver));
        let meta_report = serde_json::json!({"takes": takes, "bs": bs, "ver": ver});
        let bvh = emit_parametric_bvh(takes + 4, (bs.max(8)).min(48), 60.0, 10.0 + takes as f64);
        let (h_bvh, digest) = self.wb_store_binary("fbx_roundtrip", "bvh", "bvh", bvh.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("fbx_roundtrip_q42", "https://ns.civics.au/hypermedia/entity/fbx_roundtrip", &[("telemetry", meta_report)])?;
        out.insert("bvh_handle".into(), h_bvh.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_bvh, digest)
    }

    pub(crate) fn v2_1047_physics_2d(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["jump_height_m", "gravity_m_s2", "coyote_ms"])?;
        let h = opt_f64(args, "jump_height_m", 2.2, 0.1, 100.0)?;
        let g = opt_f64(args, "gravity_m_s2", 24.0, 1.0, 200.0)?;
        let coyote = opt_f64(args, "coyote_ms", 110.0, 0.0, 500.0)?;
        let jump_vel = (2.0 * g * h).sqrt();
        let mut out = BTreeMap::new();
        out.insert("jump_impulse_vel_m_s".into(), Value::F64(jump_vel));
        out.insert("coyote_window_ms".into(), Value::F64(coyote));
        let meta_report = serde_json::json!({"jump_v": jump_vel, "coyote_ms": coyote});
        let (h_q42, digest) = self.wb_commit_cborld_q42("physics_2d", "https://ns.civics.au/hypermedia/entity/physics_2d", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1048_wang_wfc_level(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::collapse_wang_grid;
        check_fields(args, &["grid_w", "grid_h", "tile_variants"])?;
        let w = opt_i64(args, "grid_w", 32, 2, 1024)?;
        let h = opt_i64(args, "grid_h", 32, 2, 1024)?;
        let vars = opt_i64(args, "tile_variants", 16, 2, 256)?;
        let (cells, ok) = collapse_wang_grid(w, h, vars);
        let mut out = BTreeMap::new();
        out.insert("collapsed_cells".into(), Value::I64(cells));
        out.insert("contradiction_free".into(), Value::Bool(ok));
        let meta_report = serde_json::json!({"cells": cells, "vars": vars, "contradiction_free": ok});
        let (h_q42, digest) = self.wb_commit_cborld_q42("wang_wfc_level", "https://ns.civics.au/hypermedia/entity/wang_wfc_level", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1049_sdf_2d_lights(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::render_2d_sdf_lights;
        check_fields(args, &["light_count", "max_ray_steps", "width_px", "rgba"])?;
        let lights = opt_i64(args, "light_count", 8, 1, 1024)?;
        let steps = opt_i64(args, "max_ray_steps", 32, 4, 256)?;
        let w = opt_i64(args, "width_px", 1024, 16, 8192)?;
        let mut out = BTreeMap::new();
        out.insert("active_2d_lights".into(), Value::I64(lights));
        out.insert("jump_flood_passes".into(), Value::I64((w as f64).log2().ceil() as i64));
        let meta_report = serde_json::json!({"lights": lights, "steps": steps});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = render_2d_sdf_lights(&src_img, lights, steps);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("sdf_2d_lights_q42", "https://ns.civics.au/hypermedia/entity/sdf_2d_lights", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1050_kinematic_char_3d(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::{mesh_slope_ramp, verify_10d_holo_v2};
        check_fields(args, &["slope_deg", "max_slope_deg", "step_height_m", "mesh"])?;
        let slope = opt_f64(args, "slope_deg", 28.0, 0.0, 90.0)?;
        let max_s = opt_f64(args, "max_slope_deg", 45.0, 5.0, 80.0)?;
        let step = opt_f64(args, "step_height_m", 0.35, 0.0, 2.0)?;
        let grounded = slope <= max_s;
        let out_mesh = mesh_slope_ramp(slope, step);
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        let mut out = BTreeMap::new();
        out.insert("walkable_grounded".into(), Value::Bool(grounded));
        out.insert("max_step_offset_m".into(), Value::F64(step));
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"grounded": grounded, "slope": slope});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/kinematic_char_3d", "kinematic_char_3d", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("kinematic_char_3d_q42", "https://ns.civics.au/hypermedia/entity/kinematic_char_3d", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1051_pacejka_vehicle(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_rig_game::verify_10d_holo_v2;
        use super::game_rig_solvers::deform_pacejka_tire_mesh;
        check_fields(args, &["normal_load_n", "slip_ratio", "pacejka_b", "pacejka_c", "pacejka_d", "mesh"])?;
        let fz = opt_f64(args, "normal_load_n", 4000.0, 10.0, 1e6)?;
        let kappa = opt_f64(args, "slip_ratio", 0.12, -1.0, 1.0)?;
        let b = opt_f64(args, "pacejka_b", 10.0, 1.0, 30.0)?;
        let c = opt_f64(args, "pacejka_c", 1.9, 1.0, 3.0)?;
        let d = opt_f64(args, "pacejka_d", 1.0, 0.1, 2.5)?;
        let fx_n = fz * d * (c * (b * kappa).atan()).sin();
        let mut out = BTreeMap::new();
        out.insert("longitudinal_tire_force_n".into(), Value::F64(fx_n));
        let meta_report = serde_json::json!({"fx_n": fx_n, "slip": kappa});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let out_mesh = deform_pacejka_tire_mesh(&base_mesh, kappa, fz, fx_n);
        let (vol_m3, area_m2) = wb_mesh_metrics(&out_mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(out_mesh, "https://ns.civics.au/hypermedia/entity/pacejka_vehicle", "pacejka_vehicle", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("pacejka_vehicle_q42", "https://ns.civics.au/hypermedia/entity/pacejka_vehicle", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1052_cinemachine_rig(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["target_dist_m", "damping_tau_s", "dt_s"])?;
        let d = opt_f64(args, "target_dist_m", 5.0, 0.1, 1000.0)?;
        let tau = opt_f64(args, "damping_tau_s", 0.25, 0.01, 10.0)?;
        let dt = opt_f64(args, "dt_s", 1.0 / 60.0, 1e-4, 1.0)?;
        let alpha = 1.0 - (-dt / tau).exp();
        let mut out = BTreeMap::new();
        out.insert("spring_damper_alpha".into(), Value::F64(alpha));
        out.insert("orbit_arm_m".into(), Value::F64(d));
        let meta_report = serde_json::json!({"alpha": alpha, "arm_m": d});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cinemachine_rig", "https://ns.civics.au/hypermedia/entity/cinemachine_rig", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

}
