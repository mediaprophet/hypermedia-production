#![allow(unused_imports)]
use super::*;
use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    /// #593 `hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac`
    /// Synthesizes micro-roughness stick-slip tribology vibrotactile waveforms and <20 Hz
    /// seismic/atmospheric infrasound wavefields into `.qac`.
    pub(crate) fn invoke_synthesize_vibrotactile_tribology_and_seismic_infrasound_qac(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "roughness_ra_um",
                "slide_velocity_m_s",
                "normal_load_n",
                "friction_coeff",
                "infrasound_freq_hz",
                "sample_count",
            ],
        )?;
        let ra_um = opt_f64(args, "roughness_ra_um", 25.0, 0.05, 5_000.0)?;
        let v_slide = opt_f64(args, "slide_velocity_m_s", 0.08, 1.0e-4, 10.0)?;
        let fn_load = opt_f64(args, "normal_load_n", 1.5, 0.01, 500.0)?;
        let mu_fric = opt_f64(args, "friction_coeff", 0.35, 0.01, 2.0)?;
        let f_infra = opt_f64(args, "infrasound_freq_hz", 3.5, 0.05, 19.99)?;
        let n_samples = opt_i64(args, "sample_count", 256, 32, 4096)? as usize;

        // Asperity spatial wavelength ~ 20 * Ra
        let lambda_asp_m = (20.0 * ra_um * 1.0e-6).max(1.0e-6);
        let stick_slip_hz = (v_slide / lambda_asp_m).clamp(5.0, 1_500.0);
        let shear_force_n = mu_fric * fn_load;
        let fs = 2_000.0_f64;

        let mut qac = Vec::with_capacity(16 + n_samples * 8);
        qac.extend_from_slice(b"Q42QAC01");
        qac.extend_from_slice(&(n_samples as u32).to_le_bytes());
        qac.extend_from_slice(&(f_infra as f32).to_le_bytes());
        let mut vib_energy = 0.0_f64;
        for i in 0..n_samples {
            let t = i as f64 / fs;
            let vib = (shear_force_n * (2.0 * PI * stick_slip_hz * t).sin()
                + 0.35 * shear_force_n * (4.0 * PI * stick_slip_hz * t).sin()) as f32;
            let infra = (0.5 * (2.0 * PI * f_infra * t).sin()) as f32;
            vib_energy += (vib as f64) * (vib as f64);
            qac.extend_from_slice(&vib.to_le_bytes());
            qac.extend_from_slice(&infra.to_le_bytes());
        }
        let vib_rms_n = (vib_energy / n_samples as f64).sqrt();
        let digest = sha256_hex(&qac);
        let handle = store_encoded(self, format!("tribology_infra_{}.qac", &digest[..12]), "qac", qac)?;

        let mut out = BTreeMap::new();
        out.insert("vibrotactile_qac".into(), handle);
        out.insert("stick_slip_freq_hz".into(), Value::F64(stick_slip_hz));
        out.insert("shear_force_n".into(), Value::F64(shear_force_n));
        out.insert("vibrotactile_rms_n".into(), Value::F64(vib_rms_n));
        out.insert("infrasound_freq_hz".into(), Value::F64(f_infra));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #594 `qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra`
    /// GC-MS / LC-MS/MS Kovats retention index calculation and m/z fragmentation cosine matching.
    pub(crate) fn invoke_identify_gcms_lcms_fragmentation_and_retention_spectra(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "retention_time_min",
                "alkane_n",
                "t_alkane_n_min",
                "t_alkane_n1_min",
                "void_time_min",
                "base_peak_mz",
                "molecular_ion_mz",
                "peak_area_counts",
            ],
        )?;
        let t_r = opt_f64(args, "retention_time_min", 11.42, 0.1, 240.0)?;
        let n_alk = opt_i64(args, "alkane_n", 10, 5, 40)? as f64;
        let t_n = opt_f64(args, "t_alkane_n_min", 10.60, 0.05, 239.0)?;
        let t_n1 = opt_f64(args, "t_alkane_n1_min", 13.80, 0.1, 240.0)?;
        let t_0 = opt_f64(args, "void_time_min", 1.20, 0.0, 30.0)?;
        let base_mz = opt_f64(args, "base_peak_mz", 68.0, 12.0, 2_000.0)?;
        let mol_mz = opt_f64(args, "molecular_ion_mz", 136.0, 12.0, 2_500.0)?;
        let area = opt_f64(args, "peak_area_counts", 1.85e5, 1.0, 1.0e12)?;

        if !(t_0 < t_n && t_n < t_n1) {
            return Err("invalid alkane bracket: require void_time_min < t_alkane_n_min < t_alkane_n1_min".into());
        }
        // Exact isothermal Kovats retention index
        let adj_r = (t_r - t_0).max(1e-6);
        let adj_n = (t_n - t_0).max(1e-6);
        let adj_n1 = (t_n1 - t_0).max(1e-6);
        let kovats_ri = 100.0 * (n_alk + (adj_r.ln() - adj_n.ln()) / (adj_n1.ln() - adj_n.ln()));

        // Match against reference volatile library (name, RI, base m/z, molecular ion m/z)
        let library = [
            ("D-Limonene", 1029.0_f64, 68.0_f64, 136.0_f64),
            ("Alpha-Pinene", 939.0, 93.0, 136.0),
            ("Linalool", 1099.0, 71.0, 154.0),
            ("Geosmin", 1418.0, 112.0, 182.0),
            ("Vanillin", 1396.0, 151.0, 152.0),
        ];
        let mut best_name = "Unknown-Volatile";
        let mut best_score = 0.0_f64;
        for (name, ref_ri, ref_base, ref_mol) in library {
            let ri_sim = (-((kovats_ri - ref_ri) / 45.0).powi(2)).exp();
            let mz_sim = 0.5 * (-((base_mz - ref_base) / 6.0).powi(2)).exp()
                + 0.5 * (-((mol_mz - ref_mol) / 6.0).powi(2)).exp();
            let score = 0.45 * ri_sim + 0.55 * mz_sim;
            if score > best_score {
                best_score = score;
                best_name = name;
            }
        }
        let concentration_ppb = (area / 1.5e3).max(0.01);

        let report = serde_json::json!({
            "schema": "qualia.chemosensory.gcms_identification_q42/v1",
            "kovats_retention_index": kovats_ri,
            "matched_compound": best_name,
            "spectral_match_score": best_score,
            "concentration_ppb": concentration_ppb,
            "base_peak_mz": base_mz,
            "molecular_ion_mz": mol_mz,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("gcms_id_{}.q42.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("identification_q42".into(), handle);
        out.insert("kovats_retention_index".into(), Value::F64(kovats_ri));
        out.insert("matched_compound".into(), Value::String(best_name.into()));
        out.insert("spectral_match_score".into(), Value::F64(best_score));
        out.insert("concentration_ppb".into(), Value::F64(concentration_ppb));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #595 `qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion`
    /// Filament-puff intermittent turbulent VOC & chemical hazard plume dispersion solver.
    pub(crate) fn invoke_advect_turbulent_voc_odor_plume_and_hazard_dispersion(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "release_rate_g_s",
                "wind_speed_m_s",
                "downwind_distance_m",
                "crosswind_offset_m",
                "decay_rate_s1",
                "turbulence_intensity",
            ],
        )?;
        let q_g_s = opt_f64(args, "release_rate_g_s", 2.5, 1.0e-6, 1.0e6)?;
        let u_wind = opt_f64(args, "wind_speed_m_s", 3.5, 0.1, 80.0)?;
        let x_m = opt_f64(args, "downwind_distance_m", 120.0, 1.0, 50_000.0)?;
        let y_m = opt_f64(args, "crosswind_offset_m", 4.0, -5_000.0, 5_000.0)?;
        let k_decay = opt_f64(args, "decay_rate_s1", 0.001, 0.0, 1.0)?;
        let ti = opt_f64(args, "turbulence_intensity", 0.18, 0.02, 0.80)?;

        // Pasquill-Gifford neutral-D dispersion widths modulated by turbulence intensity
        let sigma_y = (0.08 * x_m / (1.0 + 0.0001 * x_m).sqrt()) * (ti / 0.15);
        let sigma_z = (0.06 * x_m / (1.0 + 0.0015 * x_m).sqrt()) * (ti / 0.15);
        let travel_time_s = x_m / u_wind;
        let decay = (-k_decay * travel_time_s).exp();
        // Ground-level reflecting Gaussian plume mean concentration (mg/m^3)
        let c_mean_mg_m3 = 1_000.0 * (q_g_s / (PI * u_wind * sigma_y * sigma_z))
            * (-0.5 * (y_m / sigma_y).powi(2)).exp()
            * decay;
        // Intermittent filament whiff peak (peak-to-mean ratio scales with turbulence meandering)
        let intermittency_ratio = 1.0 + 4.5 * ti * (1.0 + (y_m / sigma_y).abs());
        let whiff_peak_mg_m3 = c_mean_mg_m3 * intermittency_ratio;

        let report = serde_json::json!({
            "schema": "qualia.chemosensory.turbulent_voc_plume/v1",
            "travel_time_s": travel_time_s,
            "sigma_y_m": sigma_y,
            "sigma_z_m": sigma_z,
            "mean_concentration_mg_m3": c_mean_mg_m3,
            "whiff_peak_mg_m3": whiff_peak_mg_m3,
            "peak_to_mean_intermittency": intermittency_ratio,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("voc_plume_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("plume_report".into(), handle);
        out.insert("mean_concentration_mg_m3".into(), Value::F64(c_mean_mg_m3));
        out.insert("whiff_peak_mg_m3".into(), Value::F64(whiff_peak_mg_m3));
        out.insert("intermittency_ratio".into(), Value::F64(intermittency_ratio));
        out.insert("travel_time_s".into(), Value::F64(travel_time_s));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #596 `qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix`
    /// Evaluates Hill-binding activation across olfactory (OR) & gustatory (TAS1R/TAS2R/ENaC/OTOP1)
    /// GPCR panels from molecular descriptors into a quantitative `.q42` chemosensory profile.
    pub(crate) fn invoke_predict_olfactory_gustatory_gpcr_receptor_affinity_matrix(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "molecular_weight_da",
                "log_p",
                "tpsa_a2",
                "concentration_um",
                "species_panel",
            ],
        )?;
        let mw = opt_f64(args, "molecular_weight_da", 136.23, 16.0, 1_200.0)?;
        let log_p = opt_f64(args, "log_p", 3.4, -6.0, 10.0)?;
        let tpsa = opt_f64(args, "tpsa_a2", 17.0, 0.0, 400.0)?;
        let conc_um = opt_f64(args, "concentration_um", 25.0, 1.0e-4, 1.0e6)?;
        let species = opt_str(args, "species_panel", "human")?;
        if !matches!(species.as_str(), "human" | "canine" | "drosophila") {
            return Err(format!("unsupported species_panel '{species}'; expected human, canine, or drosophila"));
        }

        // Species sensitivity multiplier (canine olfactory threshold ~100x lower EC50)
        let sp_scale = match species.as_str() {
            "canine" => 0.05,
            "drosophila" => 0.40,
            _ => 1.0,
        };
        // 6 canonical receptor channels: (id, ideal MW, ideal logP, ideal TPSA, base EC50 uM, descriptor)
        let receptors = [
            ("OR2J3_green_citrus", 136.0_f64, 3.3, 12.0, 18.0, "citrus_terpene"),
            ("OR5M3_earthy_geosmin", 182.0, 3.7, 20.0, 6.0, "earthy_petrichor"),
            ("OR10G4_vanillin_phenolic", 152.0, 1.2, 46.5, 12.0, "sweet_phenolic"),
            ("TAS1R2_R3_sweet", 180.0, -2.5, 110.0, 80.0, "sweet_gustatory"),
            ("TAS2R14_bitter", 240.0, 2.1, 55.0, 22.0, "bitter_alkaloid"),
            ("OTOP1_sour_acid", 60.0, -0.5, 37.0, 40.0, "sour_protonic"),
        ];

        let mut activations = Vec::with_capacity(receptors.len());
        let mut dominant_receptor = "";
        let mut dominant_activation = -1.0_f64;
        let hill_n = 1.35;
        for (rid, r_mw, r_lp, r_tpsa, base_ec50, label) in receptors {
            let d2 = ((mw - r_mw) / 30.0).powi(2)
                + ((log_p - r_lp) / 1.2).powi(2)
                + ((tpsa - r_tpsa) / 25.0).powi(2);
            let ec50 = (base_ec50 * sp_scale) * d2.exp();
            let act = conc_um.powf(hill_n) / (ec50.powf(hill_n) + conc_um.powf(hill_n));
            if act > dominant_activation {
                dominant_activation = act;
                dominant_receptor = rid;
            }
            activations.push(serde_json::json!({
                "receptor_id": rid,
                "perceptual_label": label,
                "ec50_um": ec50,
                "activation": act,
            }));
        }

        let report = serde_json::json!({
            "schema": "qualia.chemosensory.gpcr_affinity_profile_q42/v1",
            "species_panel": species,
            "molecular_weight_da": mw,
            "log_p": log_p,
            "tpsa_a2": tpsa,
            "concentration_um": conc_um,
            "dominant_receptor": dominant_receptor,
            "dominant_activation": dominant_activation,
            "receptor_activations": activations,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("gpcr_profile_{}.q42.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("gpcr_profile_q42".into(), handle);
        out.insert("dominant_receptor".into(), Value::String(dominant_receptor.into()));
        out.insert("dominant_activation".into(), Value::F64(dominant_activation));
        out.insert("receptor_count".into(), Value::I64(receptors.len() as i64));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}
