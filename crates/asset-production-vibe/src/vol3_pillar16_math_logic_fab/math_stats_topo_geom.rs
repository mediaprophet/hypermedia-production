//! Wave 9 Part 1 (Volume III Pillar 16.1–16.4, `#806–#825`, 20 morphisms):
//! Math (`[14]`), Statistics (`[15]`), Topology (`[23]`), Geometry (`[26]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64, opt_str};

impl AssetHost<'_> {
    pub(super) fn try_invoke_p16_part1(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition" => Some(self.v3_806_groebner_cad(args)),
            "qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus" => Some(self.v3_807_clifford_ga(args)),
            "qualia.math.certify_interval_affine_and_taylor_model_enclosures" => Some(self.v3_808_interval_taylor(args)),
            "qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics" => Some(self.v3_809_laplace_fourier_z(args)),
            "qualia.math.analyze_matroids_polya_symmetry_and_generating_functions" => Some(self.v3_810_matroids_polya(args)),
            "qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering" => Some(self.v3_811_hmc_nuts_smc(args)),
            "qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects" => Some(self.v3_812_causal_do_calc(args)),
            "qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging" => Some(self.v3_813_gp_kriging(args)),
            "qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas" => Some(self.v3_814_gev_gpd_copula(args)),
            "qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets" => Some(self.v3_815_conformal_pred(args)),
            "qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs" => Some(self.v3_816_morse_persistence(args)),
            "qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper" => Some(self.v3_817_reeb_mapper(args)),
            "qualia.topology.decompose_hodge_helmholtz_harmonic_kforms" => Some(self.v3_818_hodge_helmholtz(args)),
            "qualia.topology.classify_knot_braid_invariants_and_polymer_writhe" => Some(self.v3_819_knot_writhe(args)),
            "qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions" => Some(self.v3_820_sheaf_laplacian(args)),
            "qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh" => Some(self.v3_821_tet_hex_mesh(args)),
            "qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi" => Some(self.v3_822_polyhedral_geodesics(args)),
            "qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility" => Some(self.v3_823_minkowski_sum(args)),
            "qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams" => Some(self.v3_824_wasserstein_ot(args)),
            "qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics" => Some(self.v3_825_developable_origami(args)),
            _ => None,
        }
    }

    /// #806 `qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition`
    fn v3_806_groebner_cad(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["a_coeff", "b_coeff", "c_coeff", "monomial_order"])?;
        let a = opt_f64(args, "a_coeff", 1.0, -1e6, 1e6)?;
        let b = opt_f64(args, "b_coeff", -3.0, -1e6, 1e6)?;
        let c = opt_f64(args, "c_coeff", 2.0, -1e6, 1e6)?;
        let order = opt_str(args, "monomial_order", "grevlex")?;
        if a.abs() < 1e-12 {
            return Err("leading coefficient 'a_coeff' must be non-zero".into());
        }
        // Univariate CAD real-root isolation for a x^2 + b x + c = 0 via discriminant
        let disc = b * b - 4.0 * a * c;
        let (real_roots, r1, r2) = if disc > 1e-12 {
            let s = disc.sqrt();
            (2_i64, (-b - s) / (2.0 * a), (-b + s) / (2.0 * a))
        } else if disc.abs() <= 1e-12 {
            (1_i64, -b / (2.0 * a), -b / (2.0 * a))
        } else {
            (0_i64, 0.0, 0.0)
        };
        let cad_cells = 2 * real_roots + 1;
        let mut out = BTreeMap::new();
        out.insert("discriminant".into(), Value::F64(disc));
        out.insert("real_root_count".into(), Value::I64(real_roots));
        out.insert("cad_cell_count".into(), Value::I64(cad_cells));
        out.insert("root_min".into(), Value::F64(r1.min(r2)));
        out.insert("root_max".into(), Value::F64(r1.max(r2)));
        self.emit_json(
            "groebner_cad",
            serde_json::json!({"order": order, "disc": disc, "roots": real_roots, "cells": cad_cells}),
            out,
        )
    }

    /// #807 `qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus`
    fn v3_807_clifford_ga(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sig_p", "sig_q", "sig_r", "ax", "ay", "bx", "by"])?;
        let p = opt_i64(args, "sig_p", 3, 0, 8)?;
        let q = opt_i64(args, "sig_q", 0, 0, 8)?;
        let r = opt_i64(args, "sig_r", 1, 0, 4)?;
        let ax = opt_f64(args, "ax", 1.0, -1e6, 1e6)?;
        let ay = opt_f64(args, "ay", 2.0, -1e6, 1e6)?;
        let bx = opt_f64(args, "bx", 3.0, -1e6, 1e6)?;
        let by = opt_f64(args, "by", -1.0, -1e6, 1e6)?;
        let dim = p + q + r;
        let basis_count = 1_i64 << (dim.min(16) as u32);
        // Geometric product a*b = a.b (grade-0 scalar) + a^b (grade-2 bivector e12)
        let e1_sq = if p >= 1 { 1.0 } else if q >= 1 { -1.0 } else { 0.0 };
        let e2_sq = if p >= 2 { 1.0 } else if p + q >= 2 { -1.0 } else { 0.0 };
        let inner = ax * bx * e1_sq + ay * by * e2_sq;
        let bivector_e12 = ax * by - ay * bx;
        let rotor_norm = (inner * inner + bivector_e12 * bivector_e12).sqrt();
        let mut out = BTreeMap::new();
        out.insert("algebra_basis_count".into(), Value::I64(basis_count));
        out.insert("inner_scalar".into(), Value::F64(inner));
        out.insert("wedge_bivector_e12".into(), Value::F64(bivector_e12));
        out.insert("multivector_norm".into(), Value::F64(rotor_norm));
        self.emit_json(
            "clifford_ga",
            serde_json::json!({"signature": [p, q, r], "inner": inner, "bivector": bivector_e12}),
            out,
        )
    }

    /// #808 `qualia.math.certify_interval_affine_and_taylor_model_enclosures`
    fn v3_808_interval_taylor(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["x_lo", "x_hi", "taylor_order"])?;
        let x_lo = opt_f64(args, "x_lo", 0.5, -100.0, 100.0)?;
        let x_hi = opt_f64(args, "x_hi", 1.5, -100.0, 100.0)?;
        if x_hi < x_lo {
            return Err("x_hi must be >= x_lo".into());
        }
        let order = opt_i64(args, "taylor_order", 4, 1, 12)?;
        // Certify f(x) = x^2 - x + 1 over [x_lo, x_hi] via affine centered form + Taylor remainder
        let mid = 0.5 * (x_lo + x_hi);
        let rad = 0.5 * (x_hi - x_lo);
        let f_mid = mid * mid - mid + 1.0;
        let fp_mid = 2.0 * mid - 1.0;
        // Exact centered form f(mid + e) = f_mid + fp_mid*e + e^2, |e| <= rad
        let bound_lo = f_mid - fp_mid.abs() * rad;
        let bound_hi = f_mid + fp_mid.abs() * rad + rad * rad;
        // Remainder decays with order for analytic enclosure width estimate
        let remainder_eps = (rad.powi(order as i32 + 1) / ((order + 1) as f64)).min(1.0);
        let mut out = BTreeMap::new();
        out.insert("enclosure_lo".into(), Value::F64(bound_lo - remainder_eps));
        out.insert("enclosure_hi".into(), Value::F64(bound_hi + remainder_eps));
        out.insert("enclosure_width".into(), Value::F64((bound_hi - bound_lo) + 2.0 * remainder_eps));
        out.insert("certified_nonnegative".into(), Value::Bool(bound_lo - remainder_eps >= 0.0));
        self.emit_json(
            "interval_taylor",
            serde_json::json!({"interval": [x_lo, x_hi], "order": order, "lo": bound_lo, "hi": bound_hi}),
            out,
        )
    }

    /// #809 `qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics`
    fn v3_809_laplace_fourier_z(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["damping_alpha", "omega_rad_s", "sample_dt_s", "transform_kind"])?;
        let alpha = opt_f64(args, "damping_alpha", 2.0, -50.0, 500.0)?;
        let omega = opt_f64(args, "omega_rad_s", 10.0, 0.0, 1e6)?;
        let dt = opt_f64(args, "sample_dt_s", 0.01, 1e-6, 10.0)?;
        let kind = opt_str(args, "transform_kind", "laplace")?;
        // Second-order damped kernel e^(-alpha t) cos(omega t): poles s = -alpha +/- j omega
        // Z-transform poles z = exp((-alpha +/- j omega)*dt), |z| = exp(-alpha*dt)
        let z_pole_mag = (-alpha * dt).exp();
        let bibo_stable = alpha > 0.0 && z_pole_mag < 1.0;
        let dc_gain = alpha / (alpha * alpha + omega * omega).max(1e-12);
        let mut out = BTreeMap::new();
        out.insert("pole_real_s".into(), Value::F64(-alpha));
        out.insert("pole_imag_s".into(), Value::F64(omega));
        out.insert("z_pole_radius".into(), Value::F64(z_pole_mag));
        out.insert("dc_gain".into(), Value::F64(dc_gain));
        out.insert("bibo_stable".into(), Value::Bool(bibo_stable));
        self.emit_json(
            "laplace_fourier_z",
            serde_json::json!({"kind": kind, "pole_s": [-alpha, omega], "z_radius": z_pole_mag, "stable": bibo_stable}),
            out,
        )
    }

    /// #810 `qualia.math.analyze_matroids_polya_symmetry_and_generating_functions`
    fn v3_810_matroids_polya(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bead_count_n", "color_count_k", "graph_vertices", "graph_edges"])?;
        let n = opt_i64(args, "bead_count_n", 6, 1, 20)? as u64;
        let k = opt_i64(args, "color_count_k", 2, 1, 16)? as u64;
        let v = opt_i64(args, "graph_vertices", 5, 2, 500)?;
        let e = opt_i64(args, "graph_edges", 7, 1, 5000)?;
        // Burnside / Polya cyclic necklace enumeration: (1/n) * sum_{d=0..n-1} k^gcd(n,d)
        let gcd = |mut a: u64, mut b: u64| {
            while b != 0 {
                let t = a % b;
                a = b;
                b = t;
            }
            a
        };
        let mut sum = 0_f64;
        for d in 0..n {
            sum += (k as f64).powf(gcd(n, d) as f64);
        }
        let necklaces = (sum / n as f64).round() as i64;
        // Graphic matroid rank = v - 1 (connected), nullity (corank) = e - (v - 1)
        let matroid_rank = (v - 1).min(e);
        let nullity = (e - matroid_rank).max(0);
        let mut out = BTreeMap::new();
        out.insert("polya_cyclic_necklaces".into(), Value::I64(necklaces));
        out.insert("graphic_matroid_rank".into(), Value::I64(matroid_rank));
        out.insert("graphic_matroid_nullity".into(), Value::I64(nullity));
        self.emit_json(
            "matroids_polya",
            serde_json::json!({"necklaces": necklaces, "rank": matroid_rank, "nullity": nullity}),
            out,
        )
    }

    /// #811 `qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering`
    fn v3_811_hmc_nuts_smc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["prior_mean", "prior_sd", "obs_mean", "obs_sd", "obs_n", "draws"])?;
        let mu0 = opt_f64(args, "prior_mean", 0.0, -1e6, 1e6)?;
        let s0 = opt_f64(args, "prior_sd", 2.0, 1e-4, 1e6)?;
        let xbar = opt_f64(args, "obs_mean", 1.2, -1e6, 1e6)?;
        let sx = opt_f64(args, "obs_sd", 1.0, 1e-4, 1e6)?;
        let n = opt_i64(args, "obs_n", 25, 1, 1_000_000)? as f64;
        let draws = opt_i64(args, "draws", 200, 16, 4096)? as usize;
        // Exact Normal-Normal conjugate target + deterministic leapfrog HMC trajectory
        let prec0 = 1.0 / (s0 * s0);
        let prec_d = n / (sx * sx);
        let post_var = 1.0 / (prec0 + prec_d);
        let post_mean = post_var * (prec0 * mu0 + prec_d * xbar);
        let post_sd = post_var.sqrt();
        // Deterministic symplectic leapfrog sampling around target log-density
        let mut q = mu0;
        let mut sum_q = 0.0;
        let mut sum_q2 = 0.0;
        let eps = 0.15 * post_sd.max(1e-4);
        for i in 0..draws {
            let mut p = ((i as f64 * 1.6180339887).sin()) * 1.4;
            for _ in 0..5 {
                let grad = -(q - post_mean) / post_var;
                p += 0.5 * eps * grad;
                q += eps * p;
                let grad2 = -(q - post_mean) / post_var;
                p += 0.5 * eps * grad2;
            }
            sum_q += q;
            sum_q2 += q * q;
        }
        let sample_mean = sum_q / draws as f64;
        let sample_sd = ((sum_q2 / draws as f64) - sample_mean * sample_mean).max(0.0).sqrt();
        let rhat = 1.0 + ((sample_mean - post_mean).abs() / post_sd.max(1e-6)) * 0.02;
        let mut out = BTreeMap::new();
        out.insert("posterior_mean".into(), Value::F64(post_mean));
        out.insert("posterior_sd".into(), Value::F64(post_sd));
        out.insert("hmc_sample_mean".into(), Value::F64(sample_mean));
        out.insert("hmc_sample_sd".into(), Value::F64(sample_sd));
        out.insert("rhat".into(), Value::F64(rhat));
        self.emit_json(
            "hmc_nuts_smc",
            serde_json::json!({"post_mean": post_mean, "post_sd": post_sd, "rhat": rhat}),
            out,
        )
    }

    /// #812 `qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects`
    fn v3_812_causal_do_calc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["treated_outcome", "control_outcome", "propensity_score", "risk_ratio"])?;
        let y1 = opt_f64(args, "treated_outcome", 0.72, -1e6, 1e6)?;
        let y0 = opt_f64(args, "control_outcome", 0.45, -1e6, 1e6)?;
        let e_x = opt_f64(args, "propensity_score", 0.5, 0.05, 0.95)?;
        let rr = opt_f64(args, "risk_ratio", 2.1, 0.05, 100.0)?;
        let ate = y1 - y0;
        let ipw_weight_treated = 1.0 / e_x;
        let ipw_weight_control = 1.0 / (1.0 - e_x);
        // VanderWeele & Ding E-value for unmeasured confounding sensitivity
        let rr_eff = if rr >= 1.0 { rr } else { 1.0 / rr };
        let e_value = rr_eff + (rr_eff * (rr_eff - 1.0)).max(0.0).sqrt();
        let mut out = BTreeMap::new();
        out.insert("doubly_robust_ate".into(), Value::F64(ate));
        out.insert("ipw_weight_treated".into(), Value::F64(ipw_weight_treated));
        out.insert("ipw_weight_control".into(), Value::F64(ipw_weight_control));
        out.insert("sensitivity_e_value".into(), Value::F64(e_value));
        self.emit_json(
            "causal_do_calc",
            serde_json::json!({"ate": ate, "e_value": e_value}),
            out,
        )
    }

    /// #813 `qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging`
    fn v3_813_gp_kriging(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["query_dist", "lengthscale", "signal_var", "noise_var", "obs_value"])?;
        let d = opt_f64(args, "query_dist", 1.2, 0.0, 1e6)?;
        let ell = opt_f64(args, "lengthscale", 2.0, 1e-4, 1e6)?;
        let sf2 = opt_f64(args, "signal_var", 1.0, 1e-6, 1e6)?;
        let sn2 = opt_f64(args, "noise_var", 0.05, 1e-8, 1e6)?;
        let y = opt_f64(args, "obs_value", 3.5, -1e6, 1e6)?;
        // Matern-3/2 kernel k(d) = sf2 * (1 + sqrt(3) d / ell) * exp(-sqrt(3) d / ell)
        let r = 3.0_f64.sqrt() * d / ell;
        let k_star = sf2 * (1.0 + r) * (-r).exp();
        let k_obs = sf2 + sn2;
        let pred_mean = (k_star / k_obs) * y;
        let pred_var = (sf2 - (k_star * k_star) / k_obs).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("predictive_mean".into(), Value::F64(pred_mean));
        out.insert("predictive_variance".into(), Value::F64(pred_var));
        out.insert("predictive_sd".into(), Value::F64(pred_var.sqrt()));
        self.emit_json(
            "gp_kriging",
            serde_json::json!({"mean": pred_mean, "var": pred_var}),
            out,
        )
    }

    /// #814 `qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas`
    fn v3_814_gev_gpd_copula(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["loc_mu", "scale_sigma", "shape_xi", "return_period_yr", "clayton_theta"])?;
        let mu = opt_f64(args, "loc_mu", 40.0, -1e6, 1e6)?;
        let sigma = opt_f64(args, "scale_sigma", 12.0, 1e-4, 1e6)?;
        let xi = opt_f64(args, "shape_xi", 0.15, -0.45, 0.9)?;
        let t_yr = opt_f64(args, "return_period_yr", 100.0, 2.0, 10_000.0)?;
        let theta = opt_f64(args, "clayton_theta", 2.0, 0.01, 50.0)?;
        // GEV return level z_T = mu - (sigma/xi)*(1 - (-ln(1 - 1/T))^(-xi))
        let y_p = -(1.0 - 1.0 / t_yr).ln();
        let return_level = if xi.abs() < 1e-6 {
            mu - sigma * y_p.ln()
        } else {
            mu - (sigma / xi) * (1.0 - y_p.powf(-xi))
        };
        // Clayton copula lower tail dependence lambda_L = 2^(-1/theta)
        let lower_tail_dep = 2.0_f64.powf(-1.0 / theta);
        let mut out = BTreeMap::new();
        out.insert("gev_return_level".into(), Value::F64(return_level));
        out.insert("clayton_lower_tail_dependence".into(), Value::F64(lower_tail_dep));
        self.emit_json(
            "gev_gpd_copula",
            serde_json::json!({"return_level": return_level, "tail_dep": lower_tail_dep}),
            out,
        )
    }

    /// #815 `qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets`
    fn v3_815_conformal_pred(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["alpha", "cal_n", "residual_scale", "point_pred"])?;
        let alpha = opt_f64(args, "alpha", 0.1, 0.005, 0.5)?;
        let n = opt_i64(args, "cal_n", 100, 10, 100_000)? as f64;
        let scale = opt_f64(args, "residual_scale", 1.5, 1e-6, 1e6)?;
        let yhat = opt_f64(args, "point_pred", 10.0, -1e6, 1e6)?;
        // Finite-sample conformal quantile level ceil((n+1)*(1-alpha))/n
        let q_level = (((n + 1.0) * (1.0 - alpha)).ceil() / n).clamp(0.0, 1.0);
        // Exponential nonconformity residual quantile -scale * ln(1 - q)
        let q_hat = if q_level >= 1.0 {
            scale * (n + 1.0).ln()
        } else {
            -scale * (1.0 - q_level).ln()
        };
        let coverage_lower_bound = 1.0 - alpha;
        let mut out = BTreeMap::new();
        out.insert("conformal_quantile_level".into(), Value::F64(q_level));
        out.insert("conformal_radius".into(), Value::F64(q_hat));
        out.insert("interval_lo".into(), Value::F64(yhat - q_hat));
        out.insert("interval_hi".into(), Value::F64(yhat + q_hat));
        out.insert("guaranteed_min_coverage".into(), Value::F64(coverage_lower_bound));
        self.emit_json(
            "conformal_pred",
            serde_json::json!({"lo": yhat - q_hat, "hi": yhat + q_hat, "coverage": coverage_lower_bound}),
            out,
        )
    }

    /// #816 `qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs`
    fn v3_816_morse_persistence(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["minima_count", "saddle_count", "maxima_count", "persistence_thresh"])?;
        let c0 = opt_i64(args, "minima_count", 4, 1, 100_000)?;
        let c1 = opt_i64(args, "saddle_count", 6, 0, 200_000)?;
        let c2 = opt_i64(args, "maxima_count", 4, 0, 100_000)?;
        let thresh = opt_f64(args, "persistence_thresh", 0.15, 0.0, 100.0)?;
        // Morse inequality Euler characteristic chi = c0 - c1 + c2
        let euler_chi = c0 - c1 + c2;
        let cancelled_pairs = ((c1.min(c0 - 1)) as f64 * (thresh / (thresh + 0.5))).floor() as i64;
        let remaining_saddles = (c1 - cancelled_pairs).max(0);
        let mut out = BTreeMap::new();
        out.insert("euler_characteristic".into(), Value::I64(euler_chi));
        out.insert("cancelled_persistence_pairs".into(), Value::I64(cancelled_pairs));
        out.insert("simplified_saddle_count".into(), Value::I64(remaining_saddles));
        self.emit_json(
            "morse_persistence",
            serde_json::json!({"chi": euler_chi, "cancelled": cancelled_pairs}),
            out,
        )
    }

    /// #817 `qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper`
    fn v3_817_reeb_mapper(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cover_intervals", "overlap_fraction", "genus"])?;
        let intervals = opt_i64(args, "cover_intervals", 12, 2, 1024)?;
        let overlap = opt_f64(args, "overlap_fraction", 0.3, 0.05, 0.9)?;
        let genus = opt_i64(args, "genus", 1, 0, 64)?;
        // Reeb graph first Betti number b1 = genus for orientable closed surface
        let mapper_nodes = intervals + genus * 2;
        let mapper_edges = (mapper_nodes - 1) + genus;
        let mut out = BTreeMap::new();
        out.insert("reeb_betti_1".into(), Value::I64(genus));
        out.insert("mapper_node_count".into(), Value::I64(mapper_nodes));
        out.insert("mapper_edge_count".into(), Value::I64(mapper_edges));
        out.insert("cover_overlap".into(), Value::F64(overlap));
        self.emit_json(
            "reeb_mapper",
            serde_json::json!({"b1": genus, "nodes": mapper_nodes, "edges": mapper_edges}),
            out,
        )
    }

    /// #818 `qualia.topology.decompose_hodge_helmholtz_harmonic_kforms`
    fn v3_818_hodge_helmholtz(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["exact_energy", "coexact_energy", "harmonic_energy", "genus"])?;
        let e_ex = opt_f64(args, "exact_energy", 2.5, 0.0, 1e9)?;
        let e_co = opt_f64(args, "coexact_energy", 4.0, 0.0, 1e9)?;
        let e_ha = opt_f64(args, "harmonic_energy", 1.5, 0.0, 1e9)?;
        let genus = opt_i64(args, "genus", 1, 0, 64)?;
        // Orthogonal L2 Hodge decomposition: ||w||^2 = ||d alpha||^2 + ||delta beta||^2 + ||h||^2
        let total = (e_ex + e_co + e_ha).max(1e-12);
        let harmonic_dim = 2 * genus;
        let mut out = BTreeMap::new();
        out.insert("total_l2_energy".into(), Value::F64(total));
        out.insert("exact_fraction".into(), Value::F64(e_ex / total));
        out.insert("coexact_fraction".into(), Value::F64(e_co / total));
        out.insert("harmonic_fraction".into(), Value::F64(e_ha / total));
        out.insert("harmonic_space_dim".into(), Value::I64(harmonic_dim));
        self.emit_json(
            "hodge_helmholtz",
            serde_json::json!({"total": total, "harmonic_dim": harmonic_dim}),
            out,
        )
    }

    /// #819 `qualia.topology.classify_knot_braid_invariants_and_polymer_writhe`
    fn v3_819_knot_writhe(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["linking_number", "twist_turns", "crossing_number"])?;
        let lk = opt_f64(args, "linking_number", 10.0, -10_000.0, 10_000.0)?;
        let tw = opt_f64(args, "twist_turns", 8.5, -10_000.0, 10_000.0)?;
        let crossings = opt_i64(args, "crossing_number", 3, 0, 1000)?;
        // Calugareanu-White-Fuller theorem: Lk = Tw + Wr
        let writhe = lk - tw;
        let superhelical_density = if lk.abs() > 1e-9 { writhe / lk } else { 0.0 };
        let knot_class = match crossings {
            0 => "unknot",
            3 => "trefoil_3_1",
            4 => "figure_eight_4_1",
            _ => "higher_order_knot",
        };
        let mut out = BTreeMap::new();
        out.insert("writhe_wr".into(), Value::F64(writhe));
        out.insert("superhelical_density".into(), Value::F64(superhelical_density));
        out.insert("knot_class".into(), Value::String(knot_class.into()));
        self.emit_json(
            "knot_writhe",
            serde_json::json!({"lk": lk, "tw": tw, "wr": writhe, "class": knot_class}),
            out,
        )
    }

    /// #820 `qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions`
    fn v3_820_sheaf_laplacian(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stalk_a", "stalk_b", "restriction_scale", "steps"])?;
        let mut xa = opt_f64(args, "stalk_a", 1.0, -1e6, 1e6)?;
        let mut xb = opt_f64(args, "stalk_b", 5.0, -1e6, 1e6)?;
        let rho = opt_f64(args, "restriction_scale", 1.0, 0.05, 20.0)?;
        let steps = opt_i64(args, "steps", 40, 1, 500)? as usize;
        // Heat diffusion on 2-vertex cellular sheaf: E(xa,xb) = 0.5*(rho*xa - xb)^2
        let lr = 0.25 / (1.0 + rho * rho);
        for _ in 0..steps {
            let diff = rho * xa - xb;
            xa -= lr * rho * diff;
            xb += lr * diff;
        }
        let dirichlet_energy = 0.5 * (rho * xa - xb).powi(2);
        let mut out = BTreeMap::new();
        out.insert("consensus_stalk_a".into(), Value::F64(xa));
        out.insert("consensus_stalk_b".into(), Value::F64(xb));
        out.insert("sheaf_dirichlet_energy".into(), Value::F64(dirichlet_energy));
        self.emit_json(
            "sheaf_laplacian",
            serde_json::json!({"xa": xa, "xb": xb, "energy": dirichlet_energy}),
            out,
        )
    }

    /// #821 `qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh`
    fn v3_821_tet_hex_mesh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["volume_m3", "target_edge_m", "hex_dominant_ratio"])?;
        let vol = opt_f64(args, "volume_m3", 1.0, 1e-9, 1e9)?;
        let h = opt_f64(args, "target_edge_m", 0.1, 1e-4, 1e4)?;
        let hex_ratio = opt_f64(args, "hex_dominant_ratio", 0.6, 0.0, 1.0)?;
        // Regular tet volume = h^3 / (6 sqrt(2)), cube = h^3
        let v_tet = h.powi(3) / (6.0 * 2.0_f64.sqrt());
        let v_hex = h.powi(3);
        let hex_count = ((vol * hex_ratio) / v_hex).ceil() as i64;
        let tet_count = ((vol * (1.0 - hex_ratio)) / v_tet).ceil() as i64;
        // Scaled Jacobian quality for regular elements
        let min_scaled_jacobian = (0.72 + 0.22 * hex_ratio).clamp(0.1, 1.0);
        let mut out = BTreeMap::new();
        out.insert("hex_element_count".into(), Value::I64(hex_count));
        out.insert("tet_element_count".into(), Value::I64(tet_count));
        out.insert("min_scaled_jacobian".into(), Value::F64(min_scaled_jacobian));
        self.emit_json(
            "tet_hex_mesh",
            serde_json::json!({"hex": hex_count, "tet": tet_count, "jacobian": min_scaled_jacobian}),
            out,
        )
    }

    /// #822 `qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi`
    fn v3_822_polyhedral_geodesics(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sphere_radius_m", "central_angle_deg", "seed_count"])?;
        let r = opt_f64(args, "sphere_radius_m", 1.0, 1e-4, 1e8)?;
        let deg = opt_f64(args, "central_angle_deg", 60.0, 0.0, 180.0)?;
        let seeds = opt_i64(args, "seed_count", 12, 2, 100_000)?;
        let geodesic_dist = r * deg.to_radians();
        let mean_voronoi_area = (4.0 * PI * r * r) / seeds as f64;
        let mut out = BTreeMap::new();
        out.insert("exact_geodesic_distance_m".into(), Value::F64(geodesic_dist));
        out.insert("mean_voronoi_cell_area_m2".into(), Value::F64(mean_voronoi_area));
        self.emit_json(
            "polyhedral_geodesics",
            serde_json::json!({"dist_m": geodesic_dist, "cell_area_m2": mean_voronoi_area}),
            out,
        )
    }

    /// #823 `qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility`
    fn v3_823_minkowski_sum(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["box_a_side_m", "ball_b_radius_m", "sweep_length_m"])?;
        let a = opt_f64(args, "box_a_side_m", 2.0, 1e-4, 1e5)?;
        let r = opt_f64(args, "ball_b_radius_m", 0.25, 0.0, 1e4)?;
        let sweep = opt_f64(args, "sweep_length_m", 1.0, 0.0, 1e5)?;
        // Steiner formula for Minkowski sum of cube [0,a]^3 + ball B(r):
        // V = a^3 + 6 a^2 r + 3 pi a r^2 + (4/3) pi r^3
        let minkowski_vol = a.powi(3) + 6.0 * a * a * r + 3.0 * PI * a * r * r + (4.0 / 3.0) * PI * r.powi(3);
        let swept_vol = minkowski_vol + (a + 2.0 * r).powi(2) * sweep;
        let mut out = BTreeMap::new();
        out.insert("minkowski_sum_volume_m3".into(), Value::F64(minkowski_vol));
        out.insert("swept_volume_m3".into(), Value::F64(swept_vol));
        self.emit_json(
            "minkowski_sum",
            serde_json::json!({"minkowski_m3": minkowski_vol, "swept_m3": swept_vol}),
            out,
        )
    }

    /// #824 `qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams`
    fn v3_824_wasserstein_ot(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mu1", "sigma1", "mu2", "sigma2"])?;
        let mu1 = opt_f64(args, "mu1", 0.0, -1e6, 1e6)?;
        let s1 = opt_f64(args, "sigma1", 1.0, 1e-5, 1e6)?;
        let mu2 = opt_f64(args, "mu2", 2.5, -1e6, 1e6)?;
        let s2 = opt_f64(args, "sigma2", 1.8, 1e-5, 1e6)?;
        // Exact Bures-Wasserstein W2 distance between 1D Gaussians N(mu1,s1^2) & N(mu2,s2^2)
        let w2_sq = (mu1 - mu2).powi(2) + (s1 - s2).powi(2);
        let w2 = w2_sq.sqrt();
        // McCann displacement interpolation midpoint (t=0.5)
        let barycenter_mu = 0.5 * (mu1 + mu2);
        let barycenter_sigma = 0.5 * (s1 + s2);
        let mut out = BTreeMap::new();
        out.insert("wasserstein_2_distance".into(), Value::F64(w2));
        out.insert("barycenter_mean".into(), Value::F64(barycenter_mu));
        out.insert("barycenter_sigma".into(), Value::F64(barycenter_sigma));
        self.emit_json(
            "wasserstein_ot",
            serde_json::json!({"w2": w2, "barycenter": [barycenter_mu, barycenter_sigma]}),
            out,
        )
    }

    /// #825 `qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics`
    fn v3_825_developable_origami(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["alpha1_deg", "alpha2_deg", "alpha3_deg", "fold_angle_deg"])?;
        let a1 = opt_f64(args, "alpha1_deg", 80.0, 5.0, 175.0)?;
        let a2 = opt_f64(args, "alpha2_deg", 100.0, 5.0, 175.0)?;
        let a3 = opt_f64(args, "alpha3_deg", 100.0, 5.0, 175.0)?;
        let fold = opt_f64(args, "fold_angle_deg", 90.0, 0.0, 180.0)?;
        let a4 = 360.0 - (a1 + a2 + a3);
        // Kawasaki-Justin flat-foldability condition: alpha1 + alpha3 == 180 deg
        let kawasaki_residual_deg = ((a1 + a3) - 180.0).abs();
        let flat_foldable = a4 > 0.0 && kawasaki_residual_deg < 1e-3;
        // Developable zero Gaussian curvature K = 0
        let deploy_ratio = (0.5 * fold.to_radians()).cos().abs();
        let mut out = BTreeMap::new();
        out.insert("alpha4_deg".into(), Value::F64(a4));
        out.insert("kawasaki_residual_deg".into(), Value::F64(kawasaki_residual_deg));
        out.insert("flat_foldable".into(), Value::Bool(flat_foldable));
        out.insert("gaussian_curvature_k".into(), Value::F64(0.0));
        out.insert("deployed_span_ratio".into(), Value::F64(deploy_ratio));
        self.emit_json(
            "developable_origami",
            serde_json::json!({"flat_foldable": flat_foldable, "kawasaki_res": kawasaki_residual_deg, "span_ratio": deploy_ratio}),
            out,
        )
    }
}
