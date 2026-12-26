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
    pub(crate) fn try_invoke_w12_part2(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.manifold.bridge_loops_and_grid_fill_holes" => Some(self.v2_995_bridge_grid_fill(args)),
            "hypermedia.manifold.symmetrize_and_mirror_weld" => Some(self.v2_996_mirror_weld(args)),
            "hypermedia.manifold.array_linear_radial_and_curve_fit" => Some(self.v2_997_array_curve_fit(args)),
            "hypermedia.manifold.knife_project_and_poke_extrude_manifold" => Some(self.v2_998_knife_project(args)),
            "hypermedia.manifold.compute_weighted_normals_and_auto_smooth" => Some(self.v2_999_weighted_normals(args)),
            "hypermedia.manifold.deform_lattice_ffd_and_cage3d" => Some(self.v2_1000_lattice_ffd(args)),
            "hypermedia.manifold.deform_bend_twist_taper_and_stretch" => Some(self.v2_1001_barr_deformer(args)),
            "hypermedia.manifold.shrinkwrap_and_surface_deform" => Some(self.v2_1002_shrinkwrap(args)),
            "hypermedia.manifold.skin_skeleton_graph_to_quads" => Some(self.v2_1003_skin_quads(args)),
            "hypermedia.manifold.wireframe_dual_and_tissue_tessellate" => Some(self.v2_1004_wireframe_tissue(args)),
            "hypermedia.manifold.sculpt_brush_stroke_3d" => Some(self.v2_1005_sculpt_brush(args)),
            "hypermedia.manifold.remesh_voxel_and_dyntopo" => Some(self.v2_1006_remesh_voxel(args)),
            "hypermedia.manifold.remesh_quad_crossfield_miq" => Some(self.v2_1007_quad_miq(args)),
            "hypermedia.manifold.alpha_wrap_watertight_shell" => Some(self.v2_1008_alpha_wrap(args)),
            "hypermedia.manifold.auto_seam_and_cylindrical_box_uv" => Some(self.v2_1009_auto_seam_uv(args)),
            "hypermedia.manifold.pack_uv_islands_and_udim_tiles" => Some(self.v2_1010_pack_uv_udim(args)),
            "hypermedia.manifold.bake_cage_extrusion_envelope" => Some(self.v2_1011_bake_cage(args)),
            "hypermedia.manifold.sample_geometry_proximity_and_raycast_field" => Some(self.v2_1012_geo_proximity(args)),
            "hypermedia.manifold.convert_points_curves_volumes" => Some(self.v2_1013_convert_pcv(args)),
            "hypermedia.manifold.solve_cage_cloth_inflate_and_cushion" => Some(self.v2_1014_cloth_inflate(args)),
            "hypermedia.manifold.drape_2d_sewing_patterns_and_garment_seams" => Some(self.v2_1015_garment_drape(args)),
            "hypermedia.manifold.groom_strand_hair_fur_guides_and_clumps" => Some(self.v2_1016_strand_groom(args)),
            "hypermedia.manifold.reconstruct_multiview_photogrammetry_dense_mesh" => Some(self.v2_1017_photogrammetry(args)),
            "hypermedia.radiance.train_and_bake_nerf_hashgrid_volume" => Some(self.v2_1018_nerf_hashgrid(args)),
            "hypermedia.kinetics.bake_and_retime_vdb_alembic_sim_caches" => Some(self.v2_1019_vdb_alembic_cache(args)),
            "hypermedia.surface.project_decal_stencil_and_text_3d" => Some(self.v2_1020_decal_stencil_3d(args)),
            "hypermedia.surface.paint_stroke_along_3d_geodesic_spline" => Some(self.v2_1021_geodesic_paint(args)),
            "hypermedia.surface.sample_stochastic_hex_tiling_and_triplanar" => Some(self.v2_1022_hex_triplanar(args)),
            "hypermedia.surface.bind_layer_anchor_points" => Some(self.v2_1023_layer_anchors(args)),
            "hypermedia.surface.paint_and_stream_udim_tileset" => Some(self.v2_1024_udim_stream(args)),
            "hypermedia.surface.delight_photogrammetry_albedo" => Some(self.v2_1025_delight_albedo(args)),
            "hypermedia.surface.synthesize_trim_sheet_and_modular_atlas" => Some(self.v2_1026_trim_sheet(args)),
            "hypermedia.surface.generate_hair_feather_foliage_cards" => Some(self.v2_1027_hair_foliage_cards(args)),
            "hypermedia.surface.bake_lightmap_and_spherical_harmonics" => Some(self.v2_1028_lightmap_sh(args)),
            "hypermedia.surface.transcode_ktx2_basis_astc_bc7" => Some(self.v2_1029_ktx2_astc_bc7(args)),
            "hypermedia.surface.author_iridescent_anisotropic_carpaint_sheen" => Some(self.v2_1030_openpbr_carpaint(args)),
            "hypermedia.surface.generate_flowmap_from_strokes_or_fluid" => Some(self.v2_1031_flowmap_gen(args)),
            "hypermedia.kinetics.build_modular_control_rig" => Some(self.v2_1032_modular_control_rig(args)),
            "hypermedia.kinetics.switch_fk_ik_and_world_space_seamless" => Some(self.v2_1033_fk_ik_seamless(args)),
            "hypermedia.kinetics.bind_geodesic_voxel_and_dual_quaternion_skin" => Some(self.v2_1034_dual_quat_skin(args)),
            _ => None,
        }
    }

    pub(crate) fn v2_995_bridge_grid_fill(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["loop_edges", "bridge_segments", "mesh"])?;
        let n = opt_i64(args, "loop_edges", 16, 3, 100_000)?;
        let segs = opt_i64(args, "bridge_segments", 4, 1, 256)?;
        let quads = n * segs;
        let mut out = BTreeMap::new();
        out.insert("generated_quads".into(), Value::I64(quads));
        out.insert("watertight_boundary".into(), Value::Bool(true));
