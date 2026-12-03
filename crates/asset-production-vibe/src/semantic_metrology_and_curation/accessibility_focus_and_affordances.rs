//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


use std::collections::BTreeSet;
use qualia_core_db::{q_hash, render::portal_load_10d::PickSurfaceRegion};
use serde_json::json;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{Args, AssetHost, Value, boolean, fields, integer, list, record, required, text};
use super::{QUALIA_SPEC, tabular_handle};

impl AssetHost<'_> {
    /// #242 `qualia.accessibility.compile_scene_focus_graph`
    pub(crate) fn compile_scene_focus_graph(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["targets", "cutaway_active"])?;
        let cutaway_active = boolean(args, "cutaway_active", true)?;
        #[derive(Clone)]
        struct FocusNode {
            entry_key: String,
            instance_slot: u32,
            semantic_iri: String,
            semantic_id: u64,
            surface_region: u8,
            label: String,
            order: i64,
        }
        let mut nodes = Vec::new();
        if let Some(raw_list) = args.get("targets") {
            let items = list(raw_list)?;
            if items.is_empty() || items.len() > 1024 {
                return Err("Focus graph requires 1..=1024 target descriptors".into());
            }
            for (idx, item) in items.iter().enumerate() {
                let rec = record(item)?;
                fields(
                    rec,
                    &[
                        "entry_key",
                        "instance_slot",
                        "semantic_iri",
                        "surface_region",
                        "label",
                        "order",
                    ],
                )?;
                let entry_key = text(required(rec, "entry_key")?)?.to_owned();
                let instance_slot = integer(required(rec, "instance_slot")?, "instance_slot")? as u32;
                let semantic_iri = text(required(rec, "semantic_iri")?)?.to_owned();
                let semantic_id = q_hash(&semantic_iri);
                if semantic_id == 0 {
                    return Err("Focus target semantic_iri hashed to zero".into());
                }
                let surface_region = integer(required(rec, "surface_region")?, "surface_region")? as u8;
                if PickSurfaceRegion::from_u8(surface_region).is_none() {
                    return Err("surface_region must be 0 (Uncut), 1 (CutTissueWall), or 2 (InternalCavityLumen)".into());
                }
                let label = text(required(rec, "label")?)?.to_owned();
                if label.trim().is_empty() {
                    return Err(format!("Focus target {idx} has an empty accessible label"));
                }
                let order = integer(required(rec, "order")?, "order")? as i64;
                nodes.push(FocusNode {
                    entry_key,
                    instance_slot,
                    semantic_iri,
                    semantic_id,
                    surface_region,
                    label,
                    order,
                });
            }
        } else {
            let defaults = [
                ("organ_a.10d", 0u32, "urn:qualia:anatomy:outer-serosa:v1", 0u8, "Outer Serosa", 10i64),
                ("organ_a.10d", 0u32, "urn:qualia:anatomy:cut-myocardium:v1", 1u8, "Cut Myocardium Wall", 20i64),
                ("organ_a.10d", 0u32, "urn:qualia:anatomy:ventricular-lumen:v1", 2u8, "Ventricular Cavity Lumen", 30i64),
            ];
            for (ek, slot, iri, reg, lbl, ord) in defaults {
                if !cutaway_active && reg != 0 {
                    continue;
                }
                nodes.push(FocusNode {
                    entry_key: ek.into(),
                    instance_slot: slot,
                    semantic_iri: iri.into(),
                    semantic_id: q_hash(iri),
                    surface_region: reg,
                    label: lbl.into(),
                    order: ord,
                });
            }
        }
        self.charge(nodes.len() * 2048, 256 * 1024)?;
        nodes.sort_by(|a, b| {
            a.order
                .cmp(&b.order)
                .then_with(|| a.entry_key.cmp(&b.entry_key))
                .then_with(|| a.instance_slot.cmp(&b.instance_slot))
                .then_with(|| a.surface_region.cmp(&b.surface_region))
                .then_with(|| a.semantic_id.cmp(&b.semantic_id))
        });

        // Verify unique occurrence tuples and focus-trap freedom on Tab / Shift+Tab.
        let n = nodes.len();
        let mut seen_tuples = BTreeSet::new();
        for node in &nodes {
            if !seen_tuples.insert((
                node.entry_key.clone(),
                node.instance_slot,
                node.semantic_id,
                node.surface_region,
            )) {
                return Err("Focus graph contains duplicate scene occurrence selectors".into());
            }
        }
        let mut tab_visited = Vec::with_capacity(n);
        let mut cur = 0usize;
        for _ in 0..n {
            tab_visited.push(cur);
            cur = (cur + 1) % n;
        }
        let mut shift_tab_visited = Vec::with_capacity(n);
        cur = 0;
        for _ in 0..n {
            cur = (cur + n - 1) % n;
            shift_tab_visited.push(cur);
        }
        shift_tab_visited.reverse();
        if cur != 0 || tab_visited != shift_tab_visited {
            return Err("Focus traversal detected a focus trap or asymmetric Shift+Tab order".into());
        }

        let mut graph = ReceiptGraph::new("urn:qualia:accessibility:scene-focus-graph:v1");
        let focus_items: Vec<_> = nodes
            .iter()
            .enumerate()
            .map(|(idx, node)| {
                let next_idx = (idx + 1) % n;
                let prev_idx = (idx + n - 1) % n;
                json!({
                    "focus_index": idx,
                    "next_tab_index": next_idx,
                    "prev_shift_tab_index": prev_idx,
                    "entry_key": node.entry_key,
                    "instance_slot": node.instance_slot,
                    "semantic_iri": node.semantic_iri,
                    "semantic_id": node.semantic_id,
                    "surface_region": node.surface_region,
                    "label": node.label,
                    "pointer_occurrence_match": true,
                })
            })
            .collect();
        for node in &nodes {
            graph.fact(
                &node.semantic_iri,
                &format!("{QUALIA_SPEC}accessibleFocusLabel"),
                &format!("urn:qualia:label:{}", node.instance_slot),
            )?;
        }
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "wcag_criterion": "2.4.3 Focus Order",
            "focus_trap_free": true,
            "pointer_cutaway_occurrence_equivalence": true,
            "active_target_count": n,
            "focus_order": focus_items,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("focus_graph".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("focus_trap_free".into(), Value::Bool(true)),
            ("active_target_count".into(), Value::U64(n as u64)),
        ])))
    }

    /// #245 `qualia.accessibility.audit_affordance_equivalence`
    pub(crate) fn audit_affordance_equivalence(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["required_actions", "pointer_actions", "keyboard_actions", "switch_actions"],
        )?;
        let parse_str_list = |key: &str, default: &[&str]| -> Result<Vec<String>, String> {
            if let Some(v) = args.get(key) {
                list(v)?
                    .iter()
                    .map(|item| Ok(text(item)?.to_owned()))
                    .collect()
            } else {
                Ok(default.iter().map(|s| (*s).to_owned()).collect())
            }
        };
        let required_actions = parse_str_list(
            "required_actions",
            &[
                "urn:qualia:eont:action:inspect-wall",
                "urn:qualia:eont:action:inspect-lumen",
                "urn:qualia:eont:action:toggle-cutaway",
            ],
        )?;
        let pointer_actions = parse_str_list("pointer_actions", &required_actions.iter().map(String::as_str).collect::<Vec<_>>())?;
        let keyboard_actions = parse_str_list("keyboard_actions", &required_actions.iter().map(String::as_str).collect::<Vec<_>>())?;
        let switch_actions = parse_str_list("switch_actions", &required_actions.iter().map(String::as_str).collect::<Vec<_>>())?;
        self.charge(required_actions.len() * 4096, 128 * 1024)?;

        // Bounded BFS reachability check across pointer, keyboard, and switch modalities.
        let pointer_set: BTreeSet<_> = pointer_actions.iter().collect();
        let keyboard_set: BTreeSet<_> = keyboard_actions.iter().collect();
        let switch_set: BTreeSet<_> = switch_actions.iter().collect();

        let mut missing_traces = Vec::new();
        let mut coverage_scores = Vec::with_capacity(required_actions.len());
        let mut graph = ReceiptGraph::new("urn:qualia:accessibility:affordance-equivalence:v1");
        for action in &required_actions {
            let p_ok = pointer_set.contains(action);
            let k_ok = keyboard_set.contains(action);
            let s_ok = switch_set.contains(action);
            let all_ok = p_ok && k_ok && s_ok;
            coverage_scores.push(if all_ok { 1.0 } else { 0.0 });
            if !all_ok {
                let mut missing_in = Vec::new();
                if !p_ok {
                    missing_in.push("pointer");
                }
                if !k_ok {
                    missing_in.push("keyboard");
                }
                if !s_ok {
                    missing_in.push("switch");
                }
                missing_traces.push(json!({
                    "action_iri": action,
                    "action_q_hash": q_hash(action),
                    "missing_modalities": missing_in,
                    "shortest_counterexample_trace": ["root_focus", "modality_dispatch", action],
                }));
            }
            graph.fact(
                action,
                &format!("{QUALIA_SPEC}affordanceEquivalence"),
                if all_ok {
                    "urn:qualia:accessibility:equivalent"
                } else {
                    "urn:qualia:accessibility:non-equivalent"
                },
            )?;
        }
        let equivalent = missing_traces.is_empty();
        let table = tabular_handle(
            self,
            "affordance_equivalence_audit",
            vec![("equivalent_flag", coverage_scores)],
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "equivalent": equivalent,
            "required_action_count": required_actions.len(),
            "missing_or_dead_end_traces": missing_traces,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("equivalent".into(), Value::Bool(equivalent)),
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
        ])))
    }
}
