// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Real fabrication meshes, CAM G-code emitters, and verified `HOLO 0x0306` sealing
//! helpers for Pillar 16 (`#848–#850`).

use crate::{Args, Artifact, AssetHost};
use biosphere_authoring_forge::{inspect_holographic_10d_v2, Holographic10dEditLimits};
use qualia_core_db::render::assets::Mesh;
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use vibe::Value;

pub(super) fn verify_holo_v2_sealed(bytes_10d: &[u8]) -> Result<bool, String> {
    inspect_holographic_10d_v2(bytes_10d, Holographic10dEditLimits::default())
        .map(|info| info.has_holo_0x0306)
}

impl AssetHost<'_> {
    pub(super) fn p16_mesh_arg_or<F: FnOnce() -> Mesh>(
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

    pub(super) fn p16_profile_arg_or<F: FnOnce() -> Vec<[f64; 2]>>(
        &self,
        args: &Args,
        key: &str,
        fallback: F,
    ) -> Result<Vec<[f64; 2]>, String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Profile(p) => Ok(p.clone()),
                _ => Err(format!("argument '{key}' must be a 2D profile handle")),
            }
        } else {
            Ok(fallback())
        }
    }

    pub(super) fn p16_commit_holo_checked(
        &mut self,
        mesh: Mesh,
        iri: &str,
        prefix: &str,
        layer_id: f32,
        meta_report: serde_json::Value,
        h_gcode: Value,
        digest: String,
        mut out: BTreeMap<String, Value>,
    ) -> Result<Value, String> {
        let tri_count = mesh.triangles.len() as i64;
        let (h_mesh, h_10d, _) = self.wb_commit_mesh_and_10d(mesh, iri, &format!("{prefix}_10d"), layer_id)?;
        let holo_ok = match self.workspace.get(&h_10d)? {
            Artifact::Encoded(res) => verify_holo_v2_sealed(&res.bytes)?,
            _ => false,
        };
        let (h_q42, _) =
            self.wb_commit_cborld_q42(&format!("{prefix}_q42"), iri, &[("telemetry", meta_report)])?;
        out.insert("gcode_handle".into(), h_gcode.clone());
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("mesh_triangles".into(), Value::I64(tri_count));
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_gcode, digest)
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
    Mesh { positions: pos, triangles: tris, min, max }
}

fn push_frustum_z(pos: &mut Vec<[f32; 3]>, tris: &mut Vec<[u32; 3]>, z0: f32, z1: f32, r0: f32, r1: f32, sides: usize) {
    let b = pos.len() as u32;
    let c0 = b;
    let c1 = b + 1;
    pos.push([0.0, 0.0, z0]);
    pos.push([0.0, 0.0, z1]);
    let ring0 = b + 2;
    let ring1 = ring0 + sides as u32;
    for s in 0..sides {
        let th = s as f32 / sides as f32 * TAU;
        pos.push([r0 * th.cos(), r0 * th.sin(), z0]);
    }
    for s in 0..sides {
        let th = s as f32 / sides as f32 * TAU;
        pos.push([r1 * th.cos(), r1 * th.sin(), z1]);
    }
    for s in 0..sides {
        let sn = (s + 1) % sides;
        let a = ring0 + s as u32;
        let bb = ring0 + sn as u32;
        let c = ring1 + s as u32;
        let d = ring1 + sn as u32;
        tris.push([a, bb, d]);
        tris.push([a, d, c]);
        tris.push([c0, bb, a]);
        tris.push([c1, c, d]);
    }
}

/// Parametric stepped overhang flange solid (in metres) for planar slicing in `#848`.
pub(super) fn build_fff_flange_mesh(height_mm: f64, vol_cm3: f64, overhang_cm2: f64) -> Mesh {
    let h_m = (height_mm as f32 * 1.0e-3).clamp(0.004, 0.40);
    let r_base = ((vol_cm3 as f32 * 1.0e-6) / (std::f32::consts::PI * h_m)).sqrt().clamp(0.008, 0.25);
    let r_over = (r_base + (overhang_cm2 as f32 * 1.0e-4).sqrt() * 0.4).clamp(r_base * 1.1, 0.35);
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_frustum_z(&mut pos, &mut tris, 0.0, h_m * 0.55, r_base, r_base * 0.92, 18);
    push_frustum_z(&mut pos, &mut tris, h_m * 0.55, h_m, r_over, r_over * 0.85, 18);
    finalize(pos, tris)
}

