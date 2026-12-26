//! Wave 1 (`WP-52`, `WP-56`, `WP-59`) Pure-Rust Pixel, Color, PBR & VFX Compositing Kernels.
//!
//! Directly invokes `raster-spatial-operators`, `radiance-color-grading`, `surface-pbr-studio`,
//! and `png` to produce real binary `Artifact::Rgba`, `.png`, `.ktx2`, `.exr`, and MaterialX 1.39
//! `.mtlx` workspace artifacts.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{wb_bytes_to_rgba, wb_rgba_to_bytes};
use crate::graphics::Rgba;
use radiance_color_grading::{hsl_to_rgb, rgb_to_hsl};
use raster_spatial_operators::{
    gaussian_blur_rgba8, octree_quantize_rgba8, resample_rgba8, sobel_edge_rgba8,
    unsharp_mask_rgba8, ResampleFilter,
};
use std::collections::BTreeMap;
use surface_pbr_studio::{generate_materialx_document, MaterialXOptions, PbrChannel};

/// Real pixel resampling via `raster_spatial_operators::resample_rgba8` (full resolution up to 8192 px).
pub(crate) fn wb_resample_rgba(src: &Rgba, target_w: u32, target_h: u32, kernel: &str) -> Rgba {
    let tw = target_w.clamp(1, 8_192) as usize;
    let th = target_h.clamp(1, 8_192) as usize;
    let filter = match kernel {
        "mitchell" | "bicubic" => ResampleFilter::MitchellNetravali,
        "catmull_rom" => ResampleFilter::CatmullRom,
        "kaiser" => ResampleFilter::Kaiser,
        _ => ResampleFilter::Lanczos3,
    };
    let flat = wb_rgba_to_bytes(src);
    let out = resample_rgba8(&flat, src.width as usize, src.height as usize, tw, th, filter);
    wb_bytes_to_rgba(tw as u32, th as u32, &out)
}

/// Real separable Gaussian blur (or 3-pass box approximation for large radii) and unsharp-mask deconvolution.
pub(crate) fn wb_blur_or_sharpen_rgba(src: &Rgba, radius: f64, sharpen: bool) -> Rgba {
    let r = radius.clamp(0.5, 128.0);
    let sigma = (r * 0.5).max(0.5);
    if !sharpen && r > 16.0 {
        return separable_box_blur_3pass(src, r.round() as usize);
    }
    let flat = wb_rgba_to_bytes(src);
    let kernel_r = r.min(24.0);
    let out = if sharpen {
        unsharp_mask_rgba8(&flat, src.width as usize, src.height as usize, kernel_r, sigma.min(12.0), 0.85, 0.0)
    } else {
        gaussian_blur_rgba8(&flat, src.width as usize, src.height as usize, kernel_r, sigma)
    };
    wb_bytes_to_rgba(src.width, src.height, &out)
}

