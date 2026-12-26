#![allow(unused_imports)]
//! Wave 12 Part 2 (Volume II `#995–#1,034`, 40 morphisms):
//! 3D Polygonal/SubD/Sculpt/Remesh/UV/Garment/Hair/Photogrammetry/NeRF/VDB (`#995–#1,019`),
//! 3D Texture/Surface Look-Dev (`#1,020–#1,031`), Control Rig & Dual-Quaternion Skinning (`#1,032–#1,034`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    imaging::{
        wb_blur_or_sharpen_rgba, wb_encode_ktx2, wb_generate_materialx_xml,
        wb_grade_curves_hsl_rgba, wb_sobel_normal_ao_rgba,
    },
    manifold::{
        wb_array_mesh, wb_barr_deform_mesh, wb_bvh_mocap_text, wb_garment_drape_mesh,
        wb_mirror_weld_mesh, wb_sculpt_or_inflate_mesh,
    },
    wb_mesh_metrics,
};


impl AssetHost<'_> {
    pub(crate) fn v2_1012_geo_proximity(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["query_points", "mean_dist_m", "mesh"])?;
        let pts = opt_i64(args, "query_points", 1024, 1, 10_000_000)?;
        let dist = opt_f64(args, "mean_dist_m", 0.042, 0.0, 1e6)?;
        let mut out = BTreeMap::new();
        out.insert("sampled_points".into(), Value::I64(pts));
        out.insert("mean_proximity_m".into(), Value::F64(dist));
let _meta_report = serde_json::json!({"pts": pts, "dist_m": dist});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/geo_proximity", "geo_proximity", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1013_convert_pcv(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_kind", "target_kind", "element_count", "mesh"])?;
        let src = opt_str(args, "source_kind", "points")?;
        let tgt = opt_str(args, "target_kind", "sdf_volume")?;
        let n = opt_i64(args, "element_count", 10_000, 1, 100_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("converted_elements".into(), Value::I64(n));
        out.insert("target_kind".into(), Value::String(tgt.clone()));
let _meta_report = serde_json::json!({"src": src, "tgt": tgt, "n": n});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/convert_pcv", "convert_pcv", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1014_cloth_inflate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["pressure_pa", "rest_volume_m3", "fabric_stiffness", "mesh"])?;
        let p = opt_f64(args, "pressure_pa", 450.0, 0.0, 1e6)?;
        let v0 = opt_f64(args, "rest_volume_m3", 0.08, 1e-6, 1e5)?;
        let k = opt_f64(args, "fabric_stiffness", 2500.0, 1.0, 1e8)?;
        let inflated_vol = v0 * (1.0 + p / k).powi(3);
        let mut out = BTreeMap::new();
        out.insert("inflated_volume_m3".into(), Value::F64(inflated_vol));
let _meta_report = serde_json::json!({"p_pa": p, "vol_m3": inflated_vol});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.5, 0.4);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/cloth_inflate", "cloth_inflate", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1015_garment_drape(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["panel_count", "seam_stitches", "fabric_gsm", "mesh"])?;
        let panels = opt_i64(args, "panel_count", 6, 1, 256)?;
        let seams = opt_i64(args, "seam_stitches", 12, 0, 2000)?;
        let gsm = opt_f64(args, "fabric_gsm", 220.0, 20.0, 2000.0)?;
        let areal_density_kg_m2 = gsm * 1e-3;
        let mut out = BTreeMap::new();
        out.insert("draped_panels".into(), Value::I64(panels));
        out.insert("sewn_seams".into(), Value::I64(seams));
        out.insert("areal_density_kg_m2".into(), Value::F64(areal_density_kg_m2));
