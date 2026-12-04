//! Deterministic 3D Software Z-Buffer Turnaround Sheet, 4-View + Cutaway Studio Sheet,
//! and BVH Hidden-Line-Removed (HLR) Orthographic Blueprint Renderer.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Renders any `.10d` / CAD / anatomical mesh (`positions`, `normals`, `colors`, `indices`)
//! into:
//! 1. A 3-panel Studio Turnaround Sheet PNG (`900x420`: Side Profile, 3/4 Hero Perspective,
//!    and Anterior/Front View) with hemisphere ambient + Blinn-Phong key/fill/rim lighting,
//!    ground contact shadow grid, and translucent layer-peel compositing.
//! 2. A 5-panel Engineering Turnaround + Cutaway Sheet PNG (`1500x420`: Front, Right, Top,
//!    3/4 Hero, and Mid-Plane Cross-Section Cutaway with hatched section wall fill).
//! 3. Vector Orthographic & Anatomical Blueprint SVGs, including BVH Hidden-Line-Removed
//!    multi-view engineering drawings with automatic bounding and feature dimension leaders.

use crate::graphics::Rgba;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{boolean, count, fields, number, text, Args, Artifact, AssetHost, TypedArtifact};
use png::{BitDepth, ColorType, Encoder};
use qualia_core_db::{container_10d as ten, render::assets::Mesh};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use vibe::Value;

/// Renders a 256x256 RGBA studio hero frame suitable for downstream Radiance / CDL / MaterialX morphisms.
pub fn render_hero_rgba_frame(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
) -> Rgba {
    render_cinema_rgba_frame_at(positions, normals, colors, indices, 256, 256, 0.68, 0.20, 0.0, false)
}

/// Renders an N-frame animated 3D cinema sequence (`160x112` H.264 macroblock-aligned) combining
/// camera orbit, biomechanical saltatorial hop / locomotion articulation, and dynamic key lighting.
pub fn render_animated_cinema_frames(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    frame_count: usize,
    animate_locomotion: bool,
) -> Vec<Rgba> {
    let n = frame_count.clamp(4, 48);
    let mut frames = Vec::with_capacity(n);
    for i in 0..n {
        let phase = (i as f32) / (n as f32);
        let yaw = 0.45 + phase * std::f32::consts::TAU;
        let pitch = 0.16 + (phase * std::f32::consts::TAU).sin() * 0.06;
        frames.push(render_cinema_rgba_frame_at(
            positions,
            normals,
            colors,
            indices,
            160,
            112,
            yaw,
            pitch,
            phase,
            animate_locomotion,
        ));
    }
    frames
}

