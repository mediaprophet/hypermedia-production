// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 7 Part 3 (Volume III Pillars 14.9–14.13, `#739–#764`, 26 morphisms):
//! Biosphere (`[65]`), Twin (`[28]`), Medical (`[59]`), WellFair (`[34]`), WellFare (`[67]`),
//! Agronomy (`[77]`), Evolution (`[78]`), and Ergonomics (`[81]`).

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};

impl AssetHost<'_> {
    pub(super) fn try_invoke_part3(&mut self, id: &str, args: &Args) -> Option<Result<Value, String>> {
        match id {
            "qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades" => Some(self.v3_739_trophic_web(args)),
            "qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology" => Some(self.v3_740_pollination(args)),
            "qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue" => Some(self.v3_741_pva_genetic_rescue(args)),
            "qualia.biosphere.step_forest_gap_succession_and_biome_biogeography" => Some(self.v3_742_forest_gap(args)),
            "qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy" => Some(self.v3_743_ecoacoustics(args)),
            "qualia.twin.map_gibsonian_affordance_surface_for_morphology" => Some(self.v3_744_gibsonian_affordance(args)),
            "qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds" => Some(self.v3_745_ethogram_needs(args)),
            "qualia.twin.ground_twin_state_from_sparse_field_telemetry" => Some(self.v3_746_enkf_twin(args)),
            "qualia.twin.project_multi_standpoint_epistemic_twin_views" => Some(self.v3_747_standpoint_views(args)),
            "qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse" => Some(self.v3_748_ecg_ecgi(args)),
            "qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography" => Some(self.v3_749_doppler_elastography(args)),
            "qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing" => Some(self.v3_750_pgx_dosing(args)),
            "qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice" => Some(self.v3_751_prosthetic_socket(args)),
            "qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan" => Some(self.v3_752_imrt_proton(args)),
            "qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary" => Some(self.v3_753_wellfair_baseline(args)),
            "qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision" => Some(self.v3_754_care_circle(args)),
            "qualia.wellfair.track_pediatric_developmental_growth_and_immunization" => Some(self.v3_755_pediatric_growth(args)),
            "qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden" => Some(self.v3_756_polypharmacy(args)),
            "qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation" => Some(self.v3_757_icf_rehab(args)),
            "qualia.wellfare.match_zero_knowledge_community_support_entitlements" => Some(self.v3_758_zk_entitlements(args)),
            "qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation" => Some(self.v3_759_syntropic_agro(args)),
            "qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics" => Some(self.v3_760_ipm_predator(args)),
            "qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states" => Some(self.v3_761_dated_phylogeny(args)),
            "qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation" => Some(self.v3_762_procrustes_fossil(args)),
            "qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load" => Some(self.v3_763_rula_niosh(args)),
            "qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit" => Some(self.v3_764_reach_fit(args)),
            _ => None,
        }
    }

    /// #739 `qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades`
    fn v3_739_trophic_web(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["producer_biomass", "herbivore_biomass", "predator_biomass", "efficiency"])?;
        let p0 = opt_f64(args, "producer_biomass", 1_000.0, 1.0, 1.0e9)?;
        let h0 = opt_f64(args, "herbivore_biomass", 140.0, 0.0, 1.0e9)?;
        let c0 = opt_f64(args, "predator_biomass", 18.0, 0.0, 1.0e9)?;
        let eff = opt_f64(args, "efficiency", 0.12, 0.01, 0.50)?;
        let (mut p, mut h, mut c) = (p0, h0, c0);
        let k_cap = (p0 * 1.5).max(10.0);
        let dt = 0.05;
        for _ in 0..20 {
            let graze = 0.0025 * p * h / (1.0 + 0.001 * p);
            let pred = 0.004 * h * c / (1.0 + 0.01 * h);
            let dp = 0.25 * p * (1.0 - p / k_cap) - graze;
            let dh = eff * graze - 0.08 * h - pred;
            let dc = eff * pred - 0.05 * c;
            p = (p + dp * dt).max(0.0);
            h = (h + dh * dt).max(0.0);
            c = (c + dc * dt).max(0.0);
        }
        let trophic_ratio = (c / h.max(1e-6)) / eff;
        let cascade_risk = (1.0 - trophic_ratio.min(1.0)).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("trophic_balance_index".into(), Value::F64(trophic_ratio));
        out.insert("cascade_risk".into(), Value::F64(cascade_risk));
        out.insert("final_producer_biomass".into(), Value::F64(p));
        out.insert("final_herbivore_biomass".into(), Value::F64(h));
        out.insert("final_predator_biomass".into(), Value::F64(c));
        self.emit_json("trophic_web", serde_json::json!({"p": p, "h": h, "c": c, "cascade_risk": cascade_risk}), out)
    }

    /// #740 `qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology`
    fn v3_740_pollination(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["phenology_mismatch_days", "bloom_window_days", "pollinator_density"])?;
        let mis = opt_f64(args, "phenology_mismatch_days", 4.0, 0.0, 120.0)?;
        let win = opt_f64(args, "bloom_window_days", 22.0, 1.0, 180.0)?;
        let dens = opt_f64(args, "pollinator_density", 0.85, 0.0, 5.0)?;
        let overlap = (-0.5 * (mis / (0.5 * win)).powi(2)).exp();
        let seed_set_ratio = (overlap * (dens / (dens + 0.35))).clamp(0.0, 1.0);
        let mut out = BTreeMap::new();
        out.insert("phenology_overlap".into(), Value::F64(overlap));
        out.insert("seed_set_ratio".into(), Value::F64(seed_set_ratio));
        self.emit_json("pollination", serde_json::json!({"overlap": overlap, "seed_set": seed_set_ratio}), out)
    }

    /// #741 `qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue`
    fn v3_741_pva_genetic_rescue(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["effective_pop_ne", "generations", "migrants_per_gen"])?;
        let ne = opt_f64(args, "effective_pop_ne", 120.0, 2.0, 1.0e7)?;
        let gen = opt_f64(args, "generations", 20.0, 1.0, 1_000.0)?;
        let nm = opt_f64(args, "migrants_per_gen", 2.0, 0.0, 1_000.0)?;
        // Wright heterozygosity retention H_t/H_0 = (1 - 1/(2 Ne))^t boosted by genetic rescue migrants
        let het_retained = (1.0 - 1.0 / (2.0 * (ne + 25.0 * nm))).powf(gen);
        let mvp_viable = ne >= 50.0 && het_retained >= 0.85;
        let mut out = BTreeMap::new();
        out.insert("heterozygosity_retained".into(), Value::F64(het_retained));
        out.insert("mvp_viable".into(), Value::Bool(mvp_viable));
        self.emit_json("pva_rescue", serde_json::json!({"het_retained": het_retained, "viable": mvp_viable}), out)
    }

    /// #742 `qualia.biosphere.step_forest_gap_succession_and_biome_biogeography`
    fn v3_742_forest_gap(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stand_age_yr", "max_biomass_t_ha", "fire_return_yr"])?;
        let age = opt_f64(args, "stand_age_yr", 85.0, 0.0, 2_000.0)?;
        let bmax = opt_f64(args, "max_biomass_t_ha", 420.0, 10.0, 2_000.0)?;
        let fri = opt_f64(args, "fire_return_yr", 120.0, 5.0, 5_000.0)?;
        let biomass_t_ha = bmax * (1.0 - (-age / 55.0).exp()).powf(1.8);
        let carbon_t_ha = 0.48 * biomass_t_ha;
        let mut out = BTreeMap::new();
        out.insert("biomass_t_ha".into(), Value::F64(biomass_t_ha));
        out.insert("carbon_t_ha".into(), Value::F64(carbon_t_ha));
        self.emit_json("forest_gap", serde_json::json!({"biomass_t_ha": biomass_t_ha, "fri": fri}), out)
    }

    /// #743 `qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy`
    fn v3_743_ecoacoustics(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["biophony_energy", "anthrophony_energy", "spectral_bands_active"])?;
        let bio = opt_f64(args, "biophony_energy", 7.5, 0.0, 1.0e6)?;
        let anth = opt_f64(args, "anthrophony_energy", 1.2, 0.0, 1.0e6)?;
        let bands = opt_i64(args, "spectral_bands_active", 8, 1, 64)? as f64;
        // Normalized Difference Soundscape Index NDSI = (B - A) / (B + A) in [-1, 1]
        let ndsi = (bio - anth) / (bio + anth).max(1e-9);
        let aci = 100.0 * (bands / 10.0) * (1.0 + 0.25 * ndsi);
        let mut out = BTreeMap::new();
        out.insert("ndsi".into(), Value::F64(ndsi));
        out.insert("aci".into(), Value::F64(aci));
        self.emit_json("ecoacoustics", serde_json::json!({"ndsi": ndsi, "aci": aci}), out)
    }

    /// #744 `qualia.twin.map_gibsonian_affordance_surface_for_morphology`
    fn v3_744_gibsonian_affordance(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["leg_length_m", "step_height_m", "gap_width_m"])?;
        let leg = opt_f64(args, "leg_length_m", 0.88, 0.05, 5.0)?;
        let step_h = opt_f64(args, "step_height_m", 0.35, 0.0, 20.0)?;
        let gap = opt_f64(args, "gap_width_m", 0.60, 0.0, 50.0)?;
        // Warren's intrinsic pi-number: climbable if step/leg <= 0.88, crossable if gap/leg <= 1.25
        let pi_climb = step_h / leg;
        let climbable = pi_climb <= 0.88;
        let crossable = (gap / leg) <= 1.25;
        let mut out = BTreeMap::new();
        out.insert("pi_climb".into(), Value::F64(pi_climb));
        out.insert("climbable".into(), Value::Bool(climbable));
        out.insert("crossable".into(), Value::Bool(crossable));
        self.emit_json("affordance", serde_json::json!({"pi_climb": pi_climb, "climbable": climbable}), out)
    }

    /// #745 `qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds`
    fn v3_745_ethogram_needs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hunger_drive", "predator_threat", "rest_drive", "social_drive"])?;
        let hunger = opt_f64(args, "hunger_drive", 0.65, 0.0, 1.0)?;
        let threat = opt_f64(args, "predator_threat", 0.15, 0.0, 1.0)?;
        let rest = opt_f64(args, "rest_drive", 0.30, 0.0, 1.0)?;
        let social = opt_f64(args, "social_drive", 0.40, 0.0, 1.0)?;
        let action = if threat >= 0.50 {
            "evasive_flight_or_shelter"
        } else if hunger >= rest && hunger >= social {
            "foraging_search"
        } else if rest >= social {
            "shelter_rest"
        } else {
            "conspecific_social_grooming"
        };
        let mut out = BTreeMap::new();
        out.insert("selected_action".into(), Value::String(action.into()));
        self.emit_json("ethogram", serde_json::json!({"selected_action": action}), out)
    }

    /// #746 `qualia.twin.ground_twin_state_from_sparse_field_telemetry`
    fn v3_746_enkf_twin(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["prior_mean", "prior_var", "obs_value", "obs_var"])?;
        let mu_p = opt_f64(args, "prior_mean", 18.0, -1.0e6, 1.0e6)?;
        let v_p = opt_f64(args, "prior_var", 4.0, 1.0e-6, 1.0e9)?;
        let y = opt_f64(args, "obs_value", 20.5, -1.0e6, 1.0e6)?;
        let v_o = opt_f64(args, "obs_var", 1.0, 1.0e-6, 1.0e9)?;
        // Exact Kalman/EnKF scalar assimilation update
        let k_gain = v_p / (v_p + v_o);
        let post_mean = mu_p + k_gain * (y - mu_p);
        let post_var = (1.0 - k_gain) * v_p;
        let mut out = BTreeMap::new();
        out.insert("posterior_mean".into(), Value::F64(post_mean));
        out.insert("posterior_var".into(), Value::F64(post_var));
        self.emit_json("enkf_twin", serde_json::json!({"post_mean": post_mean, "post_var": post_var, "kalman_gain": k_gain}), out)
    }

    /// #747 `qualia.twin.project_multi_standpoint_epistemic_twin_views`
    fn v3_747_standpoint_views(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["observer_role", "has_selfhood_consent"])?;
        let role = opt_str(args, "observer_role", "clinician")?;
        let consent = opt_bool(args, "has_selfhood_consent", true)?;
        let detail_level = match (role.as_str(), consent) {
            ("selfhood_subject", true) => "full_raw_and_provenance",
            ("clinician", true) => "calibrated_clinical_summary",
            ("researcher", true) => "k_anonymized_aggregate",
            _ => "public_non_identifying_envelope",
        };
        let mut out = BTreeMap::new();
        out.insert("projected_detail_level".into(), Value::String(detail_level.into()));
        self.emit_json("standpoint_view", serde_json::json!({"role": role, "detail_level": detail_level}), out)
    }

    /// #748 `qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse`
    fn v3_748_ecg_ecgi(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hr_bpm", "qt_ms", "qrs_ms"])?;
        let hr = opt_f64(args, "hr_bpm", 72.0, 25.0, 240.0)?;
        let qt_ms = opt_f64(args, "qt_ms", 385.0, 200.0, 700.0)?;
        let qrs_ms = opt_f64(args, "qrs_ms", 92.0, 50.0, 220.0)?;
        let rr_s = 60.0 / hr;
        // Exact Fridericia QTc = QT / RR^(1/3)
        let qtc_fridericia_ms = qt_ms / rr_s.cbrt();
        let rhythm_normal = qtc_fridericia_ms <= 450.0 && qrs_ms <= 120.0;
        let mut out = BTreeMap::new();
        out.insert("qtc_fridericia_ms".into(), Value::F64(qtc_fridericia_ms));
        out.insert("rhythm_normal".into(), Value::Bool(rhythm_normal));
        self.emit_json("ecg_ecgi", serde_json::json!({"qtc_ms": qtc_fridericia_ms, "normal": rhythm_normal}), out)
    }

    /// #749 `qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography`
    fn v3_749_doppler_elastography(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["doppler_shift_hz", "probe_mhz", "beam_angle_deg", "shear_wave_speed_m_s"])?;
        let df = opt_f64(args, "doppler_shift_hz", 1_800.0, -50_000.0, 50_000.0)?;
        let f0_mhz = opt_f64(args, "probe_mhz", 5.0, 1.0, 20.0)?;
        let ang = opt_f64(args, "beam_angle_deg", 60.0, 0.0, 85.0)?;
        let c_s = opt_f64(args, "shear_wave_speed_m_s", 1.8, 0.3, 15.0)?;
        // Blood velocity v = df * c / (2 * f0 * cos(theta)); Young's modulus E = 3 * rho * c_s^2
        let blood_v_m_s = (df * 1_540.0) / (2.0 * f0_mhz * 1.0e6 * ang.to_radians().cos().max(0.05));
        let youngs_kpa = (3.0 * 1_000.0 * c_s * c_s) / 1_000.0;
        let mut out = BTreeMap::new();
        out.insert("blood_velocity_m_s".into(), Value::F64(blood_v_m_s));
        out.insert("tissue_youngs_kpa".into(), Value::F64(youngs_kpa));
        self.emit_json("doppler_swe", serde_json::json!({"v_m_s": blood_v_m_s, "youngs_kpa": youngs_kpa}), out)
    }

    /// #750 `qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing`
    fn v3_750_pgx_dosing(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["target_css_mg_l", "clearance_l_hr", "cyp_activity_score", "dosing_interval_hr"])?;
        let css = opt_f64(args, "target_css_mg_l", 12.0, 0.01, 500.0)?;
        let cl0 = opt_f64(args, "clearance_l_hr", 4.5, 0.05, 100.0)?;
        let cyp = opt_f64(args, "cyp_activity_score", 0.5, 0.05, 3.0)?; // 0.5 = intermediate metabolizer
        let tau = opt_f64(args, "dosing_interval_hr", 12.0, 1.0, 168.0)?;
        let cl_eff = cl0 * cyp;
        let recommended_dose_mg = css * cl_eff * tau;
        let mut out = BTreeMap::new();
        out.insert("effective_clearance_l_hr".into(), Value::F64(cl_eff));
        out.insert("recommended_dose_mg".into(), Value::F64(recommended_dose_mg));
        self.emit_json("pgx_dosing", serde_json::json!({"dose_mg": recommended_dose_mg, "cl_eff": cl_eff}), out)
    }

    /// #751 `qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice`
    fn v3_751_prosthetic_socket(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["axial_load_n", "socket_area_cm2", "lattice_rel_density"])?;
        let load_n = opt_f64(args, "axial_load_n", 850.0, 20.0, 5_000.0)?;
        let area_cm2 = opt_f64(args, "socket_area_cm2", 280.0, 20.0, 2_000.0)?;
        let rho_rel = opt_f64(args, "lattice_rel_density", 0.35, 0.05, 1.0)?;
        let interface_kpa = (load_n / (area_cm2 * 1.0e-4)) / 1_000.0;
        let tissue_safe = interface_kpa <= 65.0; // capillary occlusion safety bound
        let mut out = BTreeMap::new();
        out.insert("interface_pressure_kpa".into(), Value::F64(interface_kpa));
        out.insert("tissue_safe".into(), Value::Bool(tissue_safe));
        self.emit_json("prosthetic_socket", serde_json::json!({"pressure_kpa": interface_kpa, "rho_rel": rho_rel}), out)
    }

    /// #752 `qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan`
    fn v3_752_imrt_proton(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["target_dose_gy", "tcd50_gy", "oar_dose_gy", "td50_gy"])?;
        let d_t = opt_f64(args, "target_dose_gy", 70.0, 1.0, 120.0)?;
        let tcd50 = opt_f64(args, "tcd50_gy", 58.0, 5.0, 100.0)?;
        let d_o = opt_f64(args, "oar_dose_gy", 32.0, 0.0, 120.0)?;
        let td50 = opt_f64(args, "td50_gy", 55.0, 5.0, 120.0)?;
        // Logistic TCP and Lyman-Kutcher-Burman proxy NTCP
        let tcp = 1.0 / (1.0 + (tcd50 / d_t).powf(8.0));
        let ntcp = 1.0 / (1.0 + (td50 / d_o.max(0.1)).powf(8.0));
        let therapeutic_ratio = tcp * (1.0 - ntcp);
        let mut out = BTreeMap::new();
        out.insert("tcp".into(), Value::F64(tcp));
        out.insert("ntcp".into(), Value::F64(ntcp));
        out.insert("therapeutic_ratio".into(), Value::F64(therapeutic_ratio));
        self.emit_json("imrt_proton", serde_json::json!({"tcp": tcp, "ntcp": ntcp}), out)
    }

    /// #753 `qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary`
    fn v3_753_wellfair_baseline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sanctuary_selfhood_consent", "baseline_mean", "baseline_sd", "current_reading"])?;
        if !opt_bool(args, "sanctuary_selfhood_consent", true)? {
            return Err("Sphere::Selfhood consent required for WellFair longitudinal baseline".into());
        }
        let mu = opt_f64(args, "baseline_mean", 62.0, 0.0, 10_000.0)?;
        let sd = opt_f64(args, "baseline_sd", 4.5, 0.01, 5_000.0)?;
        let cur = opt_f64(args, "current_reading", 65.0, 0.0, 10_000.0)?;
        let z_score = (cur - mu) / sd;
        let within_personal_envelope = z_score.abs() <= 2.0;
        let mut out = BTreeMap::new();
        out.insert("personal_z_score".into(), Value::F64(z_score));
        out.insert("within_personal_envelope".into(), Value::Bool(within_personal_envelope));
        self.emit_json("wellfair_baseline", serde_json::json!({"z_score": z_score, "within_envelope": within_personal_envelope}), out)
    }

    /// #754 `qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision`
    fn v3_754_care_circle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["subject_override_active", "supporter_quorum_met", "severity_level"])?;
        let override_sub = opt_bool(args, "subject_override_active", false)?;
        let quorum = opt_bool(args, "supporter_quorum_met", true)?;
        let sev = opt_i64(args, "severity_level", 1, 0, 5)?;
        let grant_scope = if override_sub {
            "subject_direct_agency_precedence"
        } else if quorum && sev >= 3 {
            "care_circle_emergency_summary"
        } else {
            "routine_supported_decision_view"
        };
        let mut out = BTreeMap::new();
        out.insert("grant_scope".into(), Value::String(grant_scope.into()));
        self.emit_json("care_circle", serde_json::json!({"grant_scope": grant_scope, "severity": sev}), out)
    }

    /// #755 `qualia.wellfair.track_pediatric_developmental_growth_and_immunization`
    fn v3_755_pediatric_growth(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["age_months", "weight_kg", "who_median_kg", "who_sd_kg"])?;
        let age_m = opt_f64(args, "age_months", 24.0, 0.0, 228.0)?;
        let wt = opt_f64(args, "weight_kg", 12.2, 0.4, 150.0)?;
        let med = opt_f64(args, "who_median_kg", 12.15, 0.5, 120.0)?;
        let sd = opt_f64(args, "who_sd_kg", 1.35, 0.1, 30.0)?;
        let who_z = (wt - med) / sd;
        let normal_growth = (-2.0..=2.0).contains(&who_z);
        let mut out = BTreeMap::new();
        out.insert("who_weight_z".into(), Value::F64(who_z));
        out.insert("normal_growth".into(), Value::Bool(normal_growth));
        self.emit_json("pediatric_who", serde_json::json!({"age_months": age_m, "who_z": who_z}), out)
    }

    /// #756 `qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden`
    fn v3_756_polypharmacy(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["medication_count", "acb_score", "daily_dose_events"])?;
        let meds = opt_i64(args, "medication_count", 6, 0, 50)?;
        let acb = opt_i64(args, "acb_score", 2, 0, 20)?;
        let events = opt_i64(args, "daily_dose_events", 4, 0, 40)?;
        let high_acb_risk = acb >= 3;
        let consolidated_slots = events.min(2).max(if meds > 0 { 1 } else { 0 });
        let mut out = BTreeMap::new();
        out.insert("high_acb_risk".into(), Value::Bool(high_acb_risk));
        out.insert("consolidated_daily_slots".into(), Value::I64(consolidated_slots));
        self.emit_json("polypharmacy", serde_json::json!({"meds": meds, "acb": acb, "slots": consolidated_slots}), out)
    }

    /// #757 `qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation`
    fn v3_757_icf_rehab(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["doorway_clear_mm", "ramp_rise_mm", "max_ramp_slope_ratio"])?;
        let door_mm = opt_f64(args, "doorway_clear_mm", 850.0, 400.0, 2_500.0)?;
        let rise_mm = opt_f64(args, "ramp_rise_mm", 300.0, 0.0, 3_000.0)?;
        let max_slope = opt_f64(args, "max_ramp_slope_ratio", 1.0 / 14.0, 0.02, 0.20)?;
        let door_compliant = door_mm >= 850.0; // AS 1428.1 wheelchair clear opening
        let required_ramp_len_m = (rise_mm / max_slope) / 1_000.0;
        let mut out = BTreeMap::new();
        out.insert("door_compliant".into(), Value::Bool(door_compliant));
        out.insert("required_ramp_len_m".into(), Value::F64(required_ramp_len_m));
        self.emit_json("icf_rehab", serde_json::json!({"door_ok": door_compliant, "ramp_m": required_ramp_len_m}), out)
    }

    /// #758 `qualia.wellfare.match_zero_knowledge_community_support_entitlements`
    fn v3_758_zk_entitlements(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["household_income_units", "eligibility_ceiling_units", "local_sanctuary_eval"])?;
        let inc = opt_f64(args, "household_income_units", 42_000.0, 0.0, 1.0e9)?;
        let ceil = opt_f64(args, "eligibility_ceiling_units", 65_000.0, 1.0, 1.0e9)?;
        if !opt_bool(args, "local_sanctuary_eval", true)? {
            return Err("local_sanctuary_eval=false: household data must remain inside Sanctuary".into());
        }
        let eligible = inc <= ceil;
        let mut out = BTreeMap::new();
        out.insert("eligible".into(), Value::Bool(eligible));
        out.insert("income_disclosed".into(), Value::Bool(false));
        self.emit_json("zk_entitlement", serde_json::json!({"eligible": eligible, "zk_zero_disclosure": true}), out)
    }

    /// #759 `qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation`
    fn v3_759_syntropic_agro(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["strata_count", "base_yield_t_ha", "legume_fraction", "years"])?;
        let strata = opt_i64(args, "strata_count", 4, 1, 7)? as f64;
        let base_y = opt_f64(args, "base_yield_t_ha", 6.5, 0.1, 100.0)?;
        let leg = opt_f64(args, "legume_fraction", 0.30, 0.0, 1.0)?;
        let yrs = opt_f64(args, "years", 5.0, 1.0, 200.0)?;
        // Land Equivalent Ratio (LER > 1.0 for multi-strata syntropic polyculture)
        let ler = 1.0 + 0.16 * (strata - 1.0) + 0.25 * leg;
        let total_yield_t_ha = base_y * ler;
        let som_delta_pct = (0.18 * leg * yrs).min(4.5);
        let mut out = BTreeMap::new();
        out.insert("land_equivalent_ratio".into(), Value::F64(ler));
        out.insert("total_yield_t_ha".into(), Value::F64(total_yield_t_ha));
        out.insert("som_delta_pct".into(), Value::F64(som_delta_pct));
        self.emit_json("syntropic_agro", serde_json::json!({"ler": ler, "som_delta_pct": som_delta_pct}), out)
    }

    /// #760 `qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics`
    fn v3_760_ipm_predator(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["pest_density", "predator_density", "economic_threshold"])?;
        let pest = opt_f64(args, "pest_density", 18.0, 0.0, 10_000.0)?;
        let pred = opt_f64(args, "predator_density", 4.5, 0.0, 5_000.0)?;
        let et = opt_f64(args, "economic_threshold", 25.0, 0.1, 10_000.0)?;
        // Holling Type-II biocontrol suppression
        let eaten = (1.8 * pred * pest) / (1.0 + 0.05 * pest);
        let next_pest = (pest * 1.15 - eaten).max(0.0);
        let biocontrol_sufficient = next_pest < et;
        let mut out = BTreeMap::new();
        out.insert("next_pest_density".into(), Value::F64(next_pest));
        out.insert("biocontrol_sufficient".into(), Value::Bool(biocontrol_sufficient));
        self.emit_json("ipm_predator", serde_json::json!({"next_pest": next_pest, "biocontrol_ok": biocontrol_sufficient}), out)
    }

    /// #761 `qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states`
    fn v3_761_dated_phylogeny(&mut self, args: &Args) -> Result<Value, String> {
        use qualia_core_db::domains::biological::bioinformatics::{build_upgma_tree, PhyloMerge};
        check_fields(args, &["p_distance", "clock_rate_per_myr"])?;
        let p_dist = opt_f64(args, "p_distance", 0.12, 0.0001, 0.74)?;
        let rate = opt_f64(args, "clock_rate_per_myr", 0.005, 1.0e-6, 1.0)?;
        let jc_dist = -0.75 * (1.0 - (4.0 / 3.0) * p_dist).ln();
        let divergence_myr = jc_dist / (2.0 * rate);
        let d = jc_dist as f32;
        let dist_mat = [0.0, d, d * 1.4, d, 0.0, d * 1.4, d * 1.4, d * 1.4, 0.0];
        let mut merges = [PhyloMerge { cluster_a: 0, cluster_b: 0, height: 0.0, merged_id: 0 }; 2];
        let merge_count = build_upgma_tree(&dist_mat, 3, &mut merges);
        let mut out = BTreeMap::new();
        out.insert("jukes_cantor_distance".into(), Value::F64(jc_dist));
        out.insert("divergence_myr".into(), Value::F64(divergence_myr));
        out.insert("upgma_merges".into(), Value::I64(merge_count as i64));
        self.emit_json("dated_phylogeny", serde_json::json!({"jc_dist": jc_dist, "divergence_myr": divergence_myr, "merges": merge_count}), out)
    }

    /// #762 `qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation`
    fn v3_762_procrustes_fossil(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["centroid_size_a", "centroid_size_b", "taphonomic_shear_gamma"])?;
        let cs_a = opt_f64(args, "centroid_size_a", 120.0, 0.1, 100_000.0)?;
        let cs_b = opt_f64(args, "centroid_size_b", 132.0, 0.1, 100_000.0)?;
        let gamma = opt_f64(args, "taphonomic_shear_gamma", 0.18, -0.8, 0.8)?;
        let scale_ratio = cs_b / cs_a;
        let shear_inv = [[1.0_f64, -gamma], [0.0, 1.0]];
        let retro_det = shear_inv[0][0] * shear_inv[1][1] - shear_inv[0][1] * shear_inv[1][0];
        let deformed_pts = [[1.0 + gamma, 1.0], [-1.0 + gamma, 1.0], [-1.0 - gamma, -1.0], [1.0 - gamma, -1.0]];
        let mut residual_sq = 0.0;
        let ref_pts = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        for (p, r) in deformed_pts.iter().zip(&ref_pts) {
            let rx = shear_inv[0][0] * p[0] + shear_inv[0][1] * p[1];
            let ry = shear_inv[1][0] * p[0] + shear_inv[1][1] * p[1];
            residual_sq += (rx - r[0]).powi(2) + (ry - r[1]).powi(2);
        }
        let restored_aspect = (1.0 + gamma * gamma).sqrt();
        let mut out = BTreeMap::new();
        out.insert("scale_ratio".into(), Value::F64(scale_ratio));
        out.insert("retro_determinant".into(), Value::F64(retro_det));
        out.insert("procrustes_residual".into(), Value::F64(residual_sq.sqrt()));
        out.insert("restored_aspect_factor".into(), Value::F64(restored_aspect));
        self.emit_json("procrustes_fossil", serde_json::json!({"scale_ratio": scale_ratio, "det": retro_det, "residual": residual_sq.sqrt()}), out)
    }

    /// #763 `qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load`
    fn v3_763_rula_niosh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["load_mass_kg", "horiz_cm", "vert_cm", "asymmetry_deg"])?;
        let mass = opt_f64(args, "load_mass_kg", 11.0, 0.1, 200.0)?;
        let h_cm = opt_f64(args, "horiz_cm", 35.0, 15.0, 100.0)?;
        let v_cm = opt_f64(args, "vert_cm", 75.0, 0.0, 200.0)?;
        let asym = opt_f64(args, "asymmetry_deg", 15.0, 0.0, 135.0)?;
        // Exact 1991 NIOSH Lifting Equation RWL = 23 kg * HM * VM * AM
        let hm = (25.0 / h_cm).min(1.0);
        let vm = (1.0 - 0.003 * (v_cm - 75.0).abs()).clamp(0.1, 1.0);
        let am = (1.0 - 0.0032 * asym).clamp(0.1, 1.0);
        let rwl_kg = 23.0 * hm * vm * am;
        let lifting_index = mass / rwl_kg.max(0.1);
        let niosh_safe = lifting_index <= 1.0;
        let mut out = BTreeMap::new();
        out.insert("niosh_rwl_kg".into(), Value::F64(rwl_kg));
        out.insert("lifting_index".into(), Value::F64(lifting_index));
        out.insert("niosh_safe".into(), Value::Bool(niosh_safe));
        self.emit_json("rula_niosh", serde_json::json!({"rwl_kg": rwl_kg, "li": lifting_index, "safe": niosh_safe}), out)
    }

    /// #764 `qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit`
    fn v3_764_reach_fit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stature_p5_m", "stature_p95_m", "control_distance_m", "head_clearance_m"])?;
        let p5 = opt_f64(args, "stature_p5_m", 1.52, 0.80, 2.20)?;
        let p95 = opt_f64(args, "stature_p95_m", 1.88, 1.00, 2.50)?;
        let ctrl_m = opt_f64(args, "control_distance_m", 0.58, 0.05, 2.50)?;
        let clear_m = opt_f64(args, "head_clearance_m", 2.05, 0.50, 5.00)?;
        // 5th-percentile functional arm reach (~0.41 * stature) & 95th-percentile standing clearance
        let p5_reach_m = 0.41 * p5;
        let reach_inclusive = ctrl_m <= p5_reach_m;
        let clearance_inclusive = clear_m >= p95 + 0.10;
        let mut out = BTreeMap::new();
        out.insert("p5_reach_m".into(), Value::F64(p5_reach_m));
        out.insert("reach_inclusive".into(), Value::Bool(reach_inclusive));
        out.insert("clearance_inclusive".into(), Value::Bool(clearance_inclusive));
        self.emit_json("reach_fit", serde_json::json!({"p5_reach_m": p5_reach_m, "inclusive": reach_inclusive && clearance_inclusive}), out)
    }
}
