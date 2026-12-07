//! WP-31 categorical and formal kernel descriptors.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{AgenticMorphismSpec, DEFAULT_ENVELOPE};
use vibescript_abi::{DeterminismGuarantee, EffectSet, FuncDescriptor, ParamSpec, PrimitiveKind, ReversibilityKind, StableFuncId};

pub(super) const START: usize = super::expansion_p64_and_datacube::START + super::expansion_p64_and_datacube::BATCH.len();

pub(super) const BATCH: &[AgenticMorphismSpec] = &[
    AgenticMorphismSpec {
        id: "qualia.category.compute_pushout_pullback_and_kan_extension",
        aliases: &[],
        category: "category",
        morphism: "compute_pushout_pullback_and_kan_extension",
        owner: "QualiaDB and Hypermedia Production",
        summary: "Compute a finite directed attributed multigraph pullback or pushout and verify the projection or quotient witness.",
        domain: "FiniteAttributedMultigraphDiagram",
        codomain: "UniversalConstructionAndQ42MapWitness",
        morphism_kind: "Functor",
        teleology: "Preserve authored incidence and attributes and retain the exact structural map from each leg.",
        units_and_frames: "Zero-based vertex and edge slots with canonical RDF IRI attributes.",
        arguments: "operation=pullback|pushout, base, left, right, left_map, right_map, optional arena_budget_bytes.",
        composable_with: &[],
        human_preview_affordance: "Inspect the composed graph and its admitted projection or injection maps.",
        abi_descriptor: morphism_func!(
            "compute_pushout_pullback_and_kan_extension", "https://qualiadb.org/ext/qualia/category#compute_pushout_pullback_and_kan_extension",
            45, 281, "(FiniteAttributedMultigraphDiagram) -> UniversalConstructionAndQ42MapWitness", START + 0,
            &[ParamSpec::scalar("operation", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("base", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("left", PrimitiveKind::U64), ParamSpec::scalar("right", PrimitiveKind::U64), ParamSpec::scalar("left_map", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("right_map", PrimitiveKind::Utf8Bytes), ParamSpec::scalar("arena_budget_bytes", PrimitiveKind::U64)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicExact, ReversibilityKind::PureNoState,
        ),
    },
];
