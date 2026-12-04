//! Authored rod data advanced through native Etalon Cosserat dynamics
//! with optional unconditionally stable XPBD-regularized + Eulerian-coupled mode.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::sync::Arc;

use crate::artifact::{CurveGroomBundle, CurveStrand};
use crate::*;
use qualia_core_db::etalon_render::skeletal::{
    CosseratElement, CosseratEnvironment, CosseratNode, MAX_COSSERAT_NODES, compute_darboux_vector,
    step_cosserat_rod_zero_heap,
};
use serde_json::json;

impl AssetHost<'_> {
    pub(crate) fn solve_cosserat_strand(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "strands",
                "dt_s",
                "steps",
                "environment",
                "integration_mode",
                "xpbd_compliance",
            ],
        )?;
        let integration_mode = match args.get("integration_mode") {
            Some(v) => text(v)?,
            None => "cosserat",
        };
        if !matches!(integration_mode, "cosserat" | "cosserat_xpbd") {
            return Err(format!("Unknown Cosserat integration_mode: {integration_mode}"));
        }
        let xpbd_compliance = bounded(args, "xpbd_compliance", 1e-6, 0.0, 1.0)?;

        let strands = list(required(args, "strands")?)?;
        let max_dt = if integration_mode == "cosserat_xpbd" {
            0.05
        } else {
            0.02
        };
        let dt = bounded(args, "dt_s", 0.0, 1e-7, max_dt)?;
        let steps = count(args, "steps", 1, 1024)?;
        if !(1..=32).contains(&strands.len()) {
            return Err("Cosserat evaluation requires 1 to 32 strands".into());
        }
        let env = environment(record(required(args, "environment")?)?)?;
        let mut out = Vec::with_capacity(strands.len());
        let mut result = Vec::with_capacity(strands.len());
        for (slot, value) in strands.iter().enumerate() {
            let row = record(value)?;
            fields(row, &["nodes", "segments"])?;
            let nodes = list(required(row, "nodes")?)?;
            let segments = list(required(row, "segments")?)?;
            if !(2..=MAX_COSSERAT_NODES).contains(&nodes.len()) || segments.len() + 1 != nodes.len()
            {
                return Err(
                    "Cosserat strand requires one segment between each pair of authored nodes"
                        .into(),
                );
            }
            self.charge(nodes.len() * steps * 32 * 380, nodes.len() * 1600)?;
            let mut nodes = nodes.iter().map(node).collect::<Result<Vec<_>, _>>()?;
            let mut segments = segments
                .iter()
                .map(segment)
                .collect::<Result<Vec<_>, _>>()?;

            if integration_mode == "cosserat" {
                let min_mass = nodes
                    .iter()
                    .map(|node| node.mass)
                    .fold(f64::INFINITY, f64::min);
                for segment in &segments {
                    let shear = segment.k_shear_stretch.into_iter().fold(0.0_f64, f64::max);
                    let bend = segment.k_bend_twist.into_iter().fold(0.0_f64, f64::max);
                    let linear_frequency = (2.0 * shear / (min_mass * segment.rest_len)).sqrt();
                    let angular_frequency = (2.0 * bend / (1e-4 * segment.rest_len)).sqrt();
                    if dt / 32.0 * linear_frequency.max(angular_frequency) > 0.5 {
                        return Err(format!(
                            "Cosserat strand {slot} stiffness requires a shorter timestep"
                        ));
                    }
                }
                for _ in 0..steps {
                    self.charge(0, 0)?;
                    step_cosserat_rod_zero_heap(&mut nodes, &mut segments, env, dt)
                        .map_err(|err| format!("Native Cosserat update: {err:?}"))?;
                }
            } else {
                // Unconditionally stable XPBD stretch + 2-hop bend-twist + Cosserat rotor projection
                let mut prev_pos: Vec<[f64; 3]> = nodes.iter().map(|n| n.pos).collect();
                let mut rest_2hop = Vec::with_capacity(nodes.len().saturating_sub(2));
                for k in 0..nodes.len().saturating_sub(2) {
                    let dx = nodes[k + 2].pos[0] - nodes[k].pos[0];
                    let dy = nodes[k + 2].pos[1] - nodes[k].pos[1];
                    let dz = nodes[k + 2].pos[2] - nodes[k].pos[2];
                    rest_2hop.push((dx * dx + dy * dy + dz * dz).sqrt().max(1e-6));
                }
                for _ in 0..steps {
                    self.charge(0, 0)?;
                    step_cosserat_xpbd_regularized(
                        &mut nodes,
                        &mut prev_pos,
                        &mut segments,
                        &rest_2hop,
                        env,
                        dt,
                        xpbd_compliance,
                    );
                }
            }

            if nodes
                .iter()
                .flat_map(|node| node.pos.into_iter().chain(node.vel))
                .chain(
                    segments
                        .iter()
                        .flat_map(|segment| segment.q.into_iter().chain(segment.omega)),
                )
                .any(|v| !v.is_finite() || v.abs() > 1e8)
            {
                return Err(
                    "Cosserat integration diverged outside the admitted state range".into(),
                );
            }
            let frames = segments
                .iter()
                .enumerate()
                .map(|(index, element)| {
                    let darboux = segments.get(index + 1).map(|next| {
                        compute_darboux_vector(
                            element.q,
                            next.q,
                            (element.rest_len + next.rest_len) * 0.5,
                        )
                    });
                    json!({
                        "segment": index,
                        "rotor_wxyz": element.q,
                        "angular_velocity_rad_s": element.omega,
                        "darboux_per_m": darboux,
                    })
                })
                .collect::<Vec<_>>();
            let positions = nodes
                .iter()
                .map(|node| node.pos.map(|v| v as f32))
                .collect();
            out.push(CurveStrand {
                root_uv: None,
                positions,
            });
            result.push(json!({ "strand": slot, "frames": frames }));
        }
        let tracks = self.admit_artifact(TypedArtifact::CurveGroomBundle(Arc::new(
            CurveGroomBundle { strands: out },
        )))?;
        let stats = serde_json::to_vec(&json!({
            "schema": "qualia-cosserat-strands/1", "final_time_s": dt * steps as f64, "strands": result
        })).map_err(|error| error.to_string())?;
        let frames = self.encode("json", stats)?;
        Ok(Value::Record(Args::from([
            ("strands".into(), tracks),
            ("frames".into(), frames),
        ])))
    }
}

