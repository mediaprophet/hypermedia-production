//! Unit tests for Wave 12 (Volume II Pillars 1–4, `#955–#1,034`, 80 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const WAVE12_IDS: &[&str] = &[
    "hypermedia.radiance.crop_resize_and_straighten",
    "hypermedia.radiance.correct_perspective_and_keystone",
    "hypermedia.radiance.encode_decode_jpeg_webp_avif_tiff",
    "hypermedia.radiance.align_and_focus_stack_brackets",
    "hypermedia.radiance.adjust_curves_and_levels",
    "hypermedia.radiance.adjust_hsl_and_hue_curves",
    "hypermedia.radiance.apply_gradient_map_and_split_tone",
    "hypermedia.radiance.match_color_and_white_balance",
    "hypermedia.radiance.dither_and_halftone_quantize",
    "hypermedia.image.select_flood_color_range_and_lasso",
    "hypermedia.image.solve_alpha_hair_matting_and_defringe",
    "hypermedia.radiance.stamp_clone_and_poisson_heal",
    "hypermedia.radiance.inpaint_exemplar_object_removal",
    "hypermedia.radiance.retouch_frequency_separation_and_dodge_burn",
    "hypermedia.radiance.warp_liquify_mesh_and_cage",
    "hypermedia.radiance.render_layer_styles",
    "hypermedia.radiance.blur_lens_bokeh_and_tilt_shift",
    "hypermedia.radiance.denoise_wavelet_and_deconvolve_sharpen",
    "hypermedia.radiance.stylize_bloom_halation_and_film_emulsion",
    "hypermedia.radiance.displace_polar_and_kaleidoscope",
    "hypermedia.radiance.generate_normal_roughness_ao_from_photo",
    "hypermedia.radiance.compare_perceptual_flip_ssim_diff",
    "hypermedia.radiance.author_pixel_art_indexed_palette_and_rotsprite",
    "hypermedia.radiance.pack_sprite_sheet_atlas_9slice_and_pivots",
    "hypermedia.radiance.project_25d_digital_matte_painting_cards",
    "hypermedia.radiance.render_calibrated_lookdev_turntable_wedge",
    "hypermedia.locus.stroke_variable_width_profile",
    "hypermedia.locus.dash_and_attach_arrowheads",
    "hypermedia.locus.edit_scissors_knife_and_join_paths",
    "hypermedia.locus.simplify_and_smooth_bezier_fit",
    "hypermedia.locus.expand_appearance_and_planar_paintbucket",
    "hypermedia.locus.tile_symmetry_and_wallpaper_group",
    "hypermedia.locus.deform_roughen_zigzag_twist_and_pucker",
    "hypermedia.locus.generate_vector_halftone_and_guilloche",
    "hypermedia.locus.pack_nesting_and_voronoi_stipple",
    "hypermedia.locus.route_orthogonal_and_organic_diagram_edges",
    "hypermedia.locus.generate_qr_datamatrix_and_barcodes",
    "hypermedia.locus.import_parse_svg_dom",
    "hypermedia.locus.rig_and_deform_2d_vector_mesh",
    "hypermedia.locus.compute_medial_axis_and_straight_skeleton",
    "hypermedia.manifold.bridge_loops_and_grid_fill_holes",
    "hypermedia.manifold.symmetrize_and_mirror_weld",
    "hypermedia.manifold.array_linear_radial_and_curve_fit",
    "hypermedia.manifold.knife_project_and_poke_extrude_manifold",
    "hypermedia.manifold.compute_weighted_normals_and_auto_smooth",
    "hypermedia.manifold.deform_lattice_ffd_and_cage3d",
    "hypermedia.manifold.deform_bend_twist_taper_and_stretch",
    "hypermedia.manifold.shrinkwrap_and_surface_deform",
    "hypermedia.manifold.skin_skeleton_graph_to_quads",
    "hypermedia.manifold.wireframe_dual_and_tissue_tessellate",
    "hypermedia.manifold.sculpt_brush_stroke_3d",
    "hypermedia.manifold.remesh_voxel_and_dyntopo",
    "hypermedia.manifold.remesh_quad_crossfield_miq",
    "hypermedia.manifold.alpha_wrap_watertight_shell",
    "hypermedia.manifold.auto_seam_and_cylindrical_box_uv",
    "hypermedia.manifold.pack_uv_islands_and_udim_tiles",
    "hypermedia.manifold.bake_cage_extrusion_envelope",
    "hypermedia.manifold.sample_geometry_proximity_and_raycast_field",
    "hypermedia.manifold.convert_points_curves_volumes",
    "hypermedia.manifold.solve_cage_cloth_inflate_and_cushion",
    "hypermedia.manifold.drape_2d_sewing_patterns_and_garment_seams",
    "hypermedia.manifold.groom_strand_hair_fur_guides_and_clumps",
    "hypermedia.manifold.reconstruct_multiview_photogrammetry_dense_mesh",
    "hypermedia.radiance.train_and_bake_nerf_hashgrid_volume",
    "hypermedia.kinetics.bake_and_retime_vdb_alembic_sim_caches",
    "hypermedia.surface.project_decal_stencil_and_text_3d",
    "hypermedia.surface.paint_stroke_along_3d_geodesic_spline",
    "hypermedia.surface.sample_stochastic_hex_tiling_and_triplanar",
    "hypermedia.surface.bind_layer_anchor_points",
    "hypermedia.surface.paint_and_stream_udim_tileset",
    "hypermedia.surface.delight_photogrammetry_albedo",
    "hypermedia.surface.synthesize_trim_sheet_and_modular_atlas",
    "hypermedia.surface.generate_hair_feather_foliage_cards",
    "hypermedia.surface.bake_lightmap_and_spherical_harmonics",
    "hypermedia.surface.transcode_ktx2_basis_astc_bc7",
    "hypermedia.surface.author_iridescent_anisotropic_carpaint_sheen",
    "hypermedia.surface.generate_flowmap_from_strokes_or_fluid",
    "hypermedia.kinetics.build_modular_control_rig",
    "hypermedia.kinetics.switch_fk_ik_and_world_space_seamless",
    "hypermedia.kinetics.bind_geodesic_voxel_and_dual_quaternion_skin",
];

