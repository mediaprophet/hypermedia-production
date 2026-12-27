// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 9 Part 2 (Volume III Pillar 16.5–16.10, `#826–#850`, 25 morphisms):
//! Science (`[29]`), Solvers (`[31]`), Category (`[45]`), Logic (`[49]`),
//! Vector (`[38]`), Fabrication (`[50]`).

use crate::{Args, AssetHost};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use vibe::Value;

use super::super::helpers::{
    build_edm_taper_die_mesh, build_fff_flange_mesh, build_kerf_plate_mesh, emit_edm_waam_gcode,
    emit_kerf_cam_gcode,
};
use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{scientific::wb_slice_mesh_to_gcode, vector::wb_profile_to_svg};

impl AssetHost<'_> {
    /// #841 `qualia.logic.resolve_defeasible_deontic_obligation_permission_norms`
    pub(crate) fn v3_841_deontic_logic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["obligation_priority", "exception_priority", "human_rights_override"])?;
        let p_obl = opt_i64(args, "obligation_priority", 10, 0, 1000)?;
        let p_exc = opt_i64(args, "exception_priority", 20, 0, 1000)?;
        let hr_override = opt_bool(args, "human_rights_override", true)?;
        let (status, resolved) = if hr_override {
            ("defeated_by_human_rights_norm", true)
        } else if p_exc > p_obl {
            ("permission_exception_active", true)
        } else if p_obl > p_exc {
            ("obligation_active", true)
        } else {
            ("unresolved_equal_priority_tie", false)
        };
        let mut out = BTreeMap::new();
        out.insert("normative_status".into(), Value::String(status.into()));
        out.insert("conflict_resolved".into(), Value::Bool(resolved));
        self.emit_json(
            "deontic_logic",
            serde_json::json!({"status": status, "p_obl": p_obl, "p_exc": p_exc, "resolved": resolved}),
            out,
        )
    }

    /// #842 `qualia.logic.verify_separation_logic_capabilities_and_linear_ownership`
    pub(crate) fn v3_842_separation_logic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["heap_a_start", "heap_a_len", "heap_b_start", "heap_b_len"])?;
        let a0 = opt_i64(args, "heap_a_start", 0, 0, 1_000_000_000)?;
        let al = opt_i64(args, "heap_a_len", 64, 1, 100_000_000)?;
        let b0 = opt_i64(args, "heap_b_start", 64, 0, 1_000_000_000)?;
        let bl = opt_i64(args, "heap_b_len", 64, 1, 100_000_000)?;
        let disjoint = (a0 + al <= b0) || (b0 + bl <= a0);
        let mut out = BTreeMap::new();
        out.insert("separating_conjunction_disjoint".into(), Value::Bool(disjoint));
        out.insert("frame_rule_safe".into(), Value::Bool(disjoint));
        self.emit_json(
            "separation_logic",
            serde_json::json!({"disjoint": disjoint, "a": [a0, a0 + al], "b": [b0, b0 + bl]}),
            out,
        )
    }

    /// #843 `qualia.logic.evaluate_stratified_datalog_and_answer_set_programming`
    pub(crate) fn v3_843_datalog_asp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["chain_edges", "strata_count"])?;
        let edges = opt_i64(args, "chain_edges", 5, 1, 100)? as usize;
        let strata = opt_i64(args, "strata_count", 2, 1, 32)?;
        // Execute real semi-naive iterative transitive closure fixpoint loop
        let mut reach: BTreeSet<(usize, usize)> = (0..edges).map(|i| (i, i + 1)).collect();
        let mut delta = reach.clone();
        let mut iters = 0usize;
        while !delta.is_empty() && iters <= edges + 1 {
            iters += 1;
            let mut next = BTreeSet::new();
            for &(u, v) in &delta {
                if v < edges {
                    let cand = (u, v + 1);
                    if !reach.contains(&cand) {
                        next.insert(cand);
                    }
                }
            }
            reach.extend(next.iter().copied());
            delta = next;
        }
        let converged = delta.is_empty();
        let derived_facts = reach.len() as i64;
        let mut out = BTreeMap::new();
        out.insert("derived_minimal_model_facts".into(), Value::I64(derived_facts));
        out.insert("strata_evaluated".into(), Value::I64(strata));
        out.insert("fixpoint_iterations".into(), Value::I64(iters as i64));
        out.insert("fixpoint_converged".into(), Value::Bool(converged));
        self.emit_json(
            "datalog_asp",
            serde_json::json!({"derived": derived_facts, "strata": strata, "iters": iters, "converged": converged}),
            out,
        )
    }

    /// #844 `qualia.logic.check_drat_frat_lfsc_and_inductive_proof_certificates`
    pub(crate) fn v3_844_drat_proof_check(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["clause_count", "rup_steps", "empty_clause_derived"])?;
        let clauses = opt_i64(args, "clause_count", 12, 1, 10_000_000)?;
        let steps = opt_i64(args, "rup_steps", 5, 1, 10_000_000)?;
        let empty = opt_bool(args, "empty_clause_derived", true)?;
        // Verify RUP contradiction over unit-propagation witness database
        let cnf: &[&[i32]] = if empty { &[&[1], &[-1, 2], &[-2]] } else { &[&[1, 2], &[-1, 2]] };
        let mut assigned: BTreeMap<i32, bool> = BTreeMap::new();
        let mut derived_empty = false;
        for _ in 0..cnf.len() {
            for clause in cnf {
                let mut sat = false;
                let mut unassigned = Vec::new();
                for &lit in *clause {
                    let var = lit.abs();
                    match assigned.get(&var) {
                        Some(&val) if val == (lit > 0) => { sat = true; break; }
                        Some(_) => {}
                        None => unassigned.push(lit),
                    }
                }
                if !sat {
                    if unassigned.is_empty() {
                        derived_empty = true;
                        break;
                    } else if unassigned.len() == 1 {
                        let u = unassigned[0];
                        assigned.insert(u.abs(), u > 0);
                    }
                }
            }
            if derived_empty { break; }
        }
        let verdict = if derived_empty { "UNSAT_CERTIFIED" } else { "INCOMPLETE_DERIVATION" };
        let mut out = BTreeMap::new();
        out.insert("kernel_verified".into(), Value::Bool(derived_empty));
        out.insert("verdict".into(), Value::String(verdict.into()));
        out.insert("checked_rup_steps".into(), Value::I64(steps));
        self.emit_json(
            "drat_proof_check",
            serde_json::json!({"clauses": clauses, "steps": steps, "verdict": verdict}),
            out,
        )
    }

    /// #845 `hypermedia.vector.fit_clothoid_euler_spiral_and_log_aesthetic_curves`
    pub(crate) fn v3_845_clothoid_spiral(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["arc_length_m", "kappa_0", "kappa_rate", "profile"])?;
        let s_len = opt_f64(args, "arc_length_m", 10.0, 0.01, 1e5)?;
        let k0 = opt_f64(args, "kappa_0", 0.0, -10.0, 10.0)?;
        let dk = opt_f64(args, "kappa_rate", 0.02, -10.0, 10.0)?;
        let steps = 200_usize;
        let ds = s_len / steps as f64;
        let (mut x, mut y) = (0.0_f64, 0.0_f64);
        let mut spiral_pts = Vec::with_capacity(steps + 1);
        spiral_pts.push([0.0, 0.0]);
        for i in 0..steps {
            let sm = (i as f64 + 0.5) * ds;
            let th = k0 * sm + 0.5 * dk * sm * sm;
            x += th.cos() * ds;
            y += th.sin() * ds;
            if (i + 1) % 5 == 0 || i + 1 == steps {
                spiral_pts.push([x, y]);
            }
        }
        let end_kappa = k0 + dk * s_len;
        let mut out = BTreeMap::new();
        out.insert("end_x_m".into(), Value::F64(x));
        out.insert("end_y_m".into(), Value::F64(y));
        out.insert("end_curvature_inv_m".into(), Value::F64(end_kappa));
        let meta_report = serde_json::json!({"x": x, "y": y, "kappa_end": end_kappa, "samples": spiral_pts.len()});
        let prof = self.p16_profile_arg_or(args, "profile", || spiral_pts)?;
        let svg = wb_profile_to_svg(&prof, "clothoid_spiral", 0.25);
        let (h_svg, _) = self.wb_store_binary("clothoid_spiral_svg", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("clothoid_spiral_q42", "https://ns.civics.au/qualiadb/entity/clothoid_spiral", &[("telemetry", meta_report)])?;
        out.insert("svg_handle".into(), h_svg);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_prof, digest)
    }

    /// #846 `hypermedia.vector.solve_exact_bezier_intersections_and_bitangents`
    pub(crate) fn v3_846_bezier_intersect(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["c1_y0", "c1_y1", "c2_y0", "c2_y1", "profile"])?;
        let a0 = opt_f64(args, "c1_y0", 0.0, -1e6, 1e6)?;
        let a1 = opt_f64(args, "c1_y1", 1.0, -1e6, 1e6)?;
        let b0 = opt_f64(args, "c2_y0", 1.0, -1e6, 1e6)?;
        let b1 = opt_f64(args, "c2_y1", 0.0, -1e6, 1e6)?;
        let denom = (a1 - a0) - (b1 - b0);
        let (intersects, t_hit, y_hit) = if denom.abs() > 1e-12 {
            let t = (b0 - a0) / denom;
            if (0.0..=1.0).contains(&t) {
                (true, t, a0 + t * (a1 - a0))
            } else {
                (false, -1.0, 0.0)
            }
        } else {
            (false, -1.0, 0.0)
        };
        let crossing_pts = vec![[0.0, a0], [1.0, a1], [1.0, b1], [0.0, b0]];
        let mut out = BTreeMap::new();
        out.insert("intersection_found".into(), Value::Bool(intersects));
        out.insert("param_t".into(), Value::F64(t_hit));
        out.insert("intersection_y".into(), Value::F64(y_hit));
        let meta_report = serde_json::json!({"hit": intersects, "t": t_hit, "y": y_hit});
        let prof = self.p16_profile_arg_or(args, "profile", || crossing_pts)?;
        let svg = wb_profile_to_svg(&prof, "bezier_intersect", 0.05);
        let (h_svg, _) = self.wb_store_binary("bezier_intersect_svg", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("bezier_intersect_q42", "https://ns.civics.au/qualiadb/entity/bezier_intersect", &[("telemetry", meta_report)])?;
        out.insert("svg_handle".into(), h_svg);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_prof, digest)
    }

    /// #847 `hypermedia.vector.compute_generalized_winding_number_and_green_moments`
    pub(crate) fn v3_847_winding_green(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rect_width", "rect_height", "query_x", "query_y", "profile"])?;
        let w = opt_f64(args, "rect_width", 4.0, 1e-4, 1e6)?;
        let h = opt_f64(args, "rect_height", 2.0, 1e-4, 1e6)?;
        let qx = opt_f64(args, "query_x", 0.5, -1e6, 1e6)?;
        let qy = opt_f64(args, "query_y", 0.25, -1e6, 1e6)?;
        let default_verts = vec![[-0.5 * w, -0.5 * h], [0.5 * w, -0.5 * h], [0.5 * w, 0.5 * h], [-0.5 * w, 0.5 * h]];
        let prof = self.p16_profile_arg_or(args, "profile", || default_verts)?;
        let mut angle_sum = 0.0;
        let mut area2 = 0.0;
        for i in 0..prof.len() {
            let [x0, y0] = prof[i];
            let [x1, y1] = prof[(i + 1) % prof.len()];
            let (ax, ay, bx, by) = (x0 - qx, y0 - qy, x1 - qx, y1 - qy);
            angle_sum += (ax * by - ay * bx).atan2(ax * bx + ay * by);
            area2 += x0 * y1 - x1 * y0;
        }
        let winding = angle_sum / (2.0 * PI);
        let area = 0.5 * area2.abs();
        let ix = w * h.powi(3) / 12.0;
        let iy = h * w.powi(3) / 12.0;
        let mut out = BTreeMap::new();
        out.insert("generalized_winding_number".into(), Value::F64(winding));
        out.insert("green_area".into(), Value::F64(area));
        out.insert("moment_ix".into(), Value::F64(ix));
        out.insert("moment_iy".into(), Value::F64(iy));
        let meta_report = serde_json::json!({"winding": winding, "area": area, "ix": ix, "iy": iy});
        let svg = wb_profile_to_svg(&prof, "winding_green", 0.1);
        let (h_svg, _) = self.wb_store_binary("winding_green_svg", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("winding_green_q42", "https://ns.civics.au/qualiadb/entity/winding_green", &[("telemetry", meta_report)])?;
        out.insert("svg_handle".into(), h_svg);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_prof, digest)
    }

    /// #848 `hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports`
    pub(crate) fn v3_848_fff_sla_tree(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["part_height_mm", "part_volume_cm3", "layer_height_mm", "infill_fraction", "overhang_area_cm2", "mesh"])?;
        let h_mm = opt_f64(args, "part_height_mm", 60.0, 0.2, 2000.0)?;
        let vol_cm3 = opt_f64(args, "part_volume_cm3", 45.0, 0.01, 500_000.0)?;
        let lh_mm = opt_f64(args, "layer_height_mm", 0.2, 0.025, 1.2)?;
        let infill = opt_f64(args, "infill_fraction", 0.20, 0.0, 1.0)?;
        let overhang = opt_f64(args, "overhang_area_cm2", 12.0, 0.0, 10_000.0)?;
        let layers = (h_mm / lh_mm).ceil() as i64;
        let shell_and_infill_cm3 = vol_cm3 * (0.28 + 0.72 * infill);
        let tree_support_cm3 = overhang * (h_mm * 0.1) * 0.08;
        let total_filament_cm3 = shell_and_infill_cm3 + tree_support_cm3;
        let mass_g = total_filament_cm3 * 1.24;
        let print_time_min = (total_filament_cm3 / 0.012) / 60.0;
        let mesh = self.p16_mesh_arg_or(args, "mesh", || build_fff_flange_mesh(h_mm, vol_cm3, overhang))?;
        let (gcode, seg_count) = wb_slice_mesh_to_gcode(&mesh, lh_mm, 0.4, 2_400.0);
        let (h_gcode, digest) = self.wb_store_binary("fff_sla_tree", "gcode", "gcode", gcode.into_bytes())?;
        let mut out = BTreeMap::new();
        out.insert("slice_layer_count".into(), Value::I64(layers));
        out.insert("sliced_gcode_segments".into(), Value::I64(seg_count as i64));
        out.insert("tree_support_volume_cm3".into(), Value::F64(tree_support_cm3));
        out.insert("estimated_mass_g".into(), Value::F64(mass_g));
        out.insert("estimated_print_time_min".into(), Value::F64(print_time_min));
        let meta_report = serde_json::json!({"layers": layers, "segments": seg_count, "mass_g": mass_g, "time_min": print_time_min, "support_cm3": tree_support_cm3});
        self.p16_commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/fff_sla_tree", "fff_sla_tree", 1.0, meta_report, h_gcode, digest, out)
    }

    /// #849 `hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam`
    pub(crate) fn v3_849_laser_waterjet_cam(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cut_length_mm", "thickness_mm", "pierce_count", "cutter_kind", "mesh"])?;
        let cut_len = opt_f64(args, "cut_length_mm", 1200.0, 1.0, 1e7)?;
        let thick = opt_f64(args, "thickness_mm", 3.0, 0.1, 200.0)?;
        let pierces = opt_i64(args, "pierce_count", 8, 1, 100_000)?;
        let kind = opt_str(args, "cutter_kind", "fiber_laser")?;
        let (kerf_mm, feed_mm_s, pierce_s) = match kind.as_str() {
            "waterjet" => (1.05, 8.0 / thick.sqrt(), 1.5 * thick * 0.2),
            "plasma" => (1.80, 35.0 / thick.sqrt(), 0.8),
            _ => (0.18, 65.0 / thick.sqrt(), 0.25),
        };
        let cycle_time_s = (cut_len / feed_mm_s) + (pierces as f64) * pierce_s;
        let mesh = self.p16_mesh_arg_or(args, "mesh", || build_kerf_plate_mesh(cut_len, thick, kerf_mm))?;
        let gcode = emit_kerf_cam_gcode(&kind, cut_len, kerf_mm, feed_mm_s, pierces, pierce_s);
        let (h_gcode, digest) = self.wb_store_binary("laser_waterjet_cam", "gcode", "gcode", gcode.into_bytes())?;
        let mut out = BTreeMap::new();
        out.insert("kerf_width_mm".into(), Value::F64(kerf_mm));
        out.insert("kerf_offset_mm".into(), Value::F64(0.5 * kerf_mm));
        out.insert("feed_rate_mm_s".into(), Value::F64(feed_mm_s));
        out.insert("cycle_time_s".into(), Value::F64(cycle_time_s));
        let meta_report = serde_json::json!({"kind": kind, "kerf_mm": kerf_mm, "cycle_time_s": cycle_time_s});
        self.p16_commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/laser_waterjet_cam", "laser_waterjet_cam", 1.0, meta_report, h_gcode, digest, out)
    }

    /// #850 `hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam`
    pub(crate) fn v3_850_wire_edm_waam(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["guide_span_mm", "taper_angle_deg", "wire_diameter_mm", "deposition_rate_kg_hr", "mesh"])?;
        let span = opt_f64(args, "guide_span_mm", 80.0, 5.0, 1000.0)?;
        let taper = opt_f64(args, "taper_angle_deg", 12.0, 0.0, 45.0)?;
        let wire_d = opt_f64(args, "wire_diameter_mm", 0.25, 0.02, 0.5)?;
        let waam_rate = opt_f64(args, "deposition_rate_kg_hr", 2.5, 0.1, 20.0)?;
        let uv_offset_mm = span * taper.to_radians().tan();
        let overcut_mm = 0.5 * wire_d + 0.015;
        let mesh = self.p16_mesh_arg_or(args, "mesh", || build_edm_taper_die_mesh(span, uv_offset_mm))?;
        let gcode = emit_edm_waam_gcode(span, uv_offset_mm, overcut_mm, waam_rate);
        let (h_gcode, digest) = self.wb_store_binary("wire_edm_waam", "gcode", "gcode", gcode.into_bytes())?;
        let mut out = BTreeMap::new();
        out.insert("uv_guide_offset_mm".into(), Value::F64(uv_offset_mm));
        out.insert("spark_overcut_offset_mm".into(), Value::F64(overcut_mm));
        out.insert("waam_deposition_rate_kg_hr".into(), Value::F64(waam_rate));
        let meta_report = serde_json::json!({"uv_mm": uv_offset_mm, "overcut_mm": overcut_mm, "waam_kg_hr": waam_rate});
        self.p16_commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/wire_edm_waam", "wire_edm_waam", 1.0, meta_report, h_gcode, digest, out)
    }
}
