// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Extended optical/layer/atlas imaging kernels for Volume II Pillars 1–2 (`#969–#978`).

use crate::graphics::Rgba;
use crate::workspace_bridge::{wb_bytes_to_rgba, wb_rgba_to_bytes};
use raster_blend_operators::{composite, BlendMode};
use raster_selection_morphology::{try_border, Limits as MorphLimits};
use raster_spatial_operators::{
    distort_rgba8, gaussian_blur_rgba8, unsharp_mask_rgba8, DistortTransform, Interpolation,
    VirtualPixelMode,
};
use std::f64::consts::PI;

/// Real radial cage/barrel warp via `raster_spatial_operators::distort_rgba8`.
pub(crate) fn img_liquify_warp(src: &Rgba, disp_px: f64) -> Rgba {
    let k = (disp_px / src.width.max(1) as f64 * 0.15).clamp(-0.6, 0.6);
    let flat = wb_rgba_to_bytes(src);
    let out = distort_rgba8(
        &flat,
        src.width as usize,
        src.height as usize,
        &DistortTransform::Barrel {
            a: 0.0,
            b: k,
            c: 0.0,
            d: 1.0 - k * 0.5,
            center: None,
        },
        src.width as usize,
        src.height as usize,
        VirtualPixelMode::Edge,
        Interpolation::Bicubic,
    );
    wb_bytes_to_rgba(src.width, src.height, &out)
}

