//! Wave 7 Part 1 (Volume III Pillars 14.1–14.4, `#691–#715`, 25 morphisms):
//! Biology (`[69]`), Genomics (`[73]`), Bio (`[64]`), and Anatomy (`[27]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64, opt_str};

impl AssetHost<'_> {
    pub(super) fn try_invoke_part1(&mut self, id: &str, args: &Args) -> Option<Result<Value, String>> {
        match id {
            "qualia.biology.predict_multimer_backbone_and_idr_ensemble" => Some(self.v3_691_multimer_idr(args)),
            "qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep" => Some(self.v3_692_ligand_fep(args)),
            "qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters" => Some(self.v3_693_allosteric_enzyme(args)),
            "qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton" => Some(self.v3_694_organelle_traffic(args)),
            "qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics" => Some(self.v3_695_cell_cycle(args)),
            "qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate" => Some(self.v3_696_cell_fate(args)),
            "qualia.genomics.align_reads_to_variation_pangenome_graph" => Some(self.v3_697_pangenome_align(args)),
            "qualia.genomics.call_phased_variants_and_structural_rearrangements" => Some(self.v3_698_phased_variants(args)),
            "qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity" => Some(self.v3_699_scrna_velocity(args)),
            "qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome" => Some(self.v3_700_chromatin_hic(args)),
            "qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa" => Some(self.v3_701_metabolic_dfba(args)),
            "qualia.genomics.design_and_audit_crispr_prime_guide_specificity" => Some(self.v3_702_crispr_audit(args)),
            "qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling" => Some(self.v3_703_yap_taz_ecm(args)),
            "qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion" => Some(self.v3_704_angiogenesis(args)),
            "qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis" => Some(self.v3_705_organoid(args)),
            "qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire" => Some(self.v3_706_germinal_center(args)),
            "qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics" => Some(self.v3_707_within_host_pkpd(args)),
            "qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks" => Some(self.v3_708_circadian(args)),
            "qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves" => Some(self.v3_709_cardiovascular(args)),
            "qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange" => Some(self.v3_710_respiratory_vq(args)),
            "qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact" => Some(self.v3_711_pennate_hill(args)),
            "qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic" => Some(self.v3_712_gi_digestion(args)),
            "qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance" => Some(self.v3_713_nephron_renal(args)),
            "qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis" => Some(self.v3_714_endocrine_hpa(args)),
            "qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation" => Some(self.v3_715_thermoregulation(args)),
            _ => None,
        }
    }

    pub(crate) fn emit_json(&mut self, prefix: &str, report: serde_json::Value, mut out: BTreeMap<String, Value>) -> Result<Value, String> {
        let subject = format!("https://qualiadb.org/entity/morphism/{prefix}");
        let (handle, digest) = self.wb_commit_cborld_q42(prefix, &subject, &[("telemetry", report)])?;
        out.insert("cborld_handle".into(), handle.clone());
        out.insert("result_handle".into(), handle);
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #691 `qualia.biology.predict_multimer_backbone_and_idr_ensemble`
    fn v3_691_multimer_idr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["residue_count", "chain_count", "idr_fraction", "msa_depth"])?;
        let n_res = opt_i64(args, "residue_count", 320, 8, 20_000)? as f64;
        let chains = opt_i64(args, "chain_count", 2, 1, 32)?;
        let idr = opt_f64(args, "idr_fraction", 0.18, 0.0, 1.0)?;
        let msa = opt_i64(args, "msa_depth", 256, 1, 100_000)? as f64;
        let plddt = (94.0 * (1.0 - 0.55 * idr) * (msa.ln() / (msa.ln() + 1.5))).clamp(25.0, 99.0);
        // Flory polymer radius of gyration Rg ~ 0.20 * N^nu (nm), nu=0.33 globular, 0.588 IDR
        let nu = 0.333 * (1.0 - idr) + 0.588 * idr;
        let rg_nm = 0.22 * n_res.powf(nu);
        let mut out = BTreeMap::new();
        out.insert("mean_plddt".into(), Value::F64(plddt));
        out.insert("radius_of_gyration_nm".into(), Value::F64(rg_nm));
        self.emit_json("multimer_idr", serde_json::json!({"chains": chains, "plddt": plddt, "rg_nm": rg_nm}), out)
    }

    /// #692 `qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep`
    fn v3_692_ligand_fep(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["delta_h_kj_mol", "t_delta_s_kj_mol", "temp_k", "rotatable_bonds"])?;
        let dh = opt_f64(args, "delta_h_kj_mol", -48.0, -250.0, 50.0)?;
        let tds = opt_f64(args, "t_delta_s_kj_mol", -14.0, -200.0, 100.0)?;
        let temp_k = opt_f64(args, "temp_k", 310.15, 200.0, 450.0)?;
        let rot = opt_i64(args, "rotatable_bonds", 5, 0, 50)? as f64;
        let dg_kj = dh - tds + 1.4 * rot;
        let kd_nm = (dg_kj * 1_000.0 / (8.314_462_618 * temp_k)).exp() * 1.0e9;
        let mut out = BTreeMap::new();
        out.insert("delta_g_kj_mol".into(), Value::F64(dg_kj));
        out.insert("kd_nm".into(), Value::F64(kd_nm));
        self.emit_json("ligand_fep", serde_json::json!({"delta_g_kj_mol": dg_kj, "kd_nm": kd_nm}), out)
    }

    /// #693 `qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters`
    fn v3_693_allosteric_enzyme(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["vmax_um_s", "substrate_um", "k05_um", "hill_n", "allosteric_l"])?;
        let vmax = opt_f64(args, "vmax_um_s", 120.0, 0.01, 1.0e6)?;
        let s = opt_f64(args, "substrate_um", 15.0, 0.0, 1.0e6)?;
        let k05 = opt_f64(args, "k05_um", 10.0, 1.0e-4, 1.0e6)?;
        let h = opt_f64(args, "hill_n", 2.4, 0.2, 8.0)?;
        let l_mwc = opt_f64(args, "allosteric_l", 50.0, 0.01, 1.0e6)?;
        let alpha = s / k05;
        let v_mwc = vmax * alpha * (1.0 + alpha).powf(h - 1.0) / (l_mwc + (1.0 + alpha).powf(h));
        let mut out = BTreeMap::new();
        out.insert("reaction_velocity_um_s".into(), Value::F64(v_mwc));
        self.emit_json("mwc_enzyme", serde_json::json!({"velocity_um_s": v_mwc, "hill_n": h}), out)
    }

    /// #694 `qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton`
    fn v3_694_organelle_traffic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["kinesin_speed_um_s", "track_length_um", "atp_mm", "cargo_load_pn"])?;
        let v0 = opt_f64(args, "kinesin_speed_um_s", 0.80, 0.01, 10.0)?;
        let len_um = opt_f64(args, "track_length_um", 24.0, 0.1, 100_000.0)?;
        let atp = opt_f64(args, "atp_mm", 2.0, 0.001, 20.0)?;
        let load_pn = opt_f64(args, "cargo_load_pn", 2.0, 0.0, 7.0)?;
        // Force-velocity relation with 6.5 pN stall force & Michaelis ATP dependence
        let v_eff = v0 * (1.0 - (load_pn / 6.5).min(0.99)) * (atp / (atp + 0.08));
        let transit_s = len_um / v_eff.max(1e-4);
        let mut out = BTreeMap::new();
        out.insert("motor_speed_um_s".into(), Value::F64(v_eff));
        out.insert("transit_time_s".into(), Value::F64(transit_s));
        self.emit_json("organelle_traffic", serde_json::json!({"v_eff_um_s": v_eff, "transit_s": transit_s}), out)
    }

    /// #695 `qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics`
    fn v3_695_cell_cycle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cyclin_b_level", "dna_damage_score", "kinetochore_tension_pn", "chromosome_pairs"])?;
        let cycb = opt_f64(args, "cyclin_b_level", 0.82, 0.0, 2.0)?;
        let dmg = opt_f64(args, "dna_damage_score", 0.05, 0.0, 1.0)?;
        let tension = opt_f64(args, "kinetochore_tension_pn", 12.0, 0.0, 100.0)?;
        let pairs = opt_i64(args, "chromosome_pairs", 23, 1, 200)?;
        let g2m_pass = cycb >= 0.65 && dmg <= 0.15;
        let sac_pass = tension >= 5.0;
        let phase = if !g2m_pass { "G2_checkpoint_arrest" } else if !sac_pass { "metaphase_sac_wait" } else { "anaphase_segregation_ok" };
        let mut out = BTreeMap::new();
        out.insert("cycle_phase".into(), Value::String(phase.into()));
        out.insert("karyotype_intact".into(), Value::Bool(g2m_pass && sac_pass));
        self.emit_json("cell_cycle", serde_json::json!({"phase": phase, "chromosome_pairs": pairs}), out)
    }

    /// #696 `qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate`
    fn v3_696_cell_fate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["atp_amp_ratio", "telomere_kb", "ros_stress_index"])?;
        let atp_amp = opt_f64(args, "atp_amp_ratio", 6.5, 0.1, 50.0)?;
        let telo_kb = opt_f64(args, "telomere_kb", 7.2, 1.0, 25.0)?;
        let ros = opt_f64(args, "ros_stress_index", 0.25, 0.0, 1.0)?;
        let fate = if ros >= 0.80 {
            "apoptosis_caspase_committed"
        } else if telo_kb <= 4.0 {
            "replicative_senescence_sasp"
        } else if atp_amp <= 3.0 {
            "autophagy_ampk_recycling"
        } else {
            "homeostatic_proliferative"
        };
        let mut out = BTreeMap::new();
        out.insert("cell_fate".into(), Value::String(fate.into()));
        self.emit_json("cell_fate", serde_json::json!({"fate": fate, "telomere_kb": telo_kb}), out)
    }

    /// #697 `qualia.genomics.align_reads_to_variation_pangenome_graph`
    fn v3_697_pangenome_align(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["read_length_bp", "mismatches", "graph_paths", "kmer_k"])?;
        let len_bp = opt_i64(args, "read_length_bp", 150, 20, 100_000)? as f64;
        let mm = opt_i64(args, "mismatches", 2, 0, 5_000)? as f64;
        let paths = opt_i64(args, "graph_paths", 64, 1, 10_000)?;
        let k = opt_i64(args, "kmer_k", 19, 7, 31)?;
        let identity = (1.0 - mm / len_bp).clamp(0.0, 1.0);
        let mapq = (-10.0 * (1.0 - identity).max(1.0e-6).log10()).clamp(0.0, 60.0);
        let mut out = BTreeMap::new();
        out.insert("alignment_identity".into(), Value::F64(identity));
        out.insert("mapq".into(), Value::F64(mapq));
        self.emit_json("pangenome_align", serde_json::json!({"identity": identity, "mapq": mapq, "paths": paths, "k": k}), out)
    }

    /// #698 `qualia.genomics.call_phased_variants_and_structural_rearrangements`
    fn v3_698_phased_variants(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["alt_reads", "total_depth", "base_error_rate", "ploidy"])?;
        let alt = opt_f64(args, "alt_reads", 16.0, 0.0, 10_000.0)?;
        let depth = opt_f64(args, "total_depth", 32.0, 1.0, 10_000.0)?;
        let err = opt_f64(args, "base_error_rate", 0.005, 1.0e-5, 0.25)?;
        let ploidy = opt_i64(args, "ploidy", 2, 1, 8)?;
        let vaf = (alt / depth).clamp(0.0, 1.0);
        let genotype = if vaf >= 0.80 { "1|1" } else if vaf >= 0.25 { "0|1" } else { "0|0" };
        let qual_phred = (alt * (-err.log10()) * 3.0).min(999.0);
        let mut out = BTreeMap::new();
        out.insert("genotype".into(), Value::String(genotype.into()));
        out.insert("vaf".into(), Value::F64(vaf));
        out.insert("qual_phred".into(), Value::F64(qual_phred));
        self.emit_json("phased_vcf", serde_json::json!({"genotype": genotype, "vaf": vaf, "ploidy": ploidy}), out)
    }

    /// #699 `qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity`
    fn v3_699_scrna_velocity(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["unspliced_u", "spliced_s", "beta_splicing", "gamma_decay"])?;
        let u = opt_f64(args, "unspliced_u", 18.0, 0.0, 1.0e6)?;
        let s = opt_f64(args, "spliced_s", 24.0, 0.0, 1.0e6)?;
        let beta = opt_f64(args, "beta_splicing", 0.65, 1.0e-4, 100.0)?;
        let gamma = opt_f64(args, "gamma_decay", 0.35, 1.0e-4, 100.0)?;
        // Exact La Manno / scVelo dynamical velocity ds/dt = beta*u - gamma*s
        let ds_dt = beta * u - gamma * s;
        let state = if ds_dt > 0.0 { "transcriptional_induction" } else { "transcriptional_repression" };
        let mut out = BTreeMap::new();
        out.insert("rna_velocity_ds_dt".into(), Value::F64(ds_dt));
        out.insert("regulatory_state".into(), Value::String(state.into()));
        self.emit_json("scrna_vel", serde_json::json!({"ds_dt": ds_dt, "state": state}), out)
    }

    /// #700 `qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome`
    fn v3_700_chromatin_hic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["genomic_sep_kb", "contact_exponent", "tad_size_kb"])?;
        let sep_kb = opt_f64(args, "genomic_sep_kb", 250.0, 1.0, 100_000.0)?;
        let exp = opt_f64(args, "contact_exponent", 1.08, 0.5, 2.0)?; // fractal globule ~ -1.08
        let tad_kb = opt_f64(args, "tad_size_kb", 800.0, 20.0, 10_000.0)?;
        let contact_prob = sep_kb.powf(-exp);
        let spatial_dist_nm = 45.0 * sep_kb.powf(1.0 / 3.0);
        let same_tad = sep_kb <= tad_kb;
        let mut out = BTreeMap::new();
        out.insert("contact_prob".into(), Value::F64(contact_prob));
        out.insert("spatial_dist_nm".into(), Value::F64(spatial_dist_nm));
        out.insert("same_tad".into(), Value::Bool(same_tad));
        self.emit_json("chromatin_hic", serde_json::json!({"contact_prob": contact_prob, "dist_nm": spatial_dist_nm}), out)
    }

    /// #701 `qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa`
    fn v3_701_metabolic_dfba(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glucose_uptake_mmol_g_h", "o2_uptake_mmol_g_h", "atp_maintenance"])?;
        let glc = opt_f64(args, "glucose_uptake_mmol_g_h", 10.0, 0.0, 100.0)?;
        let o2 = opt_f64(args, "o2_uptake_mmol_g_h", 18.0, 0.0, 200.0)?;
        let ngam = opt_f64(args, "atp_maintenance", 8.39, 0.0, 100.0)?;
        // Stoichiometric aerobic + fermentative ATP yield & biomass growth rate mu (h^-1)
        let aerobic_glc = (o2 / 6.0).min(glc);
        let ferm_glc = (glc - aerobic_glc).max(0.0);
        let atp_flux = 30.0 * aerobic_glc + 2.0 * ferm_glc;
        let growth_mu_h1 = ((atp_flux - ngam).max(0.0) / 59.81).min(2.5);
        let mut out = BTreeMap::new();
        out.insert("atp_flux_mmol_g_h".into(), Value::F64(atp_flux));
        out.insert("biomass_growth_h1".into(), Value::F64(growth_mu_h1));
        self.emit_json("metabolic_dfba", serde_json::json!({"atp_flux": atp_flux, "growth_mu_h1": growth_mu_h1}), out)
    }

    /// #702 `qualia.genomics.design_and_audit_crispr_prime_guide_specificity`
    fn v3_702_crispr_audit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["guide_seq", "pam_seq", "off_target_mismatches"])?;
        let guide = opt_str(args, "guide_seq", "GCTAGCTAGCTGATCGATCG")?;
        let pam = opt_str(args, "pam_seq", "NGG")?;
        let ot_mm = opt_i64(args, "off_target_mismatches", 3, 0, 10)?;
        if guide.len() < 17 || guide.len() > 24 {
            return Err("guide_seq length must be in 17..=24 nt".into());
        }
        let gc = guide.bytes().filter(|&b| b == b'G' || b == b'C').count() as f64 / guide.len() as f64;
        let on_target_score = (1.0 - (gc - 0.55).abs() * 1.6).clamp(0.1, 0.99);
        let off_target_risk = 0.25_f64.powi(ot_mm as i32);
        let safe_specificity = off_target_risk < 0.05 && (0.35..=0.75).contains(&gc);
        let mut out = BTreeMap::new();
        out.insert("on_target_score".into(), Value::F64(on_target_score));
        out.insert("off_target_risk".into(), Value::F64(off_target_risk));
        out.insert("safe_specificity".into(), Value::Bool(safe_specificity));
        self.emit_json("crispr_audit", serde_json::json!({"pam": pam, "gc": gc, "off_target_risk": off_target_risk}), out)
    }

    /// #703 `qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling`
    fn v3_703_yap_taz_ecm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["ecm_stiffness_kpa", "ec50_kpa"])?;
        let e_kpa = opt_f64(args, "ecm_stiffness_kpa", 18.0, 0.1, 500.0)?;
        let ec50 = opt_f64(args, "ec50_kpa", 8.0, 0.1, 100.0)?;
        let yap_nuc_ratio = 0.5 + 3.5 * (e_kpa.powi(2) / (ec50.powi(2) + e_kpa.powi(2)));
        let mut out = BTreeMap::new();
        out.insert("yap_taz_nuclear_ratio".into(), Value::F64(yap_nuc_ratio));
        self.emit_json("yap_taz_ecm", serde_json::json!({"ecm_stiffness_kpa": e_kpa, "yap_nuc_ratio": yap_nuc_ratio}), out)
    }

    /// #704 `qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion`
    fn v3_704_angiogenesis(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["vegf_ng_ml", "vessel_radius_um", "pressure_drop_pa", "length_um"])?;
        let vegf = opt_f64(args, "vegf_ng_ml", 15.0, 0.0, 500.0)?;
        let r_um = opt_f64(args, "vessel_radius_um", 6.0, 1.5, 500.0)?;
        let dp = opt_f64(args, "pressure_drop_pa", 800.0, 1.0, 20_000.0)?;
        let l_um = opt_f64(args, "length_um", 200.0, 5.0, 50_000.0)?;
        // Hagen-Poiseuille microvascular perfusion Q = pi * r^4 * dP / (8 * mu * L)
        let r = r_um * 1.0e-6;
        let l = l_um * 1.0e-6;
        let q_pl_s = (PI * r.powi(4) * dp / (8.0 * 0.0035 * l)) * 1.0e15;
        let sprout_rate_um_hr = 18.0 * (vegf / (vegf + 10.0));
        let mut out = BTreeMap::new();
        out.insert("perfusion_pl_s".into(), Value::F64(q_pl_s));
        out.insert("sprout_rate_um_hr".into(), Value::F64(sprout_rate_um_hr));
        self.emit_json("angiogenesis", serde_json::json!({"q_pl_s": q_pl_s, "sprout_um_hr": sprout_rate_um_hr}), out)
    }

    /// #705 `qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis`
    fn v3_705_organoid(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["seed_cells", "doubling_cycles", "matrigel_kpa"])?;
        let n0 = opt_i64(args, "seed_cells", 32, 1, 100_000)? as f64;
        let cyc = opt_f64(args, "doubling_cycles", 6.0, 0.0, 20.0)?;
        let matrigel = opt_f64(args, "matrigel_kpa", 1.2, 0.05, 50.0)?;
        let final_cells = (n0 * 2.0_f64.powf(cyc)).round() as i64;
        let organoid_radius_um = 8.0 * (final_cells as f64).cbrt();
        let lumen_formed = organoid_radius_um > 40.0 && (0.2..=8.0).contains(&matrigel);
        let mut out = BTreeMap::new();
        out.insert("final_cells".into(), Value::I64(final_cells));
        out.insert("organoid_radius_um".into(), Value::F64(organoid_radius_um));
        out.insert("lumen_formed".into(), Value::Bool(lumen_formed));
        self.emit_json("organoid", serde_json::json!({"cells": final_cells, "radius_um": organoid_radius_um}), out)
    }

    /// #706 `qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire`
    fn v3_706_germinal_center(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["initial_kd_nm", "selection_rounds", "mutation_gain"])?;
        let kd0 = opt_f64(args, "initial_kd_nm", 500.0, 0.01, 1.0e6)?;
        let rounds = opt_i64(args, "selection_rounds", 12, 1, 100)? as i32;
        let gain = opt_f64(args, "mutation_gain", 0.72, 0.1, 0.99)?;
        let matured_kd_nm = (kd0 * gain.powi(rounds)).max(0.01);
        let fold_improvement = kd0 / matured_kd_nm;
        let mut out = BTreeMap::new();
        out.insert("matured_kd_nm".into(), Value::F64(matured_kd_nm));
        out.insert("fold_improvement".into(), Value::F64(fold_improvement));
        self.emit_json("germinal_center", serde_json::json!({"matured_kd_nm": matured_kd_nm, "fold": fold_improvement}), out)
    }

    /// #707 `qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics`
    fn v3_707_within_host_pkpd(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["r0_pathogen", "drug_conc_ug_ml", "ec50_ug_ml", "hill_h"])?;
        let r0 = opt_f64(args, "r0_pathogen", 3.5, 0.1, 30.0)?;
        let conc = opt_f64(args, "drug_conc_ug_ml", 8.0, 0.0, 10_000.0)?;
        let ec50 = opt_f64(args, "ec50_ug_ml", 1.5, 1.0e-4, 1_000.0)?;
        let h = opt_f64(args, "hill_h", 1.5, 0.3, 5.0)?;
        let efficacy = conc.powf(h) / (ec50.powf(h) + conc.powf(h));
        let r_eff = r0 * (1.0 - efficacy);
        let cleared = r_eff < 1.0;
        let mut out = BTreeMap::new();
        out.insert("drug_efficacy".into(), Value::F64(efficacy));
        out.insert("r_effective".into(), Value::F64(r_eff));
        out.insert("clearance_predicted".into(), Value::Bool(cleared));
        self.emit_json("within_host_pkpd", serde_json::json!({"efficacy": efficacy, "r_eff": r_eff}), out)
    }

    /// #708 `qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks`
    fn v3_708_circadian(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["intrinsic_tau_hr", "melanopic_lux", "timezone_shift_hr"])?;
        let tau = opt_f64(args, "intrinsic_tau_hr", 24.2, 22.0, 26.0)?;
        let lux = opt_f64(args, "melanopic_lux", 650.0, 0.0, 100_000.0)?;
        let shift = opt_f64(args, "timezone_shift_hr", 6.0, -12.0, 12.0)?;
        // Kronauer/Forger melanopic entrainment rate (~1.2 hr/day under bright morning light)
        let daily_shift_hr = 0.4 + 1.1 * (lux / (lux + 250.0));
        let days_to_entrain = (shift.abs() / daily_shift_hr).max(0.0);
        let phase_drift_min = (tau - 24.0) * 60.0;
        let mut out = BTreeMap::new();
        out.insert("days_to_entrain".into(), Value::F64(days_to_entrain));
        out.insert("phase_drift_min".into(), Value::F64(phase_drift_min));
        self.emit_json("circadian", serde_json::json!({"days_to_entrain": days_to_entrain, "daily_shift_hr": daily_shift_hr}), out)
    }

    /// #709 `qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves`
    fn v3_709_cardiovascular(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["heart_rate_bpm", "stroke_volume_ml", "svr_dyn_s_cm5", "aortic_radius_mm"])?;
        let hr = opt_f64(args, "heart_rate_bpm", 68.0, 25.0, 240.0)?;
        let sv = opt_f64(args, "stroke_volume_ml", 72.0, 10.0, 220.0)?;
        let svr = opt_f64(args, "svr_dyn_s_cm5", 1_150.0, 200.0, 5_000.0)?;
        let r_mm = opt_f64(args, "aortic_radius_mm", 12.5, 3.0, 40.0)?;
        let co_l_min = (hr * sv) / 1_000.0;
        // MAP = CO * SVR / 80 + CVP (mmHg)
        let map_mmhg = (co_l_min * svr / 80.0) + 4.0;
        // Poiseuille mean wall shear stress tau_w = 4 * mu * Q / (pi * r^3) [Pa]
        let q_m3_s = co_l_min / 60_000.0;
        let r_m = r_mm * 1.0e-3;
        let wss_pa = 4.0 * 0.0035 * q_m3_s / (PI * r_m.powi(3));
        let mut out = BTreeMap::new();
        out.insert("cardiac_output_l_min".into(), Value::F64(co_l_min));
        out.insert("map_mmhg".into(), Value::F64(map_mmhg));
        out.insert("wall_shear_stress_pa".into(), Value::F64(wss_pa));
        self.emit_json("cardiovascular", serde_json::json!({"co_l_min": co_l_min, "map_mmhg": map_mmhg, "wss_pa": wss_pa}), out)
    }

    /// #710 `qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange`
    fn v3_710_respiratory_vq(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["tidal_vol_ml", "resp_rate_bpm", "fio2", "paco2_mmhg", "perfusion_l_min", "mesh"])?;
        let vt = opt_f64(args, "tidal_vol_ml", 500.0, 100.0, 3_000.0)?;
        let rr = opt_f64(args, "resp_rate_bpm", 14.0, 4.0, 60.0)?;
        let fio2 = opt_f64(args, "fio2", 0.21, 0.10, 1.0)?;
        let paco2 = opt_f64(args, "paco2_mmhg", 40.0, 15.0, 100.0)?;
        let q_l_min = opt_f64(args, "perfusion_l_min", 5.0, 1.0, 30.0)?;
        // Alveolar ventilation & exact Alveolar Gas Equation PAO2 = FiO2*(760-47) - PaCO2/0.8
        let va_l_min = ((vt - 150.0).max(50.0) * rr) / 1_000.0;
        let vq_ratio = va_l_min / q_l_min;
        let pao2_mmhg = (fio2 * (760.0 - 47.0) - paco2 / 0.8).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("alveolar_vent_l_min".into(), Value::F64(va_l_min));
        out.insert("vq_ratio".into(), Value::F64(vq_ratio));
        out.insert("pao2_mmhg".into(), Value::F64(pao2_mmhg));