#[allow(clippy::too_many_arguments)]
pub fn render_cinema_rgba_frame_at(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    width: usize,
    height: usize,
    yaw: f32,
    pitch: f32,
    phase_01: f32,
    animate_locomotion: bool,
) -> Rgba {
    let mut rgba = vec![0u8; width * height * 4];
    for y in 0..height {
        let ty = y as f32 / height as f32;
        let r = (12.0 + (1.0 - ty) * 14.0) as u8;
        let g = (19.0 + (1.0 - ty) * 18.0) as u8;
        let b = (30.0 + (1.0 - ty) * 24.0) as u8;
        for x in 0..width {
            let idx = (y * width + x) * 4;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;
        }
    }

    if !positions.is_empty() && indices.len() >= 3 {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in positions {
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        if !min[0].is_finite() {
            min = [-0.5, 0.0, -0.5];
            max = [0.5, 1.0, 0.5];
        }
        let center = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let span_x = (max[0] - min[0]).max(0.1);
        let span_y = (max[1] - min[1]).max(0.1);
        let span_z = (max[2] - min[2]).max(0.1);
        let max_span = span_x.max(span_y).max(span_z);

        let articulated: Vec<[f32; 3]> = if animate_locomotion {
            let theta = phase_01 * std::f32::consts::TAU;
            let hop_y = theta.sin().abs() * max_span * 0.08;
            positions
                .iter()
                .map(|p| {
                    let rel_z = (p[2] - center[2]) / max_span;
                    let rel_y = (p[1] - min[1]) / max_span;
                    let wave = (theta + rel_z * 3.2).sin() * max_span * 0.035 * (1.0 - rel_y * 0.5);
                    let stride_z = if rel_y < 0.35 {
                        (theta + p[0].signum() * 0.4).cos() * max_span * 0.045 * (0.35 - rel_y)
                    } else {
                        0.0
                    };
                    [p[0], p[1] + hop_y + wave, p[2] + stride_z]
                })
                .collect()
        } else {
            positions.to_vec()
        };

        render_panel(
            &articulated,
            normals,
            colors,
            indices,
            center,
            min[1],
            max_span,
            yaw,
            pitch,
            0,
            0,
            width,
            height,
            width,
            &mut rgba,
        );

        // Draw cinema progress bar along bottom
        let prog_w = ((width as f32) * phase_01).round() as usize;
        for y in (height.saturating_sub(3))..height {
            for x in 0..prog_w.min(width) {
                let idx = (y * width + x) * 4;
                rgba[idx] = 52;
                rgba[idx + 1] = 211;
                rgba[idx + 2] = 153;
            }
        }
    }

    let pixels: Vec<[u8; 4]> = rgba
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    Rgba {
        width: width as u32,
        height: height as u32,
        pixels,
    }
}

/// Renders a 3-panel (`900x420`) RGBA8 turnaround sheet PNG (`Side Profile`, `3/4 Hero`, `Front`).
pub fn render_turnaround_sheet_png(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
) -> Result<Vec<u8>, String> {
    let height = 420usize;
    let panel_w = 300usize;
    let panel_count = 3usize;
    let width = panel_count * panel_w;
    let mut rgba = init_turnaround_sheet_canvas(panel_count, panel_w, height);

    if positions.is_empty() || indices.len() < 3 {
        return encode_rgba_png(width as u32, height as u32, &rgba);
    }

    let (min, center, max_span) = visible_mesh_bounds(positions, colors);

    // 3 Camera Views:
    // Panel 0: Side Profile (yaw = 90 deg, pitch = 4 deg)
    // Panel 1: 3/4 Hero View (yaw = 38 deg, pitch = 14 deg)
    // Panel 2: Anterior / Front View (yaw = 10 deg, pitch = 8 deg)
    let views: [(f32, f32, [u8; 3]); 3] = [
        (std::f32::consts::FRAC_PI_2, 0.06, [56, 189, 248]),
        (0.68, 0.22, [52, 211, 153]),
        (0.18, 0.12, [167, 139, 250]),
    ];

    for (panel_idx, &(yaw, pitch, accent)) in views.iter().enumerate() {
        let px0 = panel_idx * panel_w;
        draw_panel_accent(px0, width, &mut rgba, accent);
        render_panel(
            positions,
            normals,
            colors,
            indices,
            center,
            min[1],
            max_span,
            yaw,
            pitch,
            px0,
            35,
            panel_w,
            height - 36,
            width,
            &mut rgba,
        );
    }

    encode_rgba_png(width as u32, height as u32, &rgba)
}

/// Renders a 5-panel (`1500x420`) 4-View + Mid-Plane Cutaway engineering studio sheet PNG
/// (`Front`, `Right`, `Top`, `3/4 Hero`, and `Mid-Plane Section Cutaway` with Z-plane clipping
/// and cross-section wall hatching).
pub fn render_turnaround_4view_cutaway_png(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
) -> Result<Vec<u8>, String> {
    let height = 420usize;
    let panel_w = 300usize;
    let panel_count = 5usize;
    let width = panel_count * panel_w;
    let mut rgba = init_turnaround_sheet_canvas(panel_count, panel_w, height);

    if positions.is_empty() || indices.len() < 3 {
        return encode_rgba_png(width as u32, height as u32, &rgba);
    }

    let (min, center, max_span) = visible_mesh_bounds(positions, colors);
    let views: [(f32, f32, [u8; 3], bool); 5] = [
        (0.0, 0.0, [56, 189, 248], false),                          // Front (+Z)
        (std::f32::consts::FRAC_PI_2, 0.0, [52, 211, 153], false),   // Right (+X)
        (0.0, std::f32::consts::FRAC_PI_2, [167, 139, 250], false),  // Top (+Y)
        (0.68, 0.22, [250, 204, 21], false),                         // 3/4 Hero
        (0.36, 0.18, [249, 115, 22], true),                          // Mid-Plane Cutaway (z <= center[2])
    ];

    for (panel_idx, &(yaw, pitch, accent, is_cutaway)) in views.iter().enumerate() {
        let px0 = panel_idx * panel_w;
        draw_panel_accent(px0, width, &mut rgba, accent);
        let vp_h = height - 36;
        if !is_cutaway {
            render_panel(
                positions,
                normals,
                colors,
                indices,
                center,
                min[1],
                max_span,
                yaw,
                pitch,
                px0,
                35,
                panel_w,
                vp_h,
                width,
                &mut rgba,
            );
        } else {
            render_midplane_cutaway_panel(
                positions,
                normals,
                colors,
                indices,
                center,
                min[1],
                max_span,
                yaw,
                pitch,
                px0,
                35,
                panel_w,
                vp_h,
                width,
                &mut rgba,
            );
        }
    }

    encode_rgba_png(width as u32, height as u32, &rgba)
}

fn init_turnaround_sheet_canvas(panel_count: usize, panel_w: usize, height: usize) -> Vec<u8> {
    let width = panel_count * panel_w;
    let mut rgba = vec![0u8; width * height * 4];
    for y in 0..height {
        let ty = y as f32 / height as f32;
        let bg_r = (14.0 + (1.0 - ty) * 10.0) as u8;
        let bg_g = (20.0 + (1.0 - ty) * 14.0) as u8;
        let bg_b = (32.0 + (1.0 - ty) * 20.0) as u8;
        for x in 0..width {
            let idx = (y * width + x) * 4;
            let is_border =
                x % panel_w == 0 || x == width - 1 || y == 0 || y == height - 1 || y == 34;
            if is_border {
                rgba[idx] = 45;
                rgba[idx + 1] = 62;
                rgba[idx + 2] = 88;
                rgba[idx + 3] = 255;
            } else if y < 34 {
                rgba[idx] = 18;
                rgba[idx + 1] = 26;
                rgba[idx + 2] = 42;
                rgba[idx + 3] = 255;
            } else {
                rgba[idx] = bg_r;
                rgba[idx + 1] = bg_g;
                rgba[idx + 2] = bg_b;
                rgba[idx + 3] = 255;
            }
        }
    }
    rgba
}

fn draw_panel_accent(px0: usize, stride_w: usize, rgba: &mut [u8], accent: [u8; 3]) {
    for y in 4..10 {
        for x in (px0 + 14)..(px0 + 96) {
            let idx = (y * stride_w + x) * 4;
            rgba[idx] = accent[0];
            rgba[idx + 1] = accent[1];
            rgba[idx + 2] = accent[2];
        }
    }
}

fn visible_mesh_bounds(positions: &[[f32; 3]], colors: &[[f32; 4]]) -> ([f32; 3], [f32; 3], f32) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for (i, p) in positions.iter().enumerate() {
        let a = colors.get(i).map(|c| c[3]).unwrap_or(1.0);
        if a <= 0.04 {
            continue;
        }
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    if !min[0].is_finite() {
        min = [-0.5, 0.0, -0.5];
        max = [0.5, 1.0, 0.5];
    }
    let center = [
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ];
    let span_x = (max[0] - min[0]).max(0.1);
    let span_y = (max[1] - min[1]).max(0.1);
    let span_z = (max[2] - min[2]).max(0.1);
    (min, center, span_x.max(span_y).max(span_z))
}

#[allow(clippy::too_many_arguments)]
fn render_midplane_cutaway_panel(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    center: [f32; 3],
    ground_y: f32,
    max_span: f32,
    yaw: f32,
    pitch: f32,
    vp_x: usize,
    vp_y: usize,
    vp_w: usize,
    vp_h: usize,
    stride_w: usize,
    rgba: &mut [u8],
) {
    let cut_z = center[2];
    let mut clip_pos = Vec::new();
    let mut clip_norm = Vec::new();
    let mut clip_col = Vec::new();
    let mut clip_idx = Vec::new();
    let mut slice_segments: Vec<([f32; 2], [f32; 2])> = Vec::new();

    for tri in indices.chunks_exact(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let vp = [positions[i0], positions[i1], positions[i2]];
        let vn = [
            normals.get(i0).copied().unwrap_or([0.0, 1.0, 0.0]),
            normals.get(i1).copied().unwrap_or([0.0, 1.0, 0.0]),
            normals.get(i2).copied().unwrap_or([0.0, 1.0, 0.0]),
        ];
        let vc = [
            colors.get(i0).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]),
            colors.get(i1).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]),
            colors.get(i2).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]),
        ];
        let d = [vp[0][2] - cut_z, vp[1][2] - cut_z, vp[2][2] - cut_z];

        // Keep triangles entirely inside z <= cut_z, split straddling triangles via Sutherland-Hodgman.
        let mut poly_p = Vec::with_capacity(4);
        let mut poly_n = Vec::with_capacity(4);
        let mut poly_c = Vec::with_capacity(4);
        let mut cross_pts = Vec::with_capacity(2);

        for e in 0..3 {
            let nxt = (e + 1) % 3;
            let in_cur = d[e] <= 0.0;
            let in_nxt = d[nxt] <= 0.0;
            if in_cur {
                poly_p.push(vp[e]);
                poly_n.push(vn[e]);
                poly_c.push(vc[e]);
            }
            if in_cur != in_nxt {
                let denom = d[nxt] - d[e];
                let t = if denom.abs() > 1e-9 { (-d[e] / denom).clamp(0.0, 1.0) } else { 0.5 };
                let ip = [
                    vp[e][0] + (vp[nxt][0] - vp[e][0]) * t,
                    vp[e][1] + (vp[nxt][1] - vp[e][1]) * t,
                    cut_z,
                ];
                let mut inrm = [
                    vn[e][0] + (vn[nxt][0] - vn[e][0]) * t,
                    vn[e][1] + (vn[nxt][1] - vn[e][1]) * t,
                    vn[e][2] + (vn[nxt][2] - vn[e][2]) * t,
                ];
                let nlen = (inrm[0] * inrm[0] + inrm[1] * inrm[1] + inrm[2] * inrm[2]).sqrt().max(1e-6);
                inrm = [inrm[0] / nlen, inrm[1] / nlen, inrm[2] / nlen];
                let ic = [
                    vc[e][0] + (vc[nxt][0] - vc[e][0]) * t,
                    vc[e][1] + (vc[nxt][1] - vc[e][1]) * t,
                    vc[e][2] + (vc[nxt][2] - vc[e][2]) * t,
                    vc[e][3] + (vc[nxt][3] - vc[e][3]) * t,
                ];
                poly_p.push(ip);
                poly_n.push(inrm);
                poly_c.push(ic);
                cross_pts.push([ip[0] - center[0], ip[1] - center[1]]);
            }
        }
        if cross_pts.len() == 2 {
            let dx = cross_pts[1][0] - cross_pts[0][0];
            let dy = cross_pts[1][1] - cross_pts[0][1];
            if dx * dx + dy * dy > 1e-10 {
                slice_segments.push((cross_pts[0], cross_pts[1]));
            }
        }
        if poly_p.len() >= 3 {
            let base = clip_pos.len() as u32;
            clip_pos.extend_from_slice(&poly_p);
            clip_norm.extend_from_slice(&poly_n);
            clip_col.extend_from_slice(&poly_c);
            for k in 1..(poly_p.len() - 1) {
                clip_idx.push(base);
                clip_idx.push(base + k as u32);
                clip_idx.push(base + (k + 1) as u32);
            }
        }
    }

    let mut zbuf = vec![f32::NEG_INFINITY; vp_w * vp_h];
    render_panel_with_zbuf(
        &clip_pos,
        &clip_norm,
        &clip_col,
        &clip_idx,
        center,
        ground_y,
        max_span,
        yaw,
        pitch,
        vp_x,
        vp_y,
        vp_w,
        vp_h,
        stride_w,
        rgba,
        &mut zbuf,
    );

    if slice_segments.len() < 3 {
        return;
    }

    // Ray-intersect pixels with z = cut_z plane (dz = 0) and shade odd-even section interiors with CAD hatching.
    let scale = (vp_w.min(vp_h) as f32) * 0.78 / max_span;
    let cx = vp_w as f32 * 0.5;
    let cy = vp_h as f32 * 0.52;
    let (sy, cy_rot) = yaw.sin_cos();
    let (sp, cp_rot) = pitch.sin_cos();
    if cy_rot.abs() < 1e-4 || cp_rot.abs() < 1e-4 {
        return;
    }

    let mut cut_min_y = f32::INFINITY;
    let mut cut_max_y = f32::NEG_INFINITY;
    for &(a, b) in &slice_segments {
        cut_min_y = cut_min_y.min(a[1]).min(b[1]);
        cut_max_y = cut_max_y.max(a[1]).max(b[1]);
    }

    for py in 0..vp_h {
        for px in 0..vp_w {
            let pxf = px as f32 + 0.5;
            let pyf = py as f32 + 0.5;
            let sx = (pxf - cx) / scale;
            let sy_cam = (cy - pyf) / scale;
            let dx = sx / cy_rot;
            let rz0 = dx * sy;
            let dy = (sy_cam + rz0 * sp) / cp_rot;
            if dy < cut_min_y || dy > cut_max_y {
                continue;
            }
            let rz_cut = dy * sp + rz0 * cp_rot;

            let mut total_hits = 0usize;
            let mut right_hits = 0usize;
            for &([x0, y0], [x1, y1]) in &slice_segments {
                if (y0 <= dy && y1 > dy) || (y1 <= dy && y0 > dy) {
                    let t = (dy - y0) / (y1 - y0);
                    let x_int = x0 + t * (x1 - x0);
                    total_hits += 1;
                    if x_int > dx {
                        right_hits += 1;
                    }
                }
            }

            if total_hits > 0 && total_hits % 2 == 0 && right_hits % 2 == 1 {
                let z_idx = py * vp_w + px;
                if rz_cut >= zbuf[z_idx] - 1e-3 {
                    zbuf[z_idx] = rz_cut;
                    let out_idx = ((vp_y + py) * stride_w + (vp_x + px)) * 4;
                    let is_stripe = ((px + py) % 6) < 2;
                    if is_stripe {
                        rgba[out_idx] = 154;
                        rgba[out_idx + 1] = 52;
                        rgba[out_idx + 2] = 18;
                    } else {
                        rgba[out_idx] = 249;
                        rgba[out_idx + 1] = 115;
                        rgba[out_idx + 2] = 22;
                    }
                }
            }
        }
    }

    // Crisp section boundary stroke along cut segments.
    for &(a, b) in &slice_segments {
        for s in 0..=16 {
            let t = s as f32 / 16.0;
            let dx = a[0] + (b[0] - a[0]) * t;
            let dy = a[1] + (b[1] - a[1]) * t;
            let rx = dx * cy_rot;
            let rz0 = dx * sy;
            let ry = dy * cp_rot - rz0 * sp;
            let rz = dy * sp + rz0 * cp_rot;
            let px = (cx + rx * scale).round() as i32;
            let py = (cy - ry * scale).round() as i32;
            if px >= 0 && px < vp_w as i32 && py >= 0 && py < vp_h as i32 {
                let z_idx = (py as usize) * vp_w + (px as usize);
                if rz >= zbuf[z_idx] - 5e-3 {
                    let out_idx = ((vp_y + py as usize) * stride_w + (vp_x + px as usize)) * 4;
                    rgba[out_idx] = 254;
                    rgba[out_idx + 1] = 215;
                    rgba[out_idx + 2] = 170;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_panel(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    center: [f32; 3],
    ground_y: f32,
    max_span: f32,
    yaw: f32,
    pitch: f32,
    vp_x: usize,
    vp_y: usize,
    vp_w: usize,
    vp_h: usize,
    stride_w: usize,
    rgba: &mut [u8],
) {
    let mut zbuf = vec![f32::NEG_INFINITY; vp_w * vp_h];
    render_panel_with_zbuf(
        positions,
        normals,
        colors,
        indices,
        center,
        ground_y,
        max_span,
        yaw,
        pitch,
        vp_x,
        vp_y,
        vp_w,
        vp_h,
        stride_w,
        rgba,
        &mut zbuf,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_panel_with_zbuf(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    center: [f32; 3],
    ground_y: f32,
    max_span: f32,
    yaw: f32,
    pitch: f32,
    vp_x: usize,
    vp_y: usize,
    vp_w: usize,
    vp_h: usize,
    stride_w: usize,
    rgba: &mut [u8],
    zbuf: &mut [f32],
) {
    let scale = (vp_w.min(vp_h) as f32) * 0.78 / max_span;
    let cx = vp_w as f32 * 0.5;
    let cy = vp_h as f32 * 0.52;

    let (sy, cy_rot) = yaw.sin_cos();
    let (sp, cp_rot) = pitch.sin_cos();

    let project_pt = |p: [f32; 3]| -> [f32; 3] {
        let dx = p[0] - center[0];
        let dy = p[1] - center[1];
        let dz = p[2] - center[2];
        // Rotate around Y by yaw, then around X by pitch
        let rx = dx * cy_rot - dz * sy;
        let rz0 = dx * sy + dz * cy_rot;
        let ry = dy * cp_rot - rz0 * sp;
        let rz = dy * sp + rz0 * cp_rot;
        [cx + rx * scale, cy - ry * scale, rz]
    };

    let rotate_norm = |n: [f32; 3]| -> [f32; 3] {
        let rx = n[0] * cy_rot - n[2] * sy;
        let rz0 = n[0] * sy + n[2] * cy_rot;
        let ry = n[1] * cp_rot - rz0 * sp;
        let rz = n[1] * sp + rz0 * cp_rot;
        [rx, ry, rz]
    };

    // Draw subtle ground shadow ellipse
    let g_pt = project_pt([center[0], ground_y, center[2]]);
    let gy_px = g_pt[1].round() as i32;
    let rx_shadow = (max_span * scale * 0.36) as i32;
    let ry_shadow = (max_span * scale * 0.06).max(4.0) as i32;
    if rx_shadow > 2 && ry_shadow > 1 {
        for dy in -ry_shadow..=ry_shadow {
            let py = gy_px + dy;
            if py < 0 || py >= vp_h as i32 {
                continue;
            }
            for dx in -rx_shadow..=rx_shadow {
                let px = (cx as i32) + dx;
                if px < 0 || px >= vp_w as i32 {
                    continue;
                }
                let r2 = (dx as f32 / rx_shadow as f32).powi(2)
                    + (dy as f32 / ry_shadow as f32).powi(2);
                if r2 <= 1.0 {
                    let shade = 1.0 - (1.0 - r2) * 0.42;
                    let idx = ((vp_y + py as usize) * stride_w + (vp_x + px as usize)) * 4;
                    rgba[idx] = (rgba[idx] as f32 * shade) as u8;
                    rgba[idx + 1] = (rgba[idx + 1] as f32 * shade) as u8;
                    rgba[idx + 2] = (rgba[idx + 2] as f32 * shade) as u8;
                }
            }
        }
    }

    // Two-pass rendering: Pass 0 = opaque (alpha >= 0.85), Pass 1 = translucent (0.05..0.85)
    for pass in 0..2 {
        for tri in indices.chunks_exact(3) {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;
            if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                continue;
            }
            let c0 = colors.get(i0).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]);
            let c1 = colors.get(i1).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]);
            let c2 = colors.get(i2).copied().unwrap_or([0.75, 0.75, 0.78, 1.0]);
            let alpha = (c0[3] + c1[3] + c2[3]) / 3.0;
            if alpha <= 0.05 {
                continue;
            }
            if (pass == 0 && alpha < 0.85) || (pass == 1 && alpha >= 0.85) {
                continue;
            }

            let v0 = project_pt(positions[i0]);
            let v1 = project_pt(positions[i1]);
            let v2 = project_pt(positions[i2]);

            let min_x = v0[0].min(v1[0]).min(v2[0]).floor().max(0.0) as i32;
            let max_x = v0[0]
                .max(v1[0])
                .max(v2[0])
                .ceil()
                .min((vp_w - 1) as f32) as i32;
            let min_y = v0[1].min(v1[1]).min(v2[1]).floor().max(0.0) as i32;
            let max_y = v0[1]
                .max(v1[1])
                .max(v2[1])
                .ceil()
                .min((vp_h - 1) as f32) as i32;
            if min_x > max_x || min_y > max_y {
                continue;
            }

            let area = (v1[0] - v0[0]) * (v2[1] - v0[1]) - (v1[1] - v0[1]) * (v2[0] - v0[0]);
            if area.abs() < 1e-3 {
                continue;
            }
            let inv_area = 1.0 / area;

            let n0 = rotate_norm(normals.get(i0).copied().unwrap_or([0.0, 1.0, 0.0]));
            let n1 = rotate_norm(normals.get(i1).copied().unwrap_or([0.0, 1.0, 0.0]));
            let n2 = rotate_norm(normals.get(i2).copied().unwrap_or([0.0, 1.0, 0.0]));

            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let pxf = px as f32 + 0.5;
                    let pyf = py as f32 + 0.5;
                    let w0 = ((v1[0] - pxf) * (v2[1] - pyf) - (v1[1] - pyf) * (v2[0] - pxf))
                        * inv_area;
                    let w1 = ((v2[0] - pxf) * (v0[1] - pyf) - (v2[1] - pyf) * (v0[0] - pxf))
                        * inv_area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }

                    let z = w0 * v0[2] + w1 * v1[2] + w2 * v2[2];
                    let z_idx = (py as usize) * vp_w + (px as usize);
                    if z < zbuf[z_idx] {
                        continue;
                    }
                    if pass == 0 {
                        zbuf[z_idx] = z;
                    }

                    let mut nx = w0 * n0[0] + w1 * n1[0] + w2 * n2[0];
                    let mut ny = w0 * n0[1] + w1 * n1[1] + w2 * n2[1];
                    let mut nz = w0 * n0[2] + w1 * n1[2] + w2 * n2[2];
                    let nlen = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
                    nx /= nlen;
                    ny /= nlen;
                    nz /= nlen;
                    if nz < 0.0 {
                        nx = -nx;
                        ny = -ny;
                        nz = -nz;
                    }

                    // Key light + warm fill + sky hemisphere + rim highlight
                    let key = (nx * 0.48 + ny * 0.62 + nz * 0.62).max(0.0);
                    let fill = (-nx * 0.45 + ny * 0.20 + nz * 0.55).max(0.0) * 0.32;
                    let hemi = 0.30 + 0.16 * (ny * 0.5 + 0.5);
                    let rim = (1.0 - nz).powi(3) * 0.22;
                    let spec = (nx * 0.25 + ny * 0.45 + nz * 0.85).max(0.0).powi(18) * 0.14;
                    let light = (hemi + key * 0.72 + fill + rim).min(1.38);

                    let cr =
                        ((w0 * c0[0] + w1 * c1[0] + w2 * c2[0]) * light + spec).clamp(0.0, 1.0);
                    let cg =
                        ((w0 * c0[1] + w1 * c1[1] + w2 * c2[1]) * light + spec).clamp(0.0, 1.0);
                    let cb =
                        ((w0 * c0[2] + w1 * c1[2] + w2 * c2[2]) * light + spec).clamp(0.0, 1.0);

                    let out_idx = ((vp_y + py as usize) * stride_w + (vp_x + px as usize)) * 4;
                    if pass == 0 {
                        rgba[out_idx] = (cr * 255.0) as u8;
                        rgba[out_idx + 1] = (cg * 255.0) as u8;
                        rgba[out_idx + 2] = (cb * 255.0) as u8;
                    } else {
                        let a = alpha.clamp(0.1, 0.85);
                        rgba[out_idx] =
                            ((cr * 255.0) * a + (rgba[out_idx] as f32) * (1.0 - a)) as u8;
                        rgba[out_idx + 1] =
                            ((cg * 255.0) * a + (rgba[out_idx + 1] as f32) * (1.0 - a)) as u8;
                        rgba[out_idx + 2] =
                            ((cb * 255.0) * a + (rgba[out_idx + 2] as f32) * (1.0 - a)) as u8;
                    }
                }
            }
        }
    }
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut buf = Vec::with_capacity((width * height * 2) as usize);
    {
        let mut encoder = Encoder::new(&mut buf, width, height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG header error: {e}"))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| format!("PNG write error: {e}"))?;
    }
    Ok(buf)
}

