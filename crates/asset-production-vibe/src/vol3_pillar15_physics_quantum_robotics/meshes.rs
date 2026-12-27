// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Parametric physics, matter, control, robotics, and materials mesh builders +
//! verified `HOLO 0x0306` sealing helper for Pillar 15.

use crate::{Args, Artifact, AssetHost};
use biosphere_authoring_forge::{inspect_holographic_10d_v2, Holographic10dEditLimits};
use qualia_core_db::render::assets::Mesh;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use vibe::Value;

pub(super) fn verify_holo_v2_sealed(bytes_10d: &[u8]) -> Result<bool, String> {
    inspect_holographic_10d_v2(bytes_10d, Holographic10dEditLimits::default())
        .map(|info| info.has_holo_0x0306)
}

impl AssetHost<'_> {
    pub(super) fn p15_mesh_arg_or<F: FnOnce() -> Mesh>(
        &self,
        args: &Args,
        key: &str,
        fallback: F,
    ) -> Result<Mesh, String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Mesh(m) => Ok(m.clone()),
                _ => Err(format!("argument '{key}' must be a mesh handle")),
            }
        } else {
            Ok(fallback())
        }
    }

    pub(super) fn p15_commit_holo_checked(
        &mut self,
        mesh: Mesh,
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
        let (h_q42, _) =
            self.wb_commit_cborld_q42(&format!("{prefix}_q42"), iri, &[("telemetry", meta_report)])?;
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("mesh_triangles".into(), Value::I64(tri_count));
        out.insert("container_10d_handle".into(), h_10d.clone());
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }
}

fn finalize(pos: Vec<[f32; 3]>, tris: Vec<[u32; 3]>) -> Mesh {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &pos {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    if pos.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    Mesh { positions: pos, triangles: tris, min, max }
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1.0e-6 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn push_ellipsoid(pos: &mut Vec<[f32; 3]>, tris: &mut Vec<[u32; 3]>, c: [f32; 3], r: [f32; 3], rings: usize, segs: usize) {
    let base = pos.len() as u32;
    let stride = segs + 1;
    for i in 0..=rings {
        let phi = (i as f32 / rings as f32 - 0.5) * PI;
        let (cp, sp) = (phi.cos(), phi.sin());
        for j in 0..=segs {
            let th = (j as f32 / segs as f32) * TAU;
            pos.push([c[0] + r[0] * cp * th.cos(), c[1] + r[1] * sp, c[2] + r[2] * cp * th.sin()]);
        }
    }
    for i in 0..rings {
        for j in 0..segs {
            let a = base + (i * stride + j) as u32;
            let b = a + 1;
            let cc = a + stride as u32;
            tris.push([a, b, cc + 1]);
            tris.push([a, cc + 1, cc]);
        }
    }
}

fn push_tube(pos: &mut Vec<[f32; 3]>, tris: &mut Vec<[u32; 3]>, path: &[[f32; 3]], radii: &[f32], sides: usize) {
    if path.len() < 2 || path.len() != radii.len() { return; }
    let base = pos.len() as u32;
    for i in 0..path.len() {
        let (p0, p1) = if i == 0 { (path[0], path[1]) } else if i + 1 == path.len() { (path[i - 1], path[i]) } else { (path[i - 1], path[i + 1]) };
        let f = norm3([p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]]);
        let ref_u = if f[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let u = norm3(cross3(ref_u, f));
        let v = norm3(cross3(f, u));
        let rad = radii[i].max(0.002);
        for s in 0..sides {
            let th = s as f32 / sides as f32 * TAU;
            pos.push([
                path[i][0] + rad * (u[0] * th.cos() + v[0] * th.sin()),
                path[i][1] + rad * (u[1] * th.cos() + v[1] * th.sin()),
                path[i][2] + rad * (u[2] * th.cos() + v[2] * th.sin()),
            ]);
        }
    }
    for i in 0..(path.len() - 1) {
        let r0 = base + (i * sides) as u32;
        let r1 = r0 + sides as u32;
        for s in 0..sides {
            let sn = (s + 1) % sides;
            tris.push([r0 + s as u32, r0 + sn as u32, r1 + sn as u32]);
            tris.push([r0 + s as u32, r1 + sn as u32, r1 + s as u32]);
        }
    }
}

fn push_box(pos: &mut Vec<[f32; 3]>, tris: &mut Vec<[u32; 3]>, c: [f32; 3], h: [f32; 3]) {
    let b = pos.len() as u32;
    for sz in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sx in [-1.0, 1.0] {
                pos.push([c[0] + sx * h[0], c[1] + sy * h[1], c[2] + sz * h[2]]);
            }
        }
    }
    let idx: [[u32; 3]; 12] = [
        [0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6],
        [0, 1, 5], [0, 5, 4], [2, 6, 7], [2, 7, 3],
        [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5],
    ];
    for t in idx { tris.push([b + t[0], b + t[1], b + t[2]]); }
}

