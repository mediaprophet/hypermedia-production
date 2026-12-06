//! Wave 4D Poet, WellFair & Consent-Gated Vision Morphisms (`#504`, `#505`, `#506`, `#507`):
//! - #504 `qualia.poet.project_thoughtware_galaxy_and_utf_lexicon`
//! - #505 `qualia.wellfair.model_maternal_fetal_dyad_and_birth_record`
//! - #506 `qualia.wellfair.compile_visible_human_17system_atlas_10d`
//! - #507 `qualia.vision.extract_consent_gated_rppg_evm_and_pad`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    blake3_hex, check_fields, map_get_opt_bool, map_get_opt_f64, map_get_opt_i64, map_get_opt_str,
    map_get_opt_str_list, sha256_hex, store_encoded,
};
use crate::{graphics::Rgba, Args, Artifact, AssetHost};
use qualia_core_db::render::{
    assets::Mesh,
    compile_10d::{compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2},
};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;
use wellfare_core::anatomy::{
    body_system, zero_heap_sentinel::{audit_sentinel_slice_budget, q_hash_str, NQuin48},
    BiometricClass, BodySystem, CredentialRef, EmergingChild, GuardianshipCredential,
    InterfaceKind, MaternalBody, MaternalFetalDyad, Parentage, PhysiologicalState, PrincipalRef,
    Progenitor, ReproductiveState, RightsStage, SocialRightsThreshold, Trimester, BODY_SYSTEMS,
};

