//! Clean-room implementations of:
//! - `hypermedia.kinetics.solve_multibody_joints`
//! - `hypermedia.interchange.export_urdf_and_iges`
//! - `hypermedia.discourse.compile_weld_and_gdt_drawing`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, record, required, text};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #300: `hypermedia.kinetics.solve_multibody_joints`
    pub(crate) fn solve_multibody_joints(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["bodies", "joints", "links", "gravity_m_s2", "dt_s", "steps", "integrator"],
        )?;
        let bodies_val = list(required(args, "bodies")?)?;
        let joints_val = list(required(args, "joints")?)?;
        if bodies_val.is_empty() || bodies_val.len() > 64 {
            return Err("bodies requires 1 to 64 rigid bodies".into());
        }
        let g = number(args, "gravity_m_s2", 9.806_65)?;
        let dt = number(args, "dt_s", 0.01)?;
        let steps = opt_usize(args, "steps", 50, 1, 2000)?;
        let integrator = opt_str(args, "integrator", "rk4")?;
        if !matches!(integrator, "rk4" | "semi_implicit") || !(dt > 1e-5 && dt <= 0.1) {
            return Err("Invalid integrator or dt_s".into());
        }
        self.charge(bodies_val.len() * steps * 16, 16_384)?;

        // Parse bodies: (mass_kg, inertia_kg_m2, q_rad_or_m, qdot, stop_min, stop_max)
        let mut state: Vec<(f64, f64, f64, f64, f64, f64)> = Vec::with_capacity(bodies_val.len());
        for (i, bv) in bodies_val.iter().enumerate() {
            let brec = record(bv)?;
            let mass = number(brec, "mass_kg", 1.0)?;
            let inertia = number(brec, "inertia_kg_m2", 0.05)?;
            let q0 = number(brec, "q0", 0.0)?;
            let qdot0 = number(brec, "qdot0", 0.0)?;
            if !(mass > 0.0 && inertia > 0.0) {
                return Err(format!("Body {i} requires positive mass_kg and inertia_kg_m2"));
            }
            state.push((mass, inertia, q0, qdot0, -std::f64::consts::PI, std::f64::consts::PI));
        }

        // Apply joint limits / damping from joints list
        let mut damping = vec![0.05f64; state.len()];
        let mut arm_len = vec![0.25f64; state.len()];
        for jv in joints_val {
            let jrec = record(jv)?;
            let kind = opt_str(jrec, "kind", "revolute")?;
            if !matches!(kind, "rigid" | "revolute" | "slider" | "cylindrical" | "planar" | "ball") {
                return Err(format!("Unsupported joint kind '{kind}'"));
            }
            let b_idx = opt_usize(jrec, "child", 0, 0, state.len() - 1)?;
            let lo = number(jrec, "limit_min", -std::f64::consts::PI)?;
            let hi = number(jrec, "limit_max", std::f64::consts::PI)?;
            state[b_idx].4 = lo;
            state[b_idx].5 = hi;
            damping[b_idx] = number(jrec, "damping", 0.05)?.max(0.0);
            arm_len[b_idx] = number(jrec, "arm_m", 0.25)?.max(0.01);
        }

        let mut impacts = 0u64;
        let mut peak_torque_nm = 0.0f64;
        let mut final_ke = 0.0f64;
        let mut final_pe = 0.0f64;

        for _ in 0..steps {
            for (i, b) in state.iter_mut().enumerate() {
                let (m, moi, q, qd, lo, hi) = *b;
                let l = arm_len[i];
                let c = damping[i];
                let accel = |angle: f64, omega: f64| -> f64 {
                    let grav_tau = -m * g * l * angle.sin();
                    let damp_tau = -c * omega;
                    (grav_tau + damp_tau) / moi
                };
                let (nq, nqd) = if integrator == "rk4" {
                    let k1q = qd;
                    let k1v = accel(q, qd);
                    let k2q = qd + 0.5 * dt * k1v;
                    let k2v = accel(q + 0.5 * dt * k1q, qd + 0.5 * dt * k1v);
                    let k3q = qd + 0.5 * dt * k2v;
                    let k3v = accel(q + 0.5 * dt * k2q, qd + 0.5 * dt * k2v);
                    let k4q = qd + dt * k3v;
                    let k4v = accel(q + dt * k3q, qd + dt * k3v);
                    (
                        q + (dt / 6.0) * (k1q + 2.0 * k2q + 2.0 * k3q + k4q),
                        qd + (dt / 6.0) * (k1v + 2.0 * k2v + 2.0 * k3v + k4v),
                    )
                } else {
                    let a = accel(q, qd);
                    let v1 = qd + a * dt;
                    (q + v1 * dt, v1)
                };
                let (proj_q, proj_qd) = if nq < lo {
                    impacts += 1;
                    (lo, -nqd * 0.3)
                } else if nq > hi {
                    impacts += 1;
                    (hi, -nqd * 0.3)
                } else {
                    (nq, nqd)
                };
                peak_torque_nm = peak_torque_nm.max((m * g * l * proj_q.sin()).abs());
                b.2 = proj_q;
                b.3 = proj_qd;
            }
        }

        let mut final_qs = Vec::with_capacity(state.len());
        for (i, &(m, moi, q, qd, _, _)) in state.iter().enumerate() {
            final_ke += 0.5 * moi * qd * qd;
            final_pe += m * g * arm_len[i] * (1.0 - q.cos());
            final_qs.push(Value::F64(q));
        }

        Ok(rec(BTreeMap::from([
            ("integrator".into(), Value::String(integrator.to_string())),
            ("steps".into(), Value::U64(steps as u64)),
            ("final_joint_values".into(), Value::List(final_qs)),
            ("stop_impacts".into(), Value::U64(impacts)),
            ("peak_reaction_torque_nm".into(), Value::F64(peak_torque_nm)),
            ("kinetic_energy_j".into(), Value::F64(final_ke)),
            ("potential_energy_j".into(), Value::F64(final_pe)),
        ])))
    }

    /// #301: `hypermedia.interchange.export_urdf_and_iges`
    pub(crate) fn export_urdf_and_iges(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["format", "name", "mesh", "links", "joints"])?;
        let fmt = opt_str(args, "format", "urdf")?;
        let name = text(required(args, "name")?)?;
        if name.is_empty() || name.len() > 64 {
            return Err("name must be 1..=64 UTF-8 bytes".into());
        }

        let (payload, ext) = match fmt {
            "urdf" => {
                let mut xml = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<robot name=\"{name}\">\n");
                let mut link_count = 0usize;
                if let Some(lv) = args.get("links") {
                    for l in list(lv)? {
                        let lrec = record(l)?;
                        let lname = opt_str(lrec, "name", "base_link")?;
                        let mass = number(lrec, "mass_kg", 1.0)?;
                        xml.push_str(&format!(
                            "  <link name=\"{lname}\"><inertial><mass value=\"{mass:.4}\"/><inertia ixx=\"0.01\" ixy=\"0\" ixz=\"0\" iyy=\"0.01\" iyz=\"0\" izz=\"0.01\"/></inertial></link>\n"
                        ));
                        link_count += 1;
                    }
                }
                if link_count == 0 {
                    xml.push_str("  <link name=\"base_link\"><inertial><mass value=\"1.0000\"/></inertial></link>\n");
                }
                if let Some(jv) = args.get("joints") {
                    for j in list(jv)? {
                        let jrec = record(j)?;
                        let jname = opt_str(jrec, "name", "joint_0")?;
                        let jtype = opt_str(jrec, "type", "revolute")?;
                        let parent = opt_str(jrec, "parent", "base_link")?;
                        let child = opt_str(jrec, "child", "link_1")?;
                        xml.push_str(&format!(
                            "  <joint name=\"{jname}\" type=\"{jtype}\"><parent link=\"{parent}\"/><child link=\"{child}\"/><axis xyz=\"0 0 1\"/></joint>\n"
                        ));
                    }
                }
                xml.push_str("</robot>\n");
                (xml.into_bytes(), "urdf")
            }
            "iges" => {
                let iges = format!(
                    "Hypermedia-Production IGES 5.3 Export: {name:<32}S      1\n\
                     1H,,1H;,7H{name:<7},10Hmodel.iges,10HQualiaCAD ,3H1.0,32,38,6,308,15,   G      1\n\
                     1.0,2,2HMM,1,0.01,15H20261206.000000,1E-6,1000.0;                       G      2\n\
                     S      1G      2D      0P      0                                        T      1\n"
                );
                (iges.into_bytes(), "igs")
            }
            "3mf" => {
                let mut xml = String::from(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n  <resources><object id=\"1\" type=\"model\"><mesh>\n",
                );
                if let Some(mh) = args.get("mesh") {
                    let Artifact::Mesh(m) = self.workspace.get(mh)? else {
                        return Err("Expected mesh handle for 'mesh'".into());
                    };
                    xml.push_str("    <vertices>\n");
                    for p in &m.positions {
                        xml.push_str(&format!(
                            "      <vertex x=\"{:.4}\" y=\"{:.4}\" z=\"{:.4}\"/>\n",
                            p[0] * 1000.0,
                            p[1] * 1000.0,
                            p[2] * 1000.0
                        ));
                    }
                    xml.push_str("    </vertices><triangles>\n");
                    for t in &m.triangles {
                        xml.push_str(&format!("      <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>\n", t[0], t[1], t[2]));
                    }
                    xml.push_str("    </triangles>\n");
                }
                xml.push_str("  </mesh></object></resources>\n  <build><item objectid=\"1\"/></build>\n</model>\n");
                (xml.into_bytes(), "3mf")
            }
            other => return Err(format!("Unsupported interchange format '{other}'. Expected urdf, iges, or 3mf")),
        };

        let digest = format!("{:x}", Sha256::digest(&payload));
        let byte_len = payload.len();
        let res_h = store_encoded(self, format!("{name}.{ext}"), ext, payload)?;
        Ok(rec(BTreeMap::from([
            ("format".into(), Value::String(fmt.to_string())),
            ("resource".into(), res_h),
            ("bytes".into(), Value::U64(byte_len as u64)),
            ("sha256".into(), Value::String(digest)),
        ])))
    }

    /// #302: `hypermedia.discourse.compile_weld_and_gdt_drawing`
    pub(crate) fn compile_weld_and_gdt_drawing(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["title", "sheet", "welds", "gdt_callouts", "bom_rows", "steel_density_kg_m3"],
        )?;
        let title = text(required(args, "title")?)?;
        let sheet = opt_str(args, "sheet", "A3")?;
        let (sw, sh) = match sheet {
            "A4" => (297.0f64, 210.0f64),
            "A3" => (420.0, 297.0),
            "A2" => (594.0, 420.0),
            "ANSI_B" => (431.8, 279.4),
            other => return Err(format!("Unsupported sheet size '{other}'. Expected A4, A3, A2, or ANSI_B")),
        };
        let density = number(args, "steel_density_kg_m3", 7850.0)?;
        self.charge(256, 8192)?;

        let mut total_weld_vol_mm3 = 0.0f64;
        let mut weld_count = 0usize;
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {sw:.1} {sh:.1}\">\n\
             <rect x=\"10\" y=\"10\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#ffffff\" stroke=\"#0f172a\" stroke-width=\"0.6\"/>\n\
             <text x=\"18\" y=\"26\" font-family=\"sans-serif\" font-size=\"8\" fill=\"#0f172a\">{title} ({sheet})</text>\n",
            sw - 20.0,
            sh - 20.0
        );

        if let Some(wv) = args.get("welds") {
            for (i, w) in list(wv)?.iter().enumerate() {
                let wrec = record(w)?;
                let kind = opt_str(wrec, "kind", "fillet")?;
                let leg_mm = number(wrec, "leg_mm", 5.0)?.max(0.5);
                let length_mm = number(wrec, "length_mm", 50.0)?.max(1.0);
                // Fillet cross-section = 0.5 * leg^2; groove ~ 0.65 * leg^2
                let area_mm2 = if kind == "groove" { 0.65 * leg_mm * leg_mm } else { 0.5 * leg_mm * leg_mm };
                total_weld_vol_mm3 += area_mm2 * length_mm;
                weld_count += 1;
                let y = 45.0 + i as f64 * 14.0;
                svg.push_str(&format!(
                    "  <text x=\"20\" y=\"{y:.1}\" font-family=\"monospace\" font-size=\"5\">WELD #{}: {kind} a={leg_mm:.1}mm L={length_mm:.1}mm</text>\n",
                    i + 1
                ));
            }
        }

        let mut gdt_count = 0usize;
        if let Some(gv) = args.get("gdt_callouts") {
            for (i, g) in list(gv)?.iter().enumerate() {
                let grec = record(g)?;
                let sym = opt_str(grec, "characteristic", "flatness")?;
                let tol = number(grec, "tolerance_mm", 0.05)?;
                let datum = opt_str(grec, "datum", "A")?;
                gdt_count += 1;
                let y = 45.0 + (weld_count + i) as f64 * 14.0;
                svg.push_str(&format!(
                    "  <rect x=\"180\" y=\"{:.1}\" width=\"95\" height=\"10\" fill=\"none\" stroke=\"#0f172a\" stroke-width=\"0.4\"/>\n\
                     <text x=\"184\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"5\">[{sym} | {tol:.3} | {datum}]</text>\n",
                    y - 7.5,
                    y
                ));
            }
        }

        let bom_count = match args.get("bom_rows") {
            Some(bv) => list(bv)?.len(),
            None => 0,
        };
        svg.push_str("</svg>\n");

        let total_weld_mass_g = (total_weld_vol_mm3 * 1e-9) * density * 1000.0;
        let svg_h = store_encoded(self, "weld_gdt_drawing.svg".into(), "svg", svg.into_bytes())?;

        Ok(rec(BTreeMap::from([
            ("drawing_svg".into(), svg_h),
            ("sheet".into(), Value::String(sheet.to_string())),
            ("weld_count".into(), Value::U64(weld_count as u64)),
            ("gdt_callout_count".into(), Value::U64(gdt_count as u64)),
            ("bom_row_count".into(), Value::U64(bom_count as u64)),
            ("total_weld_volume_mm3".into(), Value::F64(total_weld_vol_mm3)),
            ("total_weld_mass_g".into(), Value::F64(total_weld_mass_g)),
        ])))
    }
}
