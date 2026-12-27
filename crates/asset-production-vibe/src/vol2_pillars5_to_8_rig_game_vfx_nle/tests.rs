//! Unit tests for Wave 13 (Volume II Pillars 5–8, `#1,035–#1,112`, 78 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const WAVE13_IDS: &[&str] = &[
    "hypermedia.kinetics.solve_pose_space_corrective_sculpt_rbf",
    "hypermedia.kinetics.rig_facial_facs_and_viseme_lipsync",
    "hypermedia.kinetics.cleanup_mocap_foot_skate_and_euler_filter",
    "hypermedia.kinetics.solve_ballistic_auto_physics_cascadeur",
    "hypermedia.kinetics.drive_secondary_jiggle_spring_bones",
    "hypermedia.kinetics.blend_active_ragdoll_and_hit_reaction",
    "hypermedia.kinetics.retarget_proportion_aware_interaction",
    "hypermedia.kinetics.author_motion_matching_database",
    "hypermedia.kinetics.simulate_crowd_flocking_and_formations",
    "hypermedia.kinetics.deform_squash_stretch_and_motion_smear",
    "hypermedia.kinetics.export_import_bvh_fbx_anim_curves",
    "hypermedia.interchange.roundtrip_fbx_scene_rig_and_takes",
    "hypermedia.kinetics.step_physics_2d_and_platformer_body",
    "hypermedia.layout.autotile_wang_bitmask_and_wfc_level",
    "hypermedia.radiance.render_2d_sdf_lights_and_normal_sprites",
    "hypermedia.kinetics.step_kinematic_character_3d",
    "hypermedia.kinetics.simulate_wheeled_raycast_and_pacejka_vehicle",
    "hypermedia.kinetics.evaluate_cinemachine_camera_rig",
    "hypermedia.kinetics.step_gpu_particle_vfx_and_ribbons",
    "hypermedia.radiance.project_clustered_pbr_decals",
    "hypermedia.kinetics.step_breakable_rbd_destruction",
    "hypermedia.kinetics.evaluate_behavior_tree_and_hsm",
    "hypermedia.kinetics.sense_ai_vision_hearing_and_tactical_eqs",
    "hypermedia.kinetics.carve_dynamic_navmesh_and_offmesh_links",
    "hypermedia.radiance.bake_cascaded_and_virtual_shadow_maps",
    "hypermedia.radiance.evaluate_ssr_gtao_and_volumetric_shafts",
    "hypermedia.radiance.apply_realtime_postprocess_tonemap_taa",
    "hypermedia.manifold.generate_hlod_and_occlusion_culling_umbrellas",
    "hypermedia.kinetics.evaluate_hitbox_hurtbox_combat_frames",
    "hypermedia.live.evaluate_inventory_recipes_and_loot_tables",
    "hypermedia.discourse.format_icu_localization_and_plural_rules",
    "hypermedia.live.bind_gamepad_chord_remapping_and_haptics",
    "hypermedia.live.snapshot_savegame_and_rollback_netcode",
    "hypermedia.live.compile_cutscene_sequencer_director",
    "hypermedia.radiance.synthesize_sky_atmosphere_time_of_day",
    "hypermedia.kinetics.solve_2d_3d_rope_cable_and_verlet_net",
    "hypermedia.live.compile_nested_prefab_variants_and_physics_materials",
    "qualia.compute.transpile_hlsl_glsl_wgsl_spirv_shader_graph",
    "hypermedia.interchange.translate_unreal_unity_scene_to_10d_usd",
    "qualia.container.cook_platform_pak_hmc_and_pso_cache",
    "hypermedia.chronicle.solve_3d_camera_and_object_matchmove",
    "hypermedia.radiance.key_chroma_ibk_despill_and_lightwrap",
    "hypermedia.radiance.rotoscope_bezier_bspline_planar_propagate",
    "hypermedia.chronicle.stabilize_2d_3d_subspace_and_rolling_shutter",
    "hypermedia.radiance.warp_stmap_and_grid_morph",
    "hypermedia.radiance.generate_cleanplate_and_remove_rig",
    "hypermedia.radiance.composite_deep_exr_holdouts_and_volumetrics",
    "hypermedia.radiance.relight_25d_normals_position_pass",
    "hypermedia.radiance.defocus_zdepth_optical_bokeh",
    "hypermedia.radiance.profile_degrain_and_match_sensor_grain",
    "hypermedia.radiance.vector_smart_paint_and_surface_tracker",
    "hypermedia.radiance.merge_channel_shuffle_and_matte_erode_filter",
    "hypermedia.radiance.project_360_equirect_cubemap_fisheye",
    "hypermedia.radiance.align_stereoscopic_disparity_and_floating_window",
    "hypermedia.radiance.synthesize_anamorphic_optical_lens_flare_rig",
    "hypermedia.radiance.generate_procedural_atmospheric_stock_overlays",
    "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic",
    "hypermedia.chronicle.develop_cinema_raw_and_aces_idt_log_pipeline",
    "hypermedia.chronicle.trim_ripple_roll_slip_slide_timeline",
    "hypermedia.chronicle.sync_multicam_audio_fingerprint_and_timecode",
    "hypermedia.chronicle.detect_scene_cuts_and_shot_boundaries",
    "hypermedia.chronicle.retime_speed_ramp_optical_flow",
    "hypermedia.chronicle.render_editorial_transition_library",
    "hypermedia.chronicle.grade_secondary_hsl_qualifier_and_power_windows",
    "hypermedia.chronicle.grade_hdr_dolby_pq_tone_mapping_trim",
    "hypermedia.chronicle.evaluate_mograph_cloner_and_falloff_effectors",
    "hypermedia.chronicle.animate_kinetic_typography_and_lower_thirds",
    "hypermedia.chronicle.compile_rigged_motion_graphics_template_capsule",
    "hypermedia.chronicle.author_broadcast_channel_bumper_and_stinger_pack",
    "hypermedia.chronicle.annotate_dailies_review_drawovers_otio",
    "hypermedia.chronicle.auto_reframe_salience_aspect_ratio",
    "hypermedia.chronicle.edit_video_by_transcript_paper_cut",
    "hypermedia.chronicle.encode_decode_av1_hevc_vp9_gif_webp",
    "hypermedia.chronicle.package_hls_dash_cmaf_abr_ladder",
    "hypermedia.chronicle.manage_proxy_transcode_and_smart_cache",
    "hypermedia.chronicle.compose_multiview_pip_and_splitscreen_grid",
    "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence",
    "hypermedia.chronicle.author_chapter_menus_and_interactive_playlist",
];

