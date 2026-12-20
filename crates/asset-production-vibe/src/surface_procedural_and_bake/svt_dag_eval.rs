//! Seamless toroidal noise and point-wise/apron DAG node operator evaluation
//! for WP-SOTA-13 SVT procedural cooking (`512^2`..`16384^2` + UDIM).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::svt_dag_recipe::{DagNodeSpec, MaterialDagRecipe};
use super::{clamp01, hash_3i, luma_linear, smoothstep};
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

pub(super) fn json_f32(
    params: &BTreeMap<String, JsonValue>,
    overrides: &BTreeMap<String, JsonValue>,
    key: &str,
    default: f32,
) -> f32 {
    for map in [overrides, params] {
        if let Some(v) = map.get(key) {
            if let Some(f) = v.as_f64() {
                let f32v = f as f32;
                if f32v.is_finite() {
                    return f32v;
                }
            }
        }
    }
    default
}

fn json_str<'a>(params: &'a BTreeMap<String, JsonValue>, key: &str, default: &'a str) -> &'a str {
    params.get(key).and_then(JsonValue::as_str).unwrap_or(default)
}

fn json_color4(v: Option<&JsonValue>, default: [f32; 4]) -> [f32; 4] {
    let Some(arr) = v.and_then(JsonValue::as_array) else {
        return default;
    };
    let mut out = default;
    for (i, item) in arr.iter().take(4).enumerate() {
        if let Some(f) = item.as_f64() {
            out[i] = clamp01(f as f32);
        }
    }
    out
}

/// Seamless toroidal value noise across `[0, udim_cols) x [0, udim_rows)` with zero seam errors.
#[inline]
fn svt_value_noise_2d(
    u: f64,
    v: f64,
    period: i32,
    udim_cols: i32,
    udim_rows: i32,
    seed: u32,
) -> f32 {
    let p = period.max(1);
    let px_wrap = (p * udim_cols.max(1)).max(1);
    let py_wrap = (p * udim_rows.max(1)).max(1);
    let x = u.rem_euclid(udim_cols.max(1) as f64) * p as f64;
    let y = v.rem_euclid(udim_rows.max(1) as f64) * p as f64;
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = (x - x0 as f64) as f32;
    let fy = (y - y0 as f64) as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let x0m = x0.rem_euclid(px_wrap);
    let y0m = y0.rem_euclid(py_wrap);
    let x1m = (x0 + 1).rem_euclid(px_wrap);
    let y1m = (y0 + 1).rem_euclid(py_wrap);
    let n00 = hash_3i(x0m, y0m, 0, seed);
    let n10 = hash_3i(x1m, y0m, 0, seed);
    let n01 = hash_3i(x0m, y1m, 0, seed);
    let n11 = hash_3i(x1m, y1m, 0, seed);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

/// Nyquist-aware multi-octave seamless fBm supporting up to `16384^2` micro-detail without aliasing.
fn svt_fbm_2d(
    u: f64,
    v: f64,
    base_period: i32,
    octaves: u32,
    persistence: f32,
    nyquist_limit: i32,
    udim_cols: i32,
    udim_rows: i32,
    seed: u32,
) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut norm = 0.0f32;
    let mut period = base_period.max(1);
    let nyq = nyquist_limit.max(2);
    let gain = persistence.clamp(0.25, 0.85);
    for oct in 0..octaves.clamp(1, 14) {
        if oct > 0 && period > nyq {
            break;
        }
        let fade = if oct > 0 && period * 2 > nyq {
            clamp01((nyq as f32 / period as f32) - 0.5) * 2.0
        } else {
            1.0
        };
        let w = amp * fade.clamp(0.25, 1.0);
        sum += w
            * svt_value_noise_2d(
                u,
                v,
                period,
                udim_cols,
                udim_rows,
                seed.wrapping_add(oct * 1013),
            );
        norm += w;
        amp *= gain;
        period = (period * 2).min(8192);
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

fn svt_voronoi_2d(
    u: f64,
    v: f64,
    cells: i32,
    udim_cols: i32,
    udim_rows: i32,
    seed: u32,
) -> f32 {
    let c = cells.max(1);
    let cx_wrap = (c * udim_cols.max(1)).max(1);
    let cy_wrap = (c * udim_rows.max(1)).max(1);
    let x = u.rem_euclid(udim_cols.max(1) as f64) * c as f64;
    let y = v.rem_euclid(udim_rows.max(1) as f64) * c as f64;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let mut min_d2 = 9.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = (ix + dx).rem_euclid(cx_wrap);
            let cy = (iy + dy).rem_euclid(cy_wrap);
            let jx = hash_3i(cx, cy, 1, seed);
            let jy = hash_3i(cx, cy, 2, seed);
            let px = (ix + dx) as f32 + jx;
            let py = (iy + dy) as f32 + jy;
            let d2 = (px - x as f32) * (px - x as f32) + (py - y as f32) * (py - y as f32);
            if d2 < min_d2 {
                min_d2 = d2;
            }
        }
    }
    clamp01(min_d2.sqrt())
}

