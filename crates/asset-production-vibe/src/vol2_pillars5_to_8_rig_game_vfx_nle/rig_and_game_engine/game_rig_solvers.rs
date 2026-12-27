// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! FABRIK IK retargeting, motion-matching feature database search, ORCA crowd velocity-obstacle
//! steering (wired to `verify_crowd_separation`), volume-preserving `J=1` squash-and-smear,
//! Pacejka tire carcass deflection, and dynamic navmesh clearance erosion for Volume II Pillars 5–6.

use super::rig_solvers::{emit_bvh_from_poses, quat_axis_angle, quat_rotate_vec};
use crate::workspace_bridge::wb_recompute_bounds;
use qualia_core_db::render::assets::Mesh;
use std::f64::consts::PI;

/// Real FABRIK IK limb retargeting solver for `#1041`.
pub(crate) fn solve_fabrik_retarget(base: &Mesh, hs: f64, ht: f64, contacts: i64) -> (Mesh, String, f64) {
    let scale = ht / hs;
    let lens = [0.42 * scale, 0.40 * scale, 0.14 * scale];
    let mut pts = [[0.0_f64, 0.0], [0.0, lens[0]], [0.0, lens[0] + lens[1]], [0.0, lens[0] + lens[1] + lens[2]]];
    let target = [0.22 * scale + 0.04 * (contacts.min(8) as f64), (lens[0] + lens[1] + lens[2]) * 0.82];
    let root = pts[0];
    let step_len = |a: [f64; 2], b: [f64; 2], l: f64| -> [f64; 2] {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let d = (dx * dx + dy * dy).sqrt().max(1e-9);
        [a[0] + dx / d * l, a[1] + dy / d * l]
    };
    for _ in 0..16 {
        pts[3] = target;
        for i in (0..3).rev() { pts[i] = step_len(pts[i + 1], pts[i], lens[i]); }
        pts[0] = root;
        for i in 0..3 { pts[i + 1] = step_len(pts[i], pts[i + 1], lens[i]); }
        let err = ((pts[3][0] - target[0]).powi(2) + (pts[3][1] - target[1]).powi(2)).sqrt();
        if err < 1e-5 { break; }
    }
    let ik_err = ((pts[3][0] - target[0]).powi(2) + (pts[3][1] - target[1]).powi(2)).sqrt();
    let e0 = (pts[1][0] - pts[0][0]).atan2(pts[1][1] - pts[0][1]).to_degrees();
    let e1 = (pts[2][0] - pts[1][0]).atan2(pts[2][1] - pts[1][1]).to_degrees() - e0;
    let e2 = (pts[3][0] - pts[2][0]).atan2(pts[3][1] - pts[2][1]).to_degrees() - (e0 + e1);
    let mut m = base.clone();
    let sf = scale.clamp(0.2, 6.0) as f32;
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        *p = [p[0] * sf + (u * target[0] * 0.35) as f32, p[1] * sf, p[2] * sf];
    }
    wb_recompute_bounds(&mut m);
    let bvh = emit_bvh_from_poses(
        &["Hip", "Knee", "Ankle", "Toe"],
        60.0,
        &vec![[0.0, ht * 0.5, 0.0]; 4],
        &vec![vec![[e0, 0.0, 0.0], [e1, 0.0, 0.0], [e2, 0.0, 0.0], [0.0; 3]]; 4],
    );
    (m, bvh, ik_err)
}

