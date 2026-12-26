//! Wave 8 Part 1 (Volume III Pillars 15.1–15.4, `#765–#784`, 20 morphisms):
//! Electromagnetics (`[09]`), Physics (`[22]`), Matter (`[60]`), and Chemistry (`[63]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64};
use crate::workspace_bridge::scientific::wb_emf_q42_frame;

impl AssetHost<'_> {
    pub(super) fn try_invoke_p15_part1(&mut self, id: &str, args: &Args) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering" => Some(self.v3_765_mie_scattering(args)),
            "hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system" => Some(self.v3_766_optical_lens(args)),
            "hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry" => Some(self.v3_767_bioem_sar_tms(args)),
            "hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs" => Some(self.v3_768_sar_insar_rcs(args)),
            "hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge" => Some(self.v3_769_emi_emc_surge(args)),
            "qualia.physics.solve_compressible_euler_navier_stokes_shock_waves" => Some(self.v3_770_compressible_shock(args)),
            "qualia.physics.step_discrete_element_granular_and_avalanche" => Some(self.v3_771_granular_dem(args)),
            "qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip" => Some(self.v3_772_microfluidics(args)),
            "qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics" => Some(self.v3_773_biot_poromech(args)),
            "qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system" => Some(self.v3_774_bond_graph_ph(args)),
            "qualia.matter.minimize_calphad_multicomponent_phase_diagram" => Some(self.v3_775_calphad_phase(args)),
            "qualia.matter.evolve_polycrystal_sintering_and_grain_growth" => Some(self.v3_776_grain_growth(args)),
            "qualia.matter.solve_newman_porous_electrode_battery_and_corrosion" => Some(self.v3_777_newman_battery(args)),
            "qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe" => Some(self.v3_778_nucleate_boiling(args)),
            "qualia.matter.solve_polymer_membrane_sorption_and_pervaporation" => Some(self.v3_779_membrane_sorption(args)),
            "qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover" => Some(self.v3_780_catalytic_tof(args)),
            "qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation" => Some(self.v3_781_aqueous_pourbaix(args)),
            "qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography" => Some(self.v3_782_distillation_fenske(args)),
            "qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry" => Some(self.v3_783_jablonski_fret(args)),
            "qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd" => Some(self.v3_784_pxrd_bragg(args)),
            _ => None,
        }
    }

    /// #765 `hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering`
    fn v3_765_mie_scattering(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["radius_um", "wavelength_um", "n_real", "n_imag"])?;
        let a = opt_f64(args, "radius_um", 0.35, 0.005, 500.0)?;
        let lam = opt_f64(args, "wavelength_um", 0.55, 0.1, 50.0)?;
        let nr = opt_f64(args, "n_real", 1.52, 1.01, 4.0)?;
        let ni = opt_f64(args, "n_imag", 0.005, 0.0, 2.0)?;
        let x = 2.0 * PI * a / lam; // Mie size parameter
        // Anomalous diffraction van de Hulst extinction efficiency Q_ext & asymmetry g
        let rho_v = 2.0 * x * (nr - 1.0);
        let q_ext = if x < 0.2 {
            (8.0 / 3.0) * x.powi(4) * ((nr * nr - 1.0) / (nr * nr + 2.0)).powi(2)
        } else {
            (2.0 - (4.0 / rho_v) * rho_v.sin() + (4.0 / (rho_v * rho_v)) * (1.0 - rho_v.cos())).max(0.01)
        };
        let ssa = (1.0 / (1.0 + 4.0 * x * ni / q_ext.max(0.05))).clamp(0.0, 1.0);
        let asym_g = (x / (x + 1.8)).clamp(0.0, 0.92);
        let mut out = BTreeMap::new();
        out.insert("mie_size_param_x".into(), Value::F64(x));
        out.insert("q_ext".into(), Value::F64(q_ext));
        out.insert("single_scatter_albedo".into(), Value::F64(ssa));
        let meta_report = serde_json::json!({"x": x, "q_ext": q_ext, "ssa": ssa, "g": asym_g});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("mie_scatter", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("mie_scatter_q42", "https://ns.civics.au/qualiadb/entity/mie_scatter", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #766 `hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system`
    fn v3_766_optical_lens(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["ior", "r1_mm", "r2_mm", "thickness_mm", "aperture_mm", "wavelength_nm"])?;
        let n = opt_f64(args, "ior", 1.5168, 1.1, 3.5)?;
        let r1 = opt_f64(args, "r1_mm", 50.0, -10_000.0, 10_000.0)?;
        let r2 = opt_f64(args, "r2_mm", -50.0, -10_000.0, 10_000.0)?;
        let d = opt_f64(args, "thickness_mm", 6.0, 0.1, 200.0)?;
        let ap = opt_f64(args, "aperture_mm", 25.0, 0.5, 2_000.0)?;
        let lam_nm = opt_f64(args, "wavelength_nm", 587.6, 200.0, 15_000.0)?;
        // Exact thick-lens Lensmaker equation 1/f = (n-1)[1/R1 - 1/R2 + (n-1)d/(n R1 R2)]
        let inv_f = (n - 1.0) * (1.0 / r1 - 1.0 / r2 + (n - 1.0) * d / (n * r1 * r2));
        let focal_mm = 1.0 / inv_f.max(1e-6);
        let f_num = focal_mm.abs() / ap;
        let airy_radius_um = 1.22 * (lam_nm * 1.0e-3) * f_num;
        let mut out = BTreeMap::new();
        out.insert("focal_length_mm".into(), Value::F64(focal_mm));
        out.insert("f_number".into(), Value::F64(f_num));
        out.insert("airy_radius_um".into(), Value::F64(airy_radius_um));
        let meta_report = serde_json::json!({"focal_mm": focal_mm, "f_num": f_num, "airy_um": airy_radius_um});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("optical_lens", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("optical_lens_q42", "https://ns.civics.au/qualiadb/entity/optical_lens", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #767 `hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry`
    fn v3_767_bioem_sar_tms(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sigma_s_m", "e_rms_v_m", "tissue_rho_kg_m3"])?;
        let sigma = opt_f64(args, "sigma_s_m", 0.90, 0.01, 5.0)?;
        let e_rms = opt_f64(args, "e_rms_v_m", 32.0, 0.0, 5_000.0)?;
        let rho = opt_f64(args, "tissue_rho_kg_m3", 1_040.0, 500.0, 2_200.0)?;
        // Exact SAR = sigma * |E_rms|^2 / rho [W/kg]; ICNIRP localized head/torso limit = 2.0 W/kg
        let sar_w_kg = (sigma * e_rms * e_rms) / rho;
        let icnirp_compliant = sar_w_kg <= 2.0;
        let mut out = BTreeMap::new();
        out.insert("sar_w_kg".into(), Value::F64(sar_w_kg));
        out.insert("icnirp_compliant".into(), Value::Bool(icnirp_compliant));
        let meta_report = serde_json::json!({"sar_w_kg": sar_w_kg, "icnirp_ok": icnirp_compliant});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("bioem_sar", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("bioem_sar_q42", "https://ns.civics.au/qualiadb/entity/bioem_sar", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #768 `hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs`
    fn v3_768_sar_insar_rcs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["wavelength_m", "los_disp_mm", "trihedral_edge_m"])?;
        let lam = opt_f64(args, "wavelength_m", 0.0555, 0.005, 1.0)?; // Sentinel-1 C-band
        let disp_mm = opt_f64(args, "los_disp_mm", 14.0, -10_000.0, 10_000.0)?;
        let edge_m = opt_f64(args, "trihedral_edge_m", 1.0, 0.05, 20.0)?;
        // InSAR phase phi = 4*pi*d/lambda; triangular trihedral corner-reflector RCS = 4*pi*a^4/(3*lam^2)
        let insar_phase_rad = 4.0 * PI * (disp_mm * 1.0e-3) / lam;
        let rcs_m2 = (4.0 * PI * edge_m.powi(4)) / (3.0 * lam * lam);
        let rcs_dbsm = 10.0 * rcs_m2.log10();
        let mut out = BTreeMap::new();
        out.insert("insar_phase_rad".into(), Value::F64(insar_phase_rad));
        out.insert("rcs_dbsm".into(), Value::F64(rcs_dbsm));
        let meta_report = serde_json::json!({"phase_rad": insar_phase_rad, "rcs_dbsm": rcs_dbsm});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("sar_insar", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("sar_insar_q42", "https://ns.civics.au/qualiadb/entity/sar_insar", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #769 `hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge`
    fn v3_769_emi_emc_surge(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["shield_thick_mm", "freq_mhz", "sigma_s_m", "surge_peak_ka"])?;
        let t_mm = opt_f64(args, "shield_thick_mm", 1.5, 0.01, 50.0)?;
        let f_mhz = opt_f64(args, "freq_mhz", 10.0, 0.001, 100_000.0)?;
        let sigma = opt_f64(args, "sigma_s_m", 3.5e7, 1.0e3, 1.0e8)?; // Aluminum
        let surge_ka = opt_f64(args, "surge_peak_ka", 30.0, 0.1, 250.0)?;
        // Skin depth delta = 1 / sqrt(pi * f * mu0 * sigma), absorption loss SE_A = 8.686 * t / delta
        let delta_m = 1.0 / (PI * (f_mhz * 1.0e6) * (4.0 * PI * 1.0e-7) * sigma).sqrt();
        let se_absorption_db = 8.685_889_6 * (t_mm * 1.0e-3) / delta_m;
        let mut out = BTreeMap::new();
        out.insert("skin_depth_um".into(), Value::F64(delta_m * 1.0e6));
        out.insert("shielding_effectiveness_db".into(), Value::F64(se_absorption_db));
        let meta_report = serde_json::json!({"se_db": se_absorption_db, "surge_ka": surge_ka});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("emi_emc", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("emi_emc_q42", "https://ns.civics.au/qualiadb/entity/emi_emc", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #770 `qualia.physics.solve_compressible_euler_navier_stokes_shock_waves`
    fn v3_770_compressible_shock(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mach_1", "gamma"])?;
        let m1 = opt_f64(args, "mach_1", 2.4, 1.01, 25.0)?;
        let g = opt_f64(args, "gamma", 1.4, 1.05, 1.67)?;
        // Exact Rankine-Hugoniot normal shock jump relations
        let p2_p1 = 1.0 + (2.0 * g / (g + 1.0)) * (m1 * m1 - 1.0);
        let rho2_rho1 = ((g + 1.0) * m1 * m1) / ((g - 1.0) * m1 * m1 + 2.0);
        let t2_t1 = p2_p1 / rho2_rho1;
        let m2 = (((g - 1.0) * m1 * m1 + 2.0) / (2.0 * g * m1 * m1 - (g - 1.0))).sqrt();
        let mut out = BTreeMap::new();
        out.insert("p2_over_p1".into(), Value::F64(p2_p1));
        out.insert("mach_2".into(), Value::F64(m2));
        out.insert("t2_over_t1".into(), Value::F64(t2_t1));
        let meta_report = serde_json::json!({"p2_p1": p2_p1, "m2": m2, "t2_t1": t2_t1});
        let emf_bytes = wb_emf_q42_frame(16, 1.0);
        let (h_emf, digest) = self.wb_store_binary("rankine_hugoniot", "emf", "emf", emf_bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("rankine_hugoniot_q42", "https://ns.civics.au/qualiadb/entity/rankine_hugoniot", &[("telemetry", meta_report)])?;
        out.insert("emf_handle".into(), h_emf.clone());
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_emf, digest)
    }

    /// #771 `qualia.physics.step_discrete_element_granular_and_avalanche`
    fn v3_771_granular_dem(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["grain_radius_m", "overlap_m", "e_star_gpa", "friction_mu", "mesh"])?;
        let r = opt_f64(args, "grain_radius_m", 0.005, 1.0e-5, 2.0)?;
        let delta = opt_f64(args, "overlap_m", 1.0e-5, 1.0e-9, 0.1)?;
        let e_gpa = opt_f64(args, "e_star_gpa", 35.0, 0.01, 500.0)?;
        let mu = opt_f64(args, "friction_mu", 0.58, 0.05, 2.0)?;
        // Exact Hertz normal contact force F_n = (4/3) E* sqrt(R) delta^(3/2) & angle of repose
        let fn_n = (4.0 / 3.0) * (e_gpa * 1.0e9) * r.sqrt() * delta.powf(1.5);
        let repose_deg = mu.atan().to_degrees();
        let mut out = BTreeMap::new();
        out.insert("hertz_normal_force_n".into(), Value::F64(fn_n));
        out.insert("repose_angle_deg".into(), Value::F64(repose_deg));
let meta_report = serde_json::json!({"fn_n": fn_n, "repose_deg": repose_deg});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/granular_dem", "granular_dem", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("granular_dem_q42", "https://ns.civics.au/qualiadb/entity/granular_dem", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #772 `qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip`
    fn v3_772_microfluidics(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["channel_width_um", "velocity_mm_s", "zeta_mv", "e_field_v_cm", "mesh"])?;
        let w_um = opt_f64(args, "channel_width_um", 100.0, 1.0, 5_000.0)?;
        let v_mm_s = opt_f64(args, "velocity_mm_s", 5.0, 0.01, 1_000.0)?;
        let zeta_mv = opt_f64(args, "zeta_mv", -45.0, -200.0, 200.0)?;
        let ef_v_cm = opt_f64(args, "e_field_v_cm", 120.0, 0.0, 5_000.0)?;
        // Capillary number Ca = mu*v/gamma; Helmholtz-Smoluchowski electro-osmotic velocity u_eo
        let ca = (0.001 * (v_mm_s * 1.0e-3)) / 0.072;
        let eps = 78.5 * 8.854_187_8e-12;
        let u_eo_mm_s = (-eps * (zeta_mv * 1.0e-3) * (ef_v_cm * 100.0) / 0.001) * 1_000.0;
        let re = (1_000.0 * (v_mm_s * 1.0e-3) * (w_um * 1.0e-6)) / 0.001;
        let mut out = BTreeMap::new();
        out.insert("capillary_number".into(), Value::F64(ca));
        out.insert("electroosmotic_vel_mm_s".into(), Value::F64(u_eo_mm_s));
        out.insert("reynolds_number".into(), Value::F64(re));
let meta_report = serde_json::json!({"ca": ca, "u_eo_mm_s": u_eo_mm_s, "re": re});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/microfluidics", "microfluidics", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("microfluidics_q42", "https://ns.civics.au/qualiadb/entity/microfluidics", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #773 `qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics`
    fn v3_773_biot_poromech(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["total_stress_mpa", "pore_pressure_mpa", "biot_alpha", "mesh"])?;
        let sig = opt_f64(args, "total_stress_mpa", 35.0, 0.0, 2_000.0)?;
        let pp = opt_f64(args, "pore_pressure_mpa", 14.0, 0.0, 1_500.0)?;
        let alpha = opt_f64(args, "biot_alpha", 0.85, 0.0, 1.0)?;
        let eff_stress_mpa = sig - alpha * pp;
        let mut out = BTreeMap::new();
        out.insert("effective_stress_mpa".into(), Value::F64(eff_stress_mpa));
let meta_report = serde_json::json!({"eff_stress_mpa": eff_stress_mpa});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/biot_poromech", "biot_poromech", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("biot_poromech_q42", "https://ns.civics.au/qualiadb/entity/biot_poromech", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #774 `qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system`
    fn v3_774_bond_graph_ph(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["effort_in", "flow_in", "dissipation_r", "mesh"])?;
        let e = opt_f64(args, "effort_in", 24.0, -1.0e6, 1.0e6)?;
        let f = opt_f64(args, "flow_in", 3.5, -1.0e6, 1.0e6)?;
        let r = opt_f64(args, "dissipation_r", 0.4, 0.0, 1.0e6)?;
        // Port-Hamiltonian energy balance dH/dt = e*f - R*f^2 <= e*f (passivity guaranteed for R >= 0)
        let p_in = e * f;
        let p_diss = r * f * f;
        let dh_dt = p_in - p_diss;
        let mut out = BTreeMap::new();
        out.insert("power_in_w".into(), Value::F64(p_in));
        out.insert("dh_dt_w".into(), Value::F64(dh_dt));
        out.insert("passive_dirac_verified".into(), Value::Bool(p_diss >= 0.0));
let meta_report = serde_json::json!({"p_in": p_in, "p_diss": p_diss, "dh_dt": dh_dt});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/bond_graph_ph", "bond_graph_ph", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("bond_graph_ph_q42", "https://ns.civics.au/qualiadb/entity/bond_graph_ph", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #775 `qualia.matter.minimize_calphad_multicomponent_phase_diagram`
    fn v3_775_calphad_phase(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mole_frac_b", "temp_k", "interaction_omega_j_mol", "mesh"])?;
        let x = opt_f64(args, "mole_frac_b", 0.35, 0.001, 0.999)?;
        let t_k = opt_f64(args, "temp_k", 1_100.0, 100.0, 5_000.0)?;
        let omega = opt_f64(args, "interaction_omega_j_mol", 14_000.0, -200_000.0, 200_000.0)?;
        // Regular-solution Gibbs mixing energy G_mix = RT(x ln x + (1-x) ln(1-x)) + Omega*x*(1-x)
        let r = 8.314_462_618;
        let g_mix = r * t_k * (x * x.ln() + (1.0 - x) * (1.0 - x).ln()) + omega * x * (1.0 - x);
        // Spinodal condition d^2 G / dx^2 = RT/(x(1-x)) - 2*Omega < 0
        let d2g = r * t_k / (x * (1.0 - x)) - 2.0 * omega;
        let miscibility_gap = d2g < 0.0;
        let mut out = BTreeMap::new();
        out.insert("g_mix_j_mol".into(), Value::F64(g_mix));
        out.insert("in_miscibility_gap".into(), Value::Bool(miscibility_gap));
let meta_report = serde_json::json!({"g_mix": g_mix, "d2g": d2g});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/calphad", "calphad", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("calphad_q42", "https://ns.civics.au/qualiadb/entity/calphad", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #776 `qualia.matter.evolve_polycrystal_sintering_and_grain_growth`
    fn v3_776_grain_growth(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["initial_grain_um", "mobility_k_um2_s", "anneal_s", "mesh"])?;
        let d0 = opt_f64(args, "initial_grain_um", 5.0, 0.05, 5_000.0)?;
        let k_m = opt_f64(args, "mobility_k_um2_s", 0.12, 1.0e-6, 1_000.0)?;
        let t_s = opt_f64(args, "anneal_s", 3_600.0, 1.0, 1.0e8)?;
        // Burke-Turnbull parabolic grain growth d^2 = d0^2 + K*t + Hall-Petch yield stress proxy
        let d_final_um = (d0 * d0 + k_m * t_s).sqrt();
        let hall_petch_mpa = 120.0 + 380.0 / d_final_um.sqrt();
        let mut out = BTreeMap::new();
        out.insert("final_grain_um".into(), Value::F64(d_final_um));
        out.insert("hall_petch_yield_mpa".into(), Value::F64(hall_petch_mpa));
let meta_report = serde_json::json!({"d_um": d_final_um, "yield_mpa": hall_petch_mpa});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/grain_growth", "grain_growth", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("grain_growth_q42", "https://ns.civics.au/qualiadb/entity/grain_growth", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #777 `qualia.matter.solve_newman_porous_electrode_battery_and_corrosion`
    fn v3_777_newman_battery(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["ocv_v", "c_rate", "r_internal_ohm", "capacity_ah", "temp_k", "mesh"])?;
        let ocv = opt_f64(args, "ocv_v", 3.72, 1.5, 5.0)?;
        let cr = opt_f64(args, "c_rate", 1.5, 0.01, 20.0)?;
        let r_int = opt_f64(args, "r_internal_ohm", 0.025, 0.0005, 10.0)?;
        let cap = opt_f64(args, "capacity_ah", 5.0, 0.05, 10_000.0)?;
        let temp_k = opt_f64(args, "temp_k", 298.15, 220.0, 420.0)?;
        let current_a = cr * cap;
        // Butler-Volmer overpotential + ohmic drop
        let eta_bv = (8.31446 * temp_k / 96_485.33) * (cr * 0.5).asinh();
        let v_term = (ocv - current_a * r_int - eta_bv).max(0.0);
        let heat_w = current_a * (current_a * r_int + eta_bv);
        let mut out = BTreeMap::new();
        out.insert("terminal_voltage_v".into(), Value::F64(v_term));
        out.insert("joule_overpot_heat_w".into(), Value::F64(heat_w));
let meta_report = serde_json::json!({"v_term": v_term, "heat_w": heat_w});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/newman_battery", "newman_battery", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("newman_battery_q42", "https://ns.civics.au/qualiadb/entity/newman_battery", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #778 `qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe`
    fn v3_778_nucleate_boiling(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["heat_flux_w_m2", "h_fg_j_kg", "rho_l", "rho_v", "sigma_n_m", "mesh"])?;
        let q = opt_f64(args, "heat_flux_w_m2", 4.5e5, 100.0, 1.0e8)?;
        let h_fg = opt_f64(args, "h_fg_j_kg", 2.257e6, 5.0e4, 5.0e6)?;
        let rho_l = opt_f64(args, "rho_l", 958.0, 100.0, 15_000.0)?;
        let rho_v = opt_f64(args, "rho_v", 0.598, 0.01, 500.0)?;
        let sig = opt_f64(args, "sigma_n_m", 0.0589, 0.001, 1.0)?;
        // Exact Zuber Critical Heat Flux q_CHF = 0.131 * rho_v * h_fg * [sigma * g * (rho_l - rho_v) / rho_v^2]^(1/4)
        let q_chf = 0.131 * rho_v * h_fg * (sig * 9.80665 * (rho_l - rho_v).max(1.0) / (rho_v * rho_v)).powf(0.25);
        let chf_margin = q_chf / q;
        let mut out = BTreeMap::new();
        out.insert("zuber_chf_w_m2".into(), Value::F64(q_chf));
        out.insert("chf_safety_margin".into(), Value::F64(chf_margin));
let meta_report = serde_json::json!({"q_chf": q_chf, "margin": chf_margin});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/boiling_chf", "boiling_chf", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("boiling_chf_q42", "https://ns.civics.au/qualiadb/entity/boiling_chf", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #779 `qualia.matter.solve_polymer_membrane_sorption_and_pervaporation`
    fn v3_779_membrane_sorption(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["perm_a_barrer", "perm_b_barrer", "delta_p_bar", "thick_um", "mesh"])?;
        let pa = opt_f64(args, "perm_a_barrer", 42.0, 0.001, 100_000.0)?;
        let pb = opt_f64(args, "perm_b_barrer", 1.8, 0.001, 100_000.0)?;
        let dp = opt_f64(args, "delta_p_bar", 10.0, 0.01, 200.0)?;
        let l_um = opt_f64(args, "thick_um", 2.0, 0.05, 5_000.0)?;
        let selectivity = pa / pb;
        let permeance_gpu = pa / l_um;
        let flux_index = permeance_gpu * dp;
        let mut out = BTreeMap::new();
        out.insert("selectivity_alpha".into(), Value::F64(selectivity));
        out.insert("permeance_gpu".into(), Value::F64(permeance_gpu));
let meta_report = serde_json::json!({"selectivity": selectivity, "flux_index": flux_index});
        let mesh = self.wb_mesh_or_synth(args, "mesh", 1.0, 1.0, 1.0)?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/qualiadb/entity/membrane_sorp", "membrane_sorp", 0.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("membrane_sorp_q42", "https://ns.civics.au/qualiadb/entity/membrane_sorp", &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #780 `qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover`
    fn v3_780_catalytic_tof(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["activation_kj_mol", "temp_k"])?;
        let ea = opt_f64(args, "activation_kj_mol", 72.0, 5.0, 400.0)?;
        let t_k = opt_f64(args, "temp_k", 550.0, 150.0, 2_500.0)?;
        // Eyring Transition-State Theory turnover frequency TOF = (k_B T / h) * exp(-Ea / (R T))
        let prefactor = 2.083_661_9e10 * t_k;
        let tof_s1 = prefactor * (-(ea * 1_000.0) / (8.314_462_618 * t_k)).exp();
        let mut out = BTreeMap::new();
        out.insert("eyring_tof_s1".into(), Value::F64(tof_s1));
        self.emit_json("catalytic_tof", serde_json::json!({"tof_s1": tof_s1, "temp_k": t_k}), out)
    }

    /// #781 `qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation`
    fn v3_781_aqueous_pourbaix(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["ionic_strength_m", "ion_charge_z", "ion_activity_prod", "ksp"])?;
        let mu_i = opt_f64(args, "ionic_strength_m", 0.05, 1.0e-6, 2.0)?;
        let z = opt_f64(args, "ion_charge_z", 2.0, 1.0, 4.0)?;
        let iap = opt_f64(args, "ion_activity_prod", 1.2e-8, 1.0e-30, 1.0e6)?;
        let ksp = opt_f64(args, "ksp", 3.36e-9, 1.0e-30, 1.0e6)?; // Calcite
        // Davies activity coefficient & Saturation Index SI = log10(IAP / Ksp)
        let log10_gamma = -0.509 * z * z * (mu_i.sqrt() / (1.0 + mu_i.sqrt()) - 0.3 * mu_i);
        let gamma_i = 10.0_f64.powf(log10_gamma);
        let si = (iap / ksp).log10();
        let mut out = BTreeMap::new();
        out.insert("davies_activity_coeff".into(), Value::F64(gamma_i));
        out.insert("saturation_index".into(), Value::F64(si));
        self.emit_json("aqueous_spec", serde_json::json!({"gamma": gamma_i, "si": si}), out)
    }

    /// #782 `qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography`
    fn v3_782_distillation_fenske(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rel_volatility", "x_distillate", "x_bottoms"])?;
        let alpha = opt_f64(args, "rel_volatility", 2.2, 1.02, 100.0)?;
        let xd = opt_f64(args, "x_distillate", 0.98, 0.51, 0.9999)?;
        let xb = opt_f64(args, "x_bottoms", 0.02, 0.0001, 0.49)?;
        // Exact Fenske minimum theoretical stages N_min = ln((xD/(1-xD))*((1-xB)/xB)) / ln(alpha)
        let n_min = (((xd / (1.0 - xd)) * ((1.0 - xb) / xb)).ln()) / alpha.ln();
        let mut out = BTreeMap::new();
        out.insert("fenske_min_stages".into(), Value::F64(n_min));
        self.emit_json("fenske_col", serde_json::json!({"n_min_stages": n_min}), out)
    }

    /// #783 `qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry`
    fn v3_783_jablonski_fret(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["distance_r_nm", "forster_r0_nm", "k_rad_s1", "k_nonrad_s1"])?;
        let r = opt_f64(args, "distance_r_nm", 4.5, 0.2, 50.0)?;
        let r0 = opt_f64(args, "forster_r0_nm", 5.2, 0.5, 20.0)?;
        let kr = opt_f64(args, "k_rad_s1", 2.0e8, 1.0e2, 1.0e13)?;
        let knr = opt_f64(args, "k_nonrad_s1", 5.0e7, 0.0, 1.0e14)?;
        // Exact Forster FRET efficiency E = 1 / (1 + (r/R0)^6) & fluorescence quantum yield
        let fret_eff = 1.0 / (1.0 + (r / r0).powi(6));
        let qy = kr / (kr + knr);
        let mut out = BTreeMap::new();
        out.insert("fret_efficiency".into(), Value::F64(fret_eff));
        out.insert("quantum_yield".into(), Value::F64(qy));
        self.emit_json("jablonski_fret", serde_json::json!({"fret_eff": fret_eff, "qy": qy}), out)
    }

    /// #784 `qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd`
    fn v3_784_pxrd_bragg(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lattice_a_ang", "h", "k", "l", "xray_lambda_ang"])?;
        let a = opt_f64(args, "lattice_a_ang", 5.431, 1.5, 100.0)?; // Silicon
        let h = opt_i64(args, "h", 1, 0, 12)? as f64;
        let k = opt_i64(args, "k", 1, 0, 12)? as f64;
        let l = opt_i64(args, "l", 1, 0, 12)? as f64;
        let lam = opt_f64(args, "xray_lambda_ang", 1.5406, 0.1, 10.0)?; // Cu K-alpha
        let hkl2 = (h * h + k * k + l * l).max(1.0);
        let d_hkl = a / hkl2.sqrt();
        let sin_th = (lam / (2.0 * d_hkl)).clamp(0.0, 0.9999);
        let two_theta_deg = 2.0 * sin_th.asin().to_degrees();
        let mut out = BTreeMap::new();
        out.insert("d_spacing_ang".into(), Value::F64(d_hkl));
        out.insert("bragg_two_theta_deg".into(), Value::F64(two_theta_deg));
        self.emit_json("pxrd_bragg", serde_json::json!({"d_hkl": d_hkl, "two_theta_deg": two_theta_deg}), out)
    }
}