pub(super) fn build_granular_packing_mesh(radius_m: f64, repose_deg: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let gr = (radius_m as f32 * 25.0).clamp(0.06, 0.25);
    let slope = (repose_deg as f32).to_radians().tan().clamp(0.2, 1.5);
    for layer in 0..3 {
        let n = 4 - layer;
        for iz in 0..n {
            for ix in 0..n {
                let fx = (ix as f32 - 0.5 * (n - 1) as f32) * gr * 1.9;
                let fz = (iz as f32 - 0.5 * (n - 1) as f32) * gr * 1.9;
                let fy = layer as f32 * gr * 1.5 * slope.min(1.1);
                push_ellipsoid(&mut pos, &mut tris, [fx, fy, fz], [gr; 3], 5, 8);
            }
        }
    }
    finalize(pos, tris)
}

pub(super) fn build_microfluidic_channel_mesh(width_um: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r = (width_um as f32 * 0.0006).clamp(0.02, 0.14);
    let mut path = Vec::new();
    for i in 0..=24 {
        let t = i as f32 / 24.0;
        path.push([t * 1.2 - 0.6, 0.0, 0.28 * (t * TAU * 2.5).sin()]);
    }
    let radii = vec![r; path.len()];
    push_tube(&mut pos, &mut tris, &path, &radii, 8);
    finalize(pos, tris)
}

pub(super) fn build_poromech_core_mesh(stress_mpa: f64, pore_p_mpa: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let bulge = (1.0 + 0.004 * (stress_mpa - pore_p_mpa) as f32).clamp(0.85, 1.3);
    let path: Vec<[f32; 3]> = (0..=8).map(|i| [0.0, (i as f32 / 8.0 - 0.5) * 0.8, 0.0]).collect();
    let radii: Vec<f32> = (0..=8).map(|i| 0.22 * (1.0 + (bulge - 1.0) * (i as f32 / 8.0 * PI).sin())).collect();
    push_tube(&mut pos, &mut tris, &path, &radii, 16);
    finalize(pos, tris)
}

pub(super) fn build_bond_graph_rig_mesh(r_diss: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_box(&mut pos, &mut tris, [-0.35, 0.0, 0.0], [0.16, 0.16, 0.16]);
    push_box(&mut pos, &mut tris, [0.35, 0.0, 0.0], [0.14, 0.18 + (r_diss as f32 * 0.02).min(0.15), 0.14]);
    let coil: Vec<[f32; 3]> = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.0;
            [-0.2 + 0.4 * t, 0.06 * (t * TAU * 4.0).sin(), 0.06 * (t * TAU * 4.0).cos()]
        })
        .collect();
    push_tube(&mut pos, &mut tris, &coil, &vec![0.015; coil.len()], 6);
    finalize(pos, tris)
}

pub(super) fn build_calphad_surface_mesh(temp_k: f64, omega: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let (nx, nz) = (12usize, 8usize);
    let r = 8.314_46_f32;
    for iz in 0..=nz {
        let t = (temp_k as f32 * (0.6 + 0.8 * iz as f32 / nz as f32)).max(100.0);
        for ix in 0..=nx {
            let x = (0.04 + 0.92 * ix as f32 / nx as f32).clamp(0.01, 0.99);
            let g = (r * t * (x * x.ln() + (1.0 - x) * (1.0 - x).ln()) + omega as f32 * x * (1.0 - x)) * 1.0e-4;
            pos.push([x - 0.5, g.clamp(-0.6, 0.6), (iz as f32 / nz as f32) - 0.5]);
        }
    }
    let stride = nx + 1;
    for iz in 0..nz {
        for ix in 0..nx {
            let a = (iz * stride + ix) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            tris.push([a, c, c + 1]);
            tris.push([a, c + 1, b]);
        }
    }
    finalize(pos, tris)
}

