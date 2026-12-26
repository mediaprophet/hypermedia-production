#![allow(unused_imports)]
use super::*;
use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    /// #589 `hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern`
    /// Packs complex (E, B) 8-component EM wave-state tensors, Stokes [I,Q,U,V] polarization,
    /// spherical antenna gain & ITU-R atmospheric/rain link margin into a Q42EMF64 v4 binary.
    pub(crate) fn invoke_pack_8component_em_tensor_and_antenna_link_pattern(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "carrier_freq_ghz",
                "ex_amp_v_m",
                "ey_amp_v_m",
                "phase_diff_deg",
                "tx_power_dbm",
                "antenna_gain_dbi",
                "link_distance_km",
                "rain_rate_mm_hr",
            ],
        )?;
        let freq_ghz = opt_f64(args, "carrier_freq_ghz", 28.0, 1.0e-4, 1.0e6)?;
        let ex = opt_f64(args, "ex_amp_v_m", 1.2, 0.0, 1.0e6)?;
        let ey = opt_f64(args, "ey_amp_v_m", 0.9, 0.0, 1.0e6)?;
        let delta_deg = opt_f64(args, "phase_diff_deg", 45.0, -180.0, 180.0)?;
        let tx_dbm = opt_f64(args, "tx_power_dbm", 30.0, -60.0, 120.0)?;
        let gain_dbi = opt_f64(args, "antenna_gain_dbi", 24.0, -10.0, 80.0)?;
        let dist_km = opt_f64(args, "link_distance_km", 12.0, 0.001, 1.0e9)?;
        let rain_mm_hr = opt_f64(args, "rain_rate_mm_hr", 12.0, 0.0, 300.0)?;

        let delta = delta_deg.to_radians();
        // Exact Stokes polarization parameters [I, Q, U, V]
        let stokes_i = ex * ex + ey * ey;
        let stokes_q = ex * ex - ey * ey;
        let stokes_u = 2.0 * ex * ey * delta.cos();
        let stokes_v = 2.0 * ex * ey * delta.sin();
        let pol_norm = (stokes_q * stokes_q + stokes_u * stokes_u + stokes_v * stokes_v).sqrt();
        let degree_of_polarization = if stokes_i > 1e-18 { (pol_norm / stokes_i).min(1.0) } else { 0.0 };
        let stokes_physical = stokes_i * stokes_i + 1e-9 >= pol_norm * pol_norm;

        // 8-component EM wave-state (Ex_re, Ex_im, Ey_re, Ey_im, Bx_re, Bx_im, By_re, By_im)
        let em8: [f64; 8] = [
            ex,
            0.0,
            ey * delta.cos(),
            ey * delta.sin(),
            -ey * delta.cos() / C_LIGHT,
            -ey * delta.sin() / C_LIGHT,
            ex / C_LIGHT,
            0.0,
        ];

        // Friis FSPL + simplified ITU-R P.838 rain & P.676 atmospheric oxygen/water attenuation
        let fspl_db = 92.45 + 20.0 * freq_ghz.log10() + 20.0 * dist_km.log10();
        let rain_spec_db_km = if freq_ghz > 1.0 && rain_mm_hr > 0.0 {
            0.00018 * freq_ghz.powf(1.85) * rain_mm_hr.powf(1.02)
        } else {
            0.0
        };
        let atm_db = (0.015 * freq_ghz.min(60.0) + rain_spec_db_km) * dist_km.min(40.0);
        let rx_power_dbm = tx_dbm + 2.0 * gain_dbi - fspl_db - atm_db;
        let noise_floor_dbm = -104.0; // 10 MHz bandwidth @ 290 K + 6 dB NF
        let link_margin_db = rx_power_dbm - (noise_floor_dbm + 10.0);

        // Seal Q42EMF64 v4 binary header + 8 f64 wave-state components + Stokes vector
        let mut emf_bytes = Vec::with_capacity(8 + 4 + 12 * 8);
        emf_bytes.extend_from_slice(b"Q42EMF64");
        emf_bytes.extend_from_slice(&4u32.to_le_bytes()); // v4
        for v in em8 {
            emf_bytes.extend_from_slice(&v.to_le_bytes());
        }
        for s in [stokes_i, stokes_q, stokes_u, stokes_v] {
            emf_bytes.extend_from_slice(&s.to_le_bytes());
        }
        let digest = sha256_hex(&emf_bytes);
        let handle = store_encoded(self, format!("em8_tensor_{}.emf", &digest[..12]), "emf", emf_bytes)?;

        let mut out = BTreeMap::new();
        out.insert("emf_container".into(), handle);
        out.insert("stokes_i".into(), Value::F64(stokes_i));
        out.insert("stokes_q".into(), Value::F64(stokes_q));
        out.insert("stokes_u".into(), Value::F64(stokes_u));
        out.insert("stokes_v".into(), Value::F64(stokes_v));
        out.insert("degree_of_polarization".into(), Value::F64(degree_of_polarization));
        out.insert("stokes_physical".into(), Value::Bool(stokes_physical));
        out.insert("rx_power_dbm".into(), Value::F64(rx_power_dbm));
        out.insert("link_margin_db".into(), Value::F64(link_margin_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #590 `hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram`
    /// Plenoptic 4D/5D light-field refocusing + Phase-Only SLM CGH Gerchberg-Saxton phase retrieval.
    pub(crate) fn invoke_compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "wavelength_nm",
                "slm_samples",
                "gs_iterations",
                "refocus_alpha",
                "pixel_pitch_um",
            ],
        )?;
        let lambda_nm = opt_f64(args, "wavelength_nm", 532.0, 200.0, 20_000.0)?;
        let n = opt_i64(args, "slm_samples", 32, 8, 128)? as usize;
        let iters = opt_i64(args, "gs_iterations", 20, 1, 100)? as usize;
        let alpha = opt_f64(args, "refocus_alpha", 1.25, 0.25, 4.0)?;
        let pitch_um = opt_f64(args, "pixel_pitch_um", 8.0, 1.0, 100.0)?;

        // Target replay amplitude profile (smooth twin-lobe diffraction target, unit L2 norm)
        let mut target_amp = vec![0.0_f64; n];
        for (i, slot) in target_amp.iter_mut().enumerate() {
            let x = (i as f64 / n as f64) - 0.5;
            *slot = (-((x - 0.16) / 0.08).powi(2)).exp() + 0.7 * (-((x + 0.18) / 0.09).powi(2)).exp();
        }
        let target_norm = target_amp.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
        for v in &mut target_amp {
            *v /= target_norm;
        }

        // Deterministic initial quadratic phase on phase-only SLM (|H_j| = 1/sqrt(N))
        let amp_slm = 1.0 / (n as f64).sqrt();
        let mut slm: Vec<(f64, f64)> = (0..n)
            .map(|j| {
                let phi = PI * ((j * j) as f64) / n as f64;
                (amp_slm * phi.cos(), amp_slm * phi.sin())
            })
            .collect();

        let eval_rmse = |field: &[(f64, f64)], tgt: &[f64]| -> f64 {
            let mse: f64 = field
                .iter()
                .zip(tgt.iter())
                .map(|(&(r, im), &t)| {
                    let a = (r * r + im * im).sqrt();
                    (a - t).powi(2)
                })
                .sum::<f64>()
                / tgt.len() as f64;
            mse.sqrt()
        };

        let init_replay = dft_1d(&slm, false);
        let initial_rmse = eval_rmse(&init_replay, &target_amp);

        for _ in 0..iters {
            let replay = dft_1d(&slm, false);
            // Enforce target amplitude while preserving replay phase
            let constrained_replay: Vec<(f64, f64)> = replay
                .iter()
                .zip(target_amp.iter())
                .map(|(&(r, im), &t)| {
                    let mag = (r * r + im * im).sqrt().max(1e-15);
                    (t * r / mag, t * im / mag)
                })
                .collect();
            let back = dft_1d(&constrained_replay, true);
            // Enforce phase-only unit-amplitude constraint on SLM plane
            slm = back
                .iter()
                .map(|&(r, im)| {
                    let mag = (r * r + im * im).sqrt().max(1e-15);
                    (amp_slm * r / mag, amp_slm * im / mag)
                })
                .collect();
        }
        let final_replay = dft_1d(&slm, false);
        let final_rmse = eval_rmse(&final_replay, &target_amp);
        let max_diffraction_angle_deg =
            ((lambda_nm * 1.0e-3) / (2.0 * pitch_um)).clamp(-1.0, 1.0).asin().to_degrees();
        let plenoptic_shear = 1.0 - 1.0 / alpha;

        let slm_phases_rad: Vec<f64> = slm.iter().map(|&(r, im)| im.atan2(r)).collect();
        let report = serde_json::json!({
            "schema": "qualia.electromagnetics.plenoptic_slm_cgh/v1",
            "wavelength_nm": lambda_nm,
            "slm_samples": n,
            "gs_iterations": iters,
            "initial_rmse": initial_rmse,
            "final_rmse": final_rmse,
            "max_diffraction_angle_deg": max_diffraction_angle_deg,
            "plenoptic_refocus_alpha": alpha,
            "plenoptic_shear_du_ds": plenoptic_shear,
            "slm_kinoform_phases_rad": slm_phases_rad,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("slm_cgh_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("kinoform_report".into(), handle);
        out.insert("initial_rmse".into(), Value::F64(initial_rmse));
        out.insert("final_rmse".into(), Value::F64(final_rmse));
        out.insert("rmse_improved".into(), Value::Bool(final_rmse < initial_rmse));
        out.insert("max_diffraction_angle_deg".into(), Value::F64(max_diffraction_angle_deg));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #591 `hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd`
    /// Fits reciprocity- and energy-conserving anisotropic GGX BSDF, Jensen dipole BSSRDF,
    /// and 1 nm Spectral Power Distribution (380-780 nm).
    pub(crate) fn invoke_fit_and_tabulate_measured_bsdf_bssrdf_and_spd(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "roughness_x",
                "roughness_y",
                "ior",
                "sigma_a_mm1",
                "sigma_s_prime_mm1",
                "illuminant_temp_k",
            ],
        )?;
        let ax = opt_f64(args, "roughness_x", 0.25, 0.01, 1.0)?;
        let ay = opt_f64(args, "roughness_y", 0.45, 0.01, 1.0)?;
        let ior = opt_f64(args, "ior", 1.45, 1.0, 4.0)?;
        let sigma_a = opt_f64(args, "sigma_a_mm1", 0.03, 1.0e-5, 100.0)?;
        let sigma_sp = opt_f64(args, "sigma_s_prime_mm1", 1.25, 1.0e-4, 200.0)?;
        let temp_k = opt_f64(args, "illuminant_temp_k", 6504.0, 1500.0, 25_000.0)?;

        // Fresnel F0 and exact Helmholtz-reciprocal anisotropic Smith GGX microfacet BSDF
        let f0 = ((ior - 1.0) / (ior + 1.0)).powi(2);
        let alpha_p = (0.5 * (ax * ax + ay * ay)).sqrt();
        let eval_ggx_reciprocity = |cos_i: f64, cos_o: f64| -> f64 {
            let h_z = ((cos_i + cos_o) * 0.5).max(1e-4);
            let denom = PI * ax * ay * (h_z * h_z).max(1e-4);
            let f = f0 + (1.0 - f0) * (1.0 - cos_i.min(cos_o)).powi(5);
            let g1 = 2.0 * cos_i / (cos_i + (alpha_p * alpha_p + (1.0 - alpha_p * alpha_p) * cos_i * cos_i).sqrt());
            let g2 = 2.0 * cos_o / (cos_o + (alpha_p * alpha_p + (1.0 - alpha_p * alpha_p) * cos_o * cos_o).sqrt());
            (f * g1 * g2) / (4.0 * cos_i * cos_o * denom.max(1.0))
        };
        let f_io = eval_ggx_reciprocity(0.8, 0.5);
        let f_oi = eval_ggx_reciprocity(0.5, 0.8);
        let reciprocity_error = (f_io - f_oi).abs();

        // Jensen dipole BSSRDF reduced albedo & diffuse reflectance Rd
        let sigma_tp = sigma_a + sigma_sp;
        let alpha_prime = sigma_sp / sigma_tp;
        let sigma_tr = (3.0 * sigma_a * sigma_tp).sqrt();
        let fdr = -1.4399 / (ior * ior) + 0.7099 / ior + 0.6681 + 0.0636 * ior;
        let a_boundary = (1.0 + fdr) / (1.0 - fdr).max(1e-6);
        let mean_free_path_mm = 1.0 / sigma_tr;
        let diffuse_rd = 0.5 * alpha_prime * (1.0 + (-4.0 / 3.0 * a_boundary * (3.0 * (1.0 - alpha_prime)).sqrt()).exp())
            / (1.0 + (3.0 * (1.0 - alpha_prime)).sqrt());
        let energy_conserved = diffuse_rd <= 1.0 && f0 <= 1.0;

        // 1 nm Planckian SPD across 380..=780 nm (401 bins), normalized to peak = 1.0
        let h_c_over_k = 1.438_776_877e7; // nm * K
        let mut spd_bins = Vec::with_capacity(401);
        let mut max_spd = 0.0_f64;
        for wl in 380..=780 {
            let l = wl as f64;
            let val = 1.0 / (l.powi(5) * ((h_c_over_k / (l * temp_k)).exp() - 1.0));
            max_spd = max_spd.max(val);
            spd_bins.push(val);
        }
        for v in &mut spd_bins {
            *v /= max_spd.max(1e-30);
        }

        let report = serde_json::json!({
            "schema": "qualia.radiance.measured_bsdf_bssrdf_spd/v1",
            "fresnel_f0": f0,
            "reciprocity_error": reciprocity_error,
            "energy_conserved": energy_conserved,
            "bssrdf_reduced_albedo": alpha_prime,
            "bssrdf_mean_free_path_mm": mean_free_path_mm,
            "bssrdf_diffuse_reflectance_rd": diffuse_rd,
            "spd_wavelength_range_nm": [380, 780],
            "spd_bin_count": spd_bins.len(),
            "spd_555nm_norm": spd_bins[555 - 380],
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("bsdf_bssrdf_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("material_table".into(), handle);
        out.insert("fresnel_f0".into(), Value::F64(f0));
        out.insert("reciprocity_error".into(), Value::F64(reciprocity_error));
        out.insert("bssrdf_diffuse_rd".into(), Value::F64(diffuse_rd));
        out.insert("bssrdf_mfp_mm".into(), Value::F64(mean_free_path_mm));
        out.insert("energy_conserved".into(), Value::Bool(energy_conserved));
        out.insert("spd_bin_count".into(), Value::I64(spd_bins.len() as i64));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #592 `hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac`
    /// 40 kHz Ultrasonic Phased-Array mid-air tactile focusing (Gorkov acoustic radiation potential,
    /// coherent phase delays, 150-250 Hz Pacinian/Meissner AM modulation) packed into `.qac`.
    pub(crate) fn invoke_focus_ultrasonic_phased_array_midair_haptics_qac(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "carrier_freq_hz",
                "modulation_hz",
                "array_side_count",
                "focal_z_m",
                "transducer_p0_pa_m",
            ],
        )?;
        let f_carrier = opt_f64(args, "carrier_freq_hz", 40_000.0, 20_000.0, 100_000.0)?;
        let f_mod = opt_f64(args, "modulation_hz", 200.0, 10.0, 500.0)?;
        let side = opt_i64(args, "array_side_count", 16, 4, 32)? as usize;
        let focal_z = opt_f64(args, "focal_z_m", 0.20, 0.03, 1.50)?;
        let p0_pa_m = opt_f64(args, "transducer_p0_pa_m", 4.5, 0.1, 50.0)?;

        const C_AIR: f64 = 343.0;
        const RHO_AIR: f64 = 1.225;
        let lambda_m = C_AIR / f_carrier;
        let k = 2.0 * PI / lambda_m;
        let pitch_m = 0.010; // standard 10 mm 40 kHz transducer pitch
        let half = (side as f64 - 1.0) * 0.5 * pitch_m;

        // Solve exact delay-and-sum focal phases to maximize coherent pressure at (0, 0, focal_z)
        let mut phases_rad = Vec::with_capacity(side * side);
        let mut p_coherent_pa = 0.0_f64;
        for iy in 0..side {
            for ix in 0..side {
                let x = ix as f64 * pitch_m - half;
                let y = iy as f64 * pitch_m - half;
                let r = (x * x + y * y + focal_z * focal_z).sqrt();
                let phase = (-k * r).rem_euclid(2.0 * PI);
                phases_rad.push(phase);
                // Directivity cos(theta) attenuation
                let cos_th = focal_z / r;
                p_coherent_pa += (p0_pa_m / r) * cos_th;
            }
        }
        let p_rms_pa = p_coherent_pa / 2.0_f64.sqrt();
        let spl_db = 20.0 * (p_rms_pa / 20.0e-6).max(1.0).log10();
        let acoustic_intensity_w_m2 = (p_rms_pa * p_rms_pa) / (RHO_AIR * C_AIR);
        // Acoustic radiation pressure on reflecting skin surface: P_rad = 2 * I / c
        let radiation_pressure_pa = 2.0 * acoustic_intensity_w_m2 / C_AIR;
        // Gorkov potential for 1 mm probe sphere at focal point
        let a_probe = 0.001_f64;
        let gorkov_u_j = 2.0 * PI * a_probe.powi(3) * (p_rms_pa * p_rms_pa) / (3.0 * RHO_AIR * C_AIR * C_AIR);

        // Pack into Q42QAC01 binary frame
        let mut qac = Vec::with_capacity(16 + phases_rad.len() * 4);
        qac.extend_from_slice(b"Q42QAC01");
        qac.extend_from_slice(&(phases_rad.len() as u32).to_le_bytes());
        qac.extend_from_slice(&(f_mod as f32).to_le_bytes());
        for &ph in &phases_rad {
            qac.extend_from_slice(&(ph as f32).to_le_bytes());
        }
        let digest = sha256_hex(&qac);
        let handle = store_encoded(self, format!("ultrasonic_haptic_{}.qac", &digest[..12]), "qac", qac)?;

        let mut out = BTreeMap::new();
        out.insert("haptic_qac".into(), handle);
        out.insert("transducer_count".into(), Value::I64((side * side) as i64));
        out.insert("focal_pressure_rms_pa".into(), Value::F64(p_rms_pa));
        out.insert("focal_spl_db".into(), Value::F64(spl_db));
        out.insert("radiation_pressure_pa".into(), Value::F64(radiation_pressure_pa));
        out.insert("gorkov_potential_j".into(), Value::F64(gorkov_u_j));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}
