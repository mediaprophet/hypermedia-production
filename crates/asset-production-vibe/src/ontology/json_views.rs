//! JSON discovery & contract serialization helpers for Hypermedia morphisms.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    morphism_param_qudt_bounds, AgenticMorphismSpec, CATEGORIES, HYPERMEDIA_PROVIDER_DESCRIPTOR,
    MORPHISMS, ONTOLOGY_NQUINS,
};
#[cfg(test)]
use super::resolve_morphism;
use serde_json::{json, Value};
use vibescript_abi::EffectSet;
#[cfg(test)]
use vibescript_abi::{ParamSpec, PrimitiveKind};

fn effect_names(effects: EffectSet) -> String {
    if effects.is_pure() {
        return "PURE_COMPUTE".into();
    }

    let known_effects = [
        (EffectSet::GRAPH_READ, "GRAPH_READ"),
        (EffectSet::GRAPH_MUTATE, "GRAPH_MUTATE"),
        (EffectSet::HARDWARE_IO, "HARDWARE_IO"),
        (EffectSet::EXTERNAL_NET, "EXTERNAL_NET"),
        (EffectSet::CRYPTO_VAULT, "CRYPTO_VAULT"),
        (EffectSet::TASK_SPAWN, "TASK_SPAWN"),
    ];
    let mut names = Vec::new();
    let mut remaining = effects.0;
    for (flag, name) in known_effects {
        if effects.contains_all(flag) {
            names.push(name.into());
            remaining &= !flag.0;
        }
    }
    if remaining != 0 {
        names.push(format!("{remaining:#010x}"));
    }
    names.join(" | ")
}

