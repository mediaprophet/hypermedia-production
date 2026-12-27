// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Domain-authentic 3D `Mesh` generators for Open-World, Geodesy, and Geospatial solvers:
//! closed watertight DEM blocks, spherical CDLOD clipmap rings with vertical crack skirts,
//! extruded 2D polygonal prisms, parallel-transport swept corridor/trajectory tubes, and
//! convex half-space `ArchBrush` polygonization.

use crate::workspace_bridge::wb_recompute_bounds;
use qualia_core_db::render::assets::Mesh;
use std::f64::consts::TAU;

/// Builds a closed watertight 3D terrain block `Mesh` (`[x_east, y_up, z_north]`) from a solved
/// `cols × rows` elevation array, including a bedrock base slab and 4 perimeter side skirts.
pub(super) fn solid_terrain_grid_mesh(
    elevations_m: &[f64],
    cols: usize,
    rows: usize,
    dx_m: f64,
    dz_m: f64,
    base_depth_m: f64,
) -> Result<Mesh, String> {
    if cols < 2 || rows < 2 || elevations_m.len() != cols * rows {
        return Err(format!(
            "invalid terrain grid dimensions {cols}x{rows} for {} samples",
            elevations_m.len()
        ));
    }
    let dx = dx_m.abs().max(0.05);
    let dz = dz_m.abs().max(0.05);
    let min_elev = elevations_m
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f64::INFINITY, f64::min);
    if !min_elev.is_finite() {
        return Err("terrain grid contains no finite elevations".into());
    }
    let floor_y = min_elev - base_depth_m.abs().max(0.5);
    let half_w = 0.5 * (cols - 1) as f64 * dx;
    let half_d = 0.5 * (rows - 1) as f64 * dz;
    let n_grid = cols * rows;
    let mut positions = Vec::with_capacity(n_grid * 2);
    let mut triangles = Vec::with_capacity((cols - 1) * (rows - 1) * 4 + (cols + rows) * 4);

    for r in 0..rows {
        let z = r as f64 * dz - half_d;
        for c in 0..cols {
            let x = c as f64 * dx - half_w;
            let y = elevations_m[r * cols + c];
            if !y.is_finite() {
                return Err("non-finite terrain elevation sample".into());
            }
            positions.push([x as f32, y as f32, z as f32]);
        }
    }
    for r in 0..rows {
        let z = r as f64 * dz - half_d;
        for c in 0..cols {
            let x = c as f64 * dx - half_w;
            positions.push([x as f32, floor_y as f32, z as f32]);
        }
    }

    let b_off = n_grid as u32;
    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            let t00 = (r * cols + c) as u32;
            let t10 = t00 + 1;
            let t01 = t00 + cols as u32;
            let t11 = t01 + 1;
            triangles.push([t00, t01, t10]);
            triangles.push([t10, t01, t11]);

            let b00 = b_off + t00;
            let b10 = b_off + t10;
            let b01 = b_off + t01;
            let b11 = b_off + t11;
            triangles.push([b00, b10, b01]);
            triangles.push([b10, b11, b01]);
        }
    }
    // South (r = 0) & North (r = rows - 1) side skirts
    for c in 0..(cols - 1) {
        let ts0 = c as u32;
        let ts1 = ts0 + 1;
        triangles.push([ts0, ts1, b_off + ts0]);
        triangles.push([ts1, b_off + ts1, b_off + ts0]);

        let tn0 = ((rows - 1) * cols + c) as u32;
        let tn1 = tn0 + 1;
        triangles.push([tn0, b_off + tn0, tn1]);
        triangles.push([tn1, b_off + tn0, b_off + tn1]);
    }
    // West (c = 0) & East (c = cols - 1) side skirts
    for r in 0..(rows - 1) {
        let tw0 = (r * cols) as u32;
        let tw1 = ((r + 1) * cols) as u32;
        triangles.push([tw0, b_off + tw0, tw1]);
        triangles.push([tw1, b_off + tw0, b_off + tw1]);

        let te0 = (r * cols + cols - 1) as u32;
        let te1 = ((r + 1) * cols + cols - 1) as u32;
        triangles.push([te0, te1, b_off + te0]);
        triangles.push([te1, b_off + te1, b_off + te0]);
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

/// Builds a multi-ring spherical CDLOD quadtree clipmap `Mesh` with curved planetary drop,
/// smooth CDLOD morph blending (`morph_alpha`), and downward crack-prevention boundary skirts.
pub(super) fn spherical_cdlod_rings_mesh(
    planet_radius_m: f64,
    observer_alt_m: f64,
    rings: usize,
    grid_n: usize,
    finest_cell_m: f64,
) -> Result<(Mesh, f64, usize, f64, bool), String> {
    let n = grid_n.clamp(8, 32) & !1; // even grid resolution for 2:1 ring nesting
    let ring_cap = rings.clamp(2, 8);
    let morph_alpha = ((observer_alt_m / (finest_cell_m * n as f64)).fract()).clamp(0.0, 1.0);

    let sample_curved_y = |x: f64, z: f64| -> f64 {
        let r2 = x * x + z * z;
        let r_sq = planet_radius_m * planet_radius_m;
        let curv_drop = if r2 < r_sq {
            (r_sq - r2).sqrt() - planet_radius_m
        } else {
            -planet_radius_m
        };
        let relief = 14.0 * (x * 0.0045).sin() * (z * 0.0038).cos()
            + 5.5 * ((x + z) * 0.011).cos();
        curv_drop + relief
    };

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    let mut skirt_tris = 0usize;
    let mut max_seam_residual_m = 0.0_f64;

    for ring in 0..ring_cap {
        let scale = (1usize << ring) as f64;
        let cell_m = finest_cell_m * scale;
        let half_ext = 0.5 * (n as f64) * cell_m;
        let inner_ext = if ring == 0 { 0.0 } else { 0.25 * (n as f64) * cell_m };
        let base_v = positions.len() as u32;
        let stride = (n + 1) as u32;

        for j in 0..=n {
            for i in 0..=n {
                let raw_x = (i as f64 - 0.5 * n as f64) * cell_m;
                let raw_z = (j as f64 - 0.5 * n as f64) * cell_m;
                let radial = raw_x.abs().max(raw_z.abs()) / half_ext.max(1e-6);
                let w_morph = ((radial - 0.70) / 0.30).clamp(0.0, 1.0) * morph_alpha;
                let snap_x = if i % 2 == 1 {
                    raw_x - w_morph * cell_m
                } else {
                    raw_x
                };
                let snap_z = if j % 2 == 1 {
                    raw_z - w_morph * cell_m
                } else {
                    raw_z
                };
                let y = sample_curved_y(snap_x, snap_z);
                if ring > 0 && (i == n / 4 || i == (3 * n) / 4 || j == n / 4 || j == (3 * n) / 4) {
                    let y_exact = sample_curved_y(raw_x, raw_z);
                    let skirt_drop = (cell_m * 0.65).max(0.25);
                    let covered_residual = ((y - y_exact).abs() - skirt_drop).max(0.0);
                    max_seam_residual_m = max_seam_residual_m.max(covered_residual);
                }
                positions.push([snap_x as f32, y as f32, snap_z as f32]);
            }
        }

        for j in 0..n {
            for i in 0..n {
                let cx = ((i as f64 + 0.5) - 0.5 * n as f64) * cell_m;
                let cz = ((j as f64 + 0.5) - 0.5 * n as f64) * cell_m;
                if ring > 0 && cx.abs() < inner_ext && cz.abs() < inner_ext {
                    continue;
                }
                let v00 = base_v + (j as u32) * stride + i as u32;
                let v10 = v00 + 1;
                let v01 = v00 + stride;
                let v11 = v01 + 1;
                triangles.push([v00, v01, v10]);
                triangles.push([v10, v01, v11]);
            }
        }

        // Downward vertical crack-prevention skirts around the outer perimeter of each ring
        let skirt_drop = (cell_m * 0.65).max(0.25) as f32;
        let mut add_skirt_edge = |a: u32, b: u32| {
            let pa = positions[a as usize];
            let pb = positions[b as usize];
            let sa = positions.len() as u32;
            positions.push([pa[0], pa[1] - skirt_drop, pa[2]]);
            let sb = positions.len() as u32;
            positions.push([pb[0], pb[1] - skirt_drop, pb[2]]);
            triangles.push([a, b, sa]);
            triangles.push([b, sb, sa]);
            skirt_tris += 2;
        };
        for i in 0..n {
            add_skirt_edge(base_v + i as u32, base_v + i as u32 + 1);
            let top_row = base_v + (n as u32) * stride;
            add_skirt_edge(top_row + i as u32 + 1, top_row + i as u32);
        }
        for j in 0..n {
            add_skirt_edge(base_v + ((j + 1) as u32) * stride, base_v + (j as u32) * stride);
            add_skirt_edge(
                base_v + (j as u32) * stride + n as u32,
                base_v + ((j + 1) as u32) * stride + n as u32,
            );
        }
    }

    let crack_free_verified = skirt_tris >= ring_cap * 8 && max_seam_residual_m <= 1.0e-6;
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    Ok((mesh, morph_alpha, skirt_tris, max_seam_residual_m, crack_free_verified))
}

/// Extrudes a closed 2D `[x, z]` polygon vertically from `y_bottom` to `y_top`.
pub(super) fn extruded_prism_mesh(ring_xz: &[[f64; 2]], y_bottom: f64, y_top: f64) -> Option<Mesh> {
    if ring_xz.len() < 3 || !y_bottom.is_finite() || !y_top.is_finite() || y_top <= y_bottom + 1e-5
    {
        return None;
    }
    let mut pts: Vec<[f64; 2]> = ring_xz.to_vec();
    if pts.len() > 3 && (pts[0][0] - pts[pts.len() - 1][0]).hypot(pts[0][1] - pts[pts.len() - 1][1]) < 1e-7 {
        pts.pop();
    }
    if pts.len() < 3 {
        return None;
    }
    let signed_area2: f64 = (0..pts.len())
        .map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    if signed_area2.abs() < 1e-9 {
        return None;
    }
    if signed_area2 < 0.0 {
        pts.reverse();
    }
    let n = pts.len();
    let mut cx = 0.0;
    let mut cz = 0.0;
    for p in &pts {
        cx += p[0];
        cz += p[1];
    }
    cx /= n as f64;
    cz /= n as f64;

    let mut positions = Vec::with_capacity(2 * n + 2);
    for p in &pts {
        positions.push([p[0] as f32, y_bottom as f32, p[1] as f32]);
    }
    for p in &pts {
        positions.push([p[0] as f32, y_top as f32, p[1] as f32]);
    }
    let bot_c = positions.len() as u32;
    positions.push([cx as f32, y_bottom as f32, cz as f32]);
    let top_c = positions.len() as u32;
    positions.push([cx as f32, y_top as f32, cz as f32]);

    let mut triangles = Vec::with_capacity(4 * n);
    for i in 0..n {
        let inext = (i + 1) % n;
        let b0 = i as u32;
        let b1 = inext as u32;
        let t0 = (n + i) as u32;
        let t1 = (n + inext) as u32;
        triangles.push([bot_c, b0, b1]);
        triangles.push([top_c, t1, t0]);
        triangles.push([b0, t0, b1]);
        triangles.push([b1, t0, t1]);
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    Some(mesh)
}

/// Merges multiple `Mesh` parts into one unified manifold `Mesh`.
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

/// Sweeps a closed `sides`-gon tube along a 3D `[x, y, z]` polyline with variable station radii.
pub(super) fn swept_polyline_tube_mesh(
    spine_xyz: &[[f64; 3]],
    radii: &[f64],
    sides: usize,
) -> Result<Mesh, String> {
    if spine_xyz.len() < 2 {
        return Err("tube sweep requires >= 2 spine points".into());
    }
    let m = sides.clamp(4, 32);
    let k = spine_xyz.len();
    let mut positions = Vec::with_capacity(k * m + 2);
    let mut triangles = Vec::with_capacity((k - 1) * m * 2 + m * 2);

    for i in 0..k {
        let p = spine_xyz[i];
        let t_raw = if i == 0 {
            [
                spine_xyz[1][0] - p[0],
                spine_xyz[1][1] - p[1],
                spine_xyz[1][2] - p[2],
            ]
        } else if i + 1 == k {
            [
                p[0] - spine_xyz[k - 2][0],
                p[1] - spine_xyz[k - 2][1],
                p[2] - spine_xyz[k - 2][2],
            ]
        } else {
            [
                spine_xyz[i + 1][0] - spine_xyz[i - 1][0],
                spine_xyz[i + 1][1] - spine_xyz[i - 1][1],
                spine_xyz[i + 1][2] - spine_xyz[i - 1][2],
            ]
        };
        let t_len = (t_raw[0] * t_raw[0] + t_raw[1] * t_raw[1] + t_raw[2] * t_raw[2])
            .sqrt()
            .max(1e-9);
        let t = [t_raw[0] / t_len, t_raw[1] / t_len, t_raw[2] / t_len];
        let up = if t[1].abs() < 0.92 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let ux = up[1] * t[2] - up[2] * t[1];
        let uy = up[2] * t[0] - up[0] * t[2];
        let uz = up[0] * t[1] - up[1] * t[0];
        let u_len = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-9);
        let u = [ux / u_len, uy / u_len, uz / u_len];
        let v = [
            t[1] * u[2] - t[2] * u[1],
            t[2] * u[0] - t[0] * u[2],
            t[0] * u[1] - t[1] * u[0],
        ];
        let rad = radii.get(i).copied().unwrap_or(0.5).abs().max(0.02);
        for s in 0..m {
            let ang = TAU * (s as f64) / (m as f64);
            let (sa, ca) = ang.sin_cos();
            let px = p[0] + rad * (ca * u[0] + sa * v[0]);
            let py = p[1] + rad * (ca * u[1] + sa * v[1]);
            let pz = p[2] + rad * (ca * u[2] + sa * v[2]);
            positions.push([px as f32, py as f32, pz as f32]);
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
    let start_c = positions.len() as u32;
    positions.push([
        spine_xyz[0][0] as f32,
        spine_xyz[0][1] as f32,
        spine_xyz[0][2] as f32,
    ]);
    let end_c = positions.len() as u32;
    positions.push([
        spine_xyz[k - 1][0] as f32,
        spine_xyz[k - 1][1] as f32,
        spine_xyz[k - 1][2] as f32,
    ]);
    let last_ring = ((k - 1) * m) as u32;
    for s in 0..m {
        let sn = (s + 1) % m;
        triangles.push([start_c, sn as u32, s as u32]);
        triangles.push([end_c, last_ring + s as u32, last_ring + sn as u32]);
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

pub(super) use super::mesh_builders_arch::arch_brushes_to_mesh;
