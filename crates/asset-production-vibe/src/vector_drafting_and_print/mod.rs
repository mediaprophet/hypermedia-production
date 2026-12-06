//! Clean-room implementations of Wave 3E vector blends, perspective grids,
//! Coons gradient meshes, print preflight & tiling, kashida/type-on-path,
//! OVERKILL & island hatching, DXF/EPS interchange, and paper-space CTB/STB plotting.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod drafting_and_print;
mod vector_blends_and_mesh;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) fn opt_str<'a>(args: &'a Args, key: &str, default: &'a str) -> Result<&'a str, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => crate::text(v),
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

pub(super) fn parse_pts_2d(val: &Value) -> Result<Vec<[f64; 2]>, String> {
    let items = crate::list(val)?;
    if items.len() < 2 {
        return Err("2D path requires at least 2 points".into());
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let p: [f64; 2] = crate::vector(item)?;
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err("2D path contains non-finite coordinate".into());
        }
        out.push(p);
    }
    Ok(out)
}

pub(super) fn parse_rgb(val: Option<&Value>, default: [f32; 3]) -> Result<[f32; 3], String> {
    match val {
        None => Ok(default),
        Some(v) => {
            let c: [f64; 3] = crate::vector(v)?;
            Ok([
                (c[0] as f32).clamp(0.0, 1.0),
                (c[1] as f32).clamp(0.0, 1.0),
                (c[2] as f32).clamp(0.0, 1.0),
            ])
        }
    }
}

pub(super) fn point_in_poly(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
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

pub(super) fn rec(map: BTreeMap<String, Value>) -> Value {
    Value::Record(map)
}
