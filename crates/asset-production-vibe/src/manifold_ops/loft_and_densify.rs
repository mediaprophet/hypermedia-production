//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::specialized_libs::computational_geometry::{self as cg, Point3};
use vibe::Value;
use crate::{Args, AssetHost, boolean, count, fields, list, required, text, vector};

impl AssetHost<'_> {
    pub(super) fn manifold_loft(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["a", "b", "sections", "caps", "interpolation", "samples"])?;
        let interpolation = match a.get("interpolation") {
            Some(v) => text(v)?,
            None => "linear",
        };
        if interpolation != "linear" && interpolation != "cubic" && interpolation != "nurbs" {
            return Err(
                "Unknown interpolation: expected 'linear' (ruled), 'cubic' (Catmull-Rom), or 'nurbs'"
                    .into(),
            );
        }
        let samples = count(a, "samples", 4, 16)?;
        let caps = boolean(a, "caps", true)?;

        let mut rings = if let Some(sections_val) = a.get("sections") {
            let ring_vals = list(sections_val)?;
            if ring_vals.len() < 2 || ring_vals.len() > 256 {
                return Err("Multi-section loft requires 2..=256 sections".into());
            }
            let mut rings = Vec::with_capacity(ring_vals.len());
            let mut ring_len = 0usize;
            for (idx, rv) in ring_vals.iter().enumerate() {
                let pts = loft_points3(rv)?;
                if idx == 0 {
                    ring_len = pts.len();
                } else if pts.len() != ring_len {
                    return Err("All loft sections must have identical point counts".into());
                }
                rings.push(pts);
            }
            rings
        } else {
            let first = loft_points3(required(a, "a")?)?;
            let second = loft_points3(required(a, "b")?)?;
            if first.len() != second.len() {
                return Err("Loft curves need corresponding point counts".into());
            }
            vec![first, second]
        };

        let ring_len = rings[0].len();
        let predicted_n_sec = if interpolation == "cubic" && rings.len() >= 3 {
            (rings.len() - 1)
                .checked_mul(samples.max(1))
                .and_then(|v| v.checked_add(1))
                .ok_or("Loft vertex count overflow")?
        } else if interpolation == "nurbs" {
            let degree = (rings.len() - 1).min(3).max(1);
            if degree >= rings.len() {
                rings.len()
            } else {
                (rings.len() - 1)
                    .checked_mul(samples.max(1))
                    .and_then(|v| v.checked_add(1))
                    .ok_or("Loft vertex count overflow")?
            }
        } else {
            rings.len()
        };
        let cap_verts = if caps { 2 } else { 0 };
        let cap_tris = if caps {
            ring_len.checked_mul(2).ok_or("Loft triangle count overflow")?
        } else {
            0
        };
        let predicted_nv = predicted_n_sec
            .checked_mul(ring_len)
            .and_then(|v| v.checked_add(cap_verts))
            .ok_or("Loft vertex count overflow")?;
        let predicted_nt = (predicted_n_sec - 1)
            .checked_mul(ring_len)
            .and_then(|v| v.checked_mul(2))
            .and_then(|v| v.checked_add(cap_tris))
            .ok_or("Loft triangle count overflow")?;
        self.mesh_budget(predicted_nv, predicted_nt)?;

        if interpolation == "cubic" && rings.len() >= 3 {
            rings = densify_loft_rings_cubic(&rings, samples);
        } else if interpolation == "nurbs" {
            rings = densify_loft_rings_nurbs(&rings, samples)?;
        }

        let n_sec = rings.len();
        let nv = n_sec * ring_len + cap_verts;
        let nt = (n_sec - 1) * ring_len * 2 + cap_tris;
        self.mesh_budget(nv, nt)?;

        let mut vertices = Vec::with_capacity(nv);
        let mut triangles = Vec::with_capacity(nt);
        for ring in &rings {
            vertices.extend_from_slice(ring);
        }
        for s in 0..(n_sec - 1) {
            let base_a = (s * ring_len) as u32;
            let base_b = ((s + 1) * ring_len) as u32;
            for i in 0..ring_len {
                let next_i = (i + 1) % ring_len;
                let i00 = base_a + i as u32;
                let i01 = base_a + next_i as u32;
                let i10 = base_b + i as u32;
                let i11 = base_b + next_i as u32;
                triangles.push([i00, i10, i11]);
                triangles.push([i00, i11, i01]);
            }
        }
        if caps {
            for (ring_idx, flip) in [(0usize, true), (n_sec - 1, false)] {
                let ring = &rings[ring_idx];
                let mut cx = 0.0;
                let mut cy = 0.0;
                let mut cz = 0.0;
                for p in ring {
                    cx += p.x;
                    cy += p.y;
                    cz += p.z;
                }
                let inv = 1.0 / (ring_len as f64);
                let c_idx = vertices.len() as u32;
                vertices.push(Point3::new(cx * inv, cy * inv, cz * inv));
                let base = (ring_idx * ring_len) as u32;
                for i in 0..ring_len {
                    let next_i = (i + 1) % ring_len;
                    if flip {
                        triangles.push([c_idx, base + i as u32, base + next_i as u32]);
                    } else {
                        triangles.push([c_idx, base + next_i as u32, base + i as u32]);
                    }
                }
            }
            if signed_tetrahedral_volume_6(&vertices, &triangles) < 0.0 {
                for tri in &mut triangles {
                    tri.swap(1, 2);
                }
            }
        }
        self.store_mesh(vertices, triangles)
    }
}

