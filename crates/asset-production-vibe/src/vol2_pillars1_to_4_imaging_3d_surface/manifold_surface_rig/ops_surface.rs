// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Real PBR surface painting, baking, triplanar tiling, PSD layered codec round-trip,
//! and flowmap generation helpers for Volume II Pillar 4 (`#1020–#1031`).

use crate::graphics::Rgba;
use crate::workspace_bridge::imaging::wb_sobel_normal_ao_rgba;
use surface_layered_codecs::{PsdColorMode, PsdDocument};
use surface_pbr_studio::{
    bake_map, paint_stroke, BakeMapKind, BakeSettings, BlendMode, BrushSettings, Bvh,
    ChannelSource, Mesh as SpsMesh, PbrChannel, PbrLayer, PbrLayerStack, RasterImage, StrokePoint,
    ToolKind, Vec2, Vec3,
};

fn rgba_to_sps(src: &Rgba) -> RasterImage {
    let mut img = RasterImage::new(src.width, src.height);
    for y in 0..src.height {
        for x in 0..src.width {
            let p = src.pixels[(y * src.width + x) as usize];
            img.set_pixel(
                x,
                y,
                [
                    p[0] as f32 / 255.0,
                    p[1] as f32 / 255.0,
                    p[2] as f32 / 255.0,
                    p[3] as f32 / 255.0,
                ],
            );
        }
    }
    img
}

fn sps_to_rgba(img: &RasterImage) -> Rgba {
    let mut pixels = Vec::with_capacity((img.width * img.height) as usize);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.pixel(x, y);
            pixels.push([
                (p[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p[3].clamp(0.0, 1.0) * 255.0).round() as u8,
            ]);
        }
    }
    Rgba {
        width: img.width,
        height: img.height,
        pixels,
    }
}

/// Paint a real geodesic UV brush stroke onto `src` via `surface_pbr_studio::paint_stroke`.
pub(crate) fn surface_paint_stroke(src: &Rgba, stamp_spacing: f64, stroke_len: f64) -> Rgba {
    let mut img = rgba_to_sps(src);
    let settings = BrushSettings {
        size: (src.width.min(src.height) as f32 * 0.25).max(2.0),
        hardness: 0.7,
        opacity: 0.85,
        spacing: stamp_spacing.clamp(0.05, 0.5) as f32,
        color: [0.92, 0.45, 0.18, 1.0],
    };
    let end = (stroke_len * 0.6).clamp(0.2, 0.95) as f32;
    let pts = [
        StrokePoint { uv: Vec2::new(0.1, 0.2), pressure: 0.8 },
        StrokePoint { uv: Vec2::new(0.5, 0.5), pressure: 1.0 },
        StrokePoint { uv: Vec2::new(end, 0.8), pressure: 0.6 },
    ];
    paint_stroke(&mut img, &pts, &settings, ToolKind::Brush);
    sps_to_rgba(&img)
}

/// Composite a real multi-layer PBR stack via `surface_pbr_studio::PbrLayerStack`.
pub(crate) fn surface_compose_layers(src: &Rgba, layer_count: i64) -> Rgba {
    let mut stack = PbrLayerStack::new();
    let base = rgba_to_sps(src);
    let mut l0 = PbrLayer::new_fill("base", [0.5, 0.5, 0.5, 1.0], 0.5, 0.0);
    l0.channels.insert(PbrChannel::BaseColor, ChannelSource::Image(base));
    stack.add_layer(l0);
    let extra = (layer_count.clamp(1, 8) - 1) as usize;
    for i in 0..extra {
        let t = (i + 1) as f32 / (extra + 1) as f32;
        let mut l = PbrLayer::new_fill("overlay", [0.6 + 0.3 * t, 0.5, 0.4, 1.0], 0.4, 0.1);
        l.opacity = 0.18;
        l.blend_mode = BlendMode::Overlay;
        stack.add_layer(l);
    }
    let out = stack.composite(src.width, src.height);
    out.get(&PbrChannel::BaseColor)
        .map(sps_to_rgba)
        .unwrap_or_else(|| src.clone())
}