/// Renders a vector orthographic & anatomical callout blueprint SVG from a 3D mesh.
pub fn render_anatomical_blueprint_svg(
    title: &str,
    positions: &[[f32; 3]],
    colors: &[[f32; 4]],
    indices: &[u32],
    submesh_count: usize,
) -> Vec<u8> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in positions {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    if !min[0].is_finite() {
        min = [-0.5, 0.0, -0.5];
        max = [0.5, 1.0, 0.5];
    }
    let cz = (min[2] + max[2]) * 0.5;
    let cy = (min[1] + max[1]) * 0.5;
    let span = (max[2] - min[2]).max(max[1] - min[1]).max(0.2);
    let scale = 340.0 / span;

    let mut svg = String::with_capacity(64 * 1024);
    let _ = write!(
        &mut svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 460\" width=\"800\" height=\"460\">\
        <rect width=\"800\" height=\"460\" fill=\"#0b111e\"/>\
        <g stroke=\"#1e293b\" stroke-width=\"1\">"
    );
    for gx in (40..800).step_by(40) {
        let _ = write!(&mut svg, "<line x1=\"{gx}\" y1=\"40\" x2=\"{gx}\" y2=\"420\"/>");
    }
    for gy in (40..440).step_by(40) {
        let _ = write!(&mut svg, "<line x1=\"20\" y1=\"{gy}\" x2=\"780\" y2=\"420\"/>");
    }
    svg.push_str("</g>");

    // Collect depth-sorted triangles (subsampled if large so SVG stays fast & crisp)
    let tri_total = indices.len() / 3;
    let step = (tri_total / 900).max(1);
    let mut projected = Vec::with_capacity(tri_total / step + 1);
    for ti in (0..tri_total).step_by(step) {
        let i0 = indices[ti * 3] as usize;
        let i1 = indices[ti * 3 + 1] as usize;
        let i2 = indices[ti * 3 + 2] as usize;
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let c0 = colors.get(i0).copied().unwrap_or([0.6, 0.7, 0.8, 1.0]);
        if c0[3] <= 0.04 {
            continue;
        }
        let p0 = positions[i0];
        let p1 = positions[i1];
        let p2 = positions[i2];
        let depth = (p0[0] + p1[0] + p2[0]) / 3.0;
        projected.push((depth, p0, p1, p2, c0));
    }
    projected.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    svg.push_str("<g stroke=\"#38bdf8\" stroke-opacity=\"0.28\" stroke-width=\"0.55\">");
    for &(_, p0, p1, p2, col) in &projected {
        let x0 = 400.0 + (p0[2] - cz) * scale;
        let y0 = 240.0 - (p0[1] - cy) * scale;
        let x1 = 400.0 + (p1[2] - cz) * scale;
        let y1 = 240.0 - (p1[1] - cy) * scale;
        let x2 = 400.0 + (p2[2] - cz) * scale;
        let y2 = 240.0 - (p2[1] - cy) * scale;
        let r = (col[0].clamp(0.0, 1.0) * 255.0) as u8;
        let g = (col[1].clamp(0.0, 1.0) * 255.0) as u8;
        let b = (col[2].clamp(0.0, 1.0) * 255.0) as u8;
        let a = (col[3].clamp(0.15, 0.92)) * 0.82;
        let _ = write!(
            &mut svg,
            "<polygon points=\"{x0:.1},{y0:.1} {x1:.1},{y1:.1} {x2:.1},{y2:.1}\" fill=\"rgb({r},{g},{b})\" fill-opacity=\"{a:.2}\"/>"
        );
    }
    svg.push_str("</g>");

    let _ = write!(
        &mut svg,
        "<text x=\"24\" y=\"28\" fill=\"#38bdf8\" font-family=\"monospace\" font-size=\"13\" font-weight=\"bold\">SYNTH 10D MANIFOLD BLUEPRINT // {}</text>\
        <text x=\"24\" y=\"444\" fill=\"#94a3b8\" font-family=\"monospace\" font-size=\"11\">Vertices: {} | Triangles: {} | Submeshes: {} | Span: {:.2}m x {:.2}m x {:.2}m</text>\
        </svg>",
        title,
        positions.len(),
        tri_total,
        submesh_count,
        max[0] - min[0],
        max[1] - min[1],
        max[2] - min[2],
    );
    svg.into_bytes()
}

