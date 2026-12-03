//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


mod accessibility_focus_and_affordances;
mod chronicle_cues_and_evidence;
mod hmc_working_set_and_anchors;
mod section_metrology_and_lod;
mod viewpoints_and_clip_retargeting;

use std::sync::Arc;
use chronicle_tabular_engine::{CellRef, Value as CellValue, Workbook};
use crate::{AssetHost, TypedArtifact, Value};

pub(super) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
pub(super) const OA_NS: &str = "http://www.w3.org/ns/oa#";
pub(super) const QUALIA_SPEC: &str = "https://qualiadb.org/ontology/specialist#";

pub(super) fn tabular_handle(
    host: &mut AssetHost<'_>,
    name: &str,
    columns: Vec<(&str, Vec<f64>)>,
) -> Result<Value, String> {
    let mut workbook = Workbook::new();
    let sheet_idx = if workbook.sheets.is_empty() {
        workbook.add_sheet(name)
    } else {
        if let Some(sheet) = workbook.sheet_mut(0) {
            sheet.name = name.to_owned();
        }
        0
    };
    if let Some(sheet) = workbook.sheet_mut(sheet_idx) {
        for (col_idx, (col_name, values)) in columns.into_iter().enumerate() {
            sheet.set_value(CellRef::new(0, col_idx as u32), CellValue::text(col_name));
            for (row_idx, v) in values.into_iter().enumerate() {
                sheet.set_value(
                    CellRef::new((row_idx + 1) as u32, col_idx as u32),
                    CellValue::Number(v),
                );
            }
        }
    }
    host.admit_artifact(TypedArtifact::TabularCube(Arc::new(workbook)))
}

#[cfg(test)]
mod tests {
    use crate::{Args, AssetHost, AssetWorkspace, ToolLimits, Value};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn wp40_specialist_morphisms_241_to_250_and_239_pass_acceptance_gates() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // #239 fixed classroom delay recovery
        let r239 = host
            .invoke(
                "hypermedia.electromagnetics.reconstruct_sar_isar_tomography",
                &Value::Record(Args::from([(
                    "mode".into(),
                    Value::String("recover_synthetic_classroom_delay_profile".into()),
                )])),
            )
            .expect("#239 classroom delay recovery");
        assert!(matches!(r239, Value::Record(_)));

        // #241 section metrology annulus hole preservation across two grid resolutions
        let r241 = host
            .invoke(
                "hypermedia.manifold.measure_semantic_sections",
                &Value::Record(Args::new()),
            )
            .expect("#241 measure_semantic_sections");
        assert!(matches!(r241, Value::Record(_)));

        // #242 scene focus graph (Tab/Shift+Tab trap-free + cutaway occurrence equivalence)
        let r242 = host
            .invoke(
                "qualia.accessibility.compile_scene_focus_graph",
                &Value::Record(Args::new()),
            )
            .expect("#242 compile_scene_focus_graph");
        if let Value::Record(rec) = r242 {
            assert_eq!(rec.get("focus_trap_free"), Some(&Value::Bool(true)));
        } else {
            panic!("expected record from #242");
        }

        // #243 HMC working-set planner (zero unrelated payload reads)
        let r243 = host
            .invoke(
                "qualia.container.plan_hmc_semantic_working_set",
                &Value::Record(Args::new()),
            )
            .expect("#243 plan_hmc_semantic_working_set");
        if let Value::Record(rec) = r243 {
            assert_eq!(rec.get("unrelated_payload_bytes_read"), Some(&Value::U64(0)));
        } else {
            panic!("expected record from #243");
        }

        // #244 review-anchor rebase (unique rename preserved, duplicates stay Ambiguous)
        let r244 = host
            .invoke(
                "qualia.provenance.rebase_hmc_review_anchors",
                &Value::Record(Args::new()),
            )
            .expect("#244 rebase_hmc_review_anchors");
        assert!(matches!(r244, Value::Record(_)));

