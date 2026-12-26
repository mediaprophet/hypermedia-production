#![allow(unused_imports)]
use super::*;
use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    /// #611 `qualia.genomics.curate_indigenous_biocultural_genomic_data_custody`
    /// Attaches Local Contexts Biocultural (BC) Notices/Labels and Nagoya-compatible cooperative
    /// benefit-sharing triggers to endemic reference genomes and ecological twins.
    pub(crate) fn invoke_curate_indigenous_biocultural_genomic_data_custody(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "taxon_iri",
                "custodian_community_iri",
                "bc_label_code",
                "custodian_consent",
                "benefit_sharing_bps",
            ],
        )?;
        let taxon = opt_str(args, "taxon_iri", "urn:intenteco:taxon:eucalyptus_regnans")?;
        let custodian = opt_str(args, "custodian_community_iri", "urn:localcontexts:community:steward_council")?;
        let bc_label = opt_str(args, "bc_label_code", "BC-Provenance+BC-Consent-Verified")?;
        let consent = opt_bool(args, "custodian_consent", true)?;
        let benefit_bps = opt_i64(args, "benefit_sharing_bps", 1_500, 0, 10_000)?;

        if !consent {
            return Err("custodian_consent=false: Indigenous Biocultural (BC) genomic curation blocked fail-closed".into());
        }

        let bundle = serde_json::json!({
            "schema": "qualia.genomics.biocultural_custody_hmc/v1",
            "taxon_iri": taxon,
            "custodian_community_iri": custodian,
            "local_contexts_bc_label": bc_label,
            "nagoya_benefit_sharing_bps": benefit_bps,
            "custodian_consent_verified": true,
        });
        let bytes = serde_json::to_vec(&bundle).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("bc_genomics_{}.hmc.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("biocultural_hmc".into(), handle);
        out.insert("bc_label_code".into(), Value::String(bc_label));
        out.insert("benefit_sharing_bps".into(), Value::I64(benefit_bps));
        out.insert("custodian_consent_verified".into(), Value::Bool(true));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #612 `qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology`
    /// Microgravity cephalad fluid shift (SANS ocular ICP delta), Wolff's-law trabecular BMD
    /// remodeling under exercise countermeasures, and high-LET GCR DNA repair risk receipt.
    pub(crate) fn invoke_model_spaceflight_microgravity_bone_fluid_and_radiation_physiology(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "gravity_g",
                "mission_days",
                "exercise_countermeasure_eff",
                "gcr_dose_rate_msv_day",
            ],
        )?;
        let g_frac = opt_f64(args, "gravity_g", 0.0, 0.0, 2.0)?;
        let days = opt_f64(args, "mission_days", 180.0, 1.0, 3_650.0)?;
        let cm_eff = opt_f64(args, "exercise_countermeasure_eff", 0.65, 0.0, 0.95)?;
        let gcr_rate = opt_f64(args, "gcr_dose_rate_msv_day", 1.12, 0.01, 50.0)?;

        // Unloading factor u = (1 - g)^+ in [0, 1]
        let unloading = (1.0 - g_frac).clamp(0.0, 1.0);
        // Cephalad fluid shift (~1.8 L in 0g) & intraocular/ICP pressure elevation (mmHg)
        let fluid_shift_l = 1.8 * unloading * (1.0 - (-days / 4.0).exp());
        let sans_icp_delta_mmhg = 4.2 * unloading * (1.0 - (-days / 30.0).exp());
        // Trabecular BMD loss ~1.5%/month unmitigated, mitigated by resistive ARED exercise
        let bmd_delta_pct = -(1.5 * (days / 30.0) * unloading * (1.0 - cm_eff)).min(35.0);
        // Cumulative GCR dose & relative DSB unrepaired lesion index (LET-weighted)
        let cum_gcr_msv = gcr_rate * days;
        let dsb_risk_index = (cum_gcr_msv / 1_000.0) * (1.0 + 0.15 * (PI * unloading).sin());

        let report = serde_json::json!({
            "schema": "qualia.bio.spaceflight_microgravity_physiology/v1",
            "gravity_g": g_frac,
            "mission_days": days,
            "cephalad_fluid_shift_l": fluid_shift_l,
            "sans_icp_delta_mmhg": sans_icp_delta_mmhg,
            "trabecular_bmd_delta_pct": bmd_delta_pct,
            "cumulative_gcr_msv": cum_gcr_msv,
            "dna_dsb_risk_index": dsb_risk_index,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("spaceflight_bio_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("physiology_report".into(), handle);
        out.insert("fluid_shift_l".into(), Value::F64(fluid_shift_l));
        out.insert("sans_icp_delta_mmhg".into(), Value::F64(sans_icp_delta_mmhg));
        out.insert("trabecular_bmd_delta_pct".into(), Value::F64(bmd_delta_pct));
        out.insert("cumulative_gcr_msv".into(), Value::F64(cum_gcr_msv));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}
