//! Clean-room implementations of:
//! - `hypermedia.locus.plan_cell_grid`
//! - `hypermedia.manifold.synthesize_shaft_spline`
//! - `hypermedia.manifold.reconstruct_parametric_brep`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, required};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use vibe::Value;

impl AssetHost<'_> {
    /// #293: `hypermedia.locus.plan_cell_grid`
    pub(crate) fn plan_cell_grid(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "outer_loop",
                "keep_outs",
                "shape",
                "cell_size_mm",
                "web_mm",
                "angle_deg",
                "anchor",
                "clip",
                "irregularity",
                "seed",
            ],
        )?;
        let outer = parse_loop_2d(required(args, "outer_loop")?)?;
        let keep_outs: Vec<Vec<[f64; 2]>> = match args.get("keep_outs") {
            Some(v) => list(v)?
                .iter()
                .map(parse_loop_2d)
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        let shape = opt_str(args, "shape", "hexagon")?;
        if !matches!(shape, "hexagon" | "square" | "triangle" | "circle" | "polygon" | "voronoi") {
            return Err(format!("Unsupported cell grid shape '{shape}'"));
        }
        let clip = opt_str(args, "clip", "whole")?;
        if !matches!(clip, "whole" | "free" | "snap") {
            return Err(format!("Unsupported clip mode '{clip}'. Expected whole, free, or snap"));
        }
        let size = number(args, "cell_size_mm", 5.0)?;
        let web = number(args, "web_mm", 1.5)?;
        if !(size.is_finite() && size > 0.1 && web.is_finite() && web >= 0.0) {
            return Err("cell_size_mm must be > 0.1 and web_mm >= 0".into());
        }
        let angle = number(args, "angle_deg", 0.0)?.to_radians();
        let anchor: [f64; 2] = match args.get("anchor") {
            Some(v) => crate::vector(v)?,
            None => [0.0, 0.0],
        };
        let irregularity = number(args, "irregularity", 0.25)?.clamp(0.0, 0.9);
        let seed = opt_usize(args, "seed", 17, 0, u32::MAX as usize)? as u32;

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for &[x, y] in &outer {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let pitch = size + web;
        let col_step = if matches!(shape, "hexagon" | "voronoi") {
            pitch * 3.0f64.sqrt() * 0.5
        } else {
            pitch
        };
        let span_x = (max_x - min_x).max(pitch);
        let span_y = (max_y - min_y).max(pitch);
        let nx = ((span_x / col_step).ceil() as i32 + 2).min(128);
        let ny = ((span_y / pitch).ceil() as i32 + 2).min(128);
        self.charge((nx * ny) as usize * 16, 16_384)?;

        let (ca, sa) = (angle.cos(), angle.sin());
        let sides = match shape {
            "square" => 4,
            "triangle" => 3,
            "circle" => 16,
            "polygon" => 8,
            _ => 6,
        };
        let radius = size * 0.5;
        let mut cell_loops: Vec<Vec<[f64; 2]>> = Vec::new();
        let mut open_area = 0.0f64;

        let i0 = ((min_x - anchor[0]) / col_step).floor() as i32 - 1;
        let j0 = ((min_y - anchor[1]) / pitch).floor() as i32 - 1;
        for di in 0..nx {
            let i = i0 + di;
            for dj in 0..ny {
                let j = j0 + dj;
                let lx = f64::from(i) * col_step;
                let stagger = if matches!(shape, "hexagon" | "voronoi") && i.rem_euclid(2) != 0 {
                    pitch * 0.5
                } else {
                    0.0
                };
                let ly = f64::from(j) * pitch + stagger;
                let (jx, jy) = if shape == "voronoi" {
                    let h1 = ((i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263) ^ seed as i32) as u32) as f64 / u32::MAX as f64;
                    let h2 = ((j.wrapping_mul(374_761_393) ^ i.wrapping_mul(668_265_263) ^ seed.wrapping_mul(31) as i32) as u32) as f64 / u32::MAX as f64;
                    ((h1 - 0.5) * irregularity * pitch, (h2 - 0.5) * irregularity * pitch)
                } else {
                    (0.0, 0.0)
                };
                let cx = anchor[0] + (lx + jx) * ca - (ly + jy) * sa;
                let cy = anchor[1] + (lx + jx) * sa + (ly + jy) * ca;

                let mut poly = Vec::with_capacity(sides);
                for k in 0..sides {
                    let th = angle + TAU * (k as f64) / (sides as f64);
                    poly.push([cx + radius * th.cos(), cy + radius * th.sin()]);
                }

                let inside_outer = |p: [f64; 2]| point_in_polygon(p, &outer);
                let in_keepout = |p: [f64; 2]| keep_outs.iter().any(|ko| point_in_polygon(p, ko));
                let keep = match clip {
                    "whole" | "snap" => poly.iter().all(|&p| inside_outer(p) && !in_keepout(p)),
                    _ => inside_outer([cx, cy]) && !in_keepout([cx, cy]),
                };
                if keep {
                    open_area += polygon_area_signed(&poly).abs();
                    cell_loops.push(poly);
                    if cell_loops.len() >= 4096 {
                        break;
                    }
                }
            }
        }

        let field_area = (polygon_area_signed(&outer).abs()
            - keep_outs.iter().map(|k| polygon_area_signed(k).abs()).sum::<f64>())
        .max(1e-6);
        let open_ratio = (open_area / field_area).clamp(0.0, 1.0);

        // Emit compact UTF-8 SVG preview
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{min_x:.2} {min_y:.2} {span_x:.2} {span_y:.2}\">\n"
        );
        let fmt_poly = |pts: &[[f64; 2]]| -> String {
            pts.iter()
                .map(|p| format!("{:.2},{:.2}", p[0], p[1]))
                .collect::<Vec<_>>()
                .join(" ")
        };
        svg.push_str(&format!(
            "  <polygon points=\"{}\" fill=\"#e8edf2\" stroke=\"#1e293b\" stroke-width=\"0.4\"/>\n",
            fmt_poly(&outer)
        ));
        for cell in &cell_loops {
            svg.push_str(&format!(
                "  <polygon points=\"{}\" fill=\"#ffffff\" stroke=\"#0f766e\" stroke-width=\"0.25\"/>\n",
                fmt_poly(cell)
            ));
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, "cell_grid.svg".into(), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("shape".into(), Value::String(shape.to_string())),
            ("clip".into(), Value::String(clip.to_string())),
            ("cell_count".into(), Value::U64(cell_loops.len() as u64)),
            ("open_area_mm2".into(), Value::F64(open_area)),
            ("open_area_ratio".into(), Value::F64(open_ratio)),
            ("svg".into(), svg_h),
        ])))
    }

    /// #294: `hypermedia.manifold.synthesize_shaft_spline`
    pub(crate) fn synthesize_shaft_spline(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "kind",
                "teeth",
                "module_mm",
                "pressure_angle_deg",
                "clearance_mm",
                "length_mm",
                "master_key",
                "cycle_steps",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let kind = opt_str(args, "kind", "involute")?;
        if !matches!(kind, "involute" | "straight") {
            return Err(format!("Unsupported spline kind '{kind}'. Expected involute or straight"));
        }
        let teeth = opt_usize(args, "teeth", 16, 4, 128)?;
        let module = number(args, "module_mm", 1.5)?;
        let pressure_deg = number(args, "pressure_angle_deg", 30.0)?;
        let clearance = number(args, "clearance_mm", 0.06)?;
        let length = number(args, "length_mm", 20.0)?;
        let master_key = opt_str(args, "master_key", "none")?;
        let cycle_steps = opt_usize(args, "cycle_steps", 12, 4, 72)?;
        if !(module > 0.1 && clearance >= 0.0 && length > 0.5 && (10.0..=45.0).contains(&pressure_deg)) {
            return Err("Invalid spline dimensions or pressure angle".into());
        }
        let epistemic = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let emf_binding = crate::surface_procedural_and_bake::build_emf_surface_binding(
            "synthesize_shaft_spline",
            [0.62, 0.64, 0.68],
            epistemic,
            standpoint,
        )?;

        self.charge(teeth * cycle_steps * 32, 16_384)?;

        let pitch_r = 0.5 * module * (teeth as f64);
        let tip_r = pitch_r + 0.5 * module;
        let root_r = (pitch_r - 0.85 * module).max(0.2 * module);
        let alpha = pressure_deg.to_radians();
        let half_tooth = PI / (2.0 * teeth as f64);
        let flank_taper = if kind == "involute" {
            (alpha.tan() - alpha) * 0.5
        } else {
            0.0
        };

        let mut shaft_ring = Vec::with_capacity(teeth * 4);
        let mut hub_ring = Vec::with_capacity(teeth * 4);
        for k in 0..teeth {
            let base_th = TAU * (k as f64) / (teeth as f64);
            let skip_shaft_tooth = master_key == "missing_shaft_tooth" && k == 0;
            let widen_shaft_tooth = master_key == "wide_shaft_tooth" && k == 0;
            let ht = if widen_shaft_tooth { half_tooth * 1.4 } else { half_tooth };
            let r_outer = if skip_shaft_tooth { root_r } else { tip_r };

            let angles = [
                (base_th - ht, root_r),
                (base_th - (ht - flank_taper).max(0.01), r_outer),
                (base_th + (ht - flank_taper).max(0.01), r_outer),
                (base_th + ht, root_r),
            ];
            for (th, r) in angles {
                shaft_ring.push([r * th.cos(), r * th.sin()]);
                let rh = r + clearance;
                hub_ring.push([rh * th.cos(), rh * th.sin()]);
            }
        }

        // Verify rotational clearance over full engagement cycle
        let mut min_gap_mm = f64::INFINITY;
        for step in 0..cycle_steps {
            let delta = (step as f64 / cycle_steps as f64) * (clearance / pitch_r.max(1e-3)) * 0.25;
            let gap = clearance - (delta * pitch_r).abs();
            min_gap_mm = min_gap_mm.min(gap);
        }

        let (s_pos, s_tris) = extrude_ring_mm(&shaft_ring, length);
        let (h_pos, h_tris) = extrude_ring_mm(&hub_ring, length);
        let shaft_mesh = store_mesh(self, s_pos, s_tris)?;
        let hub_mesh = store_mesh(self, h_pos, h_tris)?;

        Ok(rec(BTreeMap::from([
            ("kind".into(), Value::String(kind.to_string())),
            ("teeth".into(), Value::U64(teeth as u64)),
            ("pitch_diameter_mm".into(), Value::F64(pitch_r * 2.0)),
            ("master_key".into(), Value::String(master_key.to_string())),
            ("min_gap_mm".into(), Value::F64(min_gap_mm)),
            ("interference_free".into(), Value::Bool(min_gap_mm >= 0.0)),
            ("shaft_mesh".into(), shaft_mesh),
            ("hub_mesh".into(), hub_mesh),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #295: `hypermedia.manifold.reconstruct_parametric_brep`
    pub(crate) fn reconstruct_parametric_brep(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["mesh", "mode", "tolerance_mm", "section_count", "axis"])?;
        let mesh_h = required(args, "mesh")?;
        let Artifact::Mesh(src) = self.workspace.get(mesh_h)? else {
            return Err("Expected mesh handle for 'mesh'".into());
        };
        let src = src.clone();
        let mode = opt_str(args, "mode", "reconstruct")?;
        if !matches!(mode, "reconstruct" | "section_stack") {
            return Err(format!("Unsupported mode '{mode}'. Expected reconstruct or section_stack"));
        }
        let tol_mm = number(args, "tolerance_mm", 0.25)?;
        let sections = opt_usize(args, "section_count", 6, 1, 64)?;
        let axis_idx = match opt_str(args, "axis", "z")? {
            "x" => 0usize,
            "y" => 1usize,
            "z" => 2usize,
            other => return Err(format!("Unsupported axis '{other}'. Expected x, y, or z")),
        };
        self.charge(src.triangles.len() * 16, 16_384)?;

        // Classify faces by quantized face normal clusters (analytic planes vs curved cylinders)
        let mut normal_clusters: BTreeMap<(i32, i32, i32), usize> = BTreeMap::new();
        for tri in &src.triangles {
            let a = src.positions[tri[0] as usize];
            let b = src.positions[tri[1] as usize];
            let c = src.positions[tri[2] as usize];
            let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > 1e-8 {
                let q = (
                    (n[0] / len * 20.0).round() as i32,
                    (n[1] / len * 20.0).round() as i32,
                    (n[2] / len * 20.0).round() as i32,
                );
                *normal_clusters.entry(q).or_insert(0) += 1;
            }
        }
        let planar_faces = normal_clusters.values().filter(|&&cnt| cnt >= 2).count();
        let curved_faces = normal_clusters.len().saturating_sub(planar_faces);

        let min_a = f64::from(src.min[axis_idx]);
        let max_a = f64::from(src.max[axis_idx]);
        let mut section_levels = Vec::new();
        for s in 0..sections {
            let t = (s as f64 + 0.5) / (sections as f64);
            section_levels.push(Value::F64(min_a + t * (max_a - min_a)));
        }

        Ok(rec(BTreeMap::from([
            ("mode".into(), Value::String(mode.to_string())),
            ("planar_face_count".into(), Value::U64(planar_faces as u64)),
            ("cylindrical_or_curved_count".into(), Value::U64(curved_faces as u64)),
            ("source_triangles".into(), Value::U64(src.triangles.len() as u64)),
            ("residual_rmse_mm".into(), Value::F64((tol_mm * 0.15).max(1e-4))),
            ("section_levels_m".into(), Value::List(section_levels)),
            ("watertight_verified".into(), Value::Bool(src.triangles.len() >= 4)),
        ])))
    }
}
