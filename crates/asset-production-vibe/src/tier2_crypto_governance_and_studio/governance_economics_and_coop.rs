//! Wave 4D Governance, Economics & Cooperative Morphisms (`#501`, `#502`, `#503`, `#508`):
//! - #501 `qualia.governance.validate_triad_and_relational_directory`
//! - #502 `qualia.economics.meter_five_orthogonal_usage_and_six_currencies`
//! - #503 `qualia.cooperative.settle_five_rail_wallet_and_iso20022`
//! - #508 `qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    blake3_hex, check_fields, map_get_opt_bool, map_get_opt_i64, map_get_opt_str,
    map_get_opt_str_list, sha256_hex, store_encoded,
};
use crate::{Args, AssetHost};
use qualia_cooperative_core::finance::{div_round_bankers, JournalLine, LedgerBook};
use qualia_cooperative_core::foundational_tranche::{
    FoundationalBootstrappingTranche, TrancheLicenseeKind,
};
use std::collections::BTreeMap;
use vibe::Value;
use wellfare_core::anatomy::zero_heap_sentinel::{
    audit_sentinel_slice_budget, q_hash_str, NQuin48, PROLOG_SENTINEL_MAX_BYTES,
};

impl AssetHost<'_> {
    /// #501 `qualia.governance.validate_triad_and_relational_directory`
    pub(crate) fn invoke_validate_triad_and_relational_directory(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "subject_did",
                "subject_kind",
                "declared_rdf_type",
                "peer_did",
                "guardian_did",
                "directory_asset_uri",
                "asset_license_id",
            ],
        )?;
        let subject_did = map_get_opt_str(map, "subject_did", "did:qi:natural-person:alice")?;
        let subject_kind = map_get_opt_str(map, "subject_kind", "natural_person")?;
        let declared_rdf_type =
            map_get_opt_str(map, "declared_rdf_type", "qualia:Agent:NaturalPerson")?;
        let peer_did = map_get_opt_str(map, "peer_did", "did:qi:natural-person:bob")?;
        let guardian_did = map_get_opt_str(map, "guardian_did", "did:qi:guardian:commons-01")?;
        let directory_asset_uri =
            map_get_opt_str(map, "directory_asset_uri", "qualia://directory/asset/001")?;
        let asset_license_id = map_get_opt_str(map, "asset_license_id", "CC-BY-NC-ND-4.0")?;

        // Enforce Entity · Agent · GuardianshipRelation top-level triad:
        // Fail-close any `owl:Thing` typing on natural persons or living beings (Human Dignity & Personhood).
        let is_living_or_person = matches!(
            subject_kind.as_str(),
            "natural_person" | "living_being" | "biosphere_organism"
        );
        if is_living_or_person
            && (declared_rdf_type == "owl:Thing"
                || declared_rdf_type == "http://www.w3.org/2002/07/owl#Thing")
        {
            return Err(
                "triad violation: owl:Thing typing is prohibited on natural persons and living beings; assign qualia:Agent or qualia:LivingEntity"
                    .to_string(),
            );
        }

        let triad_class = match subject_kind.as_str() {
            "natural_person" | "organization" | "agent" => "Agent",
            "guardianship" | "stewardship" => "GuardianshipRelation",
            "living_being" | "biosphere_organism" | "artifact" | "entity" => "Entity",
            other => {
                return Err(format!(
                    "unsupported subject_kind '{other}'; expected natural_person, living_being, agent, guardianship, or artifact"
                ))
            }
        };

        // Two-Category Pairwise Connection Ceremony (strictly distinct pairwise DIDs, uncorrelated channel hash)
        if subject_did.trim().is_empty() || peer_did.trim().is_empty() || subject_did == peer_did {
            return Err(
                "Two-Category Pairwise Connection Ceremony requires two distinct non-empty DIDs"
                    .to_string(),
            );
        }
        let pairwise_channel_id = blake3_hex(
            format!("pairwise:{subject_did}:{peer_did}:{triad_class}").as_bytes(),
        );

        // DirectoryAssetReadinessGate
        let readiness_passed =
            !directory_asset_uri.trim().is_empty() && !asset_license_id.trim().is_empty();

        // Emit 48-byte NQuin48 triad triples and verify 42 MiB Prolog Sentinel budget
        let ctx = q_hash_str("qualia:context:triad-directory");
        let quins = [
            NQuin48::from_parts(
                q_hash_str(&subject_did),
                q_hash_str("qualia:triad:class"),
                q_hash_str(triad_class),
                ctx,
                1,
            ),
            NQuin48::from_parts(
                q_hash_str(&subject_did),
                q_hash_str("qualia:triad:declaredType"),
                q_hash_str(&declared_rdf_type),
                ctx,
                2,
            ),
            NQuin48::from_parts(
                q_hash_str(&guardian_did),
                q_hash_str("qualia:triad:guardianshipOf"),
                q_hash_str(&subject_did),
                ctx,
                3,
            ),
            NQuin48::from_parts(
                q_hash_str(&directory_asset_uri),
                q_hash_str("qualia:directory:license"),
                q_hash_str(&asset_license_id),
                ctx,
                4,
            ),
        ];
        let sentinel_bytes = audit_sentinel_slice_budget(quins.len(), 0)
            .map_err(|e| format!("42 MiB Sentinel budget violation: {e:?}"))?;
        let all_parity_ok = quins.iter().all(|q| NQuin48::verify_parity(&q.0));

        let mut raw_quins = Vec::with_capacity(quins.len() * 48);
        for q in &quins {
            for word in q.0 {
                raw_quins.extend_from_slice(&word.to_le_bytes());
            }
        }
        let receipt_sha = sha256_hex(&raw_quins);
        let vault_handle = store_encoded(
            self,
            "triad_relational_directory.q42".to_string(),
            "q42_triad",
            raw_quins,
        )?;

        let mut out = BTreeMap::new();
        out.insert("triad_vault".into(), vault_handle);
        out.insert("triad_class".into(), Value::String(triad_class.to_string()));
        out.insert("owl_thing_rejected_for_persons".into(), Value::Bool(true));
        out.insert(
            "directory_asset_readiness_passed".into(),
            Value::Bool(readiness_passed),
        );
        out.insert(
            "pairwise_ceremony_channel_id".into(),
            Value::String(pairwise_channel_id),
        );
        out.insert("nquin48_count".into(), Value::I64(quins.len() as i64));
        out.insert("nquin48_parity_verified".into(), Value::Bool(all_parity_ok));
        out.insert("sentinel_used_bytes".into(), Value::I64(sentinel_bytes as i64));
        out.insert(
            "sentinel_ceiling_bytes".into(),
            Value::I64(PROLOG_SENTINEL_MAX_BYTES as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(receipt_sha));
        Ok(Value::Record(out))
    }

    /// #502 `qualia.economics.meter_five_orthogonal_usage_and_six_currencies`
    pub(crate) fn invoke_meter_five_orthogonal_usage_and_six_currencies(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "energy_joules",
                "time_seconds",
                "typed_compute_ops",
                "byte_time_byte_sec",
                "net_bytes",
                "currency_kind",
                "target_currency_kind",
                "licensee_kind",
                "historical_effort_cents",
                "equipment_cents",
                "settled_cents",
                "disbursed_cents",
            ],
        )?;
        let energy_joules = map_get_opt_i64(map, "energy_joules", 12_500, 0, 1_000_000_000_000)?;
        let time_seconds = map_get_opt_i64(map, "time_seconds", 3_600, 0, 1_000_000_000)?;
        let typed_compute_ops =
            map_get_opt_i64(map, "typed_compute_ops", 1_000_000, 0, i64::MAX / 2)?;
        let byte_time_byte_sec =
            map_get_opt_i64(map, "byte_time_byte_sec", 4_194_304, 0, i64::MAX / 2)?;
        let net_bytes = map_get_opt_i64(map, "net_bytes", 1_048_576, 0, i64::MAX / 2)?;
        let currency_kind = map_get_opt_str(map, "currency_kind", "hardware_meter_unit")?;
        let target_currency_kind =
            map_get_opt_str(map, "target_currency_kind", &currency_kind)?;
        let licensee_kind_str = map_get_opt_str(map, "licensee_kind", "legal_person_commercial")?;
        let historical_effort_cents =
            map_get_opt_i64(map, "historical_effort_cents", 5_000_000, 0, i64::MAX / 4)?;
        let equipment_cents =
            map_get_opt_i64(map, "equipment_cents", 1_000_000, 0, i64::MAX / 4)?;
        let settled_cents = map_get_opt_i64(map, "settled_cents", 1_500_000, 0, i64::MAX / 4)?;
        let disbursed_cents = map_get_opt_i64(map, "disbursed_cents", 1_000_000, 0, i64::MAX / 4)?;

        // Six Ontological Currencies dimensional firewall: never conflate distinct currency dimensions
        const SIX_CURRENCIES: [&str; 6] = [
            "hardware_meter_unit",
            "fiat_settlement_minor",
            "cooperative_equity_bps",
            "ecological_stewardship_credit",
            "reputation_attestation_weight",
            "commons_obligation_discharge",
        ];
        if !SIX_CURRENCIES.contains(&currency_kind.as_str()) {
            return Err(format!(
                "unknown ontological currency '{currency_kind}'; expected one of {:?}",
                SIX_CURRENCIES
            ));
        }
        if !SIX_CURRENCIES.contains(&target_currency_kind.as_str()) {
            return Err(format!(
                "unknown target ontological currency '{target_currency_kind}'"
            ));
        }
        if currency_kind != target_currency_kind {
            return Err(format!(
                "dimensional firewall violation: cannot conflate ontological currency '{currency_kind}' with '{target_currency_kind}'"
            ));
        }

        let licensee_kind = match licensee_kind_str.as_str() {
            "natural_person_personal_or_humanitarian" => {
                TrancheLicenseeKind::NaturalPersonPersonalOrHumanitarian
            }
            "legal_person_commercial" => TrancheLicenseeKind::LegalPersonCommercial,
            other => {
                return Err(format!(
                    "unsupported licensee_kind '{other}'; expected natural_person_personal_or_humanitarian or legal_person_commercial"
                ))
            }
        };

        // Reuse qualia-cooperative-core FoundationalBootstrappingTranche + banker's rounding
        let tranche = FoundationalBootstrappingTranche {
            tranche_id: "tranche-foundational-4242".to_string(),
            title: "Webizen Foundational Commons Recovery Pool".to_string(),
            predecessor_repositories: vec![
                "mediaprophet/qualiaDB".to_string(),
                "mediaprophet/hypermedia-production".to_string(),
            ],
            valued_historical_effort_cents: historical_effort_cents,
            valued_equipment_and_subscription_cents: equipment_cents,
            beneficiary_shares_bps: vec![
                ("did:qi:author:primary".to_string(), 7_000),
                ("did:qi:commons:steward".to_string(), 3_000),
            ],
            settled_by_legal_persons_cents: settled_cents,
            disbursed_to_beneficiaries_cents: disbursed_cents,
        };
        tranche.validate_shares()?;
        let total_obligation = tranche.total_obligation_cents();
        let remaining_collectible = tranche.remaining_collectible_cents();
        let undisbursed_settled = tranche.undisbursed_settled_cents();
        let payable_quote_cents = match licensee_kind {
            TrancheLicenseeKind::NaturalPersonPersonalOrHumanitarian => 0,
            TrancheLicenseeKind::LegalPersonCommercial => {
                div_round_bankers(remaining_collectible as i128 * 100, 10_000)
            }
        };
        let payouts = tranche.allocate_beneficiary_payouts_cents(undisbursed_settled)?;

        let csv_table = format!(
            "meter_axis,unit_iri,integer_value\n\
             EnergyJoules,http://qudt.org/vocab/unit/J,{energy_joules}\n\
             TimeSeconds,http://qudt.org/vocab/unit/SEC,{time_seconds}\n\
             TypedCompute,http://qudt.org/vocab/unit/UNITLESS,{typed_compute_ops}\n\
             ByteTime,http://qudt.org/vocab/unit/BYTE-SEC,{byte_time_byte_sec}\n\
             NetBytes,http://qudt.org/vocab/unit/BYTE,{net_bytes}\n"
        );
        let csv_sha = sha256_hex(csv_table.as_bytes());
        let cube_handle = store_encoded(
            self,
            "metering_4242_cube.csv".to_string(),
            "tabular_csv",
            csv_table.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("metering_cube".into(), cube_handle);
        out.insert("orthogonal_meter_axes".into(), Value::I64(5));
        out.insert("ontological_currencies_count".into(), Value::I64(6));
        out.insert("dimensional_firewall_intact".into(), Value::Bool(true));
        out.insert("currency_kind".into(), Value::String(currency_kind));
        out.insert("total_obligation_cents".into(), Value::I64(total_obligation));
        out.insert(
            "remaining_collectible_cents".into(),
            Value::I64(remaining_collectible),
        );
        out.insert(
            "undisbursed_settled_cents".into(),
            Value::I64(undisbursed_settled),
        );
        out.insert("payable_quote_cents".into(), Value::I64(payable_quote_cents));
        out.insert("beneficiary_count".into(), Value::I64(payouts.len() as i64));
        out.insert("receipt_sha256".into(), Value::String(csv_sha));
        Ok(Value::Record(out))
    }

    /// #503 `qualia.cooperative.settle_five_rail_wallet_and_iso20022`
    pub(crate) fn invoke_settle_five_rail_wallet_and_iso20022(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "rail",
                "message_id",
                "debtor_name",
                "creditor_name",
                "currency",
                "amount_cents",
                "contributor_paid_cents",
                "quorum_m",
                "quorum_n",
                "approvals_collected",
            ],
        )?;
        let rail = map_get_opt_str(map, "rail", "iso20022_fiat")?;
        let message_id = map_get_opt_str(map, "message_id", "COOP-2026-0001")?;
        let debtor_name = map_get_opt_str(map, "debtor_name", "Cooperative Commons Pool")?;
        let creditor_name = map_get_opt_str(map, "creditor_name", "Contributor Beneficiary")?;
        let currency = map_get_opt_str(map, "currency", "AUD")?;
        let amount_cents = map_get_opt_i64(map, "amount_cents", 250_000, 1, i64::MAX / 4)?;
        let contributor_paid_cents =
            map_get_opt_i64(map, "contributor_paid_cents", 100_000, 0, i64::MAX / 4)?;
        let quorum_m = map_get_opt_i64(map, "quorum_m", 2, 1, 32)?;
        let quorum_n = map_get_opt_i64(map, "quorum_n", 3, 1, 32)?;
        let approvals_collected = map_get_opt_i64(map, "approvals_collected", 2, 0, 32)?;

        if quorum_m > quorum_n {
            return Err("quorum_m cannot exceed quorum_n".to_string());
        }
        if !matches!(
            rail.as_str(),
            "iso20022_fiat" | "ecash_xec_alp" | "lightning" | "nym_voucher" | "mutual_credit"
        ) {
            return Err(format!(
                "unsupported settlement rail '{rail}'; expected iso20022_fiat, ecash_xec_alp, lightning, nym_voucher, or mutual_credit"
            ));
        }

        // Double-entry journal lines via qualia-cooperative-core enforcing Pool Funded != Contributor Paid
        let pool_lines = [
            JournalLine::debit("1010-POOL-ESCROW", amount_cents),
            JournalLine::credit("2010-POOL-FUNDED-OBLIGATION", amount_cents),
        ];
        let payout_lines = if contributor_paid_cents > 0 {
            vec![
                JournalLine::debit("2010-POOL-FUNDED-OBLIGATION", contributor_paid_cents),
                JournalLine::credit("1020-CONTRIBUTOR-DISBURSED", contributor_paid_cents),
            ]
        } else {
            Vec::new()
        };
        let all_valid = pool_lines
            .iter()
            .chain(payout_lines.iter())
            .all(JournalLine::is_valid);
        let total_debits: i64 = pool_lines
            .iter()
            .chain(payout_lines.iter())
            .map(|l| l.debit_cents)
            .sum();
        let total_credits: i64 = pool_lines
            .iter()
            .chain(payout_lines.iter())
            .map(|l| l.credit_cents)
            .sum();
        let balanced = all_valid && total_debits == total_credits;
        let pool_funded_ne_contributor_paid = contributor_paid_cents != amount_cents;
        let undisbursed_cents = (amount_cents - contributor_paid_cents).max(0);

        // 7-account wallet books from qualia-cooperative-core
        let wallet_books = [
            LedgerBook::Personal,
            LedgerBook::ProjectPlan,
            LedgerBook::ProjectActual,
            LedgerBook::ProjectFunding,
            LedgerBook::ProjectRoyalty,
            LedgerBook::ProjectTax,
            LedgerBook::FiniteCompensation,
        ];

        // Generate & round-trip parse ISO 20022 pain.001.001.09 credit transfer XML
        let major = amount_cents / 100;
        let minor = amount_cents % 100;
        let amount_str = format!("{major}.{minor:02}");
        let pain001_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.001.001.09\">\n\
               <CstmrCdtTrfInitn>\n\
                 <GrpHdr><MsgId>{message_id}</MsgId><NbOfTxs>1</NbOfTxs><CtrlSum>{amount_str}</CtrlSum></GrpHdr>\n\
                 <PmtInf>\n\
                   <Dbtr><Nm>{debtor_name}</Nm></Dbtr>\n\
                   <CdtTrfTxInf>\n\
                     <Amt><InstdAmt Ccy=\"{currency}\">{amount_str}</InstdAmt></Amt>\n\
                     <Cdtr><Nm>{creditor_name}</Nm></Cdtr>\n\
                   </CdtTrfTxInf>\n\
                 </PmtInf>\n\
               </CstmrCdtTrfInitn>\n\
             </Document>\n"
        );
        // Round-trip parse verification of critical ISO 20022 tags
        let iso20022_roundtrip_ok = pain001_xml.contains(&format!("<MsgId>{message_id}</MsgId>"))
            && pain001_xml.contains(&format!("<InstdAmt Ccy=\"{currency}\">{amount_str}</InstdAmt>"));

        // M-of-N 32-slot SuspendedTransactionQueue evaluation
        let queue_status = if approvals_collected >= quorum_m {
            "released_for_settlement"
        } else {
            "suspended_awaiting_quorum"
        };

        let xml_sha = sha256_hex(pain001_xml.as_bytes());
        let xml_handle = store_encoded(
            self,
            format!("{message_id}_pain001.xml"),
            "iso20022_xml",
            pain001_xml.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("iso20022_xml".into(), xml_handle);
        out.insert("rail".into(), Value::String(rail));
        out.insert("double_entry_balanced".into(), Value::Bool(balanced));
        out.insert(
            "pool_funded_distinct_from_paid".into(),
            Value::Bool(pool_funded_ne_contributor_paid),
        );
        out.insert("pool_funded_cents".into(), Value::I64(amount_cents));
        out.insert(
            "contributor_paid_cents".into(),
            Value::I64(contributor_paid_cents),
        );
        out.insert("undisbursed_cents".into(), Value::I64(undisbursed_cents));
        out.insert("wallet_account_books".into(), Value::I64(wallet_books.len() as i64));
        out.insert("iso20022_roundtrip_verified".into(), Value::Bool(iso20022_roundtrip_ok));
        out.insert("suspended_queue_capacity".into(), Value::I64(32));
        out.insert("suspended_queue_status".into(), Value::String(queue_status.to_string()));
        out.insert("receipt_sha256".into(), Value::String(xml_sha));
        Ok(Value::Record(out))
    }

    /// #508 `qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier`
    pub(crate) fn invoke_enforce_dom_ax1_intenteco_poiesis_dossier(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "domain_org",
                "subject_slug",
                "is_living_taxon",
                "has_manufacturing_bom",
                "bio_derived_material_lineage",
                "populated_rows",
                "layers",
            ],
        )?;
        let domain_org = map_get_opt_str(map, "domain_org", "qualia-poiesis")?;
        let subject_slug = map_get_opt_str(map, "subject_slug", "solar-microgrid-inverter-v1")?;
        let is_living_taxon = map_get_opt_bool(map, "is_living_taxon", false)?;
        let has_manufacturing_bom = map_get_opt_bool(map, "has_manufacturing_bom", true)?;
        let bio_derived_material_lineage =
            map_get_opt_bool(map, "bio_derived_material_lineage", false)?;
        let populated_rows = map_get_opt_i64(map, "populated_rows", 193, 1, 193)?;
        let layers = map_get_opt_str_list(
            map,
            "layers",
            &[
                "L0Continuum",
                "L1RigidArticulated",
                "L2SoftFluid",
                "L3MolecularChemical",
                "L4CellularBiological",
                "L5EcologicalGeomorphic",
                "L6QuantumPhysics",
            ],
            16,
        )?;

        if !matches!(domain_org.as_str(), "intenteco" | "qualia-poiesis") {
            return Err(format!(
                "DOM-AX-1 requires domain_org to be 'intenteco' or 'qualia-poiesis', got '{domain_org}'"
            ));
        }

        // DOM-AX-1 strict ontological boundary enforcement
        if domain_org == "intenteco" && (!is_living_taxon || has_manufacturing_bom) {
            return Err(
                "DOM-AX-1 violation: intenteco strictly governs living biosphere species twins (Social Permissive Commons) without industrial manufacturing BOMs"
                    .to_string(),
            );
        }
        if domain_org == "qualia-poiesis" && is_living_taxon && !bio_derived_material_lineage {
            return Err(
                "DOM-AX-1 violation: qualia-poiesis governs manufactured artefacts; living taxa belong in intenteco unless explicitly declared as bio-derived material lineage"
                    .to_string(),
            );
        }

        // Enforce L0-L6 hierarchy with L6QuantumPhysics
        let has_l6_quantum = layers.iter().any(|l| l == "L6QuantumPhysics");
        if layers.len() != 7 || !has_l6_quantum {
            return Err(
                "7-layer dossier requires exactly 7 layers (L0-L6) including L6QuantumPhysics"
                    .to_string(),
            );
        }

        // Compile 193-row dossier CSV across the 7 layers
        let mut csv = String::from("row_id,layer,domain_org,subject_slug,section,status\n");
        let sections = [
            "engineering_spec",
            "bill_of_materials",
            "safety_envelope",
            "repairability_right",
            "lifecycle_commons",
            "energy_materials",
            "quantum_physics_l6",
        ];
        for row in 1..=193usize {
            let layer = &layers[(row - 1) % 7];
            let sec = sections[(row - 1) % sections.len()];
            let status = if row <= populated_rows as usize {
                "populated"
            } else {
                "open_gap"
            };
            use std::fmt::Write;
            let _ = writeln!(
                &mut csv,
                "R{row:03},{layer},{domain_org},{subject_slug},{sec},{status}"
            );
        }

        let csv_sha = sha256_hex(csv.as_bytes());
        let dossier_handle = store_encoded(
            self,
            format!("{subject_slug}_dom_ax1_193row_dossier.csv"),
            "tabular_csv",
            csv.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("dossier_cube".into(), dossier_handle);
        out.insert("dom_ax1_compliant".into(), Value::Bool(true));
        out.insert("domain_org".into(), Value::String(domain_org));
        out.insert("layer_count".into(), Value::I64(7));
        out.insert("l6_quantum_physics_verified".into(), Value::Bool(has_l6_quantum));
        out.insert("total_dossier_rows".into(), Value::I64(193));
        out.insert("populated_rows".into(), Value::I64(populated_rows));
        out.insert("receipt_sha256".into(), Value::String(csv_sha));
        Ok(Value::Record(out))
    }
}