pub(super) fn build_polycrystal_cluster_mesh(grain_um: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let s = (grain_um as f32 / 25.0).clamp(0.08, 0.35);
    for k in 0..7 {
        let az = k as f32 * 2.399_963_2;
        let rad = if k == 0 { 0.0 } else { s * 1.45 };
        push_ellipsoid(&mut pos, &mut tris, [rad * az.cos(), 0.08 * (k % 3) as f32, rad * az.sin()], [s * 0.9, s * 0.85, s * 0.95], 4, 6);
    }
    finalize(pos, tris)
}

pub(super) fn build_battery_stack_mesh(cap_ah: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let cells = ((cap_ah / 1.5).round() as usize).clamp(3, 8);
    for i in 0..cells {
        let y = (i as f32 - 0.5 * (cells - 1) as f32) * 0.08;
        push_box(&mut pos, &mut tris, [0.0, y, 0.0], [0.35, 0.025, 0.22]);
    }
    finalize(pos, tris)
}

pub(super) fn build_heat_pipe_mesh(chf_margin: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r = (0.06 + 0.01 * chf_margin as f32).clamp(0.05, 0.16);
    push_tube(&mut pos, &mut tris, &[[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]], &[r, r], 12);
    for k in 0..5 {
        let x = -0.32 + 0.16 * k as f32;
        push_tube(&mut pos, &mut tris, &[[x - 0.01, 0.0, 0.0], [x + 0.01, 0.0, 0.0]], &[r * 1.9, r * 1.9], 12);
    }
    finalize(pos, tris)
}

pub(super) fn build_membrane_module_mesh(thick_um: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r_out = (0.22 + 0.005 * thick_um as f32).clamp(0.2, 0.45);
    push_tube(&mut pos, &mut tris, &[[-0.4, 0.0, 0.0], [0.4, 0.0, 0.0]], &[r_out, r_out], 16);
    push_tube(&mut pos, &mut tris, &[[-0.46, 0.0, 0.0], [0.46, 0.0, 0.0]], &[r_out * 0.3, r_out * 0.3], 10);
    finalize(pos, tris)
}

pub(super) fn build_stl_reach_tube_mesh(smin: f64, smax: f64, lo: f64, hi: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let h_in = ((smax - smin) as f32 * 0.1).clamp(0.06, 0.6);
    let h_safe = ((hi - lo) as f32 * 0.1).clamp(0.12, 0.9);
    push_box(&mut pos, &mut tris, [0.0, 0.0, 0.0], [0.45, h_in, 0.22]);
    push_tube(&mut pos, &mut tris, &[[-0.45, 0.0, 0.0], [0.45, 0.0, 0.0]], &[h_safe * 0.5, h_safe * 0.5], 10);
    finalize(pos, tris)
}

pub(super) fn build_actuator_frame_mesh(total: i64, failed: i64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let n = total.clamp(2, 16) as usize;
    let healthy = (total - failed).max(0) as usize;
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.0, 0.0], [0.14, 0.06, 0.14], 6, 10);
    for i in 0..n {
        let th = i as f32 / n as f32 * TAU;
        let tip = [0.42 * th.cos(), 0.0, 0.42 * th.sin()];
        push_tube(&mut pos, &mut tris, &[[0.0, 0.0, 0.0], tip], &[0.025, 0.02], 6);
        let r = if i < healthy { 0.09 } else { 0.03 };
        push_tube(&mut pos, &mut tris, &[[tip[0], 0.02, tip[2]], [tip[0], 0.05, tip[2]]], &[r, r], 10);
    }
    finalize(pos, tris)
}