fn step_cosserat_xpbd_regularized(
    nodes: &mut [CosseratNode],
    prev_pos: &mut [[f64; 3]],
    segments: &mut [CosseratElement],
    rest_2hop: &[f64],
    env: CosseratEnvironment,
    dt: f64,
    compliance: f64,
) {
    let n = nodes.len();
    let inv_dt = 1.0 / dt;
    let alpha_s = compliance * inv_dt * inv_dt;
    let alpha_b = (compliance * 16.0 + 1e-4) * inv_dt * inv_dt;

    // 1. Predict centerline positions under gravity and viscous damping
    for i in 0..n {
        prev_pos[i] = nodes[i].pos;
        if nodes[i].pinned {
            nodes[i].vel = [0.0; 3];
            continue;
        }
        let v_rel = [
            nodes[i].vel[0] - env.fluid_velocity[0],
            nodes[i].vel[1] - env.fluid_velocity[1],
            nodes[i].vel[2] - env.fluid_velocity[2],
        ];
        let v_rel_mag = (v_rel[0] * v_rel[0] + v_rel[1] * v_rel[1] + v_rel[2] * v_rel[2]).sqrt();
        let area_est = nodes[i].radius_m * 0.08;
        let drag_accel =
            0.5 * env.fluid_density_kg_m3 * area_est * v_rel_mag / nodes[i].mass.max(1e-6);
        let damp = env.linear_damping.clamp(0.0, 1.0);
        for a in 0..3 {
            let acc = env.gravity[a] - drag_accel * v_rel[a];
            nodes[i].vel[a] = (nodes[i].vel[a] + acc * dt) * damp;
            nodes[i].pos[a] += nodes[i].vel[a] * dt;
        }
    }

    // 2. Unconditionally stable XPBD stretch & 2-hop bending passes
    let mut lam_s = [0.0f64; MAX_COSSERAT_NODES];
    let mut lam_b = [0.0f64; MAX_COSSERAT_NODES];
    for _ in 0..6 {
        for s in 0..(n - 1) {
            let wa = if nodes[s].pinned { 0.0 } else { 1.0 / nodes[s].mass.max(1e-6) };
            let wb = if nodes[s + 1].pinned { 0.0 } else { 1.0 / nodes[s + 1].mass.max(1e-6) };
            let wsum = wa + wb;
            if wsum <= 0.0 {
                continue;
            }
            let d = [
                nodes[s + 1].pos[0] - nodes[s].pos[0],
                nodes[s + 1].pos[1] - nodes[s].pos[1],
                nodes[s + 1].pos[2] - nodes[s].pos[2],
            ];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if l < 1e-12 {
                continue;
            }
            let c = l - segments[s].rest_len;
            let dl = (-c - alpha_s * lam_s[s]) / (wsum + alpha_s);
            lam_s[s] += dl;
            for a in 0..3 {
                let u = d[a] / l;
                nodes[s].pos[a] -= u * wa * dl;
                nodes[s + 1].pos[a] += u * wb * dl;
            }
        }

        for k in 0..rest_2hop.len() {
            let wa = if nodes[k].pinned { 0.0 } else { 1.0 / nodes[k].mass.max(1e-6) };
            let wb = if nodes[k + 2].pinned { 0.0 } else { 1.0 / nodes[k + 2].mass.max(1e-6) };
            let wsum = wa + wb;
            if wsum <= 0.0 {
                continue;
            }
            let d = [
                nodes[k + 2].pos[0] - nodes[k].pos[0],
                nodes[k + 2].pos[1] - nodes[k].pos[1],
                nodes[k + 2].pos[2] - nodes[k].pos[2],
            ];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if l < 1e-12 {
                continue;
            }
            let c = l - rest_2hop[k];
            let dl = (-c - alpha_b * lam_b[k]) / (wsum + alpha_b);
            lam_b[k] += dl;
            for a in 0..3 {
                let u = d[a] / l;
                nodes[k].pos[a] -= u * wa * dl;
                nodes[k + 2].pos[a] += u * wb * dl;
            }
        }
    }

    // 3. Reconstruct linear velocities and parallel-transport segment material rotors q -> d3 = tangent
    for i in 0..n {
        if !nodes[i].pinned {
            for a in 0..3 {
                nodes[i].vel[a] = (nodes[i].pos[a] - prev_pos[i][a]) * inv_dt;
            }
        }
    }

    for s in 0..segments.len() {
        let tangent_raw = [
            nodes[s + 1].pos[0] - nodes[s].pos[0],
            nodes[s + 1].pos[1] - nodes[s].pos[1],
            nodes[s + 1].pos[2] - nodes[s].pos[2],
        ];
        let t_len = (tangent_raw[0] * tangent_raw[0]
            + tangent_raw[1] * tangent_raw[1]
            + tangent_raw[2] * tangent_raw[2])
            .sqrt();
        if t_len > 1e-12 {
            let t_new = [
                tangent_raw[0] / t_len,
                tangent_raw[1] / t_len,
                tangent_raw[2] / t_len,
            ];
            let q = segments[s].q;
            let d3 = [
                2.0 * (q[1] * q[3] + q[0] * q[2]),
                2.0 * (q[2] * q[3] - q[0] * q[1]),
                1.0 - 2.0 * (q[1] * q[1] + q[2] * q[2]),
            ];
            // Minimal swing quaternion aligning d3 -> t_new
            let dot_d = (d3[0] * t_new[0] + d3[1] * t_new[1] + d3[2] * t_new[2]).clamp(-1.0, 1.0);
            let axis = [
                d3[1] * t_new[2] - d3[2] * t_new[1],
                d3[2] * t_new[0] - d3[0] * t_new[2],
                d3[0] * t_new[1] - d3[1] * t_new[0],
            ];
            let q_rot = if dot_d > -0.9999 {
                let s_w = 1.0 + dot_d;
                let nq = (s_w * s_w + axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
                [s_w / nq, axis[0] / nq, axis[1] / nq, axis[2] / nq]
            } else {
                [0.0, 1.0, 0.0, 0.0]
            };
            let q_next = [
                q_rot[0] * q[0] - q_rot[1] * q[1] - q_rot[2] * q[2] - q_rot[3] * q[3],
                q_rot[0] * q[1] + q_rot[1] * q[0] + q_rot[2] * q[3] - q_rot[3] * q[2],
                q_rot[0] * q[2] - q_rot[1] * q[3] + q_rot[2] * q[0] + q_rot[3] * q[1],
                q_rot[0] * q[3] + q_rot[1] * q[2] - q_rot[2] * q[1] + q_rot[3] * q[0],
            ];
            let qn = (q_next[0] * q_next[0]
                + q_next[1] * q_next[1]
                + q_next[2] * q_next[2]
                + q_next[3] * q_next[3])
                .sqrt();
            let q_unit = if qn > 1e-12 {
                [q_next[0] / qn, q_next[1] / qn, q_next[2] / qn, q_next[3] / qn]
            } else {
                [1.0, 0.0, 0.0, 0.0]
            };
            // Estimate angular velocity delta from previous q -> q_unit
            let dq = [
                -q[0] * q_unit[1] + q_unit[0] * q[1] - q[2] * q_unit[3] + q[3] * q_unit[2],
                -q[0] * q_unit[2] + q_unit[0] * q[2] + q[1] * q_unit[3] - q[3] * q_unit[1],
                -q[0] * q_unit[3] + q_unit[0] * q[3] - q[1] * q_unit[2] + q[2] * q_unit[1],
            ];
            let ang_damp = env.angular_damping.clamp(0.0, 1.0);
            segments[s].omega = [
                -2.0 * dq[0] * inv_dt * ang_damp,
                -2.0 * dq[1] * inv_dt * ang_damp,
                -2.0 * dq[2] * inv_dt * ang_damp,
            ];
            segments[s].q = q_unit;
        }
    }
}

fn node(value: &Value) -> Result<CosseratNode, String> {
    let row = record(value)?;
    fields(
        row,
        &[
            "position_m",
            "velocity_m_s",
            "mass_kg",
            "radius_m",
            "pinned",
        ],
    )?;
    Ok(CosseratNode {
        pos: array(row, "position_m", None, -1e6, 1e6)?,
        vel: array(row, "velocity_m_s", Some([0.0; 3]), -1000.0, 1000.0)?,
        mass: bounded(row, "mass_kg", 0.0, 1e-7, 1e7)?,
        radius_m: bounded(row, "radius_m", 0.0, 1e-6, 1e3)?,
        pinned: boolean(row, "pinned", false)?,
    })
}

fn segment(value: &Value) -> Result<CosseratElement, String> {
    let row = record(value)?;
    fields(
        row,
        &[
            "rotor_wxyz",
            "rest_length_m",
            "rest_darboux_per_m",
            "bend_twist_nm2",
            "shear_stretch_n",
            "cavity_pressure_pa",
            "drag_normal",
            "drag_tangent",
        ],
    )?;
    let rotor: [f64; 4] = array(row, "rotor_wxyz", None, -1.0, 1.0)?;
    if (rotor.into_iter().map(|v| v * v).sum::<f64>() - 1.0).abs() > 1e-8 {
        return Err("Cosserat segment requires a unit material-frame rotor".into());
    }
    Ok(CosseratElement {
        q: rotor,
        rest_len: bounded(row, "rest_length_m", 0.0, 1e-5, 1e4)?,
        rest_darboux: array(row, "rest_darboux_per_m", Some([0.0; 3]), -1e5, 1e5)?,
        k_bend_twist: array(row, "bend_twist_nm2", None, 0.0, 1e8)?,
        k_shear_stretch: array(row, "shear_stretch_n", None, 0.0, 1e8)?,
        cavity_pressure_pa: bounded(row, "cavity_pressure_pa", 0.0, 0.0, 2e7)?,
        drag_normal: bounded(row, "drag_normal", 1.2, 0.0, 10.0)?,
        drag_tangent: bounded(row, "drag_tangent", 0.15, 0.0, 10.0)?,
        ..Default::default()
    })
}

fn environment(row: &Args) -> Result<CosseratEnvironment, String> {
    fields(
        row,
        &[
            "gravity_m_s2",
            "fluid_velocity_m_s",
            "fluid_density_kg_m3",
            "linear_damping",
            "angular_damping",
        ],
    )?;
    Ok(CosseratEnvironment {
        gravity: array(
            row,
            "gravity_m_s2",
            Some([0.0, -9.80665, 0.0]),
            -1000.0,
            1000.0,
        )?,
        fluid_velocity: array(row, "fluid_velocity_m_s", Some([0.0; 3]), -1000.0, 1000.0)?,
        fluid_density_kg_m3: bounded(row, "fluid_density_kg_m3", 1.225, 0.0, 1e4)?,
        linear_damping: bounded(row, "linear_damping", 0.992, 0.0, 1.0)?,
        angular_damping: bounded(row, "angular_damping", 0.985, 0.0, 1.0)?,
        ..Default::default()
    })
}

fn bounded(args: &Args, name: &str, default: f64, low: f64, high: f64) -> Result<f64, String> {
    let value = number(args, name, default)?;
    (low..=high)
        .contains(&value)
        .then_some(value)
        .ok_or_else(|| format!("{name} exceeds its admitted range"))
}

fn array<const N: usize>(
    args: &Args,
    name: &str,
    default: Option<[f64; N]>,
    low: f64,
    high: f64,
) -> Result<[f64; N], String> {
    let value = args
        .get(name)
        .map(vector::<N>)
        .transpose()?
        .or(default)
        .ok_or_else(|| format!("Missing {name}"))?;
    value
        .iter()
        .all(|v| (low..=high).contains(v))
        .then_some(value)
        .ok_or_else(|| format!("{name} exceeds its admitted range"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn cosserat_xpbd_mode_remains_stable_at_high_stiffness_without_cfl_blowup() {
        let cancel = AtomicBool::new(false);
        let limits = ToolLimits::default();
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        let make_node = |z: f64, pinned: bool| {
            Value::Record(Args::from([
                ("position_m".into(), Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(z)])),
                ("mass_kg".into(), Value::F64(1e-3)),
                ("radius_m".into(), Value::F64(0.002)),
                ("pinned".into(), Value::Bool(pinned)),
            ]))
        };
        let make_seg = || {
            Value::Record(Args::from([
                ("rotor_wxyz".into(), Value::List(vec![Value::F64(1.0), Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)])),
                ("rest_length_m".into(), Value::F64(0.05)),
                ("bend_twist_nm2".into(), Value::List(vec![Value::F64(1000.0), Value::F64(1000.0), Value::F64(500.0)])),
                ("shear_stretch_n".into(), Value::List(vec![Value::F64(1e6), Value::F64(1e6), Value::F64(1e6)])),
            ]))
        };

        let strand = Value::Record(Args::from([
            (
                "nodes".into(),
                Value::List(vec![make_node(0.0, true), make_node(0.05, false), make_node(0.10, false)]),
            ),
            ("segments".into(), Value::List(vec![make_seg(), make_seg()])),
        ]));
        let env = Value::Record(Args::new());
        let args = Args::from([
            ("strands".into(), Value::List(vec![strand])),
            ("dt_s".into(), Value::F64(1.0 / 60.0)),
            ("steps".into(), Value::I64(16)),
            ("environment".into(), env),
            ("integration_mode".into(), Value::String("cosserat_xpbd".into())),
        ]);

        let out = host
            .solve_cosserat_strand(&args)
            .expect("cosserat_xpbd should stabilize stiff thin fiber at 60Hz");
        let rec = record(&out).unwrap();
        let bundle = match host.workspace.typed(rec.get("strands").unwrap()).unwrap() {
            TypedArtifact::CurveGroomBundle(b) => b,
            _ => panic!("expected CurveGroomBundle"),
        };
        assert_eq!(bundle.strands.len(), 1);
        assert_eq!(bundle.strands[0].positions.len(), 3);
        for p in &bundle.strands[0].positions {
            assert!(p.iter().all(|c| c.is_finite() && c.abs() < 1.0));
        }
    }
}