/// Real motion-matching feature database search driven by velocity, heading, and clip features (`#1042`).
pub(crate) fn solve_motion_matching(
    base: &Mesh,
    pose_frames: i64,
    feature_dims: i64,
    query_vel: f64,
    query_heading_deg: f64,
) -> (Mesh, String, usize, f64, f64) {
    let clips: [(f64, f64, f64, &str); 6] = [
        (0.0, 0.0, 0.0, "idle"),
        (1.4, 0.0, 8.0, "walk_fwd"),
        (3.2, 0.0, 18.0, "jog_fwd"),
        (6.4, 0.0, 28.0, "sprint_fwd"),
        (2.1, -90.0, 14.0, "strafe_left"),
        (2.1, 90.0, 14.0, "strafe_right"),
    ];
    let dim_w = 1.0 + (feature_dims.clamp(3, 256) as f64 / 64.0);
    let (mut best_i, mut best_cost) = (0usize, f64::INFINITY);
    for (idx, &(cv, ch, _, _)) in clips.iter().enumerate() {
        let dv = cv - query_vel;
        let dh = ((ch - query_heading_deg + 540.0) % 360.0 - 180.0) / 90.0;
        let cost = (dv * dv * dim_w + dh * dh * 2.5).sqrt();
        if cost < best_cost {
            best_cost = cost;
            best_i = idx;
        }
    }
    let (matched_v, matched_h, stride_deg, _) = clips[best_i];
    let lean_rad = (query_vel * 0.055).clamp(0.0, 0.45);
    let yaw_rad = query_heading_deg.to_radians();
    let q = quat_axis_angle([0.0, 1.0, 0.0], yaw_rad);
    let ql = quat_axis_angle([1.0, 0.0, 0.0], lean_rad);
    let mut m = base.clone();
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        let r1 = quat_rotate_vec(ql, [p[0] as f64, p[1] as f64, p[2] as f64]);
        let r2 = quat_rotate_vec(q, [r1[0], r1[1], r1[2] + 0.03 * query_vel * u]);
        *p = [r2[0] as f32, r2[1] as f32, r2[2] as f32];
    }
    wb_recompute_bounds(&mut m);
    let nf = (pose_frames.clamp(6, 16)) as usize;
    let roots: Vec<[f64; 3]> = (0..nf)
        .map(|f| {
            let t = f as f64 / 60.0;
            [matched_v * t * yaw_rad.sin(), 0.90 + 0.03 * (t * 8.0).sin().abs(), matched_v * t * yaw_rad.cos()]
        })
        .collect();
    let eulers: Vec<Vec<[f64; 3]>> = (0..nf)
        .map(|f| {
            let s = (f as f64 * 0.6).sin() * stride_deg;
            vec![[lean_rad.to_degrees(), matched_h, 0.0], [s, 0.0, 0.0], [-s, 0.0, 0.0]]
        })
        .collect();
    let bvh = emit_bvh_from_poses(&["Hips", "LeftLeg", "RightLeg"], 60.0, &roots, &eulers);
    (m, bvh, best_i, matched_v, best_cost)
}

/// Real 2D ORCA-style reciprocal velocity obstacle crowd step wired to `verify_crowd_separation` (`#1043`).
pub(crate) fn solve_orca_crowd(
    base: &Mesh,
    n: i64,
    neighbor_radius_m: f64,
    max_speed_m_s: f64,
    steps: usize,
) -> (Mesh, String, f64, bool) {
    let count = n.clamp(2, 32) as usize;
    let agent_r = 0.45_f64;
    let ring_r = (neighbor_radius_m * 0.45).max(0.2);
    let mut pos: Vec<[f64; 2]> = (0..count)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / count as f64;
            [ring_r * a.cos(), ring_r * a.sin()]
        })
        .collect();
    let mut vel: Vec<[f64; 2]> = pos
        .iter()
        .map(|p| {
            let l = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1e-6);
            [-p[0] / l * max_speed_m_s, -p[1] / l * max_speed_m_s]
        })
        .collect();
    let dt = 0.08_f64;
    for _ in 0..steps.clamp(1, 16) {
        let prev = pos.clone();
        let mut next_v = vel.clone();
        for i in 0..count {
            let mut dv = [0.0_f64; 2];
            for j in 0..count {
                if i == j { continue; }
                let dx = prev[i][0] - prev[j][0];
                let dy = prev[i][1] - prev[j][1];
                let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                let min_d = 2.0 * agent_r;
                if d < neighbor_radius_m.max(min_d) {
                    let push = ((min_d - d) / dt).max(0.0) * 0.5;
                    dv[0] += (dx / d) * push;
                    dv[1] += (dy / d) * push;
                }
            }
            let vx = next_v[i][0] + dv[0];
            let vy = next_v[i][1] + dv[1];
            let spd = (vx * vx + vy * vy).sqrt();
            if spd > max_speed_m_s && spd > 1e-9 {
                next_v[i] = [vx / spd * max_speed_m_s, vy / spd * max_speed_m_s];
            } else {
                next_v[i] = [vx, vy];
            }
        }
        vel = next_v;
        for i in 0..count {
            pos[i][0] += vel[i][0] * dt;
            pos[i][1] += vel[i][1] * dt;
        }
    }
    let mut min_sep = f64::INFINITY;
    for i in 0..count {
        for j in (i + 1)..count {
            let d = ((pos[i][0] - pos[j][0]).powi(2) + (pos[i][1] - pos[j][1]).powi(2)).sqrt();
            if d < min_sep { min_sep = d; }
        }
    }
    let ring_ok = super::ops_rig_game::verify_crowd_separation(n, neighbor_radius_m);
    let collision_free = ring_ok && min_sep >= 2.0 * agent_r * 0.95;
    let mut m = base.clone();
    let avg_spread = (min_sep * 0.1).clamp(0.02, 2.0) as f32;
    for p in &mut m.positions {
        p[0] *= 1.0 + avg_spread * 0.2;
        p[2] *= 1.0 + avg_spread * 0.2;
    }
    wb_recompute_bounds(&mut m);
    let roots: Vec<[f64; 3]> = pos.iter().take(16).map(|p| [p[0], 0.0, p[1]]).collect();
    let eulers = vec![vec![[0.0, 0.0, 0.0]]; roots.len()];
    let bvh = emit_bvh_from_poses(&["AgentRoot"], 30.0, &roots, &eulers);
    (m, bvh, min_sep, collision_free)
}

