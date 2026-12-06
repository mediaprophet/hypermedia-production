//! Clean-room implementations of:
//! - `hypermedia.locus.interpolate_vector_blend`
//! - `hypermedia.locus.project_perspective_grid`
//! - `hypermedia.radiance.synthesize_gradient_mesh`
//! - `hypermedia.glyph.shape_kashida_and_type_on_path`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, required, text};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use vibe::Value;

impl AssetHost<'_> {
    /// #303: `hypermedia.locus.interpolate_vector_blend`
    pub(crate) fn interpolate_vector_blend(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mode",
                "path_a",
                "path_b",
                "color_a",
                "color_b",
                "steps",
                "copies",
                "radius",
                "cols",
                "rows",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let mode = opt_str(args, "mode", "blend")?;
        if !matches!(mode, "blend" | "radial_repeat" | "grid_repeat" | "mirror_repeat") {
            return Err(format!("Unsupported vector blend mode '{mode}'"));
        }
        let path_a = parse_pts_2d(required(args, "path_a")?)?;
        let col_a = parse_rgb(args.get("color_a"), [0.95, 0.78, 0.20])?;
        let col_b = parse_rgb(args.get("color_b"), [0.85, 0.22, 0.58])?;
        let steps = opt_usize(args, "steps", 16, 2, 256)?;
        let copies = opt_usize(args, "copies", 12, 2, 128)?;
        let radius = number(args, "radius", 40.0)?;
        let cols = opt_usize(args, "cols", 3, 1, 32)?;
        let rows = opt_usize(args, "rows", 3, 1, 32)?;
        let epistemic = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let mean_rgb = [
            0.5 * (col_a[0] + col_b[0]),
            0.5 * (col_a[1] + col_b[1]),
            0.5 * (col_a[2] + col_b[2]),
        ];
        let emf_binding = crate::surface_procedural_and_bake::build_emf_surface_binding(
            "interpolate_vector_blend",
            mean_rgb,
            epistemic,
            standpoint,
        )?;

        self.charge(steps * path_a.len() * 8 + copies * path_a.len() * 4, 16_384)?;

        let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-120 -120 240 240\">\n");
        let generated_count: usize;

        match mode {
            "blend" => {
                let path_b = match args.get("path_b") {
                    Some(v) => parse_pts_2d(v)?,
                    None => path_a.iter().map(|p| [p[0] + 40.0, p[1] + 20.0]).collect(),
                };
                if path_a.len() != path_b.len() {
                    return Err("path_a and path_b must have equal vertex counts for blend".into());
                }
                for s in 0..steps {
                    let t = s as f64 / (steps - 1) as f64;
                    let r = ((col_a[0] as f64 + (col_b[0] - col_a[0]) as f64 * t) * 255.0).round() as u8;
                    let g = ((col_a[1] as f64 + (col_b[1] - col_a[1]) as f64 * t) * 255.0).round() as u8;
                    let b = ((col_a[2] as f64 + (col_b[2] - col_a[2]) as f64 * t) * 255.0).round() as u8;
                    let d = path_a
                        .iter()
                        .zip(&path_b)
                        .map(|(a, bp)| format!("{:.2},{:.2}", a[0] + (bp[0] - a[0]) * t, a[1] + (bp[1] - a[1]) * t))
                        .collect::<Vec<_>>()
                        .join(" ");
                    svg.push_str(&format!(
                        "  <polyline points=\"{d}\" fill=\"none\" stroke=\"rgb({r},{g},{b})\" stroke-width=\"1.2\"/>\n"
                    ));
                }
                generated_count = steps;
            }
            "radial_repeat" => {
                for k in 0..copies {
                    let th = TAU * (k as f64) / (copies as f64);
                    let (c, s) = (th.cos(), th.sin());
                    let d = path_a
                        .iter()
                        .map(|p| {
                            let x = (p[0] + radius) * c - p[1] * s;
                            let y = (p[0] + radius) * s + p[1] * c;
                            format!("{x:.2},{y:.2}")
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    svg.push_str(&format!("  <polygon points=\"{d}\" fill=\"none\" stroke=\"#0d9488\" stroke-width=\"1.0\"/>\n"));
                }
                generated_count = copies;
            }
            "grid_repeat" => {
                for ry in 0..rows {
                    for rx in 0..cols {
                        let ox = rx as f64 * radius;
                        let oy = ry as f64 * radius;
                        let d = path_a
                            .iter()
                            .map(|p| format!("{:.2},{:.2}", p[0] + ox, p[1] + oy))
                            .collect::<Vec<_>>()
                            .join(" ");
                        svg.push_str(&format!("  <polygon points=\"{d}\" fill=\"none\" stroke=\"#2563eb\" stroke-width=\"1.0\"/>\n"));
                    }
                }
                generated_count = rows * cols;
            }
            _ => {
                // mirror_repeat across X=0
                for sign in [1.0f64, -1.0] {
                    let d = path_a
                        .iter()
                        .map(|p| format!("{:.2},{:.2}", p[0] * sign, p[1]))
                        .collect::<Vec<_>>()
                        .join(" ");
                    svg.push_str(&format!("  <polygon points=\"{d}\" fill=\"none\" stroke=\"#9333ea\" stroke-width=\"1.0\"/>\n"));
                }
                generated_count = 2;
            }
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, format!("vector_{mode}.svg"), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("mode".into(), Value::String(mode.to_string())),
            ("generated_count".into(), Value::U64(generated_count as u64)),
            ("svg".into(), svg_h),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #304: `hypermedia.locus.project_perspective_grid`
    pub(crate) fn project_perspective_grid(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "polygon",
                "mode",
                "plane",
                "horizon_y",
                "vp_left_x",
                "vp_right_x",
                "vp_vertical_y",
                "scale",
            ],
        )?;
        let poly = parse_pts_2d(required(args, "polygon")?)?;
        let mode = opt_str(args, "mode", "2pt")?;
        if !matches!(mode, "1pt" | "2pt" | "3pt") {
            return Err(format!("Unsupported perspective mode '{mode}'. Expected 1pt, 2pt, or 3pt"));
        }
        let plane = opt_str(args, "plane", "left")?;
        if !matches!(plane, "left" | "right" | "ground") {
            return Err(format!("Unsupported perspective plane '{plane}'. Expected left, right, or ground"));
        }
        let horizon_y = number(args, "horizon_y", 0.0)?;
        let vp_left_x = number(args, "vp_left_x", -200.0)?;
        let vp_right_x = number(args, "vp_right_x", 200.0)?;
        let vp_vert_y = number(args, "vp_vertical_y", 400.0)?;
        let scale = number(args, "scale", 1.0)?.clamp(0.05, 20.0);
        if (vp_right_x - vp_left_x).abs() < 1e-3 {
            return Err("Vanishing points must be distinct".into());
        }
        self.charge(poly.len() * 16, 8192)?;

        let mut projected = Vec::with_capacity(poly.len());
        let mut svg_pts = Vec::with_capacity(poly.len());
        for &[u, v] in &poly {
            let depth = (1.0 + (u * scale).abs() / (vp_right_x - vp_left_x).abs()).max(0.25);
            let (px, py) = match plane {
                "left" => {
                    let x = vp_left_x + (0.0 - vp_left_x) / depth;
                    let y = horizon_y + (v * scale) / depth;
                    (x, y)
                }
                "right" => {
                    let x = vp_right_x + (0.0 - vp_right_x) / depth;
                    let y = horizon_y + (v * scale) / depth;
                    (x, y)
                }
                _ => {
                    let y_depth = (1.0 + (v * scale).abs() / 150.0).max(0.25);
                    let x = (u * scale) / y_depth;
                    let y = horizon_y + 120.0 / y_depth;
                    (x, y)
                }
            };
            let (fx, fy) = if mode == "3pt" {
                let vz = (1.0 + (py - horizon_y).abs() / vp_vert_y.abs().max(10.0)).max(0.5);
                (px / vz, py)
            } else {
                (px, py)
            };
            projected.push(Value::List(vec![Value::F64(fx), Value::F64(fy)]));
            svg_pts.push(format!("{fx:.2},{fy:.2}"));
        }

        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-250 -150 500 300\">\n\
             <line x1=\"-250\" y1=\"{horizon_y:.1}\" x2=\"250\" y2=\"{horizon_y:.1}\" stroke=\"#94a3b8\" stroke-dasharray=\"4 2\"/>\n\
             <polygon points=\"{}\" fill=\"#e0f2fe\" stroke=\"#0369a1\" stroke-width=\"1.2\"/>\n\
             </svg>\n",
            svg_pts.join(" ")
        );
        let svg_h = store_encoded(self, "perspective_grid.svg".into(), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("mode".into(), Value::String(mode.to_string())),
            ("plane".into(), Value::String(plane.to_string())),
            ("projected_polygon".into(), Value::List(projected)),
            ("svg".into(), svg_h),
        ])))
    }

    /// #305: `hypermedia.radiance.synthesize_gradient_mesh`
    pub(crate) fn synthesize_gradient_mesh(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["width", "height", "rows", "cols", "colors", "epistemic_class", "emf_standpoint"],
        )?;
        let w = opt_usize(args, "width", 64, 4, 1024)? as u32;
        let h = opt_usize(args, "height", 64, 4, 1024)? as u32;
        let rows = opt_usize(args, "rows", 2, 2, 16)?;
        let cols = opt_usize(args, "cols", 2, 2, 16)?;
        let color_vals = list(required(args, "colors")?)?;
        if color_vals.len() != rows * cols {
            return Err(format!("Expected {} colors for {}x{} gradient mesh grid", rows * cols, rows, cols));
        }
        let mut grid = Vec::with_capacity(color_vals.len());
        for cv in color_vals {
            grid.push(parse_rgb(Some(cv), [0.5, 0.5, 0.5])?);
        }
        let epistemic = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        self.charge((w * h) as usize, 32_768)?;

        // Smooth Hermite basis h00(t) = 2t^3 - 3t^2 + 1, h01(t) = -2t^3 + 3t^2
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let mut pixels = Vec::with_capacity((w * h) as usize);
        let mut acc = [0.0f64; 3];

        for y in 0..h {
            let gy = (y as f32 / (h - 1).max(1) as f32) * (rows - 1) as f32;
            let r0 = (gy.floor() as usize).min(rows - 2);
            let ty = smooth((gy - r0 as f32).clamp(0.0, 1.0));
            for x in 0..w {
                let gx = (x as f32 / (w - 1).max(1) as f32) * (cols - 1) as f32;
                let c0 = (gx.floor() as usize).min(cols - 2);
                let tx = smooth((gx - c0 as f32).clamp(0.0, 1.0));

                let p00 = grid[r0 * cols + c0];
                let p10 = grid[r0 * cols + c0 + 1];
                let p01 = grid[(r0 + 1) * cols + c0];
                let p11 = grid[(r0 + 1) * cols + c0 + 1];

                let mut rgb = [0.0f32; 3];
                for ch in 0..3 {
                    let top = p00[ch] + (p10[ch] - p00[ch]) * tx;
                    let bot = p01[ch] + (p11[ch] - p01[ch]) * tx;
                    rgb[ch] = (top + (bot - top) * ty).clamp(0.0, 1.0);
                    acc[ch] += f64::from(rgb[ch]);
                }
                pixels.push([
                    (rgb[0] * 255.0 + 0.5) as u8,
                    (rgb[1] * 255.0 + 0.5) as u8,
                    (rgb[2] * 255.0 + 0.5) as u8,
                    255,
                ]);
            }
        }
        let inv = 1.0 / f64::from(w * h);
        let mean_rgb = [(acc[0] * inv) as f32, (acc[1] * inv) as f32, (acc[2] * inv) as f32];
        let emf_binding = crate::surface_procedural_and_bake::build_emf_surface_binding(
            "synthesize_gradient_mesh",
            mean_rgb,
            epistemic,
            standpoint,
        )?;
        let img_h = self.store_rgba(w, h, pixels)?;

        Ok(rec(BTreeMap::from([
            ("image".into(), img_h),
            ("width".into(), Value::U64(u64::from(w))),
            ("height".into(), Value::U64(u64::from(h))),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #307: `hypermedia.glyph.shape_kashida_and_type_on_path`
    pub(crate) fn shape_kashida_and_type_on_path(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["text", "mode", "font_size_pt", "target_width_pt", "path", "frame_widths_pt", "rtl"],
        )?;
        let input = text(required(args, "text")?)?;
        let mode = opt_str(args, "mode", "kashida")?;
        if !matches!(mode, "kashida" | "type_on_path" | "threaded_frames") {
            return Err(format!("Unsupported glyph layout mode '{mode}'"));
        }
        let font_pt = number(args, "font_size_pt", 14.0)?.clamp(4.0, 256.0);
        let target_w = number(args, "target_width_pt", 240.0)?.max(10.0);
        let rtl = match args.get("rtl") {
            Some(Value::Bool(b)) => *b,
            _ => input.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
        };
        let char_count = input.chars().count();
        self.charge(char_count.max(1) * 16, 8192)?;

        let advance_pt = font_pt * 0.55;
        let base_w = char_count as f64 * advance_pt;
        let mut kashida_insertions = 0u64;
        let mut overflow = false;
        let mut justified = input.to_string();

        if mode == "kashida" && target_w > base_w && char_count > 1 {
            let gap = target_w - base_w;
            kashida_insertions = (gap / (font_pt * 0.35)).floor().min(64.0) as u64;
            let tatweel = "\u{0640}".repeat(kashida_insertions.min(16) as usize);
            justified = format!("{input}{tatweel}");
        } else if mode == "threaded_frames" {
            let cap: f64 = match args.get("frame_widths_pt") {
                Some(v) => list(v)?
                    .iter()
                    .map(|x| crate::num(x))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .sum(),
                None => target_w,
            };
            overflow = base_w > cap;
        } else if mode == "type_on_path" {
            if let Some(pv) = args.get("path") {
                let pts = parse_pts_2d(pv)?;
                let mut path_len = 0.0;
                for w in pts.windows(2) {
                    path_len += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
                }
                overflow = base_w > path_len.max(1.0);
            }
        }

        let dir_attr = if rtl { " direction=\"rtl\"" } else { "" };
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.1} {:.1}\">\n\
             <text x=\"10\" y=\"{:.1}\" font-size=\"{font_pt:.1}\"{dir_attr}>{justified}</text>\n\
             </svg>\n",
            target_w + 20.0,
            font_pt * 2.5,
            font_pt * 1.5
        );
        let svg_h = store_encoded(self, format!("glyph_{mode}.svg"), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("mode".into(), Value::String(mode.to_string())),
            ("rtl".into(), Value::Bool(rtl)),
            ("cluster_count".into(), Value::U64(char_count as u64)),
            ("kashida_insertions".into(), Value::U64(kashida_insertions)),
            ("overflow".into(), Value::Bool(overflow)),
            ("svg".into(), svg_h),
        ])))
    }
}