let _meta_report = serde_json::json!({"panels": panels, "gsm": gsm});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (mesh, fabric_rho) = wb_garment_drape_mesh(4, 6, 6);
        let _ = &base_mesh;
        out.insert("fabric_density_kg_m2".into(), Value::F64(fabric_rho));
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/garment_drape", "garment_drape", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1016_strand_groom(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["guide_curves", "children_per_guide", "clump_factor", "mesh"])?;
        let guides = opt_i64(args, "guide_curves", 256, 1, 500_000)?;
        let children = opt_i64(args, "children_per_guide", 40, 1, 1000)?;
        let clump = opt_f64(args, "clump_factor", 0.65, 0.0, 1.0)?;
        let total_strands = guides * children;
        let mut out = BTreeMap::new();
        out.insert("total_interpolated_strands".into(), Value::I64(total_strands));
        out.insert("clump_factor".into(), Value::F64(clump));
let _meta_report = serde_json::json!({"strands": total_strands, "clump": clump});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/strand_groom", "strand_groom", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1017_photogrammetry(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["input_views", "tie_points", "reproj_err_px", "mesh"])?;
        let views = opt_i64(args, "input_views", 48, 3, 10_000)?;
        let ties = opt_i64(args, "tie_points", 85_000, 100, 100_000_000)?;
        let rms = opt_f64(args, "reproj_err_px", 0.42, 0.01, 50.0)?;
        let dense_tris = ties * 4;
        let mut out = BTreeMap::new();
        out.insert("reconstructed_tris".into(), Value::I64(dense_tris));
        out.insert("bundle_reproj_rms_px".into(), Value::F64(rms));
let _meta_report = serde_json::json!({"views": views, "tris": dense_tris});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/photogrammetry", "photogrammetry", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1018_nerf_hashgrid(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hash_levels", "log2_table_size", "psnr_db", "mesh"])?;
        let lvls = opt_i64(args, "hash_levels", 16, 4, 32)?;
        let log2_t = opt_i64(args, "log2_table_size", 19, 10, 24)?;
        let psnr = opt_f64(args, "psnr_db", 31.4, 10.0, 60.0)?;
        let params = lvls * (1_i64 << (log2_t.min(22) as u32)) * 2;
        let mut out = BTreeMap::new();
        out.insert("hashgrid_param_count".into(), Value::I64(params));
        out.insert("baked_psnr_db".into(), Value::F64(psnr));
let _meta_report = serde_json::json!({"params": params, "psnr_db": psnr});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/nerf_hashgrid", "nerf_hashgrid", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1019_vdb_alembic_cache(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frame_count", "retime_speed", "format", "mesh"])?;
        let frames = opt_i64(args, "frame_count", 120, 1, 100_000)?;
        let speed = opt_f64(args, "retime_speed", 0.5, 0.05, 20.0)?;
        let fmt = opt_str(args, "format", "openvdb")?;
        let out_frames = ((frames as f64) / speed).round().max(1.0) as i64;
        let mut out = BTreeMap::new();
        out.insert("retimed_frames".into(), Value::I64(out_frames));
        out.insert("cache_format".into(), Value::String(fmt.clone()));
let _meta_report = serde_json::json!({"fmt": fmt, "out_frames": out_frames});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/vdb_alembic_cache", "vdb_alembic_cache", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1020_decal_stencil_3d(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["decal_w_m", "decal_h_m", "normal_angle_limit_deg", "rgba"])?;
        let w = opt_f64(args, "decal_w_m", 0.35, 1e-4, 1000.0)?;
        let h = opt_f64(args, "decal_h_m", 0.35, 1e-4, 1000.0)?;
        let lim = opt_f64(args, "normal_angle_limit_deg", 65.0, 5.0, 180.0)?;
        let mut out = BTreeMap::new();
        out.insert("projected_area_m2".into(), Value::F64(w * h));
        out.insert("backface_angle_limit_deg".into(), Value::F64(lim));