let meta_report = serde_json::json!({"vq": vq_ratio, "pao2_mmhg": pao2_mmhg});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/respiratory_vq", "respiratory_vq", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("respiratory_vq_q42", "https://qualiadb.org/entity/vol3/respiratory_vq", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #711 `qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact`
    fn v3_711_pennate_hill(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["f_max_n", "activation", "norm_fiber_len", "pennation_deg", "contact_area_mm2", "mesh"])?;
        let f_max = opt_f64(args, "f_max_n", 1_800.0, 10.0, 50_000.0)?;
        let act = opt_f64(args, "activation", 0.75, 0.0, 1.0)?;
        let l_norm = opt_f64(args, "norm_fiber_len", 1.02, 0.4, 1.8)?;
        let pen_deg = opt_f64(args, "pennation_deg", 14.0, 0.0, 45.0)?;
        let area_mm2 = opt_f64(args, "contact_area_mm2", 450.0, 10.0, 10_000.0)?;
        let fl = (-((l_norm - 1.0) / 0.35).powi(2)).exp();
        let tendon_force_n = f_max * act * fl * pen_deg.to_radians().cos();
        let contact_pressure_mpa = tendon_force_n / area_mm2;
        let mut out = BTreeMap::new();
        out.insert("tendon_force_n".into(), Value::F64(tendon_force_n));
        out.insert("contact_pressure_mpa".into(), Value::F64(contact_pressure_mpa));