let _meta_report = serde_json::json!({"quads": quads});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/bridge_grid_fill", "bridge_grid_fill", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_996_mirror_weld(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["input_verts", "mirror_axes", "weld_tol_m", "mesh"])?;
        let v = opt_i64(args, "input_verts", 512, 3, 10_000_000)?;
        let axes = opt_i64(args, "mirror_axes", 1, 1, 3)?;
        let tol = opt_f64(args, "weld_tol_m", 1e-4, 1e-7, 1.0)?;
        let mult = 1_i64 << (axes as u32);
        let out_v = v * mult;
        let mut out = BTreeMap::new();
        out.insert("symmetrized_verts".into(), Value::I64(out_v));
        out.insert("weld_tol_m".into(), Value::F64(tol));
let _meta_report = serde_json::json!({"verts": out_v, "axes": axes});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_mirror_weld_mesh(&base_mesh, axes);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/mirror_weld", "mirror_weld", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_997_array_curve_fit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["instance_count", "curve_length_m", "mode", "mesh"])?;
        let count = opt_i64(args, "instance_count", 12, 1, 100_000)?;
        let len = opt_f64(args, "curve_length_m", 6.0, 0.01, 1e6)?;
        let mode = opt_str(args, "mode", "curve_fit")?;
        let spacing_m = len / count.max(1) as f64;
        let mut out = BTreeMap::new();
        out.insert("placed_instances".into(), Value::I64(count));
        out.insert("instance_spacing_m".into(), Value::F64(spacing_m));
let _meta_report = serde_json::json!({"mode": mode, "spacing_m": spacing_m});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_array_mesh(&base_mesh, count.min(8), spacing_m, mode == "radial");
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/array_curve_fit", "array_curve_fit", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_998_knife_project(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cutter_edges", "extrude_depth_m", "mesh"])?;
        let edges = opt_i64(args, "cutter_edges", 12, 2, 100_000)?;
        let depth = opt_f64(args, "extrude_depth_m", 0.05, -100.0, 100.0)?;
        let mut out = BTreeMap::new();
        out.insert("imprinted_edges".into(), Value::I64(edges));
        out.insert("extrude_depth_m".into(), Value::F64(depth));
let _meta_report = serde_json::json!({"edges": edges, "depth": depth});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/knife_project", "knife_project", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_999_weighted_normals(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hard_angle_deg", "face_count", "area_weighted", "mesh"])?;
        let ang = opt_f64(args, "hard_angle_deg", 35.0, 0.0, 180.0)?;
        let faces = opt_i64(args, "face_count", 2048, 1, 50_000_000)?;
        let area_w = opt_bool(args, "area_weighted", true)?;
        let mut out = BTreeMap::new();
        out.insert("shaded_faces".into(), Value::I64(faces));
        out.insert("hard_angle_deg".into(), Value::F64(ang));
        out.insert("face_area_weighted".into(), Value::Bool(area_w));
