//! Wave 4I (`WP-48`, `#559–#573`, `#575`) unit tests:
//! invocation, VFX/3DGS/DQS/SVGF/OpenType/EPUB/OpenXR invariants, fail-closed checks, and determinism.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn empty_args() -> Value {
    Value::Record(BTreeMap::new())
}

fn make_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
    AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits,
        cancel,
        work: 0,
    }
}

#[test]
fn wave_4i_vfx_inpaint_flow_3dgs_and_svgf_pass() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #559 SfM/SLAM matchmove
    let r559 = host
        .invoke("hypermedia.chronicle.solve_sfm_slam_camera_matchmove", &empty_args())
        .expect("#559 SfM");
    let Value::Record(m559) = r559 else { panic!("expected record") };
    assert_eq!(m559.get("ba_converged"), Some(&Value::Bool(true)));

    // #560 Chroma key + Deep EXR merge
    let r560 = host
        .invoke("hypermedia.radiance.key_chroma_spill_and_deep_exr_merge", &empty_args())
        .expect("#560 chroma");
    let Value::Record(m560) = r560 else { panic!("expected record") };
    let Some(Value::I64(bg)) = m560.get("keyed_background_pixels") else { panic!("missing bg") };
    assert!(*bg > 0);

    // #561 PatchMatch + Poisson seamless clone
    let r561 = host
        .invoke("hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone", &empty_args())
        .expect("#561 Poisson");
    let Value::Record(m561) = r561 else { panic!("expected record") };
    assert_eq!(m561.get("seamless_converged"), Some(&Value::Bool(true)));

    // #562 Frequency separation + ARAP Liquify
    let r562 = host
        .invoke("hypermedia.radiance.retouch_frequency_separation_and_liquify_cage", &empty_args())
        .expect("#562 freqsep");
    let Value::Record(m562) = r562 else { panic!("expected record") };
    assert_eq!(m562.get("foldover_free"), Some(&Value::Bool(true)));

    // #563 TV-L1 Optical flow + deflicker
    let r563 = host
        .invoke("hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker", &empty_args())
        .expect("#563 optflow");
    let Value::Record(m563) = r563 else { panic!("expected record") };
    let Some(Value::F64(dx)) = m563.get("estimated_flow_dx_px") else { panic!("missing dx") };
    assert!(*dx > 0.5, "expected positive horizontal optical flow, got {dx}");

    // #564 3DGS/2DGS training + pruning
    let r564 = host
        .invoke("hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats", &empty_args())
        .expect("#564 3DGS");
    let Value::Record(m564) = r564 else { panic!("expected record") };
    assert_eq!(m564.get("loss_decreased"), Some(&Value::Bool(true)));
    let Some(Value::I64(pruned)) = m564.get("pruned_splat_count") else { panic!("missing pruned") };
    assert!(*pruned > 0);

    // #565 SVGF A-Trous AOV-guided denoiser
    let r565 = host
        .invoke("hypermedia.radiance.denoise_oidn_svgf_aov_guided", &empty_args())
        .expect("#565 SVGF");
    let Value::Record(m565) = r565 else { panic!("expected record") };
    assert_eq!(m565.get("variance_reduced"), Some(&Value::Bool(true)));
    assert_eq!(m565.get("spectral_tag"), Some(&Value::String("VIS_ONLY".into())));
}

