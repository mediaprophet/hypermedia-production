//! WP-35 inclusion, trust and accessibility descriptors.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{AgenticMorphismSpec, DEFAULT_ENVELOPE};
use vibescript_abi::{DeterminismGuarantee, EffectSet, FuncDescriptor, ParamSpec, PrimitiveKind, ReversibilityKind, StableFuncId};

pub(super) const START: usize = super::expansion_category_kan::START + super::expansion_category_kan::BATCH.len();

pub(super) const BATCH: &[AgenticMorphismSpec] = &[
    AgenticMorphismSpec {
        id: "qualia.accessibility.synthesize_iso17049_tactile_braille",
        aliases: &[],
        category: "accessibility",
        morphism: "synthesize_iso17049_tactile_braille",
        owner: "QualiaDB and Hypermedia Production",
        summary: "Author bounded spherical-cap tactile relief from pretranscribed six-dot Braille and seal the plate with accessible CBLD labels.",
        domain: "AuthoredBrailleCellsAndPhysicalPlateParameters",
        codomain: "SdfbTactilePlateAndAccessibleSourceReceipt",
        morphism_kind: "Functor",
        teleology: "Maintain exact authored Braille spacing and source text through physical field encoding.",
        units_and_frames: "Authored millimetres, encoded metres, Unicode Braille pattern order and explicit language tags.",
        arguments: "braille_lines, accessible_text, entity_iri, dot_diameter_mm, dot_height_mm, plate_thickness_mm, and optional language, transcription system, spacing and voxel resolution.",
        composable_with: &[],
        human_preview_affordance: "Inspect tactile geometry, packed distances and accessible text before physical assessment.",
        abi_descriptor: morphism_func!(
            "synthesize_iso17049_tactile_braille", "https://qualiadb.org/ext/qualia/accessibility#synthesize_iso17049_tactile_braille",
            46, 318, "(AuthoredBrailleCellsAndPhysicalPlateParameters) -> SdfbTactilePlateAndAccessibleSourceReceipt", START + 0,
            &[ParamSpec::scalar("braille_lines", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("accessible_text", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("entity_iri", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("dot_diameter_mm", PrimitiveKind::F64), ParamSpec::scalar("dot_height_mm", PrimitiveKind::F64), ParamSpec::scalar("plate_thickness_mm", PrimitiveKind::F64), ParamSpec::scalar("spacing", PrimitiveKind::F64)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicTolerance, ReversibilityKind::PureNoState,
        ),
    },
];