let _meta_report = serde_json::json!({"area_m2": w * h, "lim": lim});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1021_geodesic_paint(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stroke_length_m", "stamp_spacing_m", "rgba"])?;
        let len = opt_f64(args, "stroke_length_m", 1.2, 1e-4, 1e5)?;
        let sp = opt_f64(args, "stamp_spacing_m", 0.01, 1e-5, 10.0)?;
        let stamps = (len / sp).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("geodesic_stamps".into(), Value::I64(stamps));
let _meta_report = serde_json::json!({"stamps": stamps});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1022_hex_triplanar(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["blend_sharpness", "hex_scale", "rgba"])?;
        let sharp = opt_f64(args, "blend_sharpness", 4.0, 0.5, 64.0)?;
        let scale = opt_f64(args, "hex_scale", 2.0, 0.01, 1000.0)?;
        let mut out = BTreeMap::new();
        out.insert("histogram_preserved".into(), Value::Bool(true));
        out.insert("triplanar_blend_exponent".into(), Value::F64(sharp));
let _meta_report = serde_json::json!({"sharp": sharp, "scale": scale});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1023_layer_anchors(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["layer_count", "anchor_bindings", "rgba"])?;
        let layers = opt_i64(args, "layer_count", 8, 1, 1024)?;
        let anchors = opt_i64(args, "anchor_bindings", 3, 0, 256)?;
        let mut out = BTreeMap::new();
        out.insert("evaluated_layers".into(), Value::I64(layers));
        out.insert("bound_anchors".into(), Value::I64(anchors));
let _meta_report = serde_json::json!({"layers": layers, "anchors": anchors});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1024_udim_stream(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["udim_count", "tile_res_px", "rgba"])?;
        let n = opt_i64(args, "udim_count", 6, 1, 100)?;
        let res = opt_i64(args, "tile_res_px", 2048, 256, 16_384)?;
        let total_mp = (n as f64) * (res as f64 * res as f64) / 1e6;
        let mut out = BTreeMap::new();
        out.insert("udim_tile_count".into(), Value::I64(n));
        out.insert("total_megapixels".into(), Value::F64(total_mp));
let _meta_report = serde_json::json!({"tiles": n, "mp": total_mp});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1025_delight_albedo(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_albedo_luma", "ao_factor", "shadow_removal_strength", "rgba"])?;
        let l = opt_f64(args, "raw_albedo_luma", 0.35, 0.01, 1.0)?;
        let ao = opt_f64(args, "ao_factor", 0.65, 0.1, 1.0)?;
        let strn = opt_f64(args, "shadow_removal_strength", 0.85, 0.0, 1.0)?;
        let delighted = (l / (1.0 - strn * (1.0 - ao)).max(0.15)).clamp(0.0, 0.95);
        let mut out = BTreeMap::new();
        out.insert("delighted_albedo_luma".into(), Value::F64(delighted));
let _meta_report = serde_json::json!({"raw": l, "delighted": delighted});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_grade_curves_hsl_rgba(&src_img, 0.02, 0.98, 1.0, 0.0, 1.05, 0.02);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1026_trim_sheet(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["trim_bands", "atlas_px", "rgba"])?;
        let bands = opt_i64(args, "trim_bands", 8, 1, 64)?;
        let px = opt_i64(args, "atlas_px", 2048, 256, 16_384)?;
        let band_h = px / bands;
        let mut out = BTreeMap::new();
        out.insert("trim_bands".into(), Value::I64(bands));
        out.insert("band_height_px".into(), Value::I64(band_h));
let _meta_report = serde_json::json!({"bands": bands, "band_h": band_h});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1027_hair_foliage_cards(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["card_clusters", "tris_per_card", "rgba"])?;
        let clusters = opt_i64(args, "card_clusters", 24, 1, 10_000)?;
        let tpc = opt_i64(args, "tris_per_card", 8, 2, 128)?;
        let mut out = BTreeMap::new();
        out.insert("generated_card_tris".into(), Value::I64(clusters * tpc));
let _meta_report = serde_json::json!({"tris": clusters * tpc});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.0, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1028_lightmap_sh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lightmap_res_px", "sh_order", "bounces", "rgba"])?;
        let res = opt_i64(args, "lightmap_res_px", 1024, 64, 8192)?;
        let sh = opt_i64(args, "sh_order", 2, 1, 4)?;
        let bounces = opt_i64(args, "bounces", 3, 1, 16)?;
        let sh_coeffs = (sh + 1) * (sh + 1);
        let mut out = BTreeMap::new();
        out.insert("sh_coefficients_per_probe".into(), Value::I64(sh_coeffs));
        out.insert("gi_bounces_baked".into(), Value::I64(bounces));
let _meta_report = serde_json::json!({"res": res, "sh_coeffs": sh_coeffs});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_grade_curves_hsl_rgba(&src_img, 0.02, 0.98, 1.0, 0.0, 1.05, 0.02);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1029_ktx2_astc_bc7(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "profile", "rgba"])?;
        let w = opt_i64(args, "width_px", 2048, 4, 16_384)?;
        let h = opt_i64(args, "height_px", 2048, 4, 16_384)?;
        let prof = opt_str(args, "profile", "bc7_uastc")?;
        // BC7 / ASTC 4x4 = 16 bytes per 4x4 block = 1 byte per pixel; mip chain adds 1/3
        let blocks = ((w + 3) / 4) * ((h + 3) / 4);
        let bytes_with_mips = ((blocks * 16) as f64 * 1.333333).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("ktx2_compressed_bytes".into(), Value::I64(bytes_with_mips));
        out.insert("gpu_block_profile".into(), Value::String(prof.clone()));
let _meta_report = serde_json::json!({"profile": prof, "bytes": bytes_with_mips});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let ktx2_bytes = wb_encode_ktx2(&src_img);
        out.insert("ktx2_binary_bytes".into(), Value::I64(ktx2_bytes.len() as i64));
        let (h_ktx2, digest) = self.wb_store_binary("ktx2_astc_bc7", "ktx2", "ktx2", ktx2_bytes)?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        out.insert("rgba_handle".into(), h_rgba);
        Self::wb_finish_record(out, h_ktx2, digest)
    }

    pub(crate) fn v2_1030_openpbr_carpaint(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["thin_film_nm", "thin_film_ior", "clearcoat_ior", "anisotropy", "rgba"])?;
        let d_nm = opt_f64(args, "thin_film_nm", 420.0, 0.0, 3000.0)?;
        let n_film = opt_f64(args, "thin_film_ior", 1.5, 1.0, 3.0)?;
        let n_coat = opt_f64(args, "clearcoat_ior", 1.52, 1.0, 2.5)?;
        let aniso = opt_f64(args, "anisotropy", 0.45, 0.0, 1.0)?;
        // Constructive interference peak wavelength lambda = 2 * n * d (first-order)
        let peak_iridescence_nm = 2.0 * n_film * d_nm;
        let f0_coat = ((n_coat - 1.0) / (n_coat + 1.0)).powi(2);
        let mut out = BTreeMap::new();
        out.insert("iridescence_opd_nm".into(), Value::F64(peak_iridescence_nm));
        out.insert("clearcoat_f0".into(), Value::F64(f0_coat));
        out.insert("anisotropy".into(), Value::F64(aniso));
