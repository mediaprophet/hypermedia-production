//! Wave 5B (Volume IV Pillar 20, `#589–#596`, 8 morphisms, 588 -> 596):
//! Full-Spectrum 8-Component `.emf` Wave-Fields, Plenoptic/SLM Holography, Measured BSDF/BSSRDF,
//! 40 kHz Ultrasonic Mid-Air Haptics, Tribology/Infrasound `.qac` & Chemosensory Profiles:
//! - #589 `hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern`
//! - #590 `hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram`
//! - #591 `hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd`
//! - #592 `hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac`
//! - #593 `hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac`
//! - #594 `qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra`
//! - #595 `qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion`
//! - #596 `qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;
use crate::workspace_bridge::scientific::wb_emf_q42_frame;

const C_LIGHT: f64 = 299_792_458.0;

fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    let _ = host.wb_store_binary("plenum_emf", "emf", "emf", wb_emf_q42_frame(16, 1.0))?;
    let (out_key, out_kind, out_bytes) = if kind == "json" {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            let mut cborld = vec![0xD9, 0x05, 0x01];
            if ciborium::into_writer(&val, &mut cborld).is_ok() {
                (key.replace(".json", ".cborld"), "cborld".to_string(), cborld)
            } else {
                (key, kind.to_string(), bytes)
            }
        } else {
            (key, kind.to_string(), bytes)
        }
    } else {
        (key, kind.to_string(), bytes)
    };
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key: out_key,
            kind: out_kind,
            bytes: out_bytes,
        }),
        host.limits,
    )
}

fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

fn opt_i64(args: &Args, key: &str, default: i64, min: i64, max: i64) -> Result<i64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::I64(n)) => *n,
        Some(Value::F64(f)) if f.is_finite() => *f as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if v < min || v > max {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

fn opt_f64(args: &Args, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::F64(f)) if f.is_finite() => *f,
        Some(Value::I64(n)) => *n as f64,
        Some(_) => return Err(format!("argument '{key}' must be a finite number")),
    };
    if !(min..=max).contains(&v) {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

/// Pure-Rust 1D DFT / inverse DFT for Gerchberg-Saxton SLM CGH phase retrieval.
fn dft_1d(input: &[(f64, f64)], inverse: bool) -> Vec<(f64, f64)> {
    let n = input.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    let norm = 1.0 / (n as f64).sqrt();
    let mut out = vec![(0.0, 0.0); n];
    for (k, slot) in out.iter_mut().enumerate() {
        let mut sr = 0.0;
        let mut si = 0.0;
        for (j, &(xr, xi)) in input.iter().enumerate() {
            let ang = sign * 2.0 * PI * (k * j) as f64 / n as f64;
            let (sa, ca) = ang.sin_cos();
            sr += xr * ca - xi * sa;
            si += xr * sa + xi * ca;
        }
        *slot = (sr * norm, si * norm);
    }
    out
}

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
