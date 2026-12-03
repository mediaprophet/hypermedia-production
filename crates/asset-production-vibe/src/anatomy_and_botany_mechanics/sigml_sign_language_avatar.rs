//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::{collections::BTreeMap, sync::Arc};
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use qualia_core_db::etalon_render::skeletal::{Key, MAX_KEYS, Motor, Track, valid_motor};
use sha2::{Digest, Sha256};
use crate::{Args, AssetHost, TypedArtifact, Value, artifact::AnimClip, fields, list, record, required, text, vector};
use super::{absolute_iri, bounded, norm};

impl AssetHost<'_> {
    pub(crate) fn synthesize_sigml_sign_language_avatar(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "rig",
                "signs",
                "score",
                "sign_rate_hz",
                "coarticulation_blend_s",
            ],
        )?;
        let TypedArtifact::SkeletalRig(rig) = self.workspace.typed(required(args, "rig")?)? else {
            return Err("Sign score requires an admitted typed skeletal rig".into());
        };
        let rig = Arc::clone(rig);
        rig.validate()
            .map_err(|e| format!("Sign score rig: {e:?}"))?;
        let signs = list(required(args, "signs")?)?;
        let score = list(required(args, "score")?)?;
        if !(1..=64).contains(&signs.len()) || !(1..=256).contains(&score.len()) {
            return Err("Sign score requires 1–64 authored poses and 1–256 sign events".into());
        }
        let rate = bounded(args, "sign_rate_hz", 2.0, 0.5, 5.0)?;
        let blend = bounded(args, "coarticulation_blend_s", 0.10, 0.02, 0.4)?;
        let period = 1.0 / rate;
        if blend >= period {
            return Err("Coarticulation time must be shorter than the sign interval".into());
        }
        self.charge(
            signs.len() * 54 * 512 + score.len() * 54 * 128,
            2 * 1024 * 1024,
        )?;
        let mut digest = Sha256::new();
        digest.update(b"qualia-authored-sign-score/1");
        digest.update(rate.to_le_bytes());
        digest.update(blend.to_le_bytes());
        digest.update((rig.joints.len() as u64).to_le_bytes());
        let mut joints = BTreeMap::new();
        for (index, joint) in rig.joints.iter().enumerate() {
            if joint.joint_id == 0 || joints.insert(joint.joint_id, index as u16).is_some() {
                return Err("Sign score rig needs unique nonzero joint identifiers".into());
            }
            digest.update(joint.joint_id.to_le_bytes());
            digest.update(joint.parent_index.to_le_bytes());
        }
        let mut vocabulary = BTreeMap::<&str, BTreeMap<u16, Motor>>::new();
        let mut baseline = None::<Vec<u16>>;
        let mut joint_iris = BTreeMap::new();
        digest.update((signs.len() as u64).to_le_bytes());
        for row in signs {
            let row = record(row)?;
            fields(row, &["sign_iri", "joints"])?;
            let sign = text(required(row, "sign_iri")?)?;
            let channels = list(required(row, "joints")?)?;
            if !absolute_iri(sign) || !(20..=54).contains(&channels.len()) {
                return Err(
                    "A sign pose needs an absolute IRI and 20–54 authored joint channels".into(),
                );
            }
            let mut motors = BTreeMap::new();
            digest.update((sign.len() as u64).to_le_bytes());
            digest.update(sign.as_bytes());
            digest.update((channels.len() as u64).to_le_bytes());
            for item in channels {
                let item = record(item)?;
                fields(item, &["joint_iri", "rotation_wxyz", "local_translation_m"])?;
                let iri = text(required(item, "joint_iri")?)?;
                if !absolute_iri(iri) {
                    return Err("Invalid sign joint IRI".into());
                }
                let joint = qualia_core_db::q_hash(iri);
                if joint_iris
                    .insert(joint, iri)
                    .is_some_and(|prior| prior != iri)
                {
                    return Err("Different sign joint IRIs share one q_hash".into());
                }
                let slot = *joints
                    .get(&joint)
                    .ok_or("Sign pose joint is absent from the typed rig")?;
                let rotation = vector::<4>(required(item, "rotation_wxyz")?)?;
                let translation = vector::<3>(required(item, "local_translation_m")?)?;
                let q2: f64 = rotation.into_iter().map(|x| x * x).sum();
                if (q2 - 1.0).abs() > 1e-5 || norm(translation) > 5.0 {
                    return Err(
                        "Sign score requires unit rotation and local translation within 5 m".into(),
                    );
                }
                let motor = Motor::from_rotation_translation(rotation, translation);
                if !valid_motor(&motor) || motors.insert(slot, motor).is_some() {
                    return Err("Sign pose contains invalid or duplicate motor data".into());
                }
                digest.update(joint.to_le_bytes());
                digest.update((iri.len() as u64).to_le_bytes());
                digest.update(iri.as_bytes());
                for value in rotation.into_iter().chain(translation) {
                    digest.update(value.to_le_bytes());
                }
            }
            let current = motors.keys().copied().collect::<Vec<_>>();
            if baseline.as_ref().is_some_and(|prior| prior != &current) {
                return Err("All signs must author the same local joint channels".into());
            }
            baseline = Some(current);
            if vocabulary.insert(sign, motors).is_some() {
                return Err("Duplicate sign IRI".into());
            }
        }
        let slots = baseline.ok_or("Sign vocabulary is empty")?;
        let score = score.iter().map(text).collect::<Result<Vec<_>, _>>()?;
        digest.update((score.len() as u64).to_le_bytes());
        let timeline = score
            .iter()
            .map(|iri| {
                digest.update((iri.len() as u64).to_le_bytes());
                digest.update(iri.as_bytes());
                vocabulary
                    .get(iri)
                    .ok_or("Sign score refers to an unauthored pose")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let frame_count = 2 * score.len();
        if frame_count * slots.len() > MAX_KEYS {
            return Err(format!(
                "Sign score exceeds the native {MAX_KEYS}-key clip budget"
            ));
        }
        let duration_seconds = score.len() as f64 * period;
        let mut tracks = Vec::with_capacity(slots.len());
        let mut motor_keys = Vec::with_capacity(slots.len() * frame_count);
        for slot in slots {
            tracks.push(Track {
                joint: slot,
                first_key: motor_keys.len() as u32,
                key_count: frame_count as u16,
            });
            for (index, pose) in timeline.iter().enumerate() {
                let motor = pose[&slot];
                motor_keys.push(Key {
                    time: index as f64 * period,
                    local: motor,
                });
                let end = (index + 1) as f64 * period;
                let hold_until = if index + 1 == score.len() {
                    end
                } else {
                    end - blend
                };
                motor_keys.push(Key {
                    time: hold_until,
                    local: motor,
                });
            }
        }
        let context = format!("urn:qualia:authored-sign-score:{:x}", digest.finalize());
        let mut graph = ReceiptGraph::new(&context);
        for (index, sign) in score.iter().enumerate() {
            let tick = format!("{context}:event:{index}");
            graph.fact(&context, "urn:qualia:accessibility:has-sign-event", &tick)?;
            graph.fact(&tick, "urn:qualia:accessibility:authored-sign", sign)?;
            if index > 0 {
                graph.fact(
                    &tick,
                    "urn:qualia:accessibility:follows-sign-event",
                    &format!("{context}:event:{}", index - 1),
                )?;
            }
        }
        let clip = self.admit_artifact(TypedArtifact::AnimationClip(Arc::new(AnimClip {
            duration_seconds,
            looping: false,
            tracks,
            motor_keys,
            morph_keys: Vec::new(),
        })))?;
        let receipt =
            self.admit_encoded("q42", graph.seal(self.limits.resource_bytes.min(2 << 20))?)?;
        Ok(Value::Record(Args::from([
            ("clip".into(), clip),
            ("receipt".into(), receipt),
            ("duration_seconds".into(), Value::F64(duration_seconds)),
        ])))
    }
}
