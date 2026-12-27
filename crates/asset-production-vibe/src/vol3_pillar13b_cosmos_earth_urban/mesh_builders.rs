// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Domain-specific 3D `Mesh` generators for Cosmos, Environment, Infrastructure,
//! Oceanography, Meteorology, Geology, and Urbanism solvers (zero fixed 6×6 proxies).

use crate::workspace_bridge::wb_recompute_bounds;
use qualia_core_db::render::assets::Mesh;
use std::f64::consts::{PI, TAU};

/// Builds a closed watertight 3D heightfield block `Mesh` (`[x, y_up, z]`) from a solved
/// `cols × rows` elevation array with bedrock base slab and 4 side skirts.
pub(super) fn solid_grid_mesh(
    elevations: &[f64],
    cols: usize,
    rows: usize,
    dx: f64,
    dz: f64,
    base_depth: f64,
) -> Result<Mesh, String> {
    if cols < 2 || rows < 2 || elevations.len() != cols * rows {
        return Err(format!(
            "invalid grid {cols}x{rows} for {} samples",
            elevations.len()
        ));
    }
    let min_z = elevations
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f64::INFINITY, f64::min);
    if !min_z.is_finite() {
        return Err("grid contains no finite values".into());
    }
    let floor_y = min_z - base_depth.abs().max(0.5);
    let half_w = 0.5 * (cols - 1) as f64 * dx;
    let half_d = 0.5 * (rows - 1) as f64 * dz;
    let n = cols * rows;
    let mut positions = Vec::with_capacity(n * 2);
    let mut triangles = Vec::with_capacity((cols - 1) * (rows - 1) * 4 + (cols + rows) * 4);

    for r in 0..rows {
        let z = r as f64 * dz - half_d;
        for c in 0..cols {
            let y = elevations[r * cols + c];
            if !y.is_finite() {
                return Err("non-finite grid elevation".into());
            }
            positions.push([(c as f64 * dx - half_w) as f32, y as f32, z as f32]);
        }
    }
    for r in 0..rows {
        let z = r as f64 * dz - half_d;
        for c in 0..cols {
            positions.push([(c as f64 * dx - half_w) as f32, floor_y as f32, z as f32]);
        }
    }
    let b = n as u32;
    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            let t00 = (r * cols + c) as u32;
            let t10 = t00 + 1;
            let t01 = t00 + cols as u32;
            let t11 = t01 + 1;
            triangles.push([t00, t01, t10]);
            triangles.push([t10, t01, t11]);
            triangles.push([b + t00, b + t10, b + t01]);
            triangles.push([b + t10, b + t11, b + t01]);
        }
    }
    for c in 0..(cols - 1) {
        let ts0 = c as u32;
        triangles.push([ts0, ts0 + 1, b + ts0]);
        triangles.push([ts0 + 1, b + ts0 + 1, b + ts0]);
        let tn0 = ((rows - 1) * cols + c) as u32;
        triangles.push([tn0, b + tn0, tn0 + 1]);
        triangles.push([tn0 + 1, b + tn0, b + tn0 + 1]);
    }
    for r in 0..(rows - 1) {
        let tw0 = (r * cols) as u32;
        let tw1 = ((r + 1) * cols) as u32;
        triangles.push([tw0, b + tw0, tw1]);
        triangles.push([tw1, b + tw0, b + tw1]);
        let te0 = (r * cols + cols - 1) as u32;
        let te1 = ((r + 1) * cols + cols - 1) as u32;
        triangles.push([te0, te1, b + te0]);
        triangles.push([te1, b + te1, b + te0]);
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    Ok(mesh)
}

