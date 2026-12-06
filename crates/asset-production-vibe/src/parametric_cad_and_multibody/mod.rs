//! Clean-room implementations of Wave 3D parametric CAD, cell-grid perforation,
//! involute/straight shaft splines, mesh-to-BRep reconstruction, structural frames,
//! CNC joinery & dogbones, hole stacks & threads, molded enclosure features,
//! multibody joint dynamics, URDF/IGES/3MF interchange, and weld/GD&T drawings.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod cell_grid_and_splines;
mod frames_and_fabrication;
mod multibody_and_interchange;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use qualia_core_db::render::assets::Mesh;
use std::collections::BTreeMap;
use vibe::Value;

pub(super) fn opt_str<'a>(args: &'a Args, key: &str, default: &'a str) -> Result<&'a str, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => crate::text(v),
    }
}

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("Expected boolean for '{key}'")),
    }
}

pub(super) fn opt_usize(
    args: &Args,
    key: &str,
    default: usize,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let n = crate::integer(v, key)?;
            if n < min || n > max {
                return Err(format!("'{key}' ({n}) out of bounds [{min}..={max}]"));
            }
            Ok(n)
        }
    }
}

pub(super) fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key,
            kind: kind.to_string(),
            bytes,
        }),
        host.limits,
    )
}

pub(super) fn store_mesh(
    host: &mut AssetHost<'_>,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
) -> Result<Value, String> {
    if positions.is_empty() || triangles.is_empty() {
        return Err("Generated mesh must be non-empty".into());
    }
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &positions {
        for i in 0..3 {
            if !p[i].is_finite() {
                return Err("Generated mesh contains non-finite coordinate".into());
            }
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    host.workspace.insert(
        Artifact::Mesh(Mesh {
            positions,
            triangles,
            min,
            max,
        }),
        host.limits,
    )
}

/// Extrude a closed 2D CCW ring `(x, y)` in mm into a capped 3D prism in metres along `+Z`.
pub(super) fn extrude_ring_mm(ring: &[[f64; 2]], length_mm: f64) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let n = ring.len();
    let mut pos = Vec::with_capacity(n * 2 + 2);
    let mut tris = Vec::with_capacity(n * 4);
    let s = 1e-3f64;
    let z1 = (length_mm * s) as f32;
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    for &[x, y] in ring {
        cx += x;
        cy += y;
        pos.push([(x * s) as f32, (y * s) as f32, 0.0]);
    }
    for &[x, y] in ring {
        pos.push([(x * s) as f32, (y * s) as f32, z1]);
    }
    cx /= n.max(1) as f64;
    cy /= n.max(1) as f64;
    let bot_c = (n * 2) as u32;
    let top_c = (n * 2 + 1) as u32;
    pos.push([(cx * s) as f32, (cy * s) as f32, 0.0]);
    pos.push([(cx * s) as f32, (cy * s) as f32, z1]);

    for i in 0..n {
        let j = (i + 1) % n;
        let b0 = i as u32;
        let b1 = j as u32;
        let t0 = (n + i) as u32;
        let t1 = (n + j) as u32;
        tris.push([b0, b1, t1]);
        tris.push([b0, t1, t0]);
        tris.push([bot_c, b1, b0]);
        tris.push([top_c, t0, t1]);
    }
    (pos, tris)
}

pub(super) fn polygon_area_signed(pts: &[[f64; 2]]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        sum += pts[i][0] * pts[j][1] - pts[j][0] * pts[i][1];
    }
    0.5 * sum
}

pub(super) fn point_in_polygon(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let yi = poly[i][1];
        let yj = poly[j][1];
        if (yi > pt[1]) != (yj > pt[1]) {
            let x_int = poly[i][0] + (pt[1] - yi) * (poly[j][0] - poly[i][0]) / (yj - yi);
            if pt[0] < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub(super) fn parse_loop_2d(val: &Value) -> Result<Vec<[f64; 2]>, String> {
    let items = crate::list(val)?;
    if items.len() < 3 {
        return Err("2D loop requires at least 3 vertices".into());
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let p: [f64; 2] = crate::vector(item)?;
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err("2D loop contains non-finite vertex".into());
        }
        out.push(p);
    }
    Ok(out)
}

pub(super) fn append_box_mesh(
    pos: &mut Vec<[f32; 3]>,
    tris: &mut Vec<[u32; 3]>,
    min: [f32; 3],
    max: [f32; 3],
) {
    let base = pos.len() as u32;
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    pos.extend_from_slice(&[
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
    ]);
    let faces: [[u32; 3]; 12] = [
        [0, 2, 1], [0, 3, 2], // -Z
        [4, 5, 6], [4, 6, 7], // +Z
        [0, 1, 5], [0, 5, 4], // -Y
        [2, 3, 7], [2, 7, 6], // +Y
        [0, 4, 7], [0, 7, 3], // -X
        [1, 2, 6], [1, 6, 5], // +X
    ];
    for f in faces {
        tris.push([base + f[0], base + f[1], base + f[2]]);
    }
}

pub(super) fn rec(map: BTreeMap<String, Value>) -> Value {
    Value::Record(map)
}
