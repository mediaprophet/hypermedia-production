// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 8 Part 2 (Volume III Pillars 15.5–15.8, `#785–#805`, 21 morphisms):
//! Quantum (`[47]`), Sensing (`[37]`), Control (`[53]`), Robotics (`[79]`), and Materials (`[80]`).

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::meshes::{build_ct_fracture_mesh, build_ehl_bearing_mesh};
use super::super::{check_fields, opt_f64};

impl AssetHost<'_> {
    /// #804 `qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue`
    pub(crate) fn v3_804_paris_fatigue_xfem(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["delta_sigma_mpa", "crack_len_mm", "k_ic_mpa_sqrtm", "paris_c", "paris_m", "mesh"])?;
        let dsig = opt_f64(args, "delta_sigma_mpa", 140.0, 1.0, 2_000.0)?;
        let a_mm = opt_f64(args, "crack_len_mm", 4.0, 0.01, 500.0)?;
        let kic = opt_f64(args, "k_ic_mpa_sqrtm", 55.0, 1.0, 300.0)?;
        let c_p = opt_f64(args, "paris_c", 1.0e-11, 1.0e-16, 1.0e-5)?;
        let m_p = opt_f64(args, "paris_m", 3.0, 1.5, 6.0)?;
        let dk = 1.12 * dsig * (PI * (a_mm * 1.0e-3)).sqrt();
        let da_dn_mm = c_p * dk.powf(m_p) * 1_000.0;
        let fracture_safe = dk < kic;
        let mut out = BTreeMap::new();
        out.insert("delta_k_mpa_sqrtm".into(), Value::F64(dk));
        out.insert("da_dn_mm_cycle".into(), Value::F64(da_dn_mm));
        out.insert("fracture_safe".into(), Value::Bool(fracture_safe));
        let meta_report = serde_json::json!({"dk": dk, "da_dn_mm": da_dn_mm});
        let mesh = self.p15_mesh_arg_or(args, "mesh", || build_ct_fracture_mesh(a_mm))?;
        self.p15_commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/paris_xfem", "paris_xfem", 1.0, meta_report, out)
    }

    /// #805 `qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep`
    pub(crate) fn v3_805_archard_ehl_creep(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["archard_k", "normal_load_n", "slide_dist_m", "hardness_mpa", "film_thick_um", "roughness_um", "mesh"])?;
        let k_w = opt_f64(args, "archard_k", 1.0e-5, 1.0e-10, 1.0e-1)?;
        let fn_n = opt_f64(args, "normal_load_n", 500.0, 0.1, 1.0e7)?;
        let dist_m = opt_f64(args, "slide_dist_m", 10_000.0, 0.1, 1.0e9)?;
        let h_mpa = opt_f64(args, "hardness_mpa", 2_500.0, 10.0, 50_000.0)?;
        let h_film = opt_f64(args, "film_thick_um", 1.8, 0.001, 500.0)?;
        let ra = opt_f64(args, "roughness_um", 0.4, 0.005, 100.0)?;
        let wear_mm3 = (k_w * fn_n * dist_m / (h_mpa * 1.0e6)) * 1.0e9;
        let lambda_ratio = h_film / (ra * 2.0_f64.sqrt());
        let regime = if lambda_ratio >= 3.0 { "full_hydrodynamic_ehl" } else if lambda_ratio >= 1.0 { "mixed_lubrication" } else { "boundary_wear" };
        let mut out = BTreeMap::new();
        out.insert("archard_wear_mm3".into(), Value::F64(wear_mm3));
        out.insert("tallian_lambda".into(), Value::F64(lambda_ratio));
        out.insert("lubrication_regime".into(), Value::String(regime.into()));
        let meta_report = serde_json::json!({"wear_mm3": wear_mm3, "lambda": lambda_ratio, "regime": regime});
        let mesh = self.p15_mesh_arg_or(args, "mesh", || build_ehl_bearing_mesh(h_film))?;
        self.p15_commit_holo_checked(mesh, "https://ns.civics.au/qualiadb/entity/archard_ehl", "archard_ehl", 1.0, meta_report, out)
    }
}
