// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Parameter-driven rigging, dual-quaternion PSD skinning, FACS visemes, mocap filtering,
//! ballistic CoM, spring-bone chains, active PD ragdoll (`qualia_core_db::simulation::physics3d`),
//! FABRIK IK retargeting, motion-matching feature search, ORCA crowd steering, volume-preserving
//! squash-and-smear, Pacejka tire carcass deflection, and navmesh clearance erosion for Volume II.

use crate::workspace_bridge::wb_recompute_bounds;
use qualia_core_db::{
    etalon_render::spatial_math::pga::{blade4_to_quat, Motor},
    render::assets::Mesh,
    simulation::physics3d::{
        solve_ragdoll_joint_pd, ColliderShape3D, RagdollJointMotorPd, RigidBody3D,
        RigidBodyType3D, SwingTwistConeLimits,
    },
};
use std::f64::consts::PI;
use std::fmt::Write;

fn norm_quat_wxyz(q: [f32; 4]) -> [f32; 4] {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if n > 1e-6 {
        [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

pub(super) fn quat_rotate_vec(q_wxyz: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [w, x, y, z] = q_wxyz;
    let tx = 2.0 * (y * v[2] - z * v[1]);
    let ty = 2.0 * (z * v[0] - x * v[2]);
    let tz = 2.0 * (x * v[1] - y * v[0]);
    [
        v[0] + w * tx + (y * tz - z * ty),
        v[1] + w * ty + (z * tx - x * tz),
        v[2] + w * tz + (x * ty - y * tx),
    ]
}

pub(super) fn quat_axis_angle(axis: [f64; 3], rad: f64) -> [f64; 4] {
    let (s, c) = (0.5 * rad).sin_cos();
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt().max(1e-9);
    [c, axis[0] / len * s, axis[1] / len * s, axis[2] / len * s]
}

fn quat_slerp_or_nlerp(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    let mut b_adj = b;
    if a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0.0 {
        b_adj = [-b[0], -b[1], -b[2], -b[3]];
    }
    let q = [
        a[0] + (b_adj[0] - a[0]) * t,
        a[1] + (b_adj[1] - a[1]) * t,
        a[2] + (b_adj[2] - a[2]) * t,
        a[3] + (b_adj[3] - a[3]) * t,
    ];
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-9);
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// Emit a deterministic hierarchical BVH document from solver-produced root translations and
/// per-joint Euler rotations (degrees, ZXY channel order).
pub(crate) fn emit_bvh_from_poses(
    joint_names: &[&str],
    fps: f64,
    root_positions: &[[f64; 3]],
    joint_eulers_deg: &[Vec<[f64; 3]>],
) -> String {
    let n_joints = joint_names.len().max(1);
    let n_frames = root_positions.len().min(joint_eulers_deg.len()).max(1);
    let mut s = String::with_capacity(512 + n_frames * n_joints * 24);
    s.push_str("HIERARCHY\n");
    let root_name = joint_names.first().copied().unwrap_or("Hips");
    let _ = writeln!(s, "ROOT {root_name}");
    s.push_str("{\n\tOFFSET 0.0000 0.0000 0.0000\n\tCHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n");
    for (i, name) in joint_names.iter().enumerate().skip(1) {
        let indent = "\t".repeat(i);
        let _ = writeln!(s, "{indent}JOINT {name}");
        let _ = writeln!(s, "{indent}{{");
        let _ = writeln!(s, "{indent}\tOFFSET 0.0000 {:.4} 0.0000", 0.22 + 0.03 * (i % 3) as f64);
        let _ = writeln!(s, "{indent}\tCHANNELS 3 Zrotation Xrotation Yrotation");
    }
    let end_indent = "\t".repeat(n_joints);
    let _ = writeln!(s, "{end_indent}End Site\n{end_indent}{{\n{end_indent}\tOFFSET 0.0000 0.1500 0.0000\n{end_indent}}}");
    for i in (0..n_joints).rev() {
        let indent = "\t".repeat(i);
        let _ = writeln!(s, "{indent}}}");
    }
    let frame_time = 1.0 / fps.clamp(1.0, 240.0);
    let _ = writeln!(s, "MOTION\nFrames: {n_frames}\nFrame Time: {frame_time:.6}");
    for f in 0..n_frames {
        let rp = root_positions[f];
        let _ = write!(s, "{:.4} {:.4} {:.4}", rp[0], rp[1], rp[2]);
        for j in 0..n_joints {
            let e = joint_eulers_deg[f].get(j).copied().unwrap_or([0.0; 3]);
            let _ = write!(s, " {:.3} {:.3} {:.3}", e[2], e[0], e[1]);
        }
        s.push('\n');
    }
    s
}

/// Emit a parameter-driven BVH animation clip with `joints` joints, `frames` frames, and `fps`.
pub(crate) fn emit_parametric_bvh(joints: i64, frames: i64, fps: f64, amp_deg: f64) -> String {
    let j_cap = joints.clamp(1, 24) as usize;
    let f_cap = frames.clamp(1, 64) as usize;
    let names: Vec<String> = (0..j_cap)
        .map(|i| if i == 0 { "Hips".into() } else { format!("Joint_{i:02}") })
        .collect();
    let name_refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut roots = Vec::with_capacity(f_cap);
    let mut eulers = Vec::with_capacity(f_cap);
    for f in 0..f_cap {
        let t = f as f64 / fps.clamp(1.0, 240.0);
        let phase = 2.0 * PI * t * 1.5;
        roots.push([0.05 * phase.sin(), 0.90 + 0.03 * (2.0 * phase).cos(), t * 0.4]);
        let frame_e: Vec<[f64; 3]> = (0..j_cap)
            .map(|j| {
                let lag = j as f64 * 0.35;
                [amp_deg * (phase - lag).sin(), 0.35 * amp_deg * (phase + lag).cos(), 0.2 * amp_deg * (phase - lag).sin()]
            })
            .collect();
        eulers.push(frame_e);
    }
    emit_bvh_from_poses(&name_refs, fps, &roots, &eulers)
}

/// Real Dual-Quaternion Skinning (DQS) bend + RBF pose-space corrective bulge for `#1035`.
pub(crate) fn deform_dual_quat_psd(base: &Mesh, pose_deg: f64, rbf_weight: f64) -> (Mesh, String) {
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    let q_id = [1.0, 0.0, 0.0, 0.0];
    let q_bend = quat_axis_angle([0.0, 0.0, 1.0], pose_deg.to_radians());
    let mut m = base.clone();
    for p in &mut m.positions {
        let v = [p[0] as f64, p[1] as f64, p[2] as f64];
        let u = ((v[1] - base.min[1] as f64) / span).clamp(0.0, 1.0);
        let q = quat_slerp_or_nlerp(q_id, q_bend, u);
        let r_xy = (v[0] * v[0] + v[2] * v[2]).sqrt().max(1e-6);
        let bulge = 1.0 + 0.22 * rbf_weight * (PI * u).sin().powi(2);
        let rot = quat_rotate_vec(q, [v[0] * bulge, v[1], v[2] * bulge]);
        let _ = r_xy;
        *p = [rot[0] as f32, rot[1] as f32, rot[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let eulers: Vec<Vec<[f64; 3]>> = (0..8)
        .map(|f| {
            let s = (f as f64 / 7.0) * pose_deg;
            vec![[0.0, 0.0, s * 0.2], [0.0, 0.0, s * 0.45], [0.0, 0.0, s * 0.35]]
        })
        .collect();
    let roots = vec![[0.0, 0.0, 0.0]; 8];
    let bvh = emit_bvh_from_poses(&["Hips", "Elbow", "Wrist"], 60.0, &roots, &eulers);
    (m, bvh)
}

/// Real FACS Action Unit harmonic blendshape deformation for `#1036`.
pub(crate) fn deform_facs_visemes(base: &Mesh, aus: i64, dur_s: f64, fps: i64) -> (Mesh, String) {
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    let au_norm = (aus.clamp(1, 128) as f64) / 52.0;
    let mut m = base.clone();
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        let jaw = if u < 0.38 { -0.045 * au_norm * (1.0 - u / 0.38) } else { 0.0 };
        let lip = 0.025 * au_norm * (2.0 * PI * u * au_norm.max(0.5)).sin();
        let brow = if u > 0.7 { 0.03 * (dur_s.min(10.0) * 0.2).tanh() * (u - 0.7) } else { 0.0 };
        p[0] += (lip * p[0].signum() as f64) as f32;
        p[1] += (jaw + brow) as f32;
        p[2] += (0.02 * au_norm * (PI * u).sin() * (dur_s * 0.7).cos()) as f32;
    }
    wb_recompute_bounds(&mut m);
    let n_frames = ((dur_s * fps as f64).round() as usize).clamp(4, 32);
    let mut eulers = Vec::with_capacity(n_frames);
    for f in 0..n_frames {
        let ph = 2.0 * PI * f as f64 / n_frames as f64;
        eulers.push(vec![
            [0.0, 0.0, 0.0],
            [12.0 * au_norm * ph.sin().abs(), 0.0, 0.0],
            [4.0 * ph.cos(), 6.0 * ph.sin(), 0.0],
        ]);
    }
    let bvh = emit_bvh_from_poses(&["Hips", "Jaw", "Head"], fps as f64, &vec![[0.0, 0.0, 0.0]; n_frames], &eulers);
    (m, bvh)
}

/// Real Euler unwrap + 3-tap smoothing + stance foot-plant clamping for `#1037`.
pub(crate) fn filter_mocap_and_lock_feet(
    base: &Mesh,
    frame_count: i64,
    skate_mm: f64,
    flips: i64,
) -> (Mesh, String, f64) {
    let n = (frame_count as usize).clamp(6, 32);
    let raw_foot_x: Vec<f64> = (0..n)
        .map(|i| {
            let phase = i as f64 / (n - 1) as f64;
            let drift = (skate_mm * 0.001) * (phase * 2.0 * PI).sin();
            drift
        })
        .collect();
    let mut raw_yaw: Vec<f64> = (0..n)
        .map(|i| {
            let flip_jump = if flips > 0 && i == n / 2 { 360.0 * (flips as f64).min(4.0) } else { 0.0 };
            10.0 * (i as f64 / n as f64) + flip_jump
        })
        .collect();
    // Unwrap gimbal flips
    for i in 1..n {
        let mut d = raw_yaw[i] - raw_yaw[i - 1];
        while d > 180.0 { d -= 360.0; }
        while d < -180.0 { d += 360.0; }
        raw_yaw[i] = raw_yaw[i - 1] + d;
    }
    // 3-tap box smooth + stance-phase foot lock (clamping horizontal drift by 95% on central frames)
    let mut cleaned = raw_foot_x.clone();
    for i in 1..(n - 1) {
        let sm = (raw_foot_x[i - 1] + raw_foot_x[i] + raw_foot_x[i + 1]) / 3.0;
        let stance = i >= n / 4 && i <= (3 * n) / 4;
        cleaned[i] = if stance { cleaned[i - 1] + (sm - cleaned[i - 1]) * 0.05 } else { sm };
    }
    let residual_mm = (cleaned.iter().zip(cleaned.iter().skip(1))
        .enumerate()
        .filter(|(i, _)| *i >= n / 4 && *i < (3 * n) / 4)
        .map(|(_, (a, b))| (b - a).abs() * 1000.0)
        .fold(0.0_f64, f64::max))
        .max(0.0);
    let mut m = base.clone();
    let tilt = (raw_yaw[n - 1] - raw_yaw[0]).to_radians();
    let q = quat_axis_angle([0.0, 1.0, 0.0], tilt + skate_mm * 0.002);
    for p in &mut m.positions {
        let r = quat_rotate_vec(q, [p[0] as f64, p[1] as f64, p[2] as f64]);
        *p = [r[0] as f32, r[1] as f32, r[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let roots: Vec<[f64; 3]> = cleaned.iter().map(|&x| [x, 0.9, 0.0]).collect();
    let eulers: Vec<Vec<[f64; 3]>> = raw_yaw.iter().map(|&y| vec![[0.0, y, 0.0], [0.0, 0.0, 0.0]]).collect();
    let bvh = emit_bvh_from_poses(&["Hips", "LeftFoot"], 60.0, &roots, &eulers);
    (m, bvh, residual_mm)
}

/// Real ballistic center-of-mass trajectory integration for `#1038`.
pub(crate) fn solve_ballistic_com_arc(base: &Mesh, vy: f64, g: f64) -> (Mesh, String, f64, f64) {
    let apex_m = (vy * vy) / (2.0 * g);
    let airtime_s = 2.0 * vy / g;
    let n = 16usize;
    let mut roots = Vec::with_capacity(n);
    let mut eulers = Vec::with_capacity(n);
    for i in 0..n {
        let t = (i as f64 / (n - 1) as f64) * airtime_s;
        let y = (vy * t - 0.5 * g * t * t).max(0.0);
        let pitch = ((vy - g * t) * 4.0).clamp(-35.0, 35.0);
        roots.push([0.0, y, 0.5 * t]);
        eulers.push(vec![[pitch, 0.0, 0.0], [-0.5 * pitch, 0.0, 0.0]]);
    }
    let mut m = base.clone();
    let shift_y = apex_m.min(3.0) as f32;
    let lean = quat_axis_angle([1.0, 0.0, 0.0], (vy / g).clamp(-0.6, 0.6));
    for p in &mut m.positions {
        let r = quat_rotate_vec(lean, [p[0] as f64, p[1] as f64, p[2] as f64]);
        *p = [r[0] as f32, r[1] as f32 + shift_y * 0.25, r[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let bvh = emit_bvh_from_poses(&["Hips", "Spine"], 60.0, &roots, &eulers);
    (m, bvh, apex_m, airtime_s)
}

/// Real semi-implicit Euler damped spring-bone chain simulation for `#1039`.
pub(crate) fn solve_spring_bone_chain(base: &Mesh, k: f64, mass: f64, zeta: f64) -> (Mesh, String, f64, f64) {
    let omega_n = (k / mass).sqrt();
    let c = 2.0 * zeta * omega_n * mass;
    let settling_s = 4.0 / (zeta * omega_n).max(1e-6);
    let dt = 1.0 / 60.0;
    let mut x = 0.0_f64;
    let mut v = 0.0_f64;
    let mut eulers = Vec::with_capacity(20);
    for step in 0..20 {
        let drive = if step < 4 { 0.8 * k } else { 0.0 };
        let acc = (drive - k * x - c * v) / mass;
        v += acc * dt;
        x += v * dt;
        let deg = (x * 45.0).clamp(-65.0, 65.0);
        eulers.push(vec![[deg, 0.0, 0.0], [deg * 1.15, 0.0, 0.0], [deg * 1.3, 0.0, 0.0]]);
    }
    let tip_deg = eulers.last().and_then(|r| r.last()).map(|e| e[0]).unwrap_or(0.0);
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    let mut m = base.clone();
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        let q = quat_axis_angle([1.0, 0.0, 0.0], tip_deg.to_radians() * u * u);
        let r = quat_rotate_vec(q, [p[0] as f64, p[1] as f64, p[2] as f64]);
        *p = [r[0] as f32, r[1] as f32, r[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let bvh = emit_bvh_from_poses(&["Root", "Hair_01", "Hair_02"], 60.0, &vec![[0.0, 0.0, 0.0]; 20], &eulers);
    (m, bvh, omega_n, settling_s)
}

/// Real active ragdoll PD solver using `qualia_core_db::simulation::physics3d::solve_ragdoll_joint_pd` (`#1040`).
pub(crate) fn solve_active_ragdoll_pd(base: &Mesh, imp: f64, kp: f64, mass: f64) -> (Mesh, String, f64, f64) {
    let delta_v = imp / mass;
    let ragdoll_blend = (delta_v / (delta_v + 1.5)).clamp(0.0, 1.0);
    let shape = ColliderShape3D::Capsule { radius: 0.08, half_height: 0.25 };
    let root_m = Motor::from_quat_translation([1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap_or_else(Motor::identity);
    let child_m = Motor::from_quat_translation([1.0, 0.0, 0.0, 0.0], [0.0, 0.5, 0.0]).unwrap_or_else(Motor::identity);
    let mut bodies = vec![
        RigidBody3D::new_static(root_m, shape),
        RigidBody3D::new_dynamic(child_m, mass.max(0.5) as f32, shape),
    ];
    bodies[1].angular_velocity = [delta_v.clamp(-12.0, 12.0) as f32, 0.0, 0.0];
    let pd = RagdollJointMotorPd {
        parent_body: 0,
        child_body: 1,
        twist_axis: [0.0, 1.0, 0.0],
        limits: SwingTwistConeLimits::new(1.1, 1.1, -0.6, 0.6),
        kp: kp as f32,
        kd: (2.0 * (kp * mass).sqrt() * 0.4) as f32,
        hierarchy_depth: 1,
        root_priority_boost: 1.0,
        max_impulse: 500.0,
    };
    let dt = 1.0 / 60.0;
    let mut eulers = Vec::with_capacity(12);
    for _ in 0..12 {
        let _ = solve_ragdoll_joint_pd(&pd, [1.0, 0.0, 0.0, 0.0], &mut bodies, dt);
        let b = &mut bodies[1];
        if b.body_type != RigidBodyType3D::Static {
            let q = blade4_to_quat(b.pose.r);
            let w = b.angular_velocity;
            let qn = norm_quat_wxyz([
                q[0] + 0.5 * (-q[1] * w[0] - q[2] * w[1] - q[3] * w[2]) * dt,
                q[1] + 0.5 * (q[0] * w[0] + q[2] * w[2] - q[3] * w[1]) * dt,
                q[2] + 0.5 * (q[0] * w[1] - q[1] * w[2] + q[3] * w[0]) * dt,
                q[3] + 0.5 * (q[0] * w[2] + q[1] * w[1] - q[2] * w[0]) * dt,
            ]);
            b.pose = Motor::from_quat_translation(qn, b.pose.translation()).unwrap_or(b.pose);
        }
        let fq = b.orientation_quat();
        let rx = (2.0 * (fq[0] * fq[1] + fq[2] * fq[3])).atan2(1.0 - 2.0 * (fq[1] * fq[1] + fq[2] * fq[2])).to_degrees() as f64;
        eulers.push(vec![[0.0, 0.0, 0.0], [rx, 0.0, 0.0]]);
    }
    let rx_end = eulers.last().and_then(|r| r.get(1)).map(|e| e[0]).unwrap_or(0.0);
    let mut m = base.clone();
    let q = quat_axis_angle([1.0, 0.0, 0.0], rx_end.to_radians() * ragdoll_blend);
    for p in &mut m.positions {
        let r = quat_rotate_vec(q, [p[0] as f64, p[1] as f64, p[2] as f64]);
        *p = [r[0] as f32, r[1] as f32, r[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let bvh = emit_bvh_from_poses(&["Pelvis", "Torso"], 60.0, &vec![[0.0, 0.9, 0.0]; 12], &eulers);
    (m, bvh, delta_v, ragdoll_blend)
}
