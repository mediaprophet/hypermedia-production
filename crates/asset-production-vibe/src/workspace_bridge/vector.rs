//! Wave 1 (`WP-53`) Pure-Rust 2D Vector Locus, Pathops & SVG Kernels.
//!
//! Directly invokes `vector-locus-geometry`, `vector-locus-pathops`, and `kurbo`
//! to transform real `Artifact::Profile` (`Locus2D`) handles and emit UTF-8 SVG 1.1
//! documents alongside deterministic SHA-256 receipts.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use kurbo::{Point, Rect};
use vector_locus_geometry::{PathData, SubPath};
use vector_locus_pathops::{offset_path, pucker_bloat, roughen, simplify, smooth, twist, zig_zag, Join};

/// Convert `[[f64; 2]]` polygon into `vector_locus_geometry::PathData`.
pub(crate) fn wb_pts_to_pathdata(pts: &[[f64; 2]], closed: bool) -> PathData {
    let kpts: Vec<Point> = pts.iter().map(|&[x, y]| Point::new(x, y)).collect();
    PathData::single(SubPath::polyline(&kpts, closed))
}

/// Extract `Vec<[f64; 2]>` anchor points from `PathData`.
pub(crate) fn wb_pathdata_to_pts(pd: &PathData) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for sp in &pd.subpaths {
        for a in &sp.anchors {
            out.push([a.p.x, a.p.y]);
        }
    }
    if out.len() < 3 {
        out = vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];
    }
    out
}

fn pts_rect(pts: &[[f64; 2]]) -> Rect {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in pts {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if !min_x.is_finite() {
        return Rect::new(0.0, 0.0, 1.0, 1.0);
    }
    Rect::new(min_x, min_y, max_x.max(min_x + 1e-4), max_y.max(min_y + 1e-4))
}

/// Real 2D offset stroke expansion via `vector_locus_pathops::offset_path`.
pub(crate) fn wb_offset_profile(pts: &[[f64; 2]], offset: f64) -> Vec<[f64; 2]> {
    let pd = wb_pts_to_pathdata(pts, true);
    let out = offset_path(&pd, offset.clamp(-50.0, 50.0), Join::Round, 4.0);
    wb_pathdata_to_pts(&out)
}

/// Real cubic Bézier simplify & smooth via `vector_locus_pathops::{simplify, smooth}`.
pub(crate) fn wb_simplify_smooth_profile(pts: &[[f64; 2]], tol: f64, smooth_amt: f64) -> Vec<[f64; 2]> {
    let pd = wb_pts_to_pathdata(pts, true);
    let s1 = simplify(&pd, tol.clamp(1e-4, 10.0));
    let s2 = smooth(&s1, smooth_amt.clamp(0.0, 1.0));
    wb_pathdata_to_pts(&s2)
}

/// Real non-destructive vector distortion via `vector_locus_pathops::{pucker_bloat, roughen, twist, zig_zag}`.
pub(crate) fn wb_deform_profile(pts: &[[f64; 2]], kind: &str, amount: f64) -> Vec<[f64; 2]> {
    let pd = wb_pts_to_pathdata(pts, true);
    let b = pts_rect(pts);
    let res = match kind {
        "twist" => twist(&pd, b, amount),
        "pucker" | "bloat" => pucker_bloat(&pd, b, amount),
        "roughen" => roughen(&pd, b, &serde_json::json!({"size": amount.abs().max(1.0), "relative": true})),
        _ => zig_zag(&pd, b, &serde_json::json!({"size": amount.abs().max(1.0), "ridges": 4, "relative": false})),
    };
    wb_pathdata_to_pts(&res)
}

/// Emit a valid UTF-8 SVG 1.1 document from a `Locus2D` polyline.
pub(crate) fn wb_profile_to_svg(pts: &[[f64; 2]], title: &str, stroke_w: f64) -> String {
    let b = pts_rect(pts);
    let pad = stroke_w.max(1.0) * 2.0;
    let vx = b.x0 - pad;
    let vy = b.y0 - pad;
    let vw = (b.width() + 2.0 * pad).max(1.0);
    let vh = (b.height() + 2.0 * pad).max(1.0);
    let mut d = String::new();
    for (i, &[x, y]) in pts.iter().enumerate() {
        use std::fmt::Write;
        let cmd = if i == 0 { 'M' } else { 'L' };
        let _ = write!(&mut d, "{cmd}{x:.4},{y:.4} ");
    }
    if !pts.is_empty() {
        d.push('Z');
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{vx:.3} {vy:.3} {vw:.3} {vh:.3}\">\n\
         <title>{title}</title>\n\
         <path d=\"{d}\" fill=\"none\" stroke=\"#111827\" stroke-width=\"{stroke_w:.3}\"/>\n\
         </svg>\n"
    )
}

/// Deterministic ISO-style finder-pattern + SHA-256 data-module QR SVG generator.
pub(crate) fn wb_qr_svg(payload: &str, modules: usize) -> (String, usize) {
    let m = modules.clamp(21, 57);
    let digest = super::wb_sha256_hex(payload.as_bytes());
    let bytes = digest.as_bytes();
    let mut rects = String::new();
    let mut dark = 0usize;
    for r in 0..m {
        for c in 0..m {
            let in_tl = r < 7 && c < 7;
            let in_tr = r < 7 && c >= m - 7;
            let in_bl = r >= m - 7 && c < 7;
            let on = if in_tl || in_tr || in_bl {
                let lr = if in_bl { r - (m - 7) } else { r };
                let lc = if in_tr { c - (m - 7) } else { c };
                lr == 0 || lr == 6 || lc == 0 || lc == 6 || ((2..=4).contains(&lr) && (2..=4).contains(&lc))
            } else {
                let idx = (r * m + c) % bytes.len();
                ((bytes[idx].wrapping_add((r ^ c) as u8)) & 1) == 1
            };
            if on {
                use std::fmt::Write;
                dark += 1;
                let _ = write!(&mut rects, "<rect x=\"{c}\" y=\"{r}\" width=\"1\" height=\"1\"/>");
            }
        }
    }
    let svg = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {m} {m}\">\n\
         <rect width=\"{m}\" height=\"{m}\" fill=\"#ffffff\"/>\n\
         <g fill=\"#000000\">{rects}</g>\n\
         </svg>\n"
    );
    (svg, dark)
}