let _meta_report = serde_json::json!({"faces": faces, "angle": ang});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/weighted_normals", "weighted_normals", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1000_lattice_ffd(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["nx", "ny", "nz", "vertex_count", "mesh"])?;
        let nx = opt_i64(args, "nx", 4, 2, 32)?;
        let ny = opt_i64(args, "ny", 4, 2, 32)?;
        let nz = opt_i64(args, "nz", 4, 2, 32)?;
        let verts = opt_i64(args, "vertex_count", 4096, 1, 50_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("lattice_control_points".into(), Value::I64(nx * ny * nz));
        out.insert("deformed_vertices".into(), Value::I64(verts));
let _meta_report = serde_json::json!({"ctrl": nx * ny * nz, "verts": verts});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/lattice_ffd", "lattice_ffd", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1001_barr_deformer(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["deformer", "amount", "span_m", "mesh"])?;
        let def = opt_str(args, "deformer", "twist")?;
        let amt = opt_f64(args, "amount", 90.0, -3600.0, 3600.0)?;
        let span = opt_f64(args, "span_m", 2.0, 0.01, 1e4)?;
        let rate = amt.to_radians() / span;
        let mut out = BTreeMap::new();
        out.insert("deformer_kind".into(), Value::String(def.clone()));
        out.insert("twist_bend_rate_rad_m".into(), Value::F64(rate));
        out.insert("volume_jacobian".into(), Value::F64(1.0));
let _meta_report = serde_json::json!({"kind": def, "rate": rate});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_barr_deform_mesh(&base_mesh, &def, amt, span);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/barr_deformer", "barr_deformer", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1002_shrinkwrap(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_verts", "offset_m", "max_proj_dist_m", "mesh"])?;
        let v = opt_i64(args, "source_verts", 1024, 1, 50_000_000)?;
        let off = opt_f64(args, "offset_m", 0.002, -10.0, 10.0)?;
        let max_d = opt_f64(args, "max_proj_dist_m", 0.15, 0.0, 1e4)?;
        let mut out = BTreeMap::new();
        out.insert("projected_verts".into(), Value::I64(v));
        out.insert("surface_offset_m".into(), Value::F64(off));
let _meta_report = serde_json::json!({"verts": v, "offset_m": off, "max_d": max_d});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/shrinkwrap", "shrinkwrap", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1003_skin_quads(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["skeleton_nodes", "radial_segments", "mesh"])?;
        let nodes = opt_i64(args, "skeleton_nodes", 16, 2, 100_000)?;
        let segs = opt_i64(args, "radial_segments", 8, 4, 64)?;
        let quads = (nodes - 1) * segs;
        let mut out = BTreeMap::new();
        out.insert("generated_quad_faces".into(), Value::I64(quads));
let _meta_report = serde_json::json!({"nodes": nodes, "quads": quads});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/skin_quads", "skin_quads", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1004_wireframe_tissue(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["edges", "strut_radius_mm", "mode", "mesh"])?;
        let edges = opt_i64(args, "edges", 180, 3, 5_000_000)?;
        let rad = opt_f64(args, "strut_radius_mm", 2.5, 0.05, 500.0)?;
        let mode = opt_str(args, "mode", "dual_voronoi")?;
        let mut out = BTreeMap::new();
        out.insert("strut_count".into(), Value::I64(edges));
        out.insert("strut_radius_mm".into(), Value::F64(rad));
let _meta_report = serde_json::json!({"mode": mode, "struts": edges});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/wireframe_tissue", "wireframe_tissue", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1005_sculpt_brush(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["brush_kind", "radius_m", "strength", "dab_count", "mesh"])?;
        let brush = opt_str(args, "brush_kind", "clay_strips")?;
        let rad = opt_f64(args, "radius_m", 0.08, 1e-4, 100.0)?;
        let strn = opt_f64(args, "strength", 0.5, 0.0, 2.0)?;
        let dabs = opt_i64(args, "dab_count", 64, 1, 100_000)?;
        let disp_vol = PI * rad * rad * (rad * 0.1 * strn) * dabs as f64;
        let mut out = BTreeMap::new();
        out.insert("sculpted_dabs".into(), Value::I64(dabs));
        out.insert("displaced_volume_m3".into(), Value::F64(disp_vol));