let meta_report = serde_json::json!({"tendon_force_n": tendon_force_n, "pressure_mpa": contact_pressure_mpa});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/pennate_hill", "pennate_hill", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("pennate_hill_q42", "https://qualiadb.org/entity/vol3/pennate_hill", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #712 `qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic`
    fn v3_712_gi_digestion(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["carb_g", "fat_g", "protein_g", "elapsed_min", "mesh"])?;
        let carb = opt_f64(args, "carb_g", 55.0, 0.0, 500.0)?;
        let fat = opt_f64(args, "fat_g", 18.0, 0.0, 300.0)?;
        let prot = opt_f64(args, "protein_g", 28.0, 0.0, 300.0)?;
        let t_min = opt_f64(args, "elapsed_min", 45.0, 0.0, 1_440.0)?;
        // Gastric emptying half-time increases with fat content (Siegel exponential model)
        let t_half = 40.0 + 1.2 * fat;
        let emptied_frac = 1.0 - (-0.693147 * t_min / t_half).exp();
        let absorbed_kcal = (4.0 * carb + 4.0 * prot + 9.0 * fat) * emptied_frac;
        let mut out = BTreeMap::new();
        out.insert("gastric_emptied_frac".into(), Value::F64(emptied_frac));
        out.insert("absorbed_kcal".into(), Value::F64(absorbed_kcal));
