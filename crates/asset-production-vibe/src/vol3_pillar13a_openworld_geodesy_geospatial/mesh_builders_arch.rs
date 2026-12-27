// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Convex half-space `ArchBrush` polygonizer via Sutherland–Hodgman plane clipping.

use crate::workspace_bridge::wb_recompute_bounds;
use manifold_bim_csg::ArchBrush;
use qualia_core_db::render::assets::Mesh;

/// Polygonizes convex half-space `ArchBrush` solids from `manifold-bim-csg` via Sutherland–Hodgman
/// plane clipping into a closed 3D architectural `Mesh`.
pub(super) fn arch_brushes_to_mesh(brushes: &[ArchBrush]) -> Result<Mesh, String> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    let extent = 5.0e4_f64;

    for brush in brushes {
        for (i, pi) in brush.planes.iter().enumerate() {
            let n = pi.normal;
            let d = pi.offset;
            let ref_axis = if n[1].abs() < 0.9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            let ux = ref_axis[1] * n[2] - ref_axis[2] * n[1];
            let uy = ref_axis[2] * n[0] - ref_axis[0] * n[2];
            let uz = ref_axis[0] * n[1] - ref_axis[1] * n[0];
            let u_len = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-12);
            let u = [ux / u_len, uy / u_len, uz / u_len];
            let v = [
                n[1] * u[2] - n[2] * u[1],
                n[2] * u[0] - n[0] * u[2],
                n[0] * u[1] - n[1] * u[0],
            ];
            let c = [n[0] * d, n[1] * d, n[2] * d];
            let mut poly = vec![
                [
                    c[0] - extent * u[0] - extent * v[0],
                    c[1] - extent * u[1] - extent * v[1],
                    c[2] - extent * u[2] - extent * v[2],
                ],
                [
                    c[0] + extent * u[0] - extent * v[0],
                    c[1] + extent * u[1] - extent * v[1],
                    c[2] + extent * u[2] - extent * v[2],
                ],
                [
                    c[0] + extent * u[0] + extent * v[0],
                    c[1] + extent * u[1] + extent * v[1],
                    c[2] + extent * u[2] + extent * v[2],
                ],
                [
                    c[0] - extent * u[0] + extent * v[0],
                    c[1] - extent * u[1] + extent * v[1],
                    c[2] - extent * u[2] + extent * v[2],
                ],
            ];

            for (j, pj) in brush.planes.iter().enumerate() {
                if i == j || poly.is_empty() {
                    continue;
                }
                let mut next_poly = Vec::with_capacity(poly.len() + 2);
                let nj = pj.normal;
                let dj = pj.offset;
                for k in 0..poly.len() {
                    let a = poly[k];
                    let b = poly[(k + 1) % poly.len()];
                    let da = nj[0] * a[0] + nj[1] * a[1] + nj[2] * a[2] - dj;
                    let db = nj[0] * b[0] + nj[1] * b[1] + nj[2] * b[2] - dj;
                    let a_in = da <= 1e-7;
                    let b_in = db <= 1e-7;
                    if a_in {
                        next_poly.push(a);
                    }
                    if a_in != b_in {
                        let denom = da - db;
                        if denom.abs() > 1e-12 {
                            let t = (da / denom).clamp(0.0, 1.0);
                            next_poly.push([
                                a[0] + t * (b[0] - a[0]),
                                a[1] + t * (b[1] - a[1]),
                                a[2] + t * (b[2] - a[2]),
                            ]);
                        }
                    }
                }
                poly = next_poly;
            }

            if poly.len() >= 3 {
                let base = positions.len() as u32;
                for p in &poly {
                    positions.push([p[0] as f32, p[1] as f32, p[2] as f32]);
                }
                for k in 1..(poly.len() - 1) {
                    triangles.push([base, base + k as u32, base + (k + 1) as u32]);
                }
            }
        }
    }

    if triangles.is_empty() {
        return Err("ArchBrush polygonization produced zero triangles".into());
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
