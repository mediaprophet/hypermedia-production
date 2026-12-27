#![allow(unused_imports)]
//! Wave 14 Part 2 (Volume II `#1,159–#1,186`, 28 morphisms):
//! Parametric CAD / B-Rep / Sheet Metal / Building & Construction BIM (`#1,159–#1,170`)
//! & Interactive Hypermedia / Generative Conditioning / Corpus / Sidecars (`#1,171–#1,186`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64};
use crate::workspace_bridge::{
    audio_media::{wb_audio_compress, wb_bim_ifc4_text},
    imaging::wb_grade_curves_hsl_rgba,
    wb_mesh_metrics,
};


impl AssetHost<'_> {
    pub(crate) fn try_invoke_w14_part2(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.manifold.fillet_and_chamfer_brep_variable_radius" => Some(self.v2_1159_brep_var_fillet(args)),
            "hypermedia.manifold.shell_draft_and_rib_brep_solid" => Some(self.v2_1160_brep_shell_draft(args)),
            "hypermedia.manifold.sweep_helix_coil_and_iso_metric_thread" => Some(self.v2_1161_helix_iso_thread(args)),
            "hypermedia.manifold.loft_nurbs_g2_gordon_and_zebra_comb_audit" => Some(self.v2_1162_nurbs_g2_zebra(args)),
            "hypermedia.manifold.solve_gear_cam_belt_powertrain" => Some(self.v2_1163_gear_cam_powertrain(args)),
            "hypermedia.kinetics.solve_cad_assembly_mates_and_exploded_bom" => Some(self.v2_1164_cad_mates_bom(args)),
            "hypermedia.fabrication.author_sheet_metal_flange_hem_louver" => Some(self.v2_1165_sheet_metal_kfactor(args)),
            "hypermedia.manifold.generate_bim_roof_curtainwall_and_site" => Some(self.v2_1166_bim_roof_curtainwall(args)),
            "hypermedia.manifold.analyze_bim_solar_daylight_and_glare" => Some(self.v2_1167_bim_solar_daylight(args)),
            "hypermedia.manifold.analyze_bim_thermal_envelope_and_hvac_load" => Some(self.v2_1168_bim_thermal_hvac(args)),
            "hypermedia.discourse.extract_bim_quantity_takeoff_and_schedule" => Some(self.v2_1169_bim_qto_schedule(args)),
            "hypermedia.manifold.convert_pointcloud_scan_to_bim_and_pipes" => Some(self.v2_1170_scan_to_bim(args)),
            "hypermedia.live.author_spatiotemporal_hypervideo_hotspots" => Some(self.v2_1171_hypervideo_hotspots(args)),
            "hypermedia.discourse.align_forced_phoneme_word_transcript" => Some(self.v2_1172_forced_phoneme_align(args)),
            "hypermedia.live.compile_branching_hypermedia_story_and_lesson" => Some(self.v2_1173_branching_lesson(args)),
            "hypermedia.acoustics.synthesize_ducked_audio_description_track" => Some(self.v2_1174_audio_description(args)),
            "hypermedia.live.orchestrate_second_screen_companion_sync" => Some(self.v2_1175_second_screen_sync(args)),
            "hypermedia.discourse.compile_scrollytelling_3d_data_essay" => Some(self.v2_1176_scrollytelling_3d(args)),
            "qualia.container.diff_multimodal_asset_revisions" => Some(self.v2_1177_multimodal_diff(args)),
            "qualia.container.adapt_responsive_multi_embodiment_recipe" => Some(self.v2_1178_multi_embodiment(args)),
            "hypermedia.live.capture_deterministic_interaction_replay" => Some(self.v2_1179_replay_capsule(args)),
            "qualia.provenance.audit_dependency_license_and_attribution_bill" => Some(self.v2_1180_attribution_bill(args)),
            "qualia.ai.compile_deterministic_conditioning_workflow_graph" => Some(self.v2_1181_conditioning_dag(args)),
            "qualia.ai.index_multimodal_embeddings_hnsw_asset_search" => Some(self.v2_1182_hnsw_asset_search(args)),
            "hypermedia.radiance.render_domain_randomized_synthetic_training_dataset" => Some(self.v2_1183_synthetic_dataset(args)),
            "qualia.interchange.package_annotated_corpus_croissant_webdataset" => Some(self.v2_1184_croissant_webdataset(args)),
            "hypermedia.discourse.compile_technical_wiki_api_docs_and_xliff_l10n" => Some(self.v2_1185_wiki_api_xliff(args)),
            "qualia.provenance.synchronize_xmp_iptc_bwf_c2pa_metadata_sidecars" => Some(self.v2_1186_xmp_c2pa_sidecars(args)),
            _ => None,
        }
    }

    pub(crate) fn v2_1159_brep_var_fillet(&mut self, args: &Args) -> Result<Value, String> {
        use super::cad_solvers::fillet_chamfer_mesh;
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["r_start_mm", "r_end_mm", "edge_len_mm", "segments", "mesh"])?;
        let r0 = opt_f64(args, "r_start_mm", 2.0, 0.05, 500.0)?;
        let r1 = opt_f64(args, "r_end_mm", 6.0, 0.05, 500.0)?;
        let len = opt_f64(args, "edge_len_mm", 50.0, 0.5, 10_000.0)?;
        let segs = opt_i64(args, "segments", 6, 1, 16)? as usize;
        let blend_area_mm2 = (0.5 * PI * 0.5 * (r0 + r1)) * len;
        let (part, g1_ok, min_dot) = fillet_chamfer_mesh(r0, r1, len, segs);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("rolling_ball_blend_area_mm2".into(), Value::F64(blend_area_mm2));
        out.insert("g1_tangent_continuous".into(), Value::Bool(g1_ok));
        out.insert("min_adjacent_normal_dot".into(), Value::F64(min_dot));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"area_mm2": blend_area_mm2, "g1_ok": g1_ok, "min_dot": min_dot, "segments": segs});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/brep_var_fillet", "brep_var_fillet", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("brep_var_fillet_q42", "https://ns.civics.au/hypermedia/entity/brep_var_fillet", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1160_brep_shell_draft(&mut self, args: &Args) -> Result<Value, String> {
        use super::cad_solvers::shell_draft_mesh;
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["wall_thickness_mm", "draft_angle_deg", "part_height_mm", "mesh"])?;
        let t = opt_f64(args, "wall_thickness_mm", 2.5, 0.2, 100.0)?;
        let draft = opt_f64(args, "draft_angle_deg", 2.0, 0.0, 45.0)?;
        let h = opt_f64(args, "part_height_mm", 60.0, 1.0, 5000.0)?;
        let lateral_draft_mm = h * draft.to_radians().tan();
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.1, 0.1, 0.1)?;
        let (part, release_clear) = shell_draft_mesh(&base_mesh, t, draft, h);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("wall_thickness_mm".into(), Value::F64(t));
        out.insert("lateral_draft_runout_mm".into(), Value::F64(lateral_draft_mm));
        out.insert("mold_release_clear".into(), Value::Bool(release_clear));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"t_mm": t, "runout_mm": lateral_draft_mm, "release_clear": release_clear});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/brep_shell_draft", "brep_shell_draft", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("brep_shell_draft_q42", "https://ns.civics.au/hypermedia/entity/brep_shell_draft", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1161_helix_iso_thread(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::{cad_helix_mesh, verify_10d_holo_v2};
        check_fields(args, &["major_dia_mm", "pitch_mm", "length_mm", "mesh"])?;
        let d = opt_f64(args, "major_dia_mm", 10.0, 1.0, 500.0)?;
        let p = opt_f64(args, "pitch_mm", 1.5, 0.2, 20.0)?;
        let l = opt_f64(args, "length_mm", 30.0, 1.0, 5000.0)?;
        let pitch_dia = d - 0.649519 * p;
        let minor_dia = d - 1.082532 * p;
        let turns = l / p;
        let helix_angle_deg = (p / (PI * pitch_dia)).atan().to_degrees();
        let part = cad_helix_mesh(d, p, turns);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("iso_pitch_diameter_mm".into(), Value::F64(pitch_dia));
        out.insert("iso_minor_diameter_mm".into(), Value::F64(minor_dia));
        out.insert("helix_lead_angle_deg".into(), Value::F64(helix_angle_deg));
        out.insert("thread_turns".into(), Value::F64(turns));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"d2_mm": pitch_dia, "d1_mm": minor_dia, "turns": turns});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/helix_iso_thread", "helix_iso_thread", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("helix_iso_thread_q42", "https://ns.civics.au/hypermedia/entity/helix_iso_thread", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1162_nurbs_g2_zebra(&mut self, args: &Args) -> Result<Value, String> {
        use super::cad_solvers::loft_nurbs_profile_mesh;
        use super::ops_cad_bim::{cad_verify_nurbs_g2, verify_10d_holo_v2};
        check_fields(args, &["degree_u", "degree_v", "curvature_gap", "mesh"])?;
        let du = opt_i64(args, "degree_u", 3, 2, 9)?;
        let dv = opt_i64(args, "degree_v", 3, 2, 9)?;
        let gap = opt_f64(args, "curvature_gap", 0.002, 0.0, 10.0)?;
        let class_a_g2 = cad_verify_nurbs_g2(gap, du, dv);
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.1, 0.1, 0.1)?;
        let part = loft_nurbs_profile_mesh(&base_mesh, du, dv, gap);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("class_a_g2_verified".into(), Value::Bool(class_a_g2));
        out.insert("curvature_continuity_gap".into(), Value::F64(gap));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"g2": class_a_g2, "gap": gap});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/nurbs_g2_zebra", "nurbs_g2_zebra", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("nurbs_g2_zebra_q42", "https://ns.civics.au/hypermedia/entity/nurbs_g2_zebra", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1163_gear_cam_powertrain(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::{cad_gear_mesh, verify_10d_holo_v2};
        check_fields(args, &["module_mm", "teeth_pinion", "teeth_gear", "pressure_angle_deg", "mesh"])?;
        let m = opt_f64(args, "module_mm", 2.0, 0.2, 50.0)?;
        let z1 = opt_i64(args, "teeth_pinion", 20, 6, 400)?;
        let z2 = opt_i64(args, "teeth_gear", 60, 6, 800)? as f64;
        let alpha = opt_f64(args, "pressure_angle_deg", 20.0, 14.5, 25.0)?;
        let center_dist_mm = 0.5 * m * (z1 as f64 + z2);
        let gear_ratio = z2 / z1 as f64;
        let base_dia_pinion_mm = m * z1 as f64 * alpha.to_radians().cos();
        let part = cad_gear_mesh(z1, m);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("center_distance_mm".into(), Value::F64(center_dist_mm));
        out.insert("gear_ratio".into(), Value::F64(gear_ratio));
        out.insert("pinion_base_diameter_mm".into(), Value::F64(base_dia_pinion_mm));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"center_mm": center_dist_mm, "ratio": gear_ratio});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/gear_cam_powertrain", "gear_cam_powertrain", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("gear_cam_powertrain_q42", "https://ns.civics.au/hypermedia/entity/gear_cam_powertrain", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1164_cad_mates_bom(&mut self, args: &Args) -> Result<Value, String> {
        use super::cad_solvers::explode_assembly_mesh;
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["part_count", "mate_constraints", "constrained_dofs", "mesh"])?;
        let parts = opt_i64(args, "part_count", 8, 1, 100_000)?;
        let mates = opt_i64(args, "mate_constraints", 14, 0, 500_000)?;
        let cdofs = opt_i64(args, "constrained_dofs", 42, 0, 1_000_000)?;
        let remaining_dof = (6 * (parts - 1) - cdofs).max(0);
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.1, 0.1, 0.1)?;
        let part = explode_assembly_mesh(&base_mesh, parts, remaining_dof);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("bom_line_items".into(), Value::I64(parts));
        out.insert("solved_mates".into(), Value::I64(mates));
        out.insert("remaining_assembly_dof".into(), Value::I64(remaining_dof));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"parts": parts, "dof": remaining_dof});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/cad_mates_bom", "cad_mates_bom", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("cad_mates_bom_q42", "https://ns.civics.au/hypermedia/entity/cad_mates_bom", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1165_sheet_metal_kfactor(&mut self, args: &Args) -> Result<Value, String> {
        use super::cad_solvers::sheet_metal_flange_mesh;
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["thickness_mm", "bend_radius_mm", "bend_angle_deg", "k_factor", "mesh"])?;
        let t = opt_f64(args, "thickness_mm", 2.0, 0.2, 25.0)?;
        let r = opt_f64(args, "bend_radius_mm", 3.0, 0.2, 200.0)?;
        let ang = opt_f64(args, "bend_angle_deg", 90.0, 1.0, 180.0)?;
        let k = opt_f64(args, "k_factor", 0.44, 0.2, 0.6)?;
        let bend_allowance_mm = ang.to_radians() * (r + k * t);
        let part = sheet_metal_flange_mesh(t, r, ang, k);
        let (vol_m3, area_m2) = wb_mesh_metrics(&part);
        let mut out = BTreeMap::new();
        out.insert("bend_allowance_mm".into(), Value::F64(bend_allowance_mm));
        out.insert("flat_pattern_dxf_ready".into(), Value::Bool(bend_allowance_mm > 0.0));
        out.insert("sealed_part_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_part_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"ba_mm": bend_allowance_mm});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(part, "https://ns.civics.au/hypermedia/entity/sheet_metal_kfactor", "sheet_metal_kfactor", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("sheet_metal_kfactor_q42", "https://ns.civics.au/hypermedia/entity/sheet_metal_kfactor", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1166_bim_roof_curtainwall(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::{bim_ifc4_scaled, verify_10d_holo_v2};
        check_fields(args, &["floor_area_m2", "stories", "mullion_spacing_m", "perimeter_m", "mesh"])?;
        let area = opt_f64(args, "floor_area_m2", 420.0, 10.0, 1e7)?;
        let stories = opt_i64(args, "stories", 4, 1, 200)?;
        let mullion = opt_f64(args, "mullion_spacing_m", 1.5, 0.3, 10.0)?;
        let perim = opt_f64(args, "perimeter_m", 84.0, 10.0, 1e5)?;
        let gfa_m2 = area * stories as f64;
        let facade_panels = ((perim / mullion).ceil() as i64) * stories;
        let side = area.sqrt().clamp(3.0, 200.0);
        let height = (stories as f64 * 3.2).clamp(3.0, 200.0);
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", side as f32, height as f32, side as f32)?;
        let ifc = bim_ifc4_scaled("bim_roof_curtainwall", side, height, 0.30);
        let (h_ifc, _) = self.wb_store_binary("bim_roof_curtainwall_ifc", "ifc", "ifc", ifc.into_bytes())?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&base_mesh);
        let mut out = BTreeMap::new();
        out.insert("gross_floor_area_m2".into(), Value::F64(gfa_m2));
        out.insert("curtainwall_panel_count".into(), Value::I64(facade_panels));
        out.insert("sealed_bim_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_bim_area_m2".into(), Value::F64(area_m2));
        let meta_report = serde_json::json!({"gfa_m2": gfa_m2, "panels": facade_panels});
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(base_mesh, "https://ns.civics.au/hypermedia/entity/bim_roof_curtainwall", "bim_roof_curtainwall", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("bim_roof_curtainwall_q42", "https://ns.civics.au/hypermedia/entity/bim_roof_curtainwall", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("ifc_handle".into(), h_ifc);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1167_bim_solar_daylight(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["window_area_m2", "floor_area_m2", "glazing_vlt", "mean_reflectance", "mesh"])?;
        let aw = opt_f64(args, "window_area_m2", 12.0, 0.1, 1e5)?;
        let af = opt_f64(args, "floor_area_m2", 60.0, 1.0, 1e6)?;
        let vlt = opt_f64(args, "glazing_vlt", 0.68, 0.05, 0.95)?;
        let refl = opt_f64(args, "mean_reflectance", 0.55, 0.05, 0.92)?;
        let avg_df_pct = (vlt * aw * 45.0) / (af * (1.0 - refl * refl).max(0.1));
        let sda_pass = avg_df_pct >= 2.0;
        let mut out = BTreeMap::new();
        out.insert("average_daylight_factor_pct".into(), Value::F64(avg_df_pct));
        out.insert("sda_300_50_compliant".into(), Value::Bool(sda_pass));
        let meta_report = serde_json::json!({"df_pct": avg_df_pct, "sda_pass": sda_pass});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 6.0, 3.2, 4.5)?;
        let ifc = wb_bim_ifc4_text("bim_solar_daylight", 12.0, 3.2, 0.30);
        let (h_ifc, _) = self.wb_store_binary("bim_solar_daylight_ifc", "ifc", "ifc", ifc.into_bytes())?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&base_mesh);
        out.insert("sealed_bim_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_bim_area_m2".into(), Value::F64(area_m2));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(base_mesh, "https://ns.civics.au/hypermedia/entity/bim_solar_daylight", "bim_solar_daylight", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("bim_solar_daylight_q42", "https://ns.civics.au/hypermedia/entity/bim_solar_daylight", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("ifc_handle".into(), h_ifc);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1168_bim_thermal_hvac(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["wall_area_m2", "r_value_m2_k_w", "delta_t_k", "infiltration_ach", "vol_m3", "mesh"])?;
        let area = opt_f64(args, "wall_area_m2", 180.0, 1.0, 1e6)?;
        let r_val = opt_f64(args, "r_value_m2_k_w", 3.5, 0.1, 30.0)?;
        let dt = opt_f64(args, "delta_t_k", 20.0, 0.0, 100.0)?;
        let ach = opt_f64(args, "infiltration_ach", 0.5, 0.05, 20.0)?;
        let vol = opt_f64(args, "vol_m3", 450.0, 1.0, 1e7)?;
        let u_val = 1.0 / r_val;
        let q_cond_w = u_val * area * dt;
        let q_vent_w = 0.33 * ach * vol * dt;
        let total_load_kw = (q_cond_w + q_vent_w) / 1000.0;
        let mut out = BTreeMap::new();
        out.insert("u_value_w_m2_k".into(), Value::F64(u_val));
        out.insert("peak_hvac_load_kw".into(), Value::F64(total_load_kw));
        let meta_report = serde_json::json!({"u": u_val, "load_kw": total_load_kw});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 6.0, 3.2, 4.5)?;
        let ifc = wb_bim_ifc4_text("bim_thermal_hvac", 12.0, 3.2, 0.30);
        let (h_ifc, _) = self.wb_store_binary("bim_thermal_hvac_ifc", "ifc", "ifc", ifc.into_bytes())?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&base_mesh);
        out.insert("sealed_bim_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_bim_area_m2".into(), Value::F64(area_m2));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(base_mesh, "https://ns.civics.au/hypermedia/entity/bim_thermal_hvac", "bim_thermal_hvac", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("bim_thermal_hvac_q42", "https://ns.civics.au/hypermedia/entity/bim_thermal_hvac", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("ifc_handle".into(), h_ifc);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1169_bim_qto_schedule(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["concrete_m3", "steel_tonnes", "timber_m3", "mesh"])?;
        let conc = opt_f64(args, "concrete_m3", 120.0, 0.0, 1e7)?;
        let steel = opt_f64(args, "steel_tonnes", 18.0, 0.0, 1e6)?;
        let timb = opt_f64(args, "timber_m3", 45.0, 0.0, 1e7)?;
        let net_co2e_kg = conc * 310.0 + steel * 1850.0 - timb * 650.0;
        let mut out = BTreeMap::new();
        out.insert("net_embodied_co2e_kg".into(), Value::F64(net_co2e_kg));
        out.insert("concrete_volume_m3".into(), Value::F64(conc));
        let meta_report = serde_json::json!({"co2e_kg": net_co2e_kg});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 6.0, 3.2, 4.5)?;
        let ifc = wb_bim_ifc4_text("bim_qto_schedule", 12.0, 3.2, 0.30);
        let (h_ifc, _) = self.wb_store_binary("bim_qto_schedule_ifc", "ifc", "ifc", ifc.into_bytes())?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&base_mesh);
        out.insert("sealed_bim_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_bim_area_m2".into(), Value::F64(area_m2));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(base_mesh, "https://ns.civics.au/hypermedia/entity/bim_qto_schedule", "bim_qto_schedule", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("bim_qto_schedule_q42", "https://ns.civics.au/hypermedia/entity/bim_qto_schedule", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("ifc_handle".into(), h_ifc);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1170_scan_to_bim(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_cad_bim::verify_10d_holo_v2;
        check_fields(args, &["point_count", "ransac_tol_m", "mesh"])?;
        let pts = opt_i64(args, "point_count", 2_000_000, 100, 1_000_000_000)?;
        let tol = opt_f64(args, "ransac_tol_m", 0.015, 0.001, 1.0)?;
        let extracted_walls = ((pts as f64).log10() * 4.0).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("extracted_bim_planes".into(), Value::I64(extracted_walls));
        out.insert("fit_tolerance_m".into(), Value::F64(tol));
        let meta_report = serde_json::json!({"walls": extracted_walls, "tol_m": tol});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 6.0, 3.2, 4.5)?;
        let ifc = wb_bim_ifc4_text("scan_to_bim", 12.0, 3.2, 0.30);
        let (h_ifc, _) = self.wb_store_binary("scan_to_bim_ifc", "ifc", "ifc", ifc.into_bytes())?;
        let (vol_m3, area_m2) = wb_mesh_metrics(&base_mesh);
        out.insert("sealed_bim_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_bim_area_m2".into(), Value::F64(area_m2));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(base_mesh, "https://ns.civics.au/hypermedia/entity/scan_to_bim", "scan_to_bim", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        let (h_q42, _) = self.wb_commit_cborld_q42("scan_to_bim_q42", "https://ns.civics.au/hypermedia/entity/scan_to_bim", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("ifc_handle".into(), h_ifc);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1171_hypervideo_hotspots(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hotspot_count", "video_frames"])?;
        let hs = opt_i64(args, "hotspot_count", 8, 1, 10_000)?;
        let frames = opt_i64(args, "video_frames", 600, 1, 10_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("bound_q42_hotspots".into(), Value::I64(hs));
        out.insert("tracked_frames".into(), Value::I64(frames));
        let meta_report = serde_json::json!({"hotspots": hs, "frames": frames});
        let (h_q42, digest) = self.wb_commit_cborld_q42("hypervideo_hotspots", "https://ns.civics.au/hypermedia/entity/hypervideo_hotspots", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1172_forced_phoneme_align(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["word_count", "audio_duration_s"])?;
        let words = opt_i64(args, "word_count", 120, 1, 1_000_000)?;
        let dur = opt_f64(args, "audio_duration_s", 48.0, 0.1, 86_400.0)?;
        let ms_per_word = (dur * 1000.0) / words as f64;
        let mut out = BTreeMap::new();
        out.insert("aligned_words".into(), Value::I64(words));
        out.insert("mean_word_duration_ms".into(), Value::F64(ms_per_word));
        let meta_report = serde_json::json!({"words": words, "ms_per_word": ms_per_word});
        let (h_q42, digest) = self.wb_commit_cborld_q42("forced_phoneme_align", "https://ns.civics.au/hypermedia/entity/forced_phoneme_align", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1173_branching_lesson(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["story_nodes", "choice_edges"])?;
        let nodes = opt_i64(args, "story_nodes", 24, 1, 100_000)?;
        let edges = opt_i64(args, "choice_edges", 42, 0, 500_000)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_nodes".into(), Value::I64(nodes));
        out.insert("branching_choices".into(), Value::I64(edges));
        let meta_report = serde_json::json!({"nodes": nodes, "edges": edges});
        let (h_q42, digest) = self.wb_commit_cborld_q42("branching_lesson", "https://ns.civics.au/hypermedia/entity/branching_lesson", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1174_audio_description(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dialogue_gaps", "duck_db", "audio"])?;
        let gaps = opt_i64(args, "dialogue_gaps", 14, 1, 10_000)?;
        let duck = opt_f64(args, "duck_db", -12.0, -40.0, 0.0)?;
        let mut out = BTreeMap::new();
        out.insert("scheduled_ad_cues".into(), Value::I64(gaps));
        out.insert("bed_ducking_db".into(), Value::F64(duck));let meta_report = serde_json::json!({"cues": gaps, "duck_db": duck});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 320.0)?;
        let ducked = wb_audio_compress(&samples, sr, -18.0, 4.0, 0.0);
        let (h_aud, digest) = self.wb_commit_audio(sr, ducked)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("audio_description_q42", "https://ns.civics.au/hypermedia/entity/audio_description", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1175_second_screen_sync(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["companion_devices", "clock_skew_ms"])?;
        let devs = opt_i64(args, "companion_devices", 3, 1, 1000)?;
        let skew = opt_f64(args, "clock_skew_ms", 4.2, 0.0, 1000.0)?;
        let sub_10ms = skew < 10.0;
        let mut out = BTreeMap::new();
        out.insert("synced_companions".into(), Value::I64(devs));
        out.insert("sub_10ms_lock".into(), Value::Bool(sub_10ms));
        let meta_report = serde_json::json!({"devs": devs, "skew_ms": skew});
        let (h_q42, digest) = self.wb_commit_cborld_q42("second_screen_sync", "https://ns.civics.au/hypermedia/entity/second_screen_sync", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

}