#[test]
fn vol2_wave13_all_78_morphisms_deterministic_and_fail_closed() {
    assert_eq!(WAVE13_IDS.len(), 78);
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
    for id in WAVE13_IDS {
        let r1 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let r2 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        match (&r1, &r2) {
            (Value::Record(m1), Value::Record(m2)) => {
                assert_eq!(
                    m1.get("receipt_sha256"),
                    m2.get("receipt_sha256"),
                    "non-deterministic {id}"
                );
            }
            _ => panic!("expected record for {id}"),
        }
        let mut bad = BTreeMap::new();
        bad.insert("unexpected_bogus_arg".into(), Value::I64(1));
        assert!(
            host.invoke(id, &Value::Record(bad)).is_err(),
            "{id} did not fail closed"
        );
    }
    // Verify lossless historical alias resolution for #1064
    let alias_res = host
        .invoke(
            "hypermedia.live.evaluate_inventory_crafting_and_loot_tables",
            &empty,
        )
        .expect("alias resolution for #1064");
    assert!(matches!(alias_res, Value::Record(_)));
}

#[test]
fn vol2_wave13_m3_bvh_wgsl_exr_and_cborld_verified() {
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

    // 1. Real BVH mocap output
    let bvh = host
        .invoke(
            "hypermedia.kinetics.export_import_bvh_fbx_anim_curves",
            &empty,
        )
        .unwrap();
    if let Value::Record(r) = bvh {
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap()
        {
            assert!(
                std::str::from_utf8(&res.bytes)
                    .unwrap()
                    .starts_with("HIERARCHY\nROOT Hips")
            );
        } else {
            panic!("expected Encoded BVH");
        }
    }

    // 2. Real Etalon WGSL Forge validated shader
    let wgsl = host
        .invoke(
            "qualia.compute.transpile_hlsl_glsl_wgsl_spirv_shader_graph",
            &empty,
        )
        .unwrap();
    if let Value::Record(r) = wgsl {
        assert_eq!(r.get("etalon_wgsl_validated"), Some(&Value::Bool(true)));
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap()
        {
            assert!(
                std::str::from_utf8(&res.bytes)
                    .unwrap()
                    .contains("@compute @workgroup_size")
            );
        } else {
            panic!("expected Encoded WGSL");
        }
    }

    // 3. Real OpenEXR magic header (0x76 0x2F 0x31 0x01) + CBOR-LD (0xD9 0x05 0x01) + STU-15 WESL binding (#1081)
    let exr = host
        .invoke(
            "hypermedia.radiance.composite_deep_exr_holdouts_and_volumetrics",
            &empty,
        )
        .unwrap();
    if let Value::Record(r) = exr {
        assert_eq!(
            r.get("wesl_kernel"),
            Some(&Value::String(
                "etalon.studio.rayquery_3dgs_deep_exr_oklab_continuity_15".into()
            ))
        );
        assert_eq!(
            r.get("sink0_format"),
            Some(&Value::String("Rgba16Float".into()))
        );
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap()
        {
            assert_eq!(&res.bytes[..4], &[0x76, 0x2F, 0x31, 0x01]);
        } else {
            panic!("expected Encoded EXR");
        }
        if let Artifact::Encoded(cbor) =
            host.workspace.get(r.get("cborld_handle").unwrap()).unwrap()
        {
            assert_eq!(&cbor.bytes[..3], &[0xD9, 0x05, 0x01]);
        } else {
            panic!("expected Encoded CBOR-LD");
        }
    }

    // 4. Animatic compile (#1091): 6-channel Previs MRT + exact 705,600,000 flicks/s + OTIO timeline handle
    let anim = host
        .invoke(
            "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic",
            &empty,
        )
        .unwrap();
    if let Value::Record(r) = anim {
        assert_eq!(r.get("previs_aov_channels"), Some(&Value::I64(6)));
        assert_eq!(
            r.get("total_duration_flicks"),
            Some(&Value::I64(180 * 705_600_000))
        );
        assert_eq!(
            r.get("wesl_kernel"),
            Some(&Value::String(
                "etalon.studio.previs_6channel_aov_guide_sink0_mrt_06".into()
            ))
        );
        assert!(host.workspace.get(r.get("otio_handle").unwrap()).is_ok());
    } else {
        panic!("expected Record for #1091");
    }

    // 5. Broadcast & Harding < 3.0 Hz Photosensitive Flash QC (#1111)
    let qc = host
        .invoke(
            "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence",
            &empty,
        )
        .unwrap();
    if let Value::Record(r) = qc {
        assert_eq!(r.get("ebu_r128_qc_pass"), Some(&Value::Bool(true)));
        assert_eq!(
            r.get("wesl_kernel"),
            Some(&Value::String(
                "etalon.studio.gate_story_v3_harding_3hz_flash_qc_27".into()
            ))
        );
        if let Some(Value::F64(hz)) = r.get("harding_max_flash_hz") {
            assert!(*hz < 3.0, "expected Harding flash limit < 3.0 Hz, got {hz}");
        } else {
            panic!("missing harding_max_flash_hz");
        }
    } else {
        panic!("expected Record for #1111");
    }

    let mut strobe_args = std::collections::BTreeMap::new();
    let strobe_lumas: Vec<Value> = (0..24)
        .map(|i| Value::F64(if i % 2 == 0 { 0.05 } else { 0.85 }))
        .collect();
    strobe_args.insert("frame_lumas".to_string(), Value::List(strobe_lumas));
    strobe_args.insert("fps".to_string(), Value::F64(24.0));
    let strobe_qc = host
        .invoke(
            "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence",
            &Value::Record(strobe_args),
        )
        .unwrap();
    if let Value::Record(r) = strobe_qc {
        assert_eq!(r.get("harding_safe"), Some(&Value::Bool(false)));
        assert_eq!(r.get("ebu_r128_qc_pass"), Some(&Value::Bool(false)));
        if let Some(Value::F64(hz)) = r.get("harding_max_flash_hz") {
            assert!(*hz >= 6.0, "expected >= 6.0 Hz strobe detection, got {hz}");
        } else {
            panic!("missing harding_max_flash_hz on strobe test");
        }
    } else {
        panic!("expected Record for #1111 strobe test");
    }
}

