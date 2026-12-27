#![allow(unused_imports)]
//! Wave 14 Part 1 (Volume II `#1,113–#1,158`, 46 morphisms):
//! Audio DSP/Synths/Middleware (`#1,113–#1,137`) & DTP/Fonts/DataViz/UI Kits (`#1,138–#1,158`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::{
        wb_audio_compress, wb_audio_encode_container, wb_audio_eq7, wb_audio_lufs,
        wb_audio_maximize, wb_audio_reverb, wb_audio_synth_osc, wb_chart_or_dieline_svg,
    },
    imaging::wb_resample_rgba,
    wb_box_mesh,
};


impl AssetHost<'_> {
    pub(crate) fn v2_1157_multi_dpi_icons(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["base_icon_px", "scale_factors", "rgba"])?;
        let base = opt_i64(args, "base_icon_px", 24, 8, 512)?;
        let scales = opt_i64(args, "scale_factors", 4, 1, 8)?;
        let target_px = (base * scales).clamp(8, 256) as u32;
        let snapped = target_px as i64 == base * scales;
        let mut out = BTreeMap::new();
        out.insert("exported_dpi_variants".into(), Value::I64(scales));
        out.insert("max_icon_px".into(), Value::I64(base * scales));
        out.insert("pixel_grid_snapped".into(), Value::Bool(snapped));
        let meta_report = serde_json::json!({"base": base, "scales": scales, "target_px": target_px});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let icon = wb_resample_rgba(&src_img, target_px, target_px, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(icon)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multi_dpi_icons_q42", "https://ns.civics.au/hypermedia/entity/multi_dpi_icons", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1158_import_markup(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dialect", "heading_count", "code_blocks"])?;
        let dial = opt_str(args, "dialect", "typst")?;
        let heads = opt_i64(args, "heading_count", 8, 0, 100_000)?;
        let code = opt_i64(args, "code_blocks", 5, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("parsed_dialect".into(), Value::String(dial.clone()));
        out.insert("ast_sections".into(), Value::I64(heads + code));
        let meta_report = serde_json::json!({"dialect": dial, "sections": heads + code});
        let (h_q42, digest) = self.wb_commit_cborld_q42("import_markup", "https://ns.civics.au/hypermedia/entity/import_markup", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }
}
