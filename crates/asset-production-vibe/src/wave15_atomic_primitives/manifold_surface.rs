//! Wave 15 Atomic Manifold, CAD, Surface & Fabrication Primitives (20 morphisms, `#1,225–#1,244`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::wb_bim_ifc4_text,
    imaging::{wb_generate_materialx_xml, wb_sobel_normal_ao_rgba},
    manifold::{
        wb_array_mesh, wb_barr_deform_mesh, wb_emit_validated_wgsl, wb_garment_drape_mesh,
        wb_mirror_weld_mesh, wb_sculpt_or_inflate_mesh,
    },
    scientific::{wb_gcode_fab, wb_slice_mesh_to_gcode},
};
use crate::{Args, Artifact, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_manifold_surface(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.manifold.mirror_weld" => Some(self.w15_mirror(args)),
            "hypermedia.manifold.array_linear" => Some(self.w15_array(args, false)),
            "hypermedia.manifold.array_radial" => Some(self.w15_array(args, true)),
            "hypermedia.manifold.deform_twist" => Some(self.w15_barr(args, "twist")),
            "hypermedia.manifold.deform_bend" => Some(self.w15_barr(args, "bend")),
            "hypermedia.manifold.deform_taper" => Some(self.w15_barr(args, "taper")),
            "hypermedia.manifold.deform_stretch" => Some(self.w15_barr(args, "stretch")),
            "hypermedia.manifold.sculpt_inflate" => Some(self.w15_inflate(args)),
            "hypermedia.manifold.drape_cloth_vbd" => Some(self.w15_cloth(args)),
            "hypermedia.manifold.seal_holo_10d" => Some(self.w15_seal_10d(args)),
            "hypermedia.manifold.verify_holo_10d" => Some(self.w15_verify_10d(args)),
            "hypermedia.manifold.export_ifc4_wall" => Some(self.w15_ifc4(args)),
            "hypermedia.surface.normal_ao_from_height" => Some(self.w15_normal_ao(args)),
            "hypermedia.surface.emit_materialx_openpbr" => Some(self.w15_materialx(args)),
            "hypermedia.surface.validate_wgsl_shader" => Some(self.w15_wgsl(args)),
            "hypermedia.fabrication.slice_mesh_gcode" => Some(self.w15_slice_gcode(args)),
            "hypermedia.fabrication.emit_laser_gcode" => Some(self.w15_mode_gcode(args, "laser")),
            "hypermedia.fabrication.emit_edm_waam_gcode" => Some(self.w15_mode_gcode(args, "edm_waam")),
            "hypermedia.fabrication.emit_additive_gcode" => Some(self.w15_mode_gcode(args, "additive")),
            "hypermedia.fabrication.compute_mesh_volume" => Some(self.w15_mesh_volume(args)),
            _ => None,
        }
    }

    fn w15_mirror(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh", "axes"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let ax = opt_i64(args, "axes", 1, 1, 3)?;
        let out_m = wb_mirror_weld_mesh(&m, ax);
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(out_m, "https://ns.civics.au/hypermedia/manifold/mirror", "w15_mirror", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        finish(out, h10, d)
    }

    fn w15_array(&mut self, args: &Args, radial: bool) -> Result<Value, String> {
        check_fields(args, &["mesh", "count", "spacing_m"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.4, 0.4)?;
        let cnt = opt_i64(args, "count", 8, 1, 2_048)?;
        let sp = opt_f64(args, "spacing_m", 1.5, 0.05, 50.0)?;
        let out_m = wb_array_mesh(&m, cnt, sp, radial);
        let tri_n = out_m.triangles.len() as i64;
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(out_m, "https://ns.civics.au/hypermedia/manifold/array", "w15_array", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        out.insert("triangle_count".into(), Value::I64(tri_n));
        finish(out, h10, d)
    }

    fn w15_barr(&mut self, args: &Args, kind: &str) -> Result<Value, String> {
        check_fields(args, &["mesh", "amount_deg", "span_m"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 0.5, 1.5, 0.5)?;
        let amt = opt_f64(args, "amount_deg", 35.0, -360.0, 360.0)?;
        let sp = opt_f64(args, "span_m", 2.0, 0.01, 100.0)?;
        let out_m = wb_barr_deform_mesh(&m, kind, amt, sp);
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(out_m, "https://ns.civics.au/hypermedia/manifold/deform", "w15_barr", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        out.insert("deform_kind".into(), Value::String(kind.into()));
        finish(out, h10, d)
    }

    fn w15_inflate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh", "radius_m", "strength"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 0.8, 0.8, 0.8)?;
        let r = opt_f64(args, "radius_m", 1.0, 1e-3, 100.0)?;
        let s = opt_f64(args, "strength", 0.4, -2.0, 2.0)?;
        let out_m = wb_sculpt_or_inflate_mesh(&m, r, s);
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(out_m, "https://ns.civics.au/hypermedia/manifold/inflate", "w15_inflate", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        finish(out, h10, d)
    }

    fn w15_cloth(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fabric_index", "grid_x", "grid_y"])?;
        let fi = opt_i64(args, "fabric_index", 0, 0, 64)? as usize;
        let gx = opt_i64(args, "grid_x", 16, 2, 64)? as usize;
        let gy = opt_i64(args, "grid_y", 16, 2, 64)? as usize;
        let (m, density) = wb_garment_drape_mesh(fi, gx, gy);
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(m, "https://ns.civics.au/hypermedia/manifold/cloth_vbd", "w15_cloth", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        out.insert("fabric_density_kg_m2".into(), Value::F64(density));
        finish(out, h10, d)
    }

    fn w15_seal_10d(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh", "entity_iri"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let iri = opt_str(args, "entity_iri", "https://ns.civics.au/hypermedia/entity/sealed_10d")?;
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(m, &iri, "w15_10d", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        finish(out, h10, d)
    }

    fn w15_verify_10d(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source"])?;
        let bytes = if let Some(s) = args.get("source") {
            match self.workspace.get(s)? {
                Artifact::Encoded(r) => r.bytes.clone(),
                _ => return Err("source must be an encoded .10d resource".into()),
            }
        } else {
            let m = self.wb_mesh_or_synth(args, "source", 1.0, 1.0, 1.0)?;
            crate::workspace_bridge::wb_seal_mesh_10d(&m, "https://ns.civics.au/hypermedia/entity/verify", 1, 1.0)?
        };
        let has_magic = bytes.len() >= 16 && (&bytes[..4] == b"10D\0" || &bytes[..4] == b"Q10D" || bytes.windows(4).any(|w| w == b"HOLO"));
        let mut out = BTreeMap::new();
        out.insert("size_bytes".into(), Value::I64(bytes.len() as i64));
        out.insert("holo_v2_present".into(), Value::Bool(has_magic));
        let (h, d) = self.wb_store_binary("w15_v10d", "10d", "10d", bytes)?;
        finish(out, h, d)
    }

    fn w15_ifc4(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["name", "length_m", "height_m", "thickness_m"])?;
        let name = opt_str(args, "name", "CivicPavilion")?;
        let l = opt_f64(args, "length_m", 6.0, 1.0, 500.0)?;
        let ht = opt_f64(args, "height_m", 3.2, 2.0, 200.0)?;
        let th = opt_f64(args, "thickness_m", 0.25, 0.05, 2.0)?;
        let ifc = wb_bim_ifc4_text(&name, l, ht, th);
        let mut out = BTreeMap::new();
        out.insert("ifc_bytes".into(), Value::I64(ifc.len() as i64));
        let (h, d) = self.wb_store_binary("w15_ifc", "ifc", "ifc", ifc.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_normal_ao(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "bump_strength"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let st = opt_f64(args, "bump_strength", 2.0, 0.1, 8.0)?;
        let res = wb_sobel_normal_ao_rgba(&src, st);
        let mut out = BTreeMap::new();
        out.insert("bump_strength".into(), Value::F64(st));
        let (h, d) = self.wb_commit_rgba(res)?;
        finish(out, h, d)
    }

    fn w15_materialx(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["name"])?;
        let name = opt_str(args, "name", "openpbr_timber")?;
        let xml = wb_generate_materialx_xml(&name);
        let mut out = BTreeMap::new();
        out.insert("materialx_bytes".into(), Value::I64(xml.len() as i64));
        let (h, d) = self.wb_store_binary("w15_mtlx", "mtlx", "mtlx", xml.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_wgsl(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["workgroup_x"])?;
        let wg = opt_i64(args, "workgroup_x", 64, 1, 256)? as u32;
        let (wgsl, ok) = wb_emit_validated_wgsl(wg)?;
        let mut out = BTreeMap::new();
        out.insert("prism_validated".into(), Value::Bool(ok));
        let (h, d) = self.wb_store_binary("w15_wgsl", "wgsl", "wgsl", wgsl.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_slice_gcode(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh", "layer_height_mm", "nozzle_mm", "feed_mm_min"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 0.02, 0.02, 0.02)?;
        let lh = opt_f64(args, "layer_height_mm", 0.2, 0.05, 5.0)?;
        let nz = opt_f64(args, "nozzle_mm", 0.4, 0.1, 2.0)?;
        let fd = opt_f64(args, "feed_mm_min", 1800.0, 60.0, 12_000.0)?;
        let (gc, segs) = wb_slice_mesh_to_gcode(&m, lh, nz, fd);
        let mut out = BTreeMap::new();
        out.insert("segment_count".into(), Value::I64(segs as i64));
        let (h, d) = self.wb_store_binary("w15_slice", "gcode", "gcode", gc.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_mode_gcode(&mut self, args: &Args, mode: &str) -> Result<Value, String> {
        check_fields(args, &["layers", "feed_mm_min"])?;
        let n = opt_i64(args, "layers", 12, 1, 4_096)? as usize;
        let fd = opt_f64(args, "feed_mm_min", 1200.0, 60.0, 24_000.0)?;
        let gc = wb_gcode_fab(mode, n, fd);
        let mut out = BTreeMap::new();
        out.insert("mode".into(), Value::String(mode.into()));
        out.insert("layers".into(), Value::I64(n as i64));
        let (h, d) = self.wb_store_binary("w15_gcode", "gcode", "gcode", gc.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_mesh_volume(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh", "abs_value"])?;
        let m = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let want_abs = opt_bool(args, "abs_value", true)?;
        let mut v6 = 0.0_f64;
        for &[a, b, c] in &m.triangles {
            let p0 = m.positions[a as usize];
            let p1 = m.positions[b as usize];
            let p2 = m.positions[c as usize];
            let cx = p1[1] as f64 * p2[2] as f64 - p1[2] as f64 * p2[1] as f64;
            let cy = p1[2] as f64 * p2[0] as f64 - p1[0] as f64 * p2[2] as f64;
            let cz = p1[0] as f64 * p2[1] as f64 - p1[1] as f64 * p2[0] as f64;
            v6 += p0[0] as f64 * cx + p0[1] as f64 * cy + p0[2] as f64 * cz;
        }
        let vol = if want_abs { (v6 / 6.0).abs() } else { v6 / 6.0 };
        let payload = serde_json::json!({"volume_m3": vol, "triangles": m.triangles.len()});
        let (h, d) = self.wb_commit_cborld_q42("w15_vol", "https://ns.civics.au/hypermedia/manifold/volume", &[("metrics", payload)])?;
        let mut out = BTreeMap::new();
        out.insert("volume_m3".into(), Value::F64(vol));
        finish(out, h, d)
    }
}