/// Slotted sheet-stock plate mesh (in metres) for laser/plasma/waterjet CAM in `#849`.
pub(super) fn build_kerf_plate_mesh(cut_len_mm: f64, thick_mm: f64, kerf_mm: f64) -> Mesh {
    let side = ((cut_len_mm * 0.25) as f32 * 1.0e-3).clamp(0.02, 1.0);
    let t = (thick_mm as f32 * 1.0e-3).clamp(0.001, 0.15);
    let k = (kerf_mm as f32 * 1.0e-3).clamp(0.0002, 0.02);
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_frustum_z(&mut pos, &mut tris, 0.0, t, side * 0.5, side * 0.5, 4);
    push_frustum_z(&mut pos, &mut tris, t * 0.1, t * 1.02, (k * 6.0).min(side * 0.25), (k * 6.0).min(side * 0.25), 8);
    finalize(pos, tris)
}

/// 4-axis UV tapered die frustum mesh (in metres) for Wire-EDM & WAAM in `#850`.
pub(super) fn build_edm_taper_die_mesh(span_mm: f64, uv_offset_mm: f64) -> Mesh {
    let h = (span_mm as f32 * 1.0e-3).clamp(0.01, 0.60);
    let r_bot = (0.04 + h * 0.25).clamp(0.03, 0.40);
    let r_top = (r_bot + uv_offset_mm as f32 * 1.0e-3).clamp(0.02, 0.60);
    let (mut pos, mut tris) = (Vec::new(), Vec::new());
    push_frustum_z(&mut pos, &mut tris, 0.0, h, r_bot, r_top, 20);
    finalize(pos, tris)
}

/// Emit real kerf-offset contour cutting G-code driven by exact CAM inputs (`#849`).
pub(super) fn emit_kerf_cam_gcode(
    cutter: &str,
    cut_len_mm: f64,
    kerf_mm: f64,
    feed_mm_s: f64,
    pierces: i64,
    pierce_s: f64,
) -> String {
    let feed_mm_min = (feed_mm_s * 60.0).clamp(60.0, 24_000.0);
    let half_kerf = 0.5 * kerf_mm;
    let side = (cut_len_mm / 4.0).max(1.0) + half_kerf;
    let mut s = format!(
        "; Webizen Kerf-Compensated CAM ({cutter})\nG21 ; mm\nG90 ; absolute\n; kerf={kerf_mm:.3}mm offset={half_kerf:.3}mm pierces={pierces}\n"
    );
    let n = (pierces.clamp(1, 64)) as usize;
    for p in 0..n {
        let ox = p as f64 * (side * 0.15 + kerf_mm * 2.0);
        let _ = writeln!(
            &mut s,
            "G0 X{ox:.3} Y0.000\nM3 S1000\nG4 P{pierce_s:.3}\n\
             G1 X{:.3} Y0.000 F{feed_mm_min:.1}\n\
             G1 X{:.3} Y{side:.3} F{feed_mm_min:.1}\n\
             G1 X{ox:.3} Y{side:.3} F{feed_mm_min:.1}\n\
             G1 X{ox:.3} Y0.000 F{feed_mm_min:.1}\nM5",
            ox + side,
            ox + side
        );
    }
    s.push_str("M2 ; program end\n");
    s
}

/// Emit real 4-axis UV/XY tapered Wire-EDM / WAAM G-code from computed offsets (`#850`).
pub(super) fn emit_edm_waam_gcode(
    span_mm: f64,
    uv_offset_mm: f64,
    overcut_mm: f64,
    waam_rate_kg_hr: f64,
) -> String {
    let mut s = format!(
        "; Webizen 4-Axis UV Wire-EDM / WAAM\nG21 ; mm\nG90 ; absolute\n; span={span_mm:.2}mm uv_shift={uv_offset_mm:.4}mm overcut={overcut_mm:.4}mm waam={waam_rate_kg_hr:.2}kg/hr\n"
    );
    let sides = 12usize;
    let r = (20.0 + overcut_mm).max(5.0);
    let feed = (waam_rate_kg_hr * 240.0).clamp(60.0, 6_000.0);
    for i in 0..=sides {
        let th = i as f64 / sides as f64 * std::f64::consts::TAU;
        let (x, y) = (r * th.cos(), r * th.sin());
        let (u, v) = (uv_offset_mm * th.cos(), uv_offset_mm * th.sin());
        let z = (i as f64 / sides as f64) * span_mm;
        let _ = writeln!(&mut s, "G1 X{x:.3} Y{y:.3} U{u:.4} V{v:.4} Z{z:.2} F{feed:.1}");
    }
    s.push_str("M2 ; program end\n");
    s
}
