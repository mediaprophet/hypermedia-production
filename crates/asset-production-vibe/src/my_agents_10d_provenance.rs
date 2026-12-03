//! Turn 8A `"My Agents"` Non-Vendor Provenance, `.qar` Construct Cost Lineage,
//! Turn 1D Directory Gate & Dual Licensing Regimes compiled into 6-column `NQuin`
//! provenance triples and `SymbolicRdfCborLdPayload` (`CBLD` `0x0305` / `0xD9 0x05 0x01`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

use std::collections::BTreeMap;

use qualia_cooperative_core::{div_round_bankers, MAX_ROI_BPS, MIN_ROI_BPS};
use qualia_core_db::{
    container_10d::{
        encode_symbolic_rdf_cbor_ld, MultilingualLexicalTerm, SymbolicRdfCborLdPayload,
        SYMBOLIC_CBOR_LD_HEADER_SIZE,
    },
    q_hash,
    resolver::pack_typed_literal,
    NQuin,
};

pub const MY_AGENTS_10D_CONTEXT_IRI: &str = "urn:qualia:10d:my-agents-provenance:v1";
pub const P_VALUES_ACTS_FOR: &str = "https://ns.webcivics.net/values/actsFor";
pub const P_PC_ATTRIBUTED_TO: &str = "https://ns.webcivics.net/permissive-commons/attributedTo";
pub const P_COOP_SUPPLY_PROVIDER_ENTITY: &str = "https://vocab.Burst.net.au/coop#supplyProviderEntity";
pub const P_COOP_CONTRACTED_SOFTWARE_AGENT: &str = "https://vocab.Burst.net.au/coop#contractedSoftwareAgent";
pub const P_COOP_QAR_LINEAGE_DIGEST: &str = "https://vocab.Burst.net.au/coop#qarLineageDigest";
pub const P_PC_REGIME_PROFILE: &str = "https://ns.webcivics.net/permissive-commons/regimeProfile";
pub const P_DIR_IN_DIRECTORY: &str = "https://ns.webcivics.net/directory/inDirectory";
pub const P_DIR_RELATION: &str = "https://ns.webcivics.net/directory/relation";
pub const P_QTOP_IN_ENTITY_CONTEXT: &str = "https://ns.webcivics.net/top/inEntityContext";
pub const P_COOP_WORK_SCOPE: &str = "https://vocab.Burst.net.au/coop#workScope";
pub const P_COOP_TOTAL_COST_CENTS: &str = "https://vocab.Burst.net.au/coop#totalUnderlyingCreationCostCents";
pub const P_COOP_OBLIGATION_CAP_CENTS: &str = "https://vocab.Burst.net.au/coop#obligationPoolCapCents";
pub const P_COOP_EMPLOYED_IN_RELEASE: &str = "https://vocab.Burst.net.au/coop#employedInRelease";
pub const P_COOP_SUPPLY_EXPENSE_CENTS: &str = "https://vocab.Burst.net.au/coop#supplyExpenseCents";
pub const P_COOP_ENERGY_MILLIJOULES: &str = "https://vocab.Burst.net.au/coop#energyMillijoules";
pub const P_COOP_COMPUTE_SECONDS: &str = "https://vocab.Burst.net.au/coop#computeSeconds";
const XSD_INT: &str = "http://www.w3.org/2001/XMLSchema#integer";
const XSD_BOOL: &str = "http://www.w3.org/2001/XMLSchema#boolean";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractedAgent10dReceipt {
    pub agent_software_id: String,
    pub supply_provider_entity_id: String,
    pub token_or_subscription_expense_cents: i64,
    pub energy_millijoules: u64,
    pub compute_seconds: u64,
    pub acts_for_principal_did: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QarConstruct10dAttempt {
    pub qar_digest: String,
    pub human_effort_minutes: u64,
    pub expense_cents: i64,
    pub energy_millijoules: u64,
    pub employed_in_final_asset: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CooperativeWorkScope10d {
    DefinedProject,
    GroupWork,
    TopicOrServicePatternInquiry { target_statute_or_service_uri: Option<String> },
    FoundationalBootstrappingTranche { tranche_id: String },
}

impl CooperativeWorkScope10d {
    pub const fn rdf_class_iri(&self) -> &'static str {
        match self {
            Self::DefinedProject => "https://vocab.Burst.net.au/coop#DefinedProject",
            Self::GroupWork => "https://vocab.Burst.net.au/coop#GroupWork",
            Self::TopicOrServicePatternInquiry { .. } => "https://vocab.Burst.net.au/coop#TopicOrServicePatternInquiry",
            Self::FoundationalBootstrappingTranche { .. } => "https://vocab.Burst.net.au/coop#FoundationalBootstrappingTranche",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DualLicensingRegime10d {
    SelfExtinguishingCommonsProfile { roi_multiplier_bps: u32, transitioned_to_commons: bool },
    OngoingCommercialRoyaltyProfile { wellfair_fairness_rights_review_passed: bool, royalty_rate_bps: u32, natural_person_humanitarian_exempt: bool },
}

impl DualLicensingRegime10d {
    pub const fn profile_iri(&self) -> &'static str {
        match self {
            Self::SelfExtinguishingCommonsProfile { .. } => "https://ns.webcivics.net/permissive-commons/SelfExtinguishingCommonsProfile",
            Self::OngoingCommercialRoyaltyProfile { .. } => "https://ns.webcivics.net/permissive-commons/OngoingCommercialRoyaltyProfile",
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        match *self {
            Self::SelfExtinguishingCommonsProfile { roi_multiplier_bps, .. } => {
                if !(MIN_ROI_BPS..=MAX_ROI_BPS).contains(&roi_multiplier_bps) {
                    return Err(format!("Regime A roi_multiplier_bps ({roi_multiplier_bps}) outside [{MIN_ROI_BPS}..={MAX_ROI_BPS}]"));
                }
                Ok(())
            }
            Self::OngoingCommercialRoyaltyProfile { wellfair_fairness_rights_review_passed, royalty_rate_bps, .. } => {
                if !wellfair_fairness_rights_review_passed {
                    return Err("Regime B requires wellfair_fairness_rights_review_passed == true".into());
                }
                if royalty_rate_bps > 10_000 {
                    return Err(format!("Regime B royalty_rate_bps ({royalty_rate_bps}) cannot exceed 10_000 bps"));
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MyAgents10dProvenanceSpec {
    pub asset_iri: String,
    pub principal_natural_person_did: String,
    pub attributed_to_dids: Vec<String>,
    pub directory_entry_or_scope_id: String,
    pub social_or_guardianship_relation_ref: Option<String>,
    pub entity_contexts: Vec<String>,
    pub is_ephemeral_scratch: bool,
    pub require_directory_gate: bool,
    pub contracted_software_agents: Vec<ContractedAgent10dReceipt>,
    pub qar_construct_attempts: Vec<QarConstruct10dAttempt>,
    pub work_scope_kind: CooperativeWorkScope10d,
    pub licensing_regime: DualLicensingRegime10d,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledMyAgents10dProvenance {
    pub quins: Vec<NQuin>,
    pub payload: SymbolicRdfCborLdPayload,
    pub cbld_bytes: Vec<u8>,
    pub cbor_ld_wire_bytes: Vec<u8>,
    pub total_underlying_creation_cost_cents: i64,
    pub employed_qar_cost_cents: i64,
    pub unemployed_qar_cost_cents: i64,
    pub obligation_pool_cap_cents: Option<i64>,
}

fn is_valid_did(did: &str) -> bool {
    let t = did.trim();
    t.starts_with("did:") && t.len() > 4 && !t.chars().any(char::is_whitespace)
}

fn normalize_iri(raw: &str, default_prefix: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace() || "<>\"{}|\\^`".contains(c)) {
        return Err(format!("Invalid provenance identifier `{raw}`"));
    }
    let iri = if trimmed.contains(':') { trimmed.to_owned() } else { format!("{default_prefix}{trimmed}") };
    if q_hash(&iri) == 0 {
        return Err(format!("Provenance IRI `{iri}` hashed to zero"));
    }
    Ok(iri)
}

impl MyAgents10dProvenanceSpec {
    pub fn validate(&self) -> Result<(), String> {
        let _ = normalize_iri(&self.asset_iri, "urn:qualia:asset:")?;
        let principal = self.principal_natural_person_did.trim();
        if !is_valid_did(principal) {
            return Err("principal_natural_person_did must be a non-empty `did:` identifier".into());
        }
        if self.require_directory_gate && !self.is_ephemeral_scratch && self.directory_entry_or_scope_id.trim().is_empty() {
            return Err("Directory readiness gate failed: directory_entry_or_scope_id required for non-scratch 10D provenance".into());
        }
        if !self.attributed_to_dids.is_empty() && !self.attributed_to_dids.iter().any(|d| d.trim() == principal) {
            return Err("pc:attributedTo must include the natural-person Principal DID".into());
        }
        for claimant in &self.attributed_to_dids {
            if !is_valid_did(claimant) {
                return Err(format!("Non-vendor firewall: `{claimant}` cannot claim pc:attributedTo moral rights"));
            }
        }
        for r in &self.contracted_software_agents {
            let (agent, provider) = (r.agent_software_id.trim(), r.supply_provider_entity_id.trim());
            if agent.is_empty() || provider.is_empty() || r.token_or_subscription_expense_cents < 0 {
                return Err("Invalid contracted software agent receipt".into());
            }
            if r.acts_for_principal_did.trim() != principal {
                return Err(format!("Contracted instrument `{agent}` must act strictly for Principal `{principal}`"));
            }
            if agent == principal || provider == principal || self.attributed_to_dids.iter().any(|d| d.trim() == agent || d.trim() == provider) {
                return Err("Non-vendor firewall: software agent or supply provider cannot claim pc:attributedTo authorship".into());
            }
        }
        for q in &self.qar_construct_attempts {
            if q.qar_digest.trim().is_empty() || q.expense_cents < 0 {
                return Err("QarConstruct10dAttempt requires non-empty qar_digest and non-negative expense_cents".into());
            }
        }
        self.licensing_regime.validate()
    }

    pub fn total_underlying_creation_cost_cents(&self) -> i64 {
        let supply = self.contracted_software_agents.iter().fold(0i64, |acc, r| acc.saturating_add(r.token_or_subscription_expense_cents.max(0)));
        let qar = self.qar_construct_attempts.iter().fold(0i64, |acc, q| acc.saturating_add(q.expense_cents.max(0)));
        supply.saturating_add(qar)
    }

    pub fn employed_qar_cost_cents(&self) -> i64 {
        self.qar_construct_attempts.iter().filter(|q| q.employed_in_final_asset).fold(0i64, |acc, q| acc.saturating_add(q.expense_cents.max(0)))
    }

    pub fn unemployed_qar_cost_cents(&self) -> i64 {
        self.qar_construct_attempts.iter().filter(|q| !q.employed_in_final_asset).fold(0i64, |acc, q| acc.saturating_add(q.expense_cents.max(0)))
    }

    pub fn obligation_pool_cap_cents(&self) -> Result<Option<i64>, String> {
        self.licensing_regime.validate()?;
        match self.licensing_regime {
            DualLicensingRegime10d::SelfExtinguishingCommonsProfile { roi_multiplier_bps, transitioned_to_commons } => {
                if transitioned_to_commons { return Ok(Some(0)); }
                let cost = self.total_underlying_creation_cost_cents().max(0) as i128;
                Ok(Some(div_round_bankers(cost * (roi_multiplier_bps as i128), 10_000)))
            }
            DualLicensingRegime10d::OngoingCommercialRoyaltyProfile { .. } => Ok(None),
        }
    }

    pub fn compile_to_cbld(&self) -> Result<CompiledMyAgents10dProvenance, String> {
        compile_my_agents_10d_provenance(self)
    }
}

struct ProvenanceGraph {
    lex: BTreeMap<u64, MultilingualLexicalTerm>,
    data: SymbolicRdfCborLdPayload,
}

impl ProvenanceGraph {
    fn new(regime_iri: &str) -> Self {
        Self {
            lex: BTreeMap::new(),
            data: SymbolicRdfCborLdPayload {
                context_iri: MY_AGENTS_10D_CONTEXT_IRI.into(),
                shacl_shape_iris_utf8: vec![regime_iri.into()],
                ..Default::default()
            },
        }
    }

    fn iri(&mut self, iri: &str, label: Option<&str>) -> Result<u64, String> {
        let hash = q_hash(iri);
        if hash == 0 {
            return Err(format!("IRI `{iri}` hashed to zero"));
        }
        match self.lex.entry(hash) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(MultilingualLexicalTerm { term_hash: hash, iri_utf8: iri.into(), lang_bcp47: None, label_utf8: label.unwrap_or_default().into() });
            }
            std::collections::btree_map::Entry::Occupied(e) if e.get().iri_utf8 == iri => {}
            _ => return Err(format!("Q42 lexicon hash collision on `{iri}`")),
        }
        Ok(hash)
    }

    fn fact_obj(&mut self, s: &str, p: &str, obj: u64) -> Result<(), String> {
        let (s_h, p_h, c_h) = (self.iri(s, None)?, self.iri(p, None)?, self.iri(MY_AGENTS_10D_CONTEXT_IRI, None)?);
        let q = NQuin { subject: s_h, predicate: p_h, object: obj, context: c_h, metadata: 0, parity: NQuin::calculate_parity(s_h, p_h, obj, c_h, 0) };
        self.data.push_nquin(&q);
        Ok(())
    }

    fn fact_iri(&mut self, s: &str, p: &str, o: &str, label: Option<&str>) -> Result<(), String> {
        let o_h = self.iri(o, label)?;
        self.fact_obj(s, p, o_h)
    }

    fn pack_i64(&mut self, value: i64) -> Result<u64, String> {
        if let Some(inline) = pack_typed_literal(&value.to_string(), XSD_INT) {
            return Ok(inline);
        }
        self.iri(&format!("urn:qualia:int:{value}"), Some(&value.to_string()))
    }
}

pub fn compile_my_agents_10d_provenance(spec: &MyAgents10dProvenanceSpec) -> Result<CompiledMyAgents10dProvenance, String> {
    spec.validate()?;
    let asset = normalize_iri(&spec.asset_iri, "urn:qualia:asset:")?;
    let principal = spec.principal_natural_person_did.trim();
    let (total_cost, employed_cost, unemployed_cost) = (spec.total_underlying_creation_cost_cents(), spec.employed_qar_cost_cents(), spec.unemployed_qar_cost_cents());
    let pool_cap = spec.obligation_pool_cap_cents()?;

    let mut graph = ProvenanceGraph::new(spec.licensing_regime.profile_iri());
    graph.fact_iri(&asset, P_PC_REGIME_PROFILE, spec.licensing_regime.profile_iri(), None)?;
    graph.fact_iri(&asset, P_COOP_WORK_SCOPE, spec.work_scope_kind.rdf_class_iri(), None)?;

    let dir_iri = if spec.is_ephemeral_scratch { "urn:qualia:directory:ephemeral-scratch".to_owned() } else { normalize_iri(&spec.directory_entry_or_scope_id, "urn:qualia:directory:")? };
    graph.fact_iri(&asset, P_DIR_IN_DIRECTORY, &dir_iri, Some(&spec.directory_entry_or_scope_id))?;
    if let Some(rel) = &spec.social_or_guardianship_relation_ref {
        let rel_iri = normalize_iri(rel, "urn:qualia:relation:")?;
        graph.fact_iri(&asset, P_DIR_RELATION, &rel_iri, None)?;
    }
    for ctx in &spec.entity_contexts {
        let ctx_iri = normalize_iri(ctx, "urn:qualia:entity:")?;
        graph.fact_iri(&asset, P_QTOP_IN_ENTITY_CONTEXT, &ctx_iri, None)?;
    }

    let attributed: Vec<String> = if spec.attributed_to_dids.is_empty() { vec![principal.to_owned()] } else { spec.attributed_to_dids.clone() };
    for did in &attributed {
        graph.fact_iri(&asset, P_PC_ATTRIBUTED_TO, did.trim(), None)?;
    }
    let cost_obj = graph.pack_i64(total_cost)?;
    graph.fact_obj(&asset, P_COOP_TOTAL_COST_CENTS, cost_obj)?;
    if let Some(cap) = pool_cap {
        let cap_obj = graph.pack_i64(cap)?;
        graph.fact_obj(&asset, P_COOP_OBLIGATION_CAP_CENTS, cap_obj)?;
    }

    for (idx, r) in spec.contracted_software_agents.iter().enumerate() {
        let agent_iri = normalize_iri(&r.agent_software_id, "urn:qualia:agent:")?;
        let provider_iri = normalize_iri(&r.supply_provider_entity_id, "urn:qualia:entity:")?;
        let receipt_node = format!("{asset}#agent-receipt-{idx}");
        graph.fact_iri(&asset, P_COOP_CONTRACTED_SOFTWARE_AGENT, &agent_iri, None)?;
        graph.fact_iri(&receipt_node, P_VALUES_ACTS_FOR, r.acts_for_principal_did.trim(), None)?;
        graph.fact_iri(&receipt_node, P_COOP_SUPPLY_PROVIDER_ENTITY, &provider_iri, None)?;
        let exp = graph.pack_i64(r.token_or_subscription_expense_cents)?;
        graph.fact_obj(&receipt_node, P_COOP_SUPPLY_EXPENSE_CENTS, exp)?;
        let mj = graph.pack_i64(r.energy_millijoules.min(i64::MAX as u64) as i64)?;
        graph.fact_obj(&receipt_node, P_COOP_ENERGY_MILLIJOULES, mj)?;
        let cs = graph.pack_i64(r.compute_seconds.min(i64::MAX as u64) as i64)?;
        graph.fact_obj(&receipt_node, P_COOP_COMPUTE_SECONDS, cs)?;
    }

    for (idx, q) in spec.qar_construct_attempts.iter().enumerate() {
        let qar_iri = normalize_iri(&q.qar_digest, "urn:qualia:qar:")?;
        let qar_node = format!("{asset}#qar-attempt-{idx}");
        graph.fact_iri(&asset, P_COOP_QAR_LINEAGE_DIGEST, &qar_iri, Some(&q.qar_digest))?;
        let emp = pack_typed_literal(if q.employed_in_final_asset { "true" } else { "false" }, XSD_BOOL).ok_or("Failed to encode employed_in_final_asset literal")?;
        graph.fact_obj(&qar_node, P_COOP_EMPLOYED_IN_RELEASE, emp)?;
        let exp = graph.pack_i64(q.expense_cents)?;
        graph.fact_obj(&qar_node, P_COOP_SUPPLY_EXPENSE_CENTS, exp)?;
    }

    graph.data.lexicon = graph.lex.into_values().collect();
    let quins = graph.data.decode_nquins();
    let cbld_bytes = encode_symbolic_rdf_cbor_ld(&graph.data).map_err(|e| e.to_string())?;
    let mut cbor_ld_wire_bytes = Vec::with_capacity(3 + cbld_bytes.len().saturating_sub(SYMBOLIC_CBOR_LD_HEADER_SIZE));
    cbor_ld_wire_bytes.extend_from_slice(&[0xD9, 0x05, 0x01]);
    cbor_ld_wire_bytes.extend_from_slice(&cbld_bytes[SYMBOLIC_CBOR_LD_HEADER_SIZE..]);

    Ok(CompiledMyAgents10dProvenance {
        quins,
        payload: graph.data,
        cbld_bytes,
        cbor_ld_wire_bytes,
        total_underlying_creation_cost_cents: total_cost,
        employed_qar_cost_cents: employed_cost,
        unemployed_qar_cost_cents: unemployed_cost,
        obligation_pool_cap_cents: pool_cap,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::container_10d::decode_symbolic_rdf_cbor_ld;

    fn sample_spec() -> MyAgents10dProvenanceSpec {
        MyAgents10dProvenanceSpec {
            asset_iri: "https://poiesis.webizen.au/assets/homelessness-twin".into(),
            principal_natural_person_did: "did:qi:timothy".into(),
            attributed_to_dids: vec!["did:qi:timothy".into()],
            directory_entry_or_scope_id: "dir:scope:homelessness-inquiry".into(),
            social_or_guardianship_relation_ref: Some("spc:relation:coop-steward".into()),
            entity_contexts: vec!["entity:civics-collective".into()],
            is_ephemeral_scratch: false,
            require_directory_gate: true,
            contracted_software_agents: vec![ContractedAgent10dReceipt { agent_software_id: "agent:software:antigravity".into(), supply_provider_entity_id: "entity:google-cloud".into(), token_or_subscription_expense_cents: 6_000, energy_millijoules: 1_500_000, compute_seconds: 900, acts_for_principal_did: "did:qi:timothy".into() }],
            qar_construct_attempts: vec![
                QarConstruct10dAttempt { qar_digest: "qar:sha256:employed-r2".into(), human_effort_minutes: 120, expense_cents: 2_000, energy_millijoules: 250_000, employed_in_final_asset: true },
                QarConstruct10dAttempt { qar_digest: "qar:sha256:unemployed-r1".into(), human_effort_minutes: 60, expense_cents: 2_005, energy_millijoules: 300_000, employed_in_final_asset: false },
            ],
            work_scope_kind: CooperativeWorkScope10d::TopicOrServicePatternInquiry { target_statute_or_service_uri: Some("urn:civics:au:homelessness".into()) },
            licensing_regime: DualLicensingRegime10d::SelfExtinguishingCommonsProfile { roi_multiplier_bps: 25_000, transitioned_to_commons: false },
        }
    }

    #[test]
    fn compiles_6col_nquins_and_roundtrips_cbld_with_unemployed_qar_rollup() {
        let compiled = compile_my_agents_10d_provenance(&sample_spec()).unwrap();
        assert_eq!(compiled.total_underlying_creation_cost_cents, 10_005);
        assert_eq!(compiled.employed_qar_cost_cents, 2_000);
        assert_eq!(compiled.unemployed_qar_cost_cents, 2_005);
        assert_eq!(compiled.obligation_pool_cap_cents, Some(25_012));
        assert!(compiled.cbor_ld_wire_bytes.starts_with(&[0xD9, 0x05, 0x01]));
        assert!(compiled.quins.iter().all(|q| q.verify_ecc_parity()));
        let decoded = decode_symbolic_rdf_cbor_ld(&compiled.cbld_bytes).unwrap();
        assert_eq!(decoded, compiled.payload);
        let decoded_quins = decoded.decode_nquins();
        for pred in [P_VALUES_ACTS_FOR, P_PC_ATTRIBUTED_TO, P_COOP_SUPPLY_PROVIDER_ENTITY, P_COOP_QAR_LINEAGE_DIGEST, P_PC_REGIME_PROFILE, P_DIR_IN_DIRECTORY] {
            assert!(decoded_quins.iter().any(|q| q.predicate == q_hash(pred)), "missing {pred}");
        }
    }

    #[test]
    fn enforces_directory_readiness_gate_and_non_vendor_firewall() {
        let mut missing_dir = sample_spec();
        missing_dir.directory_entry_or_scope_id.clear();
        assert!(compile_my_agents_10d_provenance(&missing_dir).is_err());
        missing_dir.is_ephemeral_scratch = true;
        assert!(compile_my_agents_10d_provenance(&missing_dir).is_ok());
        let mut vendor_claim = sample_spec();
        vendor_claim.attributed_to_dids.push("entity:google-cloud".into());
        assert!(compile_my_agents_10d_provenance(&vendor_claim).is_err());
        let mut agent_claim = sample_spec();
        agent_claim.attributed_to_dids.push("agent:software:antigravity".into());
        assert!(compile_my_agents_10d_provenance(&agent_claim).is_err());
    }
}
