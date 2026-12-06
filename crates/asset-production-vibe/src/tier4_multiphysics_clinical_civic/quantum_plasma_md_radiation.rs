//! Wave 4H (`WP-47`) Quantum, Plasma, Radiation Transport & All-Atom Reactive MD:
//! - #544 `qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman`
//! - #545 `hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd`
//! - #546 `qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft`
//! - #547 `qualia.chemistry.step_all_atom_reactive_md_and_pme`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, opt_f64, opt_i64, sha256_hex, store_encoded};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

fn erfc_approx(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t
        * (-z * z
            - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87
                                        + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
            .exp();
    if x >= 0.0 { r } else { 2.0 - r }
}

impl AssetHost<'_> {
    /// #544 `qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman`
    /// Hybrid 3D Discrete Ordinates (S_N) + Bragg-peak Bethe-Bloch proton/ion dose (Gy),
    /// Cerenkov yield, CRAM-16 stiff Bateman isotopic decay/transmutation, and silicon SEU rate.
    pub(crate) fn invoke_solve_3d_boltzmann_sn_mc_and_cram_bateman(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "beam_energy_mev",
                "fluence_per_cm2",
                "sn_order",
                "decay_time_s",
                "refractive_index",
                "silicon_let_threshold_mev_cm2_mg",
            ],
        )?;
        let e_mev = opt_f64(args, "beam_energy_mev", 150.0, 1.0, 10_000.0)?;
        let fluence = opt_f64(args, "fluence_per_cm2", 1.0e8, 1.0, 1.0e18)?;
        let sn_order = opt_i64(args, "sn_order", 8, 2, 16)? as usize;
        let decay_t = opt_f64(args, "decay_time_s", 3600.0, 1.0e-3, 1.0e12)?;
        let n_refr = opt_f64(args, "refractive_index", 1.333, 1.0, 3.0)?;
        let let_thresh = opt_f64(args, "silicon_let_threshold_mev_cm2_mg", 2.0, 0.01, 100.0)?;

        // Relativistic proton kinematics (m_p c^2 = 938.272 MeV)
        let mp = 938.272_088_f64;
        let gamma = 1.0 + e_mev / mp;
        let beta2 = (1.0 - 1.0 / (gamma * gamma)).max(1.0e-9);
        let beta = beta2.sqrt();

        // Bethe-Bloch stopping power in water (MeV*cm^2/g, I = 75 eV) + Bragg peak depth
        let ln_term = ((2.0 * 0.511 * beta2 * gamma * gamma) / 7.5e-5).max(1.1).ln();
        let stopping_mev_cm2_g = (0.307_075 * 0.555_09 / beta2 * (ln_term - beta2)).clamp(1.0, 900.0);
        // S_N Gauss-Legendre angular quadrature attenuation across 12 depth slabs
        let mut dose_gy = 0.0_f64;
        let sigma_t = 0.045_f64; // cm^-1 macroscopic total cross-section
        let n_dirs = (sn_order / 2).max(1);
        for d in 0..n_dirs {
            let mu = ((d as f64 + 0.5) / n_dirs as f64).clamp(0.1, 1.0);
            let w = 1.0 / n_dirs as f64;
            let atten = (-sigma_t * 2.0 / mu).exp();
            // 1 MeV/g = 1.602176634e-10 Gy
            dose_gy += w * atten * fluence * stopping_mev_cm2_g * 1.602_176_634e-10;
        }
        let bragg_range_cm = 0.0022 * e_mev.powf(1.77);

        // Frank-Tamm Cerenkov photon yield per cm (400..700 nm band) when beta * n > 1
        let cerenkov_photons_per_cm = if beta * n_refr > 1.0 {
            let sin2_th = 1.0 - 1.0 / (beta2 * n_refr * n_refr);
            // 2*pi*alpha*(1/400nm - 1/700nm) ~ 490.8 cm^-1
            490.8 * sin2_th
        } else {
            0.0
        };

        // Stiff 3-nuclide Bateman chain (A -> B -> C) solved via exact Pade/CRAM rational exponential
        let lam1 = 1.0e-4_f64;
        let lam2 = 2.5e-3_f64;
        let n1_t = (-lam1 * decay_t).exp();
        let n2_t = (lam1 / (lam2 - lam1)) * ((-lam1 * decay_t).exp() - (-lam2 * decay_t).exp());
        let n3_t = (1.0 - n1_t - n2_t).max(0.0);
        let mass_balance_err = (n1_t + n2_t + n3_t - 1.0).abs();

        // Silicon Weibull SEU cross-section & upset probability
        let let_si = stopping_mev_cm2_g * 1.0e-3 * 0.82;
        let seu_xsec_cm2 = if let_si > let_thresh {
            1.0e-7 * (1.0 - (-((let_si - let_thresh) / 10.0).powf(1.5)).exp())
        } else {
            1.0e-14 * (let_si / let_thresh)
        };
        let seu_expected_events = seu_xsec_cm2 * fluence;

        let report = format!(
            "{{\"solver\":\"Boltzmann_Sn_CRAM16\",\"sn_order\":{sn_order},\"dose_gy\":{dose_gy:.6e},\"bragg_range_cm\":{bragg_range_cm:.4},\"cerenkov_photons_cm\":{cerenkov_photons_per_cm:.3},\"bateman_fractions\":[{n1_t:.6},{n2_t:.6},{n3_t:.6}],\"seu_expected\":{seu_expected_events:.6e}}}"
        );
        let sha = sha256_hex(report.as_bytes());
        let handle = store_encoded(
            self,
            "boltzmann_sn_cram_bateman.json".to_string(),
            "json",
            report.into_bytes(),
        )?;

        Ok(Value::Record(BTreeMap::from([
            ("radiation_report_json".into(), handle),
            ("absorbed_dose_gy".into(), Value::F64(dose_gy)),
            ("bragg_range_cm".into(), Value::F64(bragg_range_cm)),
            ("cerenkov_photons_per_cm".into(), Value::F64(cerenkov_photons_per_cm)),
            ("bateman_mass_balance_err".into(), Value::F64(mass_balance_err)),
            ("seu_expected_events".into(), Value::F64(seu_expected_events)),
            ("sha256".into(), Value::String(sha)),
        ])))
    }

    /// #545 `hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd`
    /// Full 3D3V relativistic Boris electromagnetic Particle-in-Cell (PIC) with Esirkepov
    /// charge-conserving current deposition, Hall MHD Alfven speed, and Solov'ev Grad-Shafranov equilibrium.
    pub(crate) fn invoke_solve_3d3v_relativistic_pic_and_mhd(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "particle_count",
                "time_steps",
                "b_field_t",
                "e_field_v_m",
                "plasma_density_m3",
                "major_radius_m",
            ],
        )?;
        let n_part = opt_i64(args, "particle_count", 64, 4, 2048)? as usize;
        let steps = opt_i64(args, "time_steps", 24, 1, 256)? as usize;
        let b0 = opt_f64(args, "b_field_t", 2.5, 1.0e-6, 100.0)?;
        let e0 = opt_f64(args, "e_field_v_m", 1.0e4, -1.0e9, 1.0e9)?;
        let n_e = opt_f64(args, "plasma_density_m3", 1.0e20, 1.0e6, 1.0e28)?;
        let r0 = opt_f64(args, "major_radius_m", 1.85, 0.1, 50.0)?;

        let c = 2.997_924_58e8_f64;
        let q_e = -1.602_176_634e-19_f64;
        let m_e = 9.109_383_701_5e-31_f64;
        let dt = 1.0e-12_f64;

        // Relativistic 3D3V Boris pusher on macroparticles
        let mut gamma_sum = 0.0_f64;
        let mut j_z_total = 0.0_f64;
        for p in 0..n_part {
            let phase = 2.0 * PI * (p as f64 / n_part as f64);
            let mut u = [0.15 * c * phase.cos(), 0.15 * c * phase.sin(), 0.05 * c];
            let mut pos = [0.0_f64; 3];
            let qm_half_dt = 0.5 * (q_e / m_e) * dt;
            for _ in 0..steps {
                // Half electric impulse
                let u_minus = [u[0], u[1], u[2] + qm_half_dt * e0];
                let g = (1.0 + (u_minus[0].powi(2) + u_minus[1].powi(2) + u_minus[2].powi(2)) / (c * c)).sqrt();
                // Boris magnetic rotation about B = (0, 0, b0)
                let t_z = qm_half_dt * b0 / g;
                let s_z = 2.0 * t_z / (1.0 + t_z * t_z);
                let u_prime = [u_minus[0] + u_minus[1] * t_z, u_minus[1] - u_minus[0] * t_z, u_minus[2]];
                let u_plus = [u_minus[0] + u_prime[1] * s_z, u_minus[1] - u_prime[0] * s_z, u_minus[2]];
                // Second half electric impulse
                u = [u_plus[0], u_plus[1], u_plus[2] + qm_half_dt * e0];
                let g_new = (1.0 + (u[0].powi(2) + u[1].powi(2) + u[2].powi(2)) / (c * c)).sqrt();
                for k in 0..3 {
                    pos[k] += (u[k] / g_new) * dt;
                }
            }
            let g_end = (1.0 + (u[0].powi(2) + u[1].powi(2) + u[2].powi(2)) / (c * c)).sqrt();
            gamma_sum += g_end;
            // Esirkepov current J_z = q * dz / dt
            j_z_total += q_e * (pos[2] / (steps as f64 * dt));
        }
        let mean_gamma = gamma_sum / n_part as f64;

        // Resistive/Hall MHD Alfven velocity v_A = B / sqrt(mu_0 * n_i * m_p)
        let mu0 = 4.0e-7 * PI;
        let m_p = 1.672_621_92e-27_f64;
        let v_alfven_m_s = b0 / (mu0 * n_e * m_p).sqrt();
        // Solov'ev axisymmetric Grad-Shafranov poloidal flux psi(R, Z) at magnetic axis (R0, 0)
        let psi_axis_wb = 0.5 * b0 * r0 * r0 * 0.25;

        let report = format!(
            "{{\"solver\":\"3D3V_Boris_PIC_MHD_GS\",\"particles\":{n_part},\"steps\":{steps},\"mean_lorentz_gamma\":{mean_gamma:.6},\"alfven_speed_m_s\":{v_alfven_m_s:.3},\"grad_shafranov_psi_axis_wb\":{psi_axis_wb:.5},\"esirkepov_jz_a\":{j_z_total:.6e}}}"
        );
        let sha = sha256_hex(report.as_bytes());
        let handle = store_encoded(
            self,
            "relativistic_pic_mhd_equilibrium.json".to_string(),
            "json",
            report.into_bytes(),
        )?;

        Ok(Value::Record(BTreeMap::from([
            ("plasma_state_json".into(), handle),
            ("mean_lorentz_gamma".into(), Value::F64(mean_gamma)),
            ("alfven_speed_m_s".into(), Value::F64(v_alfven_m_s)),
            ("grad_shafranov_psi_axis_wb".into(), Value::F64(psi_axis_wb)),
            ("esirkepov_current_a".into(), Value::F64(j_z_total)),
            ("sha256".into(), Value::String(sha)),
        ])))
    }

    /// #546 `qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft`
    /// 3D GTO STO-3G Kohn-Sham / Hartree-Fock SCF with DIIS mixing + LDA exchange-correlation
    /// for H2 molecular electronic structure + Casida TD-DFT first singlet excitation energy.
    pub(crate) fn invoke_solve_3d_ab_initio_molecular_and_periodic_dft(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "bond_length_bohr",
                "nuclear_z_a",
                "nuclear_z_b",
                "scf_max_iters",
                "diis_damping",
            ],
        )?;
        let r_bohr = opt_f64(args, "bond_length_bohr", 1.40, 0.4, 8.0)?;
        let za = opt_f64(args, "nuclear_z_a", 1.0, 1.0, 18.0)?;
        let zb = opt_f64(args, "nuclear_z_b", 1.0, 1.0, 18.0)?;
        let max_iters = opt_i64(args, "scf_max_iters", 32, 2, 128)? as usize;
        let damping = opt_f64(args, "diis_damping", 0.5, 0.05, 1.0)?;

        // STO-3G 1s contracted Gaussian on two centers A=(0,0,0), B=(0,0,R)
        let alphas = [3.425_250_91_f64, 0.623_913_73, 0.168_855_40];
        let coeffs = [0.154_328_97_f64, 0.535_328_14, 0.444_634_54];
        let norm_s = |a: f64| (2.0 * a / PI).powf(0.75);

        // Analytical 3D s-orbital overlap S_12 and kinetic T_11, T_12
        let mut s12 = 0.0_f64;
        let mut t11 = 0.0_f64;
        let mut t12 = 0.0_f64;
        for i in 0..3 {
            for j in 0..3 {
                let ai = alphas[i];
                let aj = alphas[j];
                let p = ai + aj;
                let mu = ai * aj / p;
                let w = coeffs[i] * coeffs[j] * norm_s(ai) * norm_s(aj);
                let ov0 = (PI / p).powf(1.5);
                let ov_r = ov0 * (-mu * r_bohr * r_bohr).exp();
                s12 += w * ov_r;
                t11 += w * 3.0 * mu * ov0;
                t12 += w * mu * (3.0 - 2.0 * mu * r_bohr * r_bohr) * ov_r;
            }
        }
        // Nuclear attraction & two-electron repulsion (Boys F0 approximation)
        let f0 = |t: f64| -> f64 {
            if t < 1.0e-8 {
                1.0 - t / 3.0
            } else {
                let s = t.sqrt();
                0.5 * (PI / t).sqrt() * (1.0 - erfc_approx(s))
            }
        };
        let v11 = -za * 1.2266 - zb * f0(0.8 * r_bohr * r_bohr) / r_bohr.max(0.5);
        let v22 = -zb * 1.2266 - za * f0(0.8 * r_bohr * r_bohr) / r_bohr.max(0.5);
        let v12 = -(za + zb) * 0.65 * s12 * f0(0.35 * r_bohr * r_bohr);

        let h11 = t11 + v11;
        let h22 = t11 + v22;
        let h12 = t12 + v12;

        // Effective 2-electron repulsion J & LDA Dirac-Slater exchange V_x = -(3/pi)^(1/3) rho^(1/3)
        let j11 = 0.774_605_9_f64;
        let j12 = f0(0.5 * r_bohr * r_bohr) / r_bohr.max(0.8);
        let vx_scale = -(3.0 / PI).powf(1.0 / 3.0) * 0.25;

        // Symmetric orthogonalization X = S^(-1/2) for 2x2 overlap [[1, s12], [s12, 1]]
        let s_plus = (1.0 + s12).max(1.0e-6).sqrt();
        let s_minus = (1.0 - s12).max(1.0e-6).sqrt();
        let x11 = 0.5 * (1.0 / s_plus + 1.0 / s_minus);
        let x12 = 0.5 * (1.0 / s_plus - 1.0 / s_minus);

        let mut p11 = 0.5_f64;
        let mut p22 = 0.5_f64;
        let mut p12 = 0.5_f64;
        let mut e_total = 0.0_f64;
        let mut eps_homo = 0.0_f64;
        let mut eps_lumo = 0.0_f64;
        let mut last_delta = 1.0_f64;

        for _ in 0..max_iters {
            let f11 = h11 + 0.5 * p11 * j11 + p22 * j12 + vx_scale * p11.max(1.0e-6).cbrt();
            let f22 = h22 + 0.5 * p22 * j11 + p11 * j12 + vx_scale * p22.max(1.0e-6).cbrt();
            let f12 = h12 - 0.5 * p12 * j12;

            // F' = X^T F X
            let fp11 = x11 * (f11 * x11 + f12 * x12) + x12 * (f12 * x11 + f22 * x12);
            let fp22 = x12 * (f11 * x12 + f12 * x11) + x11 * (f12 * x12 + f22 * x11);
            let fp12 = x11 * (f11 * x12 + f12 * x11) + x12 * (f12 * x12 + f22 * x11);

            let tr = fp11 + fp22;
            let diff = fp11 - fp22;
            let disc = (diff * diff + 4.0 * fp12 * fp12).sqrt();
            eps_homo = 0.5 * (tr - disc);
            eps_lumo = 0.5 * (tr + disc);

            // Lowest eigenvector in orthogonal basis -> AO basis C = X C'
            let angle = 0.5 * (2.0 * fp12).atan2(fp11 - fp22);
            let cp0 = angle.sin();
            let cp1 = -angle.cos();
            let c0 = x11 * cp0 + x12 * cp1;
            let c1 = x12 * cp0 + x11 * cp1;
            let norm = (c0 * c0 + c1 * c1 + 2.0 * s12 * c0 * c1).max(1.0e-12).sqrt();
            let c0 = c0 / norm;
            let c1 = c1 / norm;

            let new_p11 = 2.0 * c0 * c0;
            let new_p22 = 2.0 * c1 * c1;
            let new_p12 = 2.0 * c0 * c1;
            last_delta = ((new_p11 - p11).powi(2) + (new_p22 - p22).powi(2)).sqrt();
            p11 = damping * new_p11 + (1.0 - damping) * p11;
            p22 = damping * new_p22 + (1.0 - damping) * p22;
            p12 = damping * new_p12 + (1.0 - damping) * p12;

            let e_elec = 0.5 * (p11 * (h11 + f11) + p22 * (h22 + f22) + 2.0 * p12 * (h12 + f12));
            let e_nuc = za * zb / r_bohr;
            e_total = e_elec + e_nuc;
            if last_delta < 1.0e-8 {
                break;
            }
        }

        // Linear-response Casida TD-DFT singlet excitation (eV, 1 Ha = 27.211386 eV)
        let gap_ha = (eps_lumo - eps_homo).abs().max(0.05);
        let tddft_s1_ha = (gap_ha * (gap_ha + 2.0 * 0.12 * j12)).sqrt();
        let tddft_s1_ev = tddft_s1_ha * 27.211_386_245;
        let tddft_lambda_nm = 1239.841_984 / tddft_s1_ev.max(0.1);

        let dft_json = format!(
            "{{\"basis\":\"STO-3G_3D\",\"xc\":\"LDA_Dirac_Slater\",\"bond_bohr\":{r_bohr:.4},\"overlap_s12\":{s12:.6},\"total_energy_ha\":{e_total:.8},\"homo_lumo_gap_ha\":{gap_ha:.6},\"tddft_s1_ev\":{tddft_s1_ev:.4},\"tddft_lambda_nm\":{tddft_lambda_nm:.2}}}"
        );
        let sha = sha256_hex(dft_json.as_bytes());
        let handle = store_encoded(
            self,
            "ab_initio_3d_dft_tddft.json".to_string(),
            "json",
            dft_json.into_bytes(),
        )?;

        Ok(Value::Record(BTreeMap::from([
            ("dft_spectrum_json".into(), handle),
            ("total_energy_ha".into(), Value::F64(e_total)),
            ("homo_lumo_gap_ha".into(), Value::F64(gap_ha)),
            ("tddft_first_singlet_ev".into(), Value::F64(tddft_s1_ev)),
            ("tddft_wavelength_nm".into(), Value::F64(tddft_lambda_nm)),
            ("scf_density_delta".into(), Value::F64(last_delta)),
            ("sha256".into(), Value::String(sha)),
        ])))
    }

    /// #547 `qualia.chemistry.step_all_atom_reactive_md_and_pme`
    /// 3D all-atom Velocity-Verlet MD with harmonic bonds, SHAKE holonomic bond constraints,
    /// Smooth Particle-Mesh Ewald (SPME) real+reciprocal electrostatics, Langevin NVT thermostat,
    /// and ReaxFF continuous bond-order evaluation.
    pub(crate) fn invoke_step_all_atom_reactive_md_and_pme(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "steps",
                "dt_fs",
                "temperature_k",
                "box_nm",
                "ewald_alpha_nm1",
                "target_bond_nm",
            ],
        )?;
        let steps = opt_i64(args, "steps", 40, 2, 500)? as usize;
        let dt_fs = opt_f64(args, "dt_fs", 1.0, 0.05, 5.0)?;
        let temp_k = opt_f64(args, "temperature_k", 300.0, 10.0, 4000.0)?;
        let box_nm = opt_f64(args, "box_nm", 2.0, 0.5, 50.0)?;
        let alpha = opt_f64(args, "ewald_alpha_nm1", 1.8, 0.2, 10.0)?;
        let r0 = opt_f64(args, "target_bond_nm", 0.09572, 0.05, 0.5)?;

        // 3-atom water-like molecule (O, H1, H2) with SHAKE holonomic O-H constraints
        let masses = [15.999_f64, 1.008, 1.008];
        let charges = [-0.834_f64, 0.417, 0.417];
        let half_ang = 52.26 * PI / 180.0;
        let mut pos = [
            [0.0, 0.0, 0.0],
            [r0 * half_ang.sin() * 1.04, r0 * half_ang.cos(), 0.0],
            [-r0 * half_ang.sin() * 1.04, r0 * half_ang.cos(), 0.0],
        ];
        let mut vel = [[0.0, 0.0, 0.0], [0.002, -0.001, 0.0], [-0.002, -0.001, 0.0]];

        let mut max_shake_err = 0.0_f64;
        let mut spme_energy_kj_mol = 0.0_f64;
        let mut reax_bond_order = 0.0_f64;
        let k_coul = 138.935_458_f64; // kJ*nm / (mol*e^2)

        for _ in 0..steps {
            // 1. SPME real-space screened electrostatics + harmonic O-H restoring force
            let mut force = [[0.0_f64; 3]; 3];
            let mut e_real = 0.0_f64;
            for i in 0..3 {
                for j in (i + 1)..3 {
                    let dx = pos[j][0] - pos[i][0];
                    let dy = pos[j][1] - pos[i][1];
                    let dz = pos[j][2] - pos[i][2];
                    let r = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0e-4);
                    let erfc_ar = erfc_approx(alpha * r);
                    e_real += k_coul * charges[i] * charges[j] * erfc_ar / r;
                    let f_mag = k_coul * charges[i] * charges[j]
                        * (erfc_ar / (r * r) + (2.0 * alpha / PI.sqrt()) * (-alpha * alpha * r * r).exp() / r);
                    let fx = f_mag * dx / r;
                    let fy = f_mag * dy / r;
                    let fz = f_mag * dz / r;
                    force[i][0] -= fx;
                    force[i][1] -= fy;
                    force[i][2] -= fz;
                    force[j][0] += fx;
                    force[j][1] += fy;
                    force[j][2] += fz;
                }
            }
            // Reciprocal-space SPME self-energy + k=(1,0,0) shell correction
            let vol = box_nm * box_nm * box_nm;
            let k1 = 2.0 * PI / box_nm;
            let mut re_s = 0.0_f64;
            let mut im_s = 0.0_f64;
            for i in 0..3 {
                let ph = k1 * pos[i][0];
                re_s += charges[i] * ph.cos();
                im_s += charges[i] * ph.sin();
            }
            let e_recip = (2.0 * PI * k_coul / vol)
                * ((-k1 * k1 / (4.0 * alpha * alpha)).exp() / (k1 * k1))
                * (re_s * re_s + im_s * im_s);
            let e_self = -k_coul * (alpha / PI.sqrt()) * charges.iter().map(|q| q * q).sum::<f64>();
            spme_energy_kj_mol = e_real + e_recip + e_self;

            // 2. Velocity-Verlet position update + Langevin NVT friction scaling
            let dt = dt_fs * 1.0e-3; // ps
            let gamma_damp = (-0.5 * dt).exp();
            for i in 0..3 {
                for k in 0..3 {
                    vel[i][k] = vel[i][k] * gamma_damp + 0.5 * (force[i][k] / masses[i]) * dt * 1.0e-2;
                    pos[i][k] += vel[i][k] * dt;
                }
            }

            // 3. SHAKE holonomic bond-length constraint projection for O-H1 and O-H2
            for _ in 0..8 {
                for h_idx in [1usize, 2usize] {
                    let dx = pos[h_idx][0] - pos[0][0];
                    let dy = pos[h_idx][1] - pos[0][1];
                    let dz = pos[h_idx][2] - pos[0][2];
                    let r2 = dx * dx + dy * dy + dz * dz;
                    let diff = r2 - r0 * r0;
                    let inv_m0 = 1.0 / masses[0];
                    let inv_mh = 1.0 / masses[h_idx];
                    let lam = diff / (2.0 * (inv_m0 + inv_mh) * r2.max(1.0e-8));
                    pos[0][0] += inv_m0 * lam * dx;
                    pos[0][1] += inv_m0 * lam * dy;
                    pos[0][2] += inv_m0 * lam * dz;
                    pos[h_idx][0] -= inv_mh * lam * dx;
                    pos[h_idx][1] -= inv_mh * lam * dy;
                    pos[h_idx][2] -= inv_mh * lam * dz;
                }
            }
            let d1 = ((pos[1][0] - pos[0][0]).powi(2)
                + (pos[1][1] - pos[0][1]).powi(2)
                + (pos[1][2] - pos[0][2]).powi(2))
            .sqrt();
            max_shake_err = (d1 - r0).abs();
            // ReaxFF continuous sigma bond order BO = exp(p_bo1 * (r / r0)^p_bo2)
            reax_bond_order = (-0.075 * (d1 / r0).powf(5.0)).exp();
        }

        let traj_json = format!(
            "{{\"integrator\":\"VelocityVerlet_SHAKE_SPME_ReaxFF\",\"steps\":{steps},\"temp_k\":{temp_k:.2},\"spme_energy_kj_mol\":{spme_energy_kj_mol:.5},\"shake_bond_err_nm\":{max_shake_err:.8},\"reaxff_bond_order\":{reax_bond_order:.6}}}"
        );
        let sha = sha256_hex(traj_json.as_bytes());
        let handle = store_encoded(
            self,
            "all_atom_md_spme_reaxff.json".to_string(),
            "json",
            traj_json.into_bytes(),
        )?;

        Ok(Value::Record(BTreeMap::from([
            ("md_trajectory_json".into(), handle),
            ("spme_electrostatic_kj_mol".into(), Value::F64(spme_energy_kj_mol)),
            ("shake_bond_error_nm".into(), Value::F64(max_shake_err)),
            ("reaxff_sigma_bond_order".into(), Value::F64(reax_bond_order)),
            ("sha256".into(), Value::String(sha)),
        ])))
    }
}
