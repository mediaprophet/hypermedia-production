//! Clean-room procedural material DAG evaluator (`cook_material_graph`),
//! iterative FX-Map & Pixel/Value Processor (`eval_fx_pattern`), and
//! SBS XML / portable `.mcmat` v2 transcoder (`transcode_sbs_mcmat`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, record, required, text};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use vibe::Value;

#[derive(Clone)]
struct Lattice {
    w: u32,
    h: u32,
    /// Linear RGBA f32 pixels in `[0, 1]`.
    px: Vec<[f32; 4]>,
}

impl Lattice {
    fn filled(w: u32, h: u32, c: [f32; 4]) -> Self {
        Self {
            w,
            h,
            px: vec![c; (w * h) as usize],
        }
    }

    fn sample_wrap(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u.rem_euclid(1.0) * self.w as f32).floor() as usize % self.w as usize;
        let y = (v.rem_euclid(1.0) * self.h as f32).floor() as usize % self.h as usize;
        self.px[y * self.w as usize + x]
    }

    fn to_rgba8(&self) -> Vec<[u8; 4]> {
        self.px
            .iter()
            .map(|p| [u8_from_unit(p[0]), u8_from_unit(p[1]), u8_from_unit(p[2]), u8_from_unit(p[3])])
            .collect()
    }
}

fn parse_color4(v: Option<&Value>, default: [f32; 4]) -> [f32; 4] {
    let Some(Value::List(items)) = v else {
        return default;
    };
    let mut out = default;
    for (i, item) in items.iter().take(4).enumerate() {
        if let Ok(f) = val_f32(item, "color") {
            out[i] = clamp01(f);
        }
    }
    out
}

fn node_f32(params: &BTreeMap<String, Value>, overrides: &BTreeMap<String, Value>, key: &str, default: f32) -> f32 {
    if let Some(v) = overrides.get(key) {
        if let Ok(f) = val_f32(v, key) {
            return if f.is_finite() { f } else { default };
        }
    }
    if let Some(v) = params.get(key) {
        if let Ok(f) = val_f32(v, key) {
            return if f.is_finite() { f } else { default };
        }
    }
    default
}

fn topo_sort(
    nodes: &BTreeMap<String, (String, BTreeMap<String, Value>, Vec<String>)>,
) -> Result<Vec<String>, String> {
    let mut state: BTreeMap<String, u8> = BTreeMap::new(); // 0=unvisited, 1=visiting, 2=done
    let mut order = Vec::with_capacity(nodes.len());

    fn visit(
        id: &str,
        nodes: &BTreeMap<String, (String, BTreeMap<String, Value>, Vec<String>)>,
        state: &mut BTreeMap<String, u8>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        match state.get(id).copied().unwrap_or(0) {
            2 => return Ok(()),
            1 => return Err(format!("Cycle detected in procedural material graph at node '{id}'")),
            _ => {}
        }
        state.insert(id.to_string(), 1);
        if let Some((_, _, deps)) = nodes.get(id) {
            for dep in deps {
                if nodes.contains_key(dep) {
                    visit(dep, nodes, state, order)?;
                }
            }
        }
        state.insert(id.to_string(), 2);
        order.push(id.to_string());
        Ok(())
    }

    for id in nodes.keys() {
        visit(id, nodes, &mut state, &mut order)?;
    }
    Ok(order)
}

