//! Clean-room implementations of Wave 3C surface procedural material DAG,
//! FX-Map/processor evaluation, SBS/MCMAT transcoding, high-to-low cage mesh-map baking,
//! UV seam padding, smart mask generation, 3D pattern projection, height-to-normal,
//! PBR albedo validation, and template-driven texture-set export.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod cage_bake_and_pad;
pub mod hmc_chronicle_packager;
mod masks_and_projection;
mod material_dag;
pub mod svt_dag_cook;
mod svt_dag_eval;
pub mod svt_dag_recipe;
pub mod svt_exr;
pub mod svt_formats;
pub mod svt_ktx2;
mod svt_pyramid_cook;
mod validate_and_export;

#[cfg(test)]
mod svt_dag_cook_negative_tests;
#[cfg(test)]
mod svt_dag_cook_tests;
#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) const MAX_SURFACE_DIM: u32 = 1024;

#[inline]
pub(super) fn clamp01(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
pub(super) fn u8_from_unit(v: f32) -> u8 {
    (clamp01(v) * 255.0 + 0.5) as u8
}

#[inline]
pub(super) fn unit_from_u8(v: u8) -> f32 {
    f32::from(v) / 255.0
}

#[inline]
pub(super) fn srgb_to_linear(v: f32) -> f32 {
    let v = clamp01(v);
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
pub(super) fn linear_to_srgb(v: f32) -> f32 {
    let v = clamp01(v);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
pub(super) fn luma_linear(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

#[inline]
pub(super) fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
pub(super) fn hash_3i(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let h = hash_u32(
        (x as u32)
            .wrapping_mul(0x9e37_79b1)
            ^ (y as u32).wrapping_mul(0x85eb_ca77)
            ^ (z as u32).wrapping_mul(0xc2b2_ae3d)
            ^ seed,
    );
    (h as f32) / (u32::MAX as f32)
}

#[inline]
pub(super) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() < 1e-8 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = clamp01((x - edge0) / denom);
    t * t * (3.0 - 2.0 * t)
}

/// Seamless periodic 2D value noise on a toroidal `[0, period)^2` integer lattice.
pub(super) fn periodic_value_noise_2d(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let p = period.max(1);
    let pf = p as f32;
    let x = u.rem_euclid(1.0) * pf;
    let y = v.rem_euclid(1.0) * pf;
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let x1 = (x0 + 1).rem_euclid(p);
    let y1 = (y0 + 1).rem_euclid(p);
    let x0m = x0.rem_euclid(p);
    let y0m = y0.rem_euclid(p);
    let n00 = hash_3i(x0m, y0m, 0, seed);
    let n10 = hash_3i(x1, y0m, 0, seed);
    let n01 = hash_3i(x0m, y1, 0, seed);
    let n11 = hash_3i(x1, y1, 0, seed);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

/// Seamless multi-octave toroidal fBm in `[0, 1]`.
pub(super) fn periodic_fbm_2d(u: f32, v: f32, base_period: i32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut norm = 0.0f32;
    let mut period = base_period.max(1);
    for oct in 0..octaves.clamp(1, 8) {
        sum += amp * periodic_value_noise_2d(u, v, period, seed.wrapping_add(oct * 1013));
        norm += amp;
        amp *= 0.5;
        period = (period * 2).min(4096);
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

/// Seamless toroidal Worley/Voronoi F1 distance in `[0, 1]`.
pub(super) fn periodic_voronoi_2d(u: f32, v: f32, cells: i32, seed: u32) -> f32 {
    let c = cells.max(1);
    let cf = c as f32;
    let x = u.rem_euclid(1.0) * cf;
    let y = v.rem_euclid(1.0) * cf;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let mut min_d2 = 9.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = (ix + dx).rem_euclid(c);
            let cy = (iy + dy).rem_euclid(c);
            let jx = hash_3i(cx, cy, 1, seed);
            let jy = hash_3i(cx, cy, 2, seed);
            let px = (ix + dx) as f32 + jx;
            let py = (iy + dy) as f32 + jy;
            let d2 = (px - x) * (px - x) + (py - y) * (py - y);
            if d2 < min_d2 {
                min_d2 = d2;
            }
        }
    }
    clamp01(min_d2.sqrt())
}

/// 3D value noise for seamless world-space procedural projections and smart masks.
pub(super) fn value_noise_3d(p: [f32; 3], seed: u32) -> f32 {
    let x0 = p[0].floor() as i32;
    let y0 = p[1].floor() as i32;
    let z0 = p[2].floor() as i32;
    let fx = p[0] - x0 as f32;
    let fy = p[1] - y0 as f32;
    let fz = p[2] - z0 as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let sz = fz * fz * (3.0 - 2.0 * fz);

    let mut c = [0.0f32; 8];
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                c[(dz << 2) | (dy << 1) | dx] =
                    hash_3i(x0 + dx as i32, y0 + dy as i32, z0 + dz as i32, seed);
            }
        }
    }
    let c00 = c[0] + (c[1] - c[0]) * sx;
    let c10 = c[2] + (c[3] - c[2]) * sx;
    let c01 = c[4] + (c[5] - c[4]) * sx;
    let c11 = c[6] + (c[7] - c[6]) * sx;
    let c0 = c00 + (c10 - c00) * sy;
    let c1 = c01 + (c11 - c01) * sy;
    c0 + (c1 - c0) * sz
}

pub(super) fn fbm_3d(p: [f32; 3], octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut norm = 0.0f32;
    let mut freq = 1.0f32;
    for oct in 0..octaves.clamp(1, 6) {
        sum += amp
            * value_noise_3d(
                [p[0] * freq, p[1] * freq, p[2] * freq],
                seed.wrapping_add(oct * 7919),
            );
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

pub(super) fn sample_toroidal_rgba(
    w: u32,
    h: u32,
    pixels: &[[u8; 4]],
    u: f32,
    v: f32,
) -> [f32; 4] {
    if w == 0 || h == 0 || pixels.is_empty() {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let x = (u.rem_euclid(1.0) * w as f32).floor() as usize % w as usize;
    let y = (v.rem_euclid(1.0) * h as f32).floor() as usize % h as usize;
    let p = pixels[y * w as usize + x];
    [
        unit_from_u8(p[0]),
        unit_from_u8(p[1]),
        unit_from_u8(p[2]),
        unit_from_u8(p[3]),
    ]
}

pub(super) fn encode_rgba8_png(w: u32, h: u32, pixels: &[[u8; 4]]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc
            .write_header()
            .map_err(|e| format!("PNG header error: {e}"))?;
        let flat: Vec<u8> = pixels.iter().flat_map(|p| *p).collect();
        writer
            .write_image_data(&flat)
            .map_err(|e| format!("PNG write error: {e}"))?;
    }
    Ok(out)
}

pub(super) fn encode_rgba16_png(w: u32, h: u32, pixels: &[[u16; 4]]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Sixteen);
        let mut writer = enc
            .write_header()
            .map_err(|e| format!("PNG16 header error: {e}"))?;
        let mut flat = Vec::with_capacity(pixels.len() * 8);
        for p in pixels {
            for &ch in p {
                flat.extend_from_slice(&ch.to_be_bytes());
            }
        }
        writer
            .write_image_data(&flat)
            .map_err(|e| format!("PNG16 write error: {e}"))?;
    }
    Ok(out)
}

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

pub(super) fn opt_u32(args: &Args, key: &str, default: u32, min: u32, max: u32) -> Result<u32, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let n = crate::integer(v, key)?;
            if n < min as usize || n > max as usize {
                return Err(format!("'{key}' ({n}) out of bounds [{min}..={max}]"));
            }
            Ok(n as u32)
        }
    }
}