fn hex_bytes(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

/// Serializes the category-theoretic ontology taxonomy for agentic discovery (`synth.ontology.categories`).
pub fn categories_json() -> Value {
    static CACHED: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    CACHED
        .get_or_init(|| {
            let mut counts = std::collections::HashMap::<&'static str, usize>::with_capacity(CATEGORIES.len());
            for m in MORPHISMS {
                *counts.entry(m.category).or_insert(0) += 1;
            }
            json!({
                "schema": "hypermedia.categorical-ontology/v1",
                "provider_iri": HYPERMEDIA_PROVIDER_DESCRIPTOR.canonical_iri.iri,
                "provider_alias": HYPERMEDIA_PROVIDER_DESCRIPTOR.short_alias,
                "naming_paradigm": "category-theoretic (Objects + Morphisms f: Domain -> Codomain; zero -craft/legacy product names)",
                "total_ontology_nquins": ONTOLOGY_NQUINS.len(),
                "categories": CATEGORIES.iter().map(|c| {
                    let count = counts.get(c.id).copied().unwrap_or(0);
                    json!({
                        "id": c.id,
                        "sub_namespace_id": c.sub_id,
                        "iri": c.iri,
                        "object_space": c.object_space,
                        "morphism_purpose": c.pubmorphism_purpose,
                        "replaces_legacy_terms": c.replaces_legacy_terms,
                        "admitted_morphism_count": count,
                    })
                }).collect::<Vec<_>>(),
            })
        })
        .clone()
}

/// Serializes a single `AgenticMorphismSpec` including its `OntologicalContract` and `NQuin48` parity hashes.
pub fn morphism_to_json(m: &AgenticMorphismSpec) -> Value {
    let f = &m.abi_descriptor;
    let c = &f.contract;
    let pre_q = &ONTOLOGY_NQUINS[c.precondition_quin_span.0 as usize];
    let post_q = &ONTOLOGY_NQUINS[c.postcondition_quin_span.0 as usize];
    let inv_q = &ONTOLOGY_NQUINS[c.invariant_quin_span.0 as usize];
    let params = f.params.iter().map(|param| {
        json!({
            "name": param.name,
            "kind": format!("{:?}", param.kind),
            "min_elems": param.min_elems,
            "max_elems": param.max_elems,
        })
    }).collect::<Vec<_>>();
    let param_qudt_bounds = morphism_param_qudt_bounds(m.id)
        .iter()
        .map(|param| {
            let bounded = param.has_numeric_bounds == 1;
            let unit = vibescript_abi::qudt_units::normalize_qudt_unit(param.qudt_unit_iri);
            json!({
                "name": param.name,
                "qudt_unit_iri": unit.map_or(param.qudt_unit_iri, |unit| unit.iri),
                "qudt_dimension_iri": unit.map(|unit| unit.dimension_iri),
                "qudt_conversion_multiplier": unit.map(|unit| unit.conversion_multiplier()),
                "has_numeric_bounds": bounded,
                "min_inclusive": bounded.then(|| param.min_f64()),
                "max_inclusive": bounded.then(|| param.max_f64()),
            })
        })
        .collect::<Vec<_>>();
    json!({
        "id": m.id,
        "aliases": m.aliases,
        "category": m.category,
        "morphism": m.morphism,
        "owner": m.owner,
        "summary": m.summary,
        "arguments": m.arguments,
        "agentic_utility": {
            "domain": m.domain,
            "codomain": m.codomain,
            "morphism_kind": m.morphism_kind,
            "teleology": m.teleology,
            "units_and_frames": m.units_and_frames,
            "composable_with": m.composable_with,
            "human_preview_affordance": m.human_preview_affordance,
        },
        "ontological_contract": {
            "canonical_iri": f.canonical_iri.iri,
            "iri_fnv1a_hash": format!("{:016x}", f.canonical_iri.fnv1a_hash),
            "stable_id": {
                "sub_namespace_id": f.stable_id.sub_namespace_id,
                "func_id": f.stable_id.func_id,
            },
            "contract_digest_sha256": hex_bytes(&c.contract_digest),
            "schema_hash": format!("{:016x}", c.schema_hash),
            "effects": effect_names(f.effects),
            "effect_mask": f.effects.0,
            "determinism": format!("{:?}", f.determinism),
            "reversibility": format!("{:?}", f.reversibility),
            "params": params,
            "param_qudt_bounds": param_qudt_bounds,
            "envelope": {
                "max_ticks": f.envelope.max_ticks,
                "max_scratch_bytes": f.envelope.max_scratch_bytes,
                "max_output_bytes": f.envelope.max_output_bytes,
            },
            "nquin48_triples": {
                "precondition": {
                    "span": [c.precondition_quin_span.0, c.precondition_quin_span.1],
                    "parity_verified": pre_q.verify_parity(),
                    "parity_word": format!("{:016x}", pre_q.parity()),
                },
                "postcondition": {
                    "span": [c.postcondition_quin_span.0, c.postcondition_quin_span.1],
                    "parity_verified": post_q.verify_parity(),
                    "parity_word": format!("{:016x}", post_q.parity()),
                },
                "invariant": {
                    "span": [c.invariant_quin_span.0, c.invariant_quin_span.1],
                    "parity_verified": inv_q.verify_parity(),
                    "parity_word": format!("{:016x}", inv_q.parity()),
                },
            }
        }
    })
}

#[cfg(test)]
mod descriptor_metadata_tests {
    use super::*;
    use crate::ontology::DEFAULT_ENVELOPE;
    use vibescript_abi::{DeterminismGuarantee, FuncDescriptor, ReversibilityKind, StableFuncId};

    #[test]
    fn catalog_json_reports_custom_abi_metadata() {
        const PARAMS: &[ParamSpec] = &[ParamSpec::scalar("padding", PrimitiveKind::F64)];
        const EFFECTS: EffectSet = EffectSet::GRAPH_READ.union(EffectSet::HARDWARE_IO);
        let mut sample = *resolve_morphism("hypermedia.manifold.mesh_to_sdf_brick").unwrap();
        let original = sample.abi_descriptor;
        let span_index = original.contract.precondition_quin_span.0 / 3;
        sample.abi_descriptor = morphism_func!(
            original.name,
            original.canonical_iri.iri,
            original.stable_id.sub_namespace_id,
            original.stable_id.func_id,
            sample.domain,
            span_index,
            PARAMS,
            EFFECTS,
            DeterminismGuarantee::DeterministicTolerance,
            ReversibilityKind::StagedReversible,
        );

        let json = morphism_to_json(&sample);
        let contract = &json["ontological_contract"];
        assert_eq!(contract["effects"], "GRAPH_READ | HARDWARE_IO");
        assert_eq!(contract["effect_mask"], EFFECTS.0);
        assert_eq!(contract["determinism"], "DeterministicTolerance");
        assert_eq!(contract["reversibility"], "StagedReversible");
        assert_eq!(
            contract["params"],
            json!([{"name": "padding", "kind": "F64", "min_elems": 1, "max_elems": 1}])
        );
        assert_eq!(
            contract["param_qudt_bounds"][1],
            json!({
                "name": "padding",
                "qudt_unit_iri": "http://qudt.org/vocab/unit/M",
                "qudt_dimension_iri": "http://qudt.org/vocab/dimensionvector/A0E0L1I0M0H0T0D0",
                "qudt_conversion_multiplier": 1.0,
                "has_numeric_bounds": true,
                "min_inclusive": 0.01,
                "max_inclusive": 10.0,
            })
        );
        let alias = sample.aliases.first().unwrap();
        assert_eq!(
            morphism_param_qudt_bounds(alias),
            morphism_param_qudt_bounds(sample.id),
        );
        assert!(morphism_param_qudt_bounds("unknown").is_empty());
    }
}

/// Serializes morphisms filtered by optional `category` (`synth.ontology.morphisms`).
pub fn morphisms_json(category: Option<&str>) -> Value {
    let filtered: Vec<_> = MORPHISMS
        .iter()
        .filter(|m| category.is_none_or(|cat| m.category == cat))
        .map(morphism_to_json)
        .collect();
    json!({
        "schema": "hypermedia.categorical-morphisms/v1",
        "filter_category": category,
        "count": filtered.len(),
        "morphisms": filtered,
    })
}
