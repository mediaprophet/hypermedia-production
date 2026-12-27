// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Parametric anatomical, botanical, zoological, and bio-acoustic builders for Pillar 14.

use biosphere_authoring_forge::{
    inspect_holographic_10d_v2, Holographic10dEditLimits, PhyllotaxisPrimordium,
};
use qualia_core_db::render::assets::Mesh;
use std::f32::consts::{PI, TAU};

/// Verify whether a serialized `.10d` container genuinely carries a valid `HOLO 0x0306` section.
pub(super) fn verify_holo_v2_sealed(bytes_10d: &[u8]) -> Result<bool, String> {
    inspect_holographic_10d_v2(bytes_10d, Holographic10dEditLimits::default())
        .map(|info| info.has_holo_0x0306)
}

fn finalize_mesh(positions: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>) -> Mesh {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &positions {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    if positions.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    Mesh {
        positions,
        triangles,
        min,
        max,
    }
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1.0e-6 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn push_tube(
    pos: &mut Vec<[f32; 3]>,
    tris: &mut Vec<[u32; 3]>,
    path: &[[f32; 3]],
    radii: &[f32],
    sides: usize,
) {
    if path.len() < 2 || path.len() != radii.len() || sides < 3 {
        return;
    }
    let base = pos.len() as u32;
    for i in 0..path.len() {
        let dir = if i == 0 {
            [
                path[1][0] - path[0][0],
                path[1][1] - path[0][1],
                path[1][2] - path[0][2],
            ]
        } else if i + 1 == path.len() {
            [
                path[i][0] - path[i - 1][0],
                path[i][1] - path[i - 1][1],
                path[i][2] - path[i - 1][2],
            ]
        } else {
            [
                path[i + 1][0] - path[i - 1][0],
                path[i + 1][1] - path[i - 1][1],
                path[i + 1][2] - path[i - 1][2],
            ]
        };
        let f = norm3(dir);
        let up_ref = if f[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = norm3(cross3(up_ref, f));
        let v = norm3(cross3(f, u));
        let r = radii[i].max(0.001);
        for s in 0..sides {
            let th = (s as f32 / sides as f32) * TAU;
            let (ct, st) = (th.cos(), th.sin());
            pos.push([
                path[i][0] + r * (u[0] * ct + v[0] * st),
                path[i][1] + r * (u[1] * ct + v[1] * st),
                path[i][2] + r * (u[2] * ct + v[2] * st),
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

fn push_ellipsoid(
    pos: &mut Vec<[f32; 3]>,
    tris: &mut Vec<[u32; 3]>,
    center: [f32; 3],
    radii: [f32; 3],
    rings: usize,
    sectors: usize,
) {
    let base = pos.len() as u32;
    let stride = sectors + 1;
    for r in 0..=rings {
        let phi = (r as f32 / rings as f32 - 0.5) * PI;
        let (cp, sp) = (phi.cos(), phi.sin());
        for s in 0..=sectors {
            let th = (s as f32 / sectors as f32) * TAU;
            pos.push([
                center[0] + radii[0] * cp * th.cos(),
                center[1] + radii[1] * sp,
                center[2] + radii[2] * cp * th.sin(),
            ]);
        }
    }
    for r in 0..rings {
        for s in 0..sectors {
            let a = base + (r * stride + s) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            tris.push([a, b, d]);
            tris.push([a, d, c]);
        }
    }
}

pub(super) fn build_weibel_bronchial_mesh(va_l_min: f64, vq_ratio: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let scale = (0.7 + 0.06 * va_l_min as f32).clamp(0.5, 2.2);
    let r0 = 0.012 * scale;
    // Trachea
    push_tube(&mut pos, &mut tris, &[[0.0, 0.16, 0.0], [0.0, 0.06, 0.0]], &[r0, r0 * 0.96], 10);
    // Primary, secondary, and tertiary bifurcations (Weibel generation 1..3)
    let spread = (0.7 + 0.25 * vq_ratio as f32).clamp(0.5, 1.4);
    for side in [-1.0f32, 1.0] {
        let b1 = [side * 0.07 * spread, 0.0, 0.0];
        push_tube(&mut pos, &mut tris, &[[0.0, 0.06, 0.0], b1], &[r0 * 0.78, r0 * 0.65], 8);
        for g2 in [-1.0f32, 1.0] {
            let b2 = [b1[0] + side * 0.045 * spread, -0.045 + g2 * 0.025, g2 * 0.025];
            push_tube(&mut pos, &mut tris, &[b1, b2], &[r0 * 0.56, r0 * 0.44], 7);
            for g3 in [-1.0f32, 1.0] {
                let b3 = [b2[0] + side * 0.03, b2[1] - 0.035, b2[2] + g3 * 0.028];
                push_tube(&mut pos, &mut tris, &[b2, b3], &[r0 * 0.36, r0 * 0.26], 6);
            }
        }
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_pennate_muscle_mesh(f_max_n: f64, l_norm: f64, pen_deg: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let len = (0.28 * l_norm as f32).clamp(0.12, 0.8);
    let belly_r = (0.015 + 0.018 * (f_max_n as f32 / 1_800.0).sqrt()).clamp(0.012, 0.14);
    let tilt = pen_deg.to_radians() as f32 * 0.25;
    let steps = 10usize;
    let path: Vec<[f32; 3]> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            [(t - 0.5) * len, (t - 0.5) * len * tilt.sin(), 0.0]
        })
        .collect();
    let radii: Vec<f32> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            0.008 + belly_r * (t * PI).sin().powf(0.85)
        })
        .collect();
    push_tube(&mut pos, &mut tris, &path, &radii, 12);
    finalize_mesh(pos, tris)
}

pub(super) fn build_gi_tract_mesh(emptied_frac: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let steps = 32usize;
    let path: Vec<[f32; 3]> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let th = t * TAU * 2.5;
            [0.08 * th.cos(), 0.12 - 0.24 * t, 0.06 * th.sin()]
        })
        .collect();
    let wave = 0.004 * (1.0 - emptied_frac as f32).clamp(0.0, 1.0);
    let radii: Vec<f32> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            0.016 + wave * (t * TAU * 5.0).sin().abs()
        })
        .collect();
    push_tube(&mut pos, &mut tris, &path, &radii, 8);
    finalize_mesh(pos, tris)
}

pub(super) fn build_nephron_mesh(gfr_ml_min: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let g_scale = (gfr_ml_min as f32 / 125.0).clamp(0.4, 2.0);
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.08, 0.0], [0.028 * g_scale; 3], 8, 12);
    let loop_pts: Vec<[f32; 3]> = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.0;
            let x = if t < 0.5 { -0.022 } else { 0.022 };
            let y = 0.06 - 0.18 * (t * PI).sin();
            let z = 0.015 * (t * TAU * 2.0).sin();
            [x * (0.8 + 0.2 * g_scale), y, z]
        })
        .collect();
    let radii = vec![0.0075 * g_scale.sqrt(); loop_pts.len()];
    push_tube(&mut pos, &mut tris, &loop_pts, &radii, 8);
    finalize_mesh(pos, tris)
}