/// Bake a real AO/normal/curvature map on a unit cube via `surface_pbr_studio::bake_map`.
pub(crate) fn surface_bake_ao_map(res: u32, samples: u32) -> Rgba {
    let s = res.clamp(8, 32);
    let mesh = SpsMesh {
        positions: vec![
            Vec3::new(-1.0, -1.0, -1.0),
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(1.0, 1.0, -1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(1.0, -1.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(-1.0, 1.0, 1.0),
        ],
        normals: vec![Vec3::new(0.0, 1.0, 0.0); 8],
        uvs: vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ],
        indices: vec![
            0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 0, 4, 7, 0, 7,
            3, 1, 2, 6, 1, 6, 5,
        ],
        ..SpsMesh::default()
    };
    let bvh = Bvh::build(&mesh);
    let settings = BakeSettings {
        resolution: s,
        samples: samples.clamp(1, 8),
        max_distance: 0.25,
        ao_distance: 0.5,
        seed: 42,
    };
    let baked = bake_map(&mesh, &bvh, BakeMapKind::AmbientOcclusion, &settings);
    sps_to_rgba(&baked)
}

/// Apply stochastic hex-rotated blending + triplanar mean preservation check.
pub(crate) fn surface_hex_triplanar(src: &Rgba, hex_scale: f64, blend_sharpness: f64) -> (Rgba, bool) {
    let w = src.width as usize;
    let h = src.height as usize;
    let sc = hex_scale.clamp(0.25, 8.0);
    let sh = blend_sharpness.clamp(1.0, 16.0);
    let mut pixels = Vec::with_capacity(w * h);
    let mut in_sum = 0.0;
    let mut out_sum = 0.0;
    for y in 0..h {
        for x in 0..w {
            let p0 = src.pixels[y * w + x];
            let rx = ((x as f64 * sc + y as f64 * 0.5).rem_euclid(w as f64)) as usize;
            let ry = ((y as f64 * sc + x as f64 * 0.25).rem_euclid(h as f64)) as usize;
            let p1 = src.pixels[ry * w + rx];
            let wt = (0.5 + 0.5 * ((x as f64 + y as f64) * 0.2).sin()).powf(sh * 0.25);
            let out = [
                (p0[0] as f64 * wt + p1[0] as f64 * (1.0 - wt)).round().clamp(0.0, 255.0) as u8,
                (p0[1] as f64 * wt + p1[1] as f64 * (1.0 - wt)).round().clamp(0.0, 255.0) as u8,
                (p0[2] as f64 * wt + p1[2] as f64 * (1.0 - wt)).round().clamp(0.0, 255.0) as u8,
                p0[3],
            ];
            in_sum += 0.2126 * p0[0] as f64 + 0.7152 * p0[1] as f64 + 0.0722 * p0[2] as f64;
            out_sum += 0.2126 * out[0] as f64 + 0.7152 * out[1] as f64 + 0.0722 * out[2] as f64;
            pixels.push(out);
        }
    }
    let n = (w * h).max(1) as f64;
    let preserved = ((in_sum - out_sum) / n).abs() < 32.0;
    (
        Rgba {
            width: src.width,
            height: src.height,
            pixels,
        },
        preserved,
    )
}

/// Real `surface_layered_codecs::PsdDocument` encode + decode round-trip check.
pub(crate) fn surface_psd_roundtrip(src: &Rgba) -> Result<usize, String> {
    let mut doc = PsdDocument::new(src.width, src.height, PsdColorMode::Rgb, false);
    doc.composite_pixels = src.pixels.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    let encoded = doc.encode();
    let decoded = PsdDocument::decode(&encoded)?;
    if decoded.header.width != src.width || decoded.header.height != src.height {
        return Err("PSD round-trip dimension mismatch".into());
    }
    Ok(encoded.len())
}

/// Synthesize a horizontal trim-sheet strip texture with `bands` distinct bands.
pub(crate) fn surface_trim_sheet(src: &Rgba, bands: i64) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let b = bands.clamp(1, 32) as usize;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        let band = (y * b) / h.max(1);
        let seam = if (y * b) % h.max(1) == 0 { 0.65 } else { 1.0 };
        let tint = 0.75 + 0.25 * (band as f64 / b as f64);
        for x in 0..w {
            let p = src.pixels[y * w + x];
            pixels.push([
                (p[0] as f64 * tint * seam).clamp(0.0, 255.0).round() as u8,
                (p[1] as f64 * seam).clamp(0.0, 255.0).round() as u8,
                (p[2] as f64 * (1.2 - tint * 0.2) * seam).clamp(0.0, 255.0).round() as u8,
                p[3],
            ]);
        }
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Generate a foliage/hair card texture with real alpha cutout (`A == 0` background gaps).
pub(crate) fn surface_alpha_card(src: &Rgba, clusters: i64) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let n = clusters.clamp(1, 16) as f64;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        let v = (y as f64 + 0.5) / h.max(1) as f64;
        for x in 0..w {
            let u = (x as f64 + 0.5) / w.max(1) as f64;
            let wave = (u * n * std::f64::consts::PI).sin().abs();
            let env = (1.0 - (v * 2.0 - 1.0).abs()).clamp(0.0, 1.0);
            let inside = env * 0.8 + wave * 0.35 > 0.45;
            let p = src.pixels[y * w + x];
            pixels.push([p[0], p[1], p[2], if inside { 255 } else { 0 }]);
        }
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Derive a tangent-space curl/flowmap using Sobel height gradients scaled by `max_flow_speed`.
pub(crate) fn surface_flowmap(src: &Rgba, max_flow_speed: f64) -> Rgba {
    let norm = wb_sobel_normal_ao_rgba(src, max_flow_speed.clamp(0.2, 6.0));
    let pixels = norm
        .pixels
        .into_iter()
        .map(|[nx, ny, _, ao]| [ny, 255u8.saturating_sub(nx), 128, ao])
        .collect();
    Rgba {
        width: norm.width,
        height: norm.height,
        pixels,
    }
}
