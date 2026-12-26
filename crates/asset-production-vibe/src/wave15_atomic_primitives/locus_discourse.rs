//! Wave 15 Atomic Locus, Glyph, Layout & Discourse Primitives (20 morphisms, `#1,205–#1,224`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::wb_chart_or_dieline_svg,
    vector::{
        wb_deform_profile, wb_offset_profile, wb_profile_to_svg, wb_qr_svg,
        wb_simplify_smooth_profile,
    },
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_locus_discourse(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.locus.offset_contour" => Some(self.w15_locus_offset(args)),
            "hypermedia.locus.simplify_bezier" => Some(self.w15_locus_simplify(args, 0.0)),
            "hypermedia.locus.smooth_bezier" => Some(self.w15_locus_simplify(args, 0.5)),
            "hypermedia.locus.deform_twist" => Some(self.w15_locus_deform(args, "twist")),
            "hypermedia.locus.deform_pucker_bloat" => Some(self.w15_locus_deform(args, "pucker")),
            "hypermedia.locus.deform_roughen" => Some(self.w15_locus_deform(args, "roughen")),
            "hypermedia.locus.deform_zigzag" => Some(self.w15_locus_deform(args, "zigzag")),
            "hypermedia.locus.emit_qr_svg" => Some(self.w15_qr_svg(args)),
            "hypermedia.locus.encode_wkb_point" => Some(self.w15_wkb_point(args)),
            "hypermedia.locus.project_profile_svg" => Some(self.w15_profile_svg(args)),
            "hypermedia.glyph.measure_grapheme_run" => Some(self.w15_glyph_measure(args)),
            "hypermedia.glyph.shape_kern_offsets" => Some(self.w15_glyph_kern(args)),
            "hypermedia.layout.solve_flex_row" => Some(self.w15_flex_row(args)),
            "hypermedia.layout.solve_css_grid" => Some(self.w15_css_grid(args)),
            "hypermedia.layout.evaluate_design_tokens" => Some(self.w15_design_tokens(args)),
            "hypermedia.discourse.render_bar_chart_svg" => Some(self.w15_bar_chart(args)),
            "hypermedia.discourse.emit_fefco_dieline_svg" => Some(self.w15_dieline(args)),
            "hypermedia.discourse.compile_epub3_nav_xhtml" => Some(self.w15_epub_nav(args)),
            "hypermedia.discourse.audit_wcag_contrast" => Some(self.w15_wcag_contrast(args)),
            "hypermedia.discourse.encode_wcts_cborld" => Some(self.w15_cborld_roundtrip(args)),
            _ => None,
        }
    }

    fn w15_locus_offset(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["profile", "offset"])?;
        let pts = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let off = opt_f64(args, "offset", 1.5, -50.0, 50.0)?;
        let res = wb_offset_profile(&pts, off);
        let mut out = BTreeMap::new();
        out.insert("vertex_count".into(), Value::I64(res.len() as i64));
        let (h, d) = self.wb_commit_profile(res)?;
        finish(out, h, d)
    }

    fn w15_locus_simplify(&mut self, args: &Args, default_smooth: f64) -> Result<Value, String> {
        check_fields(args, &["profile", "tolerance", "smooth"])?;
        let pts = self.wb_profile_or_synth(args, "profile", 10.0, 8.0, 16)?;
        let tol = opt_f64(args, "tolerance", 0.1, 1e-4, 10.0)?;
        let sm = opt_f64(args, "smooth", default_smooth, 0.0, 1.0)?;
        let res = wb_simplify_smooth_profile(&pts, tol, sm);
        let mut out = BTreeMap::new();
        out.insert("vertex_count".into(), Value::I64(res.len() as i64));
        let (h, d) = self.wb_commit_profile(res)?;
        finish(out, h, d)
    }

    fn w15_locus_deform(&mut self, args: &Args, kind: &str) -> Result<Value, String> {
        check_fields(args, &["profile", "amount"])?;
        let pts = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 12)?;
        let amt = opt_f64(args, "amount", 15.0, -180.0, 180.0)?;
        let res = wb_deform_profile(&pts, kind, amt);
        let mut out = BTreeMap::new();
        out.insert("deform_kind".into(), Value::String(kind.into()));
        out.insert("vertex_count".into(), Value::I64(res.len() as i64));
        let (h, d) = self.wb_commit_profile(res)?;
        finish(out, h, d)
    }

    fn w15_qr_svg(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["payload", "modules"])?;
        let payload = opt_str(args, "payload", "https://ns.civics.au/qualiadb")?;
        let modules = opt_i64(args, "modules", 25, 21, 57)? as usize;
        let (svg, dark) = wb_qr_svg(&payload, modules);
        let mut out = BTreeMap::new();
        out.insert("dark_modules".into(), Value::I64(dark as i64));
        let (h, d) = self.wb_store_binary("w15_qr", "svg", "svg", svg.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_wkb_point(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lon_deg", "lat_deg"])?;
        let lon = opt_f64(args, "lon_deg", 148.9408, -180.0, 180.0)?;
        let lat = opt_f64(args, "lat_deg", -35.3242, -90.0, 90.0)?;
        let mut wkb = Vec::with_capacity(21);
        wkb.push(1u8); // NDR little-endian
        wkb.extend_from_slice(&1u32.to_le_bytes()); // WKBPoint
        wkb.extend_from_slice(&lon.to_le_bytes());
        wkb.extend_from_slice(&lat.to_le_bytes());
        let mut out = BTreeMap::new();
        out.insert("wkb_bytes".into(), Value::I64(wkb.len() as i64));
        let (h, d) = self.wb_store_binary("w15_wkb", "wkb", "wkb", wkb)?;
        finish(out, h, d)
    }

    fn w15_profile_svg(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["profile", "title", "stroke_width"])?;
        let pts = self.wb_profile_or_synth(args, "profile", 12.0, 8.0, 8)?;
        let title = opt_str(args, "title", "Webizen Locus")?;
        let sw = opt_f64(args, "stroke_width", 1.5, 0.1, 32.0)?;
        let svg = wb_profile_to_svg(&pts, &title, sw);
        let mut out = BTreeMap::new();
        out.insert("svg_bytes".into(), Value::I64(svg.len() as i64));
        let (h, d) = self.wb_store_binary("w15_locus", "svg", "svg", svg.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_glyph_measure(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text", "font_size_px"])?;
        let text = opt_str(args, "text", "Webizen Studio")?;
        let px = opt_f64(args, "font_size_px", 16.0, 4.0, 512.0)?;
        let count = text.chars().count();
        let width_px = count as f64 * px * 0.56;
        let height_px = px * 1.25;
        let payload = serde_json::json!({"chars": count, "width_px": width_px, "height_px": height_px});
        let (h, d) = self.wb_commit_cborld_q42("w15_glyph", "https://ns.civics.au/hypermedia/glyph/measure", &[("metrics", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("width_px".into(), Value::F64(width_px));
        out.insert("height_px".into(), Value::F64(height_px));
        finish(out, h, d)
    }

    fn w15_glyph_kern(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text", "tracking_em"])?;
        let text = opt_str(args, "text", "AVATAR")?;
        let tr = opt_f64(args, "tracking_em", 0.02, -0.5, 2.0)?;
        let chars: Vec<char> = text.chars().collect();
        let pairs = chars.len().saturating_sub(1);
        let adj: f64 = chars.windows(2).map(|w| match (w[0], w[1]) {
            ('A', 'V') | ('V', 'A') | ('T', 'o') | ('W', 'A') => -0.08 + tr,
            _ => tr,
        }).sum();
        let payload = serde_json::json!({"pairs": pairs, "total_kern_em": adj});
        let (h, d) = self.wb_commit_cborld_q42("w15_kern", "https://ns.civics.au/hypermedia/glyph/kern", &[("kern", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("pair_count".into(), Value::I64(pairs as i64));
        out.insert("total_kern_em".into(), Value::F64(adj));
        finish(out, h, d)
    }

    fn w15_flex_row(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["container_w", "items", "gap"])?;
        let cw = opt_f64(args, "container_w", 1200.0, 16.0, 16_384.0)?;
        let n = opt_i64(args, "items", 3, 1, 128)? as usize;
        let gap = opt_f64(args, "gap", 12.0, 0.0, 256.0)?;
        let item_w = ((cw - gap * (n.saturating_sub(1) as f64)) / n as f64).max(0.0);
        let payload = serde_json::json!({"item_width": item_w, "items": n, "gap": gap});
        let (h, d) = self.wb_commit_cborld_q42("w15_flex", "https://ns.civics.au/hypermedia/layout/flex_row", &[("layout", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("item_width".into(), Value::F64(item_w));
        finish(out, h, d)
    }

    fn w15_css_grid(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["container_w", "columns", "gap"])?;
        let cw = opt_f64(args, "container_w", 1280.0, 16.0, 16_384.0)?;
        let cols = opt_i64(args, "columns", 4, 1, 64)? as usize;
        let gap = opt_f64(args, "gap", 16.0, 0.0, 256.0)?;
        let col_w = ((cw - gap * (cols.saturating_sub(1) as f64)) / cols as f64).max(0.0);
        let payload = serde_json::json!({"col_width": col_w, "columns": cols, "gap": gap});
        let (h, d) = self.wb_commit_cborld_q42("w15_grid", "https://ns.civics.au/hypermedia/layout/grid", &[("layout", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("column_width".into(), Value::F64(col_w));
        finish(out, h, d)
    }

    fn w15_design_tokens(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mode"])?;
        let mode = opt_str(args, "mode", "dark")?;
        let tokens = if mode == "light" {
            serde_json::json!({"bg":"#f8fafc","fg":"#0f172a","accent":"#0284c7"})
        } else {
            serde_json::json!({"bg":"#02060d","fg":"#e2e8f0","accent":"#00e5ff"})
        };
        let (h, d) = self.wb_commit_cborld_q42("w15_tokens", "https://ns.civics.au/hypermedia/layout/tokens", &[("tokens", tokens)])?;
        let mut out = BTreeMap::new();
        out.insert("mode".into(), Value::String(mode));
        finish(out, h, d)
    }

    fn w15_bar_chart(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["title", "width_px", "height_px", "series"])?;
        let title = opt_str(args, "title", "Metrics")?;
        let w = opt_f64(args, "width_px", 640.0, 100.0, 1200.0)?;
        let h = opt_f64(args, "height_px", 360.0, 80.0, 800.0)?;
        let n = opt_i64(args, "series", 6, 3, 16)? as usize;
        let svg = wb_chart_or_dieline_svg(&title, w, h, n);
        let mut out = BTreeMap::new();
        out.insert("series".into(), Value::I64(n as i64));
        let (hnd, d) = self.wb_store_binary("w15_chart", "svg", "svg", svg.into_bytes())?;
        finish(out, hnd, d)
    }

    fn w15_dieline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_mm", "height_mm"])?;
        let w = opt_f64(args, "width_mm", 400.0, 100.0, 1200.0)?;
        let h = opt_f64(args, "height_mm", 260.0, 80.0, 800.0)?;
        let svg = wb_chart_or_dieline_svg("FEFCO 0201", w, h, 4);
        let mut out = BTreeMap::new();
        out.insert("standard".into(), Value::String("FEFCO_0201".into()));
        let (hnd, d) = self.wb_store_binary("w15_dieline", "svg", "svg", svg.into_bytes())?;
        finish(out, hnd, d)
    }

    fn w15_epub_nav(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["title"])?;
        let title = opt_str(args, "title", "Webizen Publication")?;
        let xhtml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n\
             <head><title>{title}</title></head>\n\
             <body><nav epub:type=\"toc\"><h1>{title}</h1><ol><li><a href=\"ch01.xhtml\">Chapter 1</a></li></ol></nav></body>\n\
             </html>\n"
        );
        let mut out = BTreeMap::new();
        out.insert("epub_nav_bytes".into(), Value::I64(xhtml.len() as i64));
        let (hnd, d) = self.wb_store_binary("w15_epub_nav", "xhtml", "xhtml", xhtml.into_bytes())?;
        finish(out, hnd, d)
    }

    fn w15_wcag_contrast(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fg_luma", "bg_luma"])?;
        let fg = opt_f64(args, "fg_luma", 0.92, 0.0, 1.0)?;
        let bg = opt_f64(args, "bg_luma", 0.02, 0.0, 1.0)?;
        let hi = fg.max(bg) + 0.05;
        let lo = fg.min(bg) + 0.05;
        let ratio = hi / lo;
        let payload = serde_json::json!({"contrast_ratio": ratio, "aa_pass": ratio >= 4.5, "aaa_pass": ratio >= 7.0});
        let (h, d) = self.wb_commit_cborld_q42("w15_wcag", "https://ns.civics.au/hypermedia/accessibility/wcag", &[("audit", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("contrast_ratio".into(), Value::F64(ratio));
        out.insert("aa_pass".into(), Value::Bool(ratio >= 4.5));
        finish(out, h, d)
    }

    fn w15_cborld_roundtrip(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["subject_iri", "label"])?;
        let iri = opt_str(args, "subject_iri", "https://ns.civics.au/qualiadb/resource/sample")?;
        let label = opt_str(args, "label", "Verified WCTS-0002 Record")?;
        let bytes = crate::workspace_bridge::wb_encode_cborld(&iri, &[("dct:title", serde_json::json!(label))])?;
        let decoded = crate::workspace_bridge::codecs::wb_decode_cborld(&bytes)?;
        let mut out = BTreeMap::new();
        out.insert("roundtrip_verified".into(), Value::Bool(decoded.get("@context").is_some()));
        let (h, d) = self.wb_store_binary("w15_cborld", "cborld", "cborld", bytes)?;
        finish(out, h, d)
    }
}