pub(super) fn build_endocrine_pair_mesh(insulin_uu_ml: f64, cortisol_ug_dl: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r_ins = (0.022 + 0.001 * insulin_uu_ml as f32).clamp(0.018, 0.08);
    let r_cort = (0.020 + 0.0008 * cortisol_ug_dl as f32).clamp(0.016, 0.08);
    push_ellipsoid(&mut pos, &mut tris, [-0.045, 0.0, 0.0], [r_ins * 1.4, r_ins * 0.7, r_ins * 0.6], 8, 12);
    push_ellipsoid(&mut pos, &mut tris, [0.045, 0.02, 0.0], [r_cort, r_cort * 0.9, r_cort * 0.7], 8, 12);
    finalize_mesh(pos, tris)
}

pub(super) fn build_thermoreg_body_mesh(core_temp_c: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let expand = (1.0 + 0.015 * (core_temp_c as f32 - 37.0)).clamp(0.88, 1.15);
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.72, 0.0], [0.10, 0.12, 0.10], 8, 12);
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.35, 0.0], [0.18 * expand, 0.28, 0.11 * expand], 10, 12);
    for side in [-1.0f32, 1.0] {
        push_tube(&mut pos, &mut tris, &[[side * 0.22, 0.56, 0.0], [side * 0.27, 0.12, 0.0]], &[0.05 * expand, 0.036], 8);
        push_tube(&mut pos, &mut tris, &[[side * 0.10, 0.08, 0.0], [side * 0.11, -0.68, 0.0]], &[0.078 * expand, 0.045], 8);
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_xylem_phloem_bundle_mesh(height_m: f64, plc_pct: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let h = (height_m as f32 * 0.1).clamp(0.4, 4.0);
    let intact = (1.0 - plc_pct as f32 / 100.0).clamp(0.2, 1.0);
    for i in 0..6 {
        let th = i as f32 / 6.0 * TAU;
        let rx = 0.09 * th.cos();
        let rz = 0.09 * th.sin();
        let r = if i % 2 == 0 { 0.028 * intact } else { 0.022 };
        push_tube(&mut pos, &mut tris, &[[rx, 0.0, rz], [rx * 0.7, h, rz * 0.7]], &[r, r * 0.75], 8);
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_root_architecture_mesh(depth_m: f64, moist: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let d = depth_m as f32;
    let spread = (0.4 + 0.9 * moist as f32).clamp(0.3, 1.6);
    push_tube(&mut pos, &mut tris, &[[0.0, 0.0, 0.0], [0.02, -d * 0.5, 0.0], [-0.01, -d, 0.0]], &[0.06, 0.032, 0.012], 8);
    for i in 0..6 {
        let az = i as f32 * 2.399_963_2;
        let p0 = [0.0, -d * (0.12 + 0.10 * i as f32), 0.0];
        let p1 = [0.45 * spread * az.cos(), p0[1] - 0.18 * d, 0.45 * spread * az.sin()];
        let p2 = [0.85 * spread * az.cos(), p0[1] - 0.34 * d, 0.85 * spread * az.sin()];
        push_tube(&mut pos, &mut tris, &[p0, p1, p2], &[0.03, 0.018, 0.008], 6);
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_phyllotaxis_bud_mesh(primordia: &[PhyllotaxisPrimordium]) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.0, 0.0], [0.06, 0.12, 0.06], 6, 8);
    for p in primordia.iter().take(24) {
        let c = p.local_pos_m;
        let r = p.scale_factor.clamp(0.015, 0.09);
        push_ellipsoid(&mut pos, &mut tris, c, [r, r * 0.65, r * 1.4], 4, 6);
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_wood_rings_section_mesh(dbh_cm: f64, ecc: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r = (dbh_cm as f32 * 0.005).clamp(0.08, 1.5);
    let e = (ecc as f32).clamp(1.0, 3.0);
    let rings = 6usize;
    let sides = 20usize;
    for k in 0..rings {
        let rk = r * ((k + 1) as f32 / rings as f32);
        let shift_x = rk * (e - 1.0) * 0.25;
        let h = 0.22 + 0.01 * k as f32;
        push_tube(
            &mut pos,
            &mut tris,
            &[[shift_x, 0.0, 0.0], [shift_x, h, 0.0]],
            &[rk, rk],
            sides,
        );
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_winged_samara_seed_mesh(release_h_m: f64, dispersal_m: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let wing_len = (0.04 + 0.0005 * dispersal_m as f32).clamp(0.04, 0.25);
    let nut_r = (0.012 + 0.0002 * release_h_m as f32).clamp(0.01, 0.06);
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.0, 0.0], [nut_r, nut_r * 1.2, nut_r * 0.8], 6, 8);
    let path: Vec<[f32; 3]> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            [t * wing_len, 0.01 * (t * PI).sin(), 0.012 * (t * PI).sin()]
        })
        .collect();
    let radii: Vec<f32> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            (0.006 + 0.018 * (t * PI).sin()).max(0.003)
        })
        .collect();
    push_tube(&mut pos, &mut tris, &path, &radii, 6);
    finalize_mesh(pos, tris)
}