fn signed_tetrahedral_volume_6(vertices: &[Point3], triangles: &[[u32; 3]]) -> f64 {
    let Some(origin) = vertices.first() else {
        return 0.0;
    };
    let mut vol6 = 0.0;
    for &[i0, i1, i2] in triangles {
        let p0 = &vertices[i0 as usize];
        let p1 = &vertices[i1 as usize];
        let p2 = &vertices[i2 as usize];
        let ax = p0.x - origin.x;
        let ay = p0.y - origin.y;
        let az = p0.z - origin.z;
        let bx = p1.x - origin.x;
        let by = p1.y - origin.y;
        let bz = p1.z - origin.z;
        let cx = p2.x - origin.x;
        let cy = p2.y - origin.y;
        let cz = p2.z - origin.z;
        vol6 += ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx);
    }
    if vol6.is_finite() { vol6 } else { 0.0 }
}

fn loft_points3(v: &Value) -> Result<Vec<Point3>, String> {
    let values = list(v)?;
    if values.len() < 3 || values.len() > 4096 {
        return Err("Loft section point count outside 3..=4096".into());
    }
    values
        .iter()
        .map(|item| {
            let p = vector::<3>(item)?;
            if p.iter().any(|n| !n.is_finite() || n.abs() > 1e6) {
                return Err("Coordinate outside +/-1000000 range".into());
            }
            Ok(Point3::new(p[0], p[1], p[2]))
        })
        .collect()
}

fn catmull_rom_scalar(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn catmull_rom_point3(p0: Point3, p1: Point3, p2: Point3, p3: Point3, t: f64) -> Point3 {
    Point3::new(
        catmull_rom_scalar(p0.x, p1.x, p2.x, p3.x, t),
        catmull_rom_scalar(p0.y, p1.y, p2.y, p3.y, t),
        catmull_rom_scalar(p0.z, p1.z, p2.z, p3.z, t),
    )
}

/// Cubic Catmull-Rom densify of loft stations. Linear/ruled skinning is applied after.
fn densify_loft_rings_cubic(rings: &[Vec<Point3>], samples: usize) -> Vec<Vec<Point3>> {
    let n = rings.len();
    let ring_len = rings[0].len();
    let steps = samples.max(1);
    let mut out = Vec::with_capacity((n - 1) * steps + 1);
    out.push(rings[0].clone());
    for seg in 0..(n - 1) {
        let i0 = if seg == 0 { 0 } else { seg - 1 };
        let i1 = seg;
        let i2 = seg + 1;
        let i3 = (seg + 2).min(n - 1);
        for s in 1..=steps {
            if s == steps {
                out.push(rings[i2].clone());
                continue;
            }
            let t = s as f64 / steps as f64;
            let mut ring = Vec::with_capacity(ring_len);
            for k in 0..ring_len {
                ring.push(catmull_rom_point3(
                    rings[i0][k],
                    rings[i1][k],
                    rings[i2][k],
                    rings[i3][k],
                    t,
                ));
            }
            out.push(ring);
        }
    }
    out
}

/// NURBS densify of loft stations via `parametric_cad::nurbs_eval` (unit weights).
fn densify_loft_rings_nurbs(
    rings: &[Vec<Point3>],
    samples: usize,
) -> Result<Vec<Vec<Point3>>, String> {
    let n = rings.len();
    if n < 2 {
        return Err("NURBS loft requires at least 2 sections".into());
    }
    let ring_len = rings[0].len();
    let degree = (n - 1).min(3).max(1);
    if degree >= n {
        return Ok(rings.to_vec());
    }
    let steps = samples.max(1);
    let n_samples = (n - 1) * steps + 1;
    let denom = (n_samples - 1).max(1) as f64;
    let mut out = Vec::with_capacity(n_samples);
    for s in 0..n_samples {
        let t = s as f64 / denom;
        let mut ring = Vec::with_capacity(ring_len);
        for k in 0..ring_len {
            let control: Vec<cg::NurbsControlPoint> = rings
                .iter()
                .map(|r| cg::NurbsControlPoint {
                    point: r[k],
                    weight: 1.0,
                })
                .collect();
            let p = cg::nurbs_eval(&control, degree, t)
                .map_err(|e| format!("NURBS loft eval: {e:?}"))?;
            ring.push(p);
        }
        out.push(ring);
    }
    Ok(out)
}