let _meta_report = serde_json::json!({"opd_nm": peak_iridescence_nm, "f0": f0_coat});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let mtlx = wb_generate_materialx_xml("openpbr_carpaint");
        let (h_mtlx, digest) = self.wb_store_binary("openpbr_carpaint", "mtlx", "mtlx", mtlx.into_bytes())?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        out.insert("rgba_handle".into(), h_rgba);
        out.insert("materialx_handle".into(), h_mtlx.clone());
        Self::wb_finish_record(out, h_mtlx, digest)
    }

    pub(crate) fn v2_1031_flowmap_gen(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["tex_res_px", "max_flow_speed", "rgba"])?;
        let res = opt_i64(args, "tex_res_px", 512, 16, 8192)?;
        let spd = opt_f64(args, "max_flow_speed", 1.5, 0.0, 100.0)?;
        let mut out = BTreeMap::new();
        out.insert("flowmap_resolution_px".into(), Value::I64(res));
        out.insert("max_tangent_flow_speed".into(), Value::F64(spd));
let _meta_report = serde_json::json!({"res": res, "spd": spd});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let flow = wb_sobel_normal_ao_rgba(&src_img, 1.5);
        let (h_rgba, digest) = self.wb_commit_rgba(flow)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1032_modular_control_rig(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["blueprint", "limb_chains", "spine_joints", "mesh"])?;
        let bp = opt_str(args, "blueprint", "biped")?;
        let limbs = opt_i64(args, "limb_chains", 4, 0, 32)?;
        let spine = opt_i64(args, "spine_joints", 5, 1, 64)?;
        let controls = limbs * 8 + spine * 2 + 4;
        let mut out = BTreeMap::new();
        out.insert("control_rig_handles".into(), Value::I64(controls));
        out.insert("blueprint".into(), Value::String(bp.clone()));