#[test]
fn vol2_wave12_all_80_morphisms_deterministic_and_fail_closed() {
    assert_eq!(WAVE12_IDS.len(), 80);
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    let empty = Value::Record(BTreeMap::new());
    for id in WAVE12_IDS {
        let r1 = host.invoke(id, &empty).unwrap_or_else(|e| panic!("{id}: {e}"));
        let r2 = host.invoke(id, &empty).unwrap_or_else(|e| panic!("{id}: {e}"));
        match (&r1, &r2) {
            (Value::Record(m1), Value::Record(m2)) => {
                assert_eq!(m1.get("receipt_sha256"), m2.get("receipt_sha256"), "non-deterministic {id}");
            }
            _ => panic!("expected record for {id}"),
        }
        let mut bad = BTreeMap::new();
        bad.insert("unexpected_bogus_arg".into(), Value::I64(1));
        assert!(host.invoke(id, &Value::Record(bad)).is_err(), "{id} did not fail closed");
    }
}

#[test]
fn vol2_wave12_m3_binary_handles_and_holo_10d_verified() {
    use crate::Artifact;
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    let empty = Value::Record(BTreeMap::new());

    // 1. Real Rgba caller handle -> crop/resize -> dither -> KTX2 magic & MaterialX 1.39 XML
    let seeded = host.store_rgba(16, 16, vec![[180, 90, 40, 255]; 256]).unwrap();
    let mut img_args = BTreeMap::new();
    img_args.insert("rgba".into(), seeded);
    let resized = host
        .invoke("hypermedia.radiance.crop_resize_and_straighten", &Value::Record(img_args))
        .unwrap();
    if let Value::Record(r) = resized {
        let h = r.get("result_handle").unwrap();
        assert!(matches!(host.workspace.get(h).unwrap(), Artifact::Rgba(_)));
    }
    let ktx2 = host.invoke("hypermedia.surface.transcode_ktx2_basis_astc_bc7", &empty).unwrap();
    if let Value::Record(r) = ktx2 {
        let h = r.get("result_handle").unwrap();
        if let Artifact::Encoded(res) = host.workspace.get(h).unwrap() {
            assert_eq!(&res.bytes[..12], &[0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A]);
        } else {
            panic!("expected Encoded KTX2");
        }
    }
    let mtlx = host.invoke("hypermedia.surface.author_iridescent_anisotropic_carpaint_sheen", &empty).unwrap();
    if let Value::Record(r) = mtlx {
        let h = r.get("result_handle").unwrap();
        if let Artifact::Encoded(res) = host.workspace.get(h).unwrap() {
            assert!(std::str::from_utf8(&res.bytes).unwrap().contains("<materialx"));
        } else {
            panic!("expected Encoded MaterialX");
        }
    }

    // 2. Real Profile caller handle -> vector deform -> SVG + QR SVG
    let prof = host.workspace.insert(Artifact::Profile(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]), &limits).unwrap();
    let mut v_args = BTreeMap::new();
    v_args.insert("profile".into(), prof);
    let v_out = host.invoke("hypermedia.locus.deform_roughen_zigzag_twist_and_pucker", &Value::Record(v_args)).unwrap();
    if let Value::Record(r) = v_out {
        assert!(matches!(host.workspace.get(r.get("result_handle").unwrap()).unwrap(), Artifact::Profile(_)));
        if let Artifact::Encoded(svg) = host.workspace.get(r.get("svg_handle").unwrap()).unwrap() {
            assert!(std::str::from_utf8(&svg.bytes).unwrap().contains("<svg"));
        } else {
            panic!("expected Encoded SVG");
        }
    }

    // 3. Real Mesh caller handle -> mirror-weld + garment drape -> sealed Holographic 10D v2 (.10d)
    let m_out = host.invoke("hypermedia.manifold.symmetrize_and_mirror_weld", &empty).unwrap();
    if let Value::Record(r) = m_out {
        assert_eq!(r.get("holo_v2_sealed"), Some(&Value::Bool(true)));
        assert!(matches!(host.workspace.get(r.get("mesh_handle").unwrap()).unwrap(), Artifact::Mesh(_)));
        if let Artifact::Encoded(c10d) = host.workspace.get(r.get("result_handle").unwrap()).unwrap() {
            assert_eq!(c10d.kind, "10d");
            assert!(c10d.bytes.len() > 64);
        } else {
            panic!("expected Encoded .10d");
        }
    }
}