fn eval_material_node(
    op: &str,
    w: u32,
    h: u32,
    seed: u32,
    params: &BTreeMap<String, Value>,
    overrides: &BTreeMap<String, Value>,
    deps: &[String],
    evaluated: &BTreeMap<String, Lattice>,
    external_inputs: &BTreeMap<String, Lattice>,
) -> Result<Lattice, String> {
    let input_at = |idx: usize| -> Lattice {
        deps.get(idx)
            .and_then(|k| evaluated.get(k).or_else(|| external_inputs.get(k)))
            .cloned()
            .unwrap_or_else(|| Lattice::filled(w, h, [0.5, 0.5, 0.5, 1.0]))
    };

    let n = (w * h) as usize;
    let mut out = vec![[0.0f32; 4]; n];

    match op {
        "uniform" | "uniform_color" => {
            let c = parse_color4(params.get("color"), [0.5, 0.5, 0.5, 1.0]);
            return Ok(Lattice::filled(w, h, c));
        }
        "input_bitmap" | "bitmap" => {
            let key = params.get("input_key").and_then(|v| text(v).ok()).unwrap_or("");
            if let Some(ext) = external_inputs.get(key) {
                return Ok(ext.clone());
            }
            return Ok(Lattice::filled(w, h, [0.5, 0.5, 0.5, 1.0]));
        }
        "noise_perlin" | "perlin" | "fbm" => {
            let scale = node_f32(params, overrides, "scale", 4.0).clamp(1.0, 128.0) as i32;
            let octaves = node_f32(params, overrides, "octaves", 4.0).clamp(1.0, 8.0) as u32;
            for y in 0..h {
                for x in 0..w {
                    let v = periodic_fbm_2d(x as f32 / w as f32, y as f32 / h as f32, scale, octaves, seed);
                    out[(y * w + x) as usize] = [v, v, v, 1.0];
                }
            }
        }
        "noise_voronoi" | "voronoi" | "cells" => {
            let scale = node_f32(params, overrides, "scale", 6.0).clamp(1.0, 128.0) as i32;
            for y in 0..h {
                for x in 0..w {
                    let v = periodic_voronoi_2d(x as f32 / w as f32, y as f32 / h as f32, scale, seed);
                    out[(y * w + x) as usize] = [v, v, v, 1.0];
                }
            }
        }
        "brick" | "bricks" => {
            let rows = node_f32(params, overrides, "rows", 4.0).clamp(1.0, 64.0);
            let cols = node_f32(params, overrides, "cols", 2.0).clamp(1.0, 64.0);
            let mortar = node_f32(params, overrides, "mortar", 0.06).clamp(0.0, 0.4);
            for y in 0..h {
                for x in 0..w {
                    let u = x as f32 / w as f32;
                    let v = y as f32 / h as f32;
                    let row = (v * rows).floor() as i32;
                    let stagger = if row.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                    let fu = (u * cols + stagger).rem_euclid(1.0);
                    let fv = (v * rows).rem_euclid(1.0);
                    let edge = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
                    let mask = smoothstep(mortar * 0.5, mortar, edge);
                    let shade = 0.8 + 0.2 * hash_3i((u * cols + stagger).floor() as i32, row, 0, seed);
                    let val = mask * shade;
                    out[(y * w + x) as usize] = [val, val, val, 1.0];
                }
            }
        }
        "checker" => {
            let tiles = node_f32(params, overrides, "tiles", 4.0).clamp(1.0, 64.0);
            for y in 0..h {
                for x in 0..w {
                    let cx = ((x as f32 / w as f32) * tiles).floor() as i32;
                    let cy = ((y as f32 / h as f32) * tiles).floor() as i32;
                    let v = if (cx + cy).rem_euclid(2) == 0 { 1.0 } else { 0.0 };
                    out[(y * w + x) as usize] = [v, v, v, 1.0];
                }
            }
        }
        "blend" => {
            let bg = input_at(0);
            let fg = input_at(1);
            let mask_opt = deps.get(2).and_then(|k| evaluated.get(k));
            let opacity = node_f32(params, overrides, "opacity", 1.0).clamp(0.0, 1.0);
            let mode = params.get("mode").and_then(|v| text(v).ok()).unwrap_or("copy");
            for i in 0..n {
                let b = bg.px[i];
                let f = fg.px[i];
                let m = mask_opt.map(|ml| ml.px[i][0]).unwrap_or(1.0) * opacity;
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
                            if b[c] < 0.5 { 2.0 * b[c] * f[c] } else { 1.0 - 2.0 * (1.0 - b[c]) * (1.0 - f[c]) }
                        }
                        _ => f[c],
                    };
                    res[c] = clamp01(b[c] + (blended - b[c]) * m);
                }
                res[3] = 1.0;
                out[i] = res;
            }
        }
        "levels" => {
            let src = input_at(0);
            let in_low = node_f32(params, overrides, "in_low", 0.0).clamp(0.0, 0.99);
            let in_high = node_f32(params, overrides, "in_high", 1.0).clamp(in_low + 1e-4, 1.0);
            let gamma = node_f32(params, overrides, "gamma", 1.0).clamp(0.05, 10.0);
            let out_low = node_f32(params, overrides, "out_low", 0.0).clamp(0.0, 1.0);
            let out_high = node_f32(params, overrides, "out_high", 1.0).clamp(0.0, 1.0);
            for i in 0..n {
                let p = src.px[i];
                for c in 0..3 {
                    let t = clamp01((p[c] - in_low) / (in_high - in_low)).powf(1.0 / gamma);
                    out[i][c] = clamp01(out_low + t * (out_high - out_low));
                }
                out[i][3] = p[3];
            }
        }
        "hsl" => {
            let src = input_at(0);
            let sat_scale = node_f32(params, overrides, "saturation", 1.0).clamp(0.0, 3.0);
            let light_shift = node_f32(params, overrides, "lightness", 0.0).clamp(-1.0, 1.0);
            for i in 0..n {
                let p = src.px[i];
                let l = luma_linear([p[0], p[1], p[2]]);
                for c in 0..3 {
                    out[i][c] = clamp01(l + (p[c] - l) * sat_scale + light_shift);
                }
                out[i][3] = p[3];
            }
        }
        "blur" | "directional_blur" => {
            let src = input_at(0);
            let radius = node_f32(params, overrides, "radius", 1.0).clamp(1.0, 8.0) as i32;
            let angle = node_f32(params, overrides, "angle_deg", 0.0).to_radians();
            let is_dir = op == "directional_blur";
            let (dx_dir, dy_dir) = (angle.cos(), angle.sin());
            for y in 0..h {
                for x in 0..w {
                    let mut acc = [0.0f32; 4];
                    let mut cnt = 0.0f32;
                    if is_dir {
                        for k in -radius..=radius {
                            let u = (x as f32 + dx_dir * k as f32) / w as f32;
                            let v = (y as f32 + dy_dir * k as f32) / h as f32;
                            let s = src.sample_wrap(u, v);
                            for c in 0..4 { acc[c] += s[c]; }
                            cnt += 1.0;
                        }
                    } else {
                        for ky in -radius..=radius {
                            for kx in -radius..=radius {
                                let u = (x as f32 + kx as f32) / w as f32;
                                let v = (y as f32 + ky as f32) / h as f32;
                                let s = src.sample_wrap(u, v);
                                for c in 0..4 { acc[c] += s[c]; }
                                cnt += 1.0;
                            }
                        }
                    }
                    out[(y * w + x) as usize] = [acc[0] / cnt, acc[1] / cnt, acc[2] / cnt, acc[3] / cnt];
                }
            }
        }
        "warp" | "directional_warp" => {
            let src = input_at(0);
            let disp = input_at(1);
            let intensity = node_f32(params, overrides, "intensity", 0.08).clamp(-1.0, 1.0);
            let angle = node_f32(params, overrides, "angle_deg", 0.0).to_radians();
            let (ax, ay) = (angle.cos(), angle.sin());
            for y in 0..h {
                for x in 0..w {
                    let u = x as f32 / w as f32;
                    let v = y as f32 / h as f32;
                    let (du, dv) = if op == "directional_warp" {
                        let d = disp.px[(y * w + x) as usize][0] - 0.5;
                        (ax * d * intensity, ay * d * intensity)
                    } else {
                        let gx = disp.sample_wrap(u + 1.0 / w as f32, v)[0] - disp.sample_wrap(u - 1.0 / w as f32, v)[0];
                        let gy = disp.sample_wrap(u, v + 1.0 / h as f32)[0] - disp.sample_wrap(u, v - 1.0 / h as f32)[0];
                        (gx * intensity, gy * intensity)
                    };
                    out[(y * w + x) as usize] = src.sample_wrap(u + du, v + dv);
                }
            }
        }
        "gradient_map" => {
            let src = input_at(0);
            let low = parse_color4(params.get("low_color"), [0.05, 0.05, 0.05, 1.0]);
            let high = parse_color4(params.get("high_color"), [0.9, 0.85, 0.8, 1.0]);
            for i in 0..n {
                let t = clamp01(luma_linear([src.px[i][0], src.px[i][1], src.px[i][2]]));
                out[i] = [
                    low[0] + (high[0] - low[0]) * t,
                    low[1] + (high[1] - low[1]) * t,
                    low[2] + (high[2] - low[2]) * t,
                    1.0,
                ];
            }
        }
        "grayscale" | "grayscale_conversion" => {
            let src = input_at(0);
            for i in 0..n {
                let g = clamp01(luma_linear([src.px[i][0], src.px[i][1], src.px[i][2]]));
                out[i] = [g, g, g, 1.0];
            }
        }
        "normal" => {
            let src = input_at(0);
            let strength = node_f32(params, overrides, "intensity", 2.0).clamp(0.0, 50.0);
            for y in 0..h {
                for x in 0..w {
                    let u = x as f32 / w as f32;
                    let v = y as f32 / h as f32;
                    let l = src.sample_wrap(u - 1.0 / w as f32, v)[0];
                    let r = src.sample_wrap(u + 1.0 / w as f32, v)[0];
                    let t = src.sample_wrap(u, v - 1.0 / h as f32)[0];
                    let b = src.sample_wrap(u, v + 1.0 / h as f32)[0];
                    let nx = -(r - l) * strength;
                    let ny = (b - t) * strength;
                    let inv = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
                    out[(y * w + x) as usize] = [nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, inv * 0.5 + 0.5, 1.0];
                }
            }
        }
        "channels_shuffle" => {
            let a = input_at(0);
            let b = input_at(1);
            let map = params.get("map").and_then(|v| text(v).ok()).unwrap_or("r0,g0,b0,a0");
            let specs: Vec<&str> = map.split(',').collect();
            for i in 0..n {
                let mut px = [0.0f32, 0.0, 0.0, 1.0];
                for ch in 0..4 {
                    let s = specs.get(ch).copied().unwrap_or("a0").trim();
                    let src_px = if s.ends_with('1') { b.px[i] } else { a.px[i] };
                    px[ch] = match s.chars().next().unwrap_or('a') {
                        'r' => src_px[0],
                        'g' => src_px[1],
                        'b' => src_px[2],
                        '1' => 1.0,
                        '0' => 0.0,
                        _ => src_px[3],
                    };
                }
                out[i] = px;
            }
        }
        "output" | "dot" => {
            return Ok(input_at(0));
        }
        other => return Err(format!("Unsupported material DAG node op '{other}'")),
    }

    Ok(Lattice { w, h, px: out })
}