pub(super) fn build_allometry_bauplan_mesh(mass_kg: f64, limb_diam_mm: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let s = (mass_kg as f32 / 35.0).cbrt().clamp(0.15, 4.0);
    let lr = (limb_diam_mm as f32 * 0.001).clamp(0.006, 0.25);
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.55 * s, 0.0], [0.22 * s, 0.20 * s, 0.48 * s], 8, 12);
    for (sx, sz) in [(-0.18, -0.30), (0.18, -0.30), (-0.18, 0.30), (0.18, 0.30)] {
        push_tube(&mut pos, &mut tris, &[[sx * s, 0.45 * s, sz * s], [sx * s, 0.0, sz * s]], &[lr, lr * 0.72], 8);
    }
    finalize_mesh(pos, tris)
}

pub(super) fn build_deb_organism_mesh(growth_j_d: f64, repro_j_d: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let sg = (0.2 + 0.0005 * growth_j_d as f32).clamp(0.15, 1.5);
    let rg = (0.1 + 0.0005 * repro_j_d as f32).clamp(0.08, 0.9);
    push_ellipsoid(&mut pos, &mut tris, [0.0, sg * 0.5, 0.0], [sg * 0.6, sg * 0.5, sg], 8, 12);
    push_ellipsoid(&mut pos, &mut tris, [0.0, sg * 0.5, -sg * 0.65], [rg * 0.5, rg * 0.45, rg * 0.55], 6, 10);
    finalize_mesh(pos, tris)
}

pub(super) fn build_umwelt_eye_dome_mesh(cone_channels: i64, acuity_cpd: f64) -> Mesh {
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    let r = (0.04 + 0.001 * acuity_cpd as f32).clamp(0.03, 0.30);
    let sectors = (cone_channels.clamp(2, 8) as usize) * 4;
    push_ellipsoid(&mut pos, &mut tris, [0.0, 0.0, 0.0], [r, r, r], 10, sectors);
    finalize_mesh(pos, tris)
}

/// Synthesize input-sensitive harmonic bio-acoustic audio with natural envelope modulation.
pub(super) fn synth_modulated_bio_audio(
    f0_hz: f64,
    mod_hz: f64,
    sample_rate: u32,
    frames: usize,
    harmonics: usize,
) -> Vec<f32> {
    let f0 = f0_hz.clamp(40.0, 12_000.0);
    let fm = mod_hz.clamp(0.5, 200.0);
    let sr = sample_rate.max(8_000) as f64;
    let n = frames.clamp(128, 4_096);
    let h_cnt = harmonics.clamp(1, 5);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / sr;
        let u = i as f64 / n.max(1) as f64;
        let env = (u * std::f64::consts::PI).sin().max(0.0);
        let lfo = 0.65 + 0.35 * (std::f64::consts::TAU * fm * t).sin();
        let mut s = 0.0f64;
        for h in 1..=h_cnt {
            s += (std::f64::consts::TAU * (f0 * h as f64) * t).sin() / (h as f64);
        }
        out.push((0.45 * env * lfo * s) as f32);
    }
    out
}
