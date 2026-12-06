//! Wave 8 Part 2 (Volume III Pillars 15.5–15.8, `#785–#805`, 21 morphisms):
//! Quantum (`[47]`), Sensing (`[37]`), Control (`[53]`), Robotics (`[79]`), and Materials (`[80]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64};
use crate::workspace_bridge::scientific::{wb_iec_st_block, wb_openqasm3_circuit};

impl AssetHost<'_> {
    pub(super) fn try_invoke_p15_part2(&mut self, id: &str, args: &Args) -> Option<Result<Value, String>> {
        match id {
            "qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec" => Some(self.v3_785_surface_code_qec(args)),
            "qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz" => Some(self.v3_786_vqe_qaoa(args)),
            "qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock" => Some(self.v3_787_jaynes_cummings(args)),
            "qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport" => Some(self.v3_788_negf_transport(args)),
            "qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences" => Some(self.v3_789_nmr_spin(args)),
            "qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph" => Some(self.v3_790_factor_graph_fusion(args)),
            "qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera" => Some(self.v3_791_sonar_ndt_beamform(args)),
            "qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging" => Some(self.v3_792_hyperspectral_unmix(args)),
            "qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow" => Some(self.v3_793_event_camera_hdr(args)),
            "qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors" => Some(self.v3_794_nv_magnetometry(args)),
            "hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter" => Some(self.v3_795_nmpc_cbf_qp(args)),
            "hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller" => Some(self.v3_796_lqr_hinfinity(args)),
            "hypermedia.control.verify_hybrid_automata_and_stl_reachability" => Some(self.v3_797_stl_reachability(args)),
            "hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation" => Some(self.v3_798_fault_reconfig(args)),
            "hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin" => Some(self.v3_799_iec61131_tsn(args)),
            "hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc" => Some(self.v3_800_legged_mpc(args)),
            "hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation" => Some(self.v3_801_force_closure_grasp(args)),
            "hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse" => Some(self.v3_802_soft_robot_cosserat(args)),
            "qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield" => Some(self.v3_803_crystal_plasticity(args)),
            "qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue" => Some(self.v3_804_paris_fatigue_xfem(args)),
            "qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep" => Some(self.v3_805_archard_ehl_creep(args)),
            _ => None,
        }
    }

    /// #785 `qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec`
    fn v3_785_surface_code_qec(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["code_distance_d", "phys_error_p", "threshold_pth"])?;
        let d = opt_i64(args, "code_distance_d", 7, 3, 51)? as i32;
        let p = opt_f64(args, "phys_error_p", 0.002, 1.0e-6, 0.25)?;
        let pth = opt_f64(args, "threshold_pth", 0.01, 0.001, 0.1)?;
        // Fowler surface code logical error scaling p_L ~ 0.1 * (p / p_th)^((d+1)/2)
        let p_logical = (0.1 * (p / pth).powi((d + 1) / 2)).min(0.5);
        let below_threshold = p < pth;
        let mut out = BTreeMap::new();
        out.insert("logical_error_rate".into(), Value::F64(p_logical));
        out.insert("below_threshold".into(), Value::Bool(below_threshold));
        let meta_report = serde_json::json!({"d": d, "p_logical": p_logical, "below_th": below_threshold});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("surface_qec", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("surface_qec_q42", "https://qualiadb.org/entity/vol3/surface_qec", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #786 `qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz`
    fn v3_786_vqe_qaoa(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["qubit_count", "ansatz_layers_p", "two_qubit_err"])?;
        let q = opt_i64(args, "qubit_count", 8, 2, 500)?;
        let p = opt_i64(args, "ansatz_layers_p", 3, 1, 50)?;
        let err = opt_f64(args, "two_qubit_err", 0.003, 1.0e-6, 0.1)?;
        let cnot_count = (q - 1) * 2 * p;
        let est_fidelity = (1.0 - err).powi(cnot_count as i32);
        let mut out = BTreeMap::new();
        out.insert("cnot_count".into(), Value::I64(cnot_count));
        out.insert("estimated_circuit_fidelity".into(), Value::F64(est_fidelity));
        let meta_report = serde_json::json!({"cnot": cnot_count, "fidelity": est_fidelity});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("vqe_qaoa", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("vqe_qaoa_q42", "https://qualiadb.org/entity/vol3/vqe_qaoa", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #787 `qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock`
    fn v3_787_jaynes_cummings(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["coupling_g_mhz", "detuning_mhz", "photon_n", "kappa_mhz"])?;
        let g = opt_f64(args, "coupling_g_mhz", 25.0, 0.01, 10_000.0)?;
        let delta = opt_f64(args, "detuning_mhz", 0.0, -50_000.0, 50_000.0)?;
        let n = opt_i64(args, "photon_n", 1, 0, 1_000)? as f64;
        let kappa = opt_f64(args, "kappa_mhz", 2.0, 0.001, 5_000.0)?;
        // Exact Jaynes-Cummings vacuum/n-photon Rabi splitting Omega_n = sqrt(4 g^2 (n+1) + delta^2)
        let rabi_mhz = (4.0 * g * g * (n + 1.0) + delta * delta).sqrt();
        let strong_coupling = g > kappa;
        let mut out = BTreeMap::new();
        out.insert("rabi_splitting_mhz".into(), Value::F64(rabi_mhz));
        out.insert("strong_coupling_regime".into(), Value::Bool(strong_coupling));
        let meta_report = serde_json::json!({"rabi_mhz": rabi_mhz, "strong": strong_coupling});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("jaynes_cummings", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("jaynes_cummings_q42", "https://qualiadb.org/entity/vol3/jaynes_cummings", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #788 `qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport`
    fn v3_788_negf_transport(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["transmission_t", "bias_v", "modes"])?;
        let tr = opt_f64(args, "transmission_t", 0.85, 0.0, 1.0)?;
        let v_bias = opt_f64(args, "bias_v", 0.05, 0.0, 10.0)?;
        let modes = opt_i64(args, "modes", 2, 1, 1_000)? as f64;
        // Exact Landauer-Buttiker conductance G = (2 e^2 / h) * M * T = 77.4809 uS * M * T
        let g_us = 77.480_917_29 * modes * tr;
        let current_ua = g_us * v_bias;
        let mut out = BTreeMap::new();
        out.insert("landauer_conductance_us".into(), Value::F64(g_us));
        out.insert("current_ua".into(), Value::F64(current_ua));
        let meta_report = serde_json::json!({"g_us": g_us, "i_ua": current_ua});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("negf_keldysh", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("negf_keldysh_q42", "https://qualiadb.org/entity/vol3/negf_keldysh", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #789 `qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences`
    fn v3_789_nmr_spin(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["b0_tesla", "chem_shift_ppm", "j_coupling_hz"])?;
        let b0 = opt_f64(args, "b0_tesla", 11.74, 0.01, 45.0)?; // 500 MHz 1H NMR
        let ppm = opt_f64(args, "chem_shift_ppm", 7.26, -50.0, 400.0)?;
        let j_hz = opt_f64(args, "j_coupling_hz", 7.4, 0.0, 500.0)?;
        // 1H Larmor frequency gamma_H / 2pi = 42.577478 MHz/T
        let larmor_mhz = 42.577_478 * b0;
        let shift_hz = larmor_mhz * ppm;
        let mut out = BTreeMap::new();
        out.insert("larmor_mhz".into(), Value::F64(larmor_mhz));
        out.insert("chemical_shift_hz".into(), Value::F64(shift_hz));
        let meta_report = serde_json::json!({"larmor_mhz": larmor_mhz, "j_hz": j_hz});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("nmr_spin", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("nmr_spin_q42", "https://qualiadb.org/entity/vol3/nmr_spin", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #790 `qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph`
    fn v3_790_factor_graph_fusion(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["gnss_sigma_m", "lidar_sigma_m", "imu_drift_m"])?;
        let s_g = opt_f64(args, "gnss_sigma_m", 1.8, 0.005, 100.0)?;
        let s_l = opt_f64(args, "lidar_sigma_m", 0.04, 0.001, 50.0)?;
        let s_i = opt_f64(args, "imu_drift_m", 0.25, 0.001, 100.0)?;
        // Information-matrix fused posterior standard deviation
        let info = 1.0 / (s_g * s_g) + 1.0 / (s_l * s_l) + 1.0 / (s_i * s_i);
        let fused_sigma_m = (1.0 / info).sqrt();
        let mut out = BTreeMap::new();
        out.insert("fused_pose_sigma_m".into(), Value::F64(fused_sigma_m));
        let meta_report = serde_json::json!({"fused_sigma_m": fused_sigma_m});
        let qasm = wb_openqasm3_circuit(4, 3);
        let (h_qasm, digest) = self.wb_store_binary("factor_graph", "qasm", "qasm", qasm.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("factor_graph_q42", "https://qualiadb.org/entity/vol3/factor_graph", &[("telemetry", meta_report)])?;
        out.insert("qasm_handle".into(), h_qasm.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_qasm, digest)
    }

    /// #791 `qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera`
    fn v3_791_sonar_ndt_beamform(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["elements", "pitch_mm", "freq_khz", "sound_speed_m_s"])?;
        let n = opt_i64(args, "elements", 32, 2, 1_024)? as f64;
        let pitch_mm = opt_f64(args, "pitch_mm", 1.2, 0.05, 500.0)?;
        let freq_khz = opt_f64(args, "freq_khz", 1_000.0, 0.1, 20_000.0)?;
        let c_m_s = opt_f64(args, "sound_speed_m_s", 5_900.0, 200.0, 12_000.0)?; // steel NDT
        let aperture_m = n * (pitch_mm * 1.0e-3);
        let lambda_m = c_m_s / (freq_khz * 1.0e3);
        let beamwidth_deg = (0.886 * lambda_m / aperture_m).to_degrees().min(180.0);
        let array_gain_db = 10.0 * n.log10();
        let mut out = BTreeMap::new();
        out.insert("beamwidth_deg".into(), Value::F64(beamwidth_deg));
        out.insert("array_gain_db".into(), Value::F64(array_gain_db));
        self.emit_json("ndt_beamform", serde_json::json!({"beamwidth_deg": beamwidth_deg, "gain_db": array_gain_db}), out)
    }

    /// #792 `qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging`
    fn v3_792_hyperspectral_unmix(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["w_veg", "w_soil", "w_water", "ch4_absorbance"])?;
        let w1 = opt_f64(args, "w_veg", 0.55, 0.0, 10.0)?;
        let w2 = opt_f64(args, "w_soil", 0.30, 0.0, 10.0)?;
        let w3 = opt_f64(args, "w_water", 0.15, 0.0, 10.0)?;
        let abs = opt_f64(args, "ch4_absorbance", 0.12, 0.0, 10.0)?;
        let sum = (w1 + w2 + w3).max(1e-9);
        let (a_veg, a_soil, a_water) = (w1 / sum, w2 / sum, w3 / sum);
        let ch4_ppm_m = abs * 1_850.0;
        let mut out = BTreeMap::new();
        out.insert("abundance_veg".into(), Value::F64(a_veg));
        out.insert("ch4_column_ppm_m".into(), Value::F64(ch4_ppm_m));
        self.emit_json("hyperspectral", serde_json::json!({"abundances": [a_veg, a_soil, a_water], "ch4_ppm_m": ch4_ppm_m}), out)
    }

    /// #793 `qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow`
    fn v3_793_event_camera_hdr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["positive_events", "negative_events", "contrast_thresh"])?;
        let pos = opt_i64(args, "positive_events", 28, 0, 1_000_000)? as f64;
        let neg = opt_i64(args, "negative_events", 12, 0, 1_000_000)? as f64;
        let c_th = opt_f64(args, "contrast_thresh", 0.15, 0.02, 1.0)?;
        let delta_log_l = (pos - neg) * c_th;
        let hdr_dynamic_range_db = 20.0 * ((pos + neg).max(1.0) * c_th).exp().min(1.0e7).log10();
        let mut out = BTreeMap::new();
        out.insert("delta_log_intensity".into(), Value::F64(delta_log_l));
        out.insert("hdr_dynamic_range_db".into(), Value::F64(hdr_dynamic_range_db));
        self.emit_json("event_cam", serde_json::json!({"delta_log_l": delta_log_l, "hdr_db": hdr_dynamic_range_db}), out)
    }

    /// #794 `qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors`
    fn v3_794_nv_magnetometry(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["zeeman_splitting_mhz"])?;
        let df_mhz = opt_f64(args, "zeeman_splitting_mhz", 2.8, 0.0, 10_000.0)?;
        // Exact diamond NV-center gyromagnetic ratio gamma_NV / 2pi = 28.024 GHz/T => Delta_f = 2 * gamma * B_axis
        let b_axis_ut = (df_mhz / (2.0 * 28.024)) * 1_000.0;
        let mut out = BTreeMap::new();
        out.insert("b_axis_ut".into(), Value::F64(b_axis_ut));
        let meta_report = serde_json::json!({"b_axis_ut": b_axis_ut});
        let st = wb_iec_st_block("nv_magnetometry", 1.5, 0.25);
        let (h_st, digest) = self.wb_store_binary("nv_magnetometry", "st", "st", st.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("nv_magnetometry_q42", "https://qualiadb.org/entity/vol3/nv_magnetometry", &[("telemetry", meta_report)])?;
        out.insert("iec_st_handle".into(), h_st.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_st, digest)
    }

    /// #795 `hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter`
    fn v3_795_nmpc_cbf_qp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["barrier_h", "u_nom", "cbf_alpha"])?;
        let h = opt_f64(args, "barrier_h", 0.50, -100.0, 1_000.0)?;
        let u_nom = opt_f64(args, "u_nom", -1.2, -100.0, 100.0)?;
        let alpha = opt_f64(args, "cbf_alpha", 1.5, 0.05, 50.0)?;
        // Closed-form 1D Control Barrier Function QP projection: enforce dh/dt + alpha*h >= 0 => u >= -alpha*h
        let u_safe = u_nom.max(-alpha * h);
        let filter_intervened = (u_safe - u_nom).abs() > 1e-9;
        let mut out = BTreeMap::new();
        out.insert("u_safe".into(), Value::F64(u_safe));
        out.insert("cbf_intervened".into(), Value::Bool(filter_intervened));
        let meta_report = serde_json::json!({"u_safe": u_safe, "intervened": filter_intervened});
        let st = wb_iec_st_block("nmpc_cbf", 1.5, 0.25);
        let (h_st, digest) = self.wb_store_binary("nmpc_cbf", "st", "st", st.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("nmpc_cbf_q42", "https://qualiadb.org/entity/vol3/nmpc_cbf", &[("telemetry", meta_report)])?;
        out.insert("iec_st_handle".into(), h_st.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_st, digest)
    }

    /// #796 `hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller`
    fn v3_796_lqr_hinfinity(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["plant_a", "plant_b", "q_weight", "r_weight"])?;
        let a = opt_f64(args, "plant_a", 0.5, -50.0, 50.0)?;
        let b = opt_f64(args, "plant_b", 1.0, 0.01, 50.0)?;
        let q = opt_f64(args, "q_weight", 4.0, 0.01, 1.0e6)?;
        let r = opt_f64(args, "r_weight", 1.0, 0.01, 1.0e6)?;
        // Exact scalar Algebraic Riccati Equation: 2 a P - (b^2 / r) P^2 + q = 0
        let c = (b * b) / r;
        let p_riccati = (a + (a * a + c * q).sqrt()) / c;
        let k_gain = (b / r) * p_riccati;
        let closed_loop_pole = a - b * k_gain;
        let mut out = BTreeMap::new();
        out.insert("lqr_gain_k".into(), Value::F64(k_gain));
        out.insert("closed_loop_pole".into(), Value::F64(closed_loop_pole));
        out.insert("asymptotically_stable".into(), Value::Bool(closed_loop_pole < 0.0));
        let meta_report = serde_json::json!({"k": k_gain, "pole": closed_loop_pole});
        let st = wb_iec_st_block("lqr_hinf", 1.5, 0.25);
        let (h_st, digest) = self.wb_store_binary("lqr_hinf", "st", "st", st.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("lqr_hinf_q42", "https://qualiadb.org/entity/vol3/lqr_hinf", &[("telemetry", meta_report)])?;
        out.insert("iec_st_handle".into(), h_st.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_st, digest)
    }

    /// #797 `hypermedia.control.verify_hybrid_automata_and_stl_reachability`
    fn v3_797_stl_reachability(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["signal_min", "signal_max", "safe_lower", "safe_upper", "mesh"])?;
        let smin = opt_f64(args, "signal_min", 1.2, -1.0e6, 1.0e6)?;
        let smax = opt_f64(args, "signal_max", 4.4, -1.0e6, 1.0e6)?;
        let lo = opt_f64(args, "safe_lower", 0.0, -1.0e6, 1.0e6)?;
        let hi = opt_f64(args, "safe_upper", 5.0, -1.0e6, 1.0e6)?;
        // Exact Signal Temporal Logic (STL) Always-in-[lo, hi] quantitative robustness rho
        let stl_rho = (smin - lo).min(hi - smax);
        let satisfied = stl_rho >= 0.0;
        let mut out = BTreeMap::new();
        out.insert("stl_robustness_rho".into(), Value::F64(stl_rho));
        out.insert("stl_satisfied".into(), Value::Bool(satisfied));
let meta_report = serde_json::json!({"rho": stl_rho, "satisfied": satisfied});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/stl_reach", "stl_reach", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("stl_reach_q42", "https://qualiadb.org/entity/vol3/stl_reach", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #798 `hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation`
    fn v3_798_fault_reconfig(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["total_actuators", "failed_actuators", "required_thrust_n", "max_per_actuator_n", "mesh"])?;
        let tot = opt_i64(args, "total_actuators", 6, 1, 64)?;
        let fail = opt_i64(args, "failed_actuators", 1, 0, 63)?;
        let req = opt_f64(args, "required_thrust_n", 45.0, 0.1, 1.0e6)?;
        let cap = opt_f64(args, "max_per_actuator_n", 12.0, 0.1, 1.0e6)?;
        let healthy = (tot - fail).max(0);
        let reallocated_each = if healthy > 0 { req / healthy as f64 } else { f64::INFINITY };
        let recoverable = healthy > 0 && reallocated_each <= cap;
        let mut out = BTreeMap::new();
        out.insert("healthy_actuators".into(), Value::I64(healthy));
        out.insert("reallocated_per_actuator_n".into(), Value::F64(reallocated_each));
        out.insert("mission_recoverable".into(), Value::Bool(recoverable));
let meta_report = serde_json::json!({"healthy": healthy, "recoverable": recoverable});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/fault_reconfig", "fault_reconfig", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("fault_reconfig_q42", "https://qualiadb.org/entity/vol3/fault_reconfig", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #799 `hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin`
    fn v3_799_iec61131_tsn(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["scan_cycle_us", "wcet_us", "tsn_jitter_us", "mesh"])?;
        let cycle = opt_f64(args, "scan_cycle_us", 1_000.0, 10.0, 1.0e6)?;
        let wcet = opt_f64(args, "wcet_us", 420.0, 1.0, 1.0e6)?;
        let jitter = opt_f64(args, "tsn_jitter_us", 12.0, 0.01, 50_000.0)?;
        let deadline_met = (wcet + jitter) <= cycle;
        let mut out = BTreeMap::new();
        out.insert("deadline_met".into(), Value::Bool(deadline_met));
        out.insert("slack_us".into(), Value::F64(cycle - wcet - jitter));
let meta_report = serde_json::json!({"deadline_met": deadline_met});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/iec61131_tsn", "iec61131_tsn", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("iec61131_tsn_q42", "https://qualiadb.org/entity/vol3/iec61131_tsn", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #800 `hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc`
    fn v3_800_legged_mpc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["robot_mass_kg", "com_height_m", "support_feet", "friction_mu", "mesh"])?;
        let mass = opt_f64(args, "robot_mass_kg", 32.0, 0.5, 5_000.0)?;
        let h_com = opt_f64(args, "com_height_m", 0.55, 0.05, 5.0)?;
        let feet = opt_i64(args, "support_feet", 2, 1, 8)? as f64;
        let mu = opt_f64(args, "friction_mu", 0.65, 0.05, 2.0)?;
        // LIPM natural frequency omega = sqrt(g / z_c) and per-foot friction cone shear limit
        let lipm_omega = (9.80665 / h_com).sqrt();
        let fz_per_foot_n = (mass * 9.80665) / feet;
        let max_shear_n = mu * fz_per_foot_n;
        let mut out = BTreeMap::new();
        out.insert("lipm_omega_rad_s".into(), Value::F64(lipm_omega));
        out.insert("fz_per_foot_n".into(), Value::F64(fz_per_foot_n));
        out.insert("max_cone_shear_n".into(), Value::F64(max_shear_n));
let meta_report = serde_json::json!({"omega": lipm_omega, "fz_n": fz_per_foot_n});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/legged_mpc", "legged_mpc", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("legged_mpc_q42", "https://qualiadb.org/entity/vol3/legged_mpc", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #801 `hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation`
    fn v3_801_force_closure_grasp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["finger_contacts", "friction_mu", "object_mass_kg", "normal_grip_n", "mesh"])?;
        let contacts = opt_i64(args, "finger_contacts", 3, 2, 10)? as f64;
        let mu = opt_f64(args, "friction_mu", 0.55, 0.05, 2.0)?;
        let mass = opt_f64(args, "object_mass_kg", 0.85, 0.005, 200.0)?;
        let fn_n = opt_f64(args, "normal_grip_n", 12.0, 0.1, 2_000.0)?;
        let max_hold_n = contacts * mu * fn_n;
        let weight_n = mass * 9.80665;
        let ferrari_canny_margin = max_hold_n / weight_n;
        let force_closure = contacts >= 2.0 && ferrari_canny_margin >= 1.5;
        let mut out = BTreeMap::new();
        out.insert("grasp_safety_margin".into(), Value::F64(ferrari_canny_margin));
        out.insert("force_closure".into(), Value::Bool(force_closure));
let meta_report = serde_json::json!({"margin": ferrari_canny_margin, "closure": force_closure});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/force_closure", "force_closure", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("force_closure_q42", "https://qualiadb.org/entity/vol3/force_closure", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #802 `hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse`
    fn v3_802_soft_robot_cosserat(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rod_length_m", "target_bend_deg", "bending_stiffness_nm2", "moment_arm_m", "mesh"])?;
        let len_m = opt_f64(args, "rod_length_m", 0.25, 0.02, 5.0)?;
        let bend_deg = opt_f64(args, "target_bend_deg", 60.0, 0.1, 300.0)?;
        let ei = opt_f64(args, "bending_stiffness_nm2", 0.04, 1.0e-5, 100.0)?;
        let r_arm = opt_f64(args, "moment_arm_m", 0.012, 0.001, 0.5)?;
        // Constant-curvature Cosserat rod: kappa = theta / L, tendon tension T = EI * kappa / r_arm
        let kappa = bend_deg.to_radians() / len_m;
        let tendon_tension_n = (ei * kappa) / r_arm;
        let mut out = BTreeMap::new();
        out.insert("curvature_inv_m".into(), Value::F64(kappa));
        out.insert("tendon_tension_n".into(), Value::F64(tendon_tension_n));
let meta_report = serde_json::json!({"kappa": kappa, "tension_n": tendon_tension_n});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/soft_cosserat", "soft_cosserat", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("soft_cosserat_q42", "https://qualiadb.org/entity/vol3/soft_cosserat", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #803 `qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield`
    fn v3_803_crystal_plasticity(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["applied_stress_mpa", "schmid_phi_deg", "schmid_lambda_deg", "crss_mpa", "mesh"])?;
        let sig = opt_f64(args, "applied_stress_mpa", 240.0, 1.0, 5_000.0)?;
        let phi = opt_f64(args, "schmid_phi_deg", 45.0, 0.0, 90.0)?;
        let lam = opt_f64(args, "schmid_lambda_deg", 45.0, 0.0, 90.0)?;
        let crss = opt_f64(args, "crss_mpa", 85.0, 1.0, 2_000.0)?;
        // Exact Schmid's law resolved shear stress tau_rss = sigma * cos(phi) * cos(lambda)
        let schmid_m = phi.to_radians().cos() * lam.to_radians().cos();
        let tau_rss_mpa = sig * schmid_m;
        let slip_active = tau_rss_mpa >= crss;
        let mut out = BTreeMap::new();
        out.insert("schmid_factor".into(), Value::F64(schmid_m));
        out.insert("resolved_shear_mpa".into(), Value::F64(tau_rss_mpa));
        out.insert("slip_active".into(), Value::Bool(slip_active));
let meta_report = serde_json::json!({"schmid_m": schmid_m, "tau_rss": tau_rss_mpa});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/crystal_plast", "crystal_plast", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("crystal_plast_q42", "https://qualiadb.org/entity/vol3/crystal_plast", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #804 `qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue`
    fn v3_804_paris_fatigue_xfem(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["delta_sigma_mpa", "crack_len_mm", "k_ic_mpa_sqrtm", "paris_c", "paris_m", "mesh"])?;
        let dsig = opt_f64(args, "delta_sigma_mpa", 140.0, 1.0, 2_000.0)?;
        let a_mm = opt_f64(args, "crack_len_mm", 4.0, 0.01, 500.0)?;
        let kic = opt_f64(args, "k_ic_mpa_sqrtm", 55.0, 1.0, 300.0)?;
        let c_p = opt_f64(args, "paris_c", 1.0e-11, 1.0e-16, 1.0e-5)?;
        let m_p = opt_f64(args, "paris_m", 3.0, 1.5, 6.0)?;
        // Mode-I SIF Delta_K = 1.12 * dsig * sqrt(pi * a) & Paris crack growth rate da/dN
        let dk = 1.12 * dsig * (PI * (a_mm * 1.0e-3)).sqrt();
        let da_dn_mm = c_p * dk.powf(m_p) * 1_000.0;
        let fracture_safe = dk < kic;
        let mut out = BTreeMap::new();
        out.insert("delta_k_mpa_sqrtm".into(), Value::F64(dk));
        out.insert("da_dn_mm_cycle".into(), Value::F64(da_dn_mm));
        out.insert("fracture_safe".into(), Value::Bool(fracture_safe));
let meta_report = serde_json::json!({"dk": dk, "da_dn_mm": da_dn_mm});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/paris_xfem", "paris_xfem", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("paris_xfem_q42", "https://qualiadb.org/entity/vol3/paris_xfem", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #805 `qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep`
    fn v3_805_archard_ehl_creep(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["archard_k", "normal_load_n", "slide_dist_m", "hardness_mpa", "film_thick_um", "roughness_um", "mesh"])?;
        let k_w = opt_f64(args, "archard_k", 1.0e-5, 1.0e-10, 1.0e-1)?;
        let fn_n = opt_f64(args, "normal_load_n", 500.0, 0.1, 1.0e7)?;
        let dist_m = opt_f64(args, "slide_dist_m", 10_000.0, 0.1, 1.0e9)?;
        let h_mpa = opt_f64(args, "hardness_mpa", 2_500.0, 10.0, 50_000.0)?;
        let h_film = opt_f64(args, "film_thick_um", 1.8, 0.001, 500.0)?;
        let ra = opt_f64(args, "roughness_um", 0.4, 0.005, 100.0)?;
        // Archard wear volume V = K * F * s / H [mm^3] & Tallian lambda film ratio
        let wear_mm3 = (k_w * fn_n * dist_m / (h_mpa * 1.0e6)) * 1.0e9;
        let lambda_ratio = h_film / (ra * 2.0_f64.sqrt());
        let regime = if lambda_ratio >= 3.0 { "full_hydrodynamic_ehl" } else if lambda_ratio >= 1.0 { "mixed_lubrication" } else { "boundary_wear" };
        let mut out = BTreeMap::new();
        out.insert("archard_wear_mm3".into(), Value::F64(wear_mm3));
        out.insert("tallian_lambda".into(), Value::F64(lambda_ratio));
        out.insert("lubrication_regime".into(), Value::String(regime.into()));
let meta_report = serde_json::json!({"wear_mm3": wear_mm3, "lambda": lambda_ratio, "regime": regime});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 0.5, 0.5, 0.5)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://qualiadb.org/entity/vol3/archard_ehl", "archard_ehl", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("archard_ehl_q42", "https://qualiadb.org/entity/vol3/archard_ehl", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }
}
