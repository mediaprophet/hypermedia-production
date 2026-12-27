// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 7 Part 1 (Volume III Pillars 14.1–14.4, `#691–#715`, 25 morphisms):
//! Biology (`[69]`), Genomics (`[73]`), Bio (`[64]`), and Anatomy (`[27]`).

use crate::{Args, Artifact, AssetHost};
use biosphere_authoring_forge::{step_vascular_thermoregulation_lwir, VascularThermoZone};
use std::collections::BTreeMap;
use vibe::Value;

use super::super::meshes::{
    build_endocrine_pair_mesh, build_nephron_mesh, build_thermoreg_body_mesh,
    verify_holo_v2_sealed,
};
use super::super::{check_fields, opt_f64};

impl AssetHost<'_> {
    pub(in crate::vol3_pillar14_life_sciences) fn mesh_arg_or<F: FnOnce() -> qualia_core_db::render::assets::Mesh>(
        &self,
        args: &Args,
        key: &str,
        fallback: F,
    ) -> Result<qualia_core_db::render::assets::Mesh, String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Mesh(m) => Ok(m.clone()),
                _ => Err(format!("argument '{key}' must be a mesh handle")),
            }
        } else {
            Ok(fallback())
        }
    }

    pub(in crate::vol3_pillar14_life_sciences) fn commit_holo_checked(
        &mut self,
        mesh: qualia_core_db::render::assets::Mesh,
        iri: &str,
        prefix: &str,
        layer_id: f32,
        meta_report: serde_json::Value,
        mut out: BTreeMap<String, Value>,
    ) -> Result<Value, String> {
        let tri_count = mesh.triangles.len() as i64;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(mesh, iri, prefix, layer_id)?;
        let holo_ok = match self.workspace.get(&h_10d)? {
            Artifact::Encoded(res) => verify_holo_v2_sealed(&res.bytes)?,
            _ => false,
        };
        let (h_q42, _) = self.wb_commit_cborld_q42(
            &format!("{prefix}_q42"),
            iri,
            &[("telemetry", meta_report)],
        )?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("mesh_triangles".into(), Value::I64(tri_count));
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    /// #713 `qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance`
    pub(crate) fn v3_713_nephron_renal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["p_gc_mmhg", "p_bs_mmhg", "pi_gc_mmhg", "hco3_meq_l", "pco2_mmhg", "mesh"])?;
        let p_gc = opt_f64(args, "p_gc_mmhg", 55.0, 20.0, 100.0)?;
        let p_bs = opt_f64(args, "p_bs_mmhg", 15.0, 5.0, 50.0)?;
        let pi_gc = opt_f64(args, "pi_gc_mmhg", 30.0, 10.0, 50.0)?;
        let hco3 = opt_f64(args, "hco3_meq_l", 24.0, 5.0, 50.0)?;
        let pco2 = opt_f64(args, "pco2_mmhg", 40.0, 15.0, 100.0)?;
        let nfp = (p_gc - p_bs - pi_gc).max(0.0);
        let gfr_ml_min = 12.5 * nfp;
        let arterial_ph = 6.1 + (hco3 / (0.03 * pco2)).log10();
        let mut out = BTreeMap::new();
        out.insert("gfr_ml_min".into(), Value::F64(gfr_ml_min));
        out.insert("arterial_ph".into(), Value::F64(arterial_ph));
        let meta_report = serde_json::json!({"gfr_ml_min": gfr_ml_min, "arterial_ph": arterial_ph});
        let mesh = self.mesh_arg_or(args, "mesh", || build_nephron_mesh(gfr_ml_min))?;
        self.commit_holo_checked(
            mesh,
            "https://ns.civics.au/qualiadb/entity/nephron_renal",
            "nephron_renal",
            4.0,
            meta_report,
            out,
        )
    }

    /// #714 `qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis`
    pub(crate) fn v3_714_endocrine_hpa(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glucose_mg_dl", "insulin_sensitivity", "stress_drive", "mesh"])?;
        let gluc = opt_f64(args, "glucose_mg_dl", 105.0, 30.0, 600.0)?;
        let s_i = opt_f64(args, "insulin_sensitivity", 1.0, 0.1, 4.0)?;
        let stress = opt_f64(args, "stress_drive", 0.35, 0.0, 1.0)?;
        let insulin_uu_ml = 6.0 + 0.45 * (gluc - 80.0).max(0.0) / s_i;
        let cortisol_ug_dl = 8.0 + 18.0 * stress;
        let mut out = BTreeMap::new();
        out.insert("insulin_uu_ml".into(), Value::F64(insulin_uu_ml));
        out.insert("cortisol_ug_dl".into(), Value::F64(cortisol_ug_dl));
        let meta_report = serde_json::json!({"insulin_uu_ml": insulin_uu_ml, "cortisol_ug_dl": cortisol_ug_dl});
        let mesh = self.mesh_arg_or(args, "mesh", || build_endocrine_pair_mesh(insulin_uu_ml, cortisol_ug_dl))?;
        self.commit_holo_checked(
            mesh,
            "https://ns.civics.au/qualiadb/entity/endocrine_hpa",
            "endocrine_hpa",
            4.0,
            meta_report,
            out,
        )
    }

    /// #715 `qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation`
    pub(crate) fn v3_715_thermoregulation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["metabolic_w", "ambient_c", "clothing_clo", "bsa_m2", "mesh"])?;
        let met_w = opt_f64(args, "metabolic_w", 120.0, 40.0, 1_500.0)?;
        let t_amb = opt_f64(args, "ambient_c", 22.0, -50.0, 60.0)?;
        let clo = opt_f64(args, "clothing_clo", 0.7, 0.05, 5.0)?;
        let bsa = opt_f64(args, "bsa_m2", 1.85, 0.25, 3.5)?;
        let r_tot = clo * 0.155 + 0.11;
        let dry_loss_w = bsa * (34.0 - t_amb) / r_tot;
        let sweat_req_w = (met_w - dry_loss_w).max(0.0);
        let core_temp_c = (37.0 + (sweat_req_w - 250.0).max(0.0) * 0.004 - (dry_loss_w - met_w - 150.0).max(0.0) * 0.004).clamp(32.0, 42.0);
        let mut zones = [VascularThermoZone {
            core_temp_c: core_temp_c as f32,
            skin_temp_c: 33.0,
            vasodilation: ((core_temp_c - 36.6) / 1.5).clamp(0.0, 1.0) as f32,
            counter_curr_eff: 0.90,
            blood_perf_ml_100g_m: 15.0,
            saliva_wetness: (sweat_req_w / 400.0).clamp(0.0, 1.0) as f32,
            evap_heat_loss_w_m2: (sweat_req_w / bsa.max(0.25)) as f32,
            lwir_exitance_w_m2: 0.0,
            wien_peak_nm: 9300.0,
            emissivity: 0.98,
            pelage_insul_k_m2_w: (clo * 0.155) as f32,
            zone_area_m2: bsa as f32,
            zone_kind: 0,
            skl2_zone_bone: 0,
            emf_cell_idx: 0,
            flags: 0,
        }];
        step_vascular_thermoregulation_lwir(&mut zones, t_amb as f32, 0.5, 1.0);
        let mut out = BTreeMap::new();
        out.insert("core_temp_c".into(), Value::F64(core_temp_c));
        out.insert("sweat_req_w".into(), Value::F64(sweat_req_w));
        out.insert("lwir_exitance_w_m2".into(), Value::F64(zones[0].lwir_exitance_w_m2 as f64));
        let meta_report = serde_json::json!({
            "core_temp_c": core_temp_c,
            "sweat_req_w": sweat_req_w,
            "lwir_exitance_w_m2": zones[0].lwir_exitance_w_m2
        });
        let mesh = self.mesh_arg_or(args, "mesh", || build_thermoreg_body_mesh(core_temp_c))?;
        self.commit_holo_checked(
            mesh,
            "https://ns.civics.au/qualiadb/entity/thermoreg",
            "thermoreg",
            4.0,
            meta_report,
            out,
        )
    }
}
