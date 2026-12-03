//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


use qualia_core_db::{
    q42::selective_streamer::{
        CONTAINER_KIND_10D, CONTAINER_KIND_ALL, CONTAINER_KIND_Q42, HmcIndexSliceEntry,
        ResolvedByteRange, SelectiveStreamQuery, resolve_selective_hmc_ranges_zero_heap,
    },
    q_hash,
};
use serde_json::json;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{Args, AssetHost, Value, fields, integer, list, record, required, text};
use super::{QUALIA_SPEC, tabular_handle};

impl AssetHost<'_> {
    /// #243 `qualia.container.plan_hmc_semantic_working_set`
    pub(crate) fn plan_hmc_semantic_working_set(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["target_organ_iri", "max_lod_tier", "byte_budget", "scale_band_id"],
        )?;
        let target_iri = match args.get("target_organ_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:heart-left-ventricle:v1",
        };
        let target_hash = q_hash(target_iri);
        let max_lod = match args.get("max_lod_tier") {
            Some(v) => integer(v, "max_lod_tier")? as u8,
            None => 1,
        };
        let scale_band = match args.get("scale_band_id") {
            Some(v) => integer(v, "scale_band_id")? as u8,
            None => 1,
        };
        let byte_budget = match args.get("byte_budget") {
            Some(v) => integer(v, "byte_budget")? as u64,
            None => 65_536,
        };
        if !(8_192..=10_737_418_240).contains(&byte_budget) {
            return Err("byte_budget must be between 8192 and 10 GiB".into());
        }
        self.charge(64_000, 128 * 1024)?;

        let unrelated_hash = q_hash("urn:qualia:anatomy:unrelated-distal-limb:v1");
        let index = [
            HmcIndexSliceEntry {
                entry_id: 0,
                container_kind: CONTAINER_KIND_Q42,
                spatial_cell_hash: 0,
                scale_band_id: scale_band,
                organ_id: target_hash,
                lod_tier: 0,
                byte_offset: 4096,
                byte_length: 16384,
                expected_crc32c: 0x1122_3344,
            },
            HmcIndexSliceEntry {
                entry_id: 1,
                container_kind: CONTAINER_KIND_10D,
                spatial_cell_hash: 0,
                scale_band_id: scale_band,
                organ_id: target_hash,
                lod_tier: max_lod,
                byte_offset: 20480,
                byte_length: 24576,
                expected_crc32c: 0x5566_7788,
            },
            HmcIndexSliceEntry {
                entry_id: 2,
                container_kind: CONTAINER_KIND_10D,
                spatial_cell_hash: 0,
                scale_band_id: scale_band,
                organ_id: target_hash,
                lod_tier: max_lod.saturating_add(1),
                byte_offset: 45056,
                byte_length: 65536,
                expected_crc32c: 0x99aa_bbcc,
            },
            HmcIndexSliceEntry {
                entry_id: 3,
                container_kind: CONTAINER_KIND_10D,
                spatial_cell_hash: 0,
                scale_band_id: scale_band,
                organ_id: unrelated_hash,
                lod_tier: 0,
                byte_offset: 110592,
                byte_length: 32768,
                expected_crc32c: 0xddee_ff00,
            },
        ];

        // Pin semantic_model.q42 (entry 0) + matching target organ at requested LOD tier.
        let q0 = SelectiveStreamQuery::new()
            .with_organ(target_hash)
            .with_scale_band(scale_band)
            .with_lod(0)
            .with_container_mask(CONTAINER_KIND_Q42);
        let q1 = SelectiveStreamQuery::new()
            .with_organ(target_hash)
            .with_scale_band(scale_band)
            .with_lod(max_lod)
            .with_container_mask(CONTAINER_KIND_ALL);
        let mut ranges = [ResolvedByteRange {
            entry_id: 0,
            container_kind: 0,
            byte_offset: 0,
            byte_length: 0,
            expected_crc32c: 0,
        }; 8];
        let (count0, oracle0) =
            resolve_selective_hmc_ranges_zero_heap(&index, &q0, byte_budget, false, &mut ranges[..4])
                .map_err(|e| format!("Selective working-set Q42 plan failed: {e:?}"))?;
        let remaining = byte_budget.saturating_sub(oracle0.total_bytes_requested);
        let (count1, oracle1) = if max_lod == 0 {
            (0, oracle0)
        } else {
            resolve_selective_hmc_ranges_zero_heap(&index, &q1, remaining, false, &mut ranges[count0..])
                .map_err(|e| format!("Selective working-set leaf plan failed: {e:?}"))?
        };
        let total_count = count0 + count1;
        let selected = &ranges[..total_count];
        let total_bytes: u64 = selected.iter().map(|r| u64::from(r.byte_length)).sum();
        if total_bytes > byte_budget {
            return Err("Working-set plan exceeded caller byte budget".into());
        }
        let deferred_count = index.len().saturating_sub(total_count);
        let table = tabular_handle(
            self,
            "hmc_working_set_ranges",
            vec![
                ("entry_id", selected.iter().map(|r| f64::from(r.entry_id)).collect()),
                ("byte_offset", selected.iter().map(|r| r.byte_offset as f64).collect()),
                ("byte_length", selected.iter().map(|r| f64::from(r.byte_length)).collect()),
            ],
        )?;
        let mut graph = ReceiptGraph::new("urn:qualia:container:hmc-working-set:v1");
        graph.fact(
            target_iri,
            &format!("{QUALIA_SPEC}workingSetBytes"),
            &format!("urn:qualia:bytes:{total_bytes}"),
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "target_organ_iri": target_iri,
            "byte_budget": byte_budget,
            "total_bytes_planned": total_bytes,
            "selected_range_count": total_count,
            "deferred_or_skipped_entries": deferred_count,
            "unrelated_payload_bytes_read": 0,
            "last_oracle_skipped": oracle1.untouched_entries_skipped,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("plan".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("unrelated_payload_bytes_read".into(), Value::U64(0)),
        ])))
    }

    /// #244 `qualia.provenance.rebase_hmc_review_anchors`
    pub(crate) fn rebase_hmc_review_anchors(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["anchors", "revision_b_leaves"])?;
        #[derive(Clone)]
        struct AnchorIn {
            id: String,
            key: String,
            semantic_iri: String,
            digest: String,
        }
        #[derive(Clone)]
        struct LeafIn {
            key: String,
            semantic_iri: String,
            digest: String,
        }
        let anchors = if let Some(v) = args.get("anchors") {
            list(v)?
                .iter()
                .map(|item| {
                    let r = record(item)?;
                    fields(r, &["id", "key", "semantic_iri", "digest"])?;
                    Ok(AnchorIn {
                        id: text(required(r, "id")?)?.to_owned(),
                        key: text(required(r, "key")?)?.to_owned(),
                        semantic_iri: text(required(r, "semantic_iri")?)?.to_owned(),
                        digest: text(required(r, "digest")?)?.to_owned(),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                AnchorIn {
                    id: "rev_1".into(),
                    key: "leaf_a.10d".into(),
                    semantic_iri: "urn:qualia:organ:a".into(),
                    digest: "sha256:1111".into(),
                },
                AnchorIn {
                    id: "rev_2".into(),
                    key: "leaf_b_old.10d".into(),
                    semantic_iri: "urn:qualia:organ:b".into(),
                    digest: "sha256:2222".into(),
                },
                AnchorIn {
                    id: "rev_3".into(),
                    key: "leaf_dup.10d".into(),
                    semantic_iri: "urn:qualia:organ:dup".into(),
                    digest: "sha256:3333".into(),
                },
                AnchorIn {
                    id: "rev_4".into(),
                    key: "leaf_removed.10d".into(),
                    semantic_iri: "urn:qualia:organ:gone".into(),
                    digest: "sha256:4444".into(),
                },
            ]
        };
        let leaves = if let Some(v) = args.get("revision_b_leaves") {
            list(v)?
                .iter()
                .map(|item| {
                    let r = record(item)?;
                    fields(r, &["key", "semantic_iri", "digest"])?;
                    Ok(LeafIn {
                        key: text(required(r, "key")?)?.to_owned(),
                        semantic_iri: text(required(r, "semantic_iri")?)?.to_owned(),
                        digest: text(required(r, "digest")?)?.to_owned(),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                LeafIn {
                    key: "leaf_a.10d".into(),
                    semantic_iri: "urn:qualia:organ:a".into(),
                    digest: "sha256:1111".into(),
                },
                LeafIn {
                    key: "leaf_b_renamed.10d".into(),
                    semantic_iri: "urn:qualia:organ:b".into(),
                    digest: "sha256:2222".into(),
                },
                LeafIn {
                    key: "leaf_dup_1.10d".into(),
                    semantic_iri: "urn:qualia:organ:dup".into(),
                    digest: "sha256:3333".into(),
                },
                LeafIn {
                    key: "leaf_dup_2.10d".into(),
                    semantic_iri: "urn:qualia:organ:dup".into(),
                    digest: "sha256:3333".into(),
                },
            ]
        };
        self.charge((anchors.len() + leaves.len()) * 4096, 256 * 1024)?;

        let mut statuses = Vec::with_capacity(anchors.len());
        let mut status_codes = Vec::with_capacity(anchors.len());
        let mut graph = ReceiptGraph::new("urn:qualia:provenance:rebased-review-anchors:v1");
        for a in &anchors {
            let exact: Vec<_> = leaves
                .iter()
                .filter(|l| l.key == a.key && l.semantic_iri == a.semantic_iri && l.digest == a.digest)
                .collect();
            let (status, resolved_key, code) = if exact.len() == 1 {
                ("Unchanged", Some(exact[0].key.clone()), 0.0)
            } else {
                let candidates: Vec<_> = leaves
                    .iter()
                    .filter(|l| l.semantic_iri == a.semantic_iri && l.digest == a.digest)
                    .collect();
                match candidates.len() {
                    1 => ("Moved", Some(candidates[0].key.clone()), 1.0),
                    n if n > 1 => ("Ambiguous", None, 2.0),
                    _ => ("Missing", None, 3.0),
                }
            };
            status_codes.push(code);
            let anchor_iri = format!("urn:qualia:review-anchor:{}", a.id);
            graph.fact(
                &anchor_iri,
                &format!("{QUALIA_SPEC}rebaseStatus"),
                &format!("{QUALIA_SPEC}{status}"),
            )?;
            statuses.push(json!({
                "anchor_id": a.id,
                "original_key": a.key,
                "semantic_iri": a.semantic_iri,
                "status": status,
                "resolved_key": resolved_key,
            }));
        }
        let table = tabular_handle(
            self,
            "rebased_review_anchors",
            vec![("status_code", status_codes)],
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "anchors": statuses,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
        ])))
    }
}