#[test]
fn vol2_wave13_input_variation_and_real_solvers() {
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
    let rec = |pairs: &[(&str, Value)]| -> Value {
        Value::Record(pairs.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect())
    };
    let get_rec = |v: Value| -> BTreeMap<String, Value> {
        match v {
            Value::Record(m) => m,
            _ => panic!("expected record"),
        }
    };

    // #1035 DQS/PSD RBF angle changes BVH & 10D receipt
    let p1 = get_rec(host.invoke("hypermedia.kinetics.solve_pose_space_corrective_sculpt_rbf", &rec(&[("pose_angle_deg", Value::F64(15.0))])).unwrap());
    let p2 = get_rec(host.invoke("hypermedia.kinetics.solve_pose_space_corrective_sculpt_rbf", &rec(&[("pose_angle_deg", Value::F64(85.0))])).unwrap());
    assert_ne!(p1.get("receipt_sha256"), p2.get("receipt_sha256"));
    assert_eq!(p1.get("holo_v2_sealed"), Some(&Value::Bool(true)));
    if let (Artifact::Encoded(b1), Artifact::Encoded(b2)) = (
        host.workspace.get(p1.get("bvh_handle").unwrap()).unwrap(),
        host.workspace.get(p2.get("bvh_handle").unwrap()).unwrap(),
    ) {
        assert_ne!(b1.bytes, b2.bytes);
    } else {
        panic!("expected encoded BVH handles for #1035");
    }

    // #1041 FABRIK IK height retargeting
    let ik1 = get_rec(host.invoke("hypermedia.kinetics.retarget_proportion_aware_interaction", &rec(&[("target_height_m", Value::F64(1.4))])).unwrap());
    let ik2 = get_rec(host.invoke("hypermedia.kinetics.retarget_proportion_aware_interaction", &rec(&[("target_height_m", Value::F64(2.1))])).unwrap());
    assert_ne!(ik1.get("receipt_sha256"), ik2.get("receipt_sha256"));
    assert!(matches!(ik1.get("fabrik_end_effector_err_m"), Some(Value::F64(e)) if *e >= 0.0 && *e < 0.05));

    // #1042 Motion matching chooses different clips by velocity & heading
    let mm_idle = get_rec(host.invoke("hypermedia.kinetics.author_motion_matching_database", &rec(&[("query_vel_m_s", Value::F64(0.1)), ("query_heading_deg", Value::F64(0.0))])).unwrap());
    let mm_sprint = get_rec(host.invoke("hypermedia.kinetics.author_motion_matching_database", &rec(&[("query_vel_m_s", Value::F64(6.2)), ("query_heading_deg", Value::F64(0.0))])).unwrap());
    let mm_strafe = get_rec(host.invoke("hypermedia.kinetics.author_motion_matching_database", &rec(&[("query_vel_m_s", Value::F64(2.0)), ("query_heading_deg", Value::F64(90.0))])).unwrap());
    assert_ne!(mm_idle.get("matched_clip_index"), mm_sprint.get("matched_clip_index"));
    assert_ne!(mm_sprint.get("matched_clip_index"), mm_strafe.get("matched_clip_index"));
    assert_ne!(mm_idle.get("receipt_sha256"), mm_sprint.get("receipt_sha256"));

    // #1043 ORCA crowd genuinely computes collision-free flag
    let dense = get_rec(host.invoke("hypermedia.kinetics.simulate_crowd_flocking_and_formations", &rec(&[("agent_count", Value::I64(16)), ("neighbor_radius_m", Value::F64(0.25)), ("max_speed_m_s", Value::F64(2.0)), ("step_count", Value::I64(1))])).unwrap());
    let clear = get_rec(host.invoke("hypermedia.kinetics.simulate_crowd_flocking_and_formations", &rec(&[("agent_count", Value::I64(6)), ("neighbor_radius_m", Value::F64(8.0)), ("max_speed_m_s", Value::F64(0.2)), ("step_count", Value::I64(2))])).unwrap());
    assert_eq!(dense.get("orca_collision_free"), Some(&Value::Bool(false)));
    assert_eq!(clear.get("orca_collision_free"), Some(&Value::Bool(true)));

    // #1044 Volume-preserving squash & smear
    let sq1 = get_rec(host.invoke("hypermedia.kinetics.deform_squash_stretch_and_motion_smear", &rec(&[("stretch_y", Value::F64(0.6)), ("vel_x", Value::F64(0.0))])).unwrap());
    let sq2 = get_rec(host.invoke("hypermedia.kinetics.deform_squash_stretch_and_motion_smear", &rec(&[("stretch_y", Value::F64(1.8)), ("vel_x", Value::F64(12.0))])).unwrap());
    assert_ne!(sq1.get("receipt_sha256"), sq2.get("receipt_sha256"));
    if let Some(Value::F64(j)) = sq2.get("volume_det") {
        assert!((*j - 1.0).abs() < 1e-9);
    } else {
        panic!("missing volume_det");
    }

    // #1051 Pacejka tire carcass deformation & HOLO v2 check
    let t1 = get_rec(host.invoke("hypermedia.kinetics.simulate_wheeled_raycast_and_pacejka_vehicle", &rec(&[("slip_ratio", Value::F64(0.02)), ("normal_load_n", Value::F64(2000.0))])).unwrap());
    let t2 = get_rec(host.invoke("hypermedia.kinetics.simulate_wheeled_raycast_and_pacejka_vehicle", &rec(&[("slip_ratio", Value::F64(0.25)), ("normal_load_n", Value::F64(9000.0))])).unwrap());
    assert_ne!(t1.get("receipt_sha256"), t2.get("receipt_sha256"));
    assert_ne!(t1.get("sealed_mesh_volume_m3"), t2.get("sealed_mesh_volume_m3"));
    assert_eq!(t2.get("holo_v2_sealed"), Some(&Value::Bool(true)));

    // #1101 Kinetic typography wired to vfx_kinetic_text_eval
    let k1 = get_rec(host.invoke("hypermedia.chronicle.animate_kinetic_typography_and_lower_thirds", &rec(&[("grapheme_count", Value::I64(16)), ("progress", Value::F64(0.2))])).unwrap());
    let k2 = get_rec(host.invoke("hypermedia.chronicle.animate_kinetic_typography_and_lower_thirds", &rec(&[("grapheme_count", Value::I64(16)), ("progress", Value::F64(0.9))])).unwrap());
    assert_ne!(k1.get("receipt_sha256"), k2.get("receipt_sha256"));
    assert_eq!(k1.get("evaluated_graphemes"), Some(&Value::I64(16)));

    // Negative fail-closed check on malformed .10d bytes
    assert!(super::rig_and_game_engine::ops_rig_game::verify_10d_holo_v2(b"corrupt").is_err());
}