        // #245 affordance equivalence (catches pointer-only action when keyboard misses one)
        let r245_ok = host
            .invoke(
                "qualia.accessibility.audit_affordance_equivalence",
                &Value::Record(Args::new()),
            )
            .expect("#245 equivalent default");
        if let Value::Record(rec) = r245_ok {
            assert_eq!(rec.get("equivalent"), Some(&Value::Bool(true)));
        }
        let r245_diff = host
            .invoke(
                "qualia.accessibility.audit_affordance_equivalence",
                &Value::Record(Args::from([
                    (
                        "required_actions".into(),
                        Value::List(vec![
                            Value::String("urn:qualia:eont:a".into()),
                            Value::String("urn:qualia:eont:b".into()),
                        ]),
                    ),
                    (
                        "pointer_actions".into(),
                        Value::List(vec![
                            Value::String("urn:qualia:eont:a".into()),
                            Value::String("urn:qualia:eont:b".into()),
                        ]),
                    ),
                    (
                        "keyboard_actions".into(),
                        Value::List(vec![Value::String("urn:qualia:eont:a".into())]),
                    ),
                ])),
            )
            .expect("#245 non-equivalent counterexample");
        if let Value::Record(rec) = r245_diff {
            assert_eq!(rec.get("equivalent"), Some(&Value::Bool(false)));
        }

        // #246 semantic LOD transition (passes valid, rejects swapped wall/lumen even at 0m drift)
        host.invoke(
            "hypermedia.manifold.verify_semantic_lod_transition",
            &Value::Record(Args::new()),
        )
        .expect("#246 valid LOD transition");
        let swapped = host.invoke(
            "hypermedia.manifold.verify_semantic_lod_transition",
            &Value::Record(Args::from([
                ("lod0_wall_iri".into(), Value::String("urn:qualia:wall".into())),
                ("lod0_lumen_iri".into(), Value::String("urn:qualia:lumen".into())),
                ("lod1_wall_iri".into(), Value::String("urn:qualia:lumen".into())),
                ("lod1_lumen_iri".into(), Value::String("urn:qualia:wall".into())),
                ("lod0_radii_m".into(), Value::List(vec![Value::F64(0.08), Value::F64(0.035)])),
                ("lod1_radii_m".into(), Value::List(vec![Value::F64(0.08), Value::F64(0.035)])),
            ])),
        );
        assert!(swapped.is_err(), "#246 must reject swapped wall/lumen labels");

        // #247 timed semantic cues (<= 1ms WebVTT quantization error)
        let r247 = host
            .invoke(
                "hypermedia.chronicle.bind_timed_semantic_cues",
                &Value::Record(Args::new()),
            )
            .expect("#247 bind_timed_semantic_cues");
        if let Value::Record(rec) = r247 {
            let Some(Value::F64(err)) = rec.get("max_quantization_error_s") else {
                panic!("missing max_quantization_error_s");
            };
            assert!(*err <= 0.001);
        }

        // #248 evidence fragments (passes unique quote, rejects stale digest)
        host.invoke(
            "hypermedia.discourse.bind_evidence_fragments",
            &Value::Record(Args::new()),
        )
        .expect("#248 bind_evidence_fragments");
        let stale = host.invoke(
            "hypermedia.discourse.bind_evidence_fragments",
            &Value::Record(Args::from([(
                "expected_document_sha256".into(),
                Value::String("0000000000000000000000000000000000000000000000000000000000000000".into()),
            )])),
        );
        assert!(stale.is_err(), "#248 must reject stale document SHA-256");

        // #249 semantic viewpoints (two instances counted separately, occluder drops inst 0 to 0)
        let r249_clear = host
            .invoke(
                "hypermedia.radiance.plan_semantic_viewpoints",
                &Value::Record(Args::from([("include_occluder".into(), Value::Bool(false))])),
            )
            .expect("#249 unoccluded");
        if let Value::Record(rec) = r249_clear {
            let Some(Value::U64(p0)) = rec.get("instance_0_visible_pixels") else { panic!() };
            let Some(Value::U64(p1)) = rec.get("instance_1_visible_pixels") else { panic!() };
            assert!(*p0 > 0 && *p0 == *p1);
        }
        let r249_occ = host
            .invoke(
                "hypermedia.radiance.plan_semantic_viewpoints",
                &Value::Record(Args::from([("include_occluder".into(), Value::Bool(true))])),
            )
            .expect("#249 occluded");
        if let Value::Record(rec) = r249_occ {
            assert_eq!(rec.get("instance_0_visible_pixels"), Some(&Value::U64(0)));
        }

        // #250 SKL2 clip retargeting (same-rig roundtrip < 1e-6, rejects duplicate joint target)
        let r250 = host
            .invoke(
                "hypermedia.kinetics.retarget_semantic_clip",
                &Value::Record(Args::new()),
            )
            .expect("#250 retarget_semantic_clip");
        if let Value::Record(rec) = r250 {
            let Some(Value::F64(res)) = rec.get("max_roundtrip_residual_m") else { panic!() };
            assert!(*res < 1e-6);
        }
    }
}