pub(super) fn val_f32(v: &Value, key: &str) -> Result<f32, String> {
    match v {
        Value::F64(f) => Ok(*f as f32),
        Value::I64(i) => Ok(*i as f32),
        Value::U64(u) => Ok(*u as f32),
        _ => Err(format!("Expected numeric value for '{key}'")),
    }
}

pub(super) fn store_encoded_resource(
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

pub(super) fn record_from_map(map: BTreeMap<String, Value>) -> Value {
    Value::Record(map)
}

/// Smooth Jakob-Hanika (2019) style visible-spectrum quadratic sigmoid uplift `[c0, c1, c2]`
/// from linear Rec.709 RGB, guaranteed energy-conserving on `[380..780 nm]`.
pub(super) fn uplift_rgb_to_jakob_spectral(rgb: [f32; 3]) -> [f32; 3] {
    let r = clamp01(rgb[0]).clamp(1e-4, 1.0 - 1e-4);
    let g = clamp01(rgb[1]).clamp(1e-4, 1.0 - 1e-4);
    let b = clamp01(rgb[2]).clamp(1e-4, 1.0 - 1e-4);
    // Logit-space quadratic fit over normalized wavelength t in [-1, 1] (380..780 nm)
    let logit = |x: f32| (x / (1.0 - x)).ln();
    let lb = logit(b); // ~450 nm (t = -0.65)
    let lg = logit(g); // ~550 nm (t =  0.00)
    let lr = logit(r); // ~650 nm (t = +0.65)
    let c2 = lg;
    let c1 = (lr - lb) / 1.30;
    let c0 = (lr + lb - 2.0 * lg) / (2.0 * 0.65 * 0.65);
    [c0, c1, c2]
}

/// Evaluate uplifted spectral reflectance `R(lambda)` at wavelength `lambda_nm` in `[380, 780]`.
pub(super) fn eval_jakob_reflectance(coeffs: [f32; 3], lambda_nm: f32) -> f32 {
    let t = (lambda_nm - 580.0) / 200.0;
    let x = coeffs[0] * t * t + coeffs[1] * t + coeffs[2];
    if !x.is_finite() {
        return 0.5;
    }
    1.0 / (1.0 + (-x).exp())
}

/// Validate EMF Schema 134 `epistemic_class` and `emf_standpoint` fail-closed.
/// `VIS_ONLY` (default for uplifted RGB/procedural PBR priors) rejects non-visible standpoints.
pub(crate) fn build_emf_surface_binding(
    label: &str,
    mean_linear_rgb: [f32; 3],
    epistemic_class: &str,
    standpoint: &str,
) -> Result<Value, String> {
    use sha2::{Digest, Sha256};

    let (canonical_epistemic, validity_mask): (&str, u8) = match epistemic_class {
        "VIS_ONLY" | "UpliftedRgbPrior" => ("VIS_ONLY", 0x01),
        "EMPIRICAL" | "CalibratedMeasurement" => ("EMPIRICAL", 0x3F),
        "BIOPHYSICAL_PROSPECT" | "MODEL_ESTIMATE" => ("BIOPHYSICAL_PROSPECT", 0x3F),
        "HYPOTHESIS" => ("HYPOTHESIS", 0x01),
        "COUNTERFACTUAL" => ("COUNTERFACTUAL", 0x01),
        "FICTIONAL" => ("FICTIONAL", 0x01),
        other => return Err(format!("Unsupported EMF epistemic_class '{other}'")),
    };

    let requires_non_visible = matches!(
        standpoint,
        "ThermalLwIr" | "ThermalMwIr" | "SwIr" | "Nir" | "UvInsect" | "RfRadar" | "XRay"
    );
    if (validity_mask & 0x3E) == 0 && requires_non_visible {
        return Err(format!(
            "EMF Schema 134 fail-closed: epistemic_class '{canonical_epistemic}' (VIS_ONLY) cannot project non-visible standpoint '{standpoint}'"
        ));
    }

    let jakob = uplift_rgb_to_jakob_spectral(mean_linear_rgb);
    let mut hasher = Sha256::new();
    hasher.update(b"qualia:emf:schema134:surface:v1\0");
    hasher.update(label.as_bytes());
    hasher.update([validity_mask]);
    for c in jakob {
        hasher.update(c.to_le_bytes());
    }
    let digest = format!("{:x}", hasher.finalize());

    Ok(record_from_map(BTreeMap::from([
        ("schema".into(), Value::String("qualia.emf.schema134/v1".into())),
        ("epistemic_class".into(), Value::String(canonical_epistemic.to_string())),
        ("validity_mask".into(), Value::U64(u64::from(validity_mask))),
        ("default_standpoint".into(), Value::String(standpoint.to_string())),
        (
            "jakob_coeffs".into(),
            Value::List(jakob.into_iter().map(|c| Value::F64(f64::from(c))).collect()),
        ),
        ("emf_digest_sha256".into(), Value::String(digest)),
    ])))
}

pub(super) fn mean_linear_rgb_from_rgba8(pixels: &[[u8; 4]]) -> [f32; 3] {
    if pixels.is_empty() {
        return [0.5, 0.5, 0.5];
    }
    let mut acc = [0.0f64; 3];
    for p in pixels {
        acc[0] += f64::from(srgb_to_linear(unit_from_u8(p[0])));
        acc[1] += f64::from(srgb_to_linear(unit_from_u8(p[1])));
        acc[2] += f64::from(srgb_to_linear(unit_from_u8(p[2])));
    }
    let inv = 1.0 / pixels.len() as f64;
    [(acc[0] * inv) as f32, (acc[1] * inv) as f32, (acc[2] * inv) as f32]
}
