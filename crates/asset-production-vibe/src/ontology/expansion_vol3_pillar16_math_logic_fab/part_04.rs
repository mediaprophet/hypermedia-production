//! Wave 9 (Volume III Pillar 16, `#806–#850`, 45 morphisms, 805 -> 850):
//! Formal Math, Statistics, Topology, Geometry, Science V&V, Solvers, Category, Logic, Vector & Fabrication.
//! (`START = 805`, `func_id 761..=805`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::super::{AgenticMorphismSpec, DEFAULT_ENVELOPE};
use vibescript_abi::{
    DeterminismGuarantee, EffectSet, FuncDescriptor, ParamSpec, PrimitiveKind, ReversibilityKind, StableFuncId,
};

const START: usize = 805;

#[allow(long_running_const_eval)]
pub(super) const PART: &[AgenticMorphismSpec] = &[
    AgenticMorphismSpec {
        id: "hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports",
        aliases: &[],
        category: "fabrication",
        morphism: "slice_multimaterial_fff_sla_and_organic_tree_supports",
        owner: "Hypermedia/vol3_pillar16_math_logic_fab::slice_multimaterial_fff_sla_and_organic_tree_supports",
        summary: "Full pure-Rust 3D-printing **Slicer**: Arachne medial-axis variable-extrusion perimeter walls, gyroid/lightning/cubic adaptive infill, soluble-interface multi-extruder purge towers, SLA resin suction-cup detection, and s.",
        domain: "Bounded QUDT arguments (part_height_mm?, part_volume_cm3?, layer_height_mm?, infill_fraction?, overhang_area_cm2?)",
        codomain: "(AttributedMesh, MaterialZones10d, PrinterProfile) -> (ArachneVariableWidthGcode, OrganicTreeSupportMesh10d, PrintTimeMassEstimate) with deterministic SHA-256 receipt",
        morphism_kind: "Functor",
        teleology: "Full pure-Rust 3D-printing **Slicer**: Arachne medial-axis variable-extrusion perimeter walls, gyroid/lightning/cubic adaptive infill, soluble-interface multi-extruder purge towers, SLA resin suction-cup detection, and s.",
        units_and_frames: "SI / QUDT v3.5.3 validated bounds, Sanctuary-safe receipts",
        arguments: "part_height_mm?, part_volume_cm3?, layer_height_mm?, infill_fraction?, overhang_area_cm2?",
        composable_with: &[],
        human_preview_affordance: "Deterministic fabrication formal math/logic/fabrication telemetry & SHA-256 receipt",
        abi_descriptor: morphism_func!(
            "slice_multimaterial_fff_sla_and_organic_tree_supports",
            "https://ns.civics.au/hypermedia/ext/fabrication#slice_multimaterial_fff_sla_and_organic_tree_supports",
            50,
            803,
            "(AttributedMesh, MaterialZones10d, PrinterProfile) -> (ArachneVariableWidthGcode, OrganicTreeSupportMesh10d, PrintTimeMassEstimate)",
            START + 42,
            &[ParamSpec::scalar("part_height_mm", PrimitiveKind::F64), ParamSpec::scalar("part_volume_cm3", PrimitiveKind::F64), ParamSpec::scalar("layer_height_mm", PrimitiveKind::F64), ParamSpec::scalar("infill_fraction", PrimitiveKind::F64), ParamSpec::scalar("overhang_area_cm2", PrimitiveKind::F64)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicExact,
            ReversibilityKind::StagedReversible,
        ),
    },
    AgenticMorphismSpec {
        id: "hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam",
        aliases: &[],
        category: "fabrication",
        morphism: "plan_laser_plasma_waterjet_kerf_and_pierce_cam",
        owner: "Hypermedia/vol3_pillar16_math_logic_fab::plan_laser_plasma_waterjet_kerf_and_pierce_cam",
        summary: "Plans 2D/5-axis **Laser, Plasma & Abrasive Waterjet** cutting: automatic lead-in/lead-out tabs, micro-joints, common-line shared cuts, dynamic **Waterjet Taper & Corner-Slowdown Lag Compensation**, and heat-dispersing sk.",
        domain: "Bounded QUDT arguments (cut_length_mm?, thickness_mm?, pierce_count?, cutter_kind?)",
        codomain: "(NestedSheetParts2D, MaterialThicknessSpec, CutterKind) -> (CutSequenceGcode, ThermalDistortionOrder) with deterministic SHA-256 receipt",
        morphism_kind: "Functor",
        teleology: "Plans 2D/5-axis **Laser, Plasma & Abrasive Waterjet** cutting: automatic lead-in/lead-out tabs, micro-joints, common-line shared cuts, dynamic **Waterjet Taper & Corner-Slowdown Lag Compensation**, and heat-dispersing sk.",
        units_and_frames: "SI / QUDT v3.5.3 validated bounds, Sanctuary-safe receipts",
        arguments: "cut_length_mm?, thickness_mm?, pierce_count?, cutter_kind?",
        composable_with: &[],
        human_preview_affordance: "Deterministic fabrication formal math/logic/fabrication telemetry & SHA-256 receipt",
        abi_descriptor: morphism_func!(
            "plan_laser_plasma_waterjet_kerf_and_pierce_cam",
            "https://ns.civics.au/hypermedia/ext/fabrication#plan_laser_plasma_waterjet_kerf_and_pierce_cam",
            50,
            804,
            "(NestedSheetParts2D, MaterialThicknessSpec, CutterKind) -> (CutSequenceGcode, ThermalDistortionOrder)",
            START + 43,
            &[ParamSpec::scalar("cut_length_mm", PrimitiveKind::F64), ParamSpec::scalar("thickness_mm", PrimitiveKind::F64), ParamSpec::scalar("pierce_count", PrimitiveKind::I64), ParamSpec::slice("cutter_kind", PrimitiveKind::U8, 0, u32::MAX)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicExact,
            ReversibilityKind::StagedReversible,
        ),
    },
    AgenticMorphismSpec {
        id: "hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam",
        aliases: &[],
        category: "fabrication",
        morphism: "plan_4axis_wire_edm_and_6axis_robotic_waam",
        owner: "Hypermedia/vol3_pillar16_math_logic_fab::plan_4axis_wire_edm_and_6axis_robotic_waam",
        summary: "Synchronized upper/lower guide **4-Axis Ruled-Surface Wire-EDM** pathing alongside non-planar **6-Axis Robotic Wire-Arc / Laser-Cladding Additive Manufacturing (`WAAM`/`DED`)** overhang-free multi-directional slicing.",
        domain: "Bounded QUDT arguments (guide_span_mm?, taper_angle_deg?, wire_diameter_mm?, deposition_rate_kg_hr?)",
        codomain: "(RuledDieOrLargePart10d, ProcessSpec) -> (SynchronizedUvXyToolpath, InterpassThermalSchedule) with deterministic SHA-256 receipt",
        morphism_kind: "Functor",
        teleology: "Synchronized upper/lower guide **4-Axis Ruled-Surface Wire-EDM** pathing alongside non-planar **6-Axis Robotic Wire-Arc / Laser-Cladding Additive Manufacturing (`WAAM`/`DED`)** overhang-free multi-directional slicing.",
        units_and_frames: "SI / QUDT v3.5.3 validated bounds, Sanctuary-safe receipts",
        arguments: "guide_span_mm?, taper_angle_deg?, wire_diameter_mm?, deposition_rate_kg_hr?",
        composable_with: &[],
        human_preview_affordance: "Deterministic fabrication formal math/logic/fabrication telemetry & SHA-256 receipt",
        abi_descriptor: morphism_func!(
            "plan_4axis_wire_edm_and_6axis_robotic_waam",
            "https://ns.civics.au/hypermedia/ext/fabrication#plan_4axis_wire_edm_and_6axis_robotic_waam",
            50,
            805,
            "(RuledDieOrLargePart10d, ProcessSpec) -> (SynchronizedUvXyToolpath, InterpassThermalSchedule)",
            START + 44,
            &[ParamSpec::scalar("guide_span_mm", PrimitiveKind::F64), ParamSpec::scalar("taper_angle_deg", PrimitiveKind::F64), ParamSpec::scalar("wire_diameter_mm", PrimitiveKind::F64), ParamSpec::scalar("deposition_rate_kg_hr", PrimitiveKind::F64)],
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicExact,
            ReversibilityKind::StagedReversible,
        ),
    },
];
