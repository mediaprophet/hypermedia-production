//! WP-38 production descriptors.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{AgenticMorphismSpec, DEFAULT_ENVELOPE};
use vibescript_abi::{DeterminismGuarantee, EffectSet, FuncDescriptor, ParamSpec, PrimitiveKind, ReversibilityKind, StableFuncId};

pub(super) const START: usize = super::expansion_scientific_qudt::START + super::expansion_scientific_qudt::BATCH.len();

pub(super) const BATCH: &[AgenticMorphismSpec] = &[
    AgenticMorphismSpec {
        id: "hypermedia.kinetics.synthesize_laban_choreography",
        aliases: &[],
        category: "kinetics",
        morphism: "synthesize_laban_choreography",
        owner: "QualiaDB and Hypermedia Production",
        summary: "Retime an admitted SKL1 clip against authored beats and apply bounded Laban Effort path and time styling on a matching SKL2 rig.",
        domain: "AdmittedSkeletalClipAndAuthoredBeatPhrases",
        codomain: "RetimedSkeletalClipAndQ42EffortReceipt",
        morphism_kind: "Functor",
        teleology: "Retain source joint identity, authored beat endpoints, and the permitted spatial deviation.",
        units_and_frames: "Seconds, metres and exact PGA motor conventions from the mounted rig.",
        arguments: "source, rig, clip_iri, beat_times_s, phrases, optional samples_per_phrase and max_root_path_delta_m.",
        composable_with: &[],
        human_preview_affordance: "Inspect retimed motors and their authored effort phrases and beat bindings.",
        abi_descriptor: morphism_func!(
            "synthesize_laban_choreography", "https://qualiadb.org/ext/hypermedia/kinetics#synthesize_laban_choreography",
            7, 309, "(AdmittedSkeletalClipAndAuthoredBeatPhrases) -> RetimedSkeletalClipAndQ42EffortReceipt", START + 0,
            &[ParamSpec::scalar("source", PrimitiveKind::U64), ParamSpec::scalar("rig", PrimitiveKind::U64), ParamSpec::scalar("clip_iri", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("beat_times_s", PrimitiveKind::F64), ParamSpec::scalar("phrases", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("samples_per_phrase", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("max_root_path_delta_m", PrimitiveKind::F64)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicTolerance, ReversibilityKind::PureNoState,
        ),
    },
];
