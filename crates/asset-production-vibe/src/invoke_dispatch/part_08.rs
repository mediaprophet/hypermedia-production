//! O(1) extension dispatch entries and ordered prefix fallbacks (`part_08`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::DispatchIdFn;
use crate::*;

fn manifold_ext_dispatch(
    host: &mut AssetHost<'_>,
    canonical_id: &str,
    args: &Args,
) -> Result<Value, String> {
    let produced = host.manifold_ext(canonical_id, args)?;
    if canonical_id == "hypermedia.manifold.compile_10d_pbr" {
        host.consume_unwrap_uv01(args, produced)
    } else {
        Ok(produced)
    }
}

pub(super) const EXACT_ENTRIES: &[(&str, DispatchIdFn)] = &[
    ("hypermedia.manifold.compile_botanical_organ_10d", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.manifold.compile_vertebrate_anatomy_10d", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.kinetics.rig_biomechanical_archetype", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.discourse.query_anatomical_ontology_pin", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.geodesy.step_sector_continuum_3d", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.layout.synchronize_companion_frustum", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("qualia.species.assemble_corpus", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.manifold.calibrate_biological_subject", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.kinetics.evaluate_mobility_fracture_risk", |h, id, a| h.living_world_anatomy_op(id, a)),
    ("hypermedia.locus.fillet", |h, id, a| h.locus_generative_op(id, a)),
    ("hypermedia.locus.resample", |h, id, a| h.locus_generative_op(id, a)),
    ("hypermedia.locus.trim", |h, id, a| h.locus_generative_op(id, a)),
    ("hypermedia.locus.bishop_rmf_cyclic", |h, id, a| h.locus_generative_op(id, a)),
    ("hypermedia.locus.shortest_edge_path", |h, id, a| h.locus_generative_op(id, a)),
    ("hypermedia.locus.spline", |h, id, a| h.locus_ext(id, a)),
    ("hypermedia.locus.offset", |h, id, a| h.locus_ext(id, a)),
    ("hypermedia.locus.boolean", |h, id, a| h.locus_ext(id, a)),
    ("hypermedia.locus.stroke_to_locus", |h, id, a| h.locus_ext(id, a)),
    ("hypermedia.manifold.radial_euler", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.bevel", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.inset", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.solidify", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.bisect_plane", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.subdivide_catmull_clark", |h, id, a| h.manifold_topology_op(id, a)),
    ("hypermedia.manifold.evaluate_field", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.fit_holographic_v2", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.seal_sdf_brick_10d", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.mesh_to_sdf_brick", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.sdf_brick_to_mesh", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.instance_on_points", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.realize_instances", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.fspm_vascular_grow", |h, id, a| h.manifold_fields_sdf_op(id, a)),
    ("hypermedia.manifold.boolean_3d", manifold_ext_dispatch),
    ("hypermedia.manifold.simplify", manifold_ext_dispatch),
    ("hypermedia.manifold.import_mesh", manifold_ext_dispatch),
    ("hypermedia.manifold.project_dxf", manifold_ext_dispatch),
    ("hypermedia.manifold.compile_10d_pbr", manifold_ext_dispatch),
    ("hypermedia.manifold.loft", manifold_ext_dispatch),
    ("hypermedia.glyph.shape_harfbuzz_bidi", |h, id, a| h.glyph_layout_diegetic_op(id, a)),
    ("hypermedia.glyph.pack_msdf_font_atlas", |h, id, a| h.glyph_layout_diegetic_op(id, a)),
    ("hypermedia.layout.project_diegetic_surface", |h, id, a| h.glyph_layout_diegetic_op(id, a)),
    ("hypermedia.layout.route_input_action", |h, id, a| h.glyph_layout_diegetic_op(id, a)),
    ("hypermedia.electromagnetics.raymarch_vox0_dda", |h, id, a| h.electromagnetics_geodesy_ext_op(id, a)),
    ("hypermedia.electromagnetics.project_metamer_nullspace", |h, id, a| h.electromagnetics_geodesy_ext_op(id, a)),
    ("hypermedia.geodesy.advect_m64_grid", |h, id, a| h.electromagnetics_geodesy_ext_op(id, a)),
    ("hypermedia.geodesy.couple_continuum_xpbd", |h, id, a| h.electromagnetics_geodesy_ext_op(id, a)),
    ("hypermedia.acoustics.route_bus_dag", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.acoustics.spatialize_pga_zone", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.discourse.inspect_engine_telemetry", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.discourse.verify_fiduciary_rid", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.chronicle.capture_deterministic_movie", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.chronicle.sync_spatial_motors", |h, id, a| h.acoustics_discourse_chronicle_ext_op(id, a)),
    ("hypermedia.radiance.rasterize_loci", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.convolve_blur", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.blend_rgb", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.transform_exposure", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.morphology_mask", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.encode_rgb_png", |h, id, a| h.raster(id, a)),
    ("hypermedia.radiance.import_rgb_png", |h, id, a| h.raster(id, a)),
    ("hypermedia.surface.unwrap_slim", |h, id, a| h.surface_bsdf_uv_op(id, a)),
    ("hypermedia.surface.compute_mikktspace", |h, id, a| h.surface_bsdf_uv_op(id, a)),
    ("hypermedia.surface.compile_bsdf_graph", |h, id, a| h.surface_bsdf_uv_op(id, a)),
    ("hypermedia.surface.sample_procedural_field", |h, id, a| h.surface_bsdf_uv_op(id, a)),
    ("hypermedia.radiance.filter_kuwahara_anisotropic", |h, id, a| h.radiance_compositor_gi_op(id, a)),
    ("hypermedia.radiance.decode_cryptomatte_q42", |h, id, a| h.radiance_compositor_gi_op(id, a)),
    ("hypermedia.radiance.vector_motion_blur", |h, id, a| h.radiance_compositor_gi_op(id, a)),
    ("hypermedia.radiance.solve_sdfgi_froxel", |h, id, a| h.radiance_compositor_gi_op(id, a)),
    ("hypermedia.radiance.build_light_tree", |h, id, a| h.radiance_compositor_gi_op(id, a)),
    ("hypermedia.radiance.modify_mask", |h, id, a| h.radiance_color_op(id, a)),
    ("hypermedia.radiance.apply_lut", |h, id, a| h.radiance_color_op(id, a)),
    ("hypermedia.radiance.grade_color", |h, id, a| h.radiance_color_op(id, a)),
    ("hypermedia.radiance.convert_transfer", |h, id, a| h.radiance_color_op(id, a)),
    ("hypermedia.radiance.develop_photo", |h, id, a| h.radiance_photo_op(id, a)),
    ("hypermedia.radiance.encode_psd", |h, id, a| h.radiance_photo_op(id, a)),
    ("hypermedia.radiance.import_psd", |h, id, a| h.radiance_photo_op(id, a)),
    ("hypermedia.kinetics.interpolate_motor_fti", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.step_island_xpbd", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.query_direct_space", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.navigate_funnel_orca", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.evaluate_nla_channelbag", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.step_simulation_zone", |h, id, a| h.kinetics_sim_op(id, a)),
    ("hypermedia.kinetics.solve_two_bone_ik", |h, id, a| h.kinetics_op(id, a)),
    ("hypermedia.kinetics.interpolate_keyframes", |h, id, a| h.kinetics_op(id, a)),
    ("hypermedia.kinetics.export_lottie", |h, id, a| h.kinetics_op(id, a)),
    ("hypermedia.acoustics.filter_biquad", |h, id, a| h.acoustics_ext(id, a)),
    ("hypermedia.acoustics.mix_tracks", |h, id, a| h.acoustics_ext(id, a)),
    ("hypermedia.acoustics.encode_aac", |h, id, a| h.acoustics_ext(id, a)),
];

impl AssetHost<'_> {
    pub(super) fn dispatch_prefix_fallback(
        &mut self,
        canonical_id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        if canonical_id.starts_with("hypermedia.locus.")
            || canonical_id.starts_with("hypermedia.manifold.")
        {
            return Some(self.geometry(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.glyph.") {
            return Some(self.glyph_op(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.layout.") {
            return Some(self.layout_op(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.electromagnetics.") {
            return Some(self.electromagnetics_op(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.geodesy.") {
            return Some(self.geodesy_op(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.discourse.") {
            return Some(self.discourse_op(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.radiance.")
            || canonical_id.starts_with("hypermedia.surface.")
        {
            return Some(self.graphics(canonical_id, args));
        }
        if canonical_id.starts_with("hypermedia.chronicle.") {
            return Some(self.chronicle_op(canonical_id, args));
        }
        None
    }
}