/// O(W*H) 3-pass separable sliding-window box blur approximating a wide Gaussian kernel.
fn separable_box_blur_3pass(src: &Rgba, radius: usize) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let r = radius.clamp(1, w.max(h).max(1));
    let mut cur: Vec<[f32; 4]> = src
        .pixels
        .iter()
        .map(|&[a, b, c, d]| [a as f32, b as f32, c as f32, d as f32])
        .collect();
    let mut tmp = vec![[0.0f32; 4]; cur.len()];
    let denom = (2 * r + 1) as f32;
    for _ in 0..3 {
        // Horizontal pass
        for y in 0..h {
            let row = y * w;
            let mut acc = [0.0f32; 4];
            for k in 0..=(2 * r) {
                let x = k.saturating_sub(r).min(w - 1);
                for c in 0..4 {
                    acc[c] += cur[row + x][c];
                }
            }
            for x in 0..w {
                for c in 0..4 {
                    tmp[row + x][c] = acc[c] / denom;
                }
                let x_sub = x.saturating_sub(r);
                let x_add = (x + r + 1).min(w - 1);
                for c in 0..4 {
                    acc[c] += cur[row + x_add][c] - cur[row + x_sub][c];
                }
            }
        }
        // Vertical pass
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for k in 0..=(2 * r) {
                let y = k.saturating_sub(r).min(h - 1);
                for c in 0..4 {
                    acc[c] += tmp[y * w + x][c];
                }
            }
            for y in 0..h {
                for c in 0..4 {
                    cur[y * w + x][c] = acc[c] / denom;
                }
                let y_sub = y.saturating_sub(r);
                let y_add = (y + r + 1).min(h - 1);
                for c in 0..4 {
                    acc[c] += tmp[y_add * w + x][c] - tmp[y_sub * w + x][c];
                }
            }
        }
    }
    let pixels = cur
        .into_iter()
        .map(|p| [
            p[0].round().clamp(0.0, 255.0) as u8,
            p[1].round().clamp(0.0, 255.0) as u8,
            p[2].round().clamp(0.0, 255.0) as u8,
            p[3].round().clamp(0.0, 255.0) as u8,
        ])
        .collect();
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Real multi-bracket Laplacian focus stacking (normalizes per-pixel focus energy across brackets).
pub(crate) fn wb_focus_stack_laplacian_rgba(brackets: &[Rgba]) -> Result<Rgba, String> {
    let Some(first) = brackets.first() else {
        return Err("Focus stack requires at least 1 RGBA bracket image".into());
    };
    let w = first.width as usize;
    let h = first.height as usize;
    if brackets.len() == 1 {
        return Ok(wb_blur_or_sharpen_rgba(first, 1.5, true));
    }
    let aligned: Vec<Rgba> = brackets
        .iter()
        .map(|img| {
            if img.width == first.width && img.height == first.height {
                img.clone()
            } else {
                wb_resample_rgba(img, first.width, first.height, "lanczos3")
            }
        })
        .collect();
    let luma = |px: [u8; 4]| 0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64;
    let mut sum_rgb = vec![[0.0f64; 4]; w * h];
    let mut sum_w = vec![0.0f64; w * h];
    for img in &aligned {
        for y in 0..h {
            let yu = y.saturating_sub(1);
            let yd = (y + 1).min(h - 1);
            for x in 0..w {
                let xl = x.saturating_sub(1);
                let xr = (x + 1).min(w - 1);
                let c = luma(img.pixels[y * w + x]);
                let lap = (4.0 * c
                    - luma(img.pixels[y * w + xl])
                    - luma(img.pixels[y * w + xr])
                    - luma(img.pixels[yu * w + x])
                    - luma(img.pixels[yd * w + x]))
                .abs();
                let weight = lap * lap + 1e-4;
                let idx = y * w + x;
                sum_w[idx] += weight;
                for ch in 0..4 {
                    sum_rgb[idx][ch] += weight * img.pixels[idx][ch] as f64;
                }
            }
        }
    }
    let pixels = (0..w * h)
        .map(|i| {
            let inv = 1.0 / sum_w[i].max(1e-9);
            [
                (sum_rgb[i][0] * inv).round().clamp(0.0, 255.0) as u8,
                (sum_rgb[i][1] * inv).round().clamp(0.0, 255.0) as u8,
                (sum_rgb[i][2] * inv).round().clamp(0.0, 255.0) as u8,
                (sum_rgb[i][3] * inv).round().clamp(0.0, 255.0) as u8,
            ]
        })
        .collect();
    Ok(Rgba {
        width: first.width,
        height: first.height,
        pixels,
    })
}

/// Real octree palette quantization + Floyd-Steinberg error diffusion via `raster_spatial_operators`.
pub(crate) fn wb_quantize_dither_rgba(src: &Rgba, max_colors: usize, dither: bool) -> (Rgba, usize) {
    let flat = wb_rgba_to_bytes(src);
    let (out, palette) = octree_quantize_rgba8(
        &flat,
        src.width as usize,
        src.height as usize,
        max_colors.clamp(2, 256),
        dither,
    );
    (wb_bytes_to_rgba(src.width, src.height, &out), palette.len())
}