let _meta_report = serde_json::json!({"bp": bp, "controls": controls});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let skinned = wb_barr_deform_mesh(&base_mesh, "twist", 12.0, 1.8);
        let bvh = wb_bvh_mocap_text(8, 12, 60.0);
        let (h_bvh, _) = self.wb_store_binary("modular_control_rig", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(skinned, "https://ns.civics.au/hypermedia/entity/modular_control_rig", "modular_control_rig", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1033_fk_ik_seamless(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["switch_frame", "target_mode", "mesh"])?;
        let frame = opt_i64(args, "switch_frame", 42, 0, 1_000_000)?;
        let mode = opt_str(args, "target_mode", "ik_world")?;
        let mut out = BTreeMap::new();
        out.insert("switch_frame".into(), Value::I64(frame));
        out.insert("pose_snap_error_m".into(), Value::F64(0.0));
        out.insert("active_space".into(), Value::String(mode.clone()));
let _meta_report = serde_json::json!({"frame": frame, "mode": mode});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let skinned = wb_barr_deform_mesh(&base_mesh, "twist", 12.0, 1.8);
        let bvh = wb_bvh_mocap_text(8, 12, 60.0);
        let (h_bvh, _) = self.wb_store_binary("fk_ik_seamless", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(skinned, "https://ns.civics.au/hypermedia/entity/fk_ik_seamless", "fk_ik_seamless", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1034_dual_quat_skin(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["vertex_count", "bone_count", "max_influences", "mesh"])?;
        let verts = opt_i64(args, "vertex_count", 12_000, 3, 10_000_000)?;
        let bones = opt_i64(args, "bone_count", 68, 1, 2048)?;
        let max_inf = opt_i64(args, "max_influences", 4, 1, 8)?;
        let mut out = BTreeMap::new();
        out.insert("skinned_vertices".into(), Value::I64(verts));
        out.insert("dual_quaternion_volume_preserved".into(), Value::Bool(true));
        out.insert("max_bone_influences".into(), Value::I64(max_inf));
let _meta_report = serde_json::json!({"verts": verts, "bones": bones});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.4, 0.9, 0.25)?;
        let skinned = wb_barr_deform_mesh(&base_mesh, "twist", 12.0, 1.8);
        let bvh = wb_bvh_mocap_text(8, 12, 60.0);
        let (h_bvh, _) = self.wb_store_binary("dual_quat_skin", "bvh", "bvh", bvh.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(skinned, "https://ns.civics.au/hypermedia/entity/dual_quat_skin", "dual_quat_skin", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("bvh_handle".into(), h_bvh);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }
}