pub(super) struct EvalCtx<'a> {
    pub recipe: &'a MaterialDagRecipe,
    pub by_id: BTreeMap<&'a str, &'a DagNodeSpec>,
    pub mip_w: u32,
    pub mip_h: u32,
    pub udim_u: u32,
    pub udim_v: u32,
    pub nyquist: i32,
}

impl<'a> EvalCtx<'a> {
    #[inline]
    pub(super) fn uv_for(&self, gx: i32, gy: i32) -> (f64, f64) {
        let u = f64::from(self.udim_u) + f64::from(gx) / f64::from(self.mip_w);
        let v = f64::from(self.udim_v) + f64::from(gy) / f64::from(self.mip_h);
        (u, v)
    }

    pub(super) fn eval_point(&self, node_id: &str, u: f64, v: f64, depth: u32) -> [f32; 4] {
        if depth > 48 {
            return [0.5, 0.5, 0.5, 1.0];
        }
        let Some(node) = self.by_id.get(node_id).copied() else {
            return [0.5, 0.5, 0.5, 1.0];
        };
        let du = 1.0 / f64::from(self.mip_w);
        let dv = 1.0 / f64::from(self.mip_h);
        let inp = |idx: usize, uu: f64, vv: f64| -> [f32; 4] {
            node.inputs
                .get(idx)
                .map(|id| self.eval_point(id, uu, vv, depth + 1))
                .unwrap_or([0.5, 0.5, 0.5, 1.0])
        };
        self.eval_op(node, u, v, du, dv, inp)
    }

