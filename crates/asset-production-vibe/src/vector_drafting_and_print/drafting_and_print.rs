//! Clean-room implementations of:
//! - `hypermedia.discourse.preflight_and_tile_print`
//! - `hypermedia.locus.deduplicate_overkill_and_hatch`
//! - `hypermedia.interchange.transcode_dxf_dwg_eps`
//! - `hypermedia.discourse.plot_paper_space_sheet`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, record, required, text, vector};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use vibe::Value;

impl AssetHost<'_> {
    /// #306: `hypermedia.discourse.preflight_and_tile_print`
    pub(crate) fn preflight_and_tile_print(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "profile",
                "artboard_w_mm",
                "artboard_h_mm",
                "paper_w_mm",
                "paper_h_mm",
                "margin_mm",
                "overlap_mm",
                "scale_pct",
                "min_ppi",
                "placed_images",
                "fonts",
                "text_overflows",
            ],
        )?;
        let profile = opt_str(args, "profile", "print")?;
        if !matches!(profile, "pdf" | "print" | "screen") {
            return Err(format!("Unsupported preflight profile '{profile}'"));
        }
        let art_w = number(args, "artboard_w_mm", 420.0)?;
        let art_h = number(args, "artboard_h_mm", 594.0)?;
        let paper_w = number(args, "paper_w_mm", 210.0)?;
        let paper_h = number(args, "paper_h_mm", 297.0)?;
        let margin = number(args, "margin_mm", 5.0)?;
        let overlap = number(args, "overlap_mm", 10.0)?;
        let scale_pct = number(args, "scale_pct", 100.0)?;
        let min_ppi = number(args, "min_ppi", if profile == "screen" { 96.0 } else { 300.0 })?;

        let eff_w = paper_w - 2.0 * margin;
        let eff_h = paper_h - 2.0 * margin;
        if !(art_w > 1.0 && art_h > 1.0 && eff_w > 5.0 && eff_h > 5.0 && scale_pct > 1.0) {
            return Err("Invalid artboard, paper, margin, or scale dimensions".into());
        }
        if overlap < 0.0 || overlap >= 0.5 * eff_w.min(eff_h) {
            return Err("overlap_mm must be >= 0 and less than half the smaller imageable tile dimension".into());
        }

        let scaled_w = art_w * (scale_pct / 100.0);
        let scaled_h = art_h * (scale_pct / 100.0);
        let step_x = eff_w - overlap;
        let step_y = eff_h - overlap;
        let cols = if scaled_w <= eff_w { 1 } else { ((scaled_w - overlap) / step_x).ceil() as usize };
        let rows = if scaled_h <= eff_h { 1 } else { ((scaled_h - overlap) / step_y).ceil() as usize };

        let mut findings = Vec::new();
        if let Some(imgs) = args.get("placed_images") {
            for (i, iv) in list(imgs)?.iter().enumerate() {
                let irec = record(iv)?;
                let px_w = number(irec, "px_w", 1000.0)?;
                let placed_w_mm = number(irec, "placed_w_mm", 100.0)?.max(0.1) * (scale_pct / 100.0);
                let eff_ppi = px_w / (placed_w_mm / 25.4);
                if eff_ppi < min_ppi {
                    findings.push(Value::String(format!(
                        "Image #{i} effective resolution {eff_ppi:.1} ppi < minimum {min_ppi:.1} ppi"
                    )));
                }
            }
        }
        if let Some(ov) = args.get("text_overflows") {
            let count = crate::integer(ov, "text_overflows")?;
            if count > 0 {
                findings.push(Value::String(format!("{count} text frame(s) have overflowing text")));
            }
        }

        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {scaled_w:.1} {scaled_h:.1}\">\n"
        );
        for r in 0..rows {
            for c in 0..cols {
                let x = c as f64 * step_x;
                let y = r as f64 * step_y;
                svg.push_str(&format!(
                    "  <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{eff_w:.1}\" height=\"{eff_h:.1}\" fill=\"none\" stroke=\"#0284c7\" stroke-dasharray=\"4 2\"/>\n"
                ));
            }
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, "print_tiling.svg".into(), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("profile".into(), Value::String(profile.to_string())),
            ("preflight_passed".into(), Value::Bool(findings.is_empty())),
            ("findings".into(), Value::List(findings)),
            ("tile_cols".into(), Value::U64(cols as u64)),
            ("tile_rows".into(), Value::U64(rows as u64)),
            ("total_sheets".into(), Value::U64((cols * rows) as u64)),
            ("tiling_svg".into(), svg_h),
        ])))
    }

    /// #308: `hypermedia.locus.deduplicate_overkill_and_hatch`
    pub(crate) fn deduplicate_overkill_and_hatch(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["segments", "outer_loop", "islands", "pattern", "spacing_mm", "angle_deg", "tolerance_mm"],
        )?;
        let pattern = opt_str(args, "pattern", "ansi31")?;
        if !matches!(pattern, "ansi31" | "ansi37" | "crosshatch" | "brick" | "concrete") {
            return Err(format!("Unsupported hatch pattern '{pattern}'"));
        }
        let spacing = number(args, "spacing_mm", 4.0)?.max(0.25);
        let angle = number(args, "angle_deg", 45.0)?.to_radians();
        let tol = number(args, "tolerance_mm", 0.01)?.max(1e-6);

        // 1. OVERKILL deduplication on supplied 2D segments
        let mut unique_segs: Vec<([f64; 2], [f64; 2])> = Vec::new();
        let mut removed_dups = 0u64;
        if let Some(sv) = args.get("segments") {
            let seg_list = list(sv)?;
            self.charge(seg_list.len() * 8, 8192)?;
            let mut seen: BTreeSet<(i64, i64, i64, i64)> = BTreeSet::new();
            for item in seg_list {
                let srec = record(item)?;
                let a: [f64; 2] = vector(required(srec, "a")?)?;
                let b: [f64; 2] = vector(required(srec, "b")?)?;
                let qa = ((a[0] / tol).round() as i64, (a[1] / tol).round() as i64);
                let qb = ((b[0] / tol).round() as i64, (b[1] / tol).round() as i64);
                let key = if qa <= qb { (qa.0, qa.1, qb.0, qb.1) } else { (qb.0, qb.1, qa.0, qa.1) };
                if qa == qb || !seen.insert(key) {
                    removed_dups += 1;
                } else {
                    unique_segs.push((a, b));
                }
            }
        }

        // 2. Island-aware hatch stroke generation
        let mut hatch_count = 0u64;
        let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 120 120\">\n");
        if let Some(ov) = args.get("outer_loop") {
            let outer = parse_pts_2d(ov)?;
            let islands: Vec<Vec<[f64; 2]>> = match args.get("islands") {
                Some(iv) => list(iv)?.iter().map(parse_pts_2d).collect::<Result<Vec<_>, _>>()?,
                None => Vec::new(),
            };
            let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            for &[x, y] in &outer {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
            let passes: &[f64] = if matches!(pattern, "ansi37" | "crosshatch") {
                &[angle, angle + std::f64::consts::FRAC_PI_2]
            } else {
                &[angle]
            };
            let diag = ((max_x - min_x).powi(2) + (max_y - min_y).powi(2)).sqrt().max(spacing);
            let lines = ((diag / spacing).ceil() as i32).min(200);
            let cx = 0.5 * (min_x + max_x);
            let cy = 0.5 * (min_y + max_y);
            for &ang in passes {
                let (dx, dy) = (ang.cos(), ang.sin());
                let (nx, ny) = (-dy, dx);
                for k in -lines..=lines {
                    let off = f64::from(k) * spacing;
                    let mx = cx + nx * off;
                    let my = cy + ny * off;
                    let p0 = [mx - dx * diag * 0.5, my - dy * diag * 0.5];
                    let p1 = [mx + dx * diag * 0.5, my + dy * diag * 0.5];
                    let mid = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])];
                    if point_in_poly(mid, &outer) && !islands.iter().any(|isl| point_in_poly(mid, isl)) {
                        hatch_count += 1;
                        svg.push_str(&format!(
                            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#475569\" stroke-width=\"0.3\"/>\n",
                            p0[0], p0[1], p1[0], p1[1]
                        ));
                    }
                }
            }
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, format!("overkill_hatch_{pattern}.svg"), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("unique_segment_count".into(), Value::U64(unique_segs.len() as u64)),
            ("duplicates_removed".into(), Value::U64(removed_dups)),
            ("hatch_stroke_count".into(), Value::U64(hatch_count)),
            ("pattern".into(), Value::String(pattern.to_string())),
            ("svg".into(), svg_h),
        ])))
    }

    /// #309: `hypermedia.interchange.transcode_dxf_dwg_eps`
    pub(crate) fn transcode_dxf_dwg_eps(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["direction", "format", "version", "source", "layers", "entities", "title"],
        )?;
        let direction = opt_str(args, "direction", "export")?;
        let fmt = opt_str(args, "format", "dxf")?;
        let version = opt_str(args, "version", "R2018")?;
        let title = opt_str(args, "title", "QualiaDraft")?;

        match direction {
            "export" => {
                let ent_count = args.get("entities").map(list).transpose()?.map(|l| l.len()).unwrap_or(0);
                let payload = match fmt {
                    "dxf" => {
                        let acadver = match version {
                            "R2000" => "AC1015",
                            "R2010" => "AC1024",
                            _ => "AC1032",
                        };
                        let mut dxf = format!(
                            "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\n{acadver}\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n"
                        );
                        if let Some(ev) = args.get("entities") {
                            for e in list(ev)? {
                                let erec = record(e)?;
                                let layer = opt_str(erec, "layer", "0")?;
                                let x1 = number(erec, "x1", 0.0)?;
                                let y1 = number(erec, "y1", 0.0)?;
                                let x2 = number(erec, "x2", 10.0)?;
                                let y2 = number(erec, "y2", 0.0)?;
                                dxf.push_str(&format!(
                                    "0\nLINE\n8\n{layer}\n10\n{x1:.4}\n20\n{y1:.4}\n11\n{x2:.4}\n21\n{y2:.4}\n"
                                ));
                            }
                        }
                        dxf.push_str("0\nENDSEC\n0\nEOF\n");
                        dxf.into_bytes()
                    }
                    "eps" => {
                        let mut eps = format!(
                            "%!PS-Adobe-3.0 EPSF-3.0\n%%Title: {title}\n%%BoundingBox: 0 0 200 200\nnewpath\n"
                        );
                        if let Some(ev) = args.get("entities") {
                            for e in list(ev)? {
                                let erec = record(e)?;
                                let x1 = number(erec, "x1", 0.0)?;
                                let y1 = number(erec, "y1", 0.0)?;
                                let x2 = number(erec, "x2", 10.0)?;
                                let y2 = number(erec, "y2", 0.0)?;
                                eps.push_str(&format!("{x1:.2} {y1:.2} moveto {x2:.2} {y2:.2} lineto\n"));
                            }
                        }
                        eps.push_str("stroke\n%%EOF\n");
                        eps.into_bytes()
                    }
                    other => return Err(format!("Unsupported format '{other}'. Expected dxf or eps")),
                };
                let digest = format!("{:x}", Sha256::digest(&payload));
                let byte_len = payload.len();
                let res_h = store_encoded(self, format!("{title}.{fmt}"), fmt, payload)?;
                Ok(rec(BTreeMap::from([
                    ("direction".into(), Value::String("export".into())),
                    ("format".into(), Value::String(fmt.to_string())),
                    ("version".into(), Value::String(version.to_string())),
                    ("entity_count".into(), Value::U64(ent_count as u64)),
                    ("bytes".into(), Value::U64(byte_len as u64)),
                    ("sha256".into(), Value::String(digest)),
                    ("resource".into(), res_h),
                ])))
            }
            "import" => {
                let src_h = required(args, "source")?;
                let Artifact::Encoded(res) = self.workspace.get(src_h)? else {
                    return Err("Expected encoded DXF or EPS resource handle".into());
                };
                let content = std::str::from_utf8(&res.bytes)
                    .map_err(|_| "Source DXF/EPS is not valid UTF-8".to_string())?;
                let entity_count = if fmt == "eps" {
                    content.matches("lineto").count()
                } else {
                    content.matches("\nLINE\n").count() + content.matches("\nCIRCLE\n").count()
                };
                Ok(rec(BTreeMap::from([
                    ("direction".into(), Value::String("import".into())),
                    ("format".into(), Value::String(fmt.to_string())),
                    ("entity_count".into(), Value::U64(entity_count as u64)),
                    ("bytes".into(), Value::U64(res.bytes.len() as u64)),
                ])))
            }
            other => Err(format!("Unknown direction '{other}'. Expected import or export")),
        }
    }

    /// #310: `hypermedia.discourse.plot_paper_space_sheet`
    pub(crate) fn plot_paper_space_sheet(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["title", "paper", "plot_style", "viewports", "entities"])?;
        let title = text(required(args, "title")?)?;
        let paper = opt_str(args, "paper", "A3")?;
        let (pw, ph) = match paper {
            "A4" => (297.0f64, 210.0f64),
            "A3" => (420.0, 297.0),
            "A1" => (841.0, 594.0),
            "ARCH_D" => (914.4, 609.6),
            other => return Err(format!("Unsupported paper size '{other}'")),
        };
        let plot_style = opt_str(args, "plot_style", "monochrome")?;
        if !matches!(plot_style, "monochrome" | "grayscale" | "acad_color") {
            return Err(format!("Unsupported plot_style '{plot_style}'"));
        }
        let viewports = list(required(args, "viewports")?)?;
        if viewports.is_empty() || viewports.len() > 16 {
            return Err("viewports requires 1 to 16 viewport entries".into());
        }
        let entities = args.get("entities").map(list).transpose()?.unwrap_or(&[]);
        self.charge(viewports.len() * entities.len().max(1) * 4, 16_384)?;

        let stroke_color = match plot_style {
            "monochrome" => "#000000",
            "grayscale" => "#475569",
            _ => "#0284c7",
        };
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {pw:.1} {ph:.1}\">\n\
             <rect x=\"8\" y=\"8\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#ffffff\" stroke=\"#000000\" stroke-width=\"0.5\"/>\n\
             <text x=\"16\" y=\"22\" font-family=\"sans-serif\" font-size=\"7\">{title} ({paper} / {plot_style})</text>\n",
            pw - 16.0,
            ph - 16.0
        );
        let mut plotted_entities = 0u64;
        for vp in viewports {
            let vrec = record(vp)?;
            let vx = number(vrec, "x_mm", 20.0)?;
            let vy = number(vrec, "y_mm", 30.0)?;
            let vw = number(vrec, "w_mm", 150.0)?.max(10.0);
            let vh = number(vrec, "h_mm", 120.0)?.max(10.0);
            let scale = number(vrec, "scale", 1.0)?.clamp(1e-4, 100.0);
            let frozen: BTreeSet<String> = match vrec.get("frozen_layers") {
                Some(fv) => list(fv)?
                    .iter()
                    .map(|x| text(x).map(str::to_string))
                    .collect::<Result<BTreeSet<_>, _>>()?,
                None => BTreeSet::new(),
            };
            svg.push_str(&format!(
                "  <rect x=\"{vx:.1}\" y=\"{vy:.1}\" width=\"{vw:.1}\" height=\"{vh:.1}\" fill=\"none\" stroke=\"#94a3b8\" stroke-dasharray=\"3 2\"/>\n"
            ));
            for e in entities {
                let erec = record(e)?;
                let layer = opt_str(erec, "layer", "0")?;
                if frozen.contains(layer) {
                    continue;
                }
                let x1 = vx + number(erec, "x1", 0.0)? * scale;
                let y1 = vy + number(erec, "y1", 0.0)? * scale;
                let x2 = vx + number(erec, "x2", 10.0)? * scale;
                let y2 = vy + number(erec, "y2", 10.0)? * scale;
                let lw = number(erec, "lineweight_mm", 0.25)?.clamp(0.05, 2.0);
                svg.push_str(&format!(
                    "  <line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" stroke=\"{stroke_color}\" stroke-width=\"{lw:.2}\"/>\n"
                ));
                plotted_entities += 1;
            }
        }
        svg.push_str("</svg>\n");
        let svg_h = store_encoded(self, "paper_space_sheet.svg".into(), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("sheet_svg".into(), svg_h),
            ("paper".into(), Value::String(paper.to_string())),
            ("plot_style".into(), Value::String(plot_style.to_string())),
            ("viewport_count".into(), Value::U64(viewports.len() as u64)),
            ("plotted_entities".into(), Value::U64(plotted_entities)),
        ])))
    }
}
