//! Invoke dispatch partition `part_08` (preserving exact precedence order).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::*;

impl AssetHost<'_> {
    pub(super) fn try_dispatch_part_08(
        &mut self,
        canonical_id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        if matches!(
            canonical_id,
            "hypermedia.manifold.compile_botanical_organ_10d"
                | "hypermedia.manifold.compile_vertebrate_anatomy_10d"
                | "hypermedia.kinetics.rig_biomechanical_archetype"
                | "hypermedia.discourse.query_anatomical_ontology_pin"
                | "hypermedia.geodesy.step_sector_continuum_3d"
                | "hypermedia.layout.synchronize_companion_frustum"
                | "qualia.species.assemble_corpus"
                | "hypermedia.manifold.calibrate_biological_subject"
                | "hypermedia.kinetics.evaluate_mobility_fracture_risk"
        ) {
            return Some({
            self.living_world_anatomy_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.locus.fillet"
                | "hypermedia.locus.resample"
                | "hypermedia.locus.trim"
                | "hypermedia.locus.bishop_rmf_cyclic"
                | "hypermedia.locus.shortest_edge_path"
        ) {
            return Some({
            self.locus_generative_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.locus.spline"
                | "hypermedia.locus.offset"
                | "hypermedia.locus.boolean"
                | "hypermedia.locus.stroke_to_locus"
        ) {
            return Some({
            self.locus_ext(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.manifold.radial_euler"
                | "hypermedia.manifold.bevel"
                | "hypermedia.manifold.inset"
                | "hypermedia.manifold.solidify"
                | "hypermedia.manifold.bisect_plane"
                | "hypermedia.manifold.subdivide_catmull_clark"
        ) {
            return Some({
            self.manifold_topology_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.manifold.evaluate_field"
                | "hypermedia.manifold.fit_holographic_v2"
                | "hypermedia.manifold.seal_sdf_brick_10d"
                | "hypermedia.manifold.mesh_to_sdf_brick"
                | "hypermedia.manifold.sdf_brick_to_mesh"
                | "hypermedia.manifold.instance_on_points"
                | "hypermedia.manifold.realize_instances"
                | "hypermedia.manifold.fspm_vascular_grow"
        ) {
            return Some({
            self.manifold_fields_sdf_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.manifold.boolean_3d"
                | "hypermedia.manifold.simplify"
                | "hypermedia.manifold.import_mesh"
                | "hypermedia.manifold.project_dxf"
                | "hypermedia.manifold.compile_10d_pbr"
                | "hypermedia.manifold.loft"
        ) {
            return Some((|| {
                let produced = self.manifold_ext(canonical_id, args)?;
                if canonical_id == "hypermedia.manifold.compile_10d_pbr" {
                    self.consume_unwrap_uv01(args, produced)
                } else {
                    Ok(produced)
                }
            })());
        }
        if canonical_id.starts_with("hypermedia.locus.")
            || canonical_id.starts_with("hypermedia.manifold.")
        {
            return Some({
            self.geometry(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.glyph.shape_harfbuzz_bidi"
                | "hypermedia.glyph.pack_msdf_font_atlas"
                | "hypermedia.layout.project_diegetic_surface"
                | "hypermedia.layout.route_input_action"
        ) {
            return Some({
            self.glyph_layout_diegetic_op(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.glyph.") {
            return Some({
            self.glyph_op(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.layout.") {
            return Some({
            self.layout_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.electromagnetics.raymarch_vox0_dda"
                | "hypermedia.electromagnetics.project_metamer_nullspace"
                | "hypermedia.geodesy.advect_m64_grid"
                | "hypermedia.geodesy.couple_continuum_xpbd"
        ) {
            return Some({
            self.electromagnetics_geodesy_ext_op(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.electromagnetics.") {
            return Some({
            self.electromagnetics_op(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.geodesy.") {
            return Some({
            self.geodesy_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.acoustics.route_bus_dag"
                | "hypermedia.acoustics.spatialize_pga_zone"
                | "hypermedia.discourse.inspect_engine_telemetry"
                | "hypermedia.discourse.verify_fiduciary_rid"
                | "hypermedia.chronicle.capture_deterministic_movie"
                | "hypermedia.chronicle.sync_spatial_motors"
        ) {
            return Some({
            self.acoustics_discourse_chronicle_ext_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.radiance.rasterize_loci"
                | "hypermedia.radiance.convolve_blur"
                | "hypermedia.radiance.blend_rgb"
                | "hypermedia.radiance.transform_exposure"
                | "hypermedia.radiance.morphology_mask"
                | "hypermedia.radiance.encode_rgb_png"
                | "hypermedia.radiance.import_rgb_png"
        ) {
            return Some({
            self.raster(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.discourse.") {
            return Some({
            self.discourse_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.surface.unwrap_slim"
                | "hypermedia.surface.compute_mikktspace"
                | "hypermedia.surface.compile_bsdf_graph"
                | "hypermedia.surface.sample_procedural_field"
        ) {
            return Some({
            self.surface_bsdf_uv_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.radiance.filter_kuwahara_anisotropic"
                | "hypermedia.radiance.decode_cryptomatte_q42"
                | "hypermedia.radiance.vector_motion_blur"
                | "hypermedia.radiance.solve_sdfgi_froxel"
                | "hypermedia.radiance.build_light_tree"
        ) {
            return Some({
            self.radiance_compositor_gi_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.radiance.modify_mask"
                | "hypermedia.radiance.apply_lut"
                | "hypermedia.radiance.grade_color"
                | "hypermedia.radiance.convert_transfer"
        ) {
            return Some({
            self.radiance_color_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.radiance.develop_photo"
                | "hypermedia.radiance.encode_psd"
                | "hypermedia.radiance.import_psd"
        ) {
            return Some({
            self.radiance_photo_op(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.radiance.")
            || canonical_id.starts_with("hypermedia.surface.")
        {
            return Some({
            self.graphics(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.kinetics.interpolate_motor_fti"
                | "hypermedia.kinetics.step_island_xpbd"
                | "hypermedia.kinetics.query_direct_space"
                | "hypermedia.kinetics.navigate_funnel_orca"
                | "hypermedia.kinetics.evaluate_nla_channelbag"
                | "hypermedia.kinetics.step_simulation_zone"
        ) {
            return Some({
            self.kinetics_sim_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.kinetics.solve_two_bone_ik"
                | "hypermedia.kinetics.interpolate_keyframes"
                | "hypermedia.kinetics.export_lottie"
        ) {
            return Some({
            self.kinetics_op(canonical_id, args)
            });
        }
        if matches!(
            canonical_id,
            "hypermedia.acoustics.filter_biquad"
                | "hypermedia.acoustics.mix_tracks"
                | "hypermedia.acoustics.encode_aac"
        ) {
            return Some({
            self.acoustics_ext(canonical_id, args)
            });
        }
        if canonical_id.starts_with("hypermedia.chronicle.") {
            return Some({
            self.chronicle_op(canonical_id, args)
            });
        }
        None
    }
}