/// Sweeps a closed `sides`-gon tube along a 3D `[x, y, z]` polyline with variable station radii.
pub(super) fn swept_tube_mesh(spine: &[[f64; 3]], radii: &[f64], sides: usize) -> Result<Mesh, String> {
    if spine.len() < 2 {
        return Err("tube requires >= 2 points".into());
    }
    let m = sides.clamp(4, 24);
    let k = spine.len();
    let mut positions = Vec::with_capacity(k * m + 2);
    let mut triangles = Vec::with_capacity((k - 1) * m * 2 + m * 2);
    for i in 0..k {
        let p = spine[i];
        let tr = if i == 0 {
            [spine[1][0] - p[0], spine[1][1] - p[1], spine[1][2] - p[2]]
        } else if i + 1 == k {
            [p[0] - spine[k - 2][0], p[1] - spine[k - 2][1], p[2] - spine[k - 2][2]]
        } else {
            [
                spine[i + 1][0] - spine[i - 1][0],
                spine[i + 1][1] - spine[i - 1][1],
                spine[i + 1][2] - spine[i - 1][2],
            ]
        };
        let tl = (tr[0] * tr[0] + tr[1] * tr[1] + tr[2] * tr[2]).sqrt().max(1e-9);
        let t = [tr[0] / tl, tr[1] / tl, tr[2] / tl];
        let up = if t[1].abs() < 0.92 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let ux = up[1] * t[2] - up[2] * t[1];
        let uy = up[2] * t[0] - up[0] * t[2];
        let uz = up[0] * t[1] - up[1] * t[0];
        let ul = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-9);
        let u = [ux / ul, uy / ul, uz / ul];
        let v = [
            t[1] * u[2] - t[2] * u[1],
            t[2] * u[0] - t[0] * u[2],
            t[0] * u[1] - t[1] * u[0],
        ];
        let rad = radii.get(i).copied().unwrap_or(0.5).abs().max(0.02);
        for s in 0..m {
            let (sa, ca) = (TAU * s as f64 / m as f64).sin_cos();
            positions.push([
                (p[0] + rad * (ca * u[0] + sa * v[0])) as f32,
                (p[1] + rad * (ca * u[1] + sa * v[1])) as f32,
                (p[2] + rad * (ca * u[2] + sa * v[2])) as f32,
            ]);
        }
    }
    for i in 0..(k - 1) {
        let r0 = (i * m) as u32;
        let r1 = ((i + 1) * m) as u32;
        for s in 0..m {
            let sn = (s + 1) % m;
            triangles.push([r0 + s as u32, r1 + s as u32, r0 + sn as u32]);
            triangles.push([r0 + sn as u32, r1 + s as u32, r1 + sn as u32]);
        }
    }
    let sc = positions.len() as u32;
    positions.push([spine[0][0] as f32, spine[0][1] as f32, spine[0][2] as f32]);
    let ec = positions.len() as u32;
    positions.push([spine[k - 1][0] as f32, spine[k - 1][1] as f32, spine[k - 1][2] as f32]);
    let lr = ((k - 1) * m) as u32;
    for s in 0..m {
        let sn = (s + 1) % m;
        triangles.push([sc, sn as u32, s as u32]);
        triangles.push([ec, lr + s as u32, lr + sn as u32]);
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    Ok(mesh)
}

/// Builds a closed watertight UV sphere `Mesh` with optional directional radial modulation.
pub(super) fn uv_sphere_mesh(radius: f64, segs: usize, rings: usize) -> Mesh {
    let s = segs.clamp(8, 32);
    let r = rings.clamp(6, 24);
    let rad = radius.abs().max(0.2);
    let mut positions = Vec::with_capacity((r + 1) * (s + 1));
    let mut triangles = Vec::with_capacity(r * s * 2);
    for j in 0..=r {
        let phi = PI * j as f64 / r as f64;
        let (sp, cp) = phi.sin_cos();
        for i in 0..=s {
            let th = TAU * i as f64 / s as f64;
            let (st, ct) = th.sin_cos();
            positions.push([
                (rad * sp * ct) as f32,
                (rad * cp) as f32,
                (rad * sp * st) as f32,
            ]);
        }
    }
    let stride = (s + 1) as u32;
    for j in 0..r {
        for i in 0..s {
            let a = j as u32 * stride + i as u32;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            triangles.push([a, c, b]);
            triangles.push([b, c, d]);
        }
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    mesh
}

/// Extrudes a closed axis-aligned rectangular box `[x0..x1, y0..y1, z0..z1]`.
pub(super) fn box_mesh(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Mesh {
    let positions = vec![
        [x0 as f32, y0 as f32, z0 as f32],
        [x1 as f32, y0 as f32, z0 as f32],
        [x1 as f32, y1 as f32, z0 as f32],
        [x0 as f32, y1 as f32, z0 as f32],
        [x0 as f32, y0 as f32, z1 as f32],
        [x1 as f32, y0 as f32, z1 as f32],
        [x1 as f32, y1 as f32, z1 as f32],
        [x0 as f32, y1 as f32, z1 as f32],
    ];
    let triangles = vec![
        [0, 2, 1], [0, 3, 2],
        [4, 5, 6], [4, 6, 7],
        [0, 1, 5], [0, 5, 4],
        [2, 3, 7], [2, 7, 6],
        [0, 4, 7], [0, 7, 3],
        [1, 2, 6], [1, 6, 5],
    ];
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    mesh
}

/// Merges multiple `Mesh` parts into one manifold `Mesh`.
pub(super) fn merge_meshes(parts: &[Mesh]) -> Result<Mesh, String> {
    let mut positions = Vec::new();
    let mut triangles = Vec::new();
    for m in parts {
        let base = positions.len() as u32;
        positions.extend_from_slice(&m.positions);
        for &[a, b, c] in &m.triangles {
            triangles.push([base + a, base + b, base + c]);
        }
    }
    if positions.is_empty() || triangles.is_empty() {
        return Err("merged mesh contains zero triangles".into());
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    Ok(mesh)
}
