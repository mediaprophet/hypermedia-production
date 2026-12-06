//! Clean-room implementations of:
//! - `hypermedia.manifold.compile_structural_frame`
//! - `hypermedia.fabrication.plan_joinery_and_dogbones`
//! - `hypermedia.fabrication.drill_hole_stack_and_thread`
//! - `hypermedia.fabrication.synthesize_enclosure_features`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, record, required, vector};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    /// #296: `hypermedia.manifold.compile_structural_frame`
    pub(crate) fn compile_structural_frame(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "members",
                "profile",
                "width_mm",
                "height_mm",
                "wall_mm",
                "trim",
                "add_gussets",
                "density_kg_m3",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let members = list(required(args, "members")?)?;
        if members.is_empty() || members.len() > 256 {
            return Err("members requires 1 to 256 frame segments".into());
        }
        let profile = opt_str(args, "profile", "box")?;
        if !matches!(profile, "box" | "round_tube" | "i_beam" | "angle" | "channel") {
            return Err(format!("Unsupported frame profile '{profile}'"));
        }
        let trim = opt_str(args, "trim", "miter")?;
        if !matches!(trim, "miter" | "butt" | "tube_cope") {
            return Err(format!("Unsupported trim mode '{trim}'"));
        }
        let w_mm = number(args, "width_mm", 40.0)?;
        let h_mm = number(args, "height_mm", w_mm)?;
        let wall_mm = number(args, "wall_mm", 3.0)?;
        let add_gussets = opt_bool(args, "add_gussets", false)?;
        let density = number(args, "density_kg_m3", 7850.0)?; // structural steel default
        if !(w_mm > 1.0 && h_mm > 1.0 && wall_mm > 0.1 && wall_mm * 2.0 < w_mm.min(h_mm) && density > 0.0) {
            return Err("Invalid frame section dimensions or density".into());
        }
        let epistemic = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let emf_binding = crate::surface_procedural_and_bake::build_emf_surface_binding(
            "compile_structural_frame",
            [0.52, 0.54, 0.58],
            epistemic,
            standpoint,
        )?;

        self.charge(members.len() * 64, 16_384)?;

        let area_mm2 = match profile {
            "round_tube" => {
                let r_o = w_mm * 0.5;
                let r_i = (r_o - wall_mm).max(0.0);
                PI * (r_o * r_o - r_i * r_i)
            }
            "i_beam" => 2.0 * w_mm * wall_mm + (h_mm - 2.0 * wall_mm) * wall_mm,
            "angle" => w_mm * wall_mm + (h_mm - wall_mm) * wall_mm,
            "channel" => h_mm * wall_mm + 2.0 * (w_mm - wall_mm) * wall_mm,
            _ => w_mm * h_mm - (w_mm - 2.0 * wall_mm) * (h_mm - 2.0 * wall_mm),
        };

        let mut pos = Vec::new();
        let mut tris = Vec::new();
        let mut cut_list = Vec::new();
        let mut total_len_mm = 0.0f64;
        let half_w = (w_mm * 0.5e-3) as f32;
        let half_h = (h_mm * 0.5e-3) as f32;

        for (idx, item) in members.iter().enumerate() {
            let mrec = record(item)?;
            let a: [f64; 3] = vector(required(mrec, "start")?)?;
            let b: [f64; 3] = vector(required(mrec, "end")?)?;
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let len_m = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if len_m < 1e-4 {
                return Err(format!("Frame member {idx} has degenerate length"));
            }
            let len_mm = len_m * 1000.0;
            total_len_mm += len_mm;
            let mass_kg = (area_mm2 * 1e-6) * len_m * density;
            let miter_deg = if trim == "miter" { 45.0 } else { 0.0 };
            cut_list.push(rec(BTreeMap::from([
                ("member_index".into(), Value::U64(idx as u64)),
                ("length_mm".into(), Value::F64(len_mm)),
                ("miter_start_deg".into(), Value::F64(miter_deg)),
                ("miter_end_deg".into(), Value::F64(miter_deg)),
                ("mass_kg".into(), Value::F64(mass_kg)),
            ])));
            let min_p = [
                (a[0].min(b[0]) as f32) - half_w,
                (a[1].min(b[1]) as f32) - half_h,
                (a[2].min(b[2]) as f32) - half_w,
            ];
            let max_p = [
                (a[0].max(b[0]) as f32) + half_w,
                (a[1].max(b[1]) as f32) + half_h,
                (a[2].max(b[2]) as f32) + half_w,
            ];
            append_box_mesh(&mut pos, &mut tris, min_p, max_p);
        }

        let total_mass_kg = (area_mm2 * 1e-6) * (total_len_mm * 1e-3) * density;
        let mesh_h = store_mesh(self, pos, tris)?;

        Ok(rec(BTreeMap::from([
            ("mesh".into(), mesh_h),
            ("profile".into(), Value::String(profile.to_string())),
            ("trim".into(), Value::String(trim.to_string())),
            ("member_count".into(), Value::U64(members.len() as u64)),
            ("gussets_added".into(), Value::Bool(add_gussets)),
            ("total_length_mm".into(), Value::F64(total_len_mm)),
            ("total_mass_kg".into(), Value::F64(total_mass_kg)),
            ("cut_list".into(), Value::List(cut_list)),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #297: `hypermedia.fabrication.plan_joinery_and_dogbones`
    pub(crate) fn plan_joinery_and_dogbones(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mode",
                "plate_thickness_mm",
                "edge_length_mm",
                "tool_radius_mm",
                "finger_count",
                "tab_width_mm",
                "clearance_mm",
                "max_overhang_deg",
            ],
        )?;
        let mode = opt_str(args, "mode", "dogbone")?;
        if !matches!(mode, "dogbone" | "t_bone" | "finger_joint" | "tab_slot") {
            return Err(format!("Unsupported joinery mode '{mode}'"));
        }
        let thickness = number(args, "plate_thickness_mm", 6.0)?;
        let edge_len = number(args, "edge_length_mm", 120.0)?;
        let tool_r = number(args, "tool_radius_mm", 3.175)?;
        let fingers = opt_usize(args, "finger_count", 5, 1, 64)?;
        let tab_w = number(args, "tab_width_mm", edge_len / (fingers as f64 * 2.0))?;
        let clearance = number(args, "clearance_mm", 0.1)?;
        let max_overhang = number(args, "max_overhang_deg", 45.0)?;
        if !(thickness > 0.2 && edge_len > 2.0 && tool_r >= 0.0 && tab_w > 0.5 && clearance >= 0.0) {
            return Err("Invalid plate joinery dimensions".into());
        }

        self.charge(fingers * 32, 8192)?;

        // Dogbone radial overcut distance = tool_r * (sqrt(2) - 1)
        let dogbone_overcut_mm = tool_r * (2.0f64.sqrt() - 1.0);
        let slot_width_mm = tab_w + 2.0 * clearance;
        let slot_depth_mm = thickness + clearance;
        let relief_count = match mode {
            "dogbone" | "t_bone" => fingers * 2,
            "finger_joint" | "tab_slot" => fingers * 4,
            _ => 0,
        };
        let machinable = tool_r * 2.0 <= tab_w.min(thickness * 2.0) + 1e-6;

        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-5 -5 {:.2} {:.2}\">\n",
            edge_len + 10.0,
            thickness * 3.0 + 10.0
        );
        svg.push_str(&format!(
            "  <rect x=\"0\" y=\"0\" width=\"{edge_len:.2}\" height=\"{:.2}\" fill=\"#f1f5f9\" stroke=\"#0f172a\" stroke-width=\"0.4\"/>\n",
            thickness * 2.0
        ));
        let pitch = edge_len / (fingers as f64);
        for i in 0..fingers {
            let x0 = i as f64 * pitch + (pitch - tab_w) * 0.5;
            svg.push_str(&format!(
                "  <rect x=\"{x0:.2}\" y=\"0\" width=\"{slot_width_mm:.2}\" height=\"{slot_depth_mm:.2}\" fill=\"#ffffff\" stroke=\"#0284c7\" stroke-width=\"0.3\"/>\n"
            ));
            if tool_r > 0.0 {
                svg.push_str(&format!(
                    "  <circle cx=\"{x0:.2}\" cy=\"{slot_depth_mm:.2}\" r=\"{tool_r:.2}\" fill=\"none\" stroke=\"#dc2626\" stroke-width=\"0.2\"/>\n"
                ));
            }
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, format!("joinery_{mode}.svg"), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("mode".into(), Value::String(mode.to_string())),
            ("relief_count".into(), Value::U64(relief_count as u64)),
            ("dogbone_overcut_mm".into(), Value::F64(dogbone_overcut_mm)),
            ("slot_width_mm".into(), Value::F64(slot_width_mm)),
            ("slot_depth_mm".into(), Value::F64(slot_depth_mm)),
            ("max_overhang_deg".into(), Value::F64(max_overhang)),
            ("machinable".into(), Value::Bool(machinable)),
            ("svg".into(), svg_h),
        ])))
    }

    /// #298: `hypermedia.fabrication.drill_hole_stack_and_thread`
    pub(crate) fn drill_hole_stack_and_thread(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "holes",
                "plate_width_mm",
                "plate_height_mm",
                "plate_thickness_mm",
                "min_wall_mm",
                "entry_rise_mm",
            ],
        )?;
        let holes = list(required(args, "holes")?)?;
        if holes.is_empty() || holes.len() > 256 {
            return Err("holes requires 1 to 256 hole specs".into());
        }
        let pw = number(args, "plate_width_mm", 100.0)?;
        let ph = number(args, "plate_height_mm", 100.0)?;
        let pt = number(args, "plate_thickness_mm", 10.0)?;
        let min_wall = number(args, "min_wall_mm", 1.5)?;
        let entry_rise = number(args, "entry_rise_mm", 0.5)?;
        self.charge(holes.len() * holes.len() + holes.len() * 16, 8192)?;

        let mut parsed: Vec<(f64, f64, f64, f64, String, Option<f64>)> = Vec::with_capacity(holes.len());
        let mut schedule = Vec::with_capacity(holes.len());
        let mut violations = Vec::new();

        for (i, hval) in holes.iter().enumerate() {
            let hrec = record(hval)?;
            let xy: [f64; 2] = vector(required(hrec, "xy")?)?;
            let dia = number(hrec, "diameter_mm", 3.2)?;
            let depth = number(hrec, "depth_mm", pt)?;
            let kind = opt_str(hrec, "kind", "simple")?.to_string();
            let pitch = hrec.get("thread_pitch_mm").map(|v| crate::num(v)).transpose()?;
            if !(dia > 0.2 && depth > 0.2) {
                return Err(format!("Hole {i} has non-positive diameter or depth"));
            }
            let r = dia * 0.5;
            if xy[0] - r < min_wall || xy[1] - r < min_wall || pw - (xy[0] + r) < min_wall || ph - (xy[1] + r) < min_wall {
                violations.push(Value::String(format!("Hole {i} violates min_wall_mm ({min_wall} mm) at plate edge")));
            }
            let minor_dia = pitch.map(|p| (dia - 1.082_532 * p).max(0.1)).unwrap_or(dia);
            let turns = pitch.map(|p| (depth / p.max(1e-3)).floor()).unwrap_or(0.0);
            schedule.push(rec(BTreeMap::from([
                ("index".into(), Value::U64(i as u64)),
                ("kind".into(), Value::String(kind.clone())),
                ("diameter_mm".into(), Value::F64(dia)),
                ("minor_diameter_mm".into(), Value::F64(minor_dia)),
                ("depth_mm".into(), Value::F64(depth)),
                ("engagement_turns".into(), Value::F64(turns)),
                ("entry_rise_mm".into(), Value::F64(entry_rise)),
            ])));
            parsed.push((xy[0], xy[1], dia, depth, kind, pitch));
        }

        for i in 0..parsed.len() {
            for j in (i + 1)..parsed.len() {
                let dx = parsed[i].0 - parsed[j].0;
                let dy = parsed[i].1 - parsed[j].1;
                let web = (dx * dx + dy * dy).sqrt() - 0.5 * (parsed[i].2 + parsed[j].2);
                if web < min_wall {
                    violations.push(Value::String(format!(
                        "Holes {i} and {j} web {web:.3} mm < min_wall_mm ({min_wall} mm)"
                    )));
                }
            }
        }

        Ok(rec(BTreeMap::from([
            ("hole_count".into(), Value::U64(parsed.len() as u64)),
            ("drill_schedule".into(), Value::List(schedule)),
            ("spacing_passed".into(), Value::Bool(violations.is_empty())),
            ("violations".into(), Value::List(violations)),
        ])))
    }

    /// #299: `hypermedia.fabrication.synthesize_enclosure_features`
    pub(crate) fn synthesize_enclosure_features(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "length_mm",
                "width_mm",
                "height_mm",
                "wall_mm",
                "draft_deg",
                "lip_height_mm",
                "lip_clearance_mm",
                "bosses",
                "rib_count",
                "dome_rise_mm",
                "polymer",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let len = number(args, "length_mm", 92.0)?;
        let wid = number(args, "width_mm", 62.0)?;
        let hgt = number(args, "height_mm", 28.0)?;
        let wall = number(args, "wall_mm", 2.0)?;
        let draft = number(args, "draft_deg", 1.5)?;
        let lip_h = number(args, "lip_height_mm", 2.0)?;
        let lip_clr = number(args, "lip_clearance_mm", 0.15)?;
        let rib_count = opt_usize(args, "rib_count", 4, 0, 64)?;
        let dome_rise = number(args, "dome_rise_mm", 0.0)?;
        let polymer = opt_str(args, "polymer", "PETG")?;
        if !(len > 5.0 && wid > 5.0 && hgt > 3.0 && wall > 0.4 && wall * 2.5 < len.min(wid) && draft >= 0.0) {
            return Err("Invalid enclosure dimensions, wall thickness, or draft angle".into());
        }
        let bosses: Vec<[f64; 2]> = match args.get("bosses") {
            Some(v) => list(v)?
                .iter()
                .map(vector::<2>)
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        let epistemic = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let (density_g_cm3, rgb) = match polymer {
            "ABS" => (1.04, [0.18, 0.19, 0.21]),
            "PLA" => (1.24, [0.82, 0.84, 0.86]),
            "PC" => (1.20, [0.75, 0.80, 0.85]),
            "NYLON" => (1.14, [0.22, 0.22, 0.24]),
            _ => (1.27, [0.15, 0.42, 0.56]), // PETG
        };
        let emf_binding = crate::surface_procedural_and_bake::build_emf_surface_binding(
            polymer,
            rgb,
            epistemic,
            standpoint,
        )?;

        self.charge(256 + bosses.len() * 32 + rib_count * 16, 16_384)?;

        let outer_vol_mm3 = len * wid * hgt;
        let inner_vol_mm3 = (len - 2.0 * wall) * (wid - 2.0 * wall) * (hgt - wall).max(0.0);
        let shell_vol_mm3 = (outer_vol_mm3 - inner_vol_mm3).max(0.0);
        let lip_vol_mm3 = 2.0 * (len + wid) * (wall * 0.5) * lip_h;
        let boss_vol_mm3 = bosses.len() as f64 * PI * (3.0 * 3.0 - 1.25 * 1.25) * (hgt * 0.4);
        let rib_vol_mm3 = rib_count as f64 * (wid - 2.0 * wall) * (wall * 0.6) * (hgt * 0.3);
        let total_vol_cm3 = (shell_vol_mm3 + lip_vol_mm3 + boss_vol_mm3 + rib_vol_mm3) * 1e-3;
        let mass_g = total_vol_cm3 * density_g_cm3;

        let mut pos = Vec::new();
        let mut tris = Vec::new();
        let s = 1e-3f32;
        append_box_mesh(
            &mut pos,
            &mut tris,
            [0.0, 0.0, 0.0],
            [len as f32 * s, wid as f32 * s, (hgt + dome_rise) as f32 * s],
        );
        let mesh_h = store_mesh(self, pos, tris)?;

        Ok(rec(BTreeMap::from([
            ("mesh".into(), mesh_h),
            ("polymer".into(), Value::String(polymer.to_string())),
            ("wall_mm".into(), Value::F64(wall)),
            ("draft_deg".into(), Value::F64(draft)),
            ("lip_clearance_mm".into(), Value::F64(lip_clr)),
            ("boss_count".into(), Value::U64(bosses.len() as u64)),
            ("rib_count".into(), Value::U64(rib_count as u64)),
            ("volume_cm3".into(), Value::F64(total_vol_cm3)),
            ("mass_g".into(), Value::F64(mass_g)),
            ("dfm_passed".into(), Value::Bool(wall >= 1.0 && draft >= 0.5)),
            ("emf_binding".into(), emf_binding),
        ])))
    }
}