#[test]
fn wave_4i_remesh_dqs_facs_rbd_and_audio_pass() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #566 Quad remesh + C^2 smooth SDF CSG
    let r566 = host
        .invoke("hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg", &empty_args())
        .expect("#566 remesh");
    let Value::Record(m566) = r566 else { panic!("expected record") };
    let Some(Value::F64(coh)) = m566.get("rosy_field_coherence") else { panic!("missing coh") };
    assert!(*coh > 0.5);

    // #567 Dual-Quaternion skinning (zero candy-wrapper collapse at 180 deg twist)
    let r567 = host
        .invoke("hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary", &empty_args())
        .expect("#567 DQS");
    let Value::Record(m567) = r567 else { panic!("expected record") };
    assert_eq!(m567.get("candy_wrapper_eliminated"), Some(&Value::Bool(true)));

    // #568 Viseme lip-sync & 52-channel FACS
    let r568 = host
        .invoke("hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs", &empty_args())
        .expect("#568 FACS");
    let Value::Record(m568) = r568 else { panic!("expected record") };
    assert_eq!(m568.get("arkit_channel_count"), Some(&Value::I64(52)));

    // #569 Clustered RBD glue fracture
    let r569 = host
        .invoke("hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue", &empty_args())
        .expect("#569 RBD");
    let Value::Record(m569) = r569 else { panic!("expected record") };
    let Some(Value::I64(broken)) = m569.get("broken_glue_constraints") else { panic!("missing broken") };
    assert!(*broken > 0);

    // #570 Physical modal / waveguide / granular audio
    let r570 = host
        .invoke("hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular", &empty_args())
        .expect("#570 modal");
    let Value::Record(m570) = r570 else { panic!("expected record") };
    let Some(Value::F64(rms)) = m570.get("rms_amplitude") else { panic!("missing rms") };
    assert!(*rms > 0.01);

    // #571 Personalized SOFA HRTF + Dolby ADM XML
    let r571 = host
        .invoke("hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm", &empty_args())
        .expect("#571 SOFA/ADM");
    let Value::Record(m571) = r571 else { panic!("expected record") };
    assert_eq!(m571.get("sofa_standard"), Some(&Value::String("AES69-2022".into())));
}

#[test]
fn wave_4i_font_epub_and_openxr_pass_and_fail_closed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #572 Variable OpenType + COLRv1 font binary
    let r572 = host
        .invoke("hypermedia.glyph.compile_variable_opentype_and_colrv1_font", &empty_args())
        .expect("#572 font");
    let Value::Record(m572) = r572 else { panic!("expected record") };
    assert_eq!(m572.get("has_fvar_and_colrv1"), Some(&Value::Bool(true)));
    assert_eq!(m572.get("table_count"), Some(&Value::I64(9)));

    // Determinism check on #572
    let r572_b = host
        .invoke("hypermedia.glyph.compile_variable_opentype_and_colrv1_font", &empty_args())
        .expect("#572 repeat");
    let Value::Record(m572_b) = r572_b else { panic!("expected record") };
    assert_eq!(m572.get("sha256"), m572_b.get("sha256"));

    // #573 Accessible EPUB 3.3 + SMIL OCF archive
    let r573 = host
        .invoke("hypermedia.discourse.compile_epub3_accessible_media_overlay", &empty_args())
        .expect("#573 EPUB3");
    let Value::Record(m573) = r573 else { panic!("expected record") };
    assert_eq!(m573.get("ocf_mimetype_first_valid"), Some(&Value::Bool(true)));
    assert_eq!(m573.get("wcag_level"), Some(&Value::String("WCAG-2.2-AA".into())));

    // #575 OpenXR 1.1 hand/eye foveated session
    let r575 = host
        .invoke("hypermedia.live.compile_openxr_hand_eye_foveated_session", &empty_args())
        .expect("#575 OpenXR");
    let Value::Record(m575) = r575 else { panic!("expected record") };
    assert_eq!(m575.get("hand_joint_count"), Some(&Value::I64(26)));
    let Some(Value::F64(sav)) = m575.get("vrs_shading_savings_pct") else { panic!("missing sav") };
    assert!(*sav > 20.0);

    // Fail-closed unknown arg & invalid fovea ordering check
    let bad_fovea = Value::Record(BTreeMap::from([
        ("fovea_inner_deg".into(), Value::F64(30.0)),
        ("fovea_mid_deg".into(), Value::F64(20.0)),
    ]));
    assert!(host.invoke("hypermedia.live.compile_openxr_hand_eye_foveated_session", &bad_fovea).is_err());
    let bad = Value::Record(BTreeMap::from([("bogus_key".into(), Value::I64(7))]));
    assert!(host.invoke("hypermedia.glyph.compile_variable_opentype_and_colrv1_font", &bad).is_err());
}