impl AssetHost<'_> {
    /// #283: `hypermedia.surface.cook_material_graph`
    pub(crate) fn cook_material_graph(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "graph",
                "resolution",
                "depth",
                "seed",
                "params",
                "inputs",
                "outputs",
                "normal_convention",
                "epistemic_class",
                "emf_standpoint",
                "preserve_dag_recipe",
                "emit_svt_pyramid",
                "emit_exr_16bit",
                "svt_tile_size",
                "svt_virtual_width",
                "svt_virtual_height",
                "udim_cols",
                "udim_rows",
                "svt_tier_profile",
                "tile_request",
            ],
        )?;
        let res = opt_u32(args, "resolution", 64, 8, MAX_SURFACE_DIM)?;
        let seed = opt_u32(args, "seed", 42, 0, u32::MAX)?;
        let _depth = opt_u32(args, "depth", 8, 8, 32)?;
        let normal_conv = opt_str(args, "normal_convention", "opengl")?;
        let epistemic_class = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let emf_standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let preserve_dag = opt_bool(args, "preserve_dag_recipe", false)?;
        let emit_svt = opt_bool(args, "emit_svt_pyramid", false)?;
        let emit_exr = opt_bool(args, "emit_exr_16bit", false)?;
        let svt_tile_size = opt_u32(args, "svt_tile_size", 128, 64, 256)?;
        if !svt_ktx2::is_valid_svt_tile_size(svt_tile_size) {
            return Err("svt_tile_size must be 64, 128, or 256".into());
        }
        let svt_virtual_w = opt_u32(args, "svt_virtual_width", res, 8, 16_384)?;
        let svt_virtual_h = opt_u32(args, "svt_virtual_height", res, 8, 16_384)?;
        let udim_cols = opt_u32(args, "udim_cols", 1, 1, 16)?;
        let udim_rows = opt_u32(args, "udim_rows", 1, 1, 16)?;
        let svt_tier_profile = opt_str(args, "svt_tier_profile", "H0:RGBA8")?;
        let graph_rec = record(required(args, "graph")?)?;
        let node_list = list(required(graph_rec, "nodes")?)?;

        let overrides: BTreeMap<String, Value> = match args.get("params") {
            Some(v) => record(v)?.clone(),
            None => BTreeMap::new(),
        };

        let mut nodes: BTreeMap<String, (String, BTreeMap<String, Value>, Vec<String>)> = BTreeMap::new();
        let mut explicit_outputs: Vec<(String, String)> = Vec::new();
        for item in node_list {
            let nrec = record(item)?;
            let id = text(required(nrec, "id")?)?.to_string();
            let op = text(required(nrec, "op")?)?.to_string();
            let nparams = match nrec.get("params") {
                Some(v) => record(v)?.clone(),
                None => BTreeMap::new(),
            };
            let deps = match nrec.get("inputs") {
                Some(v) => list(v)?
                    .iter()
                    .map(|x| text(x).map(str::to_string))
                    .collect::<Result<Vec<_>, _>>()?,
                None => Vec::new(),
            };
            if op == "output" {
                let usage = nparams
                    .get("usage")
                    .and_then(|v| text(v).ok())
                    .unwrap_or(&id)
                    .to_string();
                explicit_outputs.push((usage, id.clone()));
            }
            nodes.insert(id, (op, nparams, deps));
        }

        let order = topo_sort(&nodes)?;

        // Fast O(tile_size^2) SVT tile path up to 16384^2 + UDIM without full-frame allocation.
        if let Some(tile_val) = args.get("tile_request") {
            let trec = record(tile_val)?;
            let req = svt_dag_cook::SvtTileRequest {
                virtual_width: opt_u32(trec, "virtual_width", svt_virtual_w, 8, 16_384)?,
                virtual_height: opt_u32(trec, "virtual_height", svt_virtual_h, 8, 16_384)?,
                mip: opt_u32(trec, "mip", 0, 0, 15)?,
                tile_x: opt_u32(trec, "tile_x", 0, 0, 1024)?,
                tile_y: opt_u32(trec, "tile_y", 0, 0, 1024)?,
                tile_size: opt_u32(trec, "tile_size", svt_tile_size, 64, 256)?,
                udim_u: opt_u32(trec, "udim_u", 0, 0, udim_cols.saturating_sub(1))?,
                udim_v: opt_u32(trec, "udim_v", 0, 0, udim_rows.saturating_sub(1))?,
            };
            self.charge((req.tile_size * req.tile_size) as usize * order.len().max(1), 65_536)?;
            let recipe = svt_dag_recipe::MaterialDagRecipe::from_vibe_graph(
                seed,
                normal_conv,
                udim_cols,
                udim_rows,
                &overrides,
                &nodes,
                &explicit_outputs,
            )?;
            let dag_bytes = recipe.to_canonical_json_bytes()?;
            let dag_sha256 = recipe.sha256_hex()?;
            let dag_key = format!("materials/dag/{dag_sha256}.json");
            let tile = svt_dag_cook::cook_dag_tile(&recipe, &req)?;
            let mut out_handles = BTreeMap::new();
            out_handles.insert(
                "albedo".into(),
                self.store_rgba(tile.width, tile.height, tile.albedo_rgba8.clone())?,
            );
            out_handles.insert(
                "normal_height".into(),
                self.store_rgba(tile.width, tile.height, tile.normal_height_rgba8.clone())?,
            );
            out_handles.insert(
                "orm".into(),
                self.store_rgba(tile.width, tile.height, tile.orm_rgba8.clone())?,
            );
            let mean_rgb = mean_linear_rgb_from_rgba8(&tile.albedo_rgba8);
            let emf_binding =
                build_emf_surface_binding(&dag_sha256, mean_rgb, epistemic_class, emf_standpoint)?;
            let mut result_map = BTreeMap::from([
                ("outputs".into(), Value::Record(out_handles)),
                ("resolution".into(), Value::U64(u64::from(req.virtual_width))),
                ("tile_width".into(), Value::U64(u64::from(tile.width))),
                ("tile_height".into(), Value::U64(u64::from(tile.height))),
                ("mip".into(), Value::U64(u64::from(tile.mip))),
                ("nodes_evaluated".into(), Value::U64(order.len() as u64)),
                ("cache_digest".into(), Value::String(dag_sha256.clone())),
                ("dag_sha256".into(), Value::String(dag_sha256)),
                ("normal_convention".into(), Value::String(normal_conv.to_string())),
                ("emf_binding".into(), emf_binding),
            ]);
            let mut deps_list = Vec::new();
            if preserve_dag || emit_exr {
                let dag_handle = store_encoded_resource(self, dag_key.clone(), "json", dag_bytes)?;
                result_map.insert("dag_recipe".into(), dag_handle.clone());
                deps_list.push(record_from_map(BTreeMap::from([
                    ("key".into(), Value::String(dag_key)),
                    ("resource".into(), dag_handle),
                ])));
            }
            if emit_exr {
                let exr_bytes =
                    svt_exr::encode_openexr2_rgba16f(tile.width, tile.height, &tile.linear_hdr_rgba)?;
                let exr_sha = format!("{:x}", Sha256::digest(&exr_bytes));
                let exr_key = format!("textures/exr/{exr_sha}.exr");
                let exr_handle = store_encoded_resource(self, exr_key.clone(), "exr", exr_bytes)?;
                result_map.insert("exr_layer".into(), exr_handle.clone());
                deps_list.push(record_from_map(BTreeMap::from([
                    ("key".into(), Value::String(exr_key)),
                    ("resource".into(), exr_handle),
                ])));
            }
            if !deps_list.is_empty() {
                result_map.insert("dependencies".into(), Value::List(deps_list));
            }
            return Ok(record_from_map(result_map));
        }

        self.charge((res * res) as usize * node_list.len().max(1), 65_536)?;

        let mut external_inputs: BTreeMap<String, Lattice> = BTreeMap::new();
        if let Some(v) = args.get("inputs") {
            for (k, h) in record(v)? {
                let img = self.rgba(h)?;
                let mut px = Vec::with_capacity((res * res) as usize);
                for y in 0..res {
                    for x in 0..res {
                        px.push(sample_toroidal_rgba(
                            img.width,
                            img.height,
                            &img.pixels,
                            x as f32 / res as f32,
                            y as f32 / res as f32,
                        ));
                    }
                }
                external_inputs.insert(k.clone(), Lattice { w: res, h: res, px });
            }
        }

        let mut evaluated: BTreeMap<String, Lattice> = BTreeMap::new();
        let mut hasher = Sha256::new();
        hasher.update(res.to_le_bytes());
        hasher.update(seed.to_le_bytes());

        for id in &order {
            let (op, nparams, deps) = &nodes[id];
            hasher.update(id.as_bytes());
            hasher.update(op.as_bytes());
            let mut lat = eval_material_node(
                op,
                res,
                res,
                seed,
                nparams,
                &overrides,
                deps,
                &evaluated,
                &external_inputs,
            )?;
            if op == "normal" && normal_conv.eq_ignore_ascii_case("directx") {
                for p in &mut lat.px {
                    p[1] = 1.0 - p[1];
                }
            }
            evaluated.insert(id.clone(), lat);
        }

        let mut out_handles = BTreeMap::new();
        if explicit_outputs.is_empty() {
            if let Some(last_id) = order.last() {
                let lat = &evaluated[last_id];
                let h = self.store_rgba(lat.w, lat.h, lat.to_rgba8())?;
                out_handles.insert(last_id.clone(), h);
            }
        } else {
            for (usage, node_id) in &explicit_outputs {
                if let Some(lat) = evaluated.get(node_id) {
                    let h = self.store_rgba(lat.w, lat.h, lat.to_rgba8())?;
                    out_handles.insert(usage.clone(), h);
                }
            }
        }

        let mean_rgb = evaluated
            .values()
            .next()
            .map(|lat| {
                let mut acc = [0.0f64; 3];
                for p in &lat.px {
                    acc[0] += f64::from(p[0]);
                    acc[1] += f64::from(p[1]);
                    acc[2] += f64::from(p[2]);
                }
                let inv = 1.0 / lat.px.len().max(1) as f64;
                [(acc[0] * inv) as f32, (acc[1] * inv) as f32, (acc[2] * inv) as f32]
            })
            .unwrap_or([0.5, 0.5, 0.5]);
        let digest = format!("{:x}", hasher.finalize());
        let emf_binding = build_emf_surface_binding(&digest, mean_rgb, epistemic_class, emf_standpoint)?;
        let mut result_map = BTreeMap::from([
            ("outputs".into(), Value::Record(out_handles)),
            ("resolution".into(), Value::U64(u64::from(res))),
            ("nodes_evaluated".into(), Value::U64(order.len() as u64)),
            ("cache_digest".into(), Value::String(digest)),
            ("normal_convention".into(), Value::String(normal_conv.to_string())),
            ("emf_binding".into(), emf_binding),
        ]);

        if preserve_dag || emit_svt || emit_exr {
            let recipe = svt_dag_recipe::MaterialDagRecipe::from_vibe_graph(
                seed,
                normal_conv,
                udim_cols,
                udim_rows,
                &overrides,
                &nodes,
                &explicit_outputs,
            )?;
            let dag_bytes = recipe.to_canonical_json_bytes()?;
            let dag_sha256 = recipe.sha256_hex()?;
            let dag_key = format!("materials/dag/{dag_sha256}.json");
            let dag_handle = store_encoded_resource(self, dag_key.clone(), "json", dag_bytes)?;
            let mut deps_list = vec![record_from_map(BTreeMap::from([
                ("key".into(), Value::String(dag_key)),
                ("resource".into(), dag_handle.clone()),
            ]))];
            result_map.insert("dag_sha256".into(), Value::String(dag_sha256));
            result_map.insert("dag_recipe".into(), dag_handle);

            if emit_svt {
                let mut svt_map = BTreeMap::new();
                for ch in [
                    svt_dag_cook::SvtPbrChannel::Albedo,
                    svt_dag_cook::SvtPbrChannel::NormalHeight,
                    svt_dag_cook::SvtPbrChannel::Orm,
                ] {
                    let ktx_bytes = svt_dag_cook::cook_svt_ktx2_pyramid(
                        &recipe,
                        res,
                        svt_virtual_w,
                        svt_virtual_h,
                        svt_tile_size,
                        svt_tier_profile,
                        ch,
                    )?;
                    let ktx_sha = format!("{:x}", Sha256::digest(&ktx_bytes));
                    let ktx_key = format!("textures/svt/{ktx_sha}.ktx2");
                    let ktx_handle =
                        store_encoded_resource(self, ktx_key.clone(), "ktx2", ktx_bytes)?;
                    svt_map.insert(ch.as_str().to_string(), ktx_handle.clone());
                    deps_list.push(record_from_map(BTreeMap::from([
                        ("key".into(), Value::String(ktx_key)),
                        ("resource".into(), ktx_handle),
                    ])));
                }
                result_map.insert("svt_pyramids".into(), Value::Record(svt_map));
            }

            if emit_exr {
                let exr_bytes = svt_dag_cook::cook_exr_16bit_layer(
                    &recipe,
                    res,
                    res,
                    svt_tile_size,
                    0,
                    0,
                )?;
                let exr_sha = format!("{:x}", Sha256::digest(&exr_bytes));
                let exr_key = format!("textures/exr/{exr_sha}.exr");
                let exr_handle = store_encoded_resource(self, exr_key.clone(), "exr", exr_bytes)?;
                result_map.insert("exr_layer".into(), exr_handle.clone());
                deps_list.push(record_from_map(BTreeMap::from([
                    ("key".into(), Value::String(exr_key)),
                    ("resource".into(), exr_handle),
                ])));
            }
            result_map.insert("dependencies".into(), Value::List(deps_list));
        }

        Ok(record_from_map(result_map))
    }

    /// #284: `hypermedia.surface.eval_fx_pattern`
    pub(crate) fn eval_fx_pattern(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["mode", "graph", "resolution", "seed", "params", "image_inputs", "max_steps"],
        )?;
        let mode = opt_str(args, "mode", "fx_map")?;
        let res = opt_u32(args, "resolution", 64, 8, MAX_SURFACE_DIM)?;
        let seed = opt_u32(args, "seed", 7, 0, u32::MAX)?;
        let max_steps = opt_u32(args, "max_steps", 4096, 1, 65_536)? as usize;
        let graph_rec = record(required(args, "graph")?)?;

        match mode {
            "fx_map" => {
                self.charge((res * res) as usize, 16_384)?;
                let mut canvas = vec![0.0f32; (res * res) as usize];
                let iterations = graph_rec
                    .get("iterations")
                    .and_then(|v| val_f32(v, "iterations").ok())
                    .unwrap_or(16.0)
                    .clamp(1.0, max_steps as f32) as usize;
                let shape = graph_rec
                    .get("shape")
                    .and_then(|v| text(v).ok())
                    .unwrap_or("disc");
                let radius = graph_rec
                    .get("radius")
                    .and_then(|v| val_f32(v, "radius").ok())
                    .unwrap_or(0.08)
                    .clamp(0.005, 0.5);
                let mut steps = 0usize;
                for i in 0..iterations {
                    steps += 1;
                    if steps > max_steps {
                        return Err("FX-Map execution budget exceeded".into());
                    }
                    let cx = hash_3i(i as i32, 1, 0, seed);
                    let cy = hash_3i(i as i32, 2, 0, seed);
                    let lum = 0.5 + 0.5 * hash_3i(i as i32, 3, 0, seed);
                    let r_px = (radius * res as f32).ceil() as i32;
                    let ix0 = (cx * res as f32) as i32;
                    let iy0 = (cy * res as f32) as i32;
                    for dy in -r_px..=r_px {
                        for dx in -r_px..=r_px {
                            let nx = dx as f32 / (radius * res as f32).max(1.0);
                            let ny = dy as f32 / (radius * res as f32).max(1.0);
                            let cov = match shape {
                                "square" => if nx.abs() <= 1.0 && ny.abs() <= 1.0 { 1.0 } else { 0.0 },
                                "paraboloid" => clamp01(1.0 - (nx * nx + ny * ny)),
                                _ => smoothstep(1.0, 0.75, (nx * nx + ny * ny).sqrt()),
                            };
                            if cov > 0.0 {
                                let tx = (ix0 + dx).rem_euclid(res as i32) as usize;
                                let ty = (iy0 + dy).rem_euclid(res as i32) as usize;
                                let idx = ty * res as usize + tx;
                                canvas[idx] = canvas[idx].max(cov * lum);
                            }
                        }
                    }
                }
                let pixels: Vec<[u8; 4]> = canvas
                    .into_iter()
                    .map(|v| {
                        let b = u8_from_unit(v);
                        [b, b, b, 255]
                    })
                    .collect();
                let handle = self.store_rgba(res, res, pixels)?;
                Ok(record_from_map(BTreeMap::from([
                    ("mode".into(), Value::String("fx_map".into())),
                    ("image".into(), handle),
                    ("steps_executed".into(), Value::U64(steps as u64)),
                    ("resolution".into(), Value::U64(u64::from(res))),
                ])))
            }
            "value_processor" | "pixel_processor" => {
                let expr = graph_rec
                    .get("op")
                    .and_then(|v| text(v).ok())
                    .unwrap_or("add");
                let a = graph_rec.get("a").and_then(|v| val_f32(v, "a").ok()).unwrap_or(0.5);
                let b = graph_rec.get("b").and_then(|v| val_f32(v, "b").ok()).unwrap_or(0.5);
                let eval_op = |x: f32, y: f32| -> f32 {
                    match expr {
                        "mul" => x * y,
                        "sub" => x - y,
                        "min" => x.min(y),
                        "max" => x.max(y),
                        "sin" => (x * std::f32::consts::TAU).sin() * 0.5 + 0.5,
                        "lerp" => x + (y - x) * 0.5,
                        _ => x + y,
                    }
                };
                if mode == "value_processor" {
                    let result = eval_op(a, b);
                    Ok(record_from_map(BTreeMap::from([
                        ("mode".into(), Value::String("value_processor".into())),
                        ("value".into(), Value::F64(f64::from(result))),
                        ("steps_executed".into(), Value::U64(1)),
                    ])))
                } else {
                    self.charge((res * res) as usize, 16_384)?;
                    let mut pixels = Vec::with_capacity((res * res) as usize);
                    for y in 0..res {
                        for x in 0..res {
                            let u = x as f32 / res as f32;
                            let v = y as f32 / res as f32;
                            let val = clamp01(eval_op(u * a, v * b));
                            let byte = u8_from_unit(val);
                            pixels.push([byte, byte, byte, 255]);
                        }
                    }
                    let handle = self.store_rgba(res, res, pixels)?;
                    Ok(record_from_map(BTreeMap::from([
                        ("mode".into(), Value::String("pixel_processor".into())),
                        ("image".into(), handle),
                        ("steps_executed".into(), Value::U64((res * res) as u64)),
                        ("resolution".into(), Value::U64(u64::from(res))),
                    ])))
                }
            }
            other => Err(format!(
                "Unknown eval_fx_pattern mode '{other}'. Expected fx_map, pixel_processor, or value_processor"
            )),
        }
    }

    /// #285: `hypermedia.surface.transcode_sbs_mcmat`
    pub(crate) fn transcode_sbs_mcmat(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["direction", "source", "graph", "graph_name", "resolution", "params", "mesh_maps"],
        )?;
        let direction = opt_str(args, "direction", "export")?;
        let graph_name = opt_str(args, "graph_name", "ProceduralSurface")?;

        match direction {
            "export" => {
                let graph_rec = record(required(args, "graph")?)?;
                let nodes = list(required(graph_rec, "nodes")?)?;
                let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
                xml.push_str("<package formatVersion=\"1.1.0.2026\" updaterVersion=\"1.0\">\n");
                xml.push_str(&format!("  <content><graph><identifier v=\"{graph_name}\"/><graphNodes>\n"));
                let mut seen_ids = BTreeSet::new();
                for item in nodes {
                    let nrec = record(item)?;
                    let id = text(required(nrec, "id")?)?;
                    let op = text(required(nrec, "op")?)?;
                    if !seen_ids.insert(id.to_string()) {
                        return Err(format!("Duplicate node id '{id}' in SBS export"));
                    }
                    xml.push_str(&format!("    <compNode><uid v=\"{id}\"/><filter v=\"{op}\"/></compNode>\n"));
                }
                xml.push_str("  </graphNodes></graph></content>\n</package>\n");
                let bytes = xml.into_bytes();
                let byte_len = bytes.len();
                let res_h = store_encoded_resource(
                    self,
                    format!("{}.sbs", graph_name.to_ascii_lowercase()),
                    "sbs",
                    bytes,
                )?;
                Ok(record_from_map(BTreeMap::from([
                    ("direction".into(), Value::String("export".into())),
                    ("archive".into(), res_h),
                    ("graph_name".into(), Value::String(graph_name.to_string())),
                    ("node_count".into(), Value::U64(seen_ids.len() as u64)),
                    ("bytes".into(), Value::U64(byte_len as u64)),
                    ("warnings".into(), Value::List(Vec::new())),
                ])))
            }
            "import" | "cook" => {
                let src_h = required(args, "source")?;
                let Artifact::Encoded(res) = self.workspace.get(src_h)? else {
                    return Err("Expected encoded .sbs or .mcmat resource handle".into());
                };
                let xml = std::str::from_utf8(&res.bytes)
                    .map_err(|_| "SBS source is not valid UTF-8".to_string())?;
                if !xml.contains("<package") || !xml.contains("<graph") {
                    return Err("Malformed SBS document: missing <package> or <graph> element".into());
                }
                let mut parsed_nodes = Vec::new();
                for chunk in xml.split("<compNode>").skip(1) {
                    let uid = chunk
                        .split("<uid v=\"")
                        .nth(1)
                        .and_then(|s| s.split('"').next())
                        .unwrap_or("node");
                    let filter = chunk
                        .split("<filter v=\"")
                        .nth(1)
                        .and_then(|s| s.split('"').next())
                        .unwrap_or("uniform");
                    parsed_nodes.push(Value::Record(BTreeMap::from([
                        ("id".into(), Value::String(uid.to_string())),
                        ("op".into(), Value::String(filter.to_string())),
                    ])));
                }
                let graph_val = Value::Record(BTreeMap::from([(
                    "nodes".into(),
                    Value::List(parsed_nodes.clone()),
                )]));
                if direction == "cook" {
                    let mut cook_args = BTreeMap::new();
                    cook_args.insert("graph".into(), graph_val);
                    if let Some(r) = args.get("resolution") {
                        cook_args.insert("resolution".into(), r.clone());
                    }
                    if let Some(p) = args.get("params") {
                        cook_args.insert("params".into(), p.clone());
                    }
                    if let Some(m) = args.get("mesh_maps") {
                        cook_args.insert("inputs".into(), m.clone());
                    }
                    return self.cook_material_graph(&cook_args);
                }
                Ok(record_from_map(BTreeMap::from([
                    ("direction".into(), Value::String("import".into())),
                    ("graph".into(), graph_val),
                    ("node_count".into(), Value::U64(parsed_nodes.len() as u64)),
                    ("warnings".into(), Value::List(Vec::new())),
                ])))
            }
            other => Err(format!(
                "Unknown transcode_sbs_mcmat direction '{other}'. Expected import, cook, or export"
            )),
        }
    }
}