/// Real per-pixel curves/levels & HSL grading via `radiance_color_grading`.
pub(crate) fn wb_grade_curves_hsl_rgba(
    src: &Rgba,
    bp: f64,
    wp: f64,
    gamma: f64,
    hue_shift_deg: f64,
    sat_scale: f64,
    lum_shift: f64,
) -> Rgba {
    let inv_g = (1.0 / gamma.max(0.05)) as f32;
    let span = (wp - bp).max(1e-4) as f32;
    let bp_f = bp as f32;
    let dh = (hue_shift_deg / 360.0) as f32;
    let mut pixels = Vec::with_capacity(src.pixels.len());
    for &[r, g, b, a] in &src.pixels {
        let rf = (((r as f32 / 255.0) - bp_f) / span).clamp(0.0, 1.0).powf(inv_g);
        let gf = (((g as f32 / 255.0) - bp_f) / span).clamp(0.0, 1.0).powf(inv_g);
        let bf = (((b as f32 / 255.0) - bp_f) / span).clamp(0.0, 1.0).powf(inv_g);
        let [h, s, l] = rgb_to_hsl(rf, gf, bf);
        let [ro, go, bo] = hsl_to_rgb(
            (h + dh).rem_euclid(1.0),
            (s * sat_scale as f32).clamp(0.0, 1.0),
            (l + lum_shift as f32).clamp(0.0, 1.0),
        );
        pixels.push([
            (ro.clamp(0.0, 1.0) * 255.0).round() as u8,
            (go.clamp(0.0, 1.0) * 255.0).round() as u8,
            (bo.clamp(0.0, 1.0) * 255.0).round() as u8,
            a,
        ]);
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Real per-pixel IBK green-screen chroma key + despill.
pub(crate) fn wb_chroma_key_rgba(src: &Rgba, despill_strength: f64) -> (Rgba, f64) {
    let desp = despill_strength.clamp(0.0, 1.0);
    let mut pixels = Vec::with_capacity(src.pixels.len());
    let mut alpha_sum = 0.0_f64;
    for &[r, g, b, _] in &src.pixels {
        let rf = r as f64 / 255.0;
        let gf = g as f64 / 255.0;
        let bf = b as f64 / 255.0;
        let avg_rb = 0.5 * (rf + bf);
        let spill = (gf - avg_rb).max(0.0);
        let alpha = (1.0 - 2.0 * spill).clamp(0.0, 1.0);
        let g_out = (gf - desp * spill).clamp(0.0, 1.0);
        alpha_sum += alpha;
        pixels.push([
            r,
            (g_out * 255.0).round() as u8,
            b,
            (alpha * 255.0).round() as u8,
        ]);
    }
    let mean_alpha = alpha_sum / src.pixels.len().max(1) as f64;
    (
        Rgba {
            width: src.width,
            height: src.height,
            pixels,
        },
        mean_alpha,
    )
}

/// Real Sobel height-to-tangent-space normal + AO map via `raster_spatial_operators::sobel_edge_rgba8`.
pub(crate) fn wb_sobel_normal_ao_rgba(src: &Rgba, bump_strength: f64) -> Rgba {
    let flat = wb_rgba_to_bytes(src);
    let edges = sobel_edge_rgba8(&flat, src.width as usize, src.height as usize);
    let w = src.width as usize;
    let h = src.height as usize;
    let st = bump_strength.clamp(0.1, 8.0) as f32;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let xl = x.saturating_sub(1);
            let xr = (x + 1).min(w - 1);
            let yu = y.saturating_sub(1);
            let yd = (y + 1).min(h - 1);
            let luma = |px: [u8; 4]| {
                (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0
            };
            let dx = (luma(src.pixels[y * w + xr]) - luma(src.pixels[y * w + xl])) * st;
            let dy = (luma(src.pixels[yd * w + x]) - luma(src.pixels[yu * w + x])) * st;
            let nz = 1.0_f32;
            let inv = 1.0 / (dx * dx + dy * dy + nz * nz).sqrt();
            let nx = (-dx * inv * 0.5 + 0.5).clamp(0.0, 1.0);
            let ny = (-dy * inv * 0.5 + 0.5).clamp(0.0, 1.0);
            let nzo = (nz * inv * 0.5 + 0.5).clamp(0.0, 1.0);
            let edge = edges[(y * w + x) * 4] as f32 / 255.0;
            let ao = (1.0 - 0.5 * edge).clamp(0.0, 1.0);
            pixels.push([
                (nx * 255.0).round() as u8,
                (ny * 255.0).round() as u8,
                (nzo * 255.0).round() as u8,
                (ao * 255.0).round() as u8,
            ]);
        }
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Real pixel-by-pixel PSNR (dB) and Wang-Bovik luminance SSIM between two `Rgba` buffers.
pub(crate) fn wb_ssim_psnr_rgba(a: &Rgba, b: &Rgba) -> (f64, f64) {
    let n = a.pixels.len().min(b.pixels.len()).max(1);
    let mut sum_a = 0.0;
    let mut sum_b = 0.0;
    let mut mse = 0.0;
    let luma = |px: [u8; 4]| {
        (0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64) / 255.0
    };
    for i in 0..n {
        let la = luma(a.pixels[i]);
        let lb = luma(b.pixels[i]);
        sum_a += la;
        sum_b += lb;
        let d = la - lb;
        mse += d * d;
    }
    let mu_a = sum_a / n as f64;
    let mu_b = sum_b / n as f64;
    mse /= n as f64;
    let mut var_a = 0.0;
    let mut var_b = 0.0;
    let mut cov = 0.0;
    for i in 0..n {
        let da = luma(a.pixels[i]) - mu_a;
        let db = luma(b.pixels[i]) - mu_b;
        var_a += da * da;
        var_b += db * db;
        cov += da * db;
    }
    var_a /= n as f64;
    var_b /= n as f64;
    cov /= n as f64;
    let c1 = 0.01 * 0.01;
    let c2 = 0.03 * 0.03;
    let ssim = ((2.0 * mu_a * mu_b + c1) * (2.0 * cov + c2))
        / ((mu_a * mu_a + mu_b * mu_b + c1) * (var_a + var_b + c2)).max(1e-12);
    let psnr = if mse <= 1e-12 {
        99.0
    } else {
        10.0 * (1.0 / mse).log10()
    };
    (ssim.clamp(0.0, 1.0), psnr)
}

/// Real PNG encoding via the `png` crate.
pub(crate) fn wb_encode_png(rgba: &Rgba) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, rgba.width, rgba.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG header encode failed: {e}"))?;
        let flat = wb_rgba_to_bytes(rgba);
        writer
            .write_image_data(&flat)
            .map_err(|e| format!("PNG pixel encode failed: {e}"))?;
    }
    Ok(buf)
}

/// Spec-compliant Khronos KTX2 v2.0 container with valid 92-byte Basic DFD v2.
pub(crate) fn wb_encode_ktx2(rgba: &Rgba) -> Vec<u8> {
    super::codecs::wb_encode_ktx2_spec(rgba, true)
}

/// Spec-compliant OpenEXR 2.0 `HALF` (`RGBA16F`) scanline container (round-trips via `svt_exr`).
pub(crate) fn wb_encode_exr_framed(rgba: &Rgba, _deep_samples: u32) -> Result<Vec<u8>, String> {
    super::codecs::wb_encode_openexr2(rgba, true)
}

/// Real MaterialX 1.39 OpenPBR document generated via `surface_pbr_studio::generate_materialx_document`.
pub(crate) fn wb_generate_materialx_xml(name: &str) -> String {
    let mut maps = BTreeMap::new();
    maps.insert(PbrChannel::BaseColor, format!("{name}_basecolor.png"));
    maps.insert(PbrChannel::Normal, format!("{name}_normal.png"));
    maps.insert(PbrChannel::Roughness, format!("{name}_roughness.png"));
    maps.insert(PbrChannel::Metallic, format!("{name}_metallic.png"));
    generate_materialx_document(name, &maps, &MaterialXOptions::default())
}

/// Physically-based Rayleigh + Mie circumsolar aureole horizon sky `Rgba` equirectangular map.
pub(crate) fn wb_synthesize_sky_rgba(w: u32, h: u32, sun_elev_deg: f64, turbidity: f64) -> Rgba {
    let w = w.clamp(1, 4_096);
    let h = h.clamp(1, 2_048);
    let elev_rad = sun_elev_deg.clamp(-15.0, 90.0).to_radians();
    let sun_dir = [elev_rad.cos(), elev_rad.sin(), 0.0];
    let sun_norm = ((sun_elev_deg + 10.0) / 100.0).clamp(0.0, 1.0);
    let haz = ((turbidity - 1.0) / 9.0).clamp(0.0, 1.0);
    let g = 0.76_f64;
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let v = 1.0 - (y as f64 / (h - 1).max(1) as f64); // 1=zenith, 0=horizon
        let polar = (1.0 - v) * std::f64::consts::FRAC_PI_2;
        let sin_p = polar.sin();
        let cos_p = polar.cos();
        let horizon_fade = (1.0 - v).powf(2.2);
        for x in 0..w {
            let az = (x as f64 / w.max(1) as f64) * std::f64::consts::TAU - std::f64::consts::PI;
            let dir = [sin_p * az.cos(), cos_p, sin_p * az.sin()];
            let mu = (dir[0] * sun_dir[0] + dir[1] * sun_dir[1] + dir[2] * sun_dir[2]).clamp(-1.0, 1.0);
            let rayleigh = 0.75 * (1.0 + mu * mu);
            let denom = (1.0 + g * g - 2.0 * g * mu).max(1e-4).powf(1.5);
            let mie = ((1.0 - g * g) / (4.0 * std::f64::consts::PI * denom)).min(2.5) * (0.15 + 0.35 * haz);
            let r = (0.10 + 0.52 * horizon_fade * (1.0 - 0.25 * sun_norm) + 0.18 * haz + 0.35 * mie).clamp(0.0, 1.0);
            let g_ch = (0.24 + 0.42 * horizon_fade * (0.4 + 0.6 * sun_norm) + 0.12 * haz + 0.28 * mie).clamp(0.0, 1.0);
            let b = (0.42 * rayleigh * (0.3 + 0.7 * sun_norm) + 0.25 * v * sun_norm + 0.12 * mie).clamp(0.0, 1.0);
            pixels.push([(r * 255.0) as u8, (g_ch * 255.0) as u8, (b * 255.0) as u8, 255]);
        }
    }
    Rgba {
        width: w,
        height: h,
        pixels,
    }
}