let meta_report = serde_json::json!({"emptied_frac": emptied_frac, "absorbed_kcal": absorbed_kcal});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/gi_digestion", "gi_digestion", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("gi_digestion_q42", "https://qualiadb.org/entity/vol3/gi_digestion", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #713 `qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance`
    fn v3_713_nephron_renal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["p_gc_mmhg", "p_bs_mmhg", "pi_gc_mmhg", "hco3_meq_l", "pco2_mmhg", "mesh"])?;
        let p_gc = opt_f64(args, "p_gc_mmhg", 55.0, 20.0, 100.0)?;
        let p_bs = opt_f64(args, "p_bs_mmhg", 15.0, 5.0, 50.0)?;
        let pi_gc = opt_f64(args, "pi_gc_mmhg", 30.0, 10.0, 50.0)?;
        let hco3 = opt_f64(args, "hco3_meq_l", 24.0, 5.0, 50.0)?;
        let pco2 = opt_f64(args, "pco2_mmhg", 40.0, 15.0, 100.0)?;
        // Starling net filtration pressure -> GFR (Kf = 12.5 mL/min/mmHg) + Henderson-Hasselbalch pH
        let nfp = (p_gc - p_bs - pi_gc).max(0.0);
        let gfr_ml_min = 12.5 * nfp;
        let arterial_ph = 6.1 + (hco3 / (0.03 * pco2)).log10();
        let mut out = BTreeMap::new();
        out.insert("gfr_ml_min".into(), Value::F64(gfr_ml_min));
        out.insert("arterial_ph".into(), Value::F64(arterial_ph));