// ─────────────────────────────────────────────────────────────────────────────
// BVH Hidden-Line-Removed (HLR) Orthographic Blueprint SVG Projector
// ─────────────────────────────────────────────────────────────────────────────

const MAX_HLR_VERTICES: usize = 200_000;
const MAX_HLR_TRIANGLES: usize = 400_000;
const MAX_HLR_BYTES: usize = 128 * 1024 * 1024;
const HLR_SHARP_COS: f64 = 0.951_056_516_295_153_6; // cos(18 deg)
const HLR_FLAT_GUARD_COS: f64 = 0.999_847_695_156_391_3; // cos(1 deg)

type Vec3f = [f64; 3];

#[inline]
fn v3_sub(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn v3_add(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn v3_scale(a: Vec3f, s: f64) -> Vec3f {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn v3_dot(a: Vec3f, b: Vec3f) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn v3_cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn v3_norm(a: Vec3f) -> Option<Vec3f> {
    let l2 = v3_dot(a, a);
    if l2 <= 1e-24 || !l2.is_finite() {
        return None;
    }
    let inv = 1.0 / l2.sqrt();
    Some([a[0] * inv, a[1] * inv, a[2] * inv])
}

#[derive(Clone, Copy)]
struct HlrBox {
    min: Vec3f,
    max: Vec3f,
}

impl HlrBox {
    fn empty() -> Self {
        Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        }
    }

    fn from_tri(a: Vec3f, b: Vec3f, c: Vec3f) -> Self {
        Self {
            min: [
                a[0].min(b[0]).min(c[0]),
                a[1].min(b[1]).min(c[1]),
                a[2].min(b[2]).min(c[2]),
            ],
            max: [
                a[0].max(b[0]).max(c[0]),
                a[1].max(b[1]).max(c[1]),
                a[2].max(b[2]).max(c[2]),
            ],
        }
    }

    fn union(&self, other: &Self) -> Self {
        Self {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    #[inline]
    fn hit_ray_forward(&self, orig: Vec3f, inv_dir: Vec3f, pad: f64) -> bool {
        let mut tmin = 0.0f64;
        let mut tmax = f64::INFINITY;
        for k in 0..3 {
            let bmin = self.min[k] - pad;
            let bmax = self.max[k] + pad;
            if inv_dir[k].abs() > 1e15 {
                if orig[k] < bmin || orig[k] > bmax {
                    return false;
                }
            } else {
                let t1 = (bmin - orig[k]) * inv_dir[k];
                let t2 = (bmax - orig[k]) * inv_dir[k];
                let lo = t1.min(t2);
                let hi = t1.max(t2);
                tmin = tmin.max(lo);
                tmax = tmax.min(hi);
                if tmax < tmin {
                    return false;
                }
            }
        }
        tmax >= 0.0
    }
}

struct HlrBvhNode {
    bounds: HlrBox,
    left: usize,
    right: usize,
    start: usize,
    len: usize,
}

struct HlrBvh {
    nodes: Vec<HlrBvhNode>,
    tri_order: Vec<usize>,
    tri_pts: Vec<[Vec3f; 3]>,
}

impl HlrBvh {
    fn build(points: &[Vec3f], triangles: &[[u32; 3]]) -> Self {
        let mut tri_pts = Vec::with_capacity(triangles.len());
        let mut boxes = Vec::with_capacity(triangles.len());
        let mut centroids = Vec::with_capacity(triangles.len());
        let mut order = Vec::with_capacity(triangles.len());

        for (ti, tri) in triangles.iter().enumerate() {
            let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if i0 >= points.len() || i1 >= points.len() || i2 >= points.len() {
                tri_pts.push([[0.0; 3]; 3]);
                boxes.push(HlrBox::empty());
                centroids.push([0.0; 3]);
                continue;
            }
            let a = points[i0];
            let b = points[i1];
            let c = points[i2];
            tri_pts.push([a, b, c]);
            boxes.push(HlrBox::from_tri(a, b, c));
            centroids.push([
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ]);
            order.push(ti);
        }

        let mut nodes = Vec::with_capacity(order.len().max(1) * 2);
        if !order.is_empty() {
            let order_len = order.len();
            Self::build_node(&mut nodes, &mut order, &boxes, &centroids, 0, order_len);
        }
        Self {
            nodes,
            tri_order: order,
            tri_pts,
        }
    }

    fn build_node(
        nodes: &mut Vec<HlrBvhNode>,
        order: &mut [usize],
        boxes: &[HlrBox],
        centroids: &[Vec3f],
        start: usize,
        end: usize,
    ) -> usize {
        let idx = nodes.len();
        nodes.push(HlrBvhNode {
            bounds: HlrBox::empty(),
            left: 0,
            right: 0,
            start,
            len: end - start,
        });

        let mut b = HlrBox::empty();
        let mut cmin = [f64::INFINITY; 3];
        let mut cmax = [f64::NEG_INFINITY; 3];
        for &ti in &order[start..end] {
            b = b.union(&boxes[ti]);
            let c = centroids[ti];
            for k in 0..3 {
                cmin[k] = cmin[k].min(c[k]);
                cmax[k] = cmax[k].max(c[k]);
            }
        }
        nodes[idx].bounds = b;

        let count = end - start;
        if count <= 4 {
            return idx;
        }
        let ex = cmax[0] - cmin[0];
        let ey = cmax[1] - cmin[1];
        let ez = cmax[2] - cmin[2];
        let axis = if ex >= ey && ex >= ez {
            0
        } else if ey >= ez {
            1
        } else {
            2
        };
        if (cmax[axis] - cmin[axis]) <= 1e-12 {
            return idx;
        }
        let mid = count / 2;
        order[start..end].select_nth_unstable_by(mid, |&a, &b_ti| {
            centroids[a][axis]
                .partial_cmp(&centroids[b_ti][axis])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let split = start + mid;
        let left = Self::build_node(nodes, order, boxes, centroids, start, split);
        let right = Self::build_node(nodes, order, boxes, centroids, split, end);
        nodes[idx].left = left;
        nodes[idx].right = right;
        nodes[idx].len = 0;
        idx
    }

    fn ray_occluded(
        &self,
        orig: Vec3f,
        dir: Vec3f,
        exclude_a: usize,
        exclude_b: Option<usize>,
        extra_exclude: &[usize],
        pad: f64,
    ) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let inv_dir = [
            if dir[0].abs() > 1e-16 { 1.0 / dir[0] } else { 1e16 },
            if dir[1].abs() > 1e-16 { 1.0 / dir[1] } else { 1e16 },
            if dir[2].abs() > 1e-16 { 1.0 / dir[2] } else { 1e16 },
        ];
        let mut stack = [0usize; 64];
        let mut sp = 0usize;
        stack[sp] = 0;
        sp += 1;

        while sp > 0 {
            sp -= 1;
            let n = &self.nodes[stack[sp]];
            if !n.bounds.hit_ray_forward(orig, inv_dir, pad) {
                continue;
            }
            if n.len > 0 {
                for &ti in &self.tri_order[n.start..n.start + n.len] {
                    if ti == exclude_a || exclude_b == Some(ti) || extra_exclude.contains(&ti) {
                        continue;
                    }
                    let [v0, v1, v2] = self.tri_pts[ti];
                    if ray_hits_triangle_forward(orig, dir, v0, v1, v2) {
                        return true;
                    }
                }
            } else if sp + 2 <= stack.len() {
                stack[sp] = n.right;
                stack[sp + 1] = n.left;
                sp += 2;
            }
        }
        false
    }
}

#[inline]
fn ray_hits_triangle_forward(orig: Vec3f, dir: Vec3f, v0: Vec3f, v1: Vec3f, v2: Vec3f) -> bool {
    let e1 = v3_sub(v1, v0);
    let e2 = v3_sub(v2, v0);
    let pvec = v3_cross(dir, e2);
    let det = v3_dot(e1, pvec);
    if det.abs() < 1e-11 {
        return false;
    }
    let inv_det = 1.0 / det;
    let tvec = v3_sub(orig, v0);
    let u = v3_dot(tvec, pvec) * inv_det;
    if !(-1e-5..=1.0 + 1e-5).contains(&u) {
        return false;
    }
    let qvec = v3_cross(tvec, e1);
    let v = v3_dot(dir, qvec) * inv_det;
    if v < -1e-5 || (u + v) > 1.0 + 1e-5 {
        return false;
    }
    let t = v3_dot(e2, qvec) * inv_det;
    t > 0.0
}

#[derive(Clone, Copy)]
struct HlrViewSpec {
    label: &'static str,
    right: Vec3f,
    up: Vec3f,
    view_dir: Vec3f,
    is_iso: bool,
}

fn resolve_hlr_view(name: &str) -> Result<HlrViewSpec, String> {
    match name.to_ascii_lowercase().as_str() {
        "front" => Ok(HlrViewSpec {
            label: "FRONT (+Z)",
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            view_dir: [0.0, 0.0, 1.0],
            is_iso: false,
        }),
        "back" => Ok(HlrViewSpec {
            label: "BACK (-Z)",
            right: [-1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            view_dir: [0.0, 0.0, -1.0],
            is_iso: false,
        }),
        "right" => Ok(HlrViewSpec {
            label: "RIGHT (+X)",
            right: [0.0, 0.0, -1.0],
            up: [0.0, 1.0, 0.0],
            view_dir: [1.0, 0.0, 0.0],
            is_iso: false,
        }),
        "left" => Ok(HlrViewSpec {
            label: "LEFT (-X)",
            right: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            view_dir: [-1.0, 0.0, 0.0],
            is_iso: false,
        }),
        "top" => Ok(HlrViewSpec {
            label: "TOP (+Y)",
            right: [1.0, 0.0, 0.0],
            up: [0.0, 0.0, -1.0],
            view_dir: [0.0, 1.0, 0.0],
            is_iso: false,
        }),
        "bottom" => Ok(HlrViewSpec {
            label: "BOTTOM (-Y)",
            right: [1.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            view_dir: [0.0, -1.0, 0.0],
            is_iso: false,
        }),
        "iso" | "isometric" | "3/4" => {
            let view_dir = v3_norm([1.0, 0.72, 1.0]).expect("unit isometric dir");
            let world_up = [0.0, 1.0, 0.0];
            let right = v3_norm(v3_cross(world_up, view_dir)).expect("iso right");
            let up = v3_norm(v3_cross(view_dir, right)).expect("iso up");
            Ok(HlrViewSpec {
                label: "ISOMETRIC (3/4)",
                right,
                up,
                view_dir,
                is_iso: true,
            })
        }
        other => Err(format!(
            "Unsupported HLR view '{other}'; expected front, back, right, left, top, bottom, or iso"
        )),
    }
}

struct HlrEdge {
    a: Vec3f,
    b: Vec3f,
    f0: usize,
    f1: Option<usize>,
    is_sharp_or_boundary: bool,
    extra_faces: Vec<usize>,
}

fn extract_hlr_topology_edges(
    points: &[Vec3f],
    triangles: &[[u32; 3]],
    tri_normals: &[Option<Vec3f>],
    max_span: f64,
) -> Vec<HlrEdge> {
    let qstep = (max_span * 1e-5).max(1e-8);
    let quant = |p: Vec3f| -> [i64; 3] {
        [
            (p[0] / qstep).round() as i64,
            (p[1] / qstep).round() as i64,
            (p[2] / qstep).round() as i64,
        ]
    };

    let mut weld_map: BTreeMap<[i64; 3], u32> = BTreeMap::new();
    let mut vertex_weld = Vec::with_capacity(points.len());
    for &p in points {
        let k = quant(p);
        let next_id = weld_map.len() as u32;
        let id = *weld_map.entry(k).or_insert(next_id);
        vertex_weld.push(id);
    }

    let mut edges_map: BTreeMap<(u32, u32), HlrEdge> = BTreeMap::new();
    for (ti, tri) in triangles.iter().enumerate() {
        if tri_normals[ti].is_none() {
            continue;
        }
        let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if i0 >= points.len() || i1 >= points.len() || i2 >= points.len() {
            continue;
        }
        let idx = [i0, i1, i2];
        for k in 0..3 {
            let ia = idx[k];
            let ib = idx[(k + 1) % 3];
            let wa = vertex_weld[ia];
            let wb = vertex_weld[ib];
            if wa == wb {
                continue;
            }
            let key = if wa < wb { (wa, wb) } else { (wb, wa) };
            let (pa, pb) = if wa < wb {
                (points[ia], points[ib])
            } else {
                (points[ib], points[ia])
            };
            edges_map
                .entry(key)
                .and_modify(|e| {
                    if e.f1.is_none() {
                        e.f1 = Some(ti);
                    } else {
                        e.extra_faces.push(ti);
                    }
                })
                .or_insert_with(|| HlrEdge {
                    a: pa,
                    b: pb,
                    f0: ti,
                    f1: None,
                    is_sharp_or_boundary: false,
                    extra_faces: Vec::new(),
                });
        }
    }

    let mut edges: Vec<HlrEdge> = edges_map.into_values().collect();
    for e in &mut edges {
        if e.f1.is_none() || !e.extra_faces.is_empty() {
            e.is_sharp_or_boundary = true;
        } else if let (Some(n0), Some(n1)) = (tri_normals[e.f0], tri_normals[e.f1.unwrap()]) {
            e.is_sharp_or_boundary = v3_dot(n0, n1) < HLR_SHARP_COS;
        }
    }
    edges
}

fn edge_is_feature_in_view(edge: &HlrEdge, view: HlrViewSpec, tri_normals: &[Option<Vec3f>]) -> bool {
    if edge.is_sharp_or_boundary {
        return true;
    }
    let Some(f1) = edge.f1 else {
        return true;
    };
    let (Some(n0), Some(n1)) = (tri_normals[edge.f0], tri_normals[f1]) else {
        return false;
    };
    // Suppress coplanar quad diagonals strictly: dihedral must exceed 1 deg before silhouette check.
    if v3_dot(n0, n1) >= HLR_FLAT_GUARD_COS {
        return false;
    }
    let d0 = v3_dot(n0, view.view_dir);
    let d1 = v3_dot(n1, view.view_dir);
    (d0 >= -1e-4 && d1 < -1e-4) || (d1 >= -1e-4 && d0 < -1e-4)
}

fn point_visible_in_hlr(
    bvh: &HlrBvh,
    edge: &HlrEdge,
    t: f64,
    view: HlrViewSpec,
    ray_eps: f64,
) -> bool {
    let q = [
        edge.a[0] + (edge.b[0] - edge.a[0]) * t,
        edge.a[1] + (edge.b[1] - edge.a[1]) * t,
        edge.a[2] + (edge.b[2] - edge.a[2]) * t,
    ];
    let orig = v3_add(q, v3_scale(view.view_dir, ray_eps));
    !bvh.ray_occluded(
        orig,
        view.view_dir,
        edge.f0,
        edge.f1,
        &edge.extra_faces,
        ray_eps * 0.1,
    )
}

fn eval_edge_hlr_spans(
    bvh: &HlrBvh,
    edge: &HlrEdge,
    view: HlrViewSpec,
    tri_normals: &[Option<Vec3f>],
    ray_eps: f64,
) -> Vec<(f64, f64, bool)> {
    // Closed edge with both faces strictly away from viewer is always occluded.
    if edge.extra_faces.is_empty() {
        if let Some(f1) = edge.f1 {
            if let (Some(n0), Some(n1)) = (tri_normals[edge.f0], tri_normals[f1]) {
                if v3_dot(n0, view.view_dir) < -1e-3 && v3_dot(n1, view.view_dir) < -1e-3 {
                    return vec![(0.0, 1.0, false)];
                }
            }
        }
    }

    const SAMPLES: usize = 16;
    let mut intervals = Vec::with_capacity(SAMPLES * 2);

    let vis0 = point_visible_in_hlr(bvh, edge, 0.5 / SAMPLES as f64, view, ray_eps);
    let mut prev_t0 = 0.0f64;
    let mut prev_vis = vis0;

    fn split_transition(
        bvh: &HlrBvh,
        edge: &HlrEdge,
        view: HlrViewSpec,
        ray_eps: f64,
        t_lo: f64,
        v_lo: bool,
        t_hi: f64,
        v_hi: bool,
        depth: u8,
        out: &mut Vec<(f64, f64, bool)>,
    ) {
        if v_lo == v_hi || depth == 0 {
            out.push((t_lo, t_hi, v_lo));
            return;
        }
        let t_mid = 0.5 * (t_lo + t_hi);
        let v_mid = point_visible_in_hlr(bvh, edge, t_mid, view, ray_eps);
        split_transition(bvh, edge, view, ray_eps, t_lo, v_lo, t_mid, v_mid, depth - 1, out);
        split_transition(bvh, edge, view, ray_eps, t_mid, v_mid, t_hi, v_hi, depth - 1, out);
    }

    for i in 1..SAMPLES {
        let t_prev_mid = (i as f64 - 0.5) / SAMPLES as f64;
        let t_cur_mid = (i as f64 + 0.5) / SAMPLES as f64;
        let v_cur = point_visible_in_hlr(bvh, edge, t_cur_mid, view, ray_eps);
        if v_cur != prev_vis {
            split_transition(
                bvh,
                edge,
                view,
                ray_eps,
                t_prev_mid,
                prev_vis,
                t_cur_mid,
                v_cur,
                5,
                &mut intervals,
            );
        } else {
            intervals.push((prev_t0, t_cur_mid, prev_vis));
        }
        prev_t0 = t_cur_mid;
        prev_vis = v_cur;
    }
    intervals.push((prev_t0, 1.0, prev_vis));

    // Coalesce contiguous equal-visibility intervals cleanly.
    let mut merged: Vec<(f64, f64, bool)> = Vec::with_capacity(intervals.len());
    for (a, b, vis) in intervals {
        if b <= a + 1e-7 {
            continue;
        }
        if let Some(last) = merged.last_mut() {
            if last.2 == vis && (a - last.1).abs() < 1e-6 {
                last.1 = b;
                continue;
            }
        }
        merged.push((a, b, vis));
    }
    merged
}

fn format_hlr_dim(val: f64, unit_label: &str) -> String {
    let rounded = if val.abs() < 1e-9 { 0.0 } else { val };
    format!("{rounded:.2} {unit_label}")
}

fn escape_svg_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn emit_horizontal_dim_leader(
    svg: &mut String,
    x0: f64,
    x1: f64,
    y_part_edge: f64,
    y_bar: f64,
    label: &str,
    text_above: bool,
) {
    let (xa, xb) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    if xb - xa < 6.0 {
        return;
    }
    let ext_sign = if y_bar > y_part_edge { 1.0 } else { -1.0 };
    let y_ext_start = y_part_edge + ext_sign * 4.0;
    let y_ext_end = y_bar + ext_sign * 6.0;
    let _ = write!(
        svg,
        "<line class=\"dim-ext\" x1=\"{xa:.1}\" y1=\"{y_ext_start:.1}\" x2=\"{xa:.1}\" y2=\"{y_ext_end:.1}\"/>\
         <line class=\"dim-ext\" x1=\"{xb:.1}\" y1=\"{y_ext_start:.1}\" x2=\"{xb:.1}\" y2=\"{y_ext_end:.1}\"/>\
         <line class=\"dim-leader\" x1=\"{xa:.1}\" y1=\"{y_bar:.1}\" x2=\"{xb:.1}\" y2=\"{y_bar:.1}\"/>\
         <polygon class=\"dim-arrow\" points=\"{xa:.1},{y_bar:.1} {ax0:.1},{ay0:.1} {ax0:.1},{ay1:.1}\"/>\
         <polygon class=\"dim-arrow\" points=\"{xb:.1},{y_bar:.1} {bx0:.1},{ay0:.1} {bx0:.1},{ay1:.1}\"/>\
         <text class=\"dim-text\" x=\"{mx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\">{lbl}</text>",
        ax0 = xa + 5.5,
        bx0 = xb - 5.5,
        ay0 = y_bar - 2.4,
        ay1 = y_bar + 2.4,
        mx = 0.5 * (xa + xb),
        ty = if text_above { y_bar - 4.5 } else { y_bar + 12.0 },
        lbl = label,
    );
}

fn emit_vertical_dim_leader(
    svg: &mut String,
    y_bottom_px: f64,
    y_top_px: f64,
    x_part_edge: f64,
    x_bar: f64,
    label: &str,
    label_right: bool,
) {
    let (yt, yb) = if y_top_px <= y_bottom_px {
        (y_top_px, y_bottom_px)
    } else {
        (y_bottom_px, y_top_px)
    };
    if yb - yt < 6.0 {
        return;
    }
    let ext_sign = if x_bar > x_part_edge { 1.0 } else { -1.0 };
    let x_ext_start = x_part_edge + ext_sign * 4.0;
    let x_ext_end = x_bar + ext_sign * 6.0;
    let anchor = if label_right { "start" } else { "end" };
    let tx = if label_right { x_bar + 5.0 } else { x_bar - 5.0 };
    let my = 0.5 * (yt + yb) + 3.5;
    let _ = write!(
        svg,
        "<line class=\"dim-ext\" x1=\"{x_ext_start:.1}\" y1=\"{yt:.1}\" x2=\"{x_ext_end:.1}\" y2=\"{yt:.1}\"/>\
         <line class=\"dim-ext\" x1=\"{x_ext_start:.1}\" y1=\"{yb:.1}\" x2=\"{x_ext_end:.1}\" y2=\"{yb:.1}\"/>\
         <line class=\"dim-leader\" x1=\"{x_bar:.1}\" y1=\"{yt:.1}\" x2=\"{x_bar:.1}\" y2=\"{yb:.1}\"/>\
         <polygon class=\"dim-arrow\" points=\"{x_bar:.1},{yt:.1} {ax0:.1},{ty0:.1} {ax1:.1},{ty0:.1}\"/>\
         <polygon class=\"dim-arrow\" points=\"{x_bar:.1},{yb:.1} {ax0:.1},{by0:.1} {ax1:.1},{by0:.1}\"/>\
         <text class=\"dim-text\" x=\"{tx:.1}\" y=\"{my:.1}\" text-anchor=\"{anchor}\">{label}</text>",
        ax0 = x_bar - 2.4,
        ax1 = x_bar + 2.4,
        ty0 = yt + 5.5,
        by0 = yb - 5.5,
    );
}

fn cluster_interior_stops(mut vals: Vec<f64>, min_v: f64, max_v: f64) -> Vec<f64> {
    let span = max_v - min_v;
    if span <= 1e-8 {
        return Vec::new();
    }
    let margin = span * 0.02;
    let merge_tol = span * 0.015;
    vals.retain(|&v| v > min_v + margin && v < max_v - margin);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<f64> = Vec::new();
    for v in vals {
        if let Some(&last) = out.last() {
            if (v - last).abs() <= merge_tol {
                continue;
            }
        }
        out.push(v);
        if out.len() >= 3 {
            break;
        }
    }
    out
}

fn extract_hlr_input_mesh(host: &mut AssetHost<'_>, args: &Args) -> Result<(Mesh, usize), String> {
    let provided = [args.get("mesh"), args.get("source_10d"), args.get("source")]
        .into_iter()
        .flatten()
        .count();
    if provided != 1 {
        return Err("Supply exactly one of mesh, source_10d, or source".into());
    }
    if let Some(handle) = args.get("mesh") {
        if let Ok(TypedArtifact::AttributedMesh(am)) = host.workspace.typed(handle) {
            return Ok((am.surface.mesh.clone(), am.surface.submeshes.len().max(1)));
        }
        if let Ok(Artifact::Mesh(m)) = host.workspace.get(handle) {
            return Ok((m.clone(), 1));
        }
        return Err("mesh requires a workspace mesh or attributed_mesh handle".into());
    }
    let src_val = args
        .get("source_10d")
        .or_else(|| args.get("source"))
        .ok_or("Missing source_10d")?;
    let (bytes, kind) = match src_val {
        Value::String(key) => {
            let res = host
                .inputs
                .iter()
                .find(|r| &r.key == key)
                .ok_or_else(|| format!("Unknown retained input resource: {key}"))?;
            (res.bytes.clone(), res.kind.clone())
        }
        _ => {
            let res = host.workspace.encoded(src_val)?;
            (res.bytes.clone(), res.kind.clone())
        }
    };
    let byte_cap = host.limits.resource_bytes.min(MAX_HLR_BYTES);
    if (kind != "10d" && !bytes.starts_with(b"10D")) || bytes.len() > byte_cap {
        return Err("HLR projector source must be a valid .10d resource within workspace byte budget".into());
    }
    ten::integrity::check_whole_file_crc32c(&bytes).map_err(|e| e.to_string())?;
    let mesh = qualia_core_db::render::compile_10d::decode_10d_mesh(&bytes)
        .map_err(|e| format!("Failed decoding .10d mesh for HLR blueprint: {e:?}"))?;
    Ok((mesh, 1))
}

impl AssetHost<'_> {
    /// Projects a 3D mesh or `.10d` asset onto a multi-view orthographic Hidden-Line-Removed (HLR)
    /// engineering blueprint SVG using BVH ray occlusion and automatic bounding/feature dimension leaders.
    pub(crate) fn project_hlr_blueprint_svg(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "source_10d",
                "source",
                "views",
                "title",
                "unit_scale",
                "unit_label",
                "show_hidden_lines",
                "width",
                "height",
            ],
        )?;
        let (mesh, submesh_count) = extract_hlr_input_mesh(self, args)?;
        if mesh.positions.is_empty()
            || mesh.triangles.is_empty()
            || mesh.positions.len() > MAX_HLR_VERTICES
            || mesh.triangles.len() > MAX_HLR_TRIANGLES
        {
            return Err(format!(
                "HLR projector admits non-empty meshes up to {MAX_HLR_VERTICES} vertices and {MAX_HLR_TRIANGLES} triangles"
            ));
        }
        let unit_scale = number(args, "unit_scale", 1.0)?;
        if unit_scale <= 0.0 {
            return Err("unit_scale must be > 0".into());
        }
        let unit_label = args
            .get("unit_label")
            .map(text)
            .transpose()?
            .unwrap_or("m");
        let title = args
            .get("title")
            .map(text)
            .transpose()?
            .unwrap_or("HLR ORTHOGRAPHIC BLUEPRINT");
        let show_hidden_lines = boolean(args, "show_hidden_lines", true)?;
        let width = count(args, "width", 1200, 4096)?;
        let height = count(args, "height", 900, 4096)?;
        if width < 400 || height < 320 {
            return Err("HLR SVG width >= 400 and height >= 320 required".into());
        }

        let view_specs: Vec<HlrViewSpec> = if let Some(vlist) = args.get("views") {
            let items = crate::list(vlist)?;
            if items.is_empty() || items.len() > 6 {
                return Err("views must contain 1..=6 orthographic view names".into());
            }
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(resolve_hlr_view(text(item)?)?);
            }
            out
        } else {
            vec![
                resolve_hlr_view("top")?,
                resolve_hlr_view("iso")?,
                resolve_hlr_view("front")?,
                resolve_hlr_view("right")?,
            ]
        };

        let n_tris = mesh.triangles.len().max(2);
        let log_n = (n_tris as f64).log2().ceil() as usize;
        self.charge(
            n_tris.saturating_mul(log_n).saturating_mul(4).saturating_add(4096),
            mesh.triangles.len().saturating_mul(96).saturating_add(32768),
        )?;

        let points: Vec<Vec3f> = mesh
            .positions
            .iter()
            .map(|p| [p[0] as f64, p[1] as f64, p[2] as f64])
            .collect();
        let mut bbox_min = [f64::INFINITY; 3];
        let mut bbox_max = [f64::NEG_INFINITY; 3];
        for &p in &points {
            for k in 0..3 {
                if !p[k].is_finite() {
                    return Err("Mesh contains non-finite coordinate".into());
                }
                bbox_min[k] = bbox_min[k].min(p[k]);
                bbox_max[k] = bbox_max[k].max(p[k]);
            }
        }
        let max_span = (bbox_max[0] - bbox_min[0])
            .max(bbox_max[1] - bbox_min[1])
            .max(bbox_max[2] - bbox_min[2])
            .max(1e-6);
        let ray_eps = (max_span * 4e-4).max(1e-7);

        let mut tri_normals = Vec::with_capacity(mesh.triangles.len());
        for tri in &mesh.triangles {
            let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if i0 >= points.len() || i1 >= points.len() || i2 >= points.len() {
                tri_normals.push(None);
                continue;
            }
            let e1 = v3_sub(points[i1], points[i0]);
            let e2 = v3_sub(points[i2], points[i0]);
            tri_normals.push(v3_norm(v3_cross(e1, e2)));
        }

        let bvh = HlrBvh::build(&points, &mesh.triangles);
        let edges = extract_hlr_topology_edges(&points, &mesh.triangles, &tri_normals, max_span);
        self.charge(edges.len().saturating_mul(16).saturating_add(1024), 0)?;

        let cols = if view_specs.len() == 1 {
            1
        } else if view_specs.len() <= 4 {
            2
        } else {
            3
        };
        let rows = view_specs.len().div_ceil(cols);
        let header_h = 44.0;
        let footer_h = 26.0;
        let grid_w = (width as f64) / (cols as f64);
        let grid_h = ((height as f64) - header_h - footer_h) / (rows as f64);

        let mut svg = String::with_capacity(64 * 1024);
        let esc_title = escape_svg_text(title);
        let esc_unit = escape_svg_text(unit_label);
        let _ = write!(
            &mut svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\">\
             <style>\
               .hlr-vis {{ stroke: #f8fafc; stroke-width: 1.4; stroke-linecap: round; fill: none; }}\
               .hlr-hid {{ stroke: #64748b; stroke-width: 0.85; stroke-dasharray: 4,3; stroke-linecap: round; fill: none; }}\
               .dim-leader {{ stroke: #38bdf8; stroke-width: 0.9; fill: none; }}\
               .dim-ext {{ stroke: #38bdf8; stroke-width: 0.65; stroke-opacity: 0.72; fill: none; }}\
               .dim-arrow {{ fill: #38bdf8; }}\
               .dim-text {{ fill: #7dd3fc; font-family: monospace; font-size: 10px; }}\
               .view-title {{ fill: #38bdf8; font-family: monospace; font-size: 11px; font-weight: bold; }}\
             </style>\
             <rect width=\"{width}\" height=\"{height}\" fill=\"#0b111e\"/>\
             <g stroke=\"#172236\" stroke-width=\"1\">"
        );
        for gx in (40..width).step_by(40) {
            let _ = write!(&mut svg, "<line x1=\"{gx}\" y1=\"44\" x2=\"{gx}\" y2=\"{}\"/>", height - 26);
        }
        for gy in (44..(height - 26)).step_by(40) {
            let _ = write!(&mut svg, "<line x1=\"0\" y1=\"{gy}\" x2=\"{width}\" y2=\"{gy}\"/>");
        }
        let _ = write!(
            &mut svg,
            "</g><text x=\"18\" y=\"28\" fill=\"#e2e8f0\" font-family=\"monospace\" font-size=\"14\" font-weight=\"bold\">SYNTH HLR ENGINEERING BLUEPRINT // {esc_title}</text>"
        );

        let mut visible_span_count = 0usize;
        let mut hidden_span_count = 0usize;
        let mut dimension_count = 0usize;

        for (v_idx, &view) in view_specs.iter().enumerate() {
            let col = v_idx % cols;
            let row = v_idx / cols;
            let vx0 = (col as f64) * grid_w;
            let vy0 = header_h + (row as f64) * grid_h;

            let _ = write!(
                &mut svg,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#1e293b\" stroke-width=\"1.2\"/>\
                 <text class=\"view-title\" x=\"{:.1}\" y=\"{:.1}\">{}</text>",
                vx0 + 2.0,
                vy0 + 2.0,
                grid_w - 4.0,
                grid_h - 4.0,
                vx0 + 12.0,
                vy0 + 20.0,
                view.label
            );

            // Compute projected 2D bounds over all mesh vertices in this view's (right, up) plane.
            let mut min_u = f64::INFINITY;
            let mut max_u = f64::NEG_INFINITY;
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            for &p in &points {
                let u = v3_dot(p, view.right);
                let v = v3_dot(p, view.up);
                min_u = min_u.min(u);
                max_u = max_u.max(u);
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
            let span_u = (max_u - min_u).max(1e-6);
            let span_v = (max_v - min_v).max(1e-6);
            let cu = 0.5 * (min_u + max_u);
            let cv = 0.5 * (min_v + max_v);

            // Reserve generous drafting margins for top/left feature steps & bottom/right bounding leaders.
            let draw_w = (grid_w - 132.0).max(40.0);
            let draw_h = (grid_h - 118.0).max(40.0);
            let scale = (draw_w / span_u).min(draw_h / span_v);
            let cx_px = vx0 + grid_w * 0.5;
            let cy_px = vy0 + 52.0 + draw_h * 0.5;
            let to_px = |p: Vec3f| -> (f64, f64, f64, f64) {
                let u = v3_dot(p, view.right);
                let v = v3_dot(p, view.up);
                (u, v, cx_px + (u - cu) * scale, cy_px - (v - cv) * scale)
            };

            let mut visible_lines: Vec<(f64, f64, f64, f64)> = Vec::new();
            let mut hidden_lines: Vec<(f64, f64, f64, f64)> = Vec::new();
            let mut vis_dedup = std::collections::BTreeSet::<[i64; 4]>::new();
            let mut hid_dedup = std::collections::BTreeSet::<[i64; 4]>::new();
            let mut u_stops_world: Vec<f64> = Vec::new();
            let mut v_stops_world: Vec<f64> = Vec::new();
            let mut oblique_centers: Vec<(f64, f64, f64)> = Vec::new();

            for edge in &edges {
                if !edge_is_feature_in_view(edge, view, &tri_normals) {
                    continue;
                }
                let (ua, va, xa_full, ya_full) = to_px(edge.a);
                let (ub, vb, xb_full, yb_full) = to_px(edge.b);
                if (xb_full - xa_full).hypot(yb_full - ya_full) < 0.75 {
                    continue;
                }

                if !view.is_iso && edge.is_sharp_or_boundary {
                    if (ua - ub).abs() < span_u * 1e-3 && (va - vb).abs() > span_v * 0.02 {
                        u_stops_world.push(0.5 * (ua + ub));
                    } else if (va - vb).abs() < span_v * 1e-3 && (ua - ub).abs() > span_u * 0.02 {
                        v_stops_world.push(0.5 * (va + vb));
                    } else {
                        let um = 0.5 * (ua + ub);
                        let vm = 0.5 * (va + vb);
                        let len2d = (ua - ub).hypot(va - vb);
                        if um > min_u + span_u * 0.04
                            && um < max_u - span_u * 0.04
                            && vm > min_v + span_v * 0.04
                            && vm < max_v - span_v * 0.04
                        {
                            oblique_centers.push((um, vm, len2d));
                        }
                    }
                }

                let spans = eval_edge_hlr_spans(&bvh, edge, view, &tri_normals, ray_eps);
                for (t0, t1, is_vis) in spans {
                    let x0 = xa_full + (xb_full - xa_full) * t0;
                    let y0 = ya_full + (yb_full - ya_full) * t0;
                    let x1 = xa_full + (xb_full - xa_full) * t1;
                    let y1 = ya_full + (yb_full - ya_full) * t1;
                    if (x1 - x0).hypot(y1 - y0) < 0.75 {
                        continue;
                    }
                    let q0 = [(x0 * 10.0).round() as i64, (y0 * 10.0).round() as i64];
                    let q1 = [(x1 * 10.0).round() as i64, (y1 * 10.0).round() as i64];
                    let dkey = if q0 <= q1 {
                        [q0[0], q0[1], q1[0], q1[1]]
                    } else {
                        [q1[0], q1[1], q0[0], q0[1]]
                    };
                    if is_vis {
                        if vis_dedup.insert(dkey) {
                            visible_lines.push((x0, y0, x1, y1));
                        }
                    } else if show_hidden_lines && hid_dedup.insert(dkey) {
                        hidden_lines.push((x0, y0, x1, y1));
                    }
                }
            }

            if show_hidden_lines && !hidden_lines.is_empty() {
                svg.push_str("<g class=\"hlr-hid\">");
                for &(x0, y0, x1, y1) in &hidden_lines {
                    let _ = write!(
                        &mut svg,
                        "<line x1=\"{x0:.2}\" y1=\"{y0:.2}\" x2=\"{x1:.2}\" y2=\"{y1:.2}\"/>"
                    );
                }
                svg.push_str("</g>");
                hidden_span_count += hidden_lines.len();
            }

            if !visible_lines.is_empty() {
                svg.push_str("<g class=\"hlr-vis\">");
                for &(x0, y0, x1, y1) in &visible_lines {
                    let _ = write!(
                        &mut svg,
                        "<line x1=\"{x0:.2}\" y1=\"{y0:.2}\" x2=\"{x1:.2}\" y2=\"{y1:.2}\"/>"
                    );
                }
                svg.push_str("</g>");
                visible_span_count += visible_lines.len();
            }

            // Emit automatic bounding & interior feature dimension leaders.
            let min_px_x = cx_px + (min_u - cu) * scale;
            let max_px_x = cx_px + (max_u - cu) * scale;
            let max_px_y = cy_px - (min_v - cv) * scale;
            let min_px_y = cy_px - (max_v - cv) * scale;

            if !view.is_iso {
                let w_lbl = format_hlr_dim((max_u - min_u) * unit_scale, &esc_unit);
                emit_horizontal_dim_leader(
                    &mut svg,
                    min_px_x,
                    max_px_x,
                    max_px_y,
                    max_px_y + 20.0,
                    &w_lbl,
                    false,
                );
                let h_lbl = format_hlr_dim((max_v - min_v) * unit_scale, &esc_unit);
                emit_vertical_dim_leader(
                    &mut svg,
                    max_px_y,
                    min_px_y,
                    max_px_x,
                    max_px_x + 20.0,
                    &h_lbl,
                    true,
                );
                dimension_count += 2;

                // Staggered interior X/U feature steps above the part.
                for (si, u_stop) in cluster_interior_stops(u_stops_world, min_u, max_u)
                    .into_iter()
                    .enumerate()
                {
                    let sx = cx_px + (u_stop - cu) * scale;
                    let step_lbl = format_hlr_dim((u_stop - min_u) * unit_scale, &esc_unit);
                    let y_bar = min_px_y - 16.0 - (si as f64) * 14.0;
                    emit_horizontal_dim_leader(
                        &mut svg,
                        min_px_x,
                        sx,
                        min_px_y,
                        y_bar,
                        &step_lbl,
                        true,
                    );
                    dimension_count += 1;
                }

                // Staggered interior Y/V feature steps on the left.
                for (si, v_stop) in cluster_interior_stops(v_stops_world, min_v, max_v)
                    .into_iter()
                    .enumerate()
                {
                    let sy = cy_px - (v_stop - cv) * scale;
                    let step_lbl = format_hlr_dim((v_stop - min_v) * unit_scale, &esc_unit);
                    let x_bar = min_px_x - 16.0 - (si as f64) * 14.0;
                    emit_vertical_dim_leader(
                        &mut svg,
                        max_px_y,
                        sy,
                        min_px_x,
                        x_bar,
                        &step_lbl,
                        false,
                    );
                    dimension_count += 1;
                }

                // Callout oblique/curved interior feature leader if present.
                if let Some(&(um, vm, seg_len)) = oblique_centers.first() {
                    let fx = cx_px + (um - cu) * scale;
                    let fy = cy_px - (vm - cv) * scale;
                    let kx = max_px_x + 14.0;
                    let ky = min_px_y + 16.0;
                    let flbl = format_hlr_dim(seg_len * unit_scale, &esc_unit);
                    let _ = write!(
                        &mut svg,
                        "<polyline class=\"dim-leader\" points=\"{fx:.1},{fy:.1} {kx:.1},{ky:.1} {kx2:.1},{ky:.1}\"/>\
                         <circle class=\"dim-arrow\" cx=\"{fx:.1}\" cy=\"{fy:.1}\" r=\"2.2\"/>\
                         <text class=\"dim-text\" x=\"{tx:.1}\" y=\"{ty:.1}\">FEAT {flbl}</text>",
                        kx2 = kx + 34.0,
                        tx = kx + 4.0,
                        ty = ky - 4.0,
                    );
                    dimension_count += 1;
                }
            } else {
                let lx = max_px_x + 8.0;
                let ly = max_px_y + 18.0;
                let bbox_lbl = format!(
                    "{} x {} x {}",
                    format_hlr_dim((bbox_max[0] - bbox_min[0]) * unit_scale, &esc_unit),
                    format_hlr_dim((bbox_max[1] - bbox_min[1]) * unit_scale, &esc_unit),
                    format_hlr_dim((bbox_max[2] - bbox_min[2]) * unit_scale, &esc_unit),
                );
                let _ = write!(
                    &mut svg,
                    "<polyline class=\"dim-leader\" points=\"{px:.1},{py:.1} {lx:.1},{ly:.1} {lx2:.1},{ly:.1}\"/>\
                     <text class=\"dim-text\" x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"end\">BBOX {bbox_lbl}</text>",
                    px = cx_px,
                    py = max_px_y - 4.0,
                    lx2 = lx + 20.0,
                    tx = lx + 18.0,
                    ty = ly + 12.0,
                );
                dimension_count += 1;
            }
        }

        let _ = write!(
            &mut svg,
            "<text x=\"18\" y=\"{}\" fill=\"#94a3b8\" font-family=\"monospace\" font-size=\"11\">Vertices: {} | Triangles: {} | Edges: {} | Submeshes: {} | Visible Spans: {} | Hidden Spans: {} | Dimensions: {}</text></svg>",
            height - 9,
            points.len(),
            mesh.triangles.len(),
            edges.len(),
            submesh_count,
            visible_span_count,
            hidden_span_count,
            dimension_count,
        );

        let svg_bytes = svg.into_bytes();
        let digest_hex = format!("{:x}", Sha256::digest(&svg_bytes));
        let mut graph = ReceiptGraph::new("https://qualia.org/context/hlr_blueprint.q42");
        let svg_iri = format!("urn:sha256:{digest_hex}");
        graph.fact(
            &svg_iri,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            "https://qualia.org/term/HlrOrthographicBlueprintSvg",
        )?;
        graph.fact(
            &svg_iri,
            "https://qualia.org/term/viewCount",
            &format!("urn:qualia:metric:viewCount:{}", view_specs.len()),
        )?;
        graph.fact(
            &svg_iri,
            "https://qualia.org/term/visibleSpanCount",
            &format!("urn:qualia:metric:visibleSpanCount:{visible_span_count}"),
        )?;
        graph.fact(
            &svg_iri,
            "https://qualia.org/term/hiddenSpanCount",
            &format!("urn:qualia:metric:hiddenSpanCount:{hidden_span_count}"),
        )?;
        graph.fact(
            &svg_iri,
            "https://qualia.org/term/dimensionCount",
            &format!("urn:qualia:metric:dimensionCount:{dimension_count}"),
        )?;
        let q42_budget = self.limits.resource_bytes.min(42 * 1024 * 1024);
        let q42_bytes = graph.seal(q42_budget)?;

        let feature_edge_count = edges.iter().filter(|e| e.is_sharp_or_boundary).count();
        let asset = self.encode("svg", svg_bytes)?;
        let receipt = self.encode("q42", q42_bytes)?;
        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("receipt".into(), receipt),
            ("svg_sha256".into(), Value::String(digest_hex)),
            ("view_count".into(), Value::U64(view_specs.len() as u64)),
            ("visible_span_count".into(), Value::U64(visible_span_count as u64)),
            ("hidden_span_count".into(), Value::U64(hidden_span_count as u64)),
            ("dimension_count".into(), Value::U64(dimension_count as u64)),
            ("edge_count".into(), Value::U64(edges.len() as u64)),
            ("feature_edge_count".into(), Value::U64(feature_edge_count as u64)),
        ])))
    }
}

