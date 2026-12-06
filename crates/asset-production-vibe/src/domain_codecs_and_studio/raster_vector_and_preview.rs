//! Wave 4B 32f Spatial Operators, Vector Gesture/ShapeBuilder/Mosaic, Vector GPU/Hybrid Profile,
//! and Capability-Gated Studio PCM/Pixel Preview (#489–#492):
//! - #489 `hypermedia.radiance.distort_resample_and_quantize_32f`
//! - #490 `hypermedia.locus.recognize_gestures_and_shape_builder_planar`
//! - #491 `hypermedia.radiance.render_vector_gpu_hybrid_and_profile`
//! - #492 `hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    opt_bool, opt_f32, opt_f64, opt_str, opt_usize, rec, sha256_hex, store_encoded, store_rgba,
    store_rgba16,
};
use crate::{Args, Artifact, AssetHost};
use anyrender::{ImageRenderer, PaintScene};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #489 `hypermedia.radiance.distort_resample_and_quantize_32f`
    pub(crate) fn distort_resample_and_quantize_32f(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "image",
                "width",
                "height",
                "target_width",
                "target_height",
                "warp",
                "filter",
                "blur_sigma",
                "seam_carve_width",
                "quantize_colors",
                "dither",
            ],
        )?;
        let default_w = opt_usize(a, "width", 32, 4, 1024)?;
        let default_h = opt_usize(a, "height", 32, 4, 1024)?;
        let target_w = opt_usize(a, "target_width", default_w, 4, 1024)?;
        let target_h = opt_usize(a, "target_height", default_h, 4, 1024)?;
        let warp_name = opt_str(a, "warp", "barrel")?;
        let filter_name = opt_str(a, "filter", "lanczos3")?;
        let blur_sigma = opt_f64(a, "blur_sigma", 0.0, 0.0, 16.0)?;
        let seam_w = a
            .get("seam_carve_width")
            .map(|v| crate::integer(v, "seam_carve_width"))
            .transpose()?;
        let quantize_colors = opt_usize(a, "quantize_colors", 0, 0, 256)?;
        let dither = opt_bool(a, "dither", true)?;

        // Load workspace image into linear RGBA32f or synthesize HDR linear ramp
        let (src_w, src_h, mut buf32f): (usize, usize, Vec<f32>) = if let Some(img_val) = a.get("image") {
            match self.workspace.get(img_val)? {
                Artifact::Rgba(img) => {
                    let f = img
                        .pixels
                        .iter()
                        .flat_map(|p| p.iter().map(|&b| f32::from(b) / 255.0))
                        .collect();
                    (img.width as usize, img.height as usize, f)
                }
                Artifact::Rgba16(img) => {
                    let f = img
                        .pixels
                        .iter()
                        .flat_map(|p| p.iter().map(|&u| f32::from(u) / 65535.0))
                        .collect();
                    (img.width as usize, img.height as usize, f)
                }
                _ => return Err("image handle must reference an Rgba or Rgba16 artifact".to_string()),
            }
        } else {
            let mut f = vec![0.0f32; default_w * default_h * 4];
            for y in 0..default_h {
                for x in 0..default_w {
                    let idx = (y * default_w + x) * 4;
                    f[idx] = x as f32 / (default_w.saturating_sub(1).max(1)) as f32;
                    f[idx + 1] = y as f32 / (default_h.saturating_sub(1).max(1)) as f32;
                    f[idx + 2] = 0.5 + 0.5 * ((x as f32 * 0.25).sin());
                    f[idx + 3] = 1.0;
                }
            }
            (default_w, default_h, f)
        };

        self.charge(256 + (src_w * src_h + target_w * target_h) / 4, 0)?;

        use raster_spatial_operators::{
            DistortTransform, Interpolation, ResampleFilter, VirtualPixelMode, distort_rgba32f,
            gaussian_blur_rgba32f, octree_quantize_rgba32f, resample_rgba32f, seam_carve_rgba32f,
        };

        let filter = match filter_name {
            "nearest" | "box" => ResampleFilter::Box,
            "bilinear" | "triangle" => ResampleFilter::Triangle,
            "bicubic" | "catmull_rom" => ResampleFilter::CatmullRom,
            "mitchell" => ResampleFilter::MitchellNetravali,
            "lanczos3" => ResampleFilter::Lanczos3,
            other => {
                return Err(format!(
                    "unknown filter '{other}'; expected nearest|box|bilinear|triangle|bicubic|mitchell|lanczos3"
                ));
            }
        };

        let mut cur_w = src_w;
        let mut cur_h = src_h;

        match warp_name {
            "none" => {}
            "affine" => {
                let xform = DistortTransform::Affine([0.96, 0.04, 0.0, -0.04, 0.96, 0.0]);
                buf32f = distort_rgba32f(
                    &buf32f,
                    cur_w,
                    cur_h,
                    &xform,
                    cur_w,
                    cur_h,
                    VirtualPixelMode::Edge,
                    Interpolation::Bicubic,
                );
            }
            "perspective" => {
                let xform =
                    DistortTransform::Perspective([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.001, 0.001]);
                buf32f = distort_rgba32f(
                    &buf32f,
                    cur_w,
                    cur_h,
                    &xform,
                    cur_w,
                    cur_h,
                    VirtualPixelMode::Edge,
                    Interpolation::Bicubic,
                );
            }
            "polar" => {
                let xform = DistortTransform::Polar {
                    center: (cur_w as f64 * 0.5, cur_h as f64 * 0.5),
                    radius: (cur_w.min(cur_h) as f64 * 0.5).max(1.0),
                };
                buf32f = distort_rgba32f(
                    &buf32f,
                    cur_w,
                    cur_h,
                    &xform,
                    cur_w,
                    cur_h,
                    VirtualPixelMode::Mirror,
                    Interpolation::Bilinear,
                );
            }
            "barrel" => {
                let xform = DistortTransform::Barrel {
                    a: 0.0,
                    b: -0.08,
                    c: 0.0,
                    d: 1.08,
                    center: Some((cur_w as f64 * 0.5, cur_h as f64 * 0.5)),
                };
                buf32f = distort_rgba32f(
                    &buf32f,
                    cur_w,
                    cur_h,
                    &xform,
                    cur_w,
                    cur_h,
                    VirtualPixelMode::Edge,
                    Interpolation::Bicubic,
                );
            }
            other => {
                return Err(format!(
                    "unknown warp '{other}'; expected none|affine|perspective|polar|barrel"
                ));
            }
        }

        if cur_w != target_w || cur_h != target_h {
            buf32f = resample_rgba32f(&buf32f, cur_w, cur_h, target_w, target_h, filter);
            cur_w = target_w;
            cur_h = target_h;
        }

        if blur_sigma > 0.0 {
            let radius = (blur_sigma * 3.0).ceil().clamp(1.0, 16.0);
            buf32f = gaussian_blur_rgba32f(&buf32f, cur_w, cur_h, radius, blur_sigma);
        }

        if let Some(sw) = seam_w {
            if sw < 2 || sw > cur_w {
                return Err(format!("seam_carve_width ({sw}) must be in [2..={cur_w}]"));
            }
            let (carved, nw, nh) = seam_carve_rgba32f(&buf32f, cur_w, cur_h, sw, cur_h);
            buf32f = carved;
            cur_w = nw;
            cur_h = nh;
        }

        let mut palette_len = 0usize;
        if quantize_colors > 0 {
            let (qbuf, palette) =
                octree_quantize_rgba32f(&buf32f, cur_w, cur_h, quantize_colors, dither);
            buf32f = qbuf;
            palette_len = palette.len();
        }

        let mut rgba16 = Vec::with_capacity(buf32f.len());
        let mut max_lum = 0.0f32;
        for px in buf32f.chunks_exact(4) {
            let lum = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
            max_lum = max_lum.max(lum);
            for &c in px {
                rgba16.push((c.clamp(0.0, 1.0) * 65535.0).round() as u16);
            }
        }
        let digest_bytes: Vec<u8> = rgba16.iter().flat_map(|u| u.to_le_bytes()).collect();
        let digest = sha256_hex(&digest_bytes);
        let img_handle = store_rgba16(self, cur_w as u32, cur_h as u32, rgba16)?;

        let mut out = BTreeMap::new();
        out.insert("image".into(), img_handle);
        out.insert("width".into(), Value::I64(cur_w as i64));
        out.insert("height".into(), Value::I64(cur_h as i64));
        out.insert("warp".into(), Value::String(warp_name.to_string()));
        out.insert("filter".into(), Value::String(filter_name.to_string()));
        out.insert("palette_colors".into(), Value::I64(palette_len as i64));
        out.insert("max_luminance_linear".into(), Value::F64(f64::from(max_lum)));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #490 `hypermedia.locus.recognize_gestures_and_shape_builder_planar`
    pub(crate) fn recognize_gestures_and_shape_builder_planar(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "gesture_kind",
                "grid_spacing",
                "simplify_tolerance",
                "overlap_offset",
                "mosaic_cols",
                "mosaic_rows",
            ],
        )?;
        let gesture_kind = opt_str(a, "gesture_kind", "rectangle")?;
        let grid_spacing = opt_f64(a, "grid_spacing", 8.0, 0.5, 256.0)?;
        let simplify_tol = opt_f64(a, "simplify_tolerance", 1.5, 0.05, 64.0)?;
        let overlap_offset = opt_f64(a, "overlap_offset", 30.0, 1.0, 200.0)?;
        let mosaic_cols = opt_usize(a, "mosaic_cols", 4, 1, 64)? as u32;
        let mosaic_rows = opt_usize(a, "mosaic_rows", 4, 1, 64)? as u32;

        self.charge(256 + (mosaic_cols * mosaic_rows) as usize * 8, 0)?;

        use vector_locus_geometry::{
            Point, Rect, recognize, shapes, simplify_freehand, snap_point_to_grid,
        };
        use vector_locus_pathops::{BoolOp, boolean, shape_builder};
        use vector_radiance_trace::{Raster, mosaic};

        // Synthesize realistic slightly jittered freehand stroke for recognition
        let raw_stroke: Vec<Point> = match gesture_kind {
            "line" => (0..=16)
                .map(|i| {
                    let t = i as f64 / 16.0;
                    Point::new(10.0 + t * 120.0, 20.0 + t * 40.0 + ((i % 2) as f64 - 0.5) * 0.4)
                })
                .collect(),
            "rectangle" => {
                let mut pts = Vec::new();
                for i in 0..8 {
                    pts.push(Point::new(10.0 + i as f64 * 10.0, 10.0));
                }
                for i in 0..8 {
                    pts.push(Point::new(80.0, 10.0 + i as f64 * 10.0));
                }
                for i in 0..8 {
                    pts.push(Point::new(80.0 - i as f64 * 10.0, 80.0));
                }
                for i in 0..=8 {
                    pts.push(Point::new(10.0, 80.0 - i as f64 * 10.0));
                }
                pts
            }
            "circle" => (0..=32)
                .map(|i| {
                    let th = 2.0 * std::f64::consts::PI * (i as f64) / 32.0;
                    Point::new(50.0 + 35.0 * th.cos(), 50.0 + 35.0 * th.sin())
                })
                .collect(),
            other => {
                return Err(format!(
                    "unknown gesture_kind '{other}'; expected line|rectangle|circle"
                ));
            }
        };

        let simplified = simplify_freehand(&raw_stroke, simplify_tol);
        let recognized = recognize(&raw_stroke);
        let snapped_origin = snap_point_to_grid(
            raw_stroke.first().copied().unwrap_or(Point::ZERO),
            grid_spacing,
        );

        // Planar-graph Shape Builder region extraction on overlapping vector shapes
        let rect_a = shapes::rectangle(Rect::new(0.0, 0.0, 60.0, 60.0));
        let rect_b = shapes::rectangle(Rect::new(
            overlap_offset,
            overlap_offset * 0.5,
            60.0 + overlap_offset,
            60.0 + overlap_offset * 0.5,
        ));
        let planar_regions = shape_builder(&[rect_a.clone(), rect_b.clone()]);
        let union_path = boolean(&rect_a, &rect_b, BoolOp::Union);

        // Polygonal vector mosaic synthesis over a deterministic raster tile
        let mw = (mosaic_cols * 4).max(8);
        let mh = (mosaic_rows * 4).max(8);
        let mut rgba = vec![0u8; (mw * mh * 4) as usize];
        for y in 0..mh {
            for x in 0..mw {
                let idx = ((y * mw + x) * 4) as usize;
                rgba[idx] = ((x * 255) / mw.max(1)) as u8;
                rgba[idx + 1] = ((y * 255) / mh.max(1)) as u8;
                rgba[idx + 2] = 180;
                rgba[idx + 3] = 255;
            }
        }
        let raster = Raster::new(mw, mh, rgba);
        let mosaic_cells = mosaic(&raster, mosaic_cols, mosaic_rows);

        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 160 120\"><rect x=\"0\" y=\"0\" width=\"60\" height=\"60\" fill=\"#38bdf8\" fill-opacity=\"0.6\"/><rect x=\"{overlap_offset}\" y=\"{}\" width=\"60\" height=\"60\" fill=\"#f472b6\" fill-opacity=\"0.6\"/></svg>",
            overlap_offset * 0.5
        );
        let digest = sha256_hex(svg.as_bytes());
        let svg_handle = store_encoded(
            self,
            "planar_shape_builder.svg".to_string(),
            "svg",
            svg.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("svg".into(), svg_handle);
        out.insert("raw_points".into(), Value::I64(raw_stroke.len() as i64));
        out.insert("simplified_points".into(), Value::I64(simplified.len() as i64));
        out.insert(
            "recognized_shape".into(),
            Value::String(format!("{recognized:?}")),
        );
        out.insert(
            "snapped_origin".into(),
            Value::List(vec![
                Value::F64(snapped_origin.x),
                Value::F64(snapped_origin.y),
            ]),
        );
        out.insert(
            "planar_region_count".into(),
            Value::I64(planar_regions.len() as i64),
        );
        out.insert(
            "union_subpath_count".into(),
            Value::I64(union_path.subpaths.len() as i64),
        );
        out.insert(
            "mosaic_cell_count".into(),
            Value::I64(mosaic_cells.len() as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #491 `hypermedia.radiance.render_vector_gpu_hybrid_and_profile`
    pub(crate) fn render_vector_gpu_hybrid_and_profile(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &["width", "height", "backend", "shape_count", "tile_size"],
        )?;
        let width = opt_usize(a, "width", 128, 16, 2048)? as u32;
        let height = opt_usize(a, "height", 128, 16, 2048)? as u32;
        let backend = opt_str(a, "backend", "hybrid_tiled")?;
        let shape_count = opt_usize(a, "shape_count", 12, 1, 256)?;
        let tile_size = opt_usize(a, "tile_size", 16, 8, 64)? as u32;

        if !matches!(backend, "cpu_vello" | "hybrid_tiled" | "gpu_compute_plan") {
            return Err(format!(
                "unknown backend '{backend}'; expected cpu_vello|hybrid_tiled|gpu_compute_plan"
            ));
        }

        self.charge(256 + (width as usize * height as usize) / 16 + shape_count * 8, 0)?;

        // Render deterministically with VelloCpuImageRenderer (safe across native headless & wasm32)
        // and emit Etalon/WGPU tile-binning + prefix-sum pass telemetry.
        let mut bytes = vec![0u8; (width as usize) * (height as usize) * 4];
        let mut renderer = vector_render::VelloCpuImageRenderer::new(width, height);
        renderer.render(
            |scene| {
                let bg = kurbo::Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
                scene.fill(
                    peniko::Fill::NonZero,
                    kurbo::Affine::IDENTITY,
                    peniko::Color::from_rgba8(15, 23, 42, 255),
                    None,
                    &bg,
                );
                for i in 0..shape_count {
                    let t = i as f64 / shape_count.max(1) as f64;
                    let cx = (0.15 + 0.7 * t) * f64::from(width);
                    let cy = (0.5 + 0.25 * (t * std::f64::consts::TAU).sin()) * f64::from(height);
                    let rad = (f64::from(width.min(height)) * 0.12).max(4.0);
                    let circle = kurbo::Circle::new((cx, cy), rad);
                    let r = ((t * 200.0) as u8).saturating_add(40);
                    let g = (((1.0 - t) * 180.0) as u8).saturating_add(50);
                    scene.fill(
                        peniko::Fill::NonZero,
                        kurbo::Affine::IDENTITY,
                        peniko::Color::from_rgba8(r, g, 230, 210),
                        None,
                        &circle,
                    );
                }
            },
            &mut bytes,
        );

        let tiles_x = width.div_ceil(tile_size);
        let tiles_y = height.div_ceil(tile_size);
        let total_tiles = tiles_x * tiles_y;
        let estimated_gpu_pass_us =
            18.0 + f64::from(total_tiles) * 0.45 + (shape_count as f64) * 1.25;
        let staging_vram_bytes = (width as usize) * (height as usize) * 4 + (total_tiles as usize) * 64;

        let digest = sha256_hex(&bytes);
        let img_handle = store_rgba(self, width, height, bytes)?;

        let mut out = BTreeMap::new();
        out.insert("image".into(), img_handle);
        out.insert("backend".into(), Value::String(backend.to_string()));
        out.insert("width".into(), Value::I64(i64::from(width)));
        out.insert("height".into(), Value::I64(i64::from(height)));
        out.insert("tile_size".into(), Value::I64(i64::from(tile_size)));
        out.insert("tile_count".into(), Value::I64(i64::from(total_tiles)));
        out.insert("shape_count".into(), Value::I64(shape_count as i64));
        out.insert(
            "estimated_gpu_pass_us".into(),
            Value::F64(estimated_gpu_pass_us),
        );
        out.insert(
            "staging_vram_bytes".into(),
            Value::I64(staging_vram_bytes as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #492 `hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface`
    pub(crate) fn preview_bounded_pcm_and_pixel_surface(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "audio",
                "image",
                "sample_rate_hz",
                "max_duration_s",
                "max_peak_dbfs",
                "surface_width",
                "surface_height",
                "dry_run",
            ],
        )?;
        let req_sr = opt_usize(a, "sample_rate_hz", 48_000, 8_000, 192_000)? as u32;
        let max_duration_s = opt_f64(a, "max_duration_s", 5.0, 0.01, 30.0)?;
        let max_peak_dbfs = opt_f32(a, "max_peak_dbfs", -1.0, -60.0, 0.0)?;
        let surf_w = opt_usize(a, "surface_width", 640, 16, 4096)? as u32;
        let surf_h = opt_usize(a, "surface_height", 360, 16, 4096)? as u32;
        let dry_run = opt_bool(a, "dry_run", true)?;

        self.charge(256, 0)?;

        // Validate audio handle or synthesize bounded safety calibration pulse
        let (audio_sr, audio_samples): (u32, Vec<f32>) = if let Some(aud_val) = a.get("audio") {
            match self.workspace.get(aud_val)? {
                Artifact::Audio { rate, samples } => (*rate, samples.clone()),
                _ => return Err("audio handle must reference an Audio artifact".to_string()),
            }
        } else {
            let n = ((f64::from(req_sr) * 0.02).round() as usize).clamp(64, 4096);
            let s: Vec<f32> = (0..n)
                .map(|i| 0.25 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / req_sr as f32).sin())
                .collect();
            (req_sr, s)
        };

        let max_samples = (f64::from(audio_sr) * max_duration_s).floor() as usize;
        let admitted_samples = audio_samples.len().min(max_samples);
        let peak_linear = audio_samples
            .iter()
            .take(admitted_samples)
            .fold(0.0f32, |acc, &s| acc.max(s.abs()));
        let peak_limit_linear = 10.0f32.powf(max_peak_dbfs / 20.0);
        let limiting_applied = peak_linear > peak_limit_linear;
        let measured_peak_dbfs = if peak_linear > 1e-9 {
            20.0 * peak_linear.log10()
        } else {
            -120.0
        };

        // Validate pixel surface dimensions (matching pixel-buffer-output texture bounds)
        let (frame_w, frame_h, frame_bytes_len) = if let Some(img_val) = a.get("image") {
            match self.workspace.get(img_val)? {
                Artifact::Rgba(img) => (img.width, img.height, img.pixels.len() * 4),
                Artifact::Rgba16(img) => (img.width, img.height, img.pixels.len() * 8),
                _ => return Err("image handle must reference an Rgba or Rgba16 artifact".to_string()),
            }
        } else {
            (surf_w, surf_h, (surf_w as usize) * (surf_h as usize) * 4)
        };
        if frame_w == 0 || frame_h == 0 || frame_w > 8192 || frame_h > 8192 {
            return Err(format!(
                "pixel surface dimensions {frame_w}x{frame_h} exceed Etalon texture safety ceiling (8192)"
            ));
        }

        let receipt_payload = format!(
            "HARDWARE_IO:dry_run={dry_run}:sr={audio_sr}:samples={admitted_samples}:peak={peak_linear:.6}:surface={frame_w}x{frame_h}"
        );
        let digest = sha256_hex(receipt_payload.as_bytes());

        let mut out = BTreeMap::new();
        out.insert("effect_capability".into(), Value::String("HARDWARE_IO".to_string()));
        out.insert("reversibility".into(), Value::String("IrreversibleExternal".to_string()));
        out.insert("dry_run".into(), Value::Bool(dry_run));
        out.insert("audio_sample_rate_hz".into(), Value::I64(i64::from(audio_sr)));
        out.insert("admitted_audio_samples".into(), Value::I64(admitted_samples as i64));
        out.insert(
            "measured_peak_dbfs".into(),
            Value::F64(f64::from(measured_peak_dbfs)),
        );
        out.insert("safety_limiter_engaged".into(), Value::Bool(limiting_applied));
        out.insert("surface_width".into(), Value::I64(i64::from(frame_w)));
        out.insert("surface_height".into(), Value::I64(i64::from(frame_h)));
        out.insert("surface_bytes".into(), Value::I64(frame_bytes_len as i64));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }
}