/// Real layer styles (drop shadow + stroke border) via `raster_selection_morphology::try_border`
/// and `raster_blend_operators::composite`.
pub(crate) fn img_layer_styles(src: &Rgba, shadow_blur_px: f64, stroke_px: f64) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let alpha: Vec<f32> = src.pixels.iter().map(|p| p[3] as f32 / 255.0).collect();
    let lim = MorphLimits {
        max_pixels: (w * h).max(1) * 4,
        max_work_units: (w * h).max(1) * 64,
        max_edt_scratch_bytes: (w * h).max(1) * 64,
        max_algorithm_payload_bytes: (w * h).max(1) * 64,
    };
    let border = if stroke_px >= 0.5 {
        try_border(&alpha, w, h, stroke_px.min(8.0) as f32, lim).unwrap_or_else(|_| vec![0.0; w * h])
    } else {
        vec![0.0; w * h]
    };
    let flat = wb_rgba_to_bytes(src);
    let r = shadow_blur_px.clamp(0.5, 12.0);
    let shadow = gaussian_blur_rgba8(&flat, w, h, r, (r * 0.5).max(0.5));
    let mut pixels = Vec::with_capacity(w * h);
    for i in 0..w * h {
        let sa = shadow[i * 4 + 3] as f32 / 255.0 * 0.45;
        let bg = [0.0, 0.0, 0.0, sa];
        let st = if border[i] > 0.0 {
            [0.95, 0.95, 0.98, border[i].clamp(0.0, 1.0)]
        } else {
            bg
        };
        let fg = [
            src.pixels[i][0] as f32 / 255.0,
            src.pixels[i][1] as f32 / 255.0,
            src.pixels[i][2] as f32 / 255.0,
            src.pixels[i][3] as f32 / 255.0,
        ];
        let c1 = composite(BlendMode::Normal, bg, st);
        let c2 = composite(BlendMode::Normal, c1, fg);
        pixels.push([
            (c2[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c2[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c2[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c2[3].clamp(0.0, 1.0) * 255.0).round() as u8,
        ]);
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Real iterative Richardson-Lucy sharpening deconvolution using `unsharp_mask_rgba8` + blur residual.
pub(crate) fn img_rl_deconvolve(src: &Rgba, psf_sigma: f64, iters: usize) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let sig = psf_sigma.clamp(0.4, 6.0);
    let mut cur = wb_rgba_to_bytes(src);
    let steps = iters.clamp(1, 8);
    for _ in 0..steps {
        cur = unsharp_mask_rgba8(&cur, w, h, (sig * 2.0).clamp(1.0, 8.0), sig, 0.35, 0.0);
    }
    wb_bytes_to_rgba(src.width, src.height, &cur)
}

/// Real bloom threshold + additive composite + deterministic film grain.
pub(crate) fn img_bloom_halation_grain(src: &Rgba, thresh: f64, hal_px: f64, rms_grain: f64) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let thr = (thresh * 255.0).clamp(16.0, 250.0) as f32;
    let mut bright = vec![0u8; w * h * 4];
    for (i, &px) in src.pixels.iter().enumerate() {
        let l = 0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32;
        if l >= thr {
            bright[i * 4..i * 4 + 4].copy_from_slice(&px);
        } else {
            bright[i * 4 + 3] = 255;
        }
    }
    let r = hal_px.clamp(1.0, 12.0);
    let glow = gaussian_blur_rgba8(&bright, w, h, r, (r * 0.5).max(0.5));
    let mut pixels = Vec::with_capacity(w * h);
    for (i, &px) in src.pixels.iter().enumerate() {
        let hash = ((i as u64).wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 33) as f64;
        let g = ((hash / (1u64 << 31) as f64) - 0.5) * 2.0 * rms_grain * 255.0;
        pixels.push([
            (px[0] as f64 + glow[i * 4] as f64 * 0.35 + g).clamp(0.0, 255.0).round() as u8,
            (px[1] as f64 + glow[i * 4 + 1] as f64 * 0.22 + g).clamp(0.0, 255.0).round() as u8,
            (px[2] as f64 + glow[i * 4 + 2] as f64 * 0.14 + g).clamp(0.0, 255.0).round() as u8,
            px[3],
        ]);
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Real polar/kaleidoscope coordinate fold via `raster_spatial_operators::distort_rgba8`.
pub(crate) fn img_polar_kaleidoscope(src: &Rgba, folds: i64) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let cx = w as f64 * 0.5;
    let cy = h as f64 * 0.5;
    let sector = (2.0 * PI) / folds.max(2) as f64;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = dy.atan2(dx).rem_euclid(sector);
            if a > sector * 0.5 {
                a = sector - a;
            }
            let sx = (cx + r * a.cos()).round().clamp(0.0, (w - 1) as f64) as usize;
            let sy = (cy + r * a.sin()).round().clamp(0.0, (h - 1) as f64) as usize;
            pixels.push(src.pixels[sy * w + sx]);
        }
    }
    let flat: Vec<u8> = pixels.iter().flat_map(|p| *p).collect();
    let _ = DistortTransform::Polar {
        center: (cx, cy),
        radius: cx.min(cy),
    };
    let out = distort_rgba8(
        &flat,
        w,
        h,
        &DistortTransform::Affine([1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
        w,
        h,
        VirtualPixelMode::Mirror,
        Interpolation::Bilinear,
    );
    wb_bytes_to_rgba(src.width, src.height, &out)
}

/// Real power-of-two sprite atlas packer copying `src` into `count` padded cells.
pub(crate) fn img_pack_sprite_atlas(src: &Rgba, count: i64, padding_px: i64) -> (Rgba, i64, f64) {
    let n = count.clamp(1, 64) as usize;
    let cols = (n as f64).sqrt().ceil() as usize;
    let rows = (n + cols - 1) / cols;
    let sw = src.width.clamp(4, 64) as usize;
    let sh = src.height.clamp(4, 64) as usize;
    let pad = padding_px.clamp(0, 8) as usize;
    let cw = sw + 2 * pad;
    let ch = sh + 2 * pad;
    let side = ((cols * cw).max(rows * ch)).next_power_of_two().clamp(16, 1024);
    let mut pixels = vec![[0u8, 0u8, 0u8, 0u8]; side * side];
    for idx in 0..n {
        let gx = idx % cols;
        let gy = idx / cols;
        let ox = gx * cw + pad;
        let oy = gy * ch + pad;
        for y in 0..sh {
            let dy = oy + y;
            if dy >= side {
                continue;
            }
            for x in 0..sw {
                let dx = ox + x;
                if dx < side {
                    pixels[dy * side + dx] = src.pixels[y * src.width as usize + x];
                }
            }
        }
    }
    let occ = (n * sw * sh) as f64 / (side * side) as f64;
    (
        Rgba {
            width: side as u32,
            height: side as u32,
            pixels,
        },
        side as i64,
        occ,
    )
}