#[cfg(test)]
mod hlr_and_cutaway_tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    fn test_host() -> AssetHost<'static> {
        let cancel = Box::leak(Box::new(AtomicBool::new(false)));
        let limits = Box::leak(Box::new(ToolLimits::default()));
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    fn unit_cube_mesh() -> Mesh {
        let positions = vec![
            [-0.5, -0.5, -0.5],
            [0.5, -0.5, -0.5],
            [0.5, 0.5, -0.5],
            [-0.5, 0.5, -0.5],
            [-0.5, -0.5, 0.5],
            [0.5, -0.5, 0.5],
            [0.5, 0.5, 0.5],
            [-0.5, 0.5, 0.5],
        ];
        // Consistently wound CCW outward faces.
        let triangles = vec![
            [4, 5, 6], [4, 6, 7], // +Z front
            [1, 0, 3], [1, 3, 2], // -Z back
            [5, 1, 2], [5, 2, 6], // +X right
            [0, 4, 7], [0, 7, 3], // -X left
            [7, 6, 2], [7, 2, 3], // +Y top
            [0, 1, 5], [0, 5, 4], // -Y bottom
        ];
        Mesh {
            positions,
            triangles,
            min: [-0.5, -0.5, -0.5],
            max: [0.5, 0.5, 0.5],
        }
    }

    fn concave_l_bracket_mesh() -> Mesh {
        // Concave L-bracket extruded along Z in [0..1]: X in [0..2], Y base [0..1], step up at X=[0..1], Y=[0..2].
        let positions = vec![
            [0.0, 0.0, 0.0], // 0
            [2.0, 0.0, 0.0], // 1
            [2.0, 1.0, 0.0], // 2
            [1.0, 1.0, 0.0], // 3
            [1.0, 2.0, 0.0], // 4
            [0.0, 2.0, 0.0], // 5
            [0.0, 0.0, 1.0], // 6
            [2.0, 0.0, 1.0], // 7
            [2.0, 1.0, 1.0], // 8
            [1.0, 1.0, 1.0], // 9
            [1.0, 2.0, 1.0], // 10
            [0.0, 2.0, 1.0], // 11
        ];
        let triangles = vec![
            // Back z=0 (-Z outward)
            [0, 3, 1], [1, 3, 2], [0, 4, 3], [0, 5, 4],
            // Front z=1 (+Z outward)
            [6, 7, 9], [7, 8, 9], [6, 9, 10], [6, 10, 11],
            // Bottom y=0 (-Y)
            [0, 1, 7], [0, 7, 6],
            // Left x=0 (-X)
            [0, 6, 11], [0, 11, 5],
            // Step vertical right x=2 (+X)
            [1, 2, 8], [1, 8, 7],
            // Step horizontal terrace y=1 (+Y)
            [2, 3, 9], [2, 9, 8],
            // Step vertical riser x=1 (+X)
            [3, 4, 10], [3, 10, 9],
            // Top y=2 (+Y)
            [4, 5, 11], [4, 11, 10],
        ];
        Mesh {
            positions,
            triangles,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 2.0, 1.0],
        }
    }

    #[test]
    fn turnaround_4view_cutaway_renders_1500x420_with_section_hatch() {
        let cube = unit_cube_mesh();
        let normals = vec![[0.0, 1.0, 0.0]; cube.positions.len()];
        let colors = vec![[0.7, 0.8, 0.9, 1.0]; cube.positions.len()];
        let flat_indices: Vec<u32> = cube.triangles.iter().flat_map(|t| t.iter().copied()).collect();

        let png_bytes =
            render_turnaround_4view_cutaway_png(&cube.positions, &normals, &colors, &flat_indices)
                .expect("4-view cutaway sheet renders cleanly");
        assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let decoder = png::Decoder::new(std::io::Cursor::new(&png_bytes));
        let mut reader = decoder.read_info().expect("PNG header decodes");
        assert_eq!(reader.info().width, 1500);
        assert_eq!(reader.info().height, 420);
        let buf_len = reader.output_buffer_size().expect("PNG buffer size");
        let mut buf = vec![0u8; buf_len];
        let frame = reader.next_frame(&mut buf).expect("PNG frame reads");
        let rgba = &buf[..frame.buffer_size()];

        // Panel 4 (x in 1200..1500, y in 36..420) must contain orange/bronze CAD section hatch pixels.
        let mut hatch_pixels = 0usize;
        for y in 40..410 {
            for x in 1210..1490 {
                let idx = (y * 1500 + x) * 4;
                if rgba[idx] == 249 && rgba[idx + 1] == 115 && rgba[idx + 2] == 22 {
                    hatch_pixels += 1;
                }
            }
        }
        assert!(hatch_pixels > 100, "expected hatched cross-section cut fill in panel 4, got {hatch_pixels}");
    }

    #[test]
    fn hlr_blueprint_removes_quad_diagonals_occludes_back_edges_and_dims_concave_steps() {
        let mut host = test_host();
        let cube = unit_cube_mesh();
        let cube_h = host.workspace.insert(Artifact::Mesh(cube), host.limits).unwrap();
        let cube_out = host
            .project_hlr_blueprint_svg(&BTreeMap::from([
                ("mesh".into(), cube_h.clone()),
                ("title".into(), Value::String("UNIT CUBE".into())),
                ("unit_scale".into(), Value::F64(1000.0)),
                ("unit_label".into(), Value::String("mm".into())),
            ]))
            .expect("cube HLR SVG");
        let cube_rec = crate::record(&cube_out).unwrap();
        let hidden_spans = match cube_rec.get("hidden_span_count") {
            Some(Value::U64(n)) => *n,
            other => panic!("unexpected hidden_span_count: {other:?}"),
        };
        let visible_spans = match cube_rec.get("visible_span_count") {
            Some(Value::U64(n)) => *n,
            other => panic!("unexpected visible_span_count: {other:?}"),
        };
        assert_eq!(
            match cube_rec.get("feature_edge_count") {
                Some(Value::U64(n)) => *n,
                _ => 0,
            },
            12,
            "cube must have 12 sharp feature edges with 6 quad diagonals suppressed"
        );
        assert!(visible_spans >= 12);
        assert!(hidden_spans >= 3, "iso back corner edges must produce dashed hidden spans");

        // Front-only orthographic projection of unit cube must emit strictly 4 visible boundary lines (zero diagonals).
        let cube_front = host
            .project_hlr_blueprint_svg(&BTreeMap::from([
                ("mesh".into(), cube_h),
                ("views".into(), Value::List(vec![Value::String("front".into())])),
                ("show_hidden_lines".into(), Value::Bool(false)),
            ]))
            .expect("cube front HLR");
        let front_rec = crate::record(&cube_front).unwrap();
        assert_eq!(
            match front_rec.get("visible_span_count") {
                Some(Value::U64(n)) => *n,
                _ => 0,
            },
            4,
            "front orthographic cube face must have 4 visible edges and zero quad diagonals"
        );

        let svg_handle = cube_rec.get("asset").unwrap();
        let svg_str = std::str::from_utf8(&host.workspace.encoded(svg_handle).unwrap().bytes).unwrap();
        assert!(svg_str.contains("1000.00 mm"), "expected scaled mm bounding label in {svg_str}");
        assert!(svg_str.contains("stroke-dasharray"), "expected dashed hidden lines");

        // Concave L-bracket: must extract both 2.00 m outer bounding bars and 1.00 m step feature leaders.
        let l_mesh = concave_l_bracket_mesh();
        let l_h = host.workspace.insert(Artifact::Mesh(l_mesh), host.limits).unwrap();
        let l_out = host
            .project_hlr_blueprint_svg(&BTreeMap::from([
                ("mesh".into(), l_h),
                ("views".into(), Value::List(vec![Value::String("front".into())])),
                ("title".into(), Value::String("L-BRACKET".into())),
            ]))
            .expect("L-bracket HLR SVG");
        let l_rec = crate::record(&l_out).unwrap();
        let dim_count = match l_rec.get("dimension_count") {
            Some(Value::U64(n)) => *n,
            _ => 0,
        };
        // Front view emits 2 outer bounding bars (2.00 m x 2.00 m) + interior step at X=1.0, Y=1.0 -> >= 4 dims!
        assert!(dim_count >= 4, "expected outer + interior step leaders, got {dim_count}");
        let l_svg_str =
            std::str::from_utf8(&host.workspace.encoded(l_rec.get("asset").unwrap()).unwrap().bytes)
                .unwrap();
        assert!(l_svg_str.contains("2.00 m"));
        assert!(l_svg_str.contains("1.00 m"));
    }
}
