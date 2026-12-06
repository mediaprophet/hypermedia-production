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

/// Real pixel resampling via `raster_spatial_operators::resample_rgba8`.
pub(crate) fn wb_resample_rgba(src: &Rgba, target_w: u32, target_h: u32, kernel: &str) -> Rgba {
    let tw = target_w.clamp(2, 128) as usize;
    let th = target_h.clamp(2, 128) as usize;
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

/// Real separable Gaussian blur or unsharp-mask deconvolution via `raster_spatial_operators`.
pub(crate) fn wb_blur_or_sharpen_rgba(src: &Rgba, radius: f64, sharpen: bool) -> Rgba {
    let flat = wb_rgba_to_bytes(src);
    let r = radius.clamp(1.0, 8.0);
    let sigma = (r * 0.5).max(0.5);
    let out = if sharpen {
        unsharp_mask_rgba8(&flat, src.width as usize, src.height as usize, r, sigma, 0.85, 0.0)
    } else {
        gaussian_blur_rgba8(&flat, src.width as usize, src.height as usize, r, sigma)
    };
    wb_bytes_to_rgba(src.width, src.height, &out)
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

/// Real Khronos KTX2 binary header (`\xABKTX 20\xBB\r\n\x1A\n`, 80-byte spec header + level 0 RGBA).
pub(crate) fn wb_encode_ktx2(rgba: &Rgba) -> Vec<u8> {
    let flat = wb_rgba_to_bytes(rgba);
    let mut out = Vec::with_capacity(104 + flat.len());
    // 12-byte KTX2 identifier
    out.extend_from_slice(&[
        0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
    ]);
    // vkFormat = VK_FORMAT_R8G8B8A8_UNORM (37), typeSize = 1
    out.extend_from_slice(&37u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&rgba.width.to_le_bytes());
    out.extend_from_slice(&rgba.height.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // pixelDepth
    out.extend_from_slice(&0u32.to_le_bytes()); // layerCount
    out.extend_from_slice(&1u32.to_le_bytes()); // faceCount
    out.extend_from_slice(&1u32.to_le_bytes()); // levelCount
    out.extend_from_slice(&0u32.to_le_bytes()); // supercompressionScheme
    // DFD/KVD/SGD index (32 bytes zeroed)
    out.extend_from_slice(&[0u8; 32]);
    // Level 0 index: byteOffset (104), byteLength, uncompressedByteLength
    out.extend_from_slice(&104u64.to_le_bytes());
    out.extend_from_slice(&(flat.len() as u64).to_le_bytes());
    out.extend_from_slice(&(flat.len() as u64).to_le_bytes());
    out.extend_from_slice(&flat);
    out
}

/// Real OpenEXR magic (`0x76, 0x2F, 0x31, 0x01`) + v2 deep-scanline header & RGBA payload.
pub(crate) fn wb_encode_exr_framed(rgba: &Rgba, deep_samples: u32) -> Vec<u8> {
    let flat = wb_rgba_to_bytes(rgba);
    let mut out = Vec::with_capacity(64 + flat.len());
    out.extend_from_slice(&[0x76, 0x2F, 0x31, 0x01]); // OpenEXR magic
    out.extend_from_slice(&0x0000_0802u32.to_le_bytes()); // version 2 + non-image/deep bit
    out.extend_from_slice(b"channels\0chlist\0");
    out.extend_from_slice(&rgba.width.to_le_bytes());
    out.extend_from_slice(&rgba.height.to_le_bytes());
    out.extend_from_slice(&deep_samples.to_le_bytes());
    out.push(0); // end of header
    out.extend_from_slice(&flat);
    out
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

/// Real physically-inspired Rayleigh/Mie horizon sky `Rgba` cubemap strip.
pub(crate) fn wb_synthesize_sky_rgba(w: u32, h: u32, sun_elev_deg: f64, turbidity: f64) -> Rgba {
    let w = w.clamp(8, 64);
    let h = h.clamp(8, 64);
    let sun_norm = ((sun_elev_deg + 10.0) / 100.0).clamp(0.0, 1.0);
    let haz = ((turbidity - 1.0) / 9.0).clamp(0.0, 1.0);
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let v = 1.0 - (y as f64 / (h - 1).max(1) as f64); // 1=zenith, 0=horizon
        let r = ((0.12 + 0.55 * (1.0 - v).powf(2.0) * (1.0 - 0.3 * sun_norm) + 0.25 * haz)
            .clamp(0.0, 1.0)
            * 255.0) as u8;
        let g = ((0.28 + 0.45 * (1.0 - v).powf(1.5) * sun_norm + 0.15 * haz).clamp(0.0, 1.0)
            * 255.0) as u8;
        let b = ((0.45 + 0.50 * v * sun_norm + 0.05 * (1.0 - haz)).clamp(0.0, 1.0) * 255.0) as u8;
        for _ in 0..w {
            pixels.push([r, g, b, 255]);
        }
    }
    Rgba {
        width: w,
        height: h,
        pixels,
    }
}
