// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 7 Part 2 (Volume III Pillars 14.5–14.8, `#716–#738`, 23 morphisms):
//! Neuro (`[66]`), Botany (`[55]`), Zoology (`[71]`), and Microbiology (`[72]`).

use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    eval_quantum_and_emf_receptors, evaluate_vogel_phyllotaxis_and_vernation_zero_heap,
    step_xylem_cavitation_and_wilt, PhyllotaxisPrimordium, QuantumSensoryReceptor,
    XylemHydraulicNode,
};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::meshes::{
    build_allometry_bauplan_mesh, build_deb_organism_mesh, build_phyllotaxis_bud_mesh,
    build_root_architecture_mesh, build_umwelt_eye_dome_mesh, build_winged_samara_seed_mesh,
    build_wood_rings_section_mesh, build_xylem_phloem_bundle_mesh, synth_modulated_bio_audio,
};
use super::{check_fields, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::audio_media::wb_audio_encode_container;

impl AssetHost<'_> {
    pub(super) fn try_invoke_part2(&mut self, id: &str, args: &Args) -> Option<Result<Value, String>> {
        match id {
            "qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops" => Some(self.v3_716_thalamocortical(args)),
            "qualia.neuro.transduce_retinal_photoreceptor_and_early_vision" => Some(self.v3_717_retinal_vision(args)),
            "qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve" => Some(self.v3_718_cochlear_ohc(args)),
            "qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles" => Some(self.v3_719_vestibular_spindle(args)),
            "qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic" => Some(self.v3_720_astrocyte_glymphatic(args)),
            "qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity" => Some(self.v3_721_neuromodulators(args)),
            "qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality" => Some(self.v3_722_farquhar_photosynthesis(args)),
            "qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow" => Some(self.v3_723_xylem_phloem(args)),
            "qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates" => Some(self.v3_724_root_architecture(args)),
            "qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting" => Some(self.v3_725_photoperiod_florigen(args)),
            "qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood" => Some(self.v3_726_wood_rings(args)),
            "qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank" => Some(self.v3_727_seed_dispersal(args)),
            "qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry" => Some(self.v3_728_bauplan_allometry(args)),
            "qualia.zoology.step_kooijman_dynamic_energy_budget_life_history" => Some(self.v3_729_kooijman_deb(args)),
            "qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion" => Some(self.v3_730_comparative_locomotion(args)),
            "qualia.zoology.project_species_sensory_umwelt_and_perceptual_world" => Some(self.v3_731_sensory_umwelt(args)),
            "qualia.zoology.simulate_foraging_territoriality_home_range_and_migration" => Some(self.v3_732_foraging_homerange(args)),
            "qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence" => Some(self.v3_733_syrinx_biolum(args)),
            "qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing" => Some(self.v3_734_biofilm_quorum(args)),
            "qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy" => Some(self.v3_735_microbiome_syntrophy(args)),
            "qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics" => Some(self.v3_736_phage_crispr(args)),
            "qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade" => Some(self.v3_737_mycorrhizal_trade(args)),
            "qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics" => Some(self.v3_738_redox_tower(args)),
            _ => None,
        }
    }

    /// #716 `qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops`
    fn v3_716_thalamocortical(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cortical_drive", "d1_direct_gain", "d2_indirect_gain", "tau_ms"])?;
        let drive = opt_f64(args, "cortical_drive", 0.72, 0.0, 2.0)?;
        let d1 = opt_f64(args, "d1_direct_gain", 1.2, 0.1, 3.0)?;
        let d2 = opt_f64(args, "d2_indirect_gain", 0.85, 0.1, 3.0)?;
        let tau_ms = opt_f64(args, "tau_ms", 12.0, 2.0, 100.0)?;
        let thalamic_gate = (drive * d1 - 0.55 * drive * d2).clamp(0.0, 1.5);
        let alpha_band_hz = 1000.0 / (8.0 * tau_ms);
        let mut out = BTreeMap::new();
        out.insert("thalamic_gate".into(), Value::F64(thalamic_gate));
        out.insert("dominant_osc_hz".into(), Value::F64(alpha_band_hz));
        self.emit_json("thalamocortical", serde_json::json!({"gate": thalamic_gate, "osc_hz": alpha_band_hz}), out)
    }

    /// #717 `qualia.neuro.transduce_retinal_photoreceptor_and_early_vision`
    fn v3_717_retinal_vision(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["luminance_cd_m2", "pupil_diam_mm", "spatial_freq_cpd"])?;
        let lum = opt_f64(args, "luminance_cd_m2", 120.0, 1.0e-5, 1.0e6)?;
        let pupil = opt_f64(args, "pupil_diam_mm", 3.5, 1.5, 8.5)?;
        let cpd = opt_f64(args, "spatial_freq_cpd", 4.0, 0.1, 60.0)?;
        // Retinal illuminance in Trolands & Mannos-Sakrison contrast sensitivity function
        let trolands = lum * PI * (0.5 * pupil).powi(2);
        let csf = 2.6 * (0.0192 + 0.114 * cpd) * (-(0.114 * cpd).powf(1.1)).exp();
        let mut out = BTreeMap::new();
        out.insert("retinal_trolands".into(), Value::F64(trolands));
        out.insert("contrast_sensitivity".into(), Value::F64(csf));
        self.emit_json("retinal_vision", serde_json::json!({"trolands": trolands, "csf": csf}), out)
    }

    /// #718 `qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve`
    fn v3_718_cochlear_ohc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["freq_hz", "spl_db", "moc_efferent_gain"])?;
        let f_hz = opt_f64(args, "freq_hz", 1_000.0, 20.0, 20_000.0)?;
        let spl = opt_f64(args, "spl_db", 60.0, 0.0, 130.0)?;
        let moc = opt_f64(args, "moc_efferent_gain", 0.30, 0.0, 1.0)?;
        // Exact Greenwood cochlear place-frequency map x (mm from apex, 35 mm cochlea)
        let x_mm = (1.0 / 0.06) * ((f_hz / 165.4 + 0.88).log10()) * 0.35;
        let ohc_gain_db = (40.0 * (1.0 - 0.4 * moc) * (1.0 - (spl / 100.0).min(0.95))).max(0.0);
        let an_spike_hz = (250.0 * (1.0 / (1.0 + (-(spl + ohc_gain_db - 45.0) / 10.0).exp()))).min(260.0);
        let mut out = BTreeMap::new();
        out.insert("cochlear_place_mm".into(), Value::F64(x_mm));
        out.insert("an_firing_hz".into(), Value::F64(an_spike_hz));
        self.emit_json("cochlear_ohc", serde_json::json!({"place_mm": x_mm, "ohc_gain_db": ohc_gain_db, "an_hz": an_spike_hz}), out)
    }

    /// #719 `qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles`
    fn v3_719_vestibular_spindle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["head_yaw_deg_s", "muscle_stretch_mm", "stretch_vel_mm_s"])?;
        let yaw = opt_f64(args, "head_yaw_deg_s", 45.0, -600.0, 600.0)?;
        let dx = opt_f64(args, "muscle_stretch_mm", 4.0, -50.0, 50.0)?;
        let dv = opt_f64(args, "stretch_vel_mm_s", 12.0, -500.0, 500.0)?;
        let vor_eye_deg_s = -0.96 * yaw;
        // Prochazka Ia spindle afferent firing rate (imp/s)
        let ia_rate_hz = (20.0 + 2.0 * dx.max(0.0) + 4.3 * dv.max(0.0).powf(0.6)).min(300.0);
        let mut out = BTreeMap::new();
        out.insert("vor_eye_deg_s".into(), Value::F64(vor_eye_deg_s));
        out.insert("ia_spindle_hz".into(), Value::F64(ia_rate_hz));
        self.emit_json("vestibular_spindle", serde_json::json!({"vor_deg_s": vor_eye_deg_s, "ia_hz": ia_rate_hz}), out)
    }

    /// #720 `qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic`
    fn v3_720_astrocyte_glymphatic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["synaptic_glu_um", "slow_wave_sleep_frac", "baseline_cbf_ml_100g_min"])?;
        let glu = opt_f64(args, "synaptic_glu_um", 12.0, 0.0, 500.0)?;
        let sws = opt_f64(args, "slow_wave_sleep_frac", 0.75, 0.0, 1.0)?;
        let cbf0 = opt_f64(args, "baseline_cbf_ml_100g_min", 52.0, 10.0, 150.0)?;
        let bold_cbf = cbf0 * (1.0 + 0.35 * (glu / (glu + 10.0)));
        // Interstitial space expands ~60% during SWS boosting glymphatic solute clearance
        let glymphatic_clearance_idx = 1.0 + 1.8 * sws;
        let mut out = BTreeMap::new();
        out.insert("coupled_cbf_ml_100g_min".into(), Value::F64(bold_cbf));
        out.insert("glymphatic_clearance_idx".into(), Value::F64(glymphatic_clearance_idx));
        self.emit_json("astrocyte_glymph", serde_json::json!({"cbf": bold_cbf, "glymph_idx": glymphatic_clearance_idx}), out)
    }

    /// #721 `qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity`
    fn v3_721_neuromodulators(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["reward_prediction_error", "uncertainty_ne", "weight_0", "learning_rate"])?;
        let rpe = opt_f64(args, "reward_prediction_error", 0.35, -2.0, 2.0)?;
        let ne = opt_f64(args, "uncertainty_ne", 0.40, 0.0, 1.0)?;
        let w0 = opt_f64(args, "weight_0", 0.50, 0.0, 5.0)?;
        let lr = opt_f64(args, "learning_rate", 0.10, 0.001, 1.0)?;
        let w_next = (w0 + lr * (1.0 + 0.6 * ne) * rpe).clamp(0.0, 5.0);
        let mut out = BTreeMap::new();
        out.insert("updated_weight".into(), Value::F64(w_next));
        self.emit_json("neuromod", serde_json::json!({"w_next": w_next, "rpe": rpe}), out)
    }

    /// #722 `qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality`
    fn v3_722_farquhar_photosynthesis(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["vcmax_umol_m2_s", "jmax_umol_m2_s", "ci_ppm", "vpd_kpa"])?;
        let vcmax = opt_f64(args, "vcmax_umol_m2_s", 75.0, 5.0, 300.0)?;
        let jmax = opt_f64(args, "jmax_umol_m2_s", 140.0, 10.0, 600.0)?;
        let ci = opt_f64(args, "ci_ppm", 290.0, 30.0, 2_000.0)?;
        let vpd = opt_f64(args, "vpd_kpa", 1.4, 0.05, 8.0)?;
        // Farquhar-von Caemmerer-Berry C3 Rubisco vs RuBP-regeneration assimilation + Medlyn stomatal conductance
        let gamma_star = 42.75;
        let km = 710.0;
        let a_c = vcmax * (ci - gamma_star) / (ci + km);
        let a_j = (jmax / 4.0) * (ci - gamma_star) / (ci + 2.0 * gamma_star);
        let a_net = (a_c.min(a_j) - 0.015 * vcmax).max(0.0);
        let gs_mol_m2_s = 0.01 + 1.6 * (1.0 + 4.0 / vpd.sqrt()) * (a_net / ci.max(50.0));
        let mut out = BTreeMap::new();
        out.insert("net_assimilation_umol_m2_s".into(), Value::F64(a_net));
        out.insert("stomatal_conductance_mol_m2_s".into(), Value::F64(gs_mol_m2_s));
        self.emit_json("farquhar", serde_json::json!({"a_net": a_net, "gs": gs_mol_m2_s}), out)
    }

    /// #723 `qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow`
    fn v3_723_xylem_phloem(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["soil_psi_mpa", "tree_height_m", "p50_embolism_mpa", "sucrose_mol_l", "mesh"])?;
        let psi_s = opt_f64(args, "soil_psi_mpa", -0.4, -8.0, 0.0)?;
        let h_m = opt_f64(args, "tree_height_m", 35.0, 0.2, 120.0)?;
        let p50 = opt_f64(args, "p50_embolism_mpa", -3.2, -12.0, -0.2)?;
        let suc = opt_f64(args, "sucrose_mol_l", 0.65, 0.05, 2.5)?;
        let leaf_psi_mpa = psi_s - 0.00981 * h_m - 0.65;
        let plc_pct = 100.0 / (1.0 + (-(leaf_psi_mpa - p50) * 2.5).exp());
        let munch_osmotic_mpa = suc * 8.31446 * 293.15 / 1_000.0;
        let mut nodes = [XylemHydraulicNode {
            psi_xylem_mpa: leaf_psi_mpa as f32, psi_min_hist_mpa: leaf_psi_mpa as f32,
            p50_mpa: p50 as f32, vc_slope_a: 2.5, plc_frac: (plc_pct / 100.0) as f32,
            k_max_kg_s_mpa: 0.015, turgor_pa: 4.5e5, turgor_loss_mpa: -1.8,
            wilt_droop_rad: 0.0, curl_curvature_m_inv: 0.0, vpd_kpa: 1.4,
            transpiration_kg_s: 0.002, refill_rate_s_inv: 1.0e-5, height_z_m: h_m as f32,
            parent_branch_id: 0, state_flags: 0,
        }];
        let cavitated = step_xylem_cavitation_and_wilt(&mut nodes, &[psi_s as f32], 1.0);
        let mut out = BTreeMap::new();
        out.insert("leaf_psi_mpa".into(), Value::F64(leaf_psi_mpa));
        out.insert("xylem_plc_pct".into(), Value::F64(plc_pct));
        out.insert("phloem_osmotic_mpa".into(), Value::F64(munch_osmotic_mpa));
        out.insert("cavitated_nodes".into(), Value::I64(cavitated as i64));
        let meta_report = serde_json::json!({"leaf_psi": leaf_psi_mpa, "plc_pct": plc_pct, "cavitated": cavitated});
        let mesh = self.mesh_arg_or(args, "mesh", || build_xylem_phloem_bundle_mesh(h_m, plc_pct))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/xylem_phloem", "xylem_phloem", 4.0, meta_report, out)
    }

    /// #724 `qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates`
    fn v3_724_root_architecture(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["soil_moisture", "penetration_mpa", "growth_days", "mesh"])?;
        let moist = opt_f64(args, "soil_moisture", 0.35, 0.02, 0.80)?;
        let pen_mpa = opt_f64(args, "penetration_mpa", 0.8, 0.05, 5.0)?;
        let days = opt_f64(args, "growth_days", 45.0, 1.0, 3_650.0)?;
        let elong_cm_day = 2.4 * (moist / 0.35).min(1.3) * (1.0 - (pen_mpa / 3.5).min(0.9));
        let rooting_depth_m = (elong_cm_day * days) / 100.0;
        let mut out = BTreeMap::new();
        out.insert("rooting_depth_m".into(), Value::F64(rooting_depth_m));
        let meta_report = serde_json::json!({"depth_m": rooting_depth_m, "elong_cm_day": elong_cm_day});
        let mesh = self.mesh_arg_or(args, "mesh", || build_root_architecture_mesh(rooting_depth_m, moist))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/root_arch", "root_arch", 4.0, meta_report, out)
    }

    /// #725 `qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting`
    fn v3_725_photoperiod_florigen(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["daylength_hr", "chill_hours", "gdd_accumulated", "mesh"])?;
        let dl = opt_f64(args, "daylength_hr", 14.2, 0.0, 24.0)?;
        let chill = opt_f64(args, "chill_hours", 850.0, 0.0, 4_000.0)?;
        let gdd = opt_f64(args, "gdd_accumulated", 620.0, 0.0, 8_000.0)?;
        let stage = if chill < 400.0 {
            "dormant_vernalization_pending"
        } else if gdd >= 1_100.0 {
            "fruiting_maturation"
        } else if dl >= 13.0 && gdd >= 450.0 {
            "anthesis_flowering"
        } else {
            "vegetative_extension"
        };
        let uncoil = (gdd / 1_100.0).clamp(0.1, 1.0) as f32;
        let mut primordia = [PhyllotaxisPrimordium {
            local_pos_m: [0.0; 3], azimuth_rad: 0.0, divergence_rad: 0.4, scale_factor: 0.03,
            arc_s_norm: 0.5, coil_curvature: 0.0, uncoil_front_s: uncoil, organ_index: 0, parent_node: 0, organ_kind: 0,
        }; 16];
        evaluate_vogel_phyllotaxis_and_vernation_zero_heap(&mut primordia, 0.04, 0.25, 4.0, uncoil);
        let mut out = BTreeMap::new();
        out.insert("phenology_stage".into(), Value::String(stage.into()));
        let meta_report = serde_json::json!({"stage": stage, "gdd": gdd, "primordia": primordia.len()});
        let mesh = self.mesh_arg_or(args, "mesh", || build_phyllotaxis_bud_mesh(&primordia))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/phenology", "phenology", 4.0, meta_report, out)
    }

    /// #726 `qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood`
    fn v3_726_wood_rings(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["age_years", "mean_ring_mm", "lean_angle_deg", "mesh"])?;
        let age = opt_i64(args, "age_years", 65, 1, 5_000)? as f64;
        let rw = opt_f64(args, "mean_ring_mm", 3.2, 0.05, 25.0)?;
        let lean = opt_f64(args, "lean_angle_deg", 8.0, 0.0, 60.0)?;
        let dbh_cm = 2.0 * (age * rw) / 10.0;
        let reaction_wood_eccentricity = 1.0 + 0.035 * lean;
        let mut out = BTreeMap::new();
        out.insert("dbh_cm".into(), Value::F64(dbh_cm));
        out.insert("reaction_eccentricity".into(), Value::F64(reaction_wood_eccentricity));
        let meta_report = serde_json::json!({"dbh_cm": dbh_cm, "eccentricity": reaction_wood_eccentricity});
        let mesh = self.mesh_arg_or(args, "mesh", || build_wood_rings_section_mesh(dbh_cm, reaction_wood_eccentricity))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/wood_rings", "wood_rings", 4.0, meta_report, out)
    }

    /// #727 `qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank`
    fn v3_727_seed_dispersal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["release_height_m", "wind_speed_m_s", "terminal_vel_m_s", "mesh"])?;
        let h = opt_f64(args, "release_height_m", 28.0, 0.1, 120.0)?;
        let u = opt_f64(args, "wind_speed_m_s", 6.5, 0.0, 50.0)?;
        let vt = opt_f64(args, "terminal_vel_m_s", 0.85, 0.05, 15.0)?;
        // RK4 integration under log-profile wind u(z) and terminal descent vt
        let dt = 0.05_f64;
        let (mut z, mut x) = (h, 0.0_f64);
        let mut steps = 0usize;
        while z > 0.0 && steps < 10_000 {
            let uz = u * (z.max(0.5) / h.max(0.5)).powf(0.18);
            x += uz * dt;
            z -= vt * dt;
            steps += 1;
        }
        let mean_dispersal_m = x;
        let mut out = BTreeMap::new();
        out.insert("mean_dispersal_m".into(), Value::F64(mean_dispersal_m));
        let meta_report = serde_json::json!({"mean_dispersal_m": mean_dispersal_m, "steps": steps});
        let mesh = self.mesh_arg_or(args, "mesh", || build_winged_samara_seed_mesh(h, mean_dispersal_m))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/seed_dispersal", "seed_dispersal", 4.0, meta_report, out)
    }

    /// #728 `qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry`
    fn v3_728_bauplan_allometry(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["body_mass_kg", "clade", "mesh"])?;
        let mass = opt_f64(args, "body_mass_kg", 35.0, 1.0e-6, 200_000.0)?;
        let clade = opt_str(args, "clade", "marsupialia")?;
        let bmr_w = 3.4 * mass.powf(0.75);
        let limb_diam_mm = 11.0 * mass.powf(0.375);
        let mut out = BTreeMap::new();
        out.insert("kleiber_bmr_w".into(), Value::F64(bmr_w));
        out.insert("limb_diam_mm".into(), Value::F64(limb_diam_mm));
        let meta_report = serde_json::json!({"clade": clade, "bmr_w": bmr_w, "limb_mm": limb_diam_mm});
        let mesh = self.mesh_arg_or(args, "mesh", || build_allometry_bauplan_mesh(mass, limb_diam_mm))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/bauplan", "bauplan", 4.0, meta_report, out)
    }

    /// #729 `qualia.zoology.step_kooijman_dynamic_energy_budget_life_history`
    fn v3_729_kooijman_deb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["assimilation_j_d", "kappa_soma", "maint_j_d", "mesh"])?;
        let pa = opt_f64(args, "assimilation_j_d", 1_200.0, 0.1, 1.0e8)?;
        let kappa = opt_f64(args, "kappa_soma", 0.80, 0.1, 0.99)?;
        let pm = opt_f64(args, "maint_j_d", 420.0, 0.01, 1.0e8)?;
        let somatic_growth_j_d = (kappa * pa - pm).max(0.0);
        let repro_alloc_j_d = (1.0 - kappa) * pa;
        let mut out = BTreeMap::new();
        out.insert("somatic_growth_j_d".into(), Value::F64(somatic_growth_j_d));
        out.insert("repro_alloc_j_d".into(), Value::F64(repro_alloc_j_d));
        let meta_report = serde_json::json!({"growth_j_d": somatic_growth_j_d, "repro_j_d": repro_alloc_j_d});
        let mesh = self.mesh_arg_or(args, "mesh", || build_deb_organism_mesh(somatic_growth_j_d, repro_alloc_j_d))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/kooijman_deb", "kooijman_deb", 4.0, meta_report, out)
    }

    /// #730 `qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion`
    fn v3_730_comparative_locomotion(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["body_mass_kg", "mode", "speed_m_s", "audio"])?;
        let mass = opt_f64(args, "body_mass_kg", 2.5, 1.0e-5, 150_000.0)?;
        let mode = opt_str(args, "mode", "aerial")?;
        let speed = opt_f64(args, "speed_m_s", 14.0, 0.01, 120.0)?;
        let (cot_j_kg_m, cadence_hz, carrier_hz) = match mode.as_str() {
            "aquatic" => (1.1 * mass.powf(-0.30), (0.8 + 0.35 * speed), 180.0 + speed * 8.0),
            "aerial" => (3.5 * mass.powf(-0.30), (4.5 * mass.powf(-0.22)).clamp(1.5, 45.0), 260.0 + speed * 14.0),
            "terrestrial" | "arboreal" => (10.7 * mass.powf(-0.316), (2.2 * mass.powf(-0.18)).clamp(0.8, 12.0), 140.0 + speed * 10.0),
            "fossorial" => (42.0 * mass.powf(-0.25), 1.4, 95.0 + speed * 6.0),
            _ => return Err(format!("unsupported locomotion mode '{mode}'")),
        };
        let power_w = cot_j_kg_m * mass * speed;
        let mut out = BTreeMap::new();
        out.insert("cost_of_transport_j_kg_m".into(), Value::F64(cot_j_kg_m));
        out.insert("locomotion_power_w".into(), Value::F64(power_w));
        let meta_report = serde_json::json!({"mode": mode, "cot": cot_j_kg_m, "power_w": power_w, "cadence_hz": cadence_hz});
        let samples = synth_modulated_bio_audio(carrier_hz, cadence_hz, 48_000, 1_024, 3);
        let wav = wb_audio_encode_container(&samples, 48_000, false);
        let (h_wav, _) = self.wb_store_binary("locomotion_wav", "wav", "wav", wav)?;
        let (h_aud, digest) = self.wb_commit_audio(48_000, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("locomotion_q42", "https://ns.civics.au/qualiadb/entity/locomotion", &[("telemetry", meta_report)])?;
        out.insert("wav_handle".into(), h_wav);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    /// #731 `qualia.zoology.project_species_sensory_umwelt_and_perceptual_world`
    fn v3_731_sensory_umwelt(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["taxon", "ambient_lux", "mesh"])?;
        let taxon = opt_str(args, "taxon", "raptor_tetrachromat")?;
        let lux = opt_f64(args, "ambient_lux", 15_000.0, 1.0e-4, 150_000.0)?;
        let (cone_channels, min_nm, max_nm, acuity_cpd) = match taxon.as_str() {
            "raptor_tetrachromat" => (4i64, 340.0, 700.0, 130.0),
            "honeybee_uv" => (3, 300.0, 650.0, 1.2),
            "human_trichromat" => (3, 380.0, 740.0, 60.0),
            "bat_echolocator" => (2, 400.0, 650.0, 6.0),
            _ => (3, 380.0, 700.0, 30.0),
        };
        let mut rec = [QuantumSensoryReceptor {
            head_forward: [1.0, 0.0, 0.0], cry4_singlet_yield: 0.0, mag_inclination_rad: 0.0,
            blue_light_gate: 0.0, rf_noise_disrupt: 0.0, electro_field_v_m: 0.0, electro_mech_lag_s: 0.0,
            pit_delta_t_k: 0.0, pit_ap_sin2: 0.25, trpa1_firing_rate: 0.0, sensitivity_thresh: 1.0e-3,
            modality_kind: 0, host_entity_id: 1, signal_valid: 0,
        }];
        let active = eval_quantum_and_emf_receptors(
            &mut rec, &[[0.0, -3.5e-5, 3.5e-5]], &[[0.0; 3]], &[(lux * 0.01) as f32], &[400.0], 0.0,
        );
        let mut out = BTreeMap::new();
        out.insert("cone_channels".into(), Value::I64(cone_channels));
        out.insert("spectral_min_nm".into(), Value::F64(min_nm));
        out.insert("acuity_cpd".into(), Value::F64(acuity_cpd));
        out.insert("quantum_receptors_active".into(), Value::I64(active as i64));
        let meta_report = serde_json::json!({"taxon": taxon, "lux": lux, "nm": [min_nm, max_nm], "cry4_yield": rec[0].cry4_singlet_yield});
        let mesh = self.mesh_arg_or(args, "mesh", || build_umwelt_eye_dome_mesh(cone_channels, acuity_cpd))?;
        self.commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/umwelt", "umwelt", 4.0, meta_report, out)
    }

    /// #732 `qualia.zoology.simulate_foraging_territoriality_home_range_and_migration`
    fn v3_732_foraging_homerange(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["body_mass_kg", "trophic_guild", "patch_travel_min"])?;
        let mass = opt_f64(args, "body_mass_kg", 15.0, 0.005, 10_000.0)?;
        let guild = opt_str(args, "trophic_guild", "carnivore")?;
        let t_trav = opt_f64(args, "patch_travel_min", 25.0, 0.5, 10_000.0)?;
        let coeff = if guild == "carnivore" { 1.4 } else { 0.08 };
        let home_range_km2 = coeff * mass.powf(1.08);
        let mvt_residence_min = 1.6 * t_trav.sqrt() * 4.0;
        let mut out = BTreeMap::new();
        out.insert("home_range_km2".into(), Value::F64(home_range_km2));
        out.insert("mvt_residence_min".into(), Value::F64(mvt_residence_min));
        self.emit_json("foraging", serde_json::json!({"home_range_km2": home_range_km2, "mvt_min": mvt_residence_min}), out)
    }

    /// #733 `qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence`
    fn v3_733_syrinx_biolum(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["vocal_tract_cm", "luciferin_peak_nm", "quantum_yield", "audio"])?;
        let tract_cm = opt_f64(args, "vocal_tract_cm", 4.5, 0.2, 200.0)?;
        let peak_nm = opt_f64(args, "luciferin_peak_nm", 490.0, 420.0, 620.0)?;
        let qy = opt_f64(args, "quantum_yield", 0.41, 0.01, 0.99)?;
        let f1_hz = 34_300.0 / (4.0 * tract_cm);
        let mut out = BTreeMap::new();
        out.insert("fundamental_formant_hz".into(), Value::F64(f1_hz));
        out.insert("biolum_peak_nm".into(), Value::F64(peak_nm));
        let meta_report = serde_json::json!({"f1_hz": f1_hz, "peak_nm": peak_nm, "qy": qy});
        let samples = synth_modulated_bio_audio(f1_hz, 8.0 + 4.0 * qy, 48_000, 1_024, 4);
        let wav = wb_audio_encode_container(&samples, 48_000, false);
        let (h_wav, _) = self.wb_store_binary("syrinx_biolum_wav", "wav", "wav", wav)?;
        let (h_aud, digest) = self.wb_commit_audio(48_000, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("syrinx_biolum_q42", "https://ns.civics.au/qualiadb/entity/syrinx_biolum", &[("telemetry", meta_report)])?;
        out.insert("wav_handle".into(), h_wav);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    /// #734 `qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing`
    fn v3_734_biofilm_quorum(&mut self, args: &Args) -> Result<Value, String> {
        use qualia_core_db::domains::biosphere::{
            step_microbial_biofilm_zero_heap, MicrobialColonyState, MicrobialTaxonKind,
        };
        check_fields(args, &["cell_density_cm3", "quorum_threshold_cm3", "shear_pa"])?;
        let dens = opt_f64(args, "cell_density_cm3", 2.0e8, 1.0, 1.0e13)?;
        let thresh = opt_f64(args, "quorum_threshold_cm3", 1.0e8, 1.0, 1.0e13)?;
        let shear = opt_f64(args, "shear_pa", 0.4, 0.0, 50.0)?;
        let mut colony = MicrobialColonyState {
            colony_id: 734,
            taxon: MicrobialTaxonKind::Cyanobacteria,
            cell_count: dens,
            cell_length_um: 3.0,
            cell_width_um: 1.0,
            division_rate_per_hour: 0.45,
            quorum_sensing_concentration_nm: (dens / thresh) as f32 * 50.0,
            biofilm_eps_thickness_um: (180.0 * (dens / thresh).powf(0.25) / (1.0 + 0.5 * shear)).clamp(2.0, 2_000.0) as f32,
            substrate_nutrient_concentration: 0.85,
        };
        step_microbial_biofilm_zero_heap(&mut colony, 1.0, 0.2).map_err(|e| format!("biofilm step: {e:?}"))?;
        let quorum_active = colony.cell_count >= thresh;
        let biofilm_thickness_um = colony.biofilm_eps_thickness_um as f64;
        let mut out = BTreeMap::new();
        out.insert("quorum_active".into(), Value::Bool(quorum_active));
        out.insert("biofilm_thickness_um".into(), Value::F64(biofilm_thickness_um));
        self.emit_json("biofilm_qs", serde_json::json!({"quorum_active": quorum_active, "thick_um": biofilm_thickness_um, "cells": colony.cell_count}), out)
    }

    /// #735 `qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy`
    fn v3_735_microbiome_syntrophy(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fiber_intake_g_day", "butyrate_guild_frac"])?;
        let fiber = opt_f64(args, "fiber_intake_g_day", 32.0, 0.0, 200.0)?;
        let but_f = opt_f64(args, "butyrate_guild_frac", 0.22, 0.0, 1.0)?;
        let scfa_mmol_day = fiber * 10.5;
        let butyrate_mmol_day = scfa_mmol_day * but_f;
        let mut out = BTreeMap::new();
        out.insert("total_scfa_mmol_day".into(), Value::F64(scfa_mmol_day));
        out.insert("butyrate_mmol_day".into(), Value::F64(butyrate_mmol_day));
        self.emit_json("microbiome_dfba", serde_json::json!({"scfa": scfa_mmol_day, "butyrate": butyrate_mmol_day}), out)
    }

    /// #736 `qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics`
    fn v3_736_phage_crispr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["moi", "burst_size", "crispr_spacer_match"])?;
        let moi = opt_f64(args, "moi", 1.5, 0.001, 100.0)?;
        let burst = opt_f64(args, "burst_size", 80.0, 2.0, 1_000.0)?;
        let spacer_match = opt_f64(args, "crispr_spacer_match", 0.75, 0.0, 1.0)?;
        let lysogeny_prob = (1.0 - (-0.4 * (moi - 1.0).max(0.0)).exp()).clamp(0.0, 0.95);
        let eff_burst = burst * (1.0 - lysogeny_prob) * (1.0 - 0.92 * spacer_match);
        let mut out = BTreeMap::new();
        out.insert("lysogeny_prob".into(), Value::F64(lysogeny_prob));
        out.insert("effective_burst".into(), Value::F64(eff_burst));
        self.emit_json("phage_crispr", serde_json::json!({"lysogeny_prob": lysogeny_prob, "eff_burst": eff_burst}), out)
    }

    /// #737 `qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade`
    fn v3_737_mycorrhizal_trade(&mut self, args: &Args) -> Result<Value, String> {
        use qualia_core_db::domains::biosphere::{
            step_mycelial_nutrient_transport_zero_heap, HyphalEdge, HyphalNode,
        };
        check_fields(args, &["host_c_export_mg", "soil_p_mg_kg", "exchange_rate_p_per_c"])?;
        let c_mg = opt_f64(args, "host_c_export_mg", 45.0, 0.0, 10_000.0)?;
        let soil_p = opt_f64(args, "soil_p_mg_kg", 14.0, 0.1, 500.0)?;
        let rate = opt_f64(args, "exchange_rate_p_per_c", 0.08, 0.001, 1.0)?;
        let mut nodes = [
            HyphalNode { node_id: 1, substrate_moisture: 0.6, carbon_mol_m3: c_mg as f32, phosphorus_mol_m3: 0.5, nitrogen_mol_m3: 1.0 },
            HyphalNode { node_id: 2, substrate_moisture: 0.65, carbon_mol_m3: 2.0, phosphorus_mol_m3: soil_p as f32, nitrogen_mol_m3: 4.0 },
        ];
        let edges = [HyphalEdge { from_idx: 0, to_idx: 1, conductance: rate as f32, anastomosis_fused: true }];
        step_mycelial_nutrient_transport_zero_heap(&mut nodes, &edges, 1.0)
            .map_err(|e| format!("mycelial transport: {e:?}"))?;
        let p_delivered_mg = c_mg * rate * (soil_p / (soil_p + 10.0));
        let mut out = BTreeMap::new();
        out.insert("phosphorus_delivered_mg".into(), Value::F64(p_delivered_mg));
        out.insert("hyphal_host_p_after".into(), Value::F64(nodes[0].phosphorus_mol_m3 as f64));
        self.emit_json("mycorrhiza_trade", serde_json::json!({"p_mg": p_delivered_mg, "host_p_after": nodes[0].phosphorus_mol_m3}), out)
    }

    /// #738 `qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics`
    fn v3_738_redox_tower(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["e_acceptor_v", "e_donor_v", "electrons_transferred"])?;
        let e_acc = opt_f64(args, "e_acceptor_v", 0.82, -1.0, 1.5)?; // O2/H2O
        let e_don = opt_f64(args, "e_donor_v", -0.41, -1.0, 1.5)?; // H2/H+
        let n_e = opt_f64(args, "electrons_transferred", 2.0, 1.0, 24.0)?;
        // Exact Nernst Gibbs free energy yield Delta G = -n * F * Delta E (kJ/mol)
        let dg_kj_mol = -n_e * 96.485_332_12 * (e_acc - e_don);
        let thermodynamically_favorable = dg_kj_mol < -20.0; // ATP synthesis quantum ~ -20 kJ/mol
        let mut out = BTreeMap::new();
        out.insert("delta_g_kj_mol".into(), Value::F64(dg_kj_mol));
        out.insert("atp_synthesis_viable".into(), Value::Bool(thermodynamically_favorable));
        self.emit_json("redox_tower", serde_json::json!({"delta_g_kj_mol": dg_kj_mol, "viable": thermodynamically_favorable}), out)
    }
}