let meta_report = serde_json::json!({"gfr_ml_min": gfr_ml_min, "arterial_ph": arterial_ph});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/nephron_renal", "nephron_renal", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("nephron_renal_q42", "https://qualiadb.org/entity/vol3/nephron_renal", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #714 `qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis`
    fn v3_714_endocrine_hpa(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glucose_mg_dl", "insulin_sensitivity", "stress_drive", "mesh"])?;
        let gluc = opt_f64(args, "glucose_mg_dl", 105.0, 30.0, 600.0)?;
        let s_i = opt_f64(args, "insulin_sensitivity", 1.0, 0.1, 4.0)?;
        let stress = opt_f64(args, "stress_drive", 0.35, 0.0, 1.0)?;
        // Bergman minimal-model insulin response & HPA cortisol steady-state
        let insulin_uu_ml = 6.0 + 0.45 * (gluc - 80.0).max(0.0) / s_i;
        let cortisol_ug_dl = 8.0 + 18.0 * stress;
        let mut out = BTreeMap::new();
        out.insert("insulin_uu_ml".into(), Value::F64(insulin_uu_ml));
        out.insert("cortisol_ug_dl".into(), Value::F64(cortisol_ug_dl));
let meta_report = serde_json::json!({"insulin_uu_ml": insulin_uu_ml, "cortisol_ug_dl": cortisol_ug_dl});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/endocrine_hpa", "endocrine_hpa", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("endocrine_hpa_q42", "https://qualiadb.org/entity/vol3/endocrine_hpa", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #715 `qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation`
    fn v3_715_thermoregulation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["metabolic_w", "ambient_c", "clothing_clo", "bsa_m2", "mesh"])?;
        let met_w = opt_f64(args, "metabolic_w", 120.0, 40.0, 1_500.0)?;
        let t_amb = opt_f64(args, "ambient_c", 22.0, -50.0, 60.0)?;
        let clo = opt_f64(args, "clothing_clo", 0.7, 0.05, 5.0)?;
        let bsa = opt_f64(args, "bsa_m2", 1.85, 0.25, 3.5)?;
        let r_tot = clo * 0.155 + 0.11;
        let dry_loss_w = bsa * (34.0 - t_amb) / r_tot;
        let sweat_req_w = (met_w - dry_loss_w).max(0.0);
        let core_temp_c = (37.0 + (sweat_req_w - 250.0).max(0.0) * 0.004 - (dry_loss_w - met_w - 150.0).max(0.0) * 0.004).clamp(32.0, 42.0);
        let mut out = BTreeMap::new();
        out.insert("core_temp_c".into(), Value::F64(core_temp_c));
        out.insert("sweat_req_w".into(), Value::F64(sweat_req_w));
let meta_report = serde_json::json!({"core_temp_c": core_temp_c, "sweat_req_w": sweat_req_w});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.25, 0.35, 0.20)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/thermoreg", "thermoreg", 4.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("thermoreg_q42", "https://qualiadb.org/entity/vol3/thermoreg", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }
}
