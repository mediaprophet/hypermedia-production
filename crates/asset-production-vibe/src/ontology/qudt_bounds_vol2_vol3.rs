//! WP-50 Static QUDT v3.5.3 Parameter Bounds Sidecar for Volumes II, III (Pillars 15–18) & IV (Plenum).
//!
//! Every unit IRI resolves via `vibescript_abi::qudt_units::normalize_qudt_unit`.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::ParamQudtBoundsSpec;

const BOUNDS_HYPERMEDIA_RADIANCE_CROP_RESIZE_AND_STRAIGHTEN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("height_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("angle_deg", "http://qudt.org/vocab/unit/UNITLESS", -360.0_f64, 360.0_f64),
    ParamQudtBoundsSpec::bounded_f64("scale", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 16.0_f64),
    ParamQudtBoundsSpec::unit_only("kernel", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_RADIANCE_CORRECT_PERSPECTIVE_AND_KEYSTONE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pitch_deg", "http://qudt.org/vocab/unit/UNITLESS", -60.0_f64, 60.0_f64),
    ParamQudtBoundsSpec::bounded_f64("yaw_deg", "http://qudt.org/vocab/unit/UNITLESS", -60.0_f64, 60.0_f64),
    ParamQudtBoundsSpec::bounded_f64("focal_mm", "http://qudt.org/vocab/unit/MilliM", 4.0_f64, 1200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sensor_w_mm", "http://qudt.org/vocab/unit/MilliM", 2.0_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ENCODE_DECODE_JPEG_WEBP_AVIF_TIFF: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("height_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::unit_only("format", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("quality", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ALIGN_AND_FOCUS_STACK_BRACKETS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bracket_frames", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("alignment_rms_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("laplacian_radius", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ADJUST_CURVES_AND_LEVELS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("input_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("black_point", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.9_f64),
    ParamQudtBoundsSpec::bounded_f64("white_point", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gamma", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ADJUST_HSL_AND_HUE_CURVES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hue_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 360.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hue_shift_deg", "http://qudt.org/vocab/unit/SEC", -180.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sat_scale", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 3.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lum_shift", "http://qudt.org/vocab/unit/SEC", -1.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_APPLY_GRADIENT_MAP_AND_SPLIT_TONE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shadow_hue_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 360.0_f64),
    ParamQudtBoundsSpec::bounded_f64("highlight_hue_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 360.0_f64),
    ParamQudtBoundsSpec::bounded_f64("balance", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_MATCH_COLOR_AND_WHITE_BALANCE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("src_cct_k", "http://qudt.org/vocab/unit/UNITLESS", 1800.0_f64, 25000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_cct_k", "http://qudt.org/vocab/unit/UNITLESS", 1800.0_f64, 25000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_shift_lab", "http://qudt.org/vocab/unit/SEC", -100.0_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DITHER_AND_HALFTONE_QUANTIZE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("palette_colors", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("screen_lpi", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 600.0_f64),
    ParamQudtBoundsSpec::unit_only("method", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_IMAGE_SELECT_FLOOD_COLOR_RANGE_AND_LASSO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delta_e_tolerance", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("feather_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("selected_pixels", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_IMAGE_SOLVE_ALPHA_HAIR_MATTING_AND_DEFRINGE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fg_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bg_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("obs_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("defringe_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_STAMP_CLONE_AND_POISSON_HEAL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("patch_pixels", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("seam_grad_rms", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 2000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_INPAINT_EXEMPLAR_OBJECT_REMOVAL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hole_pixels", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("patch_size_px", "http://qudt.org/vocab/unit/SEC", 3.0_f64, 65.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pyramid_levels", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 12.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RETOUCH_FREQUENCY_SEPARATION_AND_DODGE_BURN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("split_radius_px", "http://qudt.org/vocab/unit/UNITLESS", 0.5_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dodge_ev", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4.0_f64),
    ParamQudtBoundsSpec::bounded_f64("burn_ev", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_WARP_LIQUIFY_MESH_AND_CAGE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_cols", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("grid_rows", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_disp_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4096.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RENDER_LAYER_STYLES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("shadow_blur_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bevel_depth_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stroke_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 128.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_BLUR_LENS_BOKEH_AND_TILT_SHIFT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("aperture_fstop", "http://qudt.org/vocab/unit/UNITLESS", 0.7_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("focal_mm", "http://qudt.org/vocab/unit/MilliM", 8.0_f64, 1200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("coc_max_px", "http://qudt.org/vocab/unit/M", 0.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("iris_blades", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 24.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DENOISE_WAVELET_AND_DECONVOLVE_SHARPEN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("noise_sigma", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rl_iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("psf_sigma_px", "http://qudt.org/vocab/unit/SEC", 0.2_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_STYLIZE_BLOOM_HALATION_AND_FILM_EMULSION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("threshold_nits", "http://qudt.org/vocab/unit/CD-PER-M2", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("halation_radius_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("grain_iso", "http://qudt.org/vocab/unit/UNITLESS", 25.0_f64, 25600.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DISPLACE_POLAR_AND_KALEIDOSCOPE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("symmetry_folds", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("radius_px", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 16384.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_NORMAL_ROUGHNESS_AO_FROM_PHOTO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("height_scale", "http://qudt.org/vocab/unit/SEC", 0.001_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ao_radius_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::unit_only("tileable", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_RADIANCE_COMPARE_PERCEPTUAL_FLIP_SSIM_DIFF: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mse", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_a", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_b", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("var_a", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("var_b", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cov_ab", "http://qudt.org/vocab/unit/UNITLESS", -1.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_AUTHOR_PIXEL_ART_INDEXED_PALETTE_AND_ROTSPRITE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sprite_w", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sprite_h", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("palette_size", "http://qudt.org/vocab/unit/SEC", 2.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rot_deg", "http://qudt.org/vocab/unit/UNITLESS", -360.0_f64, 360.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_PACK_SPRITE_SHEET_ATLAS_9SLICE_AND_PIVOTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sprite_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sprite_size_px", "http://qudt.org/vocab/unit/SEC", 4.0_f64, 2048.0_f64),
    ParamQudtBoundsSpec::bounded_f64("padding_px", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_25D_DIGITAL_MATTE_PAINTING_CARDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("depth_planes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("near_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("far_m", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RENDER_CALIBRATED_LOOKDEV_TURNTABLE_WEDGE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frames", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 720.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hdri_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::unit_only("include_macbeth", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_LOCUS_STROKE_VARIABLE_WIDTH_PROFILE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("spine_len_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("min_width_mm", "http://qudt.org/vocab/unit/MilliM", 0.01_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_width_mm", "http://qudt.org/vocab/unit/MilliM", 0.01_f64, 500.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_DASH_AND_ATTACH_ARROWHEADS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("path_len_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dash_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gap_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_EDIT_SCISSORS_KNIFE_AND_JOIN_PATHS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("segments_in", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cut_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("weld_tol_mm", "http://qudt.org/vocab/unit/MilliM", 1e-05_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_SIMPLIFY_AND_SMOOTH_BEZIER_FIT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_points", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fit_error_px", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_EXPAND_APPEARANCE_AND_PLANAR_PAINTBUCKET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("edges_in", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("closed_faces_found", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_TILE_SYMMETRY_AND_WALLPAPER_GROUP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("wallpaper_group", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("tile_cols", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tile_rows", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_DEFORM_ROUGHEN_ZIGZAG_TWIST_AND_PUCKER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("modifier", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("amplitude_mm", "http://qudt.org/vocab/unit/MilliM", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("twist_deg", "http://qudt.org/vocab/unit/UNITLESS", -720.0_f64, 720.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_GENERATE_VECTOR_HALFTONE_AND_GUILLOCHE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("outer_r_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("inner_r_mm", "http://qudt.org/vocab/unit/MilliM", 0.5_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pen_d_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("samples", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_PACK_NESTING_AND_VORONOI_STIPPLE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("part_area_mm2", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sheet_area_mm2", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stipple_sites", "http://qudt.org/vocab/unit/SEC", 3.0_f64, 200000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_ROUTE_ORTHOGONAL_AND_ORGANIC_DIAGRAM_EDGES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("node_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("edge_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::unit_only("routing_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_LOCUS_GENERATE_QR_DATAMATRIX_AND_BARCODES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("payload_bytes", "http://qudt.org/vocab/unit/BYTE", 1.0_f64, 2953.0_f64),
    ParamQudtBoundsSpec::unit_only("ecc_level", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("symbology", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_LOCUS_IMPORT_PARSE_SVG_DOM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("svg_elements", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("defs_resolved", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_RIG_AND_DEFORM_2D_VECTOR_MESH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bone_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mesh_triangles", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ik_constraints", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_COMPUTE_MEDIAL_AXIS_AND_STRAIGHT_SKELETON: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("footprint_w_m", "http://qudt.org/vocab/unit/M", 0.5_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("footprint_l_m", "http://qudt.org/vocab/unit/M", 0.5_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("roof_pitch_deg", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 80.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_BRIDGE_LOOPS_AND_GRID_FILL_HOLES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("loop_edges", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bridge_segments", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SYMMETRIZE_AND_MIRROR_WELD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("input_verts", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mirror_axes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 3.0_f64),
    ParamQudtBoundsSpec::bounded_f64("weld_tol_m", "http://qudt.org/vocab/unit/M", 1e-07_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_ARRAY_LINEAR_RADIAL_AND_CURVE_FIT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("instance_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("curve_length_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("mode", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_KNIFE_PROJECT_AND_POKE_EXTRUDE_MANIFOLD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cutter_edges", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("extrude_depth_m", "http://qudt.org/vocab/unit/M", -100.0_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_COMPUTE_WEIGHTED_NORMALS_AND_AUTO_SMOOTH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hard_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("face_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 50000000.0_f64),
    ParamQudtBoundsSpec::unit_only("area_weighted", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_DEFORM_LATTICE_FFD_AND_CAGE3D: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("nx", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ny", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("nz", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vertex_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 50000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_DEFORM_BEND_TWIST_TAPER_AND_STRETCH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("deformer", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("amount", "http://qudt.org/vocab/unit/UNITLESS", -3600.0_f64, 3600.0_f64),
    ParamQudtBoundsSpec::bounded_f64("span_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SHRINKWRAP_AND_SURFACE_DEFORM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_verts", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 50000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("offset_m", "http://qudt.org/vocab/unit/M", -10.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_proj_dist_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SKIN_SKELETON_GRAPH_TO_QUADS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("skeleton_nodes", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("radial_segments", "http://qudt.org/vocab/unit/SEC", 4.0_f64, 64.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_WIREFRAME_DUAL_AND_TISSUE_TESSELLATE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("edges", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 5000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("strut_radius_mm", "http://qudt.org/vocab/unit/MilliM", 0.05_f64, 500.0_f64),
    ParamQudtBoundsSpec::unit_only("mode", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SCULPT_BRUSH_STROKE_3D: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("brush_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("radius_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("strength", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dab_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_VOXEL_AND_DYNTOPO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bbox_extent_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("voxel_size_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_QUAD_CROSSFIELD_MIQ: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_quads", "http://qudt.org/vocab/unit/UNITLESS", 24.0_f64, 5000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("feature_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 5.0_f64, 120.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_ALPHA_WRAP_WATERTIGHT_SHELL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("alpha_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("offset_m", "http://qudt.org/vocab/unit/M", 1e-05_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("input_tris", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 50000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_AUTO_SEAM_AND_CYLINDRICAL_BOX_UV: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mesh_tris", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 50000000.0_f64),
    ParamQudtBoundsSpec::unit_only("projection_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_PACK_UV_ISLANDS_AND_UDIM_TILES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("island_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("udim_tiles", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("texel_density_px_m", "http://qudt.org/vocab/unit/M", 16.0_f64, 65536.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_BAKE_CAGE_EXTRUSION_ENVELOPE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("offset_m", "http://qudt.org/vocab/unit/M", 1e-05_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lowpoly_verts", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SAMPLE_GEOMETRY_PROXIMITY_AND_RAYCAST_FIELD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("query_points", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_dist_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_CONVERT_POINTS_CURVES_VOLUMES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("source_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("target_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("element_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SOLVE_CAGE_CLOTH_INFLATE_AND_CUSHION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pressure_pa", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rest_volume_m3", "http://qudt.org/vocab/unit/M", 1e-06_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fabric_stiffness", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 100000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_DRAPE_2D_SEWING_PATTERNS_AND_GARMENT_SEAMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("panel_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("seam_stitches", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fabric_gsm", "http://qudt.org/vocab/unit/UNITLESS", 20.0_f64, 2000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_GROOM_STRAND_HAIR_FUR_GUIDES_AND_CLUMPS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("guide_curves", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("children_per_guide", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clump_factor", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_RECONSTRUCT_MULTIVIEW_PHOTOGRAMMETRY_DENSE_MESH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("input_views", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tie_points", "http://qudt.org/vocab/unit/UNITLESS", 100.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reproj_err_px", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 50.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_TRAIN_AND_BAKE_NERF_HASHGRID_VOLUME: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hash_levels", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("log2_table_size", "http://qudt.org/vocab/unit/SEC", 10.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("psnr_db", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 60.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_BAKE_AND_RETIME_VDB_ALEMBIC_SIM_CACHES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("retime_speed", "http://qudt.org/vocab/unit/SEC", 0.05_f64, 20.0_f64),
    ParamQudtBoundsSpec::unit_only("format", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_SURFACE_PROJECT_DECAL_STENCIL_AND_TEXT_3D: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("decal_w_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("decal_h_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("normal_angle_limit_deg", "http://qudt.org/vocab/unit/UNITLESS", 5.0_f64, 180.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_PAINT_STROKE_ALONG_3D_GEODESIC_SPLINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stroke_length_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stamp_spacing_m", "http://qudt.org/vocab/unit/M", 1e-05_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_SAMPLE_STOCHASTIC_HEX_TILING_AND_TRIPLANAR: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("blend_sharpness", "http://qudt.org/vocab/unit/SEC", 0.5_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hex_scale", "http://qudt.org/vocab/unit/SEC", 0.01_f64, 1000.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_BIND_LAYER_ANCHOR_POINTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("layer_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("anchor_bindings", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_PAINT_AND_STREAM_UDIM_TILESET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("udim_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tile_res_px", "http://qudt.org/vocab/unit/UNITLESS", 256.0_f64, 16384.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_DELIGHT_PHOTOGRAMMETRY_ALBEDO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_albedo_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ao_factor", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shadow_removal_strength", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_SYNTHESIZE_TRIM_SHEET_AND_MODULAR_ATLAS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("trim_bands", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("atlas_px", "http://qudt.org/vocab/unit/UNITLESS", 256.0_f64, 16384.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_GENERATE_HAIR_FEATHER_FOLIAGE_CARDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("card_clusters", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tris_per_card", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 128.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_BAKE_LIGHTMAP_AND_SPHERICAL_HARMONICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lightmap_res_px", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 8192.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sh_order", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 4.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bounces", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_TRANSCODE_KTX2_BASIS_ASTC_BC7: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("height_px", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::unit_only("profile", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_SURFACE_AUTHOR_IRIDESCENT_ANISOTROPIC_CARPAINT_SHEEN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("thin_film_nm", "http://qudt.org/vocab/unit/NanoM", 0.0_f64, 3000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("thin_film_ior", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 3.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clearcoat_ior", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 2.5_f64),
    ParamQudtBoundsSpec::bounded_f64("anisotropy", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_GENERATE_FLOWMAP_FROM_STROKES_OR_FLUID: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tex_res_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 8192.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_flow_speed", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_BUILD_MODULAR_CONTROL_RIG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("blueprint", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("limb_chains", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("spine_joints", "http://qudt.org/vocab/unit/N-M", 1.0_f64, 64.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SWITCH_FK_IK_AND_WORLD_SPACE_SEAMLESS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("switch_frame", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("target_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_KINETICS_BIND_GEODESIC_VOXEL_AND_DUAL_QUATERNION_SKIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("vertex_count", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bone_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 2048.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_influences", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 8.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_POSE_SPACE_CORRECTIVE_SCULPT_RBF: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pose_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", -180.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", -180.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rbf_sigma_deg", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 180.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_RIG_FACIAL_FACS_AND_VISEME_LIPSYNC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("facs_units", "http://qudt.org/vocab/unit/CD-PER-M2", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.05_f64, 3600.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", 12.0_f64, 240.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_CLEANUP_MOCAP_FOOT_SKATE_AND_EULER_FILTER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("foot_skate_mm", "http://qudt.org/vocab/unit/MilliM", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gimbal_flips_fixed", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_BALLISTIC_AUTO_PHYSICS_CASCADEUR: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("launch_vy_m_s", "http://qudt.org/vocab/unit/M", 0.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gravity_m_s2", "http://qudt.org/vocab/unit/M", 0.1_f64, 100.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_DRIVE_SECONDARY_JIGGLE_SPRING_BONES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stiffness_k", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mass_kg", "http://qudt.org/vocab/unit/UNITLESS", 0.0001_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("damping_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 5.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_BLEND_ACTIVE_RAGDOLL_AND_HIT_REACTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("impulse_n_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pd_gain_kp", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mass_kg", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 5000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_RETARGET_PROPORTION_AWARE_INTERACTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_height_m", "http://qudt.org/vocab/unit/M", 0.2_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_height_m", "http://qudt.org/vocab/unit/M", 0.2_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ik_contacts", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 64.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_AUTHOR_MOTION_MATCHING_DATABASE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pose_frames", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("feature_dims", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("query_vel_m_s", "http://qudt.org/vocab/unit/M", 0.0_f64, 30.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SIMULATE_CROWD_FLOCKING_AND_FORMATIONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("agent_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("neighbor_radius_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_speed_m_s", "http://qudt.org/vocab/unit/M", 0.1_f64, 50.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_DEFORM_SQUASH_STRETCH_AND_MOTION_SMEAR: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stretch_y", "http://qudt.org/vocab/unit/UNITLESS", 0.25_f64, 4.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_EXPORT_IMPORT_BVH_FBX_ANIM_CURVES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("joint_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 2048.0_f64),
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 240.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_FBX_SCENE_RIG_AND_TAKES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("take_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("blendshape_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fbx_version", "http://qudt.org/vocab/unit/UNITLESS", 6100.0_f64, 7700.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_STEP_PHYSICS_2D_AND_PLATFORMER_BODY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("jump_height_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gravity_m_s2", "http://qudt.org/vocab/unit/M", 1.0_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("coyote_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 500.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_AUTOTILE_WANG_BITMASK_AND_WFC_LEVEL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_w", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("grid_h", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tile_variants", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RENDER_2D_SDF_LIGHTS_AND_NORMAL_SPRITES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("light_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_ray_steps", "http://qudt.org/vocab/unit/SEC", 4.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 8192.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_STEP_KINEMATIC_CHARACTER_3D: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("slope_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 90.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_slope_deg", "http://qudt.org/vocab/unit/SEC", 5.0_f64, 80.0_f64),
    ParamQudtBoundsSpec::bounded_f64("step_height_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 2.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SIMULATE_WHEELED_RAYCAST_AND_PACEJKA_VEHICLE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("normal_load_n", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("slip_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pacejka_b", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 30.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pacejka_c", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 3.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pacejka_d", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 2.5_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_CINEMACHINE_CAMERA_RIG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_dist_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("damping_tau_s", "http://qudt.org/vocab/unit/SEC", 0.01_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0001_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_STEP_GPU_PARTICLE_VFX_AND_RIBBONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("spawn_rate_hz", "http://qudt.org/vocab/unit/HZ", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lifetime_s", "http://qudt.org/vocab/unit/SEC", 0.01_f64, 600.0_f64),
    ParamQudtBoundsSpec::bounded_f64("substeps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_CLUSTERED_PBR_DECALS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("decal_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("froxel_clusters", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_STEP_BREAKABLE_RBD_DESTRUCTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("voronoi_shards", "http://qudt.org/vocab/unit/SEC", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("impact_energy_j", "http://qudt.org/vocab/unit/N-M", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fracture_threshold_j", "http://qudt.org/vocab/unit/N-M", 1.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_BEHAVIOR_TREE_AND_HSM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("node_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tick_budget_us", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SENSE_AI_VISION_HEARING_AND_TACTICAL_EQS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("candidate_positions", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cover_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sightline_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_CARVE_DYNAMIC_NAVMESH_AND_OFFMESH_LINKS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dirty_tiles", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("offmesh_links", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("agent_radius_m", "http://qudt.org/vocab/unit/M", 0.05_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_BAKE_CASCADED_AND_VIRTUAL_SHADOW_MAPS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cascades", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("near_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("far_m", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lambda_split", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_EVALUATE_SSR_GTAO_AND_VOLUMETRIC_SHAFTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("gtao_directions", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ssr_max_steps", "http://qudt.org/vocab/unit/M", 4.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("froxel_depth_slices", "http://qudt.org/vocab/unit/SEC", 8.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_APPLY_REALTIME_POSTPROCESS_TONEMAP_TAA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hdr_luma", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("taa_history_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.99_f64),
    ParamQudtBoundsSpec::unit_only("tonemapper", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_GENERATE_HLOD_AND_OCCLUSION_CULLING_UMBRELLAS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_draw_calls", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cluster_ratio", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_HITBOX_HURTBOX_COMBAT_FRAMES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dist_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hitbox_r_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hurtbox_r_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("frame_idx", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_EVALUATE_INVENTORY_RECIPES_AND_LOOT_TABLES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("slots_capacity", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("used_slots", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("recipe_inputs_available", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("seed", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_FORMAT_ICU_LOCALIZATION_AND_PLURAL_RULES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("locale", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_BIND_GAMEPAD_CHORD_REMAPPING_AND_HAPTICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stick_mag", "http://qudt.org/vocab/unit/M", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("inner_deadzone", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("response_curve_exp", "http://qudt.org/vocab/unit/UNITLESS", 0.5_f64, 4.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_SNAPSHOT_SAVEGAME_AND_ROLLBACK_NETCODE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("local_frame", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("confirmed_frame", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_rollback_frames", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 60.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_COMPILE_CUTSCENE_SEQUENCER_DIRECTOR: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("camera_cuts", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("audio_cues", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 36000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_SYNTHESIZE_SKY_ATMOSPHERE_TIME_OF_DAY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sun_elevation_deg", "http://qudt.org/vocab/unit/UNITLESS", -18.0_f64, 90.0_f64),
    ParamQudtBoundsSpec::bounded_f64("turbidity", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cloud_coverage", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_2D_3D_ROPE_CABLE_AND_VERLET_NET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("span_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cable_weight_n_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("horizontal_tension_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_COMPILE_NESTED_PREFAB_VARIANTS_AND_PHYSICS_MATERIALS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("nesting_depth", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("property_overrides", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_TRANSPILE_HLSL_GLSL_WGSL_SPIRV_SHADER_GRAPH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("source_lang", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("target_backend", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("binding_slots", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_TRANSLATE_UNREAL_UNITY_SCENE_TO_10D_USD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("source_engine", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("actor_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("material_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_COOK_PLATFORM_PAK_HMC_AND_PSO_CACHE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("asset_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pso_pipelines", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("target_platform", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_SOLVE_3D_CAMERA_AND_OBJECT_MATCHMOVE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frames", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tracked_features", "http://qudt.org/vocab/unit/UNITLESS", 8.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("solve_err_px", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 50.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_KEY_CHROMA_IBK_DESPILL_AND_LIGHTWRAP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("green_val", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("red_val", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("blue_val", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("despill_strength", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ROTOSCOPE_BEZIER_BSPLINE_PLANAR_PROPAGATE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("spline_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("frames", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("motion_blur_shutter_deg", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 360.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_STABILIZE_2D_3D_SUBSPACE_AND_ROLLING_SHUTTER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("readout_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("frame_ms", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crop_margin_frac", "http://qudt.org/vocab/unit/M", 0.0_f64, 0.4_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_WARP_STMAP_AND_GRID_MORPH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("height_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::unit_only("filter_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_CLEANPLATE_AND_REMOVE_RIG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frames_blended", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rig_mask_fraction", "http://qudt.org/vocab/unit/M", 0.0001_f64, 0.8_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_COMPOSITE_DEEP_EXR_HOLDOUTS_AND_VOLUMETRICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("alpha_front", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("alpha_back", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("deep_samples_per_px", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RELIGHT_25D_NORMALS_POSITION_PASS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("n_dot_l", "http://qudt.org/vocab/unit/UNITLESS", -1.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("light_intensity", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("albedo", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DEFOCUS_ZDEPTH_OPTICAL_BOKEH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("focus_dist_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("object_dist_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("focal_mm", "http://qudt.org/vocab/unit/MilliM", 8.0_f64, 1200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fstop", "http://qudt.org/vocab/unit/UNITLESS", 0.7_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_PROFILE_DEGRAIN_AND_MATCH_SENSOR_GRAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("shadow_sigma", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("midtone_sigma", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("highlight_sigma", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 0.5_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_VECTOR_SMART_PAINT_AND_SURFACE_TRACKER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("reference_frame", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("propagated_frames", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mesh_quads", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_MERGE_CHANNEL_SHUFFLE_AND_MATTE_ERODE_FILTER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("aov_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("erode_px", "http://qudt.org/vocab/unit/UNITLESS", -32.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::unit_only("premultiplied", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_360_EQUIRECT_CUBEMAP_FISHEYE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("equirect_w_px", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 32768.0_f64),
    ParamQudtBoundsSpec::unit_only("target_proj", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_RADIANCE_ALIGN_STEREOSCOPIC_DISPARITY_AND_FLOATING_WINDOW: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("interaxial_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("convergence_m", "http://qudt.org/vocab/unit/M", 0.2_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("focal_mm", "http://qudt.org/vocab/unit/MilliM", 8.0_f64, 500.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_SYNTHESIZE_ANAMORPHIC_OPTICAL_LENS_FLARE_RIG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("squeeze_ratio", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 3.0_f64),
    ParamQudtBoundsSpec::bounded_f64("optical_elements", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("streak_gain", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_PROCEDURAL_ATMOSPHERIC_STOCK_OVERLAYS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("overlay_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("loop_duration_s", "http://qudt.org/vocab/unit/SEC", 0.25_f64, 120.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", 12.0_f64, 120.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_COMPILE_SCRIPT_BREAKDOWN_STORYBOARD_AND_ANIMATIC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("scene_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("panel_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("total_duration_s", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 36000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_DEVELOP_CINEMA_RAW_AND_ACES_IDT_LOG_PIPELINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("iso", "http://qudt.org/vocab/unit/UNITLESS", 50.0_f64, 102400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("exposure_ev", "http://qudt.org/vocab/unit/UNITLESS", -8.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::unit_only("camera_idt", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_TRIM_RIPPLE_ROLL_SLIP_SLIDE_TIMELINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("clip_duration_frames", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("trim_delta_frames", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("edit_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_SYNC_MULTICAM_AUDIO_FINGERPRINT_AND_TIMECODE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("camera_angles", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0_f64, 192000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("offset_samples", "http://qudt.org/vocab/unit/SEC", -100000000.0_f64, 100000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_DETECT_SCENE_CUTS_AND_SHOT_BOUNDARIES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("histogram_diff_peak", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("threshold", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1.5_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_RETIME_SPEED_RAMP_OPTICAL_FLOW: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_frames", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("speed_multiplier", "http://qudt.org/vocab/unit/M", 0.05_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_RENDER_EDITORIAL_TRANSITION_LIBRARY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("progress", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::unit_only("transition_kind", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_GRADE_SECONDARY_HSL_QUALIFIER_AND_POWER_WINDOWS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hue_center_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 360.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hue_width_deg", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("softness", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_GRADE_HDR_DOLBY_PQ_TONE_MAPPING_TRIM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("max_cll_nits", "http://qudt.org/vocab/unit/CD-PER-M2", 100.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_peak_nits", "http://qudt.org/vocab/unit/CD-PER-M2", 48.0_f64, 4000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_EVALUATE_MOGRAPH_CLONER_AND_FALLOFF_EFFECTORS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("clones_x", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clones_y", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clones_z", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("effector_falloff", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_ANIMATE_KINETIC_TYPOGRAPHY_AND_LOWER_THIRDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grapheme_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stagger_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_ms", "http://qudt.org/vocab/unit/M", 10.0_f64, 60000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_COMPILE_RIGGED_MOTION_GRAPHICS_TEMPLATE_CAPSULE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("exposed_controls", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("responsive_intro_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 60.0_f64),
    ParamQudtBoundsSpec::bounded_f64("responsive_outro_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 60.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_AUTHOR_BROADCAST_CHANNEL_BUMPER_AND_STINGER_PACK: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("aspect_variants", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.5_f64, 60.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_ANNOTATE_DAILIES_REVIEW_DRAWOVERS_OTIO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("review_markers", "http://qudt.org/vocab/unit/M", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("drawover_frames", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_AUTO_REFRAME_SALIENCE_ASPECT_RATIO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("src_w", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("src_h", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_aspect_w", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_aspect_h", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_EDIT_VIDEO_BY_TRANSCRIPT_PAPER_CUT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_words", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("kept_words", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("words_per_min", "http://qudt.org/vocab/unit/M", 30.0_f64, 400.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_ENCODE_DECODE_AV1_HEVC_VP9_GIF_WEBP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 86400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bitrate_mbps", "http://qudt.org/vocab/unit/M", 0.05_f64, 1000.0_f64),
    ParamQudtBoundsSpec::unit_only("codec", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_PACKAGE_HLS_DASH_CMAF_ABR_LADDER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 86400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("segment_s", "http://qudt.org/vocab/unit/SEC", 0.5_f64, 30.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rung_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_MANAGE_PROXY_TRANSCODE_AND_SMART_CACHE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("master_gb", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("scale_divisor", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 8.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_COMPOSE_MULTIVIEW_PIP_AND_SPLITSCREEN_GRID: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stream_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("canvas_w", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("canvas_h", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 16384.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_VERIFY_BROADCAST_QC_GAMUT_LOUDNESS_CADENCE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("integrated_lufs", "http://qudt.org/vocab/unit/UNITLESS", -70.0_f64, 0.0_f64),
    ParamQudtBoundsSpec::bounded_f64("true_peak_dbtp", "http://qudt.org/vocab/unit/UNITLESS", -60.0_f64, 6.0_f64),
    ParamQudtBoundsSpec::bounded_f64("black_frames", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gamut_violations", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_AUTHOR_CHAPTER_MENUS_AND_INTERACTIVE_PLAYLIST: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("chapter_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("subtitle_tracks", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("audio_tracks", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_PROCESS_COMPRESSOR_GATE_AND_SIDECHAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("input_dbfs", "http://qudt.org/vocab/unit/UNITLESS", -120.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("threshold_dbfs", "http://qudt.org/vocab/unit/UNITLESS", -120.0_f64, 0.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ratio", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("makeup_db", "http://qudt.org/vocab/unit/UNITLESS", -24.0_f64, 48.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_PROCESS_MULTIBAND_DYNAMICS_AND_DYNAMIC_EQ: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("band_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crossover_hz", "http://qudt.org/vocab/unit/HZ", 20.0_f64, 20000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("q_factor", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 30.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SHAPE_TRANSIENTS_AND_TRUE_PEAK_LIMIT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("peak_dbfs", "http://qudt.org/vocab/unit/UNITLESS", -60.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ceiling_dbtp", "http://qudt.org/vocab/unit/UNITLESS", -24.0_f64, 0.0_f64),
    ParamQudtBoundsSpec::bounded_f64("oversample_x", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_DENOISE_SPECTRAL_DEREVERB_AND_DECLICK: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("noise_floor_db", "http://qudt.org/vocab/unit/UNITLESS", -120.0_f64, 0.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reduction_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 48.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fft_size", "http://qudt.org/vocab/unit/SEC", 128.0_f64, 16384.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_CORRECT_PITCH_FORMANT_PSOLA_AND_VOCODE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("f0_hz", "http://qudt.org/vocab/unit/HZ", 30.0_f64, 4000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shift_semitones", "http://qudt.org/vocab/unit/SEC", -24.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::unit_only("preserve_formants", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_CONVOLVE_PARTITIONED_IR_AND_ALGORITHMIC_REVERB: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("room_vol_m3", "http://qudt.org/vocab/unit/M", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("absorption_area_m2", "http://qudt.org/vocab/unit/M", 0.1_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("block_size", "http://qudt.org/vocab/unit/SEC", 32.0_f64, 4096.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_MODULATE_CHORUS_FLANGER_PHASER_DELAY_SATURATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("drive", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("input_sample", "http://qudt.org/vocab/unit/SEC", -10.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lfo_hz", "http://qudt.org/vocab/unit/HZ", 0.01_f64, 40.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_ALIGN_PHASE_AND_VOCAL_POCKET_SYNC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mic_dist_diff_m", "http://qudt.org/vocab/unit/M", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0_f64, 192000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SEPARATE_MUSICAL_STEMS_DEMUCS_SPECTRAL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stem_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.5_f64, 36000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_WAVETABLE_AND_FM_OPERATORS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("carrier_hz", "http://qudt.org/vocab/unit/HZ", 10.0_f64, 20000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mod_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mod_index", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 25.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_GRANULAR_AND_SPECTRAL_RESYNTH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grain_ms", "http://qudt.org/vocab/unit/M", 1.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("density_hz", "http://qudt.org/vocab/unit/HZ", 0.5_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overlap", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PHYSICAL_WAVEGUIDE_AND_MODAL_FOLEY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("string_len_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wave_speed_m_s", "http://qudt.org/vocab/unit/M", 10.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("modes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SAMPLE_MULTIVELOCITY_ROUNDROBIN_INSTRUMENT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("velocity_layers", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("round_robins", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("key_zones", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SLICE_REX_ACID_LOOPS_AND_COMPILE_INSTRUMENT_PATCH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bpm", "http://qudt.org/vocab/unit/UNITLESS", 30.0_f64, 300.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bars", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("slices_per_bar", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PROCEDURAL_UI_EARCONS_AND_FEEDBACK: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("base_hz", "http://qudt.org/vocab/unit/HZ", 100.0_f64, 8000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("interval_semitones", "http://qudt.org/vocab/unit/SEC", -24.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_ms", "http://qudt.org/vocab/unit/M", 10.0_f64, 2000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_ORCHESTRATE_ADR_CUE_STREAMERS_AND_REVOICE_SYNC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cue_lines", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("preroll_beeps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sync_rms_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 500.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_CONSENT_GATED_EXPRESSIVE_TTS_VOICE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("consent_token_verified", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("word_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("speaking_wpm", "http://qudt.org/vocab/unit/UNITLESS", 60.0_f64, 320.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_GENERATE_ARPEGGIO_CHORD_AND_GROOVE_QUANTIZE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("root_midi", "http://qudt.org/vocab/unit/M", 0.0_f64, 127.0_f64),
    ParamQudtBoundsSpec::bounded_f64("swing_pct", "http://qudt.org/vocab/unit/UNITLESS", 50.0_f64, 75.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_TRANSCRIBE_POLYPHONIC_AUDIO_TO_MIDI_AND_CHORDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("detected_notes", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("confidence_mean", "http://qudt.org/vocab/unit/M", 0.0_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_EVALUATE_SOUND_CUE_SWITCH_AND_RTPC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rtpc_norm", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("min_pitch_st", "http://qudt.org/vocab/unit/SEC", -24.0_f64, 24.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_pitch_st", "http://qudt.org/vocab/unit/SEC", -24.0_f64, 24.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_TRANSITION_INTERACTIVE_MUSIC_STEMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bpm", "http://qudt.org/vocab/unit/UNITLESS", 30.0_f64, 300.0_f64),
    ParamQudtBoundsSpec::bounded_f64("beats_per_bar", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crossfade_bars", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_PROPAGATE_PORTAL_DIFFRACTION_AND_OBSTRUCTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("path_diff_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0_f64, 20000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_MANAGE_VOICE_STEALING_AND_HDR_DUCKING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("requested_voices", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("voice_limit", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 4096.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hdr_window_db", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 96.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_BINAURALIZE_SOFA_HRTF_AND_TRANSCODE_ADM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/UNITLESS", -180.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("elevation_deg", "http://qudt.org/vocab/unit/UNITLESS", -90.0_f64, 90.0_f64),
    ParamQudtBoundsSpec::bounded_f64("adm_objects", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_ENCODE_DECODE_OPUS_VORBIS_FLAC_WAV_FLOAT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 86400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bitrate_kbps", "http://qudt.org/vocab/unit/BYTE", 6.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::unit_only("codec", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_LAYOUT_WRAP_TEXT_AROUND_CONTOUR_AND_ALPHA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("line_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("margin_pt", "http://qudt.org/vocab/unit/MilliM", 0.0_f64, 500.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_COMPOSE_MASTER_PAGES_FOOTNOTES_SIDENOTES_TOC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("page_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("headings", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("footnotes", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_GLYPH_TYPESET_CJK_VERTICAL_RUBY_AND_HANGING_PUNCTUATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("glyph_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ruby_annotations", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("vertical_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_SEPARATE_CMYK_SPOT_INKS_AND_IMPOSE_BOOKLET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pages", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 4096.0_f64),
    ParamQudtBoundsSpec::bounded_f64("spot_inks", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("total_ink_limit_pct", "http://qudt.org/vocab/unit/UNITLESS", 180.0_f64, 400.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_AUTHOR_PACKAGING_DIELINE_FEFCO_AND_3D_FOLD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("box_l_mm", "http://qudt.org/vocab/unit/MilliM", 10.0_f64, 3000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("box_w_mm", "http://qudt.org/vocab/unit/MilliM", 10.0_f64, 3000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("box_h_mm", "http://qudt.org/vocab/unit/MilliM", 10.0_f64, 3000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("caliper_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 20.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_EPUB3_AND_RESPONSIVE_READER_BUNDLE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("chapters", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("media_overlays", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_HYPERMEDIA_GLYPH_COMPILE_VARIABLE_AND_COLRV1_OPENTYPE_FONT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("glyph_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("designspace_axes", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("colrv1_layers", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_GLYPH_SUBSET_WOFF2_AND_CLEAN_GLYPH_OUTLINES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_glyphs", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("kept_codepoints", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65535.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_STATISTICAL_AND_SCIENTIFIC_PLOT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("data_points", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("facet_panels", "http://qudt.org/vocab/unit/PA", 1.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::unit_only("plot_geom", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_HIERARCHICAL_FLOW_AND_NETWORK_DIAGRAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("nodes", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("links", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("total_flow", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_THEMATIC_CARTOGRAPHIC_MAP_SHEET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("scale_denom", "http://qudt.org/vocab/unit/UNITLESS", 100.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("map_width_mm", "http://qudt.org/vocab/unit/MilliM", 20.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("classes_jenks", "http://qudt.org/vocab/unit/N-M", 2.0_f64, 15.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_TYPESET_CHEMICAL_MUSICAL_AND_CIRCUIT_DIAGRAMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("notation_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("symbol_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_RESOLVE_COMPONENT_VARIANTS_AND_DESIGN_TOKENS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("token_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("variant_axes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::unit_only("theme_mode", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_HYPERMEDIA_LAYOUT_ROUNDTRIP_PENPOT_FIGMA_UI_KIT_AND_WIREFRAMES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("artboards", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("components", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("format", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_LAYOUT_EXPORT_RESPONSIVE_HTML_CSS_AND_WEBGL_WEBGPU_BUNDLE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("route_pages", "http://qudt.org/vocab/unit/PA", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("embed_10d_scenes", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_INTERPOLATE_SMART_ANIMATE_UI_TRANSITION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("progress", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stiffness", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("damping", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_SIMULATE_RESPONSIVE_BREAKPOINTS_AND_OVERFLOW_AUDIT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("viewport_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("locale_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overflow_defects", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_COMPILE_INTERACTIVE_PROTOTYPE_STATE_MACHINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("screen_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("transition_edges", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_DIFF_DOCUMENTS_AND_VISUAL_REDLINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("insertions", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("deletions", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("layout_shifts", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_SNAP_PIXEL_GRID_AND_EXPORT_MULTI_DPI_ICONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("base_icon_px", "http://qudt.org/vocab/unit/UNITLESS", 8.0_f64, 512.0_f64),
    ParamQudtBoundsSpec::bounded_f64("scale_factors", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 8.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_IMPORT_MARKDOWN_ORG_TYPST_TO_DOCUMENT_TREE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("dialect", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("heading_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("code_blocks", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_FILLET_AND_CHAMFER_BREP_VARIABLE_RADIUS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("r_start_mm", "http://qudt.org/vocab/unit/MilliM", 0.05_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("r_end_mm", "http://qudt.org/vocab/unit/MilliM", 0.05_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("edge_len_mm", "http://qudt.org/vocab/unit/MilliM", 0.5_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SHELL_DRAFT_AND_RIB_BREP_SOLID: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wall_thickness_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("draft_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 45.0_f64),
    ParamQudtBoundsSpec::bounded_f64("part_height_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 5000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SWEEP_HELIX_COIL_AND_ISO_METRIC_THREAD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("major_dia_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pitch_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("length_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 5000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_LOFT_NURBS_G2_GORDON_AND_ZEBRA_COMB_AUDIT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("degree_u", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 9.0_f64),
    ParamQudtBoundsSpec::bounded_f64("degree_v", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 9.0_f64),
    ParamQudtBoundsSpec::bounded_f64("curvature_gap", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_SOLVE_GEAR_CAM_BELT_POWERTRAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("module_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("teeth_pinion", "http://qudt.org/vocab/unit/UNITLESS", 6.0_f64, 400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("teeth_gear", "http://qudt.org/vocab/unit/UNITLESS", 6.0_f64, 800.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pressure_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 14.5_f64, 25.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_CAD_ASSEMBLY_MATES_AND_EXPLODED_BOM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("part_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mate_constraints", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("constrained_dofs", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_AUTHOR_SHEET_METAL_FLANGE_HEM_LOUVER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("thickness_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 25.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bend_radius_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bend_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("k_factor", "http://qudt.org/vocab/unit/UNITLESS", 0.2_f64, 0.6_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_GENERATE_BIM_ROOF_CURTAINWALL_AND_SITE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("floor_area_m2", "http://qudt.org/vocab/unit/M", 10.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stories", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mullion_spacing_m", "http://qudt.org/vocab/unit/M", 0.3_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("perimeter_m", "http://qudt.org/vocab/unit/M", 10.0_f64, 100000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_ANALYZE_BIM_SOLAR_DAYLIGHT_AND_GLARE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("window_area_m2", "http://qudt.org/vocab/unit/M", 0.1_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("floor_area_m2", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("glazing_vlt", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 0.95_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_reflectance", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 0.92_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_ANALYZE_BIM_THERMAL_ENVELOPE_AND_HVAC_LOAD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wall_area_m2", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("r_value_m2_k_w", "http://qudt.org/vocab/unit/M", 0.1_f64, 30.0_f64),
    ParamQudtBoundsSpec::bounded_f64("delta_t_k", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("infiltration_ach", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vol_m3", "http://qudt.org/vocab/unit/M", 1.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_EXTRACT_BIM_QUANTITY_TAKEOFF_AND_SCHEDULE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("concrete_m3", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steel_tonnes", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("timber_m3", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_CONVERT_POINTCLOUD_SCAN_TO_BIM_AND_PIPES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("point_count", "http://qudt.org/vocab/unit/UNITLESS", 100.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ransac_tol_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 1.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_AUTHOR_SPATIOTEMPORAL_HYPERVIDEO_HOTSPOTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hotspot_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("video_frames", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_ALIGN_FORCED_PHONEME_WORD_TRANSCRIPT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("word_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("audio_duration_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 86400.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_COMPILE_BRANCHING_HYPERMEDIA_STORY_AND_LESSON: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("story_nodes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("choice_edges", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 500000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_DUCKED_AUDIO_DESCRIPTION_TRACK: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dialogue_gaps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duck_db", "http://qudt.org/vocab/unit/UNITLESS", -40.0_f64, 0.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_ORCHESTRATE_SECOND_SCREEN_COMPANION_SYNC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("companion_devices", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clock_skew_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_SCROLLYTELLING_3D_DATA_ESSAY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("scroll_keyframes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bound_charts", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_DIFF_MULTIMODAL_ASSET_REVISIONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("flip_err", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hausdorff_mm", "http://qudt.org/vocab/unit/MilliM", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lufs_delta", "http://qudt.org/vocab/unit/UNITLESS", -60.0_f64, 60.0_f64),
    ParamQudtBoundsSpec::bounded_f64("nquin_deltas", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_ADAPT_RESPONSIVE_MULTI_EMBODIMENT_RECIPE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_embodiments", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_CAPTURE_DETERMINISTIC_INTERACTION_REPLAY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("input_events", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 86400.0_f64),
];
const BOUNDS_QUALIA_PROVENANCE_AUDIT_DEPENDENCY_LICENSE_AND_ATTRIBUTION_BILL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("transitive_arefs", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("unique_authors", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("commercial_target", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_AI_COMPILE_DETERMINISTIC_CONDITIONING_WORKFLOW_GRAPH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cfg_scale", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 30.0_f64),
    ParamQudtBoundsSpec::bounded_f64("seed64", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_QUALIA_AI_INDEX_MULTIMODAL_EMBEDDINGS_HNSW_ASSET_SEARCH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("catalog_vectors", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("embedding_dim", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 4096.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ef_search", "http://qudt.org/vocab/unit/SEC", 8.0_f64, 2048.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RENDER_DOMAIN_RANDOMIZED_SYNTHETIC_TRAINING_DATASET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("label_channels", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_PACKAGE_ANNOTATED_CORPUS_CROISSANT_WEBDATASET: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("records", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shard_size", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("consent_verified", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_TECHNICAL_WIKI_API_DOCS_AND_XLIFF_L10N: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("api_symbols", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_locales", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 250.0_f64),
];
const BOUNDS_QUALIA_PROVENANCE_SYNCHRONIZE_XMP_IPTC_BWF_C2PA_METADATA_SIDECARS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("assets_synced", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::unit_only("c2pa_signed", "http://qudt.org/vocab/unit/SEC"),
    ParamQudtBoundsSpec::unit_only("iptc_rights_bound", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_MIE_TMATRIX_AEROSOL_AND_PIGMENT_SCATTERING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("radius_um", "http://qudt.org/vocab/unit/UNITLESS", 0.005_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wavelength_um", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("n_real", "http://qudt.org/vocab/unit/UNITLESS", 1.01_f64, 4.0_f64),
    ParamQudtBoundsSpec::bounded_f64("n_imag", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 2.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_TRACE_SEQUENTIAL_NONSEQUENTIAL_OPTICAL_LENS_SYSTEM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ior", "http://qudt.org/vocab/unit/UNITLESS", 1.1_f64, 3.5_f64),
    ParamQudtBoundsSpec::bounded_f64("r1_mm", "http://qudt.org/vocab/unit/MilliM", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("r2_mm", "http://qudt.org/vocab/unit/MilliM", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("thickness_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("aperture_mm", "http://qudt.org/vocab/unit/MilliM", 0.5_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 200.0_f64, 15000.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_COMPUTE_BIOELECTROMAGNETIC_SAR_AND_TMS_DOSIMETRY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sigma_s_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("e_rms_v_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tissue_rho_kg_m3", "http://qudt.org/vocab/unit/M", 500.0_f64, 2200.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SYNTHESIZE_SAR_INSAR_RADAR_AND_RCS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wavelength_m", "http://qudt.org/vocab/unit/M", 0.005_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("los_disp_mm", "http://qudt.org/vocab/unit/MilliM", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("trihedral_edge_m", "http://qudt.org/vocab/unit/M", 0.05_f64, 20.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_COUPLE_EMI_EMC_TRANSMISSION_LINE_AND_LIGHTNING_SURGE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("shield_thick_mm", "http://qudt.org/vocab/unit/MilliM", 0.01_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("freq_mhz", "http://qudt.org/vocab/unit/M", 0.001_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sigma_s_m", "http://qudt.org/vocab/unit/M", 1000.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("surge_peak_ka", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 250.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_COMPRESSIBLE_EULER_NAVIER_STOKES_SHOCK_WAVES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mach_1", "http://qudt.org/vocab/unit/UNITLESS", 1.01_f64, 25.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gamma", "http://qudt.org/vocab/unit/UNITLESS", 1.05_f64, 1.67_f64),
];
const BOUNDS_QUALIA_PHYSICS_STEP_DISCRETE_ELEMENT_GRANULAR_AND_AVALANCHE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grain_radius_m", "http://qudt.org/vocab/unit/M", 1e-05_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overlap_m", "http://qudt.org/vocab/unit/M", 1e-09_f64, 0.1_f64),
    ParamQudtBoundsSpec::bounded_f64("e_star_gpa", "http://qudt.org/vocab/unit/SEC", 0.01_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("friction_mu", "http://qudt.org/vocab/unit/M", 0.05_f64, 2.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_MICROFLUIDIC_ELECTROKINETIC_AND_CAPILLARY_LAB_ON_CHIP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("channel_width_um", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("velocity_mm_s", "http://qudt.org/vocab/unit/MilliM", 0.01_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("zeta_mv", "http://qudt.org/vocab/unit/M", -200.0_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("e_field_v_cm", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 5000.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_COUPLED_BIOT_THERMO_HYDRO_MECHANICAL_POROMECHANICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_stress_mpa", "http://qudt.org/vocab/unit/M", 0.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pore_pressure_mpa", "http://qudt.org/vocab/unit/M", 0.0_f64, 1500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("biot_alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_COMPOSE_MULTIPHYSICS_BOND_GRAPH_PORT_HAMILTONIAN_SYSTEM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("effort_in", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("flow_in", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dissipation_r", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_MATTER_MINIMIZE_CALPHAD_MULTICOMPONENT_PHASE_DIAGRAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mole_frac_b", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 0.999_f64),
    ParamQudtBoundsSpec::bounded_f64("temp_k", "http://qudt.org/vocab/unit/UNITLESS", 100.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("interaction_omega_j_mol", "http://qudt.org/vocab/unit/M", -200000.0_f64, 200000.0_f64),
];
const BOUNDS_QUALIA_MATTER_EVOLVE_POLYCRYSTAL_SINTERING_AND_GRAIN_GROWTH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_grain_um", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mobility_k_um2_s", "http://qudt.org/vocab/unit/SEC", 1e-06_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("anneal_s", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 100000000.0_f64),
];
const BOUNDS_QUALIA_MATTER_SOLVE_NEWMAN_POROUS_ELECTRODE_BATTERY_AND_CORROSION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ocv_v", "http://qudt.org/vocab/unit/UNITLESS", 1.5_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c_rate", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("r_internal_ohm", "http://qudt.org/vocab/unit/UNITLESS", 0.0005_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("capacity_ah", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("temp_k", "http://qudt.org/vocab/unit/UNITLESS", 220.0_f64, 420.0_f64),
];
const BOUNDS_QUALIA_MATTER_SOLVE_NUCLEATE_BOILING_CONDENSATION_AND_HEAT_PIPE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("heat_flux_w_m2", "http://qudt.org/vocab/unit/M", 100.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("h_fg_j_kg", "http://qudt.org/vocab/unit/N-M", 50000.0_f64, 5000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rho_l", "http://qudt.org/vocab/unit/UNITLESS", 100.0_f64, 15000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rho_v", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sigma_n_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 1.0_f64),
];
const BOUNDS_QUALIA_MATTER_SOLVE_POLYMER_MEMBRANE_SORPTION_AND_PERVAPORATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("perm_a_barrer", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("perm_b_barrer", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("delta_p_bar", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("thick_um", "http://qudt.org/vocab/unit/MilliM", 0.05_f64, 5000.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_GENERATE_MICROKINETIC_MECHANISM_AND_CATALYTIC_TURNOVER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("activation_kj_mol", "http://qudt.org/vocab/unit/M", 5.0_f64, 400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("temp_k", "http://qudt.org/vocab/unit/UNITLESS", 150.0_f64, 2500.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_SOLVE_AQUEOUS_SPECIATION_REDOX_PH_AND_MINERAL_SATURATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ionic_strength_m", "http://qudt.org/vocab/unit/M", 1e-06_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ion_charge_z", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 4.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ion_activity_prod", "http://qudt.org/vocab/unit/UNITLESS", 1e-30_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ksp", "http://qudt.org/vocab/unit/UNITLESS", 1e-30_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_SIMULATE_MULTISTAGE_DISTILLATION_ABSORPTION_AND_CHROMATOGRAPHY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rel_volatility", "http://qudt.org/vocab/unit/UNITLESS", 1.02_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("x_distillate", "http://qudt.org/vocab/unit/UNITLESS", 0.51_f64, 0.9999_f64),
    ParamQudtBoundsSpec::bounded_f64("x_bottoms", "http://qudt.org/vocab/unit/UNITLESS", 0.0001_f64, 0.49_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_SOLVE_PHOTOCHEMICAL_JABLONSKI_FRET_AND_ACTINOMETRY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("distance_r_nm", "http://qudt.org/vocab/unit/NanoM", 0.2_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("forster_r0_nm", "http://qudt.org/vocab/unit/NanoM", 0.5_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("k_rad_s1", "http://qudt.org/vocab/unit/SEC", 100.0_f64, 10000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("k_nonrad_s1", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100000000000000.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_ANALYZE_CRYSTALLOGRAPHIC_SPACEGROUP_CIF_AND_PXRD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lattice_a_ang", "http://qudt.org/vocab/unit/UNITLESS", 1.5_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("h", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 12.0_f64),
    ParamQudtBoundsSpec::bounded_f64("k", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 12.0_f64),
    ParamQudtBoundsSpec::bounded_f64("l", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 12.0_f64),
    ParamQudtBoundsSpec::bounded_f64("xray_lambda_ang", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 10.0_f64),
];
const BOUNDS_QUALIA_QUANTUM_SIMULATE_STABILIZER_CLIFFORD_AND_SURFACE_CODE_QEC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("code_distance_d", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 51.0_f64),
    ParamQudtBoundsSpec::bounded_f64("phys_error_p", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 0.25_f64),
    ParamQudtBoundsSpec::bounded_f64("threshold_pth", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 0.1_f64),
];
const BOUNDS_QUALIA_QUANTUM_COMPILE_AND_OPTIMIZE_VQE_QAOA_HARDWARE_ANSATZ: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("qubit_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ansatz_layers_p", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("two_qubit_err", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 0.1_f64),
];
const BOUNDS_QUALIA_QUANTUM_SOLVE_CAVITY_QED_JAYNES_CUMMINGS_AND_BOSONIC_FOCK: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("coupling_g_mhz", "http://qudt.org/vocab/unit/M", 0.01_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("detuning_mhz", "http://qudt.org/vocab/unit/M", -50000.0_f64, 50000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("photon_n", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("kappa_mhz", "http://qudt.org/vocab/unit/M", 0.001_f64, 5000.0_f64),
];
const BOUNDS_QUALIA_QUANTUM_SOLVE_NEGF_KELDYSH_NANOSCALE_QUANTUM_TRANSPORT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("transmission_t", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bias_v", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("modes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_QUANTUM_SIMULATE_SPIN_HAMILTONIAN_NMR_EPR_PULSE_SEQUENCES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("b0_tesla", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 45.0_f64),
    ParamQudtBoundsSpec::bounded_f64("chem_shift_ppm", "http://qudt.org/vocab/unit/SEC", -50.0_f64, 400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("j_coupling_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 500.0_f64),
];
const BOUNDS_QUALIA_SENSING_CALIBRATE_AND_FUSE_IMU_GNSS_LIDAR_CAMERA_FACTOR_GRAPH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("gnss_sigma_m", "http://qudt.org/vocab/unit/M", 0.005_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lidar_sigma_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("imu_drift_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 100.0_f64),
];
const BOUNDS_QUALIA_SENSING_BEAMFORM_PHASED_ARRAY_SONAR_NDT_AND_ACOUSTIC_CAMERA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("elements", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pitch_mm", "http://qudt.org/vocab/unit/MilliM", 0.05_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("freq_khz", "http://qudt.org/vocab/unit/HZ", 0.1_f64, 20000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sound_speed_m_s", "http://qudt.org/vocab/unit/M", 200.0_f64, 12000.0_f64),
];
const BOUNDS_QUALIA_SENSING_UNMIX_HYPERSPECTRAL_ENDMEMBERS_AND_GAS_PLUME_IMAGING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("w_veg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("w_soil", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("w_water", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ch4_absorbance", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
];
const BOUNDS_QUALIA_SENSING_RECONSTRUCT_NEUROMORPHIC_EVENT_CAMERA_HDR_AND_FLOW: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("positive_events", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("negative_events", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("contrast_thresh", "http://qudt.org/vocab/unit/UNITLESS", 0.02_f64, 1.0_f64),
];
const BOUNDS_QUALIA_SENSING_INVERT_QUANTUM_NV_MAGNETOMETRY_AND_GRAVIMETRY_TENSORS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("zeeman_splitting_mhz", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_CONTROL_SOLVE_REALTIME_NMPC_AND_CBF_QP_SAFETY_FILTER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("barrier_h", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("u_nom", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cbf_alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 50.0_f64),
];
const BOUNDS_HYPERMEDIA_CONTROL_SYNTHESIZE_HINFINITY_LQR_AND_MU_ROBUST_CONTROLLER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("plant_a", "http://qudt.org/vocab/unit/UNITLESS", -50.0_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("plant_b", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 50.0_f64),
    ParamQudtBoundsSpec::bounded_f64("q_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("r_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CONTROL_VERIFY_HYBRID_AUTOMATA_AND_STL_REACHABILITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("signal_min", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("signal_max", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("safe_lower", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("safe_upper", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CONTROL_DIAGNOSE_FAULT_ISOLATION_AND_RECONFIGURE_ALLOCATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_actuators", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("failed_actuators", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 63.0_f64),
    ParamQudtBoundsSpec::bounded_f64("required_thrust_n", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_per_actuator_n", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CONTROL_COMPILE_IEC61131_ST_SFC_AND_OPCUA_TSN_TWIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("scan_cycle_us", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wcet_us", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tsn_jitter_us", "http://qudt.org/vocab/unit/N-M", 0.01_f64, 50000.0_f64),
];
const BOUNDS_HYPERMEDIA_ROBOTICS_SOLVE_CENTROIDAL_WHOLE_BODY_LEGGED_LOCOMOTION_MPC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("robot_mass_kg", "http://qudt.org/vocab/unit/M", 0.5_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("com_height_m", "http://qudt.org/vocab/unit/M", 0.05_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("support_feet", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("friction_mu", "http://qudt.org/vocab/unit/M", 0.05_f64, 2.0_f64),
];
const BOUNDS_HYPERMEDIA_ROBOTICS_PLAN_DEXTEROUS_FORCE_CLOSURE_GRASP_AND_TACTILE_MANIPULATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("finger_contacts", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("friction_mu", "http://qudt.org/vocab/unit/M", 0.05_f64, 2.0_f64),
    ParamQudtBoundsSpec::bounded_f64("object_mass_kg", "http://qudt.org/vocab/unit/M", 0.005_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("normal_grip_n", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 2000.0_f64),
];
const BOUNDS_HYPERMEDIA_ROBOTICS_SOLVE_COSSERAT_PNEUMATIC_TENDON_SOFT_ROBOT_INVERSE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rod_length_m", "http://qudt.org/vocab/unit/M", 0.02_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_bend_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 300.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bending_stiffness_nm2", "http://qudt.org/vocab/unit/NanoM", 1e-05_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("moment_arm_m", "http://qudt.org/vocab/unit/M", 0.001_f64, 0.5_f64),
];
const BOUNDS_QUALIA_MATERIALS_SOLVE_CRYSTAL_PLASTICITY_FFT_AND_ANISOTROPIC_YIELD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("applied_stress_mpa", "http://qudt.org/vocab/unit/M", 1.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("schmid_phi_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 90.0_f64),
    ParamQudtBoundsSpec::bounded_f64("schmid_lambda_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 90.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crss_mpa", "http://qudt.org/vocab/unit/M", 1.0_f64, 2000.0_f64),
];
const BOUNDS_QUALIA_MATERIALS_PROPAGATE_XFEM_COHESIVE_FRACTURE_AND_PARIS_FATIGUE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delta_sigma_mpa", "http://qudt.org/vocab/unit/M", 1.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crack_len_mm", "http://qudt.org/vocab/unit/MilliM", 0.01_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("k_ic_mpa_sqrtm", "http://qudt.org/vocab/unit/M", 1.0_f64, 300.0_f64),
    ParamQudtBoundsSpec::bounded_f64("paris_c", "http://qudt.org/vocab/unit/UNITLESS", 1e-16_f64, 1e-05_f64),
    ParamQudtBoundsSpec::bounded_f64("paris_m", "http://qudt.org/vocab/unit/M", 1.5_f64, 6.0_f64),
];
const BOUNDS_QUALIA_MATERIALS_EVALUATE_ARCHARD_TRIBOLOGY_ELASTOHYDRODYNAMIC_AND_CREEP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("archard_k", "http://qudt.org/vocab/unit/UNITLESS", 1e-10_f64, 0.1_f64),
    ParamQudtBoundsSpec::bounded_f64("normal_load_n", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("slide_dist_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hardness_mpa", "http://qudt.org/vocab/unit/M", 10.0_f64, 50000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("film_thick_um", "http://qudt.org/vocab/unit/MilliM", 0.001_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("roughness_um", "http://qudt.org/vocab/unit/UNITLESS", 0.005_f64, 100.0_f64),
];
const BOUNDS_QUALIA_MATH_SOLVE_GROEBNER_BASIS_AND_CYLINDRICAL_ALGEBRAIC_DECOMPOSITION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("a_coeff", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("b_coeff", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c_coeff", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("monomial_order", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_MATH_EVALUATE_CLIFFORD_GEOMETRIC_ALGEBRA_AND_EXTERIOR_CALCULUS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sig_p", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sig_q", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sig_r", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ax", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ay", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bx", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("by", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_MATH_CERTIFY_INTERVAL_AFFINE_AND_TAYLOR_MODEL_ENCLOSURES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("x_lo", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("x_hi", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("taylor_order", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 12.0_f64),
];
const BOUNDS_QUALIA_MATH_TRANSFORM_SYMBOLIC_LAPLACE_FOURIER_Z_AND_ASYMPTOTICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("damping_alpha", "http://qudt.org/vocab/unit/UNITLESS", -50.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("omega_rad_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sample_dt_s", "http://qudt.org/vocab/unit/SEC", 1e-06_f64, 10.0_f64),
    ParamQudtBoundsSpec::unit_only("transform_kind", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_MATH_ANALYZE_MATROIDS_POLYA_SYMMETRY_AND_GENERATING_FUNCTIONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bead_count_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("color_count_k", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("graph_vertices", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("graph_edges", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 5000.0_f64),
];
const BOUNDS_QUALIA_STATISTICS_SAMPLE_BAYESIAN_HMC_NUTS_AND_SMC_TEMPERING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("prior_mean", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("prior_sd", "http://qudt.org/vocab/unit/SEC", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("obs_mean", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("obs_sd", "http://qudt.org/vocab/unit/SEC", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("obs_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("draws", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 4096.0_f64),
];
const BOUNDS_QUALIA_STATISTICS_DISCOVER_CAUSAL_DAG_AND_ESTIMATE_DO_CALCULUS_EFFECTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("treated_outcome", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("control_outcome", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("propensity_score", "http://qudt.org/vocab/unit/SEC", 0.05_f64, 0.95_f64),
    ParamQudtBoundsSpec::bounded_f64("risk_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 100.0_f64),
];
const BOUNDS_QUALIA_STATISTICS_INTERPOLATE_GAUSSIAN_PROCESS_SPATIOTEMPORAL_KRIGING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("query_dist", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lengthscale", "http://qudt.org/vocab/unit/UNITLESS", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("signal_var", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("noise_var", "http://qudt.org/vocab/unit/UNITLESS", 1e-08_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("obs_value", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_STATISTICS_FIT_EXTREME_VALUE_GEV_GPD_AND_VINE_COPULAS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("loc_mu", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("scale_sigma", "http://qudt.org/vocab/unit/SEC", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shape_xi", "http://qudt.org/vocab/unit/UNITLESS", -0.45_f64, 0.9_f64),
    ParamQudtBoundsSpec::bounded_f64("return_period_yr", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clayton_theta", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 50.0_f64),
];
const BOUNDS_QUALIA_STATISTICS_CALIBRATE_SPLIT_ADAPTIVE_CONFORMAL_PREDICTION_SETS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.005_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("cal_n", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("residual_scale", "http://qudt.org/vocab/unit/SEC", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("point_pred", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_TOPOLOGY_EXTRACT_DISCRETE_MORSE_SMALE_COMPLEX_AND_PERSISTENCE_PAIRS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("minima_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("saddle_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 200000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("maxima_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("persistence_thresh", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100.0_f64),
];
const BOUNDS_QUALIA_TOPOLOGY_COMPUTE_REEB_CONTOUR_TREE_AND_MULTISCALE_MAPPER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cover_intervals", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overlap_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 0.9_f64),
    ParamQudtBoundsSpec::bounded_f64("genus", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 64.0_f64),
];
const BOUNDS_QUALIA_TOPOLOGY_DECOMPOSE_HODGE_HELMHOLTZ_HARMONIC_KFORMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("exact_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("coexact_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("harmonic_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("genus", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 64.0_f64),
];
const BOUNDS_QUALIA_TOPOLOGY_CLASSIFY_KNOT_BRAID_INVARIANTS_AND_POLYMER_WRITHE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("linking_number", "http://qudt.org/vocab/unit/UNITLESS", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("twist_turns", "http://qudt.org/vocab/unit/UNITLESS", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("crossing_number", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_TOPOLOGY_SOLVE_NONLINEAR_CELLULAR_SHEAF_LAPLACIAN_AND_OBSTRUCTIONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stalk_a", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stalk_b", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("restriction_scale", "http://qudt.org/vocab/unit/SEC", 0.05_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500.0_f64),
];
const BOUNDS_QUALIA_GEOMETRY_GENERATE_QUALITY_TETRAHEDRAL_AND_HEX_DOMINANT_MESH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("volume_m3", "http://qudt.org/vocab/unit/M", 1e-09_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_edge_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hex_dominant_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_GEOMETRY_COMPUTE_EXACT_POLYHEDRAL_GEODESICS_AND_VORONOI: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sphere_radius_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("central_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("seed_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_GEOMETRY_COMPUTE_MINKOWSKI_SUM_SWEPT_VOLUME_AND_VISIBILITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("box_a_side_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ball_b_radius_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sweep_length_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_GEOMETRY_SOLVE_WASSERSTEIN_OPTIMAL_TRANSPORT_AND_POWER_DIAGRAMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mu1", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sigma1", "http://qudt.org/vocab/unit/UNITLESS", 1e-05_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mu2", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sigma2", "http://qudt.org/vocab/unit/UNITLESS", 1e-05_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_GEOMETRY_DESIGN_DEVELOPABLE_SURFACES_AND_RIGID_ORIGAMI_KINEMATICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("alpha1_deg", "http://qudt.org/vocab/unit/UNITLESS", 5.0_f64, 175.0_f64),
    ParamQudtBoundsSpec::bounded_f64("alpha2_deg", "http://qudt.org/vocab/unit/UNITLESS", 5.0_f64, 175.0_f64),
    ParamQudtBoundsSpec::bounded_f64("alpha3_deg", "http://qudt.org/vocab/unit/UNITLESS", 5.0_f64, 175.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fold_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 180.0_f64),
];
const BOUNDS_QUALIA_SCIENCE_DERIVE_BUCKINGHAM_PI_DIMENSIONLESS_GROUPS_AND_SCALING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("density_kg_m3", "http://qudt.org/vocab/unit/M", 0.0001_f64, 25000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("velocity_m_s", "http://qudt.org/vocab/unit/M", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("length_m", "http://qudt.org/vocab/unit/M", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("viscosity_pa_s", "http://qudt.org/vocab/unit/PA", 1e-08_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("gravity_m_s2", "http://qudt.org/vocab/unit/M", 0.0001_f64, 10000.0_f64),
];
const BOUNDS_QUALIA_SCIENCE_AUDIT_NOETHER_CONSERVATION_SYMPLECTICITY_AND_ENTROPY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("energy_initial_j", "http://qudt.org/vocab/unit/N-M", 1e-09_f64, 1e+18_f64),
    ParamQudtBoundsSpec::bounded_f64("energy_final_j", "http://qudt.org/vocab/unit/N-M", 1e-09_f64, 1e+18_f64),
    ParamQudtBoundsSpec::bounded_f64("entropy_delta_j_k", "http://qudt.org/vocab/unit/N-M", -1000000000.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("jacobian_det", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
];
const BOUNDS_QUALIA_SCIENCE_COMPUTE_SOBOL_INDICES_AND_POLYNOMIAL_CHAOS_UQ: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("coeff_a", "http://qudt.org/vocab/unit/UNITLESS", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("coeff_b", "http://qudt.org/vocab/unit/UNITLESS", -10000.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("interaction_ab", "http://qudt.org/vocab/unit/UNITLESS", -10000.0_f64, 10000.0_f64),
];
const BOUNDS_QUALIA_SCIENCE_CERTIFY_METHOD_OF_MANUFACTURED_SOLUTIONS_ORDER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("err_coarse", "http://qudt.org/vocab/unit/UNITLESS", 1e-15_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("err_medium", "http://qudt.org/vocab/unit/M", 1e-15_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("err_fine", "http://qudt.org/vocab/unit/UNITLESS", 1e-15_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("refinement_ratio", "http://qudt.org/vocab/unit/UNITLESS", 1.1_f64, 16.0_f64),
];
const BOUNDS_QUALIA_SOLVERS_SOLVE_SPARSE_AMG_KRYLOV_AND_SHIFT_INVERT_EIGEN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_n", "http://qudt.org/vocab/unit/UNITLESS", 3.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rhs_scale", "http://qudt.org/vocab/unit/SEC", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_iters", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tol", "http://qudt.org/vocab/unit/UNITLESS", 1e-15_f64, 0.1_f64),
];
const BOUNDS_QUALIA_SOLVERS_INTEGRATE_STIFF_IMEX_BDF_AND_SYMPLECTIC_DAE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stiffness_lambda", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("y0", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("t_end", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_SOLVERS_SOLVE_CONIC_SOCP_SDP_AND_MIXED_INTEGER_BRANCH_CUT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("c1", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c2", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("budget", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("integer_round", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_SOLVERS_OPTIMIZE_MULTIOBJECTIVE_PARETO_NSGA3_AND_MOBO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("front_samples", "http://qudt.org/vocab/unit/SEC", 3.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ref_point_f1", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ref_point_f2", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
];
const BOUNDS_QUALIA_SOLVERS_COMPRESS_HIERARCHICAL_HMATRIX_FMM_AND_TENSOR_TRAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("matrix_dim", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tt_rank", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("order_d", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 12.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_COMPOSE_WIRING_DIAGRAM_OPERAD_AND_OPEN_SYSTEMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("box_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shared_junctions", "http://qudt.org/vocab/unit/N-M", 0.0_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("external_ports", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_REWRITE_ATTRIBUTED_CSET_DOUBLE_PUSHOUT_DPO: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("host_objects", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("deleted_l_minus_k", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("added_r_minus_k", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dangling_edges", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_EVALUATE_BIDIRECTIONAL_LENS_PRISM_AND_POLYNOMIAL_COALGEBRA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_val", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("view_update", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("complement_val", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_NORMALIZE_MONOIDAL_STRING_DIAGRAM_AND_FROBENIUS_ZX: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("z_phase_a_rad", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("z_phase_b_rad", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("spider_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 10000.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_SYNCHRONIZE_GROTHENDIECK_INDEXED_MULTIMODEL_SCHEMA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_rows", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::unit_only("functor_mode", "http://qudt.org/vocab/unit/M"),
    ParamQudtBoundsSpec::bounded_f64("fk_constraints", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_LOGIC_MODEL_CHECK_LTL_CTL_AND_TIMED_AUTOMATA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("state_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("deadline_ms", "http://qudt.org/vocab/unit/M", 0.001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("worst_case_latency_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("formula_kind", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_LOGIC_RESOLVE_DEFEASIBLE_DEONTIC_OBLIGATION_PERMISSION_NORMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("obligation_priority", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("exception_priority", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::unit_only("human_rights_override", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_LOGIC_VERIFY_SEPARATION_LOGIC_CAPABILITIES_AND_LINEAR_OWNERSHIP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("heap_a_start", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("heap_a_len", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("heap_b_start", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("heap_b_len", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
];
const BOUNDS_QUALIA_LOGIC_EVALUATE_STRATIFIED_DATALOG_AND_ANSWER_SET_PROGRAMMING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("chain_edges", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("strata_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_QUALIA_LOGIC_CHECK_DRAT_FRAT_LFSC_AND_INDUCTIVE_PROOF_CERTIFICATES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("clause_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rup_steps", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::unit_only("empty_clause_derived", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_VECTOR_FIT_CLOTHOID_EULER_SPIRAL_AND_LOG_AESTHETIC_CURVES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("arc_length_m", "http://qudt.org/vocab/unit/M", 0.01_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("kappa_0", "http://qudt.org/vocab/unit/UNITLESS", -10.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("kappa_rate", "http://qudt.org/vocab/unit/UNITLESS", -10.0_f64, 10.0_f64),
];
const BOUNDS_HYPERMEDIA_VECTOR_SOLVE_EXACT_BEZIER_INTERSECTIONS_AND_BITANGENTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("c1_y0", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c1_y1", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c2_y0", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("c2_y1", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_VECTOR_COMPUTE_GENERALIZED_WINDING_NUMBER_AND_GREEN_MOMENTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rect_width", "http://qudt.org/vocab/unit/UNITLESS", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rect_height", "http://qudt.org/vocab/unit/UNITLESS", 0.0001_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("query_x", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("query_y", "http://qudt.org/vocab/unit/UNITLESS", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_SLICE_MULTIMATERIAL_FFF_SLA_AND_ORGANIC_TREE_SUPPORTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("part_height_mm", "http://qudt.org/vocab/unit/MilliM", 0.2_f64, 2000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("part_volume_cm3", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("layer_height_mm", "http://qudt.org/vocab/unit/MilliM", 0.025_f64, 1.2_f64),
    ParamQudtBoundsSpec::bounded_f64("infill_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overhang_area_cm2", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_PLAN_LASER_PLASMA_WATERJET_KERF_AND_PIERCE_CAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cut_length_mm", "http://qudt.org/vocab/unit/MilliM", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("thickness_mm", "http://qudt.org/vocab/unit/MilliM", 0.1_f64, 200.0_f64),
    ParamQudtBoundsSpec::bounded_f64("pierce_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("cutter_kind", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_FABRICATION_PLAN_4AXIS_WIRE_EDM_AND_6AXIS_ROBOTIC_WAAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("guide_span_mm", "http://qudt.org/vocab/unit/MilliM", 5.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("taper_angle_deg", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 45.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wire_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 0.02_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("deposition_rate_kg_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 20.0_f64),
];
const BOUNDS_QUALIA_KNOWLEDGE_EVALUATE_SPARQL12_PROPERTY_PATHS_AND_AGGREGATES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("triple_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("path_max_hops", "http://qudt.org/vocab/unit/M", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("group_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_KNOWLEDGE_CLASSIFY_OWL2_EL_RL_DESCRIPTION_LOGIC_ONTOLOGY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("class_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("axiom_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::unit_only("profile", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_KNOWLEDGE_RESOLVE_ASPIC_DUNG_ARGUMENTATION_AND_AGM_REVISION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("argument_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("attack_edges", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("undefeated_roots", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_KNOWLEDGE_ALIGN_ONTOLOGIES_AND_MAP_STRUCTURAL_ANALOGIES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_terms", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_terms", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lexical_overlap", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_INFERENCE_DECODE_CFG_SHACL_QUDT_CONSTRAINED_P64_STREAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("token_budget", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vocab_size", "http://qudt.org/vocab/unit/SEC", 16.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("valid_mask_fraction", "http://qudt.org/vocab/unit/M", 1e-05_f64, 1.0_f64),
];
const BOUNDS_QUALIA_INFERENCE_EXECUTE_MEDUSA_EAGLE_SPECULATIVE_TREE_VERIFICATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("draft_depth_k", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
    ParamQudtBoundsSpec::bounded_f64("accept_prob_alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 0.999_f64),
    ParamQudtBoundsSpec::bounded_f64("draft_cost_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 0.9_f64),
];
const BOUNDS_QUALIA_INFERENCE_PLAN_ACTIVE_INFERENCE_EXPECTED_FREE_ENERGY_POMDP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pragmatic_risk", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("epistemic_info_gain_nats", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("precision_gamma", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 100.0_f64),
];
const BOUNDS_QUALIA_INFERENCE_CONSOLIDATE_EPISODIC_JOURNAL_TO_SEMANTIC_Q42: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("episodic_events", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("support_min_count", "http://qudt.org/vocab/unit/M", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("contradiction_rate", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_EPISTEMICS_VERIFY_VERBATIM_SPAN_AND_CONTEXT_ENTAILMENT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("source_text", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("quoted_span", "http://qudt.org/vocab/unit/SEC"),
];
const BOUNDS_QUALIA_EPISTEMICS_FUSE_JOSANG_SUBJECTIVE_LOGIC_DEPENDENT_SOURCES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("b1", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("d1", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("b2", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("d2", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("base_rate", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_EPISTEMICS_TRACE_VIM_GUM_METROLOGICAL_CALIBRATION_UNCERTAINTY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("measured_val", "http://qudt.org/vocab/unit/UNITLESS", -1000000000000.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("type_a_sd", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("type_b_halfwidth", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("coverage_k", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 5.0_f64),
];
const BOUNDS_QUALIA_EPISTEMICS_STRESS_TEST_PREMISE_FRAGILITY_AND_ABDUCTIVE_HYPOTHESES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("supporting_paths", "http://qudt.org/vocab/unit/PA", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("premise_reliability", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 0.9999_f64),
];
const BOUNDS_QUALIA_Q42_QUERY_BITEMPORAL_VALID_AND_TRANSACTION_TIME_SLICE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("valid_at_unix", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4102444800.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tx_as_of_unix", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4102444800.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vault_records", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000000.0_f64),
];
const BOUNDS_QUALIA_Q42_INDEX_4D_HILBERT_RTREE_SPATIOTEMPORAL_NQUINS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("x_cell", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("y_cell", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("z_cell", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("t_cell", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 65535.0_f64),
];
const BOUNDS_QUALIA_Q42_COMPACT_AND_REKEY_Q42LEX_V4_DICTIONARY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_terms", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("orphan_terms", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("avg_term_bytes", "http://qudt.org/vocab/unit/BYTE", 4.0_f64, 4096.0_f64),
];
const BOUNDS_QUALIA_Q42_THREE_WAY_MERGE_NAMED_GRAPHS_WITH_SEMANTIC_CONFLICT_AST: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("base_triples", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("branch_a_adds", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("branch_b_adds", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("disjoint_conflicts", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_GRAPH_MINE_VF3_SUBGRAPH_ISOMORPHISM_AND_FREQUENT_MOTIFS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("observed_motif_count", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("null_mean", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("null_sd", "http://qudt.org/vocab/unit/SEC", 1e-06_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_GRAPH_ANALYZE_LINK_STREAMS_AND_TEMPORAL_COMMUNITY_EVOLUTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("internal_edge_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("expected_random_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("resolution_gamma", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 20.0_f64),
];
const BOUNDS_QUALIA_GRAPH_CANONICALIZE_RDFC10_AND_SELECTIVE_MERKLE_PROOF: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_nquads", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("disclosed_subset", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_GRAPH_COMPUTE_SPECTRAL_LAPLACIAN_ALIGNMENT_AND_GED: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fiedler_a", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fiedler_b", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vertex_edits", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("edge_edits", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_LINGUISTICS_TRANSDUCE_FINITE_STATE_MORPHOLOGY_AND_POLYSYNTHETIC_GLOSS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("utterance", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("morpheme_delimiter", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_LINGUISTICS_PARSE_UNIVERSAL_DEPENDENCIES_AND_SEMANTIC_ROLE_FRAMES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("sentence", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_LINGUISTICS_RECONSTRUCT_DIACHRONIC_SOUND_LAWS_AND_COGNATE_PHYLOGENY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("shared_cognates", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("swadesh_list_size", "http://qudt.org/vocab/unit/SEC", 10.0_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("retention_rate_per_kyr", "http://qudt.org/vocab/unit/UNITLESS", 0.5_f64, 0.99_f64),
];
const BOUNDS_QUALIA_LINGUISTICS_RESOLVE_COREFERENCE_CHAINS_AND_RHETORICAL_STRUCTURE_RST: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mention_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("entity_clusters", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("edu_segments", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_NARRATIVE_DIRECT_DRAMATIC_TENSION_ARC_AND_SOCIAL_PHYSICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("current_tension", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_tension", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("story_progress", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_NARRATIVE_MAINTAIN_EPISTEMIC_NPC_BELIEF_AND_RUMOR_PROPAGATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("population_n", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("initial_witnesses", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("contact_rate", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 500.0_f64),
];
const BOUNDS_QUALIA_NARRATIVE_VERIFY_PROCEDURAL_QUEST_AND_MYSTERY_CLUE_SOLVABILITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("conclusions_count", "http://qudt.org/vocab/unit/MOL-PER-M3", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clues_per_conclusion", "http://qudt.org/vocab/unit/MOL-PER-M3", 0.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("softlock_cycles", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_NARRATIVE_INDEX_COMPARATIVE_FOLKLORE_NARRATOLOGICAL_MOTIFS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("propp_functions", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 31.0_f64),
    ParamQudtBoundsSpec::unit_only("cultural_protocol_checked", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_POET_REFACTOR_RHETORICAL_OUTLINE_AND_WEAVE_LIVE_EVIDENCE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("claims_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cited_claims_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("genre_profile", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_POET_COMPILE_LITERATE_VIBE_NOTEBOOK_TO_REPRODUCIBLE_PAPER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("code_cells", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("figure_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("table_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_POET_ADAPT_WORKSPACE_DENSITY_TO_SANCTUARY_COGNITIVE_LOAD: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cognitive_load_index", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("base_panes", "http://qudt.org/vocab/unit/PA", 1.0_f64, 24.0_f64),
];
const BOUNDS_QUALIA_POET_BRANCH_AND_NAVIGATE_SEMANTIC_UNDO_PROVENANCE_DAG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("commit_nodes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("branch_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cherry_picks", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_VIBE_TYPECHECK_QUDT_DIMENSIONS_LINEAR_HANDLES_AND_EFFECTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lhs_len_exp", "http://qudt.org/vocab/unit/UNITLESS", -8.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rhs_len_exp", "http://qudt.org/vocab/unit/UNITLESS", -8.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("lhs_time_exp", "http://qudt.org/vocab/unit/SEC", -8.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rhs_time_exp", "http://qudt.org/vocab/unit/SEC", -8.0_f64, 8.0_f64),
    ParamQudtBoundsSpec::bounded_f64("effect_mask_allowed", "http://qudt.org/vocab/unit/M", 0.0_f64, 65535.0_f64),
    ParamQudtBoundsSpec::bounded_f64("effect_mask_used", "http://qudt.org/vocab/unit/M", 0.0_f64, 65535.0_f64),
];
const BOUNDS_QUALIA_VIBE_SUPEROPTIMIZE_VBC_PIPELINE_AND_BOUND_WCET_MEMORY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_ops", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fused_ops", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("peak_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0_f64, 44040192.0_f64),
];
const BOUNDS_QUALIA_VIBE_ROUNDTRIP_VISUAL_NODEGRAPH_AND_FORMATTED_VIBESCRIPT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("node_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("wire_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 500000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("comment_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_VIBE_MIGRATE_DEPRECATED_MORPHISM_CALLS_AND_VERIFY_REPLAY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("legacy_calls_found", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("migrated_calls", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("replay_max_ulp", "http://qudt.org/vocab/unit/M", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_VISION_TRACK_3D_MULTI_OBJECT_KALMAN_HUNGARIAN_REID: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("prior_pos_m", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("meas_pos_m", "http://qudt.org/vocab/unit/M", -1000000.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("prior_var", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("meas_var", "http://qudt.org/vocab/unit/UNITLESS", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0001_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vel_m_s", "http://qudt.org/vocab/unit/M", -10000.0_f64, 10000.0_f64),
];
const BOUNDS_QUALIA_VISION_RECONSTRUCT_PHOTOMETRIC_STEREO_AND_DEFLECTOMETRY_NORMALS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("i_left", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("i_right", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
    ParamQudtBoundsSpec::bounded_f64("i_top", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10.0_f64),
];
const BOUNDS_QUALIA_VISION_ESTIMATE_MONOCULAR_METRIC_DEPTH_AND_SURFACE_NORMALS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("focal_px", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 50000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("baseline_m", "http://qudt.org/vocab/unit/M", 0.0001_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("disparity_px", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 10000.0_f64),
];
const BOUNDS_QUALIA_VISION_CALIBRATE_MULTI_CAMERA_CHARUCO_AND_EXTRINSIC_RIG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("camera_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("corner_observations", "http://qudt.org/vocab/unit/UNITLESS", 12.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rms_reproj_px", "http://qudt.org/vocab/unit/UNITLESS", 0.001_f64, 50.0_f64),
];
const BOUNDS_HYPERMEDIA_IMAGE_RECOGNIZE_MULTILINGUAL_OCR_TABLES_AND_MATH_FORMULAS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dpi", "http://qudt.org/vocab/unit/UNITLESS", 72.0_f64, 2400.0_f64),
    ParamQudtBoundsSpec::bounded_f64("text_blocks", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("table_cells", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::unit_only("script_hint", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_HYPERMEDIA_IMAGE_SEGMENT_PANOPTIC_INSTANCE_AND_INTERACTIVE_PROMPT_MASKS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("height_px", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 16384.0_f64),
    ParamQudtBoundsSpec::bounded_f64("prompt_points", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
];
const BOUNDS_HYPERMEDIA_IMAGE_COMPUTE_MORPHOLOGICAL_WATERSHED_GRANULOMETRY_AND_SKELETON: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("marker_seeds", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_grain_radius_px", "http://qudt.org/vocab/unit/UNITLESS", 0.5_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("skeleton_branch_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_IMAGE_REGISTER_MULTIMODAL_MEDICAL_SATELLITE_DEFORMABLE_BSPLINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_mi_bits", "http://qudt.org/vocab/unit/M", 0.0_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("final_mi_bits", "http://qudt.org/vocab/unit/M", 0.0_f64, 20.0_f64),
    ParamQudtBoundsSpec::bounded_f64("min_jacobian_det", "http://qudt.org/vocab/unit/N-M", -10.0_f64, 10.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_FUSE_AND_TILE_WGSL_SPIRV_COMPUTE_DAG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("flops", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1e+18_f64),
    ParamQudtBoundsSpec::bounded_f64("bytes_moved", "http://qudt.org/vocab/unit/M", 1.0_f64, 1e+18_f64),
    ParamQudtBoundsSpec::bounded_f64("tile_k", "http://qudt.org/vocab/unit/UNITLESS", 4.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sram_bytes", "http://qudt.org/vocab/unit/BYTE", 1024.0_f64, 1048576.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_EMULATE_BIT_EXACT_CROSS_VENDOR_DETERMINISTIC_FP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("a", "http://qudt.org/vocab/unit/UNITLESS", -1e+100_f64, 1e+100_f64),
    ParamQudtBoundsSpec::bounded_f64("b", "http://qudt.org/vocab/unit/UNITLESS", -1e+100_f64, 1e+100_f64),
    ParamQudtBoundsSpec::bounded_f64("c", "http://qudt.org/vocab/unit/UNITLESS", -1e+100_f64, 1e+100_f64),
];
const BOUNDS_QUALIA_COMPUTE_FUZZ_DIFFERENTIAL_CPU_GPU_NPU_EQUIVALENCE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cpu_val", "http://qudt.org/vocab/unit/UNITLESS", -1e+100_f64, 1e+100_f64),
    ParamQudtBoundsSpec::bounded_f64("gpu_val", "http://qudt.org/vocab/unit/UNITLESS", -1e+100_f64, 1e+100_f64),
    ParamQudtBoundsSpec::bounded_f64("max_allowed_ulp", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_SCHEDULE_OUT_OF_CORE_NVME_VRAM_TILE_STREAMING: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dataset_gib", "http://qudt.org/vocab/unit/BYTE", 0.01_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("vram_budget_gib", "http://qudt.org/vocab/unit/BYTE", 0.25_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("nvme_gb_s", "http://qudt.org/vocab/unit/SEC", 0.1_f64, 200.0_f64),
];
const BOUNDS_QUALIA_AI_TRACE_MECHANISTIC_SAE_ATTRIBUTION_CIRCUITS_AND_STEER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sae_dict_size", "http://qudt.org/vocab/unit/SEC", 64.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("active_l0_features", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("clamp_strength", "http://qudt.org/vocab/unit/SEC", -10.0_f64, 10.0_f64),
];
const BOUNDS_QUALIA_AI_FINETUNE_LOCAL_LORA_DORA_UNDER_RENYI_DP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lora_rank", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("model_dim", "http://qudt.org/vocab/unit/UNITLESS", 64.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("noise_multiplier_sigma", "http://qudt.org/vocab/unit/M", 0.1_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("delta", "http://qudt.org/vocab/unit/UNITLESS", 1e-12_f64, 0.1_f64),
];
const BOUNDS_QUALIA_AI_AUDIT_CANARY_MEMORIZATION_AND_SUBGROUP_CALIBRATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("canary_rank", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("space_size", "http://qudt.org/vocab/unit/SEC", 10.0_f64, 1e+18_f64),
    ParamQudtBoundsSpec::bounded_f64("bin_conf", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bin_acc", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_AI_CURATE_DEDUPLICATE_AND_VALUE_TRAINING_COMMONS_SHAPLEY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_shards", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duplicate_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.99_f64),
    ParamQudtBoundsSpec::bounded_f64("validation_gain", "http://qudt.org/vocab/unit/UNITLESS", -1.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("contributor_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_GOVERNANCE_AUDIT_INFORMATICS_FIDUCIARY_LOYALTY_CARE_CONFIDENTIALITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("undisclosed_conflicts", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::unit_only("sanctuary_consent_present", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("data_minimization_pass", "http://qudt.org/vocab/unit/M"),
];
const BOUNDS_QUALIA_GOVERNANCE_TALLY_DELIBERATIVE_QUADRATIC_RANKED_AND_CONVICTION_VOTES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ballots_cast", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("eligible_members", "http://qudt.org/vocab/unit/M", 1.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("quorum_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("credits_spent", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_GOVERNANCE_ENFORCE_INDIGENOUS_CARE_TK_BC_SEASONAL_AND_KINSHIP_PROTOCOLS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("tk_label", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("seasonal_window_open", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("custodian_authorized", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_GOVERNANCE_RECONCILE_MULTIJURISDICTIONAL_REGULATORY_AND_SAFETY_GATES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("required_gates", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("satisfied_gates", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("jurisdictions", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 250.0_f64),
];
const BOUNDS_QUALIA_RIGHTS_COMPUTE_UDHR27_DERIVATIVE_LINEAGE_ROYALTY_WATERFALL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("inflow_units", "http://qudt.org/vocab/unit/CD-PER-M2", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("author_share", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("commons_pool_share", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::unit_only("human_rights_no_charge", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_RIGHTS_EVALUATE_PURPOSE_TIME_EMBODIMENT_SCOPED_USAGE_GRANTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("quota_remaining", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("requested_units", "http://qudt.org/vocab/unit/CD-PER-M2", 1.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::unit_only("commercial_use", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("commercial_authorized", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_RIGHTS_SOLVE_TRANSITIVE_LICENSE_ALGEBRA_COMPATIBILITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("inbound_license", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("outbound_license", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_RIGHTS_NOTARIZE_PRIOR_ART_AND_COUNTER_MISAPPROPRIATION_DOSSIER: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("original_timestamp_unix", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4102444800.0_f64),
    ParamQudtBoundsSpec::bounded_f64("disputed_timestamp_unix", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 4102444800.0_f64),
    ParamQudtBoundsSpec::bounded_f64("structural_similarity", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_ALLOCATE_ROCHDALE_PATRONAGE_DIVIDENDS_AND_CAPITAL_ACCOUNTS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("net_surplus", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reserve_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("member_patronage_ratio", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_ORCHESTRATE_ESCROW_MILESTONE_AND_BILL_OF_LADING_CHAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("escrow_total", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("milestones_verified", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("milestones_total", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_MATCH_COMMONS_STEWARDSHIP_BOUNTIES_AND_PEER_REVIEW: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tasks_open", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reviewers_available", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("conflict_edges", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_CLEAR_MULTILATERAL_MUTUAL_CREDIT_CYCLES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ob_ab", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ob_bc", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ob_ca", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_ECONOMICS_SOLVE_MULTIREGIONAL_LEONTIEF_EXERGY_MATERIAL_FOOTPRINT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tech_coeff_a", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.95_f64),
    ParamQudtBoundsSpec::bounded_f64("final_demand_y", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("co2_kg_per_unit", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_ECONOMICS_CLEAR_VCG_COMBINATORIAL_AND_DOUBLE_AUCTION_MARKETS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("top_bid", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("second_bid", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reserve_price", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_ECONOMICS_STEP_STOCK_FLOW_CONSISTENT_ECOLOGICAL_MACROECONOMICS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("household_deposits", "http://qudt.org/vocab/unit/UNITLESS", -1000000000000.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("firm_loans", "http://qudt.org/vocab/unit/UNITLESS", -1000000000000.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("public_treasury", "http://qudt.org/vocab/unit/UNITLESS", -1000000000000.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_ECONOMICS_EVALUATE_MUTUAL_AID_ACTUARIAL_RUIN_AND_REINSURANCE_POOL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_reserve_u", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("safety_loading_theta", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 5.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mean_claim_mu", "http://qudt.org/vocab/unit/M", 1.0_f64, 10000000000.0_f64),
];
const BOUNDS_QUALIA_PRIVACY_ANONYMIZE_VOICE_TIMBRE_GAIT_SKELETON_AND_3D_LIDAR: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("formant_shift_ratio", "http://qudt.org/vocab/unit/SEC", 0.7_f64, 1.5_f64),
    ParamQudtBoundsSpec::bounded_f64("gait_jitter_m", "http://qudt.org/vocab/unit/M", 0.0_f64, 0.5_f64),
    ParamQudtBoundsSpec::bounded_f64("lidar_voxel_m", "http://qudt.org/vocab/unit/M", 0.005_f64, 1.0_f64),
];
const BOUNDS_QUALIA_PRIVACY_CLOAK_SPATIOTEMPORAL_TRAJECTORIES_AND_TABULAR_K_ANONYMITY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("min_class_size_k", "http://qudt.org/vocab/unit/SEC", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("l_diversity", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("t_closeness", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0_f64),
];
const BOUNDS_QUALIA_PRIVACY_PRESENT_UNLINKABLE_SELECTIVE_DISCLOSURE_CREDENTIAL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_claims", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("disclosed_claims", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("nonce_bits", "http://qudt.org/vocab/unit/UNITLESS", 128.0_f64, 512.0_f64),
];
const BOUNDS_QUALIA_PRIVACY_AUDIT_SANCTUARY_INFORMATION_FLOW_TAINT_AND_EXFILTRATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sanctuary_sources", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("external_sinks", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("unconsented_flows", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_RATCHET_PQ_MLS_TREEKEM_GROUP_SESSION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("member_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("current_epoch", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_EXECUTE_THRESHOLD_FROST_AND_PQ_MULTISIG_CEREMONY: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("threshold_t", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("total_signers_n", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1024.0_f64),
    ParamQudtBoundsSpec::bounded_f64("shares_collected", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1024.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_QUERY_PRIVATE_INFORMATION_RETRIEVAL_PIR_COMMONS_INDEX: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("db_records", "http://qudt.org/vocab/unit/UNITLESS", 16.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("record_bytes", "http://qudt.org/vocab/unit/BYTE", 8.0_f64, 65536.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ring_dim_n", "http://qudt.org/vocab/unit/UNITLESS", 512.0_f64, 16384.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_VERIFY_MERKLE_TRANSPARENCY_GOSSIP_AND_INCLUSION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tree_size_old", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("tree_size_new", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("inclusion_hashes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 64.0_f64),
];
const BOUNDS_QUALIA_PROVENANCE_SEAL_CAPTURE_SENSOR_C2PA_QECP_BIRTH_CERTIFICATE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("sensor_kind", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("hardware_attested", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("geotime_optout", "http://qudt.org/vocab/unit/SEC"),
];
const BOUNDS_QUALIA_PROVENANCE_FINGERPRINT_ROBUST_3D_MESH_AUDIO_VIDEO_PERCEPTUAL_HASH: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hamming_bits_diff", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 256.0_f64),
    ParamQudtBoundsSpec::bounded_f64("threshold_bits", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 128.0_f64),
];
const BOUNDS_QUALIA_PROVENANCE_VERIFY_EPCIS_SUPPLY_CHAIN_CUSTODY_AND_COLD_CHAIN: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("max_temp_c", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("upper_limit_c", "http://qudt.org/vocab/unit/UNITLESS", -100.0_f64, 100.0_f64),
    ParamQudtBoundsSpec::bounded_f64("custody_hops", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::unit_only("puf_verified", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_PROVENANCE_ATTEST_REPRODUCIBLE_HERMETIC_BUILD_SLSA: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("build_a_matches_b", "http://qudt.org/vocab/unit/M"),
    ParamQudtBoundsSpec::bounded_f64("slsa_level", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 4.0_f64),
    ParamQudtBoundsSpec::unit_only("network_isolated", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_ACCESSIBILITY_SONIFY_3D_OPENWORLD_ECHOLOCATION_AND_NAV_BEACONS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_dist_m", "http://qudt.org/vocab/unit/M", 0.1_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/UNITLESS", -180.0_f64, 180.0_f64),
    ParamQudtBoundsSpec::bounded_f64("sound_speed_m_s", "http://qudt.org/vocab/unit/M", 300.0_f64, 400.0_f64),
];
const BOUNDS_QUALIA_ACCESSIBILITY_TRANSLATE_SIGN_LANGUAGE_POSE_GLOSS_SIGML_BIDIRECTIONAL: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("sign_variant", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("gloss_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", 24.0_f64, 120.0_f64),
];
const BOUNDS_QUALIA_ACCESSIBILITY_DRIVE_GAZE_DWELL_SWITCH_SCAN_AND_SIP_PUFF_INPUT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dwell_ms", "http://qudt.org/vocab/unit/M", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("threshold_ms", "http://qudt.org/vocab/unit/M", 50.0_f64, 5000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("candidate_actions", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1024.0_f64),
];
const BOUNDS_QUALIA_ACCESSIBILITY_MODULATE_NEURODIVERGENT_SENSORY_OVERLOAD_ENVELOPE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("flash_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 120.0_f64),
    ParamQudtBoundsSpec::bounded_f64("peak_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 130.0_f64),
    ParamQudtBoundsSpec::bounded_f64("max_comfort_db", "http://qudt.org/vocab/unit/UNITLESS", 20.0_f64, 100.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_CHUNK_FASTCDC_DEDUPLICATE_ACROSS_HMC_CATALOG: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_bytes", "http://qudt.org/vocab/unit/BYTE", 1024.0_f64, 1000000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("avg_chunk_kb", "http://qudt.org/vocab/unit/BYTE", 4.0_f64, 4096.0_f64),
    ParamQudtBoundsSpec::bounded_f64("overlap_fraction", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 0.99_f64),
];
const BOUNDS_QUALIA_CONTAINER_MUX_PROGRESSIVE_SALIENCE_FOVEATED_HMC_STREAM: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bundle_mb", "http://qudt.org/vocab/unit/M", 0.01_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bandwidth_mbps", "http://qudt.org/vocab/unit/M", 0.1_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rtt_ms", "http://qudt.org/vocab/unit/M", 0.5_f64, 5000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_VERIFY_REFERENTIAL_CLOSURE_AND_GC_ORPHAN_CHUNKS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stored_chunks", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("reachable_chunks", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("missing_refs", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("chunk_kb", "http://qudt.org/vocab/unit/BYTE", 1.0_f64, 16384.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_TRANSCODE_OCI_FLATPAK_APPIMAGE_TO_SANDBOXED_QAP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("raw_syscalls", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("stripped_ambient_syscalls", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("page_align_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0_f64, 4096.0_f64),
];
const BOUNDS_QUALIA_NETWORK_MULTIPLEX_QUIC_WEBTRANSPORT_DATAGRAM_AND_STREAMS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("path_mtu_bytes", "http://qudt.org/vocab/unit/M", 1200.0_f64, 9000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("rtt_ms", "http://qudt.org/vocab/unit/M", 0.1_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("bottleneck_mbps", "http://qudt.org/vocab/unit/M", 0.05_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_NETWORK_ROUTE_DELAY_TOLERANT_DTN_BUSHLAND_MESH_BUNDLES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bundle_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hop_delivery_prob", "http://qudt.org/vocab/unit/UNITLESS", 0.01_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("copies_l", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 32.0_f64),
];
const BOUNDS_QUALIA_NETWORK_ROUTE_SPHINX_MIXNET_ANONYMOUS_RENDEZVOUS_QDNF: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mix_hops", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 16.0_f64),
    ParamQudtBoundsSpec::bounded_f64("anonymity_set_n", "http://qudt.org/vocab/unit/SEC", 2.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("cover_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.01_f64, 1000.0_f64),
];
const BOUNDS_QUALIA_NETWORK_DISSEMINATE_PLUMTREE_GEOGRAPHIC_PUBSUB_GOSSIP: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("peer_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("fanout_k", "http://qudt.org/vocab/unit/UNITLESS", 2.0_f64, 64.0_f64),
];
const BOUNDS_QUALIA_ANVIL_ATTEST_PKVM_SEV_CCA_HARDWARE_ROOT_AND_SEAL_KEYS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("tee_platform", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("rim_measurement_match", "http://qudt.org/vocab/unit/M"),
    ParamQudtBoundsSpec::bounded_f64("rollback_counter", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_ANVIL_SCHEDULE_DVFS_THERMAL_BATTERY_HETEROGENEOUS_COMPUTE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("base_freq_ghz", "http://qudt.org/vocab/unit/HZ", 0.2_f64, 6.5_f64),
    ParamQudtBoundsSpec::bounded_f64("scale_factor", "http://qudt.org/vocab/unit/UNITLESS", 0.25_f64, 1.5_f64),
    ParamQudtBoundsSpec::bounded_f64("base_power_w", "http://qudt.org/vocab/unit/UNITLESS", 0.1_f64, 500.0_f64),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.001_f64, 86400.0_f64),
];
const BOUNDS_QUALIA_ANVIL_VERIFY_CONSTANT_TIME_SIDECHANNEL_AND_DMA_IOMMU_ISOLATION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("secret_dependent_branches", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("secret_table_lookups", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000.0_f64),
    ParamQudtBoundsSpec::unit_only("iommu_dma_isolated", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_ANVIL_BRIDGE_CAPABILITY_GATED_GPIO_I2C_CAN_SDR_PERIPHERALS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("bus_protocol", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::unit_only("capability_valid", "http://qudt.org/vocab/unit/UNITLESS"),
    ParamQudtBoundsSpec::bounded_f64("watchdog_ms", "http://qudt.org/vocab/unit/M", 1.0_f64, 60000.0_f64),
];
const BOUNDS_QUALIA_STORAGE_MANAGE_NVME_ZNS_APPEND_LOG_AND_ZERO_GC_COMPACTION: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("host_write_gib", "http://qudt.org/vocab/unit/BYTE", 0.01_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("device_write_gib", "http://qudt.org/vocab/unit/BYTE", 0.01_f64, 1000000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("zone_size_mib", "http://qudt.org/vocab/unit/M", 16.0_f64, 65536.0_f64),
];
const BOUNDS_QUALIA_STORAGE_SHARD_REED_SOLOMON_AND_REGENERATING_ERASURE_CODES: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("data_shards_k", "http://qudt.org/vocab/unit/SEC", 2.0_f64, 128.0_f64),
    ParamQudtBoundsSpec::bounded_f64("parity_shards_m", "http://qudt.org/vocab/unit/M", 1.0_f64, 64.0_f64),
    ParamQudtBoundsSpec::bounded_f64("payload_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_STORAGE_SCRUB_BLAKE3_BAO_MERKLE_TREE_AND_SELF_HEAL_BITROT: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("extents_scrubbed", "http://qudt.org/vocab/unit/SEC", 1.0_f64, 100000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("corrupted_extents", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::unit_only("parity_available", "http://qudt.org/vocab/unit/UNITLESS"),
];
const BOUNDS_QUALIA_STORAGE_PACK_SELF_DESCRIBING_OPTICAL_M_DISC_TAPE_CENTURY_ARCHIVE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("archive_gib", "http://qudt.org/vocab/unit/BYTE", 0.001_f64, 10000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("ecc_redundancy_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.05_f64, 1.0_f64),
    ParamQudtBoundsSpec::bounded_f64("target_years", "http://qudt.org/vocab/unit/UNITLESS", 10.0_f64, 10000.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_MAP_CROSS_STANDARD_GIS_BIM_CAD_DCC_BATCH_PIPELINE: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("source_files", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("mapped_attributes", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("total_attributes", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_NORMALIZE_LIBRARY_OF_CONGRESS_PRESERVATION_FORMATS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::unit_only("source_mime", "http://qudt.org/vocab/unit/M"),
    ParamQudtBoundsSpec::bounded_f64("asset_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_TRANSCODE_JUPYTER_QUARTO_RMARKDOWN_TO_POET_HMC: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("markdown_cells", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("code_cells", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("embedded_figures", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 100000.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_CERTIFY_ROUNDTRIP_SEMANTIC_AND_GEOMETRIC_LOSS_BOUND: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hausdorff_err_mm", "http://qudt.org/vocab/unit/MilliM", 0.0_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("hausdorff_tol_mm", "http://qudt.org/vocab/unit/MilliM", 1e-06_f64, 1000000.0_f64),
    ParamQudtBoundsSpec::bounded_f64("semantic_triples_lost", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 10000000.0_f64),
];

const BOUNDS_QUALIA_BIOSPHERE_STEP_ARTHROPOD_GAIT_AND_CUTICLE_EMF: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("gait_cycle", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("stride_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("step_height_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("thorax_elevation_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("upper_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lower_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("substrate_height_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("terrain_normal", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("thin_film_thickness_nm", "http://qudt.org/vocab/unit/NanoM", 0.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("chitin_ior", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("melanin_absorption", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("micro_setae_roughness", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("view_dir", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("joint_angle_rad", "http://qudt.org/vocab/unit/RAD", -100.0_f64, 100.0_f64),
];
const BOUNDS_QUALIA_ANATOMY_ADMIT_SKL2_ENTHESIS_AND_LINEAGE_WEIGHTS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("joint_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("triangle_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bind_motors", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pulley_glide_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("raw_weights", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_WELD_MULTIBRANCH_SDF_COLLAR_JUNCTION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("parent_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("parent_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("child_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("child_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("child_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("insertion_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("collar_blend_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("collar_segments", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pipe_exponent", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tip_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_GROW_MYCELIUM_ANASTOMOSIS_AND_BIOLUMINESCENCE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("guild", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("step_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("influence_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_lux_factor", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bioluminescence_intensity", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("initial_modulus_gpa", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("substrate_moisture", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("temperature_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("colonization_years", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_STEP_SLIME_MOLD_SPLASH_CUP_AND_LICHEN: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("relax_iters", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("raindrop_impact_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_stem_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("grid_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dx_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_HYDROMETEOR_ICING_AND_NAKAYA_SNOW: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dew_point_c", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_skin_temp_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rainfall_rate_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("snowfall_swe_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fog_lwc_g_m3", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wind_velocity_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("freezing_degree_days", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("snowpack_age_hours", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_normal", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("edge_curvature", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("branch_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("canopy_lai", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("exposure_hours", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_OROGRAPHIC_WIND_AND_CANOPY_FSI: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("free_stream_wind_10m", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("air_density_kg_m3", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("query_pos_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("terrain_elevation_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("terrain_slope_gradient", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ridge_crest_prominence_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ridge_half_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_normal", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("frontal_area_m2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("vogel_exponent", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("branch_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("basal_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cryo_line_load_n_per_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("time_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fauna_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
];
const BOUNDS_QUALIA_ENVIRONMENT_COUPLE_HYDRO_CAPILLARY_INTERTIDAL_AND_WAKES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("water_depth_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bed_slope_vector", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("manning_roughness_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("riparian_root_density", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("obstacle_diameter_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("porous_material", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("current_saturation", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("height_above_waterline_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rainfall_throughfall_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("solar_irradiance_w_m2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fluid_shear_pa", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_ATMO_ELECTRICITY_AEOLIAN_AND_HALOS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sun_dir", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("view_dir", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ozone_dobson_units", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_temp_2m_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_rh", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("e_field_v_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wind_u_star_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("grain_d50_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_dz_k_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_STEP_PYRO_BOTANY_SEROTINY_AND_PYROCUMULUS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("fireline_intensity_kw_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("crown_base_height_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("foliar_moisture_pct", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_temp_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("in_stand_wind_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bark_thickness_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bark_type", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rh_delta", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_STEP_PEDOLOGY_THIXOTROPY_CRACKS_AND_BIOTURBATION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("foot_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sink_depth_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lift_velocity_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("vent_fraction", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cyclic_csr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sat_effective", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("evap_flux_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bioturbation_species", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_STEP_FAUNA_CPG_RESPIRATION_LWIR_AND_MAGNETORECEPTION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("gait", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("phase_01", "http://qudt.org/vocab/unit/RAD", -100.0_f64, 100.0_f64),
            ParamQudtBoundsSpec::bounded_f64("forward_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("hip_height_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_friction_mu", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_temp_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_rh", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rf_b1_nt", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("receptor_modality", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_STEP_ECOLOGICAL_TRAMPLING_EPIZOOCHORY_AND_HORIZONS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("trampling_passes", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_rh", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("soil_psi_mpa", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("leaf_temp_k", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("par_umol_m2_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cdom_a412_m_inv", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("incidence_angle_rad", "http://qudt.org/vocab/unit/RAD", -100.0_f64, 100.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sand_shear_impulse", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_BIOSPHERE_COMPILE_TAXA_CATALOG_AND_HOLOSONIC_SECTOR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("kingdom", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("hour_of_day", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wind_speed_mps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rain_rate_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_temp_c", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("distance_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dc_eff_dz_s_inv", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_PROVENANCE_COMPILE_MY_AGENTS_10D_CBLD_LINEAGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("regime", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("roi_multiplier_bps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("royalty_rate_bps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wellfair_review_passed", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("require_directory_gate", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("supply_expense_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("energy_millijoules", "http://qudt.org/vocab/unit/J", 0.0_f64, 1e+30_f64),
            ParamQudtBoundsSpec::bounded_f64("compute_seconds", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("qar_digest", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("qar_expense_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("qar_employed", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_DECODE_OGG_OPUS_AND_AAC: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("channels", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("frequency_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_DECODE_H264_AVC_AND_DNXHR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pts", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_MUX_DEMUX_MPEGTS_AND_MATROSKA_WEBM: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("video_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("video_height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("program_number", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_TRANSCODE_EDL_FCPXML_OTIO_AND_CEA_CAPTIONS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("snap_to_frames", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("resolve_overlaps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_CONSOLIDATE_FIDUCIARY_REVREC_AND_DEPRECIATION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("contract_total_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("recognition_months", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("as_of_date", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("asset_cost_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("asset_life_months", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fx_rate_e8", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("intercompany_elim_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_TRANSCODE_OFFICE_HTML_MARKDOWN_RTF_XLSX: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("work_units", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0e9_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_IMPORT_XCF_OPENRASTER_AND_AFFINITY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_INGEST_ADSB_AIS_FILEGDB_MIF_AND_MVT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("tile_z", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tile_x", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tile_y", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_PROCESS_PDF_ACROFORM_XFDF_AND_PADES_SIGN: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("flatten", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("reason", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("unembedded_font_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_AUDIT_BIBLIOGRAPHY_AND_TEX_REVIEW_PROPOSALS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("suggestion_exact", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("suggestion_replace", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("log_message", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("snippet_trigger", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_ANIMATE_DECK_MORPH_AND_SHOW_TIMELINE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("slide_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("slide_height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("progress_t", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("link_url", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_RENDER_PDC_DAW_SESSION_VBAP_AND_AIFF: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tempo_bpm", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("block_samples", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("plugin_latency_samples", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("elevation_deg", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("frequency_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("scratch_pattern", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_RECONSTRUCT_RF_CSI_DENSEPOSE_AND_FALL: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("carrier_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sampling_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("subject_x_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("subject_y_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("subject_z_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("peak_velocity_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("motion_energy", "http://qudt.org/vocab/unit/J", 0.0_f64, 1e+30_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DISTORT_RESAMPLE_AND_QUANTIZE_32F: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("image", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("warp", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("filter", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("seam_carve_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("quantize_colors", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dither", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_RECOGNIZE_GESTURES_AND_SHAPE_BUILDER_PLANAR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("simplify_tolerance", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("overlap_offset", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("mosaic_cols", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("mosaic_rows", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RENDER_VECTOR_GPU_HYBRID_AND_PROFILE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("backend", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("shape_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tile_size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_PREVIEW_BOUNDED_PCM_AND_PIXEL_SURFACE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("image", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("max_duration_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("max_peak_dbfs", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_PACK_AND_VERIFY_QAP_PACKAGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("entry_align_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_ARCHIVE_AND_PRUNE_BITEMPORAL_QAR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("original_created_at_unix", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 4100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("original_modified_at_unix", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 4100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sanctuary_ingested_at_unix", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 4100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("archived_superseded_at_unix", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 4100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_NETWORK_SEAL_AND_VERIFY_QNF_EVIDENCE_BUNDLE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("route_hop_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_BACKUP_AND_RESTORE_SHAMIR_Q42J: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("threshold_k", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("total_shares_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("transaction_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_COMPILE_HCF_AND_YAML_LD_Q42: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("lamport_clock", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_VIBE_VALIDATE_QUDT_BOUNDS_AND_REVERSIBILITY_SIDECAR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("category_filter", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("require_all_parity", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_ENCAPSULATE_XWING_MLKEM768_AND_SIGN_MLDSA87: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("security_bits", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("session_domain", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_SEAL_ANTI_COERCION_VAULT_V2: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("real_passphrase", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("decoy_passphrase", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("slot_payload_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("argon2_m_cost_kib", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("argon2_t_cost", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CRYPTO_EVALUATE_BFV_HOMOMORPHIC_CIRCUIT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("operation", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lhs_slots", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rhs_slots", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("poly_modulus_degree", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_GOVERNANCE_VALIDATE_TRIAD_AND_RELATIONAL_DIRECTORY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("declared_rdf_type", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_ECONOMICS_METER_FIVE_ORTHOGONAL_USAGE_AND_SIX_CURRENCIES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("energy_joules", "http://qudt.org/vocab/unit/J", 0.0_f64, 1e+30_f64),
            ParamQudtBoundsSpec::bounded_f64("time_seconds", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("typed_compute_ops", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("byte_time_byte_sec", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("net_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("historical_effort_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("equipment_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("disbursed_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_COOPERATIVE_SETTLE_FIVE_RAIL_WALLET_AND_ISO20022: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("amount_cents", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("quorum_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("quorum_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("approvals_collected", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_POET_PROJECT_THOUGHTWARE_GALAXY_AND_UTF_LEXICON: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("concepts", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("poincare_curvature", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_WELLFAIR_MODEL_MATERNAL_FETAL_DYAD_AND_BIRTH_RECORD: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("gestational_age_days", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("trimester", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("emit_birth_record", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("birth_date", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_WELLFAIR_COMPILE_VISIBLE_HUMAN_17SYSTEM_ATLAS_10D: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("stature_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("selected_systems", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sdfb_brick_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_VISION_EXTRACT_CONSENT_GATED_RPPG_EVM_AND_PAD: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("consent_active", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fps_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sample_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("simulated_pulse_bpm", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("evm_gain", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pad_nir_reflectance_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_GOVERNANCE_ENFORCE_DOM_AX1_INTENTECO_POIESIS_DOSSIER: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("domain_org", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bio_derived_material_lineage", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("populated_rows", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("layers", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_COMPILE_P64_MOE_AND_DELTANET_CARTRIDGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("n_layer", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("n_embd", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("n_head", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("expert_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ssm_state_size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ssm_conv_kernel", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("page_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LAYOUT_COMPILE_AETHER_HOLO_GLYPH_AND_HUD_256: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("ui_node_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("holo_glyph_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("route_ring", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("standpoint", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_COMPUTE_ORCHESTRATE_COLAB_BURST_QUARANTINE_WAVE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("routine", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sanctuary_tainted", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("replay_abs_tol", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("observed_replay_delta", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LOCUS_IMPORT_SVG_TO_LOCUS_AND_GRADIENT_TREE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("tolerance_px", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_DECOMPILE_10D_TO_WORKSPACE_HANDLES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("max_ring_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("require_holo_v2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_GEODESY_DECOMPILE_M64_TO_HEIGHTFIELD_AND_STRATA: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("grid_width", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("grid_height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_DECOMPILE_EMF_TO_FIELD_AND_DIPOLES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("standpoint", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("brick_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dipole_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_DECODE_QAC_AND_FLAC_TO_MULTICHANNEL: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("channels", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CONTAINER_UNPACK_HMC_AND_APPLY_DELTA: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("base_hmc", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("expected_base_sha256", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rollback_on_mismatch", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_IMPORT_LOTTIE_AND_RETARGET_VECTOR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("bezier_subdivisions", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_DECOMPILE_MATERIALX_AND_OPENPBR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("work_units", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0e9_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_IMPORT_URDF_SDF_AND_3MF: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("work_units", "http://qudt.org/vocab/unit/UNITLESS", 0.0_f64, 1.0e9_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_IMPORT_IFC4X3_BIM_TO_10D: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("apply_opening_csg", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_INVERT_LUT_AND_FIT_COLOR_PROFILE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("lut_size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("gamma_power", "http://qudt.org/vocab/unit/W", 0.0_f64, 1e+20_f64),
            ParamQudtBoundsSpec::bounded_f64("contrast_gain", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("delta_e2000_max", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("emit_icc_v4", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_DECOMPILE_DOCX_PPTX_AND_PDF_TABLES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("column_gutter_px", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CATEGORY_COMPUTE_10D_GTOP_PUSHOUT_AND_MULTISCALE_KAN: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("fine_scale_layer", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("coarse_scale_layer", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("gtop_cells_left", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("gtop_cells_right", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("shared_seam_cells", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fine_energy_j", "http://qudt.org/vocab/unit/J", 0.0_f64, 1e+30_f64),
];
const BOUNDS_QUALIA_LOGIC_SATURATE_RELATIONAL_EGRAPH_AND_SMT_THEORIES: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("lra_lower_bound", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lra_upper_bound", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("egraph_max_iters", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("eclass_cap", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("enode_cap", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("check_unsat", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_OPENUSD_LIVRPS_AND_ALEMBIC: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("variant_selection", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("emit_ogawa_abc", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_INTERCHANGE_ROUNDTRIP_CGNS_EXODUS_VTKHDF_SBML_AND_EDF: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("zone_or_channel_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_GERBER_X3_ODB_IPC2581_AND_AC_SPICE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("trace_clearance_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("min_clearance_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("resistor_ohm", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("capacitor_f", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ac_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("s21_mag", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_POLYPHONIC_MUSICXML_MEI_AND_SMUFL: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("emit_mei51", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_ROUNDTRIP_NURBS_STEP_AP242_PMI_BREP: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("tessellation_steps", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("center_weight", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pmi_flatness_tol_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_HYPERMEDIA_INTERCHANGE_TRANSCODE_ARROW_PARQUET_AND_DUCKDB_CUBE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("predicate_min_val", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_SOLVE_FULL_PRB_SVBRDF_AND_SDF_INVERSE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("map_size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("learning_rate", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_sdf_displacement_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("view_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_3D_AVM_FDTD_TOPOLOGY_INVERSE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("grid_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("eps_min", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("eps_max", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("filter_radius_cells", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("beta_projection", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("freq_ghz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SEPARATE_CONVOLUTIVE_ILRMA_AND_3D_RIR_INVERSE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("true_wall_absorption", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("room_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_3D_NAVIER_STOKES_AND_CONTACT_ADJOINT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("grid_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("time_steps", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("revolve_checkpoints", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("kinematic_viscosity_m2_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("friction_mu", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("normal_load_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_GEODESY_SOLVE_3D_VISCOELASTIC_FWI_TOMOGRAPHY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("grid_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("freq_low_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("freq_high_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lbfgs_iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_vp_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_OPTIMIZE_STRUCTURAL_SIMP_AND_EIGENMODE_ADJOINT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("nx", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ny", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("nz", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("volume_fraction", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("simp_penalty", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("max_overhang_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("youngs_modulus_gpa", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_INVERT_SYNTHESIZER_PATCH_AND_ARTICULATORY_TRACT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("target_f0_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_f1_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_f2_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_fm_index", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_INVERT_PROCEDURAL_GRAMMAR_AND_ALLOMETRY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("parent_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("child1_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("child2_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("crown_point_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("crown_height_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("smc_particles", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_RECONSTRUCT_5AXIS_CNC_AND_DEXEL_SWEPT_VOLUME: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("stock_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cutter_type", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_FIT_AB_INITIO_FORCEFIELD_AND_REACTION_KINETICS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("target_r0_nm", "http://qudt.org/vocab/unit/NanoM", 0.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_vmax_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_km_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_INVERT_MOTION_CAPTURE_TO_PGA_DYNAMICS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
            ParamQudtBoundsSpec::bounded_f64("segment_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("hip_angular_accel_rad_s2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("knee_angular_accel_rad_s2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ankle_angular_accel_rad_s2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("left_stance_weight", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_SURFACE_INVERSE_COOK_MATERIAL_GRAPH_PARAMS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("generations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("map_size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_3D_BOLTZMANN_SN_MC_AND_CRAM_BATEMAN: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("beam_energy_mev", "http://qudt.org/vocab/unit/J", 0.0_f64, 1e+30_f64),
            ParamQudtBoundsSpec::bounded_f64("fluence_per_cm2", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sn_order", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("decay_time_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("refractive_index", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("silicon_let_threshold_mev_cm2_mg", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_3D3V_RELATIVISTIC_PIC_AND_MHD: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("particle_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("time_steps", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("b_field_t", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("e_field_v_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("plasma_density_m3", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("major_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_QUANTUM_SOLVE_3D_AB_INITIO_MOLECULAR_AND_PERIODIC_DFT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("bond_length_bohr", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("nuclear_z_a", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("nuclear_z_b", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("scf_max_iters", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_CHEMISTRY_STEP_ALL_ATOM_REACTIVE_MD_AND_PME: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("dt_fs", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("box_nm", "http://qudt.org/vocab/unit/NanoM", 0.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ewald_alpha_nm1", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_bond_nm", "http://qudt.org/vocab/unit/NanoM", 0.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_MEDICAL_RECONSTRUCT_CLINICAL_DICOM_MRI_PET_ULTRASOUND: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("modality", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sanctuary_selfhood_consent", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("grid_dim", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("osem_or_sense_factor", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("voxel_spacing_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
];
const BOUNDS_QUALIA_NEURO_SOLVE_BRANCHED_HINES_CONNECTOME_AND_EPHAPTICS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("compartments", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("dt_ms", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("synaptic_conductance_ns", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ephaptic_coupling_mv", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("stdp_dt_ms", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIO_SOLVE_WHOLE_BODY_PBPK_DDI_AND_ORGAN_PERFUSION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("iv_dose_mg", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("horizon_hours", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cyp_vmax_mg_h", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cyp_km_mg_l", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ddi_inhibitor_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ec50_mg_l", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIOLOGY_FOLD_COARSE_GRAINED_BIOPOLYMER_AND_MORPHOELASTIC_TISSUE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("growth_factor_g", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("hill_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("polymer_beads", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_BIO_SIMULATE_CHEMOTACTIC_WOUND_REPAIR_AND_METAPOPULATION_SEIR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("wound_radius_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("healing_days", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("beta_transmission", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("gamma_recovery", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("patches", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("mobility_coupling", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_ANATOMY_SIMULATE_ANATOMICAL_RESECTION_AND_COSSERAT_SUTURE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("incision_length_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("resection_depth_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cautery_power_w", "http://qudt.org/vocab/unit/W", 0.0_f64, 1e+20_f64),
            ParamQudtBoundsSpec::bounded_f64("suture_pitch_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("suture_tension_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_SIMULATE_3D_MOLDFLOW_CROSS_WLF_AND_COMPOSITE_DRAPE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("melt_temp_k", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("shear_rate_s1", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("packing_pressure_mpa", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("part_thickness_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cfrp_shear_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
];
const BOUNDS_HYPERMEDIA_FABRICATION_PLAN_5AXIS_CNC_TROCHOIDAL_AND_COLLISION_CAM: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("pocket_length_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pocket_width_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pocket_depth_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("target_cusp_mm", "http://qudt.org/vocab/unit/MilliM", -1000000.0_f64, 1000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("lead_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
];
const BOUNDS_HYPERMEDIA_GEODESY_SOLVE_3D_FULL_STOKES_GLACIOLOGY_AND_SEISMOGENIC_RUPTURE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("ice_thickness_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("surface_slope", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fault_slip_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fault_dip_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pga_g", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("soil_crr", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_INFRASTRUCTURE_SOLVE_NETWORK_TRAFFIC_EPANET_GGA_AND_MOC_SURGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("desired_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("headway_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pipe_diameter_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pipe_length_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("inflow_m3_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wave_celerity_m_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
];
const BOUNDS_QUALIA_ACCESSIBILITY_TRANSCRIBE_UEB_NEMETH_BRAILLE_AND_BT1702_HDR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("peak_luminance_nits", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("flash_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("delta_luminance_nits", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("red_delta_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_SOLVE_SFM_SLAM_CAMERA_MATCHMOVE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("landmark_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("focal_px", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rolling_shutter_ms", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ba_iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_KEY_CHROMA_SPILL_AND_DEEP_EXR_MERGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("despill_strength", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("deep_thickness_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_INPAINT_PATCHMATCH_AND_POISSON_SEAMLESS_CLONE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("poisson_iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_RETOUCH_FREQUENCY_SEPARATION_AND_LIQUIFY_CAGE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("warp_strength", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("high_freq_gain", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_CHRONICLE_INTERPOLATE_OPTICAL_FLOW_FRAMES_AND_DEFLICKER: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("retime_factor", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("t_alpha", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("flicker_gain", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_TRAIN_AND_PRUNE_3DGS_2DGS_RADIANCE_SPLATS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("initial_splats", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("train_steps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("opacity_prune_threshold", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("grad_split_threshold", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_RADIANCE_DENOISE_OIDN_SVGF_AOV_GUIDED: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("size", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("atrous_levels", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_INTRINSIC_QUAD_FIELD_AND_BOOLEAN_SDF_CSG: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("target_quad_edge_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("smooth_fillet_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rosy_iterations", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_SOLVE_DUAL_QUATERNION_CAGE_AND_JIGGLE_SECONDARY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("twist_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("blend_weight", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("jiggle_stiffness", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("jiggle_damping", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_RETARGET_VISEME_LIP_SYNC_AND_FACIAL_FACS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("utterance", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("blink_rate_per_min", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_KINETICS_FRACTURE_CLUSTERED_RBD_AND_CONSTRAINT_GLUE: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("shard_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("impact_impulse_ns", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("glue_strength_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PHYSICAL_MODAL_WAVEGUIDE_AND_GRANULAR: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fundamental_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rayleigh_alpha", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("rayleigh_beta", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_ACOUSTICS_BINAURALIZE_PERSONALIZED_SOFA_HRTF_AND_DOLBY_ADM: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("elevation_deg", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("head_radius_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_GLYPH_COMPILE_VARIABLE_OPENTYPE_AND_COLRV1_FONT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("units_per_em", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wght_min", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wght_default", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("wght_max", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("glyph_count", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_EPUB3_ACCESSIBLE_MEDIA_OVERLAY: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("author", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_HYPERMEDIA_LIVE_COMPILE_OPENXR_HAND_EYE_FOVEATED_SESSION: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("eye_gaze_consent", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fovea_inner_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("fovea_mid_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("passthrough_occlusion", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("refresh_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_COMBUSTION_REACTING_NAVIER_STOKES_SOOT: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("equivalence_ratio_phi", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("ambient_temp_k", "http://qudt.org/vocab/unit/K", 0.0_f64, 100000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("heat_release_mj_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
            ParamQudtBoundsSpec::bounded_f64("activation_kj_mol", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("pressure_atm", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1000000000000000.0_f64),
];
const BOUNDS_QUALIA_PHYSICS_SOLVE_NON_NEWTONIAN_VISCOELASTIC_FOAM_AND_PHASE_FIELD: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("relaxation_time_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("shear_rate_s1", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("polymer_viscosity_pa_s", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("yield_stress_pa", "http://qudt.org/vocab/unit/PA", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("flow_index_n", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("cahn_hilliard_steps", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_COSMOS_SOLVE_STELLAR_RADIATIVE_TRANSFER_AND_KERR_GEODESICS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("kerr_spin_a_over_m", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("bh_mass_solar", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
            ParamQudtBoundsSpec::bounded_f64("inclination_deg", "http://qudt.org/vocab/unit/DEG", -360.0_f64, 360.0_f64),
            ParamQudtBoundsSpec::bounded_f64("stellar_mass_solar", "http://qudt.org/vocab/unit/KiloGM", 0.0_f64, 1e+32_f64),
            ParamQudtBoundsSpec::bounded_f64("stellar_radius_solar", "http://qudt.org/vocab/unit/M", -10000000.0_f64, 10000000.0_f64),
];
const BOUNDS_QUALIA_QUANTUM_SOLVE_OPEN_QUANTUM_LINDBLAD_AND_TENSOR_NETWORK_MPS: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("t1_us", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("t2_us", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("evolution_time_us", "http://qudt.org/vocab/unit/SEC", 0.0_f64, 1000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("mps_sites", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("mps_bond_dim_chi", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];
const BOUNDS_QUALIA_LINGUISTICS_ALIGN_PHONOLOGICAL_IPA_PROSODY_AND_FIRST_NATIONS_LEXICON: &[ParamQudtBoundsSpec] = &[
            ParamQudtBoundsSpec::bounded_f64("ipa_string", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("tk_bc_community_consent", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("base_f0_hz", "http://qudt.org/vocab/unit/HZ", 0.0_f64, 1000000000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("phrase_command_amp", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
            ParamQudtBoundsSpec::bounded_f64("accent_command_amp", "http://qudt.org/vocab/unit/UNITLESS", -1000000000.0_f64, 1000000000.0_f64),
];

pub(super) fn lookup_vol2_vol3_vol4_bounds(canonical_id: &str) -> &'static [ParamQudtBoundsSpec] {
    match canonical_id {
        "hypermedia.radiance.crop_resize_and_straighten" => BOUNDS_HYPERMEDIA_RADIANCE_CROP_RESIZE_AND_STRAIGHTEN,
        "hypermedia.radiance.correct_perspective_and_keystone" => BOUNDS_HYPERMEDIA_RADIANCE_CORRECT_PERSPECTIVE_AND_KEYSTONE,
        "hypermedia.radiance.encode_decode_jpeg_webp_avif_tiff" => BOUNDS_HYPERMEDIA_RADIANCE_ENCODE_DECODE_JPEG_WEBP_AVIF_TIFF,
        "hypermedia.radiance.align_and_focus_stack_brackets" => BOUNDS_HYPERMEDIA_RADIANCE_ALIGN_AND_FOCUS_STACK_BRACKETS,
        "hypermedia.radiance.adjust_curves_and_levels" => BOUNDS_HYPERMEDIA_RADIANCE_ADJUST_CURVES_AND_LEVELS,
        "hypermedia.radiance.adjust_hsl_and_hue_curves" => BOUNDS_HYPERMEDIA_RADIANCE_ADJUST_HSL_AND_HUE_CURVES,
        "hypermedia.radiance.apply_gradient_map_and_split_tone" => BOUNDS_HYPERMEDIA_RADIANCE_APPLY_GRADIENT_MAP_AND_SPLIT_TONE,
        "hypermedia.radiance.match_color_and_white_balance" => BOUNDS_HYPERMEDIA_RADIANCE_MATCH_COLOR_AND_WHITE_BALANCE,
        "hypermedia.radiance.dither_and_halftone_quantize" => BOUNDS_HYPERMEDIA_RADIANCE_DITHER_AND_HALFTONE_QUANTIZE,
        "hypermedia.image.select_flood_color_range_and_lasso" => BOUNDS_HYPERMEDIA_IMAGE_SELECT_FLOOD_COLOR_RANGE_AND_LASSO,
        "hypermedia.image.solve_alpha_hair_matting_and_defringe" => BOUNDS_HYPERMEDIA_IMAGE_SOLVE_ALPHA_HAIR_MATTING_AND_DEFRINGE,
        "hypermedia.radiance.stamp_clone_and_poisson_heal" => BOUNDS_HYPERMEDIA_RADIANCE_STAMP_CLONE_AND_POISSON_HEAL,
        "hypermedia.radiance.inpaint_exemplar_object_removal" => BOUNDS_HYPERMEDIA_RADIANCE_INPAINT_EXEMPLAR_OBJECT_REMOVAL,
        "hypermedia.radiance.retouch_frequency_separation_and_dodge_burn" => BOUNDS_HYPERMEDIA_RADIANCE_RETOUCH_FREQUENCY_SEPARATION_AND_DODGE_BURN,
        "hypermedia.radiance.warp_liquify_mesh_and_cage" => BOUNDS_HYPERMEDIA_RADIANCE_WARP_LIQUIFY_MESH_AND_CAGE,
        "hypermedia.radiance.render_layer_styles" => BOUNDS_HYPERMEDIA_RADIANCE_RENDER_LAYER_STYLES,
        "hypermedia.radiance.blur_lens_bokeh_and_tilt_shift" => BOUNDS_HYPERMEDIA_RADIANCE_BLUR_LENS_BOKEH_AND_TILT_SHIFT,
        "hypermedia.radiance.denoise_wavelet_and_deconvolve_sharpen" => BOUNDS_HYPERMEDIA_RADIANCE_DENOISE_WAVELET_AND_DECONVOLVE_SHARPEN,
        "hypermedia.radiance.stylize_bloom_halation_and_film_emulsion" => BOUNDS_HYPERMEDIA_RADIANCE_STYLIZE_BLOOM_HALATION_AND_FILM_EMULSION,
        "hypermedia.radiance.displace_polar_and_kaleidoscope" => BOUNDS_HYPERMEDIA_RADIANCE_DISPLACE_POLAR_AND_KALEIDOSCOPE,
        "hypermedia.radiance.generate_normal_roughness_ao_from_photo" => BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_NORMAL_ROUGHNESS_AO_FROM_PHOTO,
        "hypermedia.radiance.compare_perceptual_flip_ssim_diff" => BOUNDS_HYPERMEDIA_RADIANCE_COMPARE_PERCEPTUAL_FLIP_SSIM_DIFF,
        "hypermedia.radiance.author_pixel_art_indexed_palette_and_rotsprite" => BOUNDS_HYPERMEDIA_RADIANCE_AUTHOR_PIXEL_ART_INDEXED_PALETTE_AND_ROTSPRITE,
        "hypermedia.radiance.pack_sprite_sheet_atlas_9slice_and_pivots" => BOUNDS_HYPERMEDIA_RADIANCE_PACK_SPRITE_SHEET_ATLAS_9SLICE_AND_PIVOTS,
        "hypermedia.radiance.project_25d_digital_matte_painting_cards" => BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_25D_DIGITAL_MATTE_PAINTING_CARDS,
        "hypermedia.radiance.render_calibrated_lookdev_turntable_wedge" => BOUNDS_HYPERMEDIA_RADIANCE_RENDER_CALIBRATED_LOOKDEV_TURNTABLE_WEDGE,
        "hypermedia.locus.stroke_variable_width_profile" => BOUNDS_HYPERMEDIA_LOCUS_STROKE_VARIABLE_WIDTH_PROFILE,
        "hypermedia.locus.dash_and_attach_arrowheads" => BOUNDS_HYPERMEDIA_LOCUS_DASH_AND_ATTACH_ARROWHEADS,
        "hypermedia.locus.edit_scissors_knife_and_join_paths" => BOUNDS_HYPERMEDIA_LOCUS_EDIT_SCISSORS_KNIFE_AND_JOIN_PATHS,
        "hypermedia.locus.simplify_and_smooth_bezier_fit" => BOUNDS_HYPERMEDIA_LOCUS_SIMPLIFY_AND_SMOOTH_BEZIER_FIT,
        "hypermedia.locus.expand_appearance_and_planar_paintbucket" => BOUNDS_HYPERMEDIA_LOCUS_EXPAND_APPEARANCE_AND_PLANAR_PAINTBUCKET,
        "hypermedia.locus.tile_symmetry_and_wallpaper_group" => BOUNDS_HYPERMEDIA_LOCUS_TILE_SYMMETRY_AND_WALLPAPER_GROUP,
        "hypermedia.locus.deform_roughen_zigzag_twist_and_pucker" => BOUNDS_HYPERMEDIA_LOCUS_DEFORM_ROUGHEN_ZIGZAG_TWIST_AND_PUCKER,
        "hypermedia.locus.generate_vector_halftone_and_guilloche" => BOUNDS_HYPERMEDIA_LOCUS_GENERATE_VECTOR_HALFTONE_AND_GUILLOCHE,
        "hypermedia.locus.pack_nesting_and_voronoi_stipple" => BOUNDS_HYPERMEDIA_LOCUS_PACK_NESTING_AND_VORONOI_STIPPLE,
        "hypermedia.locus.route_orthogonal_and_organic_diagram_edges" => BOUNDS_HYPERMEDIA_LOCUS_ROUTE_ORTHOGONAL_AND_ORGANIC_DIAGRAM_EDGES,
        "hypermedia.locus.generate_qr_datamatrix_and_barcodes" => BOUNDS_HYPERMEDIA_LOCUS_GENERATE_QR_DATAMATRIX_AND_BARCODES,
        "hypermedia.locus.import_parse_svg_dom" => BOUNDS_HYPERMEDIA_LOCUS_IMPORT_PARSE_SVG_DOM,
        "hypermedia.locus.rig_and_deform_2d_vector_mesh" => BOUNDS_HYPERMEDIA_LOCUS_RIG_AND_DEFORM_2D_VECTOR_MESH,
        "hypermedia.locus.compute_medial_axis_and_straight_skeleton" => BOUNDS_HYPERMEDIA_LOCUS_COMPUTE_MEDIAL_AXIS_AND_STRAIGHT_SKELETON,
        "hypermedia.manifold.bridge_loops_and_grid_fill_holes" => BOUNDS_HYPERMEDIA_MANIFOLD_BRIDGE_LOOPS_AND_GRID_FILL_HOLES,
        "hypermedia.manifold.symmetrize_and_mirror_weld" => BOUNDS_HYPERMEDIA_MANIFOLD_SYMMETRIZE_AND_MIRROR_WELD,
        "hypermedia.manifold.array_linear_radial_and_curve_fit" => BOUNDS_HYPERMEDIA_MANIFOLD_ARRAY_LINEAR_RADIAL_AND_CURVE_FIT,
        "hypermedia.manifold.knife_project_and_poke_extrude_manifold" => BOUNDS_HYPERMEDIA_MANIFOLD_KNIFE_PROJECT_AND_POKE_EXTRUDE_MANIFOLD,
        "hypermedia.manifold.compute_weighted_normals_and_auto_smooth" => BOUNDS_HYPERMEDIA_MANIFOLD_COMPUTE_WEIGHTED_NORMALS_AND_AUTO_SMOOTH,
        "hypermedia.manifold.deform_lattice_ffd_and_cage3d" => BOUNDS_HYPERMEDIA_MANIFOLD_DEFORM_LATTICE_FFD_AND_CAGE3D,
        "hypermedia.manifold.deform_bend_twist_taper_and_stretch" => BOUNDS_HYPERMEDIA_MANIFOLD_DEFORM_BEND_TWIST_TAPER_AND_STRETCH,
        "hypermedia.manifold.shrinkwrap_and_surface_deform" => BOUNDS_HYPERMEDIA_MANIFOLD_SHRINKWRAP_AND_SURFACE_DEFORM,
        "hypermedia.manifold.skin_skeleton_graph_to_quads" => BOUNDS_HYPERMEDIA_MANIFOLD_SKIN_SKELETON_GRAPH_TO_QUADS,
        "hypermedia.manifold.wireframe_dual_and_tissue_tessellate" => BOUNDS_HYPERMEDIA_MANIFOLD_WIREFRAME_DUAL_AND_TISSUE_TESSELLATE,
        "hypermedia.manifold.sculpt_brush_stroke_3d" => BOUNDS_HYPERMEDIA_MANIFOLD_SCULPT_BRUSH_STROKE_3D,
        "hypermedia.manifold.remesh_voxel_and_dyntopo" => BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_VOXEL_AND_DYNTOPO,
        "hypermedia.manifold.remesh_quad_crossfield_miq" => BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_QUAD_CROSSFIELD_MIQ,
        "hypermedia.manifold.alpha_wrap_watertight_shell" => BOUNDS_HYPERMEDIA_MANIFOLD_ALPHA_WRAP_WATERTIGHT_SHELL,
        "hypermedia.manifold.auto_seam_and_cylindrical_box_uv" => BOUNDS_HYPERMEDIA_MANIFOLD_AUTO_SEAM_AND_CYLINDRICAL_BOX_UV,
        "hypermedia.manifold.pack_uv_islands_and_udim_tiles" => BOUNDS_HYPERMEDIA_MANIFOLD_PACK_UV_ISLANDS_AND_UDIM_TILES,
        "hypermedia.manifold.bake_cage_extrusion_envelope" => BOUNDS_HYPERMEDIA_MANIFOLD_BAKE_CAGE_EXTRUSION_ENVELOPE,
        "hypermedia.manifold.sample_geometry_proximity_and_raycast_field" => BOUNDS_HYPERMEDIA_MANIFOLD_SAMPLE_GEOMETRY_PROXIMITY_AND_RAYCAST_FIELD,
        "hypermedia.manifold.convert_points_curves_volumes" => BOUNDS_HYPERMEDIA_MANIFOLD_CONVERT_POINTS_CURVES_VOLUMES,
        "hypermedia.manifold.solve_cage_cloth_inflate_and_cushion" => BOUNDS_HYPERMEDIA_MANIFOLD_SOLVE_CAGE_CLOTH_INFLATE_AND_CUSHION,
        "hypermedia.manifold.drape_2d_sewing_patterns_and_garment_seams" => BOUNDS_HYPERMEDIA_MANIFOLD_DRAPE_2D_SEWING_PATTERNS_AND_GARMENT_SEAMS,
        "hypermedia.manifold.groom_strand_hair_fur_guides_and_clumps" => BOUNDS_HYPERMEDIA_MANIFOLD_GROOM_STRAND_HAIR_FUR_GUIDES_AND_CLUMPS,
        "hypermedia.manifold.reconstruct_multiview_photogrammetry_dense_mesh" => BOUNDS_HYPERMEDIA_MANIFOLD_RECONSTRUCT_MULTIVIEW_PHOTOGRAMMETRY_DENSE_MESH,
        "hypermedia.radiance.train_and_bake_nerf_hashgrid_volume" => BOUNDS_HYPERMEDIA_RADIANCE_TRAIN_AND_BAKE_NERF_HASHGRID_VOLUME,
        "hypermedia.kinetics.bake_and_retime_vdb_alembic_sim_caches" => BOUNDS_HYPERMEDIA_KINETICS_BAKE_AND_RETIME_VDB_ALEMBIC_SIM_CACHES,
        "hypermedia.surface.project_decal_stencil_and_text_3d" => BOUNDS_HYPERMEDIA_SURFACE_PROJECT_DECAL_STENCIL_AND_TEXT_3D,
        "hypermedia.surface.paint_stroke_along_3d_geodesic_spline" => BOUNDS_HYPERMEDIA_SURFACE_PAINT_STROKE_ALONG_3D_GEODESIC_SPLINE,
        "hypermedia.surface.sample_stochastic_hex_tiling_and_triplanar" => BOUNDS_HYPERMEDIA_SURFACE_SAMPLE_STOCHASTIC_HEX_TILING_AND_TRIPLANAR,
        "hypermedia.surface.bind_layer_anchor_points" => BOUNDS_HYPERMEDIA_SURFACE_BIND_LAYER_ANCHOR_POINTS,
        "hypermedia.surface.paint_and_stream_udim_tileset" => BOUNDS_HYPERMEDIA_SURFACE_PAINT_AND_STREAM_UDIM_TILESET,
        "hypermedia.surface.delight_photogrammetry_albedo" => BOUNDS_HYPERMEDIA_SURFACE_DELIGHT_PHOTOGRAMMETRY_ALBEDO,
        "hypermedia.surface.synthesize_trim_sheet_and_modular_atlas" => BOUNDS_HYPERMEDIA_SURFACE_SYNTHESIZE_TRIM_SHEET_AND_MODULAR_ATLAS,
        "hypermedia.surface.generate_hair_feather_foliage_cards" => BOUNDS_HYPERMEDIA_SURFACE_GENERATE_HAIR_FEATHER_FOLIAGE_CARDS,
        "hypermedia.surface.bake_lightmap_and_spherical_harmonics" => BOUNDS_HYPERMEDIA_SURFACE_BAKE_LIGHTMAP_AND_SPHERICAL_HARMONICS,
        "hypermedia.surface.transcode_ktx2_basis_astc_bc7" => BOUNDS_HYPERMEDIA_SURFACE_TRANSCODE_KTX2_BASIS_ASTC_BC7,
        "hypermedia.surface.author_iridescent_anisotropic_carpaint_sheen" => BOUNDS_HYPERMEDIA_SURFACE_AUTHOR_IRIDESCENT_ANISOTROPIC_CARPAINT_SHEEN,
        "hypermedia.surface.generate_flowmap_from_strokes_or_fluid" => BOUNDS_HYPERMEDIA_SURFACE_GENERATE_FLOWMAP_FROM_STROKES_OR_FLUID,
        "hypermedia.kinetics.build_modular_control_rig" => BOUNDS_HYPERMEDIA_KINETICS_BUILD_MODULAR_CONTROL_RIG,
        "hypermedia.kinetics.switch_fk_ik_and_world_space_seamless" => BOUNDS_HYPERMEDIA_KINETICS_SWITCH_FK_IK_AND_WORLD_SPACE_SEAMLESS,
        "hypermedia.kinetics.bind_geodesic_voxel_and_dual_quaternion_skin" => BOUNDS_HYPERMEDIA_KINETICS_BIND_GEODESIC_VOXEL_AND_DUAL_QUATERNION_SKIN,
        "hypermedia.kinetics.solve_pose_space_corrective_sculpt_rbf" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_POSE_SPACE_CORRECTIVE_SCULPT_RBF,
        "hypermedia.kinetics.rig_facial_facs_and_viseme_lipsync" => BOUNDS_HYPERMEDIA_KINETICS_RIG_FACIAL_FACS_AND_VISEME_LIPSYNC,
        "hypermedia.kinetics.cleanup_mocap_foot_skate_and_euler_filter" => BOUNDS_HYPERMEDIA_KINETICS_CLEANUP_MOCAP_FOOT_SKATE_AND_EULER_FILTER,
        "hypermedia.kinetics.solve_ballistic_auto_physics_cascadeur" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_BALLISTIC_AUTO_PHYSICS_CASCADEUR,
        "hypermedia.kinetics.drive_secondary_jiggle_spring_bones" => BOUNDS_HYPERMEDIA_KINETICS_DRIVE_SECONDARY_JIGGLE_SPRING_BONES,
        "hypermedia.kinetics.blend_active_ragdoll_and_hit_reaction" => BOUNDS_HYPERMEDIA_KINETICS_BLEND_ACTIVE_RAGDOLL_AND_HIT_REACTION,
        "hypermedia.kinetics.retarget_proportion_aware_interaction" => BOUNDS_HYPERMEDIA_KINETICS_RETARGET_PROPORTION_AWARE_INTERACTION,
        "hypermedia.kinetics.author_motion_matching_database" => BOUNDS_HYPERMEDIA_KINETICS_AUTHOR_MOTION_MATCHING_DATABASE,
        "hypermedia.kinetics.simulate_crowd_flocking_and_formations" => BOUNDS_HYPERMEDIA_KINETICS_SIMULATE_CROWD_FLOCKING_AND_FORMATIONS,
        "hypermedia.kinetics.deform_squash_stretch_and_motion_smear" => BOUNDS_HYPERMEDIA_KINETICS_DEFORM_SQUASH_STRETCH_AND_MOTION_SMEAR,
        "hypermedia.kinetics.export_import_bvh_fbx_anim_curves" => BOUNDS_HYPERMEDIA_KINETICS_EXPORT_IMPORT_BVH_FBX_ANIM_CURVES,
        "hypermedia.interchange.roundtrip_fbx_scene_rig_and_takes" => BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_FBX_SCENE_RIG_AND_TAKES,
        "hypermedia.kinetics.step_physics_2d_and_platformer_body" => BOUNDS_HYPERMEDIA_KINETICS_STEP_PHYSICS_2D_AND_PLATFORMER_BODY,
        "hypermedia.layout.autotile_wang_bitmask_and_wfc_level" => BOUNDS_HYPERMEDIA_LAYOUT_AUTOTILE_WANG_BITMASK_AND_WFC_LEVEL,
        "hypermedia.radiance.render_2d_sdf_lights_and_normal_sprites" => BOUNDS_HYPERMEDIA_RADIANCE_RENDER_2D_SDF_LIGHTS_AND_NORMAL_SPRITES,
        "hypermedia.kinetics.step_kinematic_character_3d" => BOUNDS_HYPERMEDIA_KINETICS_STEP_KINEMATIC_CHARACTER_3D,
        "hypermedia.kinetics.simulate_wheeled_raycast_and_pacejka_vehicle" => BOUNDS_HYPERMEDIA_KINETICS_SIMULATE_WHEELED_RAYCAST_AND_PACEJKA_VEHICLE,
        "hypermedia.kinetics.evaluate_cinemachine_camera_rig" => BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_CINEMACHINE_CAMERA_RIG,
        "hypermedia.kinetics.step_gpu_particle_vfx_and_ribbons" => BOUNDS_HYPERMEDIA_KINETICS_STEP_GPU_PARTICLE_VFX_AND_RIBBONS,
        "hypermedia.radiance.project_clustered_pbr_decals" => BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_CLUSTERED_PBR_DECALS,
        "hypermedia.kinetics.step_breakable_rbd_destruction" => BOUNDS_HYPERMEDIA_KINETICS_STEP_BREAKABLE_RBD_DESTRUCTION,
        "hypermedia.kinetics.evaluate_behavior_tree_and_hsm" => BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_BEHAVIOR_TREE_AND_HSM,
        "hypermedia.kinetics.sense_ai_vision_hearing_and_tactical_eqs" => BOUNDS_HYPERMEDIA_KINETICS_SENSE_AI_VISION_HEARING_AND_TACTICAL_EQS,
        "hypermedia.kinetics.carve_dynamic_navmesh_and_offmesh_links" => BOUNDS_HYPERMEDIA_KINETICS_CARVE_DYNAMIC_NAVMESH_AND_OFFMESH_LINKS,
        "hypermedia.radiance.bake_cascaded_and_virtual_shadow_maps" => BOUNDS_HYPERMEDIA_RADIANCE_BAKE_CASCADED_AND_VIRTUAL_SHADOW_MAPS,
        "hypermedia.radiance.evaluate_ssr_gtao_and_volumetric_shafts" => BOUNDS_HYPERMEDIA_RADIANCE_EVALUATE_SSR_GTAO_AND_VOLUMETRIC_SHAFTS,
        "hypermedia.radiance.apply_realtime_postprocess_tonemap_taa" => BOUNDS_HYPERMEDIA_RADIANCE_APPLY_REALTIME_POSTPROCESS_TONEMAP_TAA,
        "hypermedia.manifold.generate_hlod_and_occlusion_culling_umbrellas" => BOUNDS_HYPERMEDIA_MANIFOLD_GENERATE_HLOD_AND_OCCLUSION_CULLING_UMBRELLAS,
        "hypermedia.kinetics.evaluate_hitbox_hurtbox_combat_frames" => BOUNDS_HYPERMEDIA_KINETICS_EVALUATE_HITBOX_HURTBOX_COMBAT_FRAMES,
        "hypermedia.live.evaluate_inventory_recipes_and_loot_tables" => BOUNDS_HYPERMEDIA_LIVE_EVALUATE_INVENTORY_RECIPES_AND_LOOT_TABLES,
        "hypermedia.discourse.format_icu_localization_and_plural_rules" => BOUNDS_HYPERMEDIA_DISCOURSE_FORMAT_ICU_LOCALIZATION_AND_PLURAL_RULES,
        "hypermedia.live.bind_gamepad_chord_remapping_and_haptics" => BOUNDS_HYPERMEDIA_LIVE_BIND_GAMEPAD_CHORD_REMAPPING_AND_HAPTICS,
        "hypermedia.live.snapshot_savegame_and_rollback_netcode" => BOUNDS_HYPERMEDIA_LIVE_SNAPSHOT_SAVEGAME_AND_ROLLBACK_NETCODE,
        "hypermedia.live.compile_cutscene_sequencer_director" => BOUNDS_HYPERMEDIA_LIVE_COMPILE_CUTSCENE_SEQUENCER_DIRECTOR,
        "hypermedia.radiance.synthesize_sky_atmosphere_time_of_day" => BOUNDS_HYPERMEDIA_RADIANCE_SYNTHESIZE_SKY_ATMOSPHERE_TIME_OF_DAY,
        "hypermedia.kinetics.solve_2d_3d_rope_cable_and_verlet_net" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_2D_3D_ROPE_CABLE_AND_VERLET_NET,
        "hypermedia.live.compile_nested_prefab_variants_and_physics_materials" => BOUNDS_HYPERMEDIA_LIVE_COMPILE_NESTED_PREFAB_VARIANTS_AND_PHYSICS_MATERIALS,
        "qualia.compute.transpile_hlsl_glsl_wgsl_spirv_shader_graph" => BOUNDS_QUALIA_COMPUTE_TRANSPILE_HLSL_GLSL_WGSL_SPIRV_SHADER_GRAPH,
        "hypermedia.interchange.translate_unreal_unity_scene_to_10d_usd" => BOUNDS_HYPERMEDIA_INTERCHANGE_TRANSLATE_UNREAL_UNITY_SCENE_TO_10D_USD,
        "qualia.container.cook_platform_pak_hmc_and_pso_cache" => BOUNDS_QUALIA_CONTAINER_COOK_PLATFORM_PAK_HMC_AND_PSO_CACHE,
        "hypermedia.chronicle.solve_3d_camera_and_object_matchmove" => BOUNDS_HYPERMEDIA_CHRONICLE_SOLVE_3D_CAMERA_AND_OBJECT_MATCHMOVE,
        "hypermedia.radiance.key_chroma_ibk_despill_and_lightwrap" => BOUNDS_HYPERMEDIA_RADIANCE_KEY_CHROMA_IBK_DESPILL_AND_LIGHTWRAP,
        "hypermedia.radiance.rotoscope_bezier_bspline_planar_propagate" => BOUNDS_HYPERMEDIA_RADIANCE_ROTOSCOPE_BEZIER_BSPLINE_PLANAR_PROPAGATE,
        "hypermedia.chronicle.stabilize_2d_3d_subspace_and_rolling_shutter" => BOUNDS_HYPERMEDIA_CHRONICLE_STABILIZE_2D_3D_SUBSPACE_AND_ROLLING_SHUTTER,
        "hypermedia.radiance.warp_stmap_and_grid_morph" => BOUNDS_HYPERMEDIA_RADIANCE_WARP_STMAP_AND_GRID_MORPH,
        "hypermedia.radiance.generate_cleanplate_and_remove_rig" => BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_CLEANPLATE_AND_REMOVE_RIG,
        "hypermedia.radiance.composite_deep_exr_holdouts_and_volumetrics" => BOUNDS_HYPERMEDIA_RADIANCE_COMPOSITE_DEEP_EXR_HOLDOUTS_AND_VOLUMETRICS,
        "hypermedia.radiance.relight_25d_normals_position_pass" => BOUNDS_HYPERMEDIA_RADIANCE_RELIGHT_25D_NORMALS_POSITION_PASS,
        "hypermedia.radiance.defocus_zdepth_optical_bokeh" => BOUNDS_HYPERMEDIA_RADIANCE_DEFOCUS_ZDEPTH_OPTICAL_BOKEH,
        "hypermedia.radiance.profile_degrain_and_match_sensor_grain" => BOUNDS_HYPERMEDIA_RADIANCE_PROFILE_DEGRAIN_AND_MATCH_SENSOR_GRAIN,
        "hypermedia.radiance.vector_smart_paint_and_surface_tracker" => BOUNDS_HYPERMEDIA_RADIANCE_VECTOR_SMART_PAINT_AND_SURFACE_TRACKER,
        "hypermedia.radiance.merge_channel_shuffle_and_matte_erode_filter" => BOUNDS_HYPERMEDIA_RADIANCE_MERGE_CHANNEL_SHUFFLE_AND_MATTE_ERODE_FILTER,
        "hypermedia.radiance.project_360_equirect_cubemap_fisheye" => BOUNDS_HYPERMEDIA_RADIANCE_PROJECT_360_EQUIRECT_CUBEMAP_FISHEYE,
        "hypermedia.radiance.align_stereoscopic_disparity_and_floating_window" => BOUNDS_HYPERMEDIA_RADIANCE_ALIGN_STEREOSCOPIC_DISPARITY_AND_FLOATING_WINDOW,
        "hypermedia.radiance.synthesize_anamorphic_optical_lens_flare_rig" => BOUNDS_HYPERMEDIA_RADIANCE_SYNTHESIZE_ANAMORPHIC_OPTICAL_LENS_FLARE_RIG,
        "hypermedia.radiance.generate_procedural_atmospheric_stock_overlays" => BOUNDS_HYPERMEDIA_RADIANCE_GENERATE_PROCEDURAL_ATMOSPHERIC_STOCK_OVERLAYS,
        "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic" => BOUNDS_HYPERMEDIA_CHRONICLE_COMPILE_SCRIPT_BREAKDOWN_STORYBOARD_AND_ANIMATIC,
        "hypermedia.chronicle.develop_cinema_raw_and_aces_idt_log_pipeline" => BOUNDS_HYPERMEDIA_CHRONICLE_DEVELOP_CINEMA_RAW_AND_ACES_IDT_LOG_PIPELINE,
        "hypermedia.chronicle.trim_ripple_roll_slip_slide_timeline" => BOUNDS_HYPERMEDIA_CHRONICLE_TRIM_RIPPLE_ROLL_SLIP_SLIDE_TIMELINE,
        "hypermedia.chronicle.sync_multicam_audio_fingerprint_and_timecode" => BOUNDS_HYPERMEDIA_CHRONICLE_SYNC_MULTICAM_AUDIO_FINGERPRINT_AND_TIMECODE,
        "hypermedia.chronicle.detect_scene_cuts_and_shot_boundaries" => BOUNDS_HYPERMEDIA_CHRONICLE_DETECT_SCENE_CUTS_AND_SHOT_BOUNDARIES,
        "hypermedia.chronicle.retime_speed_ramp_optical_flow" => BOUNDS_HYPERMEDIA_CHRONICLE_RETIME_SPEED_RAMP_OPTICAL_FLOW,
        "hypermedia.chronicle.render_editorial_transition_library" => BOUNDS_HYPERMEDIA_CHRONICLE_RENDER_EDITORIAL_TRANSITION_LIBRARY,
        "hypermedia.chronicle.grade_secondary_hsl_qualifier_and_power_windows" => BOUNDS_HYPERMEDIA_CHRONICLE_GRADE_SECONDARY_HSL_QUALIFIER_AND_POWER_WINDOWS,
        "hypermedia.chronicle.grade_hdr_dolby_pq_tone_mapping_trim" => BOUNDS_HYPERMEDIA_CHRONICLE_GRADE_HDR_DOLBY_PQ_TONE_MAPPING_TRIM,
        "hypermedia.chronicle.evaluate_mograph_cloner_and_falloff_effectors" => BOUNDS_HYPERMEDIA_CHRONICLE_EVALUATE_MOGRAPH_CLONER_AND_FALLOFF_EFFECTORS,
        "hypermedia.chronicle.animate_kinetic_typography_and_lower_thirds" => BOUNDS_HYPERMEDIA_CHRONICLE_ANIMATE_KINETIC_TYPOGRAPHY_AND_LOWER_THIRDS,
        "hypermedia.chronicle.compile_rigged_motion_graphics_template_capsule" => BOUNDS_HYPERMEDIA_CHRONICLE_COMPILE_RIGGED_MOTION_GRAPHICS_TEMPLATE_CAPSULE,
        "hypermedia.chronicle.author_broadcast_channel_bumper_and_stinger_pack" => BOUNDS_HYPERMEDIA_CHRONICLE_AUTHOR_BROADCAST_CHANNEL_BUMPER_AND_STINGER_PACK,
        "hypermedia.chronicle.annotate_dailies_review_drawovers_otio" => BOUNDS_HYPERMEDIA_CHRONICLE_ANNOTATE_DAILIES_REVIEW_DRAWOVERS_OTIO,
        "hypermedia.chronicle.auto_reframe_salience_aspect_ratio" => BOUNDS_HYPERMEDIA_CHRONICLE_AUTO_REFRAME_SALIENCE_ASPECT_RATIO,
        "hypermedia.chronicle.edit_video_by_transcript_paper_cut" => BOUNDS_HYPERMEDIA_CHRONICLE_EDIT_VIDEO_BY_TRANSCRIPT_PAPER_CUT,
        "hypermedia.chronicle.encode_decode_av1_hevc_vp9_gif_webp" => BOUNDS_HYPERMEDIA_CHRONICLE_ENCODE_DECODE_AV1_HEVC_VP9_GIF_WEBP,
        "hypermedia.chronicle.package_hls_dash_cmaf_abr_ladder" => BOUNDS_HYPERMEDIA_CHRONICLE_PACKAGE_HLS_DASH_CMAF_ABR_LADDER,
        "hypermedia.chronicle.manage_proxy_transcode_and_smart_cache" => BOUNDS_HYPERMEDIA_CHRONICLE_MANAGE_PROXY_TRANSCODE_AND_SMART_CACHE,
        "hypermedia.chronicle.compose_multiview_pip_and_splitscreen_grid" => BOUNDS_HYPERMEDIA_CHRONICLE_COMPOSE_MULTIVIEW_PIP_AND_SPLITSCREEN_GRID,
        "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence" => BOUNDS_HYPERMEDIA_CHRONICLE_VERIFY_BROADCAST_QC_GAMUT_LOUDNESS_CADENCE,
        "hypermedia.chronicle.author_chapter_menus_and_interactive_playlist" => BOUNDS_HYPERMEDIA_CHRONICLE_AUTHOR_CHAPTER_MENUS_AND_INTERACTIVE_PLAYLIST,
        "hypermedia.acoustics.process_compressor_gate_and_sidechain" => BOUNDS_HYPERMEDIA_ACOUSTICS_PROCESS_COMPRESSOR_GATE_AND_SIDECHAIN,
        "hypermedia.acoustics.process_multiband_dynamics_and_dynamic_eq" => BOUNDS_HYPERMEDIA_ACOUSTICS_PROCESS_MULTIBAND_DYNAMICS_AND_DYNAMIC_EQ,
        "hypermedia.acoustics.shape_transients_and_true_peak_limit" => BOUNDS_HYPERMEDIA_ACOUSTICS_SHAPE_TRANSIENTS_AND_TRUE_PEAK_LIMIT,
        "hypermedia.acoustics.denoise_spectral_dereverb_and_declick" => BOUNDS_HYPERMEDIA_ACOUSTICS_DENOISE_SPECTRAL_DEREVERB_AND_DECLICK,
        "hypermedia.acoustics.correct_pitch_formant_psola_and_vocode" => BOUNDS_HYPERMEDIA_ACOUSTICS_CORRECT_PITCH_FORMANT_PSOLA_AND_VOCODE,
        "hypermedia.acoustics.convolve_partitioned_ir_and_algorithmic_reverb" => BOUNDS_HYPERMEDIA_ACOUSTICS_CONVOLVE_PARTITIONED_IR_AND_ALGORITHMIC_REVERB,
        "hypermedia.acoustics.modulate_chorus_flanger_phaser_delay_saturation" => BOUNDS_HYPERMEDIA_ACOUSTICS_MODULATE_CHORUS_FLANGER_PHASER_DELAY_SATURATION,
        "hypermedia.acoustics.align_phase_and_vocal_pocket_sync" => BOUNDS_HYPERMEDIA_ACOUSTICS_ALIGN_PHASE_AND_VOCAL_POCKET_SYNC,
        "hypermedia.acoustics.separate_musical_stems_demucs_spectral" => BOUNDS_HYPERMEDIA_ACOUSTICS_SEPARATE_MUSICAL_STEMS_DEMUCS_SPECTRAL,
        "hypermedia.acoustics.synthesize_wavetable_and_fm_operators" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_WAVETABLE_AND_FM_OPERATORS,
        "hypermedia.acoustics.synthesize_granular_and_spectral_resynth" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_GRANULAR_AND_SPECTRAL_RESYNTH,
        "hypermedia.acoustics.synthesize_physical_waveguide_and_modal_foley" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PHYSICAL_WAVEGUIDE_AND_MODAL_FOLEY,
        "hypermedia.acoustics.sample_multivelocity_roundrobin_instrument" => BOUNDS_HYPERMEDIA_ACOUSTICS_SAMPLE_MULTIVELOCITY_ROUNDROBIN_INSTRUMENT,
        "hypermedia.acoustics.slice_rex_acid_loops_and_compile_instrument_patch" => BOUNDS_HYPERMEDIA_ACOUSTICS_SLICE_REX_ACID_LOOPS_AND_COMPILE_INSTRUMENT_PATCH,
        "hypermedia.acoustics.synthesize_procedural_ui_earcons_and_feedback" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PROCEDURAL_UI_EARCONS_AND_FEEDBACK,
        "hypermedia.acoustics.orchestrate_adr_cue_streamers_and_revoice_sync" => BOUNDS_HYPERMEDIA_ACOUSTICS_ORCHESTRATE_ADR_CUE_STREAMERS_AND_REVOICE_SYNC,
        "hypermedia.acoustics.synthesize_consent_gated_expressive_tts_voice" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_CONSENT_GATED_EXPRESSIVE_TTS_VOICE,
        "hypermedia.acoustics.generate_arpeggio_chord_and_groove_quantize" => BOUNDS_HYPERMEDIA_ACOUSTICS_GENERATE_ARPEGGIO_CHORD_AND_GROOVE_QUANTIZE,
        "hypermedia.acoustics.transcribe_polyphonic_audio_to_midi_and_chords" => BOUNDS_HYPERMEDIA_ACOUSTICS_TRANSCRIBE_POLYPHONIC_AUDIO_TO_MIDI_AND_CHORDS,
        "hypermedia.acoustics.evaluate_sound_cue_switch_and_rtpc" => BOUNDS_HYPERMEDIA_ACOUSTICS_EVALUATE_SOUND_CUE_SWITCH_AND_RTPC,
        "hypermedia.acoustics.transition_interactive_music_stems" => BOUNDS_HYPERMEDIA_ACOUSTICS_TRANSITION_INTERACTIVE_MUSIC_STEMS,
        "hypermedia.acoustics.propagate_portal_diffraction_and_obstruction" => BOUNDS_HYPERMEDIA_ACOUSTICS_PROPAGATE_PORTAL_DIFFRACTION_AND_OBSTRUCTION,
        "hypermedia.acoustics.manage_voice_stealing_and_hdr_ducking" => BOUNDS_HYPERMEDIA_ACOUSTICS_MANAGE_VOICE_STEALING_AND_HDR_DUCKING,
        "hypermedia.acoustics.binauralize_sofa_hrtf_and_transcode_adm" => BOUNDS_HYPERMEDIA_ACOUSTICS_BINAURALIZE_SOFA_HRTF_AND_TRANSCODE_ADM,
        "hypermedia.acoustics.encode_decode_opus_vorbis_flac_wav_float" => BOUNDS_HYPERMEDIA_ACOUSTICS_ENCODE_DECODE_OPUS_VORBIS_FLAC_WAV_FLOAT,
        "hypermedia.layout.wrap_text_around_contour_and_alpha" => BOUNDS_HYPERMEDIA_LAYOUT_WRAP_TEXT_AROUND_CONTOUR_AND_ALPHA,
        "hypermedia.layout.compose_master_pages_footnotes_sidenotes_toc" => BOUNDS_HYPERMEDIA_LAYOUT_COMPOSE_MASTER_PAGES_FOOTNOTES_SIDENOTES_TOC,
        "hypermedia.glyph.typeset_cjk_vertical_ruby_and_hanging_punctuation" => BOUNDS_HYPERMEDIA_GLYPH_TYPESET_CJK_VERTICAL_RUBY_AND_HANGING_PUNCTUATION,
        "hypermedia.discourse.separate_cmyk_spot_inks_and_impose_booklet" => BOUNDS_HYPERMEDIA_DISCOURSE_SEPARATE_CMYK_SPOT_INKS_AND_IMPOSE_BOOKLET,
        "hypermedia.discourse.author_packaging_dieline_fefco_and_3d_fold" => BOUNDS_HYPERMEDIA_DISCOURSE_AUTHOR_PACKAGING_DIELINE_FEFCO_AND_3D_FOLD,
        "hypermedia.discourse.compile_epub3_and_responsive_reader_bundle" => BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_EPUB3_AND_RESPONSIVE_READER_BUNDLE,
        "hypermedia.glyph.compile_variable_and_colrv1_opentype_font" => BOUNDS_HYPERMEDIA_GLYPH_COMPILE_VARIABLE_AND_COLRV1_OPENTYPE_FONT,
        "hypermedia.glyph.subset_woff2_and_clean_glyph_outlines" => BOUNDS_HYPERMEDIA_GLYPH_SUBSET_WOFF2_AND_CLEAN_GLYPH_OUTLINES,
        "hypermedia.discourse.render_statistical_and_scientific_plot" => BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_STATISTICAL_AND_SCIENTIFIC_PLOT,
        "hypermedia.discourse.render_hierarchical_flow_and_network_diagram" => BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_HIERARCHICAL_FLOW_AND_NETWORK_DIAGRAM,
        "hypermedia.discourse.render_thematic_cartographic_map_sheet" => BOUNDS_HYPERMEDIA_DISCOURSE_RENDER_THEMATIC_CARTOGRAPHIC_MAP_SHEET,
        "hypermedia.discourse.typeset_chemical_musical_and_circuit_diagrams" => BOUNDS_HYPERMEDIA_DISCOURSE_TYPESET_CHEMICAL_MUSICAL_AND_CIRCUIT_DIAGRAMS,
        "hypermedia.layout.resolve_component_variants_and_design_tokens" => BOUNDS_HYPERMEDIA_LAYOUT_RESOLVE_COMPONENT_VARIANTS_AND_DESIGN_TOKENS,
        "hypermedia.layout.roundtrip_penpot_figma_ui_kit_and_wireframes" => BOUNDS_HYPERMEDIA_LAYOUT_ROUNDTRIP_PENPOT_FIGMA_UI_KIT_AND_WIREFRAMES,
        "hypermedia.layout.export_responsive_html_css_and_webgl_webgpu_bundle" => BOUNDS_HYPERMEDIA_LAYOUT_EXPORT_RESPONSIVE_HTML_CSS_AND_WEBGL_WEBGPU_BUNDLE,
        "hypermedia.layout.interpolate_smart_animate_ui_transition" => BOUNDS_HYPERMEDIA_LAYOUT_INTERPOLATE_SMART_ANIMATE_UI_TRANSITION,
        "hypermedia.layout.simulate_responsive_breakpoints_and_overflow_audit" => BOUNDS_HYPERMEDIA_LAYOUT_SIMULATE_RESPONSIVE_BREAKPOINTS_AND_OVERFLOW_AUDIT,
        "hypermedia.layout.compile_interactive_prototype_state_machine" => BOUNDS_HYPERMEDIA_LAYOUT_COMPILE_INTERACTIVE_PROTOTYPE_STATE_MACHINE,
        "hypermedia.discourse.diff_documents_and_visual_redline" => BOUNDS_HYPERMEDIA_DISCOURSE_DIFF_DOCUMENTS_AND_VISUAL_REDLINE,
        "hypermedia.layout.snap_pixel_grid_and_export_multi_dpi_icons" => BOUNDS_HYPERMEDIA_LAYOUT_SNAP_PIXEL_GRID_AND_EXPORT_MULTI_DPI_ICONS,
        "hypermedia.discourse.import_markdown_org_typst_to_document_tree" => BOUNDS_HYPERMEDIA_DISCOURSE_IMPORT_MARKDOWN_ORG_TYPST_TO_DOCUMENT_TREE,
        "hypermedia.manifold.fillet_and_chamfer_brep_variable_radius" => BOUNDS_HYPERMEDIA_MANIFOLD_FILLET_AND_CHAMFER_BREP_VARIABLE_RADIUS,
        "hypermedia.manifold.shell_draft_and_rib_brep_solid" => BOUNDS_HYPERMEDIA_MANIFOLD_SHELL_DRAFT_AND_RIB_BREP_SOLID,
        "hypermedia.manifold.sweep_helix_coil_and_iso_metric_thread" => BOUNDS_HYPERMEDIA_MANIFOLD_SWEEP_HELIX_COIL_AND_ISO_METRIC_THREAD,
        "hypermedia.manifold.loft_nurbs_g2_gordon_and_zebra_comb_audit" => BOUNDS_HYPERMEDIA_MANIFOLD_LOFT_NURBS_G2_GORDON_AND_ZEBRA_COMB_AUDIT,
        "hypermedia.manifold.solve_gear_cam_belt_powertrain" => BOUNDS_HYPERMEDIA_MANIFOLD_SOLVE_GEAR_CAM_BELT_POWERTRAIN,
        "hypermedia.kinetics.solve_cad_assembly_mates_and_exploded_bom" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_CAD_ASSEMBLY_MATES_AND_EXPLODED_BOM,
        "hypermedia.fabrication.author_sheet_metal_flange_hem_louver" => BOUNDS_HYPERMEDIA_FABRICATION_AUTHOR_SHEET_METAL_FLANGE_HEM_LOUVER,
        "hypermedia.manifold.generate_bim_roof_curtainwall_and_site" => BOUNDS_HYPERMEDIA_MANIFOLD_GENERATE_BIM_ROOF_CURTAINWALL_AND_SITE,
        "hypermedia.manifold.analyze_bim_solar_daylight_and_glare" => BOUNDS_HYPERMEDIA_MANIFOLD_ANALYZE_BIM_SOLAR_DAYLIGHT_AND_GLARE,
        "hypermedia.manifold.analyze_bim_thermal_envelope_and_hvac_load" => BOUNDS_HYPERMEDIA_MANIFOLD_ANALYZE_BIM_THERMAL_ENVELOPE_AND_HVAC_LOAD,
        "hypermedia.discourse.extract_bim_quantity_takeoff_and_schedule" => BOUNDS_HYPERMEDIA_DISCOURSE_EXTRACT_BIM_QUANTITY_TAKEOFF_AND_SCHEDULE,
        "hypermedia.manifold.convert_pointcloud_scan_to_bim_and_pipes" => BOUNDS_HYPERMEDIA_MANIFOLD_CONVERT_POINTCLOUD_SCAN_TO_BIM_AND_PIPES,
        "hypermedia.live.author_spatiotemporal_hypervideo_hotspots" => BOUNDS_HYPERMEDIA_LIVE_AUTHOR_SPATIOTEMPORAL_HYPERVIDEO_HOTSPOTS,
        "hypermedia.discourse.align_forced_phoneme_word_transcript" => BOUNDS_HYPERMEDIA_DISCOURSE_ALIGN_FORCED_PHONEME_WORD_TRANSCRIPT,
        "hypermedia.live.compile_branching_hypermedia_story_and_lesson" => BOUNDS_HYPERMEDIA_LIVE_COMPILE_BRANCHING_HYPERMEDIA_STORY_AND_LESSON,
        "hypermedia.acoustics.synthesize_ducked_audio_description_track" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_DUCKED_AUDIO_DESCRIPTION_TRACK,
        "hypermedia.live.orchestrate_second_screen_companion_sync" => BOUNDS_HYPERMEDIA_LIVE_ORCHESTRATE_SECOND_SCREEN_COMPANION_SYNC,
        "hypermedia.discourse.compile_scrollytelling_3d_data_essay" => BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_SCROLLYTELLING_3D_DATA_ESSAY,
        "qualia.container.diff_multimodal_asset_revisions" => BOUNDS_QUALIA_CONTAINER_DIFF_MULTIMODAL_ASSET_REVISIONS,
        "qualia.container.adapt_responsive_multi_embodiment_recipe" => BOUNDS_QUALIA_CONTAINER_ADAPT_RESPONSIVE_MULTI_EMBODIMENT_RECIPE,
        "hypermedia.live.capture_deterministic_interaction_replay" => BOUNDS_HYPERMEDIA_LIVE_CAPTURE_DETERMINISTIC_INTERACTION_REPLAY,
        "qualia.provenance.audit_dependency_license_and_attribution_bill" => BOUNDS_QUALIA_PROVENANCE_AUDIT_DEPENDENCY_LICENSE_AND_ATTRIBUTION_BILL,
        "qualia.ai.compile_deterministic_conditioning_workflow_graph" => BOUNDS_QUALIA_AI_COMPILE_DETERMINISTIC_CONDITIONING_WORKFLOW_GRAPH,
        "qualia.ai.index_multimodal_embeddings_hnsw_asset_search" => BOUNDS_QUALIA_AI_INDEX_MULTIMODAL_EMBEDDINGS_HNSW_ASSET_SEARCH,
        "hypermedia.radiance.render_domain_randomized_synthetic_training_dataset" => BOUNDS_HYPERMEDIA_RADIANCE_RENDER_DOMAIN_RANDOMIZED_SYNTHETIC_TRAINING_DATASET,
        "qualia.interchange.package_annotated_corpus_croissant_webdataset" => BOUNDS_QUALIA_INTERCHANGE_PACKAGE_ANNOTATED_CORPUS_CROISSANT_WEBDATASET,
        "hypermedia.discourse.compile_technical_wiki_api_docs_and_xliff_l10n" => BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_TECHNICAL_WIKI_API_DOCS_AND_XLIFF_L10N,
        "qualia.provenance.synchronize_xmp_iptc_bwf_c2pa_metadata_sidecars" => BOUNDS_QUALIA_PROVENANCE_SYNCHRONIZE_XMP_IPTC_BWF_C2PA_METADATA_SIDECARS,
        "hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_MIE_TMATRIX_AEROSOL_AND_PIGMENT_SCATTERING,
        "hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_TRACE_SEQUENTIAL_NONSEQUENTIAL_OPTICAL_LENS_SYSTEM,
        "hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_COMPUTE_BIOELECTROMAGNETIC_SAR_AND_TMS_DOSIMETRY,
        "hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SYNTHESIZE_SAR_INSAR_RADAR_AND_RCS,
        "hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_COUPLE_EMI_EMC_TRANSMISSION_LINE_AND_LIGHTNING_SURGE,
        "qualia.physics.solve_compressible_euler_navier_stokes_shock_waves" => BOUNDS_QUALIA_PHYSICS_SOLVE_COMPRESSIBLE_EULER_NAVIER_STOKES_SHOCK_WAVES,
        "qualia.physics.step_discrete_element_granular_and_avalanche" => BOUNDS_QUALIA_PHYSICS_STEP_DISCRETE_ELEMENT_GRANULAR_AND_AVALANCHE,
        "qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip" => BOUNDS_QUALIA_PHYSICS_SOLVE_MICROFLUIDIC_ELECTROKINETIC_AND_CAPILLARY_LAB_ON_CHIP,
        "qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics" => BOUNDS_QUALIA_PHYSICS_SOLVE_COUPLED_BIOT_THERMO_HYDRO_MECHANICAL_POROMECHANICS,
        "qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system" => BOUNDS_QUALIA_PHYSICS_COMPOSE_MULTIPHYSICS_BOND_GRAPH_PORT_HAMILTONIAN_SYSTEM,
        "qualia.matter.minimize_calphad_multicomponent_phase_diagram" => BOUNDS_QUALIA_MATTER_MINIMIZE_CALPHAD_MULTICOMPONENT_PHASE_DIAGRAM,
        "qualia.matter.evolve_polycrystal_sintering_and_grain_growth" => BOUNDS_QUALIA_MATTER_EVOLVE_POLYCRYSTAL_SINTERING_AND_GRAIN_GROWTH,
        "qualia.matter.solve_newman_porous_electrode_battery_and_corrosion" => BOUNDS_QUALIA_MATTER_SOLVE_NEWMAN_POROUS_ELECTRODE_BATTERY_AND_CORROSION,
        "qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe" => BOUNDS_QUALIA_MATTER_SOLVE_NUCLEATE_BOILING_CONDENSATION_AND_HEAT_PIPE,
        "qualia.matter.solve_polymer_membrane_sorption_and_pervaporation" => BOUNDS_QUALIA_MATTER_SOLVE_POLYMER_MEMBRANE_SORPTION_AND_PERVAPORATION,
        "qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover" => BOUNDS_QUALIA_CHEMISTRY_GENERATE_MICROKINETIC_MECHANISM_AND_CATALYTIC_TURNOVER,
        "qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation" => BOUNDS_QUALIA_CHEMISTRY_SOLVE_AQUEOUS_SPECIATION_REDOX_PH_AND_MINERAL_SATURATION,
        "qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography" => BOUNDS_QUALIA_CHEMISTRY_SIMULATE_MULTISTAGE_DISTILLATION_ABSORPTION_AND_CHROMATOGRAPHY,
        "qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry" => BOUNDS_QUALIA_CHEMISTRY_SOLVE_PHOTOCHEMICAL_JABLONSKI_FRET_AND_ACTINOMETRY,
        "qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd" => BOUNDS_QUALIA_CHEMISTRY_ANALYZE_CRYSTALLOGRAPHIC_SPACEGROUP_CIF_AND_PXRD,
        "qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec" => BOUNDS_QUALIA_QUANTUM_SIMULATE_STABILIZER_CLIFFORD_AND_SURFACE_CODE_QEC,
        "qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz" => BOUNDS_QUALIA_QUANTUM_COMPILE_AND_OPTIMIZE_VQE_QAOA_HARDWARE_ANSATZ,
        "qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock" => BOUNDS_QUALIA_QUANTUM_SOLVE_CAVITY_QED_JAYNES_CUMMINGS_AND_BOSONIC_FOCK,
        "qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport" => BOUNDS_QUALIA_QUANTUM_SOLVE_NEGF_KELDYSH_NANOSCALE_QUANTUM_TRANSPORT,
        "qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences" => BOUNDS_QUALIA_QUANTUM_SIMULATE_SPIN_HAMILTONIAN_NMR_EPR_PULSE_SEQUENCES,
        "qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph" => BOUNDS_QUALIA_SENSING_CALIBRATE_AND_FUSE_IMU_GNSS_LIDAR_CAMERA_FACTOR_GRAPH,
        "qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera" => BOUNDS_QUALIA_SENSING_BEAMFORM_PHASED_ARRAY_SONAR_NDT_AND_ACOUSTIC_CAMERA,
        "qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging" => BOUNDS_QUALIA_SENSING_UNMIX_HYPERSPECTRAL_ENDMEMBERS_AND_GAS_PLUME_IMAGING,
        "qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow" => BOUNDS_QUALIA_SENSING_RECONSTRUCT_NEUROMORPHIC_EVENT_CAMERA_HDR_AND_FLOW,
        "qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors" => BOUNDS_QUALIA_SENSING_INVERT_QUANTUM_NV_MAGNETOMETRY_AND_GRAVIMETRY_TENSORS,
        "hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter" => BOUNDS_HYPERMEDIA_CONTROL_SOLVE_REALTIME_NMPC_AND_CBF_QP_SAFETY_FILTER,
        "hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller" => BOUNDS_HYPERMEDIA_CONTROL_SYNTHESIZE_HINFINITY_LQR_AND_MU_ROBUST_CONTROLLER,
        "hypermedia.control.verify_hybrid_automata_and_stl_reachability" => BOUNDS_HYPERMEDIA_CONTROL_VERIFY_HYBRID_AUTOMATA_AND_STL_REACHABILITY,
        "hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation" => BOUNDS_HYPERMEDIA_CONTROL_DIAGNOSE_FAULT_ISOLATION_AND_RECONFIGURE_ALLOCATION,
        "hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin" => BOUNDS_HYPERMEDIA_CONTROL_COMPILE_IEC61131_ST_SFC_AND_OPCUA_TSN_TWIN,
        "hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc" => BOUNDS_HYPERMEDIA_ROBOTICS_SOLVE_CENTROIDAL_WHOLE_BODY_LEGGED_LOCOMOTION_MPC,
        "hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation" => BOUNDS_HYPERMEDIA_ROBOTICS_PLAN_DEXTEROUS_FORCE_CLOSURE_GRASP_AND_TACTILE_MANIPULATION,
        "hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse" => BOUNDS_HYPERMEDIA_ROBOTICS_SOLVE_COSSERAT_PNEUMATIC_TENDON_SOFT_ROBOT_INVERSE,
        "qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield" => BOUNDS_QUALIA_MATERIALS_SOLVE_CRYSTAL_PLASTICITY_FFT_AND_ANISOTROPIC_YIELD,
        "qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue" => BOUNDS_QUALIA_MATERIALS_PROPAGATE_XFEM_COHESIVE_FRACTURE_AND_PARIS_FATIGUE,
        "qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep" => BOUNDS_QUALIA_MATERIALS_EVALUATE_ARCHARD_TRIBOLOGY_ELASTOHYDRODYNAMIC_AND_CREEP,
        "qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition" => BOUNDS_QUALIA_MATH_SOLVE_GROEBNER_BASIS_AND_CYLINDRICAL_ALGEBRAIC_DECOMPOSITION,
        "qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus" => BOUNDS_QUALIA_MATH_EVALUATE_CLIFFORD_GEOMETRIC_ALGEBRA_AND_EXTERIOR_CALCULUS,
        "qualia.math.certify_interval_affine_and_taylor_model_enclosures" => BOUNDS_QUALIA_MATH_CERTIFY_INTERVAL_AFFINE_AND_TAYLOR_MODEL_ENCLOSURES,
        "qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics" => BOUNDS_QUALIA_MATH_TRANSFORM_SYMBOLIC_LAPLACE_FOURIER_Z_AND_ASYMPTOTICS,
        "qualia.math.analyze_matroids_polya_symmetry_and_generating_functions" => BOUNDS_QUALIA_MATH_ANALYZE_MATROIDS_POLYA_SYMMETRY_AND_GENERATING_FUNCTIONS,
        "qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering" => BOUNDS_QUALIA_STATISTICS_SAMPLE_BAYESIAN_HMC_NUTS_AND_SMC_TEMPERING,
        "qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects" => BOUNDS_QUALIA_STATISTICS_DISCOVER_CAUSAL_DAG_AND_ESTIMATE_DO_CALCULUS_EFFECTS,
        "qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging" => BOUNDS_QUALIA_STATISTICS_INTERPOLATE_GAUSSIAN_PROCESS_SPATIOTEMPORAL_KRIGING,
        "qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas" => BOUNDS_QUALIA_STATISTICS_FIT_EXTREME_VALUE_GEV_GPD_AND_VINE_COPULAS,
        "qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets" => BOUNDS_QUALIA_STATISTICS_CALIBRATE_SPLIT_ADAPTIVE_CONFORMAL_PREDICTION_SETS,
        "qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs" => BOUNDS_QUALIA_TOPOLOGY_EXTRACT_DISCRETE_MORSE_SMALE_COMPLEX_AND_PERSISTENCE_PAIRS,
        "qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper" => BOUNDS_QUALIA_TOPOLOGY_COMPUTE_REEB_CONTOUR_TREE_AND_MULTISCALE_MAPPER,
        "qualia.topology.decompose_hodge_helmholtz_harmonic_kforms" => BOUNDS_QUALIA_TOPOLOGY_DECOMPOSE_HODGE_HELMHOLTZ_HARMONIC_KFORMS,
        "qualia.topology.classify_knot_braid_invariants_and_polymer_writhe" => BOUNDS_QUALIA_TOPOLOGY_CLASSIFY_KNOT_BRAID_INVARIANTS_AND_POLYMER_WRITHE,
        "qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions" => BOUNDS_QUALIA_TOPOLOGY_SOLVE_NONLINEAR_CELLULAR_SHEAF_LAPLACIAN_AND_OBSTRUCTIONS,
        "qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh" => BOUNDS_QUALIA_GEOMETRY_GENERATE_QUALITY_TETRAHEDRAL_AND_HEX_DOMINANT_MESH,
        "qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi" => BOUNDS_QUALIA_GEOMETRY_COMPUTE_EXACT_POLYHEDRAL_GEODESICS_AND_VORONOI,
        "qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility" => BOUNDS_QUALIA_GEOMETRY_COMPUTE_MINKOWSKI_SUM_SWEPT_VOLUME_AND_VISIBILITY,
        "qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams" => BOUNDS_QUALIA_GEOMETRY_SOLVE_WASSERSTEIN_OPTIMAL_TRANSPORT_AND_POWER_DIAGRAMS,
        "qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics" => BOUNDS_QUALIA_GEOMETRY_DESIGN_DEVELOPABLE_SURFACES_AND_RIGID_ORIGAMI_KINEMATICS,
        "qualia.science.derive_buckingham_pi_dimensionless_groups_and_scaling" => BOUNDS_QUALIA_SCIENCE_DERIVE_BUCKINGHAM_PI_DIMENSIONLESS_GROUPS_AND_SCALING,
        "qualia.science.audit_noether_conservation_symplecticity_and_entropy" => BOUNDS_QUALIA_SCIENCE_AUDIT_NOETHER_CONSERVATION_SYMPLECTICITY_AND_ENTROPY,
        "qualia.science.compute_sobol_indices_and_polynomial_chaos_uq" => BOUNDS_QUALIA_SCIENCE_COMPUTE_SOBOL_INDICES_AND_POLYNOMIAL_CHAOS_UQ,
        "qualia.science.certify_method_of_manufactured_solutions_order" => BOUNDS_QUALIA_SCIENCE_CERTIFY_METHOD_OF_MANUFACTURED_SOLUTIONS_ORDER,
        "qualia.solvers.solve_sparse_amg_krylov_and_shift_invert_eigen" => BOUNDS_QUALIA_SOLVERS_SOLVE_SPARSE_AMG_KRYLOV_AND_SHIFT_INVERT_EIGEN,
        "qualia.solvers.integrate_stiff_imex_bdf_and_symplectic_dae" => BOUNDS_QUALIA_SOLVERS_INTEGRATE_STIFF_IMEX_BDF_AND_SYMPLECTIC_DAE,
        "qualia.solvers.solve_conic_socp_sdp_and_mixed_integer_branch_cut" => BOUNDS_QUALIA_SOLVERS_SOLVE_CONIC_SOCP_SDP_AND_MIXED_INTEGER_BRANCH_CUT,
        "qualia.solvers.optimize_multiobjective_pareto_nsga3_and_mobo" => BOUNDS_QUALIA_SOLVERS_OPTIMIZE_MULTIOBJECTIVE_PARETO_NSGA3_AND_MOBO,
        "qualia.solvers.compress_hierarchical_hmatrix_fmm_and_tensor_train" => BOUNDS_QUALIA_SOLVERS_COMPRESS_HIERARCHICAL_HMATRIX_FMM_AND_TENSOR_TRAIN,
        "qualia.category.compose_wiring_diagram_operad_and_open_systems" => BOUNDS_QUALIA_CATEGORY_COMPOSE_WIRING_DIAGRAM_OPERAD_AND_OPEN_SYSTEMS,
        "qualia.category.rewrite_attributed_cset_double_pushout_dpo" => BOUNDS_QUALIA_CATEGORY_REWRITE_ATTRIBUTED_CSET_DOUBLE_PUSHOUT_DPO,
        "qualia.category.evaluate_bidirectional_lens_prism_and_polynomial_coalgebra" => BOUNDS_QUALIA_CATEGORY_EVALUATE_BIDIRECTIONAL_LENS_PRISM_AND_POLYNOMIAL_COALGEBRA,
        "qualia.category.normalize_monoidal_string_diagram_and_frobenius_zx" => BOUNDS_QUALIA_CATEGORY_NORMALIZE_MONOIDAL_STRING_DIAGRAM_AND_FROBENIUS_ZX,
        "qualia.category.synchronize_grothendieck_indexed_multimodel_schema" => BOUNDS_QUALIA_CATEGORY_SYNCHRONIZE_GROTHENDIECK_INDEXED_MULTIMODEL_SCHEMA,
        "qualia.logic.model_check_ltl_ctl_and_timed_automata" => BOUNDS_QUALIA_LOGIC_MODEL_CHECK_LTL_CTL_AND_TIMED_AUTOMATA,
        "qualia.logic.resolve_defeasible_deontic_obligation_permission_norms" => BOUNDS_QUALIA_LOGIC_RESOLVE_DEFEASIBLE_DEONTIC_OBLIGATION_PERMISSION_NORMS,
        "qualia.logic.verify_separation_logic_capabilities_and_linear_ownership" => BOUNDS_QUALIA_LOGIC_VERIFY_SEPARATION_LOGIC_CAPABILITIES_AND_LINEAR_OWNERSHIP,
        "qualia.logic.evaluate_stratified_datalog_and_answer_set_programming" => BOUNDS_QUALIA_LOGIC_EVALUATE_STRATIFIED_DATALOG_AND_ANSWER_SET_PROGRAMMING,
        "qualia.logic.check_drat_frat_lfsc_and_inductive_proof_certificates" => BOUNDS_QUALIA_LOGIC_CHECK_DRAT_FRAT_LFSC_AND_INDUCTIVE_PROOF_CERTIFICATES,
        "hypermedia.vector.fit_clothoid_euler_spiral_and_log_aesthetic_curves" => BOUNDS_HYPERMEDIA_VECTOR_FIT_CLOTHOID_EULER_SPIRAL_AND_LOG_AESTHETIC_CURVES,
        "hypermedia.vector.solve_exact_bezier_intersections_and_bitangents" => BOUNDS_HYPERMEDIA_VECTOR_SOLVE_EXACT_BEZIER_INTERSECTIONS_AND_BITANGENTS,
        "hypermedia.vector.compute_generalized_winding_number_and_green_moments" => BOUNDS_HYPERMEDIA_VECTOR_COMPUTE_GENERALIZED_WINDING_NUMBER_AND_GREEN_MOMENTS,
        "hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports" => BOUNDS_HYPERMEDIA_FABRICATION_SLICE_MULTIMATERIAL_FFF_SLA_AND_ORGANIC_TREE_SUPPORTS,
        "hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam" => BOUNDS_HYPERMEDIA_FABRICATION_PLAN_LASER_PLASMA_WATERJET_KERF_AND_PIERCE_CAM,
        "hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam" => BOUNDS_HYPERMEDIA_FABRICATION_PLAN_4AXIS_WIRE_EDM_AND_6AXIS_ROBOTIC_WAAM,
        "qualia.knowledge.evaluate_sparql12_property_paths_and_aggregates" => BOUNDS_QUALIA_KNOWLEDGE_EVALUATE_SPARQL12_PROPERTY_PATHS_AND_AGGREGATES,
        "qualia.knowledge.classify_owl2_el_rl_description_logic_ontology" => BOUNDS_QUALIA_KNOWLEDGE_CLASSIFY_OWL2_EL_RL_DESCRIPTION_LOGIC_ONTOLOGY,
        "qualia.knowledge.resolve_aspic_dung_argumentation_and_agm_revision" => BOUNDS_QUALIA_KNOWLEDGE_RESOLVE_ASPIC_DUNG_ARGUMENTATION_AND_AGM_REVISION,
        "qualia.knowledge.align_ontologies_and_map_structural_analogies" => BOUNDS_QUALIA_KNOWLEDGE_ALIGN_ONTOLOGIES_AND_MAP_STRUCTURAL_ANALOGIES,
        "qualia.inference.decode_cfg_shacl_qudt_constrained_p64_stream" => BOUNDS_QUALIA_INFERENCE_DECODE_CFG_SHACL_QUDT_CONSTRAINED_P64_STREAM,
        "qualia.inference.execute_medusa_eagle_speculative_tree_verification" => BOUNDS_QUALIA_INFERENCE_EXECUTE_MEDUSA_EAGLE_SPECULATIVE_TREE_VERIFICATION,
        "qualia.inference.plan_active_inference_expected_free_energy_pomdp" => BOUNDS_QUALIA_INFERENCE_PLAN_ACTIVE_INFERENCE_EXPECTED_FREE_ENERGY_POMDP,
        "qualia.inference.consolidate_episodic_journal_to_semantic_q42" => BOUNDS_QUALIA_INFERENCE_CONSOLIDATE_EPISODIC_JOURNAL_TO_SEMANTIC_Q42,
        "qualia.epistemics.verify_verbatim_span_and_context_entailment" => BOUNDS_QUALIA_EPISTEMICS_VERIFY_VERBATIM_SPAN_AND_CONTEXT_ENTAILMENT,
        "qualia.epistemics.fuse_josang_subjective_logic_dependent_sources" => BOUNDS_QUALIA_EPISTEMICS_FUSE_JOSANG_SUBJECTIVE_LOGIC_DEPENDENT_SOURCES,
        "qualia.epistemics.trace_vim_gum_metrological_calibration_uncertainty" => BOUNDS_QUALIA_EPISTEMICS_TRACE_VIM_GUM_METROLOGICAL_CALIBRATION_UNCERTAINTY,
        "qualia.epistemics.stress_test_premise_fragility_and_abductive_hypotheses" => BOUNDS_QUALIA_EPISTEMICS_STRESS_TEST_PREMISE_FRAGILITY_AND_ABDUCTIVE_HYPOTHESES,
        "qualia.q42.query_bitemporal_valid_and_transaction_time_slice" => BOUNDS_QUALIA_Q42_QUERY_BITEMPORAL_VALID_AND_TRANSACTION_TIME_SLICE,
        "qualia.q42.index_4d_hilbert_rtree_spatiotemporal_nquins" => BOUNDS_QUALIA_Q42_INDEX_4D_HILBERT_RTREE_SPATIOTEMPORAL_NQUINS,
        "qualia.q42.compact_and_rekey_q42lex_v4_dictionary" => BOUNDS_QUALIA_Q42_COMPACT_AND_REKEY_Q42LEX_V4_DICTIONARY,
        "qualia.q42.three_way_merge_named_graphs_with_semantic_conflict_ast" => BOUNDS_QUALIA_Q42_THREE_WAY_MERGE_NAMED_GRAPHS_WITH_SEMANTIC_CONFLICT_AST,
        "qualia.graph.mine_vf3_subgraph_isomorphism_and_frequent_motifs" => BOUNDS_QUALIA_GRAPH_MINE_VF3_SUBGRAPH_ISOMORPHISM_AND_FREQUENT_MOTIFS,
        "qualia.graph.analyze_link_streams_and_temporal_community_evolution" => BOUNDS_QUALIA_GRAPH_ANALYZE_LINK_STREAMS_AND_TEMPORAL_COMMUNITY_EVOLUTION,
        "qualia.graph.canonicalize_rdfc10_and_selective_merkle_proof" => BOUNDS_QUALIA_GRAPH_CANONICALIZE_RDFC10_AND_SELECTIVE_MERKLE_PROOF,
        "qualia.graph.compute_spectral_laplacian_alignment_and_ged" => BOUNDS_QUALIA_GRAPH_COMPUTE_SPECTRAL_LAPLACIAN_ALIGNMENT_AND_GED,
        "qualia.linguistics.transduce_finite_state_morphology_and_polysynthetic_gloss" => BOUNDS_QUALIA_LINGUISTICS_TRANSDUCE_FINITE_STATE_MORPHOLOGY_AND_POLYSYNTHETIC_GLOSS,
        "qualia.linguistics.parse_universal_dependencies_and_semantic_role_frames" => BOUNDS_QUALIA_LINGUISTICS_PARSE_UNIVERSAL_DEPENDENCIES_AND_SEMANTIC_ROLE_FRAMES,
        "qualia.linguistics.reconstruct_diachronic_sound_laws_and_cognate_phylogeny" => BOUNDS_QUALIA_LINGUISTICS_RECONSTRUCT_DIACHRONIC_SOUND_LAWS_AND_COGNATE_PHYLOGENY,
        "qualia.linguistics.resolve_coreference_chains_and_rhetorical_structure_rst" => BOUNDS_QUALIA_LINGUISTICS_RESOLVE_COREFERENCE_CHAINS_AND_RHETORICAL_STRUCTURE_RST,
        "qualia.narrative.direct_dramatic_tension_arc_and_social_physics" => BOUNDS_QUALIA_NARRATIVE_DIRECT_DRAMATIC_TENSION_ARC_AND_SOCIAL_PHYSICS,
        "qualia.narrative.maintain_epistemic_npc_belief_and_rumor_propagation" => BOUNDS_QUALIA_NARRATIVE_MAINTAIN_EPISTEMIC_NPC_BELIEF_AND_RUMOR_PROPAGATION,
        "qualia.narrative.verify_procedural_quest_and_mystery_clue_solvability" => BOUNDS_QUALIA_NARRATIVE_VERIFY_PROCEDURAL_QUEST_AND_MYSTERY_CLUE_SOLVABILITY,
        "qualia.narrative.index_comparative_folklore_narratological_motifs" => BOUNDS_QUALIA_NARRATIVE_INDEX_COMPARATIVE_FOLKLORE_NARRATOLOGICAL_MOTIFS,
        "qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence" => BOUNDS_QUALIA_POET_REFACTOR_RHETORICAL_OUTLINE_AND_WEAVE_LIVE_EVIDENCE,
        "qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper" => BOUNDS_QUALIA_POET_COMPILE_LITERATE_VIBE_NOTEBOOK_TO_REPRODUCIBLE_PAPER,
        "qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load" => BOUNDS_QUALIA_POET_ADAPT_WORKSPACE_DENSITY_TO_SANCTUARY_COGNITIVE_LOAD,
        "qualia.poet.branch_and_navigate_semantic_undo_provenance_dag" => BOUNDS_QUALIA_POET_BRANCH_AND_NAVIGATE_SEMANTIC_UNDO_PROVENANCE_DAG,
        "qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects" => BOUNDS_QUALIA_VIBE_TYPECHECK_QUDT_DIMENSIONS_LINEAR_HANDLES_AND_EFFECTS,
        "qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory" => BOUNDS_QUALIA_VIBE_SUPEROPTIMIZE_VBC_PIPELINE_AND_BOUND_WCET_MEMORY,
        "qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript" => BOUNDS_QUALIA_VIBE_ROUNDTRIP_VISUAL_NODEGRAPH_AND_FORMATTED_VIBESCRIPT,
        "qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay" => BOUNDS_QUALIA_VIBE_MIGRATE_DEPRECATED_MORPHISM_CALLS_AND_VERIFY_REPLAY,
        "qualia.vision.track_3d_multi_object_kalman_hungarian_reid" => BOUNDS_QUALIA_VISION_TRACK_3D_MULTI_OBJECT_KALMAN_HUNGARIAN_REID,
        "qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals" => BOUNDS_QUALIA_VISION_RECONSTRUCT_PHOTOMETRIC_STEREO_AND_DEFLECTOMETRY_NORMALS,
        "qualia.vision.estimate_monocular_metric_depth_and_surface_normals" => BOUNDS_QUALIA_VISION_ESTIMATE_MONOCULAR_METRIC_DEPTH_AND_SURFACE_NORMALS,
        "qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig" => BOUNDS_QUALIA_VISION_CALIBRATE_MULTI_CAMERA_CHARUCO_AND_EXTRINSIC_RIG,
        "hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas" => BOUNDS_HYPERMEDIA_IMAGE_RECOGNIZE_MULTILINGUAL_OCR_TABLES_AND_MATH_FORMULAS,
        "hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks" => BOUNDS_HYPERMEDIA_IMAGE_SEGMENT_PANOPTIC_INSTANCE_AND_INTERACTIVE_PROMPT_MASKS,
        "hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton" => BOUNDS_HYPERMEDIA_IMAGE_COMPUTE_MORPHOLOGICAL_WATERSHED_GRANULOMETRY_AND_SKELETON,
        "hypermedia.image.register_multimodal_medical_satellite_deformable_bspline" => BOUNDS_HYPERMEDIA_IMAGE_REGISTER_MULTIMODAL_MEDICAL_SATELLITE_DEFORMABLE_BSPLINE,
        "qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag" => BOUNDS_QUALIA_COMPUTE_FUSE_AND_TILE_WGSL_SPIRV_COMPUTE_DAG,
        "qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp" => BOUNDS_QUALIA_COMPUTE_EMULATE_BIT_EXACT_CROSS_VENDOR_DETERMINISTIC_FP,
        "qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence" => BOUNDS_QUALIA_COMPUTE_FUZZ_DIFFERENTIAL_CPU_GPU_NPU_EQUIVALENCE,
        "qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming" => BOUNDS_QUALIA_COMPUTE_SCHEDULE_OUT_OF_CORE_NVME_VRAM_TILE_STREAMING,
        "qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer" => BOUNDS_QUALIA_AI_TRACE_MECHANISTIC_SAE_ATTRIBUTION_CIRCUITS_AND_STEER,
        "qualia.ai.finetune_local_lora_dora_under_renyi_dp" => BOUNDS_QUALIA_AI_FINETUNE_LOCAL_LORA_DORA_UNDER_RENYI_DP,
        "qualia.ai.audit_canary_memorization_and_subgroup_calibration" => BOUNDS_QUALIA_AI_AUDIT_CANARY_MEMORIZATION_AND_SUBGROUP_CALIBRATION,
        "qualia.ai.curate_deduplicate_and_value_training_commons_shapley" => BOUNDS_QUALIA_AI_CURATE_DEDUPLICATE_AND_VALUE_TRAINING_COMMONS_SHAPLEY,
        "qualia.governance.audit_informatics_fiduciary_loyalty_care_confidentiality" => BOUNDS_QUALIA_GOVERNANCE_AUDIT_INFORMATICS_FIDUCIARY_LOYALTY_CARE_CONFIDENTIALITY,
        "qualia.governance.tally_deliberative_quadratic_ranked_and_conviction_votes" => BOUNDS_QUALIA_GOVERNANCE_TALLY_DELIBERATIVE_QUADRATIC_RANKED_AND_CONVICTION_VOTES,
        "qualia.governance.enforce_indigenous_care_tk_bc_seasonal_and_kinship_protocols" => BOUNDS_QUALIA_GOVERNANCE_ENFORCE_INDIGENOUS_CARE_TK_BC_SEASONAL_AND_KINSHIP_PROTOCOLS,
        "qualia.governance.reconcile_multijurisdictional_regulatory_and_safety_gates" => BOUNDS_QUALIA_GOVERNANCE_RECONCILE_MULTIJURISDICTIONAL_REGULATORY_AND_SAFETY_GATES,
        "qualia.rights.compute_udhr27_derivative_lineage_royalty_waterfall" => BOUNDS_QUALIA_RIGHTS_COMPUTE_UDHR27_DERIVATIVE_LINEAGE_ROYALTY_WATERFALL,
        "qualia.rights.evaluate_purpose_time_embodiment_scoped_usage_grants" => BOUNDS_QUALIA_RIGHTS_EVALUATE_PURPOSE_TIME_EMBODIMENT_SCOPED_USAGE_GRANTS,
        "qualia.rights.solve_transitive_license_algebra_compatibility" => BOUNDS_QUALIA_RIGHTS_SOLVE_TRANSITIVE_LICENSE_ALGEBRA_COMPATIBILITY,
        "qualia.rights.notarize_prior_art_and_counter_misappropriation_dossier" => BOUNDS_QUALIA_RIGHTS_NOTARIZE_PRIOR_ART_AND_COUNTER_MISAPPROPRIATION_DOSSIER,
        "qualia.cooperative.allocate_rochdale_patronage_dividends_and_capital_accounts" => BOUNDS_QUALIA_COOPERATIVE_ALLOCATE_ROCHDALE_PATRONAGE_DIVIDENDS_AND_CAPITAL_ACCOUNTS,
        "qualia.cooperative.orchestrate_escrow_milestone_and_bill_of_lading_chain" => BOUNDS_QUALIA_COOPERATIVE_ORCHESTRATE_ESCROW_MILESTONE_AND_BILL_OF_LADING_CHAIN,
        "qualia.cooperative.match_commons_stewardship_bounties_and_peer_review" => BOUNDS_QUALIA_COOPERATIVE_MATCH_COMMONS_STEWARDSHIP_BOUNTIES_AND_PEER_REVIEW,
        "qualia.cooperative.clear_multilateral_mutual_credit_cycles" => BOUNDS_QUALIA_COOPERATIVE_CLEAR_MULTILATERAL_MUTUAL_CREDIT_CYCLES,
        "qualia.economics.solve_multiregional_leontief_exergy_material_footprint" => BOUNDS_QUALIA_ECONOMICS_SOLVE_MULTIREGIONAL_LEONTIEF_EXERGY_MATERIAL_FOOTPRINT,
        "qualia.economics.clear_vcg_combinatorial_and_double_auction_markets" => BOUNDS_QUALIA_ECONOMICS_CLEAR_VCG_COMBINATORIAL_AND_DOUBLE_AUCTION_MARKETS,
        "qualia.economics.step_stock_flow_consistent_ecological_macroeconomics" => BOUNDS_QUALIA_ECONOMICS_STEP_STOCK_FLOW_CONSISTENT_ECOLOGICAL_MACROECONOMICS,
        "qualia.economics.evaluate_mutual_aid_actuarial_ruin_and_reinsurance_pool" => BOUNDS_QUALIA_ECONOMICS_EVALUATE_MUTUAL_AID_ACTUARIAL_RUIN_AND_REINSURANCE_POOL,
        "qualia.privacy.anonymize_voice_timbre_gait_skeleton_and_3d_lidar" => BOUNDS_QUALIA_PRIVACY_ANONYMIZE_VOICE_TIMBRE_GAIT_SKELETON_AND_3D_LIDAR,
        "qualia.privacy.cloak_spatiotemporal_trajectories_and_tabular_k_anonymity" => BOUNDS_QUALIA_PRIVACY_CLOAK_SPATIOTEMPORAL_TRAJECTORIES_AND_TABULAR_K_ANONYMITY,
        "qualia.privacy.present_unlinkable_selective_disclosure_credential" => BOUNDS_QUALIA_PRIVACY_PRESENT_UNLINKABLE_SELECTIVE_DISCLOSURE_CREDENTIAL,
        "qualia.privacy.audit_sanctuary_information_flow_taint_and_exfiltration" => BOUNDS_QUALIA_PRIVACY_AUDIT_SANCTUARY_INFORMATION_FLOW_TAINT_AND_EXFILTRATION,
        "qualia.crypto.ratchet_pq_mls_treekem_group_session" => BOUNDS_QUALIA_CRYPTO_RATCHET_PQ_MLS_TREEKEM_GROUP_SESSION,
        "qualia.crypto.execute_threshold_frost_and_pq_multisig_ceremony" => BOUNDS_QUALIA_CRYPTO_EXECUTE_THRESHOLD_FROST_AND_PQ_MULTISIG_CEREMONY,
        "qualia.crypto.query_private_information_retrieval_pir_commons_index" => BOUNDS_QUALIA_CRYPTO_QUERY_PRIVATE_INFORMATION_RETRIEVAL_PIR_COMMONS_INDEX,
        "qualia.crypto.verify_merkle_transparency_gossip_and_inclusion" => BOUNDS_QUALIA_CRYPTO_VERIFY_MERKLE_TRANSPARENCY_GOSSIP_AND_INCLUSION,
        "qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate" => BOUNDS_QUALIA_PROVENANCE_SEAL_CAPTURE_SENSOR_C2PA_QECP_BIRTH_CERTIFICATE,
        "qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash" => BOUNDS_QUALIA_PROVENANCE_FINGERPRINT_ROBUST_3D_MESH_AUDIO_VIDEO_PERCEPTUAL_HASH,
        "qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain" => BOUNDS_QUALIA_PROVENANCE_VERIFY_EPCIS_SUPPLY_CHAIN_CUSTODY_AND_COLD_CHAIN,
        "qualia.provenance.attest_reproducible_hermetic_build_slsa" => BOUNDS_QUALIA_PROVENANCE_ATTEST_REPRODUCIBLE_HERMETIC_BUILD_SLSA,
        "qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons" => BOUNDS_QUALIA_ACCESSIBILITY_SONIFY_3D_OPENWORLD_ECHOLOCATION_AND_NAV_BEACONS,
        "qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional" => BOUNDS_QUALIA_ACCESSIBILITY_TRANSLATE_SIGN_LANGUAGE_POSE_GLOSS_SIGML_BIDIRECTIONAL,
        "qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input" => BOUNDS_QUALIA_ACCESSIBILITY_DRIVE_GAZE_DWELL_SWITCH_SCAN_AND_SIP_PUFF_INPUT,
        "qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope" => BOUNDS_QUALIA_ACCESSIBILITY_MODULATE_NEURODIVERGENT_SENSORY_OVERLOAD_ENVELOPE,
        "qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog" => BOUNDS_QUALIA_CONTAINER_CHUNK_FASTCDC_DEDUPLICATE_ACROSS_HMC_CATALOG,
        "qualia.container.mux_progressive_salience_foveated_hmc_stream" => BOUNDS_QUALIA_CONTAINER_MUX_PROGRESSIVE_SALIENCE_FOVEATED_HMC_STREAM,
        "qualia.container.verify_referential_closure_and_gc_orphan_chunks" => BOUNDS_QUALIA_CONTAINER_VERIFY_REFERENTIAL_CLOSURE_AND_GC_ORPHAN_CHUNKS,
        "qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap" => BOUNDS_QUALIA_CONTAINER_TRANSCODE_OCI_FLATPAK_APPIMAGE_TO_SANDBOXED_QAP,
        "qualia.network.multiplex_quic_webtransport_datagram_and_streams" => BOUNDS_QUALIA_NETWORK_MULTIPLEX_QUIC_WEBTRANSPORT_DATAGRAM_AND_STREAMS,
        "qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles" => BOUNDS_QUALIA_NETWORK_ROUTE_DELAY_TOLERANT_DTN_BUSHLAND_MESH_BUNDLES,
        "qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf" => BOUNDS_QUALIA_NETWORK_ROUTE_SPHINX_MIXNET_ANONYMOUS_RENDEZVOUS_QDNF,
        "qualia.network.disseminate_plumtree_geographic_pubsub_gossip" => BOUNDS_QUALIA_NETWORK_DISSEMINATE_PLUMTREE_GEOGRAPHIC_PUBSUB_GOSSIP,
        "qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys" => BOUNDS_QUALIA_ANVIL_ATTEST_PKVM_SEV_CCA_HARDWARE_ROOT_AND_SEAL_KEYS,
        "qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute" => BOUNDS_QUALIA_ANVIL_SCHEDULE_DVFS_THERMAL_BATTERY_HETEROGENEOUS_COMPUTE,
        "qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation" => BOUNDS_QUALIA_ANVIL_VERIFY_CONSTANT_TIME_SIDECHANNEL_AND_DMA_IOMMU_ISOLATION,
        "qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals" => BOUNDS_QUALIA_ANVIL_BRIDGE_CAPABILITY_GATED_GPIO_I2C_CAN_SDR_PERIPHERALS,
        "qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction" => BOUNDS_QUALIA_STORAGE_MANAGE_NVME_ZNS_APPEND_LOG_AND_ZERO_GC_COMPACTION,
        "qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes" => BOUNDS_QUALIA_STORAGE_SHARD_REED_SOLOMON_AND_REGENERATING_ERASURE_CODES,
        "qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot" => BOUNDS_QUALIA_STORAGE_SCRUB_BLAKE3_BAO_MERKLE_TREE_AND_SELF_HEAL_BITROT,
        "qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive" => BOUNDS_QUALIA_STORAGE_PACK_SELF_DESCRIBING_OPTICAL_M_DISC_TAPE_CENTURY_ARCHIVE,
        "hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline" => BOUNDS_HYPERMEDIA_INTERCHANGE_MAP_CROSS_STANDARD_GIS_BIM_CAD_DCC_BATCH_PIPELINE,
        "qualia.interchange.normalize_library_of_congress_preservation_formats" => BOUNDS_QUALIA_INTERCHANGE_NORMALIZE_LIBRARY_OF_CONGRESS_PRESERVATION_FORMATS,
        "qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc" => BOUNDS_QUALIA_INTERCHANGE_TRANSCODE_JUPYTER_QUARTO_RMARKDOWN_TO_POET_HMC,
        "qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound" => BOUNDS_QUALIA_INTERCHANGE_CERTIFY_ROUNDTRIP_SEMANTIC_AND_GEOMETRIC_LOSS_BOUND,
        "qualia.biosphere.step_arthropod_gait_and_cuticle_emf" => BOUNDS_QUALIA_BIOSPHERE_STEP_ARTHROPOD_GAIT_AND_CUTICLE_EMF,
        "qualia.anatomy.admit_skl2_enthesis_and_lineage_weights" => BOUNDS_QUALIA_ANATOMY_ADMIT_SKL2_ENTHESIS_AND_LINEAGE_WEIGHTS,
        "hypermedia.manifold.weld_multibranch_sdf_collar_junction" => BOUNDS_HYPERMEDIA_MANIFOLD_WELD_MULTIBRANCH_SDF_COLLAR_JUNCTION,
        "qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence" => BOUNDS_QUALIA_BIOSPHERE_GROW_MYCELIUM_ANASTOMOSIS_AND_BIOLUMINESCENCE,
        "qualia.biosphere.step_slime_mold_splash_cup_and_lichen" => BOUNDS_QUALIA_BIOSPHERE_STEP_SLIME_MOLD_SPLASH_CUP_AND_LICHEN,
        "qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow" => BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_HYDROMETEOR_ICING_AND_NAKAYA_SNOW,
        "qualia.environment.evaluate_orographic_wind_and_canopy_fsi" => BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_OROGRAPHIC_WIND_AND_CANOPY_FSI,
        "qualia.environment.couple_hydro_capillary_intertidal_and_wakes" => BOUNDS_QUALIA_ENVIRONMENT_COUPLE_HYDRO_CAPILLARY_INTERTIDAL_AND_WAKES,
        "qualia.environment.evaluate_atmo_electricity_aeolian_and_halos" => BOUNDS_QUALIA_ENVIRONMENT_EVALUATE_ATMO_ELECTRICITY_AEOLIAN_AND_HALOS,
        "qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus" => BOUNDS_QUALIA_BIOSPHERE_STEP_PYRO_BOTANY_SEROTINY_AND_PYROCUMULUS,
        "qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation" => BOUNDS_QUALIA_BIOSPHERE_STEP_PEDOLOGY_THIXOTROPY_CRACKS_AND_BIOTURBATION,
        "qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception" => BOUNDS_QUALIA_BIOSPHERE_STEP_FAUNA_CPG_RESPIRATION_LWIR_AND_MAGNETORECEPTION,
        "qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons" => BOUNDS_QUALIA_BIOSPHERE_STEP_ECOLOGICAL_TRAMPLING_EPIZOOCHORY_AND_HORIZONS,
        "qualia.biosphere.compile_taxa_catalog_and_holosonic_sector" => BOUNDS_QUALIA_BIOSPHERE_COMPILE_TAXA_CATALOG_AND_HOLOSONIC_SECTOR,
        "qualia.provenance.compile_my_agents_10d_cbld_lineage" => BOUNDS_QUALIA_PROVENANCE_COMPILE_MY_AGENTS_10D_CBLD_LINEAGE,
        "hypermedia.acoustics.decode_ogg_opus_and_aac" => BOUNDS_HYPERMEDIA_ACOUSTICS_DECODE_OGG_OPUS_AND_AAC,
        "hypermedia.chronicle.decode_h264_avc_and_dnxhr" => BOUNDS_HYPERMEDIA_CHRONICLE_DECODE_H264_AVC_AND_DNXHR,
        "hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm" => BOUNDS_HYPERMEDIA_CHRONICLE_MUX_DEMUX_MPEGTS_AND_MATROSKA_WEBM,
        "hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions" => BOUNDS_HYPERMEDIA_CHRONICLE_TRANSCODE_EDL_FCPXML_OTIO_AND_CEA_CAPTIONS,
        "qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation" => BOUNDS_QUALIA_COOPERATIVE_CONSOLIDATE_FIDUCIARY_REVREC_AND_DEPRECIATION,
        "hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx" => BOUNDS_HYPERMEDIA_DISCOURSE_TRANSCODE_OFFICE_HTML_MARKDOWN_RTF_XLSX,
        "hypermedia.surface.import_xcf_openraster_and_affinity" => BOUNDS_HYPERMEDIA_SURFACE_IMPORT_XCF_OPENRASTER_AND_AFFINITY,
        "hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt" => BOUNDS_HYPERMEDIA_LOCUS_INGEST_ADSB_AIS_FILEGDB_MIF_AND_MVT,
        "hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign" => BOUNDS_HYPERMEDIA_DISCOURSE_PROCESS_PDF_ACROFORM_XFDF_AND_PADES_SIGN,
        "hypermedia.discourse.audit_bibliography_and_tex_review_proposals" => BOUNDS_HYPERMEDIA_DISCOURSE_AUDIT_BIBLIOGRAPHY_AND_TEX_REVIEW_PROPOSALS,
        "hypermedia.layout.animate_deck_morph_and_show_timeline" => BOUNDS_HYPERMEDIA_LAYOUT_ANIMATE_DECK_MORPH_AND_SHOW_TIMELINE,
        "hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff" => BOUNDS_HYPERMEDIA_ACOUSTICS_RENDER_PDC_DAW_SESSION_VBAP_AND_AIFF,
        "hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_RECONSTRUCT_RF_CSI_DENSEPOSE_AND_FALL,
        "hypermedia.radiance.distort_resample_and_quantize_32f" => BOUNDS_HYPERMEDIA_RADIANCE_DISTORT_RESAMPLE_AND_QUANTIZE_32F,
        "hypermedia.locus.recognize_gestures_and_shape_builder_planar" => BOUNDS_HYPERMEDIA_LOCUS_RECOGNIZE_GESTURES_AND_SHAPE_BUILDER_PLANAR,
        "hypermedia.radiance.render_vector_gpu_hybrid_and_profile" => BOUNDS_HYPERMEDIA_RADIANCE_RENDER_VECTOR_GPU_HYBRID_AND_PROFILE,
        "hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface" => BOUNDS_HYPERMEDIA_ACOUSTICS_PREVIEW_BOUNDED_PCM_AND_PIXEL_SURFACE,
        "qualia.container.pack_and_verify_qap_package" => BOUNDS_QUALIA_CONTAINER_PACK_AND_VERIFY_QAP_PACKAGE,
        "qualia.container.archive_and_prune_bitemporal_qar" => BOUNDS_QUALIA_CONTAINER_ARCHIVE_AND_PRUNE_BITEMPORAL_QAR,
        "qualia.network.seal_and_verify_qnf_evidence_bundle" => BOUNDS_QUALIA_NETWORK_SEAL_AND_VERIFY_QNF_EVIDENCE_BUNDLE,
        "qualia.container.backup_and_restore_shamir_q42j" => BOUNDS_QUALIA_CONTAINER_BACKUP_AND_RESTORE_SHAMIR_Q42J,
        "qualia.interchange.compile_hcf_and_yaml_ld_q42" => BOUNDS_QUALIA_INTERCHANGE_COMPILE_HCF_AND_YAML_LD_Q42,
        "qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar" => BOUNDS_QUALIA_VIBE_VALIDATE_QUDT_BOUNDS_AND_REVERSIBILITY_SIDECAR,
        "qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87" => BOUNDS_QUALIA_CRYPTO_ENCAPSULATE_XWING_MLKEM768_AND_SIGN_MLDSA87,
        "qualia.crypto.seal_anti_coercion_vault_v2" => BOUNDS_QUALIA_CRYPTO_SEAL_ANTI_COERCION_VAULT_V2,
        "qualia.crypto.evaluate_bfv_homomorphic_circuit" => BOUNDS_QUALIA_CRYPTO_EVALUATE_BFV_HOMOMORPHIC_CIRCUIT,
        "qualia.governance.validate_triad_and_relational_directory" => BOUNDS_QUALIA_GOVERNANCE_VALIDATE_TRIAD_AND_RELATIONAL_DIRECTORY,
        "qualia.economics.meter_five_orthogonal_usage_and_six_currencies" => BOUNDS_QUALIA_ECONOMICS_METER_FIVE_ORTHOGONAL_USAGE_AND_SIX_CURRENCIES,
        "qualia.cooperative.settle_five_rail_wallet_and_iso20022" => BOUNDS_QUALIA_COOPERATIVE_SETTLE_FIVE_RAIL_WALLET_AND_ISO20022,
        "qualia.poet.project_thoughtware_galaxy_and_utf_lexicon" => BOUNDS_QUALIA_POET_PROJECT_THOUGHTWARE_GALAXY_AND_UTF_LEXICON,
        "qualia.wellfair.model_maternal_fetal_dyad_and_birth_record" => BOUNDS_QUALIA_WELLFAIR_MODEL_MATERNAL_FETAL_DYAD_AND_BIRTH_RECORD,
        "qualia.wellfair.compile_visible_human_17system_atlas_10d" => BOUNDS_QUALIA_WELLFAIR_COMPILE_VISIBLE_HUMAN_17SYSTEM_ATLAS_10D,
        "qualia.vision.extract_consent_gated_rppg_evm_and_pad" => BOUNDS_QUALIA_VISION_EXTRACT_CONSENT_GATED_RPPG_EVM_AND_PAD,
        "qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier" => BOUNDS_QUALIA_GOVERNANCE_ENFORCE_DOM_AX1_INTENTECO_POIESIS_DOSSIER,
        "qualia.compute.compile_p64_moe_and_deltanet_cartridge" => BOUNDS_QUALIA_COMPUTE_COMPILE_P64_MOE_AND_DELTANET_CARTRIDGE,
        "hypermedia.layout.compile_aether_holo_glyph_and_hud_256" => BOUNDS_HYPERMEDIA_LAYOUT_COMPILE_AETHER_HOLO_GLYPH_AND_HUD_256,
        "qualia.compute.orchestrate_colab_burst_quarantine_wave" => BOUNDS_QUALIA_COMPUTE_ORCHESTRATE_COLAB_BURST_QUARANTINE_WAVE,
        "hypermedia.locus.import_svg_to_locus_and_gradient_tree" => BOUNDS_HYPERMEDIA_LOCUS_IMPORT_SVG_TO_LOCUS_AND_GRADIENT_TREE,
        "hypermedia.manifold.decompile_10d_to_workspace_handles" => BOUNDS_HYPERMEDIA_MANIFOLD_DECOMPILE_10D_TO_WORKSPACE_HANDLES,
        "hypermedia.geodesy.decompile_m64_to_heightfield_and_strata" => BOUNDS_HYPERMEDIA_GEODESY_DECOMPILE_M64_TO_HEIGHTFIELD_AND_STRATA,
        "hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_DECOMPILE_EMF_TO_FIELD_AND_DIPOLES,
        "hypermedia.acoustics.decode_qac_and_flac_to_multichannel" => BOUNDS_HYPERMEDIA_ACOUSTICS_DECODE_QAC_AND_FLAC_TO_MULTICHANNEL,
        "qualia.container.unpack_hmc_and_apply_delta" => BOUNDS_QUALIA_CONTAINER_UNPACK_HMC_AND_APPLY_DELTA,
        "hypermedia.kinetics.import_lottie_and_retarget_vector" => BOUNDS_HYPERMEDIA_KINETICS_IMPORT_LOTTIE_AND_RETARGET_VECTOR,
        "hypermedia.surface.decompile_materialx_and_openpbr" => BOUNDS_HYPERMEDIA_SURFACE_DECOMPILE_MATERIALX_AND_OPENPBR,
        "hypermedia.interchange.import_urdf_sdf_and_3mf" => BOUNDS_HYPERMEDIA_INTERCHANGE_IMPORT_URDF_SDF_AND_3MF,
        "hypermedia.manifold.import_ifc4x3_bim_to_10d" => BOUNDS_HYPERMEDIA_MANIFOLD_IMPORT_IFC4X3_BIM_TO_10D,
        "hypermedia.radiance.invert_lut_and_fit_color_profile" => BOUNDS_HYPERMEDIA_RADIANCE_INVERT_LUT_AND_FIT_COLOR_PROFILE,
        "hypermedia.discourse.decompile_docx_pptx_and_pdf_tables" => BOUNDS_HYPERMEDIA_DISCOURSE_DECOMPILE_DOCX_PPTX_AND_PDF_TABLES,
        "qualia.category.compute_10d_gtop_pushout_and_multiscale_kan" => BOUNDS_QUALIA_CATEGORY_COMPUTE_10D_GTOP_PUSHOUT_AND_MULTISCALE_KAN,
        "qualia.logic.saturate_relational_egraph_and_smt_theories" => BOUNDS_QUALIA_LOGIC_SATURATE_RELATIONAL_EGRAPH_AND_SMT_THEORIES,
        "hypermedia.interchange.roundtrip_openusd_livrps_and_alembic" => BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_OPENUSD_LIVRPS_AND_ALEMBIC,
        "qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf" => BOUNDS_QUALIA_INTERCHANGE_ROUNDTRIP_CGNS_EXODUS_VTKHDF_SBML_AND_EDF,
        "hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice" => BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_GERBER_X3_ODB_IPC2581_AND_AC_SPICE,
        "hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl" => BOUNDS_HYPERMEDIA_INTERCHANGE_ROUNDTRIP_POLYPHONIC_MUSICXML_MEI_AND_SMUFL,
        "hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep" => BOUNDS_HYPERMEDIA_MANIFOLD_ROUNDTRIP_NURBS_STEP_AP242_PMI_BREP,
        "hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube" => BOUNDS_HYPERMEDIA_INTERCHANGE_TRANSCODE_ARROW_PARQUET_AND_DUCKDB_CUBE,
        "hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse" => BOUNDS_HYPERMEDIA_RADIANCE_SOLVE_FULL_PRB_SVBRDF_AND_SDF_INVERSE,
        "hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_3D_AVM_FDTD_TOPOLOGY_INVERSE,
        "hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse" => BOUNDS_HYPERMEDIA_ACOUSTICS_SEPARATE_CONVOLUTIVE_ILRMA_AND_3D_RIR_INVERSE,
        "hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_3D_NAVIER_STOKES_AND_CONTACT_ADJOINT,
        "hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography" => BOUNDS_HYPERMEDIA_GEODESY_SOLVE_3D_VISCOELASTIC_FWI_TOMOGRAPHY,
        "hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint" => BOUNDS_HYPERMEDIA_KINETICS_OPTIMIZE_STRUCTURAL_SIMP_AND_EIGENMODE_ADJOINT,
        "hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract" => BOUNDS_HYPERMEDIA_ACOUSTICS_INVERT_SYNTHESIZER_PATCH_AND_ARTICULATORY_TRACT,
        "hypermedia.manifold.invert_procedural_grammar_and_allometry" => BOUNDS_HYPERMEDIA_MANIFOLD_INVERT_PROCEDURAL_GRAMMAR_AND_ALLOMETRY,
        "hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume" => BOUNDS_HYPERMEDIA_FABRICATION_RECONSTRUCT_5AXIS_CNC_AND_DEXEL_SWEPT_VOLUME,
        "qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics" => BOUNDS_QUALIA_CHEMISTRY_FIT_AB_INITIO_FORCEFIELD_AND_REACTION_KINETICS,
        "hypermedia.kinetics.invert_motion_capture_to_pga_dynamics" => BOUNDS_HYPERMEDIA_KINETICS_INVERT_MOTION_CAPTURE_TO_PGA_DYNAMICS,
        "hypermedia.surface.inverse_cook_material_graph_params" => BOUNDS_HYPERMEDIA_SURFACE_INVERSE_COOK_MATERIAL_GRAPH_PARAMS,
        "qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman" => BOUNDS_QUALIA_PHYSICS_SOLVE_3D_BOLTZMANN_SN_MC_AND_CRAM_BATEMAN,
        "hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd" => BOUNDS_HYPERMEDIA_ELECTROMAGNETICS_SOLVE_3D3V_RELATIVISTIC_PIC_AND_MHD,
        "qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft" => BOUNDS_QUALIA_QUANTUM_SOLVE_3D_AB_INITIO_MOLECULAR_AND_PERIODIC_DFT,
        "qualia.chemistry.step_all_atom_reactive_md_and_pme" => BOUNDS_QUALIA_CHEMISTRY_STEP_ALL_ATOM_REACTIVE_MD_AND_PME,
        "qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound" => BOUNDS_QUALIA_MEDICAL_RECONSTRUCT_CLINICAL_DICOM_MRI_PET_ULTRASOUND,
        "qualia.neuro.solve_branched_hines_connectome_and_ephaptics" => BOUNDS_QUALIA_NEURO_SOLVE_BRANCHED_HINES_CONNECTOME_AND_EPHAPTICS,
        "qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion" => BOUNDS_QUALIA_BIO_SOLVE_WHOLE_BODY_PBPK_DDI_AND_ORGAN_PERFUSION,
        "qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue" => BOUNDS_QUALIA_BIOLOGY_FOLD_COARSE_GRAINED_BIOPOLYMER_AND_MORPHOELASTIC_TISSUE,
        "qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir" => BOUNDS_QUALIA_BIO_SIMULATE_CHEMOTACTIC_WOUND_REPAIR_AND_METAPOPULATION_SEIR,
        "qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture" => BOUNDS_QUALIA_ANATOMY_SIMULATE_ANATOMICAL_RESECTION_AND_COSSERAT_SUTURE,
        "hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape" => BOUNDS_HYPERMEDIA_FABRICATION_SIMULATE_3D_MOLDFLOW_CROSS_WLF_AND_COMPOSITE_DRAPE,
        "hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam" => BOUNDS_HYPERMEDIA_FABRICATION_PLAN_5AXIS_CNC_TROCHOIDAL_AND_COLLISION_CAM,
        "hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture" => BOUNDS_HYPERMEDIA_GEODESY_SOLVE_3D_FULL_STOKES_GLACIOLOGY_AND_SEISMOGENIC_RUPTURE,
        "hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge" => BOUNDS_HYPERMEDIA_INFRASTRUCTURE_SOLVE_NETWORK_TRAFFIC_EPANET_GGA_AND_MOC_SURGE,
        "qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr" => BOUNDS_QUALIA_ACCESSIBILITY_TRANSCRIBE_UEB_NEMETH_BRAILLE_AND_BT1702_HDR,
        "hypermedia.chronicle.solve_sfm_slam_camera_matchmove" => BOUNDS_HYPERMEDIA_CHRONICLE_SOLVE_SFM_SLAM_CAMERA_MATCHMOVE,
        "hypermedia.radiance.key_chroma_spill_and_deep_exr_merge" => BOUNDS_HYPERMEDIA_RADIANCE_KEY_CHROMA_SPILL_AND_DEEP_EXR_MERGE,
        "hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone" => BOUNDS_HYPERMEDIA_RADIANCE_INPAINT_PATCHMATCH_AND_POISSON_SEAMLESS_CLONE,
        "hypermedia.radiance.retouch_frequency_separation_and_liquify_cage" => BOUNDS_HYPERMEDIA_RADIANCE_RETOUCH_FREQUENCY_SEPARATION_AND_LIQUIFY_CAGE,
        "hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker" => BOUNDS_HYPERMEDIA_CHRONICLE_INTERPOLATE_OPTICAL_FLOW_FRAMES_AND_DEFLICKER,
        "hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats" => BOUNDS_HYPERMEDIA_MANIFOLD_TRAIN_AND_PRUNE_3DGS_2DGS_RADIANCE_SPLATS,
        "hypermedia.radiance.denoise_oidn_svgf_aov_guided" => BOUNDS_HYPERMEDIA_RADIANCE_DENOISE_OIDN_SVGF_AOV_GUIDED,
        "hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg" => BOUNDS_HYPERMEDIA_MANIFOLD_REMESH_INTRINSIC_QUAD_FIELD_AND_BOOLEAN_SDF_CSG,
        "hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary" => BOUNDS_HYPERMEDIA_KINETICS_SOLVE_DUAL_QUATERNION_CAGE_AND_JIGGLE_SECONDARY,
        "hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs" => BOUNDS_HYPERMEDIA_KINETICS_RETARGET_VISEME_LIP_SYNC_AND_FACIAL_FACS,
        "hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue" => BOUNDS_HYPERMEDIA_KINETICS_FRACTURE_CLUSTERED_RBD_AND_CONSTRAINT_GLUE,
        "hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular" => BOUNDS_HYPERMEDIA_ACOUSTICS_SYNTHESIZE_PHYSICAL_MODAL_WAVEGUIDE_AND_GRANULAR,
        "hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm" => BOUNDS_HYPERMEDIA_ACOUSTICS_BINAURALIZE_PERSONALIZED_SOFA_HRTF_AND_DOLBY_ADM,
        "hypermedia.glyph.compile_variable_opentype_and_colrv1_font" => BOUNDS_HYPERMEDIA_GLYPH_COMPILE_VARIABLE_OPENTYPE_AND_COLRV1_FONT,
        "hypermedia.discourse.compile_epub3_accessible_media_overlay" => BOUNDS_HYPERMEDIA_DISCOURSE_COMPILE_EPUB3_ACCESSIBLE_MEDIA_OVERLAY,
        "hypermedia.live.compile_openxr_hand_eye_foveated_session" => BOUNDS_HYPERMEDIA_LIVE_COMPILE_OPENXR_HAND_EYE_FOVEATED_SESSION,
        "qualia.physics.solve_combustion_reacting_navier_stokes_soot" => BOUNDS_QUALIA_PHYSICS_SOLVE_COMBUSTION_REACTING_NAVIER_STOKES_SOOT,
        "qualia.physics.solve_non_newtonian_viscoelastic_foam_and_phase_field" => BOUNDS_QUALIA_PHYSICS_SOLVE_NON_NEWTONIAN_VISCOELASTIC_FOAM_AND_PHASE_FIELD,
        "qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics" => BOUNDS_QUALIA_COSMOS_SOLVE_STELLAR_RADIATIVE_TRANSFER_AND_KERR_GEODESICS,
        "qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps" => BOUNDS_QUALIA_QUANTUM_SOLVE_OPEN_QUANTUM_LINDBLAD_AND_TENSOR_NETWORK_MPS,
        "qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon" => BOUNDS_QUALIA_LINGUISTICS_ALIGN_PHONOLOGICAL_IPA_PROSODY_AND_FIRST_NATIONS_LEXICON,
        _ => &[],
    }
}
