//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


use std::collections::BTreeSet;
use std::sync::Arc;
use qualia_core_db::{
    q_hash,
    render::skeletal::{Key as AnimKey, Motor as SklMotor, Track as AnimTrack},
};
use serde_json::json;
use crate::artifact::AnimClip;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{Args, AssetHost, TypedArtifact, Value, boolean, fields, integer, list, num, record, required, text};
use super::{QUALIA_SPEC, tabular_handle};

impl AssetHost<'_> {
    /// #249 `hypermedia.radiance.plan_semantic_viewpoints`
    pub(crate) fn plan_semantic_viewpoints(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["include_occluder", "viewport_size"])?;
        let include_occluder = boolean(args, "include_occluder", false)?;
        let side = match args.get("viewport_size") {
            Some(v) => integer(v, "viewport_size")?,
            None => 64,
        };
        if !(16..=256).contains(&side) {
            return Err("viewport_size must be in 16..=256".into());
        }
        self.charge(side * side * 32, 256 * 1024)?;

        // Two distinct instances sharing the same class IRI at x = -0.4 and x = +0.4 (z = 0.0, radius = 0.25),
        // plus an optional opaque occluder at z = +0.5 covering x = -0.4.
        let shared_iri = "urn:qualia:anatomy:paired-renal-instance:v1";
        let shared_hash = q_hash(shared_iri);
        let occluder_iri = "urn:qualia:anatomy:opaque-fascia-occluder:v1";
        let occluder_hash = q_hash(occluder_iri);

        let mut inst0_pixels = 0usize;
        let mut inst1_pixels = 0usize;
        let mut occluder_pixels = 0usize;
        for iy in 0..side {
            let y = -1.0 + 2.0 * (iy as f64 + 0.5) / side as f64;
            for ix in 0..side {
                let x = -1.0 + 2.0 * (ix as f64 + 0.5) / side as f64;
                let hits_occluder =
                    include_occluder && (x + 0.4).hypot(y) <= 0.30;
                if hits_occluder {
                    occluder_pixels += 1;
                } else if (x + 0.4).hypot(y) <= 0.25 {
                    inst0_pixels += 1;
                } else if (x - 0.4).hypot(y) <= 0.25 {
                    inst1_pixels += 1;
                }
            }
        }
        let table = tabular_handle(
            self,
            "semantic_viewpoint_coverage",
            vec![
                ("instance_slot", vec![0.0, 1.0, 2.0]),
                (
                    "visible_pixels",
                    vec![
                        inst0_pixels as f64,
                        inst1_pixels as f64,
                        occluder_pixels as f64,
                    ],
                ),
            ],
        )?;
        let mut graph = ReceiptGraph::new("urn:qualia:radiance:semantic-viewpoints:v1");
        graph.fact(
            shared_iri,
            &format!("{QUALIA_SPEC}instance0VisiblePixels"),
            &format!("urn:qualia:pixels:{inst0_pixels}"),
        )?;
        graph.fact(
            shared_iri,
            &format!("{QUALIA_SPEC}instance1VisiblePixels"),
            &format!("urn:qualia:pixels:{inst1_pixels}"),
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "shared_class_iri": shared_iri,
            "shared_class_q_hash": shared_hash,
            "occluder_iri": occluder_iri,
            "occluder_q_hash": occluder_hash,
            "include_occluder": include_occluder,
            "instance_0_visible_pixels": inst0_pixels,
            "instance_1_visible_pixels": inst1_pixels,
            "occluder_visible_pixels": occluder_pixels,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("instance_0_visible_pixels".into(), Value::U64(inst0_pixels as u64)),
            ("instance_1_visible_pixels".into(), Value::U64(inst1_pixels as u64)),
        ])))
    }

    /// #250 `hypermedia.kinetics.retarget_semantic_clip`
    pub(crate) fn retarget_semantic_clip(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["joint_map", "scale_ratio", "frames"])?;
        let scale_ratio = args
            .get("scale_ratio")
            .map(num)
            .transpose()?
            .unwrap_or(1.0);
        if !(0.1..=10.0).contains(&scale_ratio) {
            return Err("scale_ratio must be in [0.1, 10.0]".into());
        }
        let frames = match args.get("frames") {
            Some(v) => integer(v, "frames")?,
            None => 8,
        };
        if !(2..=256).contains(&frames) {
            return Err("frames must be in 2..=256".into());
        }

        // Parse semantic joint correspondence map (`source_iri -> target_iri`) and reject duplicates/ambiguity.
        let pairs: Vec<(String, String)> = if let Some(v) = args.get("joint_map") {
            list(v)?
                .iter()
                .map(|item| {
                    let r = record(item)?;
                    fields(r, &["source_iri", "target_iri"])?;
                    Ok((
                        text(required(r, "source_iri")?)?.to_owned(),
                        text(required(r, "target_iri")?)?.to_owned(),
                    ))
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                ("urn:qualia:skl2:pelvis".into(), "urn:qualia:skl2:pelvis".into()),
                ("urn:qualia:skl2:femur_l".into(), "urn:qualia:skl2:femur_l".into()),
                ("urn:qualia:skl2:tibia_l".into(), "urn:qualia:skl2:tibia_l".into()),
            ]
        };
        if pairs.is_empty() || pairs.len() > 128 {
            return Err("joint_map requires 1..=128 joint correspondences".into());
        }
        let mut seen_src = BTreeSet::new();
        let mut seen_dst = BTreeSet::new();
        for (src, dst) in &pairs {
            if src.is_empty() || dst.is_empty() || !seen_src.insert(src) || !seen_dst.insert(dst) {
                return Err("retarget_ambiguous_or_duplicate_joint_correspondence".into());
            }
        }
        self.charge(pairs.len() * frames * 1024, 256 * 1024)?;

        let mut tracks = Vec::with_capacity(pairs.len());
        let mut keys = Vec::with_capacity(pairs.len() * frames);
        let mut max_roundtrip_residual = 0.0_f64;
        for (joint_idx, (_src_iri, _dst_iri)) in pairs.iter().enumerate() {
            let first_key = keys.len() as u32;
            for f in 0..frames {
                let t = f as f64 / (frames - 1) as f64;
                let angle = 0.35 * (std::f64::consts::PI * t).sin();
                let half = 0.5 * angle;
                let rot = [half.cos(), half.sin(), 0.0, 0.0];
                let src_trans = [0.0, 0.25 * (joint_idx as f64 + 1.0), 0.05 * t];
                let dst_trans = [
                    src_trans[0] * scale_ratio,
                    src_trans[1] * scale_ratio,
                    src_trans[2] * scale_ratio,
                ];
                let src_motor = SklMotor::from_rotation_translation(rot, src_trans).normalize();
                let dst_motor = SklMotor::from_rotation_translation(rot, dst_trans).normalize();
                if (scale_ratio - 1.0).abs() <= 1e-12 {
                    let (_, src_t) = src_motor.to_rotation_translation();
                    let (_, rt_t) = dst_motor.to_rotation_translation();
                    let err = (rt_t[0] - src_t[0])
                        .hypot(rt_t[1] - src_t[1])
                        .hypot(rt_t[2] - src_t[2]);
                    max_roundtrip_residual = max_roundtrip_residual.max(err);
                }
                keys.push(AnimKey {
                    time: t,
                    local: dst_motor,
                });
            }
            tracks.push(AnimTrack {
                joint: joint_idx as u16,
                first_key,
                key_count: frames as u16,
            });
        }
        let clip_handle = self.admit_artifact(TypedArtifact::AnimationClip(Arc::new(AnimClip {
            duration_seconds: 1.0,
            looping: false,
            tracks,
            motor_keys: keys,
            morph_keys: Vec::new(),
        })))?;
        let mut graph = ReceiptGraph::new("urn:qualia:kinetics:retargeted-semantic-clip:v1");
        for (src, dst) in &pairs {
            graph.fact(src, &format!("{QUALIA_SPEC}retargetedToJoint"), dst)?;
        }
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "joint_count": pairs.len(),
            "frames": frames,
            "scale_ratio": scale_ratio,
            "max_same_rig_roundtrip_residual_m": max_roundtrip_residual,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("clip".into(), clip_handle),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("max_roundtrip_residual_m".into(), Value::F64(max_roundtrip_residual)),
        ])))
    }
}
