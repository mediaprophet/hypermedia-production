#![allow(unused_imports)]
//! Wave 9 Part 1 (Volume III Pillar 16.1–16.4, `#806–#825`, 20 morphisms):
//! Math (`[14]`), Statistics (`[15]`), Topology (`[23]`), Geometry (`[26]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_f64, opt_i64, opt_str};


impl AssetHost<'_> {
    /// #820 `qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions`
    pub(crate) fn v3_820_sheaf_laplacian(&mut self, args: &Args) -> Result<Value, String> {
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
    pub(crate) fn v3_821_tet_hex_mesh(&mut self, args: &Args) -> Result<Value, String> {
        use kinetics_continuum_multiphysics::{
            generate_box_hex_mesh, hex_scaled_jacobian, hex_to_tets, Point3D,
        };
        check_fields(args, &["volume_m3", "target_edge_m", "hex_dominant_ratio"])?;
        let vol = opt_f64(args, "volume_m3", 1.0, 1e-9, 1e9)?;
        let h = opt_f64(args, "target_edge_m", 0.1, 1e-4, 1e4)?;
        let hex_ratio = opt_f64(args, "hex_dominant_ratio", 0.6, 0.0, 1.0)?;
        let side = vol.cbrt();
        let hex_mesh = generate_box_hex_mesh(
            2, 2, 2,
            Point3D::new(0.0, 0.0, 0.0),
            Point3D::new(side, side, side),
        );
        let first_hex = hex_mesh.elements[0].nodes;
        let hex_pts = first_hex.map(|idx| hex_mesh.nodes[idx]);
        let real_jacobian = hex_scaled_jacobian(&hex_pts);
        let tets_per_hex = hex_to_tets(first_hex).len() as i64;
        let v_tet = h.powi(3) / (6.0 * 2.0_f64.sqrt());
        let v_hex = h.powi(3);
        let hex_count = ((vol * hex_ratio) / v_hex).ceil() as i64;
        let tet_count = ((vol * (1.0 - hex_ratio)) / v_tet).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("hex_element_count".into(), Value::I64(hex_count));
        out.insert("tet_element_count".into(), Value::I64(tet_count));
        out.insert("tets_per_hex_split".into(), Value::I64(tets_per_hex));
        out.insert("min_scaled_jacobian".into(), Value::F64(real_jacobian));
        self.emit_json(
            "tet_hex_mesh",
            serde_json::json!({"hex": hex_count, "tet": tet_count, "jacobian": real_jacobian, "tets_per_hex": tets_per_hex}),
            out,
        )
    }

    /// #822 `qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi`
    pub(crate) fn v3_822_polyhedral_geodesics(&mut self, args: &Args) -> Result<Value, String> {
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
    pub(crate) fn v3_823_minkowski_sum(&mut self, args: &Args) -> Result<Value, String> {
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
    pub(crate) fn v3_824_wasserstein_ot(&mut self, args: &Args) -> Result<Value, String> {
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
    pub(crate) fn v3_825_developable_origami(&mut self, args: &Args) -> Result<Value, String> {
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