pub(super) fn build_tsn_topology_mesh(cycle_us: f64, wcet_us: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let util = (wcet_us / cycle_us.max(1.0)).clamp(0.1, 1.0) as f32;
    let nodes = 6usize;
    let path: Vec<[f32; 3]> = (0..=nodes).map(|i| { let th = i as f32 / nodes as f32 * TAU; [0.35 * th.cos(), 0.0, 0.35 * th.sin()] }).collect();
    push_tube(&mut pos, &mut tris, &path, &vec![0.02 * (0.6 + util); path.len()], 6);
    for i in 0..nodes {
        let th = i as f32 / nodes as f32 * TAU;
        push_box(&mut pos, &mut tris, [0.35 * th.cos(), 0.0, 0.35 * th.sin()], [0.06, 0.06, 0.06]);
    }
    finalize(pos, tris)
}

pub(super) fn build_legged_stance_mesh(h_com: f64, feet: i64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let h = (h_com as f32).clamp(0.25, 1.8);
    let n = feet.clamp(1, 8) as usize;
    push_box(&mut pos, &mut tris, [0.0, h, 0.0], [0.22, 0.12, 0.32]);
    for i in 0..n {
        let th = i as f32 / n as f32 * TAU + 0.4;
        push_tube(&mut pos, &mut tris, &[[0.16 * th.cos(), h - 0.06, 0.20 * th.sin()], [0.24 * th.cos(), 0.0, 0.28 * th.sin()]], &[0.04, 0.028], 8);
    }
    finalize(pos, tris)
}

pub(super) fn build_grasp_cone_mesh(contacts: i64, friction_mu: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.0, 0.0], [0.16; 3], 8, 12);
    let n = contacts.clamp(2, 10) as usize;
    let cone_r = (0.04 * friction_mu as f32).clamp(0.02, 0.12);
    for i in 0..n {
        let th = i as f32 / n as f32 * TAU;
        let p0 = [0.17 * th.cos(), 0.0, 0.17 * th.sin()];
        let p1 = [0.34 * th.cos(), 0.08, 0.34 * th.sin()];
        push_tube(&mut pos, &mut tris, &[p0, p1], &[0.02, cone_r], 6);
    }
    finalize(pos, tris)
}

pub(super) fn build_cosserat_rod_mesh(len_m: f64, bend_deg: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let l = (len_m as f32).clamp(0.1, 2.0);
    let th_tot = (bend_deg as f32).to_radians().max(0.01);
    let segs = 16usize;
    let r_arc = l / th_tot;
    let path: Vec<[f32; 3]> = (0..=segs)
        .map(|i| {
            let th = (i as f32 / segs as f32) * th_tot;
            [r_arc * (1.0 - th.cos()), r_arc * th.sin(), 0.0]
        })
        .collect();
    let radii: Vec<f32> = (0..=segs).map(|i| 0.028 * (1.0 - 0.35 * (i as f32 / segs as f32))).collect();
    push_tube(&mut pos, &mut tris, &path, &radii, 10);
    finalize(pos, tris)
}

pub(super) fn build_crystal_slip_mesh(phi_deg: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let tilt = (phi_deg as f32).to_radians().sin() * 0.25;
    push_box(&mut pos, &mut tris, [0.0, 0.0, 0.0], [0.28, 0.28, 0.28]);
    push_box(&mut pos, &mut tris, [tilt, 0.0, 0.0], [0.36, 0.018, 0.36]);
    finalize(pos, tris)
}

pub(super) fn build_ct_fracture_mesh(crack_len_mm: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let crack = (crack_len_mm as f32 * 0.015).clamp(0.06, 0.32);
    push_box(&mut pos, &mut tris, [0.0, 0.14, 0.0], [0.32, 0.10, 0.08]);
    push_box(&mut pos, &mut tris, [0.0, -0.14, 0.0], [0.32, 0.10, 0.08]);
    push_box(&mut pos, &mut tris, [0.20 + crack * 0.2, 0.0, 0.0], [(0.16 - crack * 0.2).max(0.04), 0.04, 0.08]);
    finalize(pos, tris)
}

pub(super) fn build_ehl_bearing_mesh(film_um: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let gap = (0.04 + film_um as f32 * 0.005).clamp(0.03, 0.12);
    push_tube(&mut pos, &mut tris, &[[0.0, -0.06, 0.0], [0.0, 0.06, 0.0]], &[0.22, 0.22], 16);
    push_tube(&mut pos, &mut tris, &[[0.0, -0.06, 0.0], [0.0, 0.06, 0.0]], &[0.22 + gap + 0.08, 0.22 + gap + 0.08], 16);
    finalize(pos, tris)
}
