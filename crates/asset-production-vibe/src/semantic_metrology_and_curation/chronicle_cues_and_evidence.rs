//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


use chronicle_timeline_interchange::{
    captions::{CaptionCue, CaptionDocument, parse_vtt, write_vtt},
    time::Tick,
};
use qualia_core_db::q_hash;
use serde_json::json;
use sha2::{Digest, Sha256};
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{Args, AssetHost, Value, fields, integer, list, num, record, required, text};
use super::{OA_NS, QUALIA_SPEC, RDF_TYPE};

impl AssetHost<'_> {
    /// #247 `hypermedia.chronicle.bind_timed_semantic_cues`
    pub(crate) fn bind_timed_semantic_cues(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["cues", "seek_time_s"])?;
        struct CueSpec {
            id: String,
            start_num: i64,
            start_den: i64,
            end_num: i64,
            end_den: i64,
            text: String,
            entry_key: String,
            instance_slot: u32,
            semantic_iri: String,
            surface_region: u8,
        }
        let specs = if let Some(v) = args.get("cues") {
            list(v)?
                .iter()
                .map(|item| {
                    let r = record(item)?;
                    fields(
                        r,
                        &[
                            "id",
                            "start_num",
                            "start_den",
                            "end_num",
                            "end_den",
                            "text",
                            "entry_key",
                            "instance_slot",
                            "semantic_iri",
                            "surface_region",
                        ],
                    )?;
                    Ok(CueSpec {
                        id: text(required(r, "id")?)?.to_owned(),
                        start_num: integer(required(r, "start_num")?, "start_num")? as i64,
                        start_den: integer(required(r, "start_den")?, "start_den")? as i64,
                        end_num: integer(required(r, "end_num")?, "end_num")? as i64,
                        end_den: integer(required(r, "end_den")?, "end_den")? as i64,
                        text: text(required(r, "text")?)?.to_owned(),
                        entry_key: text(required(r, "entry_key")?)?.to_owned(),
                        instance_slot: integer(required(r, "instance_slot")?, "instance_slot")? as u32,
                        semantic_iri: text(required(r, "semantic_iri")?)?.to_owned(),
                        surface_region: integer(required(r, "surface_region")?, "surface_region")? as u8,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                CueSpec {
                    id: "cue_1".into(),
                    start_num: 0,
                    start_den: 1000,
                    end_num: 2500,
                    end_den: 1000,
                    text: "Inspect cut tissue wall along anterior plane.".into(),
                    entry_key: "heart.10d".into(),
                    instance_slot: 0,
                    semantic_iri: "urn:qualia:anatomy:cut-myocardium:v1".into(),
                    surface_region: 1,
                },
                CueSpec {
                    id: "cue_2".into(),
                    start_num: 2500,
                    start_den: 1000,
                    end_num: 5000,
                    end_den: 1000,
                    text: "Observe internal ventricular lumen flow.".into(),
                    entry_key: "heart.10d".into(),
                    instance_slot: 0,
                    semantic_iri: "urn:qualia:anatomy:ventricular-lumen:v1".into(),
                    surface_region: 2,
                },
            ]
        };
        if specs.is_empty() || specs.len() > 2048 {
            return Err("Timed semantic cues require 1..=2048 cues".into());
        }
        self.charge(specs.len() * 4096, 256 * 1024)?;

        let mut vtt_cues = Vec::with_capacity(specs.len());
        let mut graph = ReceiptGraph::new("urn:qualia:chronicle:timed-semantic-cues:v1");
        let mut max_quant_error_s = 0.0_f64;
        for s in &specs {
            if s.start_den <= 0 || s.end_den <= 0 || s.start_num < 0 || s.end_num <= s.start_num {
                return Err(format!("Cue {} has invalid rational time bounds", s.id));
            }
            let start_tick = Tick::from_rational(s.start_num, 1, s.start_den);
            let end_tick = Tick::from_rational(s.end_num, 1, s.end_den);
            let exact_start_s = s.start_num as f64 / s.start_den as f64;
            let exact_end_s = s.end_num as f64 / s.end_den as f64;
            let vtt_start_s = start_tick.as_millis() as f64 / 1000.0;
            let vtt_end_s = end_tick.as_millis() as f64 / 1000.0;
            let err_s = (exact_start_s - vtt_start_s)
                .abs()
                .max((exact_end_s - vtt_end_s).abs());
            if err_s > 0.001 + 1e-12 {
                return Err(format!(
                    "Cue {} WebVTT quantization error {err_s:.6e} s exceeds 1 ms bound",
                    s.id
                ));
            }
            max_quant_error_s = max_quant_error_s.max(err_s);
            vtt_cues.push(CaptionCue {
                id: s.id.clone(),
                start: start_tick,
                end: end_tick,
                text: s.text.clone(),
                settings: String::new(),
            });
            let cue_iri = format!("urn:qualia:cue:{}", s.id);
            graph.fact(&cue_iri, &format!("{QUALIA_SPEC}targetsOccurrence"), &s.semantic_iri)?;
        }
        let doc = CaptionDocument { cues: vtt_cues };
        let vtt_text = write_vtt(&doc);
        let parsed_back = parse_vtt(&vtt_text).map_err(|e| format!("WebVTT round-trip parse: {e}"))?;
        if parsed_back.cues.len() != specs.len() {
            return Err("WebVTT round-trip cue count mismatch".into());
        }

        let seek_s = args.get("seek_time_s").map(num).transpose()?.unwrap_or(1.25);
        let seek_tick = Tick::from_seconds(seek_s);
        let resolved_occurrence = specs
            .iter()
            .zip(&doc.cues)
            .find(|(_, cue)| seek_tick >= cue.start && seek_tick < cue.end)
            .map(|(s, _)| {
                json!({
                    "cue_id": s.id,
                    "entry_key": s.entry_key,
                    "instance_slot": s.instance_slot,
                    "semantic_iri": s.semantic_iri,
                    "semantic_id": q_hash(&s.semantic_iri),
                    "surface_region": s.surface_region,
                })
            });

        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "cue_count": specs.len(),
            "max_webvtt_quantization_error_s": max_quant_error_s,
            "seek_time_s": seek_s,
            "seek_resolved_occurrence": resolved_occurrence,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("webvtt".into(), self.admit_encoded("vtt", vtt_text.into_bytes())?),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("max_quantization_error_s".into(), Value::F64(max_quant_error_s)),
        ])))
    }

    /// #248 `hypermedia.discourse.bind_evidence_fragments`
    pub(crate) fn bind_evidence_fragments(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "document_text",
                "expected_document_sha256",
                "exact_quote",
                "prefix",
                "suffix",
                "target_entry_key",
                "target_instance_slot",
                "target_semantic_iri",
                "target_surface_region",
            ],
        )?;
        let doc_text = match args.get("document_text") {
            Some(v) => text(v)?,
            None => "Section 1: The incised anterior myocardial wall exhibits 12 mm thickness adjacent to the left ventricular lumen.",
        };
        let actual_sha = format!("{:x}", Sha256::digest(doc_text.as_bytes()));
        if let Some(exp) = args.get("expected_document_sha256") {
            let exp_str = text(exp)?;
            if exp_str != actual_sha {
                return Err("evidence_fragment_stale_document_digest".into());
            }
        }
        let quote = match args.get("exact_quote") {
            Some(v) => text(v)?,
            None => "anterior myocardial wall exhibits 12 mm thickness",
        };
        if quote.is_empty() {
            return Err("exact_quote must be non-empty".into());
        }
        let prefix = args.get("prefix").map(text).transpose()?.unwrap_or("");
        let suffix = args.get("suffix").map(text).transpose()?.unwrap_or("");
        self.charge(doc_text.len() * 32 + 16_384, 128 * 1024)?;

        // Find all occurrences of exact_quote filtered by prefix/suffix.
        let mut matches = Vec::new();
        let mut search_from = 0usize;
        while let Some(pos) = doc_text[search_from..].find(quote) {
            let start = search_from + pos;
            let end = start + quote.len();
            let prefix_ok = prefix.is_empty() || doc_text[..start].ends_with(prefix);
            let suffix_ok = suffix.is_empty() || doc_text[end..].starts_with(suffix);
            if prefix_ok && suffix_ok {
                matches.push((start, end));
            }
            search_from = start + 1;
        }
        if matches.is_empty() {
            return Err("evidence_fragment_quote_not_found".into());
        }
        if matches.len() > 1 {
            return Err("evidence_fragment_ambiguous_quote_match".into());
        }
        let (char_start, char_end) = matches[0];
        let target_key = match args.get("target_entry_key") {
            Some(v) => text(v)?,
            None => "heart.10d",
        };
        let target_slot = match args.get("target_instance_slot") {
            Some(v) => integer(v, "target_instance_slot")? as u32,
            None => 0,
        };
        let target_iri = match args.get("target_semantic_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:cut-myocardium:v1",
        };
        let target_region = match args.get("target_surface_region") {
            Some(v) => integer(v, "target_surface_region")? as u8,
            None => 1,
        };
        let annotation_iri = format!("urn:qualia:oa:annotation:{actual_sha}:{char_start}:{char_end}");
        let mut graph = ReceiptGraph::new("urn:qualia:discourse:evidence-fragments:v1");
        graph.fact(&annotation_iri, RDF_TYPE, &format!("{OA_NS}Annotation"))?;
        graph.fact(
            &annotation_iri,
            &format!("{OA_NS}hasBody"),
            &format!("urn:qualia:doc:sha256:{actual_sha}#char={char_start},{char_end}"),
        )?;
        graph.fact(&annotation_iri, &format!("{OA_NS}hasTarget"), target_iri)?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let annotation_json = serde_json::to_vec(&json!({
            "@context": "http://www.w3.org/ns/anno.jsonld",
            "id": annotation_iri,
            "type": "Annotation",
            "body": {
                "type": "SpecificResource",
                "source": format!("urn:sha256:{actual_sha}"),
                "selector": {
                    "type": "TextQuoteSelector",
                    "exact": quote,
                    "prefix": prefix,
                    "suffix": suffix,
                    "start": char_start,
                    "end": char_end,
                }
            },
            "target": {
                "entry_key": target_key,
                "instance_slot": target_slot,
                "semantic_iri": target_iri,
                "semantic_id": q_hash(target_iri),
                "surface_region": target_region,
            }
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("annotation".into(), self.admit_encoded("json", annotation_json)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("document_sha256".into(), Value::String(actual_sha)),
        ])))
    }
}