    pub(super) fn eval_op<F>(
        &self,
        node: &DagNodeSpec,
        u: f64,
        v: f64,
        du: f64,
        dv: f64,
        mut sample_input: F,
    ) -> [f32; 4]
    where
        F: FnMut(usize, f64, f64) -> [f32; 4],
    {
        let p = &node.params;
        let ov = &self.recipe.params;
        let uc = self.recipe.udim_cols as i32;
        let ur = self.recipe.udim_rows as i32;
        let seed = self.recipe.seed;

        match node.op.as_str() {
            "uniform" | "uniform_color" => json_color4(p.get("color"), [0.5, 0.5, 0.5, 1.0]),
            "input_bitmap" | "bitmap" => [0.5, 0.5, 0.5, 1.0],
            "noise_perlin" | "perlin" | "fbm" => {
                let scale = json_f32(p, ov, "scale", 4.0).clamp(1.0, 256.0) as i32;
                let octaves = json_f32(p, ov, "octaves", 6.0).clamp(1.0, 14.0) as u32;
                let persistence = json_f32(p, ov, "persistence", 0.55);
                let val = svt_fbm_2d(u, v, scale, octaves, persistence, self.nyquist, uc, ur, seed);
                [val, val, val, 1.0]
            }
            "noise_voronoi" | "voronoi" | "cells" => {
                let scale = json_f32(p, ov, "scale", 6.0).clamp(1.0, 256.0) as i32;
                let val = svt_voronoi_2d(u, v, scale, uc, ur, seed);
                [val, val, val, 1.0]
            }
            "brick" | "bricks" => {
                let rows = f64::from(json_f32(p, ov, "rows", 4.0).clamp(1.0, 64.0));
                let cols = f64::from(json_f32(p, ov, "cols", 2.0).clamp(1.0, 64.0));
                let mortar = json_f32(p, ov, "mortar", 0.06).clamp(0.0, 0.4);
                let row = (v * rows).floor() as i32;
                let stagger = if row.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                let fu = (u * cols + stagger).rem_euclid(1.0) as f32;
                let fv = (v * rows).rem_euclid(1.0) as f32;
                let edge = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
                let mask = smoothstep(mortar * 0.5, mortar, edge);
                let col_idx =
                    ((u * cols + stagger).floor() as i32).rem_euclid((cols as i32 * uc).max(1));
                let row_idx = row.rem_euclid((rows as i32 * ur).max(1));
                let shade = 0.8 + 0.2 * hash_3i(col_idx, row_idx, 0, seed);
                let val = mask * shade;
                [val, val, val, 1.0]
            }
            "checker" => {
                let tiles = f64::from(json_f32(p, ov, "tiles", 4.0).clamp(1.0, 64.0));
                let cx = (u * tiles).floor() as i32;
                let cy = (v * tiles).floor() as i32;
                let val = if (cx + cy).rem_euclid(2) == 0 { 1.0 } else { 0.0 };
                [val, val, val, 1.0]
            }
            "blend" => {
                let b = sample_input(0, u, v);
                let f = sample_input(1, u, v);
                let m = if node.inputs.len() >= 3 {
                    sample_input(2, u, v)[0]
                } else {
                    1.0
                } * json_f32(p, ov, "opacity", 1.0).clamp(0.0, 1.0);
                let mode = json_str(p, "mode", "copy");
                let mut res = [0.0f32; 4];
                for c in 0..3 {
                    let blended = match mode {
                        "add" => clamp01(b[c] + f[c]),
                        "subtract" => clamp01(b[c] - f[c]),
                        "multiply" => clamp01(b[c] * f[c]),
                        "screen" => clamp01(1.0 - (1.0 - b[c]) * (1.0 - f[c])),
                        "max" | "lighten" => b[c].max(f[c]),
                        "min" | "darken" => b[c].min(f[c]),
                        "overlay" => {
                            if b[c] < 0.5 {
                                2.0 * b[c] * f[c]
                            } else {
                                1.0 - 2.0 * (1.0 - b[c]) * (1.0 - f[c])
                            }
                        }
                        _ => f[c],
                    };
                    res[c] = clamp01(b[c] + (blended - b[c]) * m);
                }
                res[3] = 1.0;
                res
            }
            "levels" => {
                let s = sample_input(0, u, v);
                let in_low = json_f32(p, ov, "in_low", 0.0).clamp(0.0, 0.99);
                let in_high = json_f32(p, ov, "in_high", 1.0).clamp(in_low + 1e-4, 1.0);
                let gamma = json_f32(p, ov, "gamma", 1.0).clamp(0.05, 10.0);
                let out_low = json_f32(p, ov, "out_low", 0.0).clamp(0.0, 1.0);
                let out_high = json_f32(p, ov, "out_high", 1.0).clamp(0.0, 1.0);
                let mut res = [0.0f32; 4];
                for c in 0..3 {
                    let t = clamp01((s[c] - in_low) / (in_high - in_low)).powf(1.0 / gamma);
                    res[c] = clamp01(out_low + t * (out_high - out_low));
                }
                res[3] = s[3];
                res
            }
            "hsl" => {
                let s = sample_input(0, u, v);
                let sat = json_f32(p, ov, "saturation", 1.0).clamp(0.0, 3.0);
                let light = json_f32(p, ov, "lightness", 0.0).clamp(-1.0, 1.0);
                let l = luma_linear([s[0], s[1], s[2]]);
                [
                    clamp01(l + (s[0] - l) * sat + light),
                    clamp01(l + (s[1] - l) * sat + light),
                    clamp01(l + (s[2] - l) * sat + light),
                    s[3],
                ]
            }
            "blur" | "directional_blur" => {
                let radius = json_f32(p, ov, "radius", 1.0).clamp(1.0, 8.0) as i32;
                let angle = f64::from(json_f32(p, ov, "angle_deg", 0.0).to_radians());
                let (dx_dir, dy_dir) = (angle.cos(), angle.sin());
                let mut acc = [0.0f32; 4];
                let mut cnt = 0.0f32;
                if node.op == "directional_blur" {
                    for k in -radius..=radius {
                        let s = sample_input(
                            0,
                            u + dx_dir * f64::from(k) * du,
                            v + dy_dir * f64::from(k) * dv,
                        );
                        for c in 0..4 {
                            acc[c] += s[c];
                        }
                        cnt += 1.0;
                    }
                } else {
                    for ky in -radius..=radius {
                        for kx in -radius..=radius {
                            let s = sample_input(0, u + f64::from(kx) * du, v + f64::from(ky) * dv);
                            for c in 0..4 {
                                acc[c] += s[c];
                            }
                            cnt += 1.0;
                        }
                    }
                }
                [acc[0] / cnt, acc[1] / cnt, acc[2] / cnt, acc[3] / cnt]
            }
            "warp" | "directional_warp" => {
                let intensity = f64::from(json_f32(p, ov, "intensity", 0.08).clamp(-1.0, 1.0));
                let angle = f64::from(json_f32(p, ov, "angle_deg", 0.0).to_radians());
                let (d_u, d_v) = if node.op == "directional_warp" {
                    let d = f64::from(sample_input(1, u, v)[0] - 0.5);
                    (angle.cos() * d * intensity, angle.sin() * d * intensity)
                } else {
                    let gx = f64::from(sample_input(1, u + du, v)[0] - sample_input(1, u - du, v)[0]);
                    let gy = f64::from(sample_input(1, u, v + dv)[0] - sample_input(1, u, v - dv)[0]);
                    (gx * intensity, gy * intensity)
                };
                sample_input(0, u + d_u, v + d_v)
            }
            "gradient_map" => {
                let s = sample_input(0, u, v);
                let low = json_color4(p.get("low_color"), [0.05, 0.05, 0.05, 1.0]);
                let high = json_color4(p.get("high_color"), [0.9, 0.85, 0.8, 1.0]);
                let t = clamp01(luma_linear([s[0], s[1], s[2]]));
                [
                    low[0] + (high[0] - low[0]) * t,
                    low[1] + (high[1] - low[1]) * t,
                    low[2] + (high[2] - low[2]) * t,
                    1.0,
                ]
            }
            "grayscale" | "grayscale_conversion" => {
                let s = sample_input(0, u, v);
                let g = clamp01(luma_linear([s[0], s[1], s[2]]));
                [g, g, g, 1.0]
            }
            "normal" => {
                let strength = json_f32(p, ov, "intensity", 2.0).clamp(0.0, 50.0);
                let scale = strength * (self.mip_w as f32 / 256.0).sqrt().clamp(0.5, 4.0);
                let center_h = clamp01(sample_input(0, u, v)[0]);
                let l = sample_input(0, u - du, v)[0];
                let r = sample_input(0, u + du, v)[0];
                let t = sample_input(0, u, v - dv)[0];
                let b = sample_input(0, u, v + dv)[0];
                let nx = -(r - l) * scale;
                let mut ny = (b - t) * scale;
                if self.recipe.normal_convention.eq_ignore_ascii_case("directx") {
                    ny = -ny;
                }
                let inv = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
                [
                    nx * inv * 0.5 + 0.5,
                    ny * inv * 0.5 + 0.5,
                    inv * 0.5 + 0.5,
                    center_h,
                ]
            }
            "channels_shuffle" => {
                let a = sample_input(0, u, v);
                let b = sample_input(1, u, v);
                let map = json_str(p, "map", "r0,g0,b0,a0");
                let specs: Vec<&str> = map.split(',').collect();
                let mut px = [0.0f32, 0.0, 0.0, 1.0];
                for ch in 0..4 {
                    let s = specs.get(ch).copied().unwrap_or("a0").trim();
                    let src_px = if s.ends_with('1') { b } else { a };
                    px[ch] = match s.chars().next().unwrap_or('a') {
                        'r' => src_px[0],
                        'g' => src_px[1],
                        'b' => src_px[2],
                        '1' => 1.0,
                        '0' => 0.0,
                        _ => src_px[3],
                    };
                }
                px
            }
            _ => sample_input(0, u, v),
        }
    }
}