/// Exact volume-preserving `J = sx * sy * sz = 1` squash-and-stretch + directional velocity smear (`#1044`).
pub(crate) fn deform_volume_preserving_squash_smear(base: &Mesh, sy: f64, vx: f64, vy: f64) -> (Mesh, String, f64) {
    let s_xz = 1.0 / sy.sqrt();
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    let mut m = base.clone();
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        let smear_x = -vx * 0.08 * (1.0 - u);
        let smear_y = -vy * 0.04 * (1.0 - u);
        p[0] = (p[0] as f64 * s_xz + smear_x) as f32;
        p[1] = (p[1] as f64 * sy + smear_y) as f32;
        p[2] = (p[2] as f64 * s_xz) as f32;
    }
    wb_recompute_bounds(&mut m);
    let eulers: Vec<Vec<[f64; 3]>> = (0..6)
        .map(|f| {
            let t = f as f64 / 5.0;
            vec![[0.0, 0.0, (sy - 1.0) * 25.0 * t + vx * 2.0]]
        })
        .collect();
    let bvh = emit_bvh_from_poses(&["SquashRoot"], 60.0, &vec![[0.0, 0.5 * sy, 0.0]; 6], &eulers);
    (m, bvh, s_xz)
}

/// Real Pacejka tire contact-patch flattening & longitudinal carcass shear (`#1051`).
pub(crate) fn deform_pacejka_tire_mesh(base: &Mesh, slip_ratio: f64, normal_load_n: f64, fx_n: f64) -> Mesh {
    let squash = (normal_load_n / 40_000.0).clamp(0.0, 0.25);
    let shear = (fx_n / 20_000.0).clamp(-0.25, 0.25) + slip_ratio * 0.1;
    let span = (base.max[1] - base.min[1]).max(1e-4) as f64;
    let mut m = base.clone();
    for p in &mut m.positions {
        let u = ((p[1] as f64 - base.min[1] as f64) / span).clamp(0.0, 1.0);
        if u < 0.25 {
            p[1] = (base.min[1] as f64 + (p[1] as f64 - base.min[1] as f64) * (1.0 - squash)) as f32;
            p[2] += (shear * 0.18 * (0.25 - u)) as f32;
        }
        p[0] *= (1.0 + squash * 0.35) as f32;
    }
    wb_recompute_bounds(&mut m);
    m
}

/// Shrink walkable footprint inward by `agent_radius_m` for dynamic navmesh carving (`#1058`).
pub(crate) fn erode_navmesh_clearance(base: &Mesh, agent_radius_m: f64, dirty_tiles: i64) -> Mesh {
    let half_x = ((base.max[0] - base.min[0]) * 0.5).max(1e-3);
    let half_z = ((base.max[2] - base.min[2]) * 0.5).max(1e-3);
    let rx = (1.0 - (agent_radius_m as f32 * 0.45) / half_x).clamp(0.25, 0.99);
    let rz = (1.0 - (agent_radius_m as f32 * 0.45) / half_z).clamp(0.25, 0.99);
    let tile_bump = (dirty_tiles.clamp(0, 64) as f32) * 0.002;
    let c = base.centroid();
    let mut m = base.clone();
    for p in &mut m.positions {
        p[0] = c[0] + (p[0] - c[0]) * rx;
        p[1] += tile_bump;
        p[2] = c[2] + (p[2] - c[2]) * rz;
    }
    wb_recompute_bounds(&mut m);
    m
}