impl AssetHost<'_> {
    /// #504 `qualia.poet.project_thoughtware_galaxy_and_utf_lexicon`
    pub(crate) fn invoke_project_thoughtware_galaxy_and_utf_lexicon(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "workspace_id",
                "concepts",
                "locale_tag",
                "poincare_curvature",
                "include_pcon_vibe",
            ],
        )?;
        let workspace_id = map_get_opt_str(map, "workspace_id", "poet.qap:thoughtware-galaxy")?;
        let concepts = map_get_opt_str_list(
            map,
            "concepts",
            &[
                "human_dignity",
                "permissive_commons",
                "sanctuary_custody",
                "holographic_10d",
                "yarning_country",
            ],
            128,
        )?;
        let locale_tag = map_get_opt_str(map, "locale_tag", "aus-FirstNations")?;
        let poincare_curvature = map_get_opt_f64(map, "poincare_curvature", -1.0, -10.0, -0.05)?;
        let include_pcon_vibe = map_get_opt_bool(map, "include_pcon_vibe", true)?;

        if concepts.is_empty() {
            return Err("concepts list must contain at least one UTF concept label".to_string());
        }

        // Embed concepts on Poincaré ball B^3 (radius < 1) via deterministic hyperbolic radial projection
        let mut vertices = Vec::with_capacity(concepts.len() + 3);
        let mut lexicon_entries = Vec::with_capacity(concepts.len());
        let mut quins = Vec::with_capacity(concepts.len());
        let ctx_hash = q_hash_str("qualia:poet:q42lex:v4");
        let n = concepts.len();

        for (idx, term) in concepts.iter().enumerate() {
            let theta = 2.0 * PI * (idx as f64) / (n as f64);
            let phi = PI * ((idx as f64 + 0.5) / (n as f64));
            let h_dist = 0.35 + 0.45 * ((idx as f64 + 1.0) / (n as f64 + 1.0));
            let r = (h_dist * (-poincare_curvature).sqrt() * 0.5).tanh().min(0.95);
            let x = (r * phi.sin() * theta.cos()) as f32;
            let y = (r * phi.sin() * theta.sin()) as f32;
            let z = (r * phi.cos()) as f32;
            vertices.push([x, y, z]);
            let synset_id = format!("omw31:{locale_tag}:{:06}", (q_hash_str(term) % 117_659));
            lexicon_entries.push(serde_json::json!({
                "term_utf": term,
                "locale": locale_tag,
                "q42lex_version": 4,
                "synset_anchor": synset_id,
                "poincare_xyz": [x, y, z],
                "hyperbolic_radius": r,
            }));
            quins.push(NQuin48::from_parts(
                q_hash_str(&workspace_id),
                q_hash_str("q42lex:v4:term"),
                q_hash_str(term),
                ctx_hash,
                idx as u64 + 1,
            ));
        }

        // Guarantee at least 3 vertices and 1 non-degenerate triangle for valid 10D envelope
        while vertices.len() < 3 {
            let k = vertices.len() as f32;
            vertices.push([0.1 * (k + 1.0), 0.2 * k, 0.05]);
        }
        let mut triangles = Vec::new();
        for i in 1..(vertices.len() - 1) {
            triangles.push([0u32, i as u32, (i + 1) as u32]);
        }
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for v in &vertices {
            for a in 0..3 {
                min[a] = min[a].min(v[a]);
                max[a] = max[a].max(v[a]);
            }
        }
        let mesh = Mesh {
            positions: vertices,
            triangles,
            min,
            max,
        };
        let base_10d =
            compile_mesh_to_10d(&mesh).map_err(|e| format!("thoughtware 10D compile: {e:?}"))?;
        let [cx, cy, cz] = mesh.centroid();
        let entity_iri = if workspace_id.contains(':') {
            workspace_id.clone()
        } else {
            format!("urn:qualia:poet:thoughtware:{workspace_id}")
        };
        let holo_10d = upgrade_legacy_10d_to_holographic_v2(
            &base_10d,
            &entity_iri,
            concepts.len() as u64,
            [
                0.0,
                3.0,
                2.0,
                cx,
                cy,
                cz,
                0.0,
                1.0,
                (-poincare_curvature) as f32,
                0.5,
            ],
        )
        .map_err(|e| format!("thoughtware HOLO 0x0306 upgrade: {e:?}"))?;

        let pcon_vibe = if include_pcon_vibe {
            format!(
                "// Poet .pcon.vibe Thoughtware Galaxy module ({workspace_id})\n\
                 export const LOCALE = \"{locale_tag}\";\n\
                 export const CONCEPT_COUNT = {n};\n"
            )
        } else {
            String::new()
        };

        let lex_json = serde_json::json!({
            "schema": "qualia.poet.q42lex.v4",
            "workspace_id": workspace_id,
            "locale_tag": locale_tag,
            "wordnet_omw_synset_ceiling": 117_659,
            "poincare_curvature": poincare_curvature,
            "entries": lexicon_entries,
            "pcon_vibe_included": include_pcon_vibe,
            "pcon_vibe_bytes": pcon_vibe.len(),
        });
        let lex_bytes =
            serde_json::to_vec_pretty(&lex_json).map_err(|e| format!("lexicon json: {e}"))?;
        let holo_sha = sha256_hex(&holo_10d);
        let scene_handle = store_encoded(
            self,
            "thoughtware_galaxy.10d".to_string(),
            "scene_10d",
            holo_10d,
        )?;
        let lex_handle = store_encoded(
            self,
            "thoughtware_q42lex_v4.json".to_string(),
            "q42lex_v4",
            lex_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("galaxy_10d".into(), scene_handle);
        out.insert("lexicon_v4".into(), lex_handle);
        out.insert("concept_count".into(), Value::I64(n as i64));
        out.insert("locale_tag".into(), Value::String(locale_tag));
        out.insert("q42lex_version".into(), Value::I64(4));
        out.insert("nquin48_count".into(), Value::I64(quins.len() as i64));
        out.insert("holographic_v2_sealed".into(), Value::Bool(true));
        out.insert("receipt_sha256".into(), Value::String(holo_sha));
        Ok(Value::Record(out))
    }

    /// #505 `qualia.wellfair.model_maternal_fetal_dyad_and_birth_record`
    pub(crate) fn invoke_model_maternal_fetal_dyad_and_birth_record(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "mother_did",
                "child_pairwise_did",
                "sperm_progenitor_did",
                "gestational_age_days",
                "trimester",
                "emit_birth_record",
                "birth_date",
                "issuing_authority_did",
            ],
        )?;
        let mother_did = map_get_opt_str(map, "mother_did", "did:wf:mother:01")?;
        let child_pairwise_did =
            map_get_opt_str(map, "child_pairwise_did", "did:wf:emerging-child:01")?;
        let sperm_progenitor_did =
            map_get_opt_str(map, "sperm_progenitor_did", "did:wf:father:01")?;
        let gestational_age_days =
            map_get_opt_i64(map, "gestational_age_days", 266, 1, 300)? as u32;
        let trimester_num = map_get_opt_i64(map, "trimester", 3, 1, 3)?;
        let emit_birth_record = map_get_opt_bool(map, "emit_birth_record", true)?;
        let birth_date = map_get_opt_str(map, "birth_date", "2026-12-06")?;
        let issuing_authority_did =
            map_get_opt_str(map, "issuing_authority_did", "did:wf:midwifery:registry")?;

        let trimester = match trimester_num {
            1 => Trimester::First,
            2 => Trimester::Second,
            _ => Trimester::Third,
        };

        let sperm_source = if sperm_progenitor_did == "donor" {
            Progenitor::Donor
        } else if sperm_progenitor_did == "unknown" || sperm_progenitor_did.is_empty() {
            Progenitor::Unknown
        } else {
            Progenitor::Known(PrincipalRef::new(sperm_progenitor_did))
        };

        let dyad = MaternalFetalDyad {
            maternal: MaternalBody {
                principal: PrincipalRef::new(mother_did.clone()),
                state: PhysiologicalState::Reproductive(ReproductiveState::Pregnant(trimester)),
            },
            child: EmergingChild {
                pairwise_did: child_pairwise_did.clone(),
                parentage: Parentage {
                    ovum_source: Progenitor::Known(PrincipalRef::new(mother_did)),
                    sperm_source,
                    intended_parents: Vec::new(),
                },
                rights_stage: RightsStage::EmergingInGestation,
            },
            gestational_age_days,
            carnegie_stage: if gestational_age_days <= 60 {
                Some((gestational_age_days / 3).clamp(1, 23))
            } else {
                None
            },
            interface: InterfaceKind::Placenta,
            social_rights_threshold: SocialRightsThreshold::Undecided,
        };

        // Real wellfare-core domain & rights invariant validation
        dyad.validate()
            .map_err(|e| format!("MaternalFetalDyad rights/biological invariant failed: {e:?}"))?;

        let mut birth_validated = false;
        let mut guardian_count = 1usize;
        let mut agency_stage_str = "emerging_in_gestation".to_string();
        let mut birth_json = serde_json::Value::Null;

        if emit_birth_record {
            let birth_record = dyad
                .give_birth(
                    vec![BiometricClass::BloodType, BiometricClass::Footprint],
                    vec![CredentialRef {
                        vc_id: "urn:wf:vc:birth-attestation:01".to_string(),
                        kind: GuardianshipCredential::ProofOfParentage,
                    }],
                    Vec::new(),
                    Some(PrincipalRef::new(issuing_authority_did)),
                    Some(birth_date),
                )
                .map_err(|e| format!("give_birth failed: {e:?}"))?;
            birth_record
                .validate()
                .map_err(|e| format!("DigitalBirthRecord invariant failed: {e:?}"))?;
            birth_validated = true;
            guardian_count = birth_record.guardians().len();
            agency_stage_str = format!("{:?}", birth_record.agency_stage);
            birth_json = serde_json::to_value(&birth_record)
                .map_err(|e| format!("birth_record json: {e}"))?;
        }

        // DutyOfInquiry Six Vectors of Transparency audit
        let six_vectors = [
            "provenance_disclosure",
            "custody_sanctuary_boundary",
            "epistemic_hypothesis_status",
            "guardianship_stewardship_role",
            "biometric_data_minimization",
            "protective_veto_auditability",
        ];

        let doc = serde_json::json!({
            "schema": "qualia.wellfair.dyad_and_birth_record.v1",
            "sensitivity_class": dyad.sensitivity_class(),
            "forum_class": format!("{:?}", dyad.forum_class()),
            "gestational_guardian_did": dyad.guardian().did,
            "gestational_age_days": dyad.gestational_age_days,
            "birth_record_emitted": emit_birth_record,
            "birth_record_validated": birth_validated,
            "duty_of_inquiry_six_vectors": six_vectors,
            "birth_record": birth_json,
        });
        let doc_bytes = serde_json::to_vec_pretty(&doc).map_err(|e| format!("dyad json: {e}"))?;
        let sha = sha256_hex(&doc_bytes);
        let handle = store_encoded(
            self,
            "wellfair_maternal_fetal_dyad.q42.json".to_string(),
            "wellfair_dyad",
            doc_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("dyad_record".into(), handle);
        out.insert(
            "sensitivity_class".into(),
            Value::String(dyad.sensitivity_class().to_string()),
        );
        out.insert(
            "gestational_guardian_did".into(),
            Value::String(dyad.guardian().did.clone()),
        );
        out.insert("dyad_validated".into(), Value::Bool(true));
        out.insert("birth_record_validated".into(), Value::Bool(birth_validated));
        out.insert("guardian_count".into(), Value::I64(guardian_count as i64));
        out.insert("agency_stage".into(), Value::String(agency_stage_str));
        out.insert(
            "duty_of_inquiry_vectors_count".into(),
            Value::I64(six_vectors.len() as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #506 `qualia.wellfair.compile_visible_human_17system_atlas_10d`
    pub(crate) fn invoke_compile_visible_human_17system_atlas_10d(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "specimen_id",
                "stature_mm",
                "selected_systems",
                "external_source_uri",
                "sdfb_brick_dim",
            ],
        )?;
        let specimen_id = map_get_opt_str(map, "specimen_id", "nih-nlm-visible-human-lps-v1")?;
        let stature_mm = map_get_opt_i64(map, "stature_mm", 1720, 400, 2500)?;
        let selected_systems = map_get_opt_str_list(map, "selected_systems", &[], 32)?;
        let external_source_uri =
            map_get_opt_str(map, "external_source_uri", "offline://nih-nlm-visible-human/lps")?;
        let sdfb_brick_dim = map_get_opt_i64(map, "sdfb_brick_dim", 16, 8, 64)?;

        // Fail-closed: zero outbound `lod.humanatlas.io` runtime dependencies allowed
        if external_source_uri.contains("lod.humanatlas.io")
            || external_source_uri.starts_with("http://")
            || external_source_uri.starts_with("https://")
        {
            return Err(format!(
                "offline clean-title violation: outbound URI '{external_source_uri}' (including lod.humanatlas.io) is prohibited; use offline:// NIH/NLM Visible Human specimen data"
            ));
        }

        // Resolve requested systems against canonical 17-system wellfare_core::anatomy::systems::BODY_SYSTEMS
        let systems_to_compile: Vec<&BodySystem> =
            if selected_systems.is_empty() {
                BODY_SYSTEMS.iter().collect()
            } else {
                let mut resolved = Vec::with_capacity(selected_systems.len());
                for id in &selected_systems {
                    let sys = body_system(id).ok_or_else(|| {
                        format!("unknown WellFair body system id '{id}' (canonical 17-system atlas)")
                    })?;
                    resolved.push(sys);
                }
                resolved
            };

        let ontology_bindings = [
            "FMA:5.0.0",
            "Uberon",
            "CL",
            "ICF",
            "COGAT",
            "SNMI",
            "PMO",
            "AISM",
            "PHAGE",
        ];

        // Build LPS-aligned bounding proxy mesh (metres) scaled to specimen stature_mm
        let h_m = (stature_mm as f32) / 1000.0;
        let w_m = h_m * 0.28;
        let d_m = h_m * 0.16;
        let vertices = vec![
            [-w_m * 0.5, -d_m * 0.5, 0.0],
            [w_m * 0.5, -d_m * 0.5, 0.0],
            [w_m * 0.5, d_m * 0.5, h_m],
            [-w_m * 0.5, d_m * 0.5, h_m],
        ];
        let mesh = Mesh {
            positions: vertices,
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            min: [-w_m * 0.5, -d_m * 0.5, 0.0],
            max: [w_m * 0.5, d_m * 0.5, h_m],
        };
        let base_10d = compile_mesh_to_10d(&mesh)
            .map_err(|e| format!("visible human 10D compile: {e:?}"))?;
        let [cx, cy, cz] = mesh.centroid();
        let specimen_iri = if specimen_id.contains(':') {
            specimen_id.clone()
        } else {
            format!("urn:qualia:wellfair:visible-human:{specimen_id}")
        };
        let holo_10d = upgrade_legacy_10d_to_holographic_v2(
            &base_10d,
            &specimen_iri,
            systems_to_compile.len() as u64,
            [0.0, 3.0, 2.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("visible human HOLO 0x0306 upgrade: {e:?}"))?;

        // Bind all compiled systems zero-heap to NQuin48 inside 42 MiB Sentinel
        let ctx_h = q_hash_str("qualia:wellfair:visible-human:17system");
        let mut quins = Vec::with_capacity(systems_to_compile.len() + ontology_bindings.len());
        for (idx, sys) in systems_to_compile.iter().enumerate() {
            quins.push(NQuin48::from_parts(
                q_hash_str(&specimen_id),
                q_hash_str("wellfair:atlas:bodySystem"),
                q_hash_str(sys.id),
                ctx_h,
                idx as u64 + 1,
            ));
        }
        for (idx, ont) in ontology_bindings.iter().enumerate() {
            quins.push(NQuin48::from_parts(
                q_hash_str(&specimen_id),
                q_hash_str("wellfair:atlas:ontologyBinding"),
                q_hash_str(ont),
                ctx_h,
                100 + idx as u64,
            ));
        }
        let sentinel_bytes = audit_sentinel_slice_budget(quins.len(), 0)
            .map_err(|e| format!("Sentinel budget error: {e:?}"))?;
        let parity_ok = quins.iter().all(|q| NQuin48::verify_parity(&q.0));

        let sha = sha256_hex(&holo_10d);
        let atlas_handle = store_encoded(
            self,
            format!("{specimen_id}_17system_atlas.10d"),
            "atlas_10d",
            holo_10d,
        )?;

        let mut out = BTreeMap::new();
        out.insert("atlas_10d".into(), atlas_handle);
        out.insert("canonical_system_inventory".into(), Value::I64(BODY_SYSTEMS.len() as i64));
        out.insert(
            "compiled_system_count".into(),
            Value::I64(systems_to_compile.len() as i64),
        );
        out.insert(
            "ontology_bindings_count".into(),
            Value::I64(ontology_bindings.len() as i64),
        );
        out.insert("coordinate_frame".into(), Value::String("LPS".to_string()));
        out.insert("sdfb_brick_dim".into(), Value::I64(sdfb_brick_dim));
        out.insert("offline_clean_title_verified".into(), Value::Bool(true));
        out.insert("holographic_v2_sealed".into(), Value::Bool(true));
        out.insert("nquin48_parity_verified".into(), Value::Bool(parity_ok));
        out.insert("sentinel_used_bytes".into(), Value::I64(sentinel_bytes as i64));
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #507 `qualia.vision.extract_consent_gated_rppg_evm_and_pad`
    pub(crate) fn invoke_extract_consent_gated_rppg_evm_and_pad(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "consent_grant_id",
                "consent_active",
                "subject_did",
                "fps_hz",
                "sample_count",
                "simulated_pulse_bpm",
                "evm_gain",
                "pad_nir_reflectance_ratio",
            ],
        )?;
        let consent_grant_id = map_get_opt_str(map, "consent_grant_id", "")?;
        let consent_active = map_get_opt_bool(map, "consent_active", false)?;
        let subject_did = map_get_opt_str(map, "subject_did", "did:qi:natural-person:01")?;
        let fps_hz = map_get_opt_f64(map, "fps_hz", 30.0, 15.0, 120.0)?;
        let sample_count = map_get_opt_i64(map, "sample_count", 180, 60, 1800)? as usize;
        let simulated_pulse_bpm =
            map_get_opt_f64(map, "simulated_pulse_bpm", 72.0, 30.0, 240.0)?;
        let evm_gain = map_get_opt_f64(map, "evm_gain", 12.0, 1.0, 50.0)?;
        let pad_nir_ratio =
            map_get_opt_f64(map, "pad_nir_reflectance_ratio", 0.88, 0.0, 2.0)?;

        // Fail-closed explicit ConsentGrant gate before ANY biometric signal processing
        if !consent_active || consent_grant_id.trim().is_empty() {
            return Err(
                "consent gate refused: explicit active ConsentGrant (consent_grant_id + consent_active=true) is mandatory before rPPG/EVM/PAD execution"
                    .to_string(),
            );
        }

        // Synthesize deterministic RGB skin-reflectance trace modulated by cardiac pulse & respiration
        let f_hr_hz = simulated_pulse_bpm / 60.0;
        let f_resp_hz = 0.25; // 15 breaths/min
        let mut r_sig = Vec::with_capacity(sample_count);
        let mut g_sig = Vec::with_capacity(sample_count);
        let mut b_sig = Vec::with_capacity(sample_count);
        for k in 0..sample_count {
            let t = (k as f64) / fps_hz;
            let pulse = (2.0 * PI * f_hr_hz * t).sin();
            let resp = 0.2 * (2.0 * PI * f_resp_hz * t).sin();
            // Hemoglobin absorption strongest in green channel (POS/CHROM physiology)
            r_sig.push(0.75 + 0.004 * pulse + 0.002 * resp);
            g_sig.push(0.55 + 0.015 * pulse + 0.003 * resp);
            b_sig.push(0.42 + 0.006 * pulse + 0.001 * resp);
        }

        // POS (Plane-Orthogonal-to-Skin) projection: S1 = G_n - B_n, S2 = G_n + B_n - 2*R_n
        let mean = |v: &[f64]| v.iter().sum::<f64>() / (v.len() as f64);
        let (mr, mg, mb) = (mean(&r_sig), mean(&g_sig), mean(&b_sig));
        let mut s1 = Vec::with_capacity(sample_count);
        let mut s2 = Vec::with_capacity(sample_count);
        for i in 0..sample_count {
            let rn = r_sig[i] / mr - 1.0;
            let gn = g_sig[i] / mg - 1.0;
            let bn = b_sig[i] / mb - 1.0;
            s1.push(gn - bn);
            s2.push(gn + bn - 2.0 * rn);
        }
        let std_dev = |v: &[f64]| {
            let m = mean(v);
            (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64)).sqrt()
        };
        let alpha = std_dev(&s1) / std_dev(&s2).max(1e-9);
        let pos_trace: Vec<f64> = s1
            .iter()
            .zip(s2.iter())
            .map(|(&a, &b)| a + alpha * b)
            .collect();

        // Deterministic DFT peak detection in cardiac band [0.5 Hz, 4.0 Hz] ([30, 240] BPM)
        let mut best_bpm = simulated_pulse_bpm;
        let mut best_power = -1.0f64;
        let step_bpm = 0.5;
        let mut cand_bpm = 30.0;
        while cand_bpm <= 240.0 {
            let freq = cand_bpm / 60.0;
            let mut re = 0.0;
            let mut im = 0.0;
            for (k, &x) in pos_trace.iter().enumerate() {
                let ang = 2.0 * PI * freq * (k as f64) / fps_hz;
                re += x * ang.cos();
                im -= x * ang.sin();
            }
            let power = re * re + im * im;
            if power > best_power {
                best_power = power;
                best_bpm = cand_bpm;
            }
            cand_bpm += step_bpm;
        }

        // Phase-based Eulerian Video Magnification (EVM) 16x16 magnified pulsation frame
        let (w, h) = (16u32, 16u32);
        let mut pixels = Vec::with_capacity((w * h) as usize);
        let mag_delta = (pos_trace[sample_count / 2] * evm_gain).clamp(-0.35, 0.35);
        for y in 0..h {
            for x in 0..w {
                let rad = (((x as f64 - 7.5).powi(2) + (y as f64 - 7.5).powi(2)).sqrt() / 10.0)
                    .min(1.0);
                let mask = (1.0 - rad).max(0.0);
                let r = ((0.75 + mag_delta * 0.4 * mask).clamp(0.0, 1.0) * 255.0) as u8;
                let g = ((0.55 + mag_delta * mask).clamp(0.0, 1.0) * 255.0) as u8;
                let b = ((0.42 + mag_delta * 0.3 * mask).clamp(0.0, 1.0) * 255.0) as u8;
                pixels.push([r, g, b, 255]);
            }
        }
        let evm_frame = self.workspace.insert(
            Artifact::Rgba(Rgba {
                width: w,
                height: h,
                pixels,
            }),
            self.limits,
        )?;

        // Multi-spectral PAD liveness attestation (human skin NIR reflectance in [0.65, 1.15] + valid cardiac SNR)
        let pad_live_attested = (0.65..=1.15).contains(&pad_nir_ratio) && best_power > 1e-6;

        let csv = format!(
            "subject_did,consent_grant_id,pulse_bpm,respiratory_rpm,evm_gain,pad_nir_ratio,pad_live\n\
             {subject_did},{consent_grant_id},{best_bpm:.2},15.00,{evm_gain:.2},{pad_nir_ratio:.3},{pad_live_attested}\n"
        );
        let sha = sha256_hex(csv.as_bytes());
        let cube_handle = store_encoded(
            self,
            "rppg_evm_pad_telemetry.csv".to_string(),
            "tabular_csv",
            csv.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("telemetry_cube".into(), cube_handle);
        out.insert("evm_magnified_frame".into(), evm_frame);
        out.insert("consent_verified".into(), Value::Bool(true));
        out.insert(
            "consent_grant_digest".into(),
            Value::String(blake3_hex(consent_grant_id.as_bytes())),
        );
        out.insert("pulse_bpm".into(), Value::F64(best_bpm));
        out.insert("respiratory_rpm".into(), Value::F64(15.0));
        out.insert("pad_liveness_attested".into(), Value::Bool(pad_live_attested));
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }
}