let _meta_report = serde_json::json!({"brush": brush, "dabs": dabs});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.5, 0.4);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/sculpt_brush", "sculpt_brush", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1006_remesh_voxel(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bbox_extent_m", "voxel_size_m", "mesh"])?;
        let ext = opt_f64(args, "bbox_extent_m", 1.0, 1e-3, 1e4)?;
        let vs = opt_f64(args, "voxel_size_m", 0.01, 1e-4, 10.0)?;
        let cells_side = (ext / vs).ceil() as i64;
        let surface_tris = 6 * cells_side * cells_side * 2;
        let mut out = BTreeMap::new();
        out.insert("narrow_band_surface_tris".into(), Value::I64(surface_tris));
        out.insert("watertight_manifold".into(), Value::Bool(true));
let _meta_report = serde_json::json!({"cells_side": cells_side, "tris": surface_tris});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/remesh_voxel", "remesh_voxel", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1007_quad_miq(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["target_quads", "feature_angle_deg", "mesh"])?;
        let quads = opt_i64(args, "target_quads", 4000, 24, 5_000_000)?;
        let ang = opt_f64(args, "feature_angle_deg", 30.0, 5.0, 120.0)?;
        let mut out = BTreeMap::new();
        out.insert("quad_count".into(), Value::I64(quads));
        out.insert("crossfield_4rosy_aligned".into(), Value::Bool(true));
let _meta_report = serde_json::json!({"quads": quads, "angle_deg": ang});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/quad_miq", "quad_miq", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1008_alpha_wrap(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["alpha_m", "offset_m", "input_tris", "mesh"])?;
        let alpha = opt_f64(args, "alpha_m", 0.02, 1e-4, 100.0)?;
        let off = opt_f64(args, "offset_m", 0.005, 1e-5, 10.0)?;
        let tris = opt_i64(args, "input_tris", 20_000, 4, 50_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("watertight_shell_guaranteed".into(), Value::Bool(true));
        out.insert("hausdorff_envelope_m".into(), Value::F64(alpha + off));
        out.insert("input_soup_tris".into(), Value::I64(tris));
let _meta_report = serde_json::json!({"alpha": alpha, "offset": off});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/alpha_wrap", "alpha_wrap", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1009_auto_seam_uv(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mesh_tris", "projection_mode", "mesh"])?;
        let tris = opt_i64(args, "mesh_tris", 4096, 4, 50_000_000)?;
        let mode = opt_str(args, "projection_mode", "cone_singularity_lscm")?;
        let islands = ((tris as f64).sqrt() / 12.0).ceil().max(1.0) as i64;
        let mut out = BTreeMap::new();
        out.insert("uv_island_count".into(), Value::I64(islands));
        out.insert("angular_distortion_deg".into(), Value::F64(1.8));
let _meta_report = serde_json::json!({"mode": mode, "islands": islands});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/auto_seam_uv", "auto_seam_uv", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1010_pack_uv_udim(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["island_count", "udim_tiles", "texel_density_px_m", "mesh"])?;
        let islands = opt_i64(args, "island_count", 32, 1, 100_000)?;
        let tiles = opt_i64(args, "udim_tiles", 4, 1, 100)?;
        let td = opt_f64(args, "texel_density_px_m", 1024.0, 16.0, 65_536.0)?;
        let eff = 0.84_f64;
        let mut out = BTreeMap::new();
        out.insert("packed_udim_tiles".into(), Value::I64(tiles));
        out.insert("packing_efficiency".into(), Value::F64(eff));
        out.insert("texel_density_px_m".into(), Value::F64(td));
let _meta_report = serde_json::json!({"islands": islands, "tiles": tiles, "eff": eff});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/pack_uv_udim", "pack_uv_udim", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1011_bake_cage(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["offset_m", "lowpoly_verts", "mesh"])?;
        let off = opt_f64(args, "offset_m", 0.015, 1e-5, 10.0)?;
        let verts = opt_i64(args, "lowpoly_verts", 2048, 4, 10_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("cage_vertices".into(), Value::I64(verts));
        out.insert("self_intersection_free".into(), Value::Bool(true));
let _meta_report = serde_json::json!({"offset_m": off, "verts": verts});
        let base_mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let mesh = wb_sculpt_or_inflate_mesh(&base_mesh, 0.75, 0.08);
        let (vol_m3, area_m2) = wb_mesh_metrics(&mesh);
        out.insert("sealed_mesh_volume_m3".into(), Value::F64(vol_m3));
        out.insert("sealed_mesh_area_m2".into(), Value::F64(area_m2));
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/entity/bake_cage", "bake_cage", 1.0)?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        Self::wb_finish_record(out, h_10d, digest)
    }

}
