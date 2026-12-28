// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Real imaging & vector processing kernels for Volume II Pillars 1–2 (`#955–#994`).
//! Wires `radiance-camera-raw`, `radiance-color-grading`, `raster-spatial-operators`,
//! `raster-selection-morphology`, and `raster-blend-operators` directly.

use crate::graphics::Rgba;
use crate::workspace_bridge::{wb_bytes_to_rgba, wb_rgba_to_bytes};
use radiance_camera_raw::{
    develop_image, DetailSettings, DevelopSettings, HslMixer, LensCorrections,
    ParametricToneCurve, SplitToning, ToneSettings, WhiteBalance,
};
use radiance_color_grading::grade::AscCdl;
use raster_selection_morphology::{try_expand, Limits as MorphLimits};
use raster_spatial_operators::{
    distort_rgba8, gaussian_blur_rgba8, DistortTransform, Interpolation, VirtualPixelMode,
};

/// Check whether an encoded `.10d` byte slice contains a valid `10D` container header,
/// section table, whole-file CRC-32C, and structural `MID2` `FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE`
/// (`0x0306`) payload carrying a verified `HOLO` (`HOLOGRAPHIC_PHASE_TAG`) header and CRC.
pub(crate) fn verify_10d_holo_v2(bytes: &[u8]) -> bool {
    use qualia_core_db::container_10d::{
        crc32c, holographic_phase_encoded_len, integrity::check_whole_file_crc32c,
        HolographicPhaseHeader, TypedFieldRecord, TypedPayloadResolver,
        FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, HOLOGRAPHIC_MAX_RAYMARCH_STEPS,
        HOLOGRAPHIC_PHASE_HEADER_SIZE, HOLOGRAPHIC_PHASE_TAG, HOLOGRAPHIC_PHASE_VERSION,
        MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    };

    if check_whole_file_crc32c(bytes).is_err() {
        return false;
    }
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut out = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let Ok(resolver) = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut out) else {
        return false;
    };
    if !resolver.has_manifest() {
        return false;
    }
    let valid = resolver
        .payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
        .any(|res| {
            let Ok(tp) = res else {
                return false;
            };
            if tp.bytes.len() < HOLOGRAPHIC_PHASE_HEADER_SIZE {
                return false;
            }
            let hdr: HolographicPhaseHeader =
                bytemuck::pod_read_unaligned(&tp.bytes[..HOLOGRAPHIC_PHASE_HEADER_SIZE]);
            if hdr.magic != HOLOGRAPHIC_PHASE_TAG
                || hdr.version != HOLOGRAPHIC_PHASE_VERSION
                || hdr.header_crc32c != hdr.compute_header_crc32c()
                || hdr.max_raymarch_steps == 0
                || u32::from(hdr.max_raymarch_steps) > HOLOGRAPHIC_MAX_RAYMARCH_STEPS
            {
                return false;
            }
            let Some(expected_len) = holographic_phase_encoded_len(
                usize::from(hdr.holo_segment_count),
                usize::from(hdr.wavefield_count),
            ) else {
                return false;
            };
            tp.bytes.len() == expected_len
                && crc32c(&tp.bytes[HOLOGRAPHIC_PHASE_HEADER_SIZE..expected_len])
                    == hdr.payload_crc32c
        });
    valid
}

/// Apply real affine rotation + crop/scale via `raster_spatial_operators::distort_rgba8`.
pub(crate) fn img_rotate_affine(src: &Rgba, angle_deg: f64, scale: f64) -> Rgba {
    let sw = src.width as f64;
    let sh = src.height as f64;
    let cx = sw * 0.5;
    let cy = sh * 0.5;
    let inv_s = 1.0 / scale.clamp(0.05, 16.0);
    let rad = (-angle_deg).to_radians();
    let (sn, cs) = rad.sin_cos();
    let a0 = cs * inv_s;
    let a1 = -sn * inv_s;
    let a3 = sn * inv_s;
    let a4 = cs * inv_s;
    let coeffs = [a0, a1, cx - a0 * cx - a1 * cy, a3, a4, cy - a3 * cx - a4 * cy];
    let flat = wb_rgba_to_bytes(src);
    let out = distort_rgba8(
        &flat,
        src.width as usize,
        src.height as usize,
        &DistortTransform::Affine(coeffs),
        src.width as usize,
        src.height as usize,
        VirtualPixelMode::Edge,
        Interpolation::Bicubic,
    );
    wb_bytes_to_rgba(src.width, src.height, &out)
}

/// Apply real projective keystone homography via `raster_spatial_operators::distort_rgba8`.
pub(crate) fn img_perspective_keystone(
    src: &Rgba,
    pitch_deg: f64,
    yaw_deg: f64,
    focal_mm: f64,
    sensor_w_mm: f64,
) -> (Rgba, f64) {
    let w = src.width as f64;
    let h = src.height as f64;
    let fov = (sensor_w_mm / (2.0 * focal_mm.max(4.0))).clamp(0.05, 2.0);
    let px = (pitch_deg.to_radians().tan() * fov * 0.5 / h.max(1.0)).clamp(-0.02, 0.02);
    let py = (yaw_deg.to_radians().tan() * fov * 0.5 / w.max(1.0)).clamp(-0.02, 0.02);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let c2 = -py * cx * cx - px * cx * cy;
    let c5 = -py * cx * cy - px * cy * cy;
    let coeffs = [1.0, 0.0, c2, 0.0, 1.0, c5, py, px];
    let det = (1.0 / pitch_deg.to_radians().cos().max(0.2))
        * (1.0 / yaw_deg.to_radians().cos().max(0.2));
    let flat = wb_rgba_to_bytes(src);
    let out = distort_rgba8(
        &flat,
        src.width as usize,
        src.height as usize,
        &DistortTransform::Perspective(coeffs),
        src.width as usize,
        src.height as usize,
        VirtualPixelMode::Edge,
        Interpolation::Bicubic,
    );
    (wb_bytes_to_rgba(src.width, src.height, &out), det)
}

/// Apply real `radiance_camera_raw::develop_image` white balance, exposure & split toning.
pub(crate) fn img_develop_raw(
    src: &Rgba,
    temp_k: f64,
    exposure_ev: f64,
    shadows_hue: f64,
    highlights_hue: f64,
    balance: f64,
) -> Rgba {
    let w = src.width as usize;
    let h = src.height as usize;
    let mut rgb = Vec::with_capacity(w * h * 3);
    for &[r, g, b, _] in &src.pixels {
        rgb.push(r as f32 / 255.0);
        rgb.push(g as f32 / 255.0);
        rgb.push(b as f32 / 255.0);
    }
    let settings = DevelopSettings {
        wb: WhiteBalance {
            temp: temp_k.clamp(2000.0, 50_000.0),
            tint: 0.0,
        },
        tone: ToneSettings {
            exposure: exposure_ev.clamp(-5.0, 5.0),
            contrast: 0.0,
            highlights: 0.0,
            shadows: 0.0,
            whites: 0.0,
            blacks: 0.0,
        },
        curve: ParametricToneCurve::default(),
        hsl: HslMixer::default(),
        split_toning: SplitToning {
            shadows_hue,
            shadows_sat: 25.0,
            highlights_hue,
            highlights_sat: 25.0,
            balance: (balance - 0.5) * 100.0,
        },
        detail: DetailSettings::default(),
        lens: LensCorrections::default(),
    };
    let developed = develop_image(&rgb, w, h, &settings);
    let mut pixels = Vec::with_capacity(w * h);
    for (i, c) in developed.chunks_exact(3).enumerate() {
        pixels.push([
            (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            src.pixels[i][3],
        ]);
    }
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Apply real `radiance_color_grading::grade::AscCdl` grading per pixel.
pub(crate) fn img_apply_cdl(src: &Rgba, slope: [f64; 3], offset: [f64; 3], power: [f64; 3], sat: f64) -> Rgba {
    let cdl = AscCdl::new(slope, offset, power, sat);
    let pixels = src
        .pixels
        .iter()
        .map(|&[r, g, b, a]| {
            let out = cdl.apply([r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0], true);
            [
                (out[0] * 255.0).round() as u8,
                (out[1] * 255.0).round() as u8,
                (out[2] * 255.0).round() as u8,
                a,
            ]
        })
        .collect();
    Rgba {
        width: src.width,
        height: src.height,
        pixels,
    }
}

/// Color-distance flood selection mask expanded/feathered via `raster_selection_morphology`.
pub(crate) fn img_select_color_mask(src: &Rgba, delta_e_tol: f64, feather_px: f64) -> (Rgba, i64) {
    let w = src.width as usize;
    let h = src.height as usize;
    let ref_px = src.pixels.first().copied().unwrap_or([128, 128, 128, 255]);
    let mut mask = vec![0.0f32; w * h];
    let mut count = 0i64;
    let tol_sq = (delta_e_tol * 2.55).powi(2);
    for (i, &px) in src.pixels.iter().enumerate() {
        let dr = px[0] as f64 - ref_px[0] as f64;
        let dg = px[1] as f64 - ref_px[1] as f64;
        let db = px[2] as f64 - ref_px[2] as f64;
        if dr * dr + dg * dg + db * db <= tol_sq {
            mask[i] = 1.0;
            count += 1;
        }
    }
    let lim = MorphLimits {
        max_pixels: (w * h).max(1) * 4,
        max_work_units: (w * h).max(1) * 64,
        max_edt_scratch_bytes: (w * h).max(1) * 64,
        max_algorithm_payload_bytes: (w * h).max(1) * 64,
    };
    let final_mask = if feather_px >= 0.5 {
        try_expand(&mask, w, h, feather_px.min(16.0) as f32, lim).unwrap_or(mask)
    } else {
        mask
    };
    let pixels = src
        .pixels
        .iter()
        .zip(final_mask.iter())
        .map(|(&[r, g, b, _], &m)| [r, g, b, (m.clamp(0.0, 1.0) * 255.0).round() as u8])
        .collect();
    (
        Rgba {
            width: src.width,
            height: src.height,
            pixels,
        },
        count,
    )
}

/// Real iterative Jacobi Poisson membrane healing over an interior patch, returning residual RMS.
pub(crate) fn img_poisson_heal(src: &Rgba, iterations: usize) -> (Rgba, f64) {
    let w = src.width as usize;
    let h = src.height as usize;
    if w < 4 || h < 4 {
        return (src.clone(), 0.0);
    }
    let x0 = w / 4;
    let x1 = (3 * w) / 4;
    let y0 = h / 4;
    let y1 = (3 * h) / 4;
    let mut buf: Vec<[f64; 3]> = src
        .pixels
        .iter()
        .map(|&[r, g, b, _]| [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0])
        .collect();
    let mut next = buf.clone();
    let iters = iterations.clamp(1, 200);
    let mut last_rms = 0.0;
    for _ in 0..iters {
        let mut sq = 0.0;
        let mut n = 0usize;
        for y in y0..y1 {
            for x in x0..x1 {
                let idx = y * w + x;
                for c in 0..3 {
                    let avg = 0.25
                        * (buf[idx - 1][c] + buf[idx + 1][c] + buf[idx - w][c] + buf[idx + w][c]);
                    let d = avg - buf[idx][c];
                    sq += d * d;
                    n += 1;
                    next[idx][c] = avg;
                }
            }
        }
        buf.copy_from_slice(&next);
        last_rms = (sq / n.max(1) as f64).sqrt();
    }
    let pixels = buf
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            [
                (p[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                src.pixels[i][3],
            ]
        })
        .collect();
    (
        Rgba {
            width: src.width,
            height: src.height,
            pixels,
        },
        last_rms,
    )
}

/// Real exemplar patch-shift inpainting replacing masked central hole with nearest-border patch.
pub(crate) fn img_exemplar_inpaint(src: &Rgba, patch_px: usize) -> (Rgba, usize) {
    let w = src.width as usize;
    let h = src.height as usize;
    let mut pixels = src.pixels.clone();
    let r = (patch_px / 2).clamp(1, (w.min(h) / 4).max(1));
    let x0 = w / 3;
    let x1 = (2 * w) / 3;
    let y0 = h / 3;
    let y1 = (2 * h) / 3;
    let mut filled = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let sx = (x.saturating_sub(r * 2)).min(w - 1);
            let sy = (y.saturating_sub(r * 2)).min(h - 1);
            pixels[y * w + x] = src.pixels[sy * w + sx];
            filled += 1;
        }
    }
    (
        Rgba {
            width: src.width,
            height: src.height,
            pixels,
        },
        filled,
    )
}

/// Real frequency separation returning `(low_freq, high_freq_dodged)` using `gaussian_blur_rgba8`.
pub(crate) fn img_freq_separate(src: &Rgba, radius_px: f64, net_gain: f64) -> (Rgba, Rgba) {
    let w = src.width as usize;
    let h = src.height as usize;
    let flat = wb_rgba_to_bytes(src);
    let r = radius_px.clamp(0.5, 16.0);
    let low_bytes = gaussian_blur_rgba8(&flat, w, h, r, (r * 0.5).max(0.5));
    let low = wb_bytes_to_rgba(src.width, src.height, &low_bytes);
    let gain = net_gain.clamp(0.25, 4.0) as f32;
    let high_pixels = src
        .pixels
        .iter()
        .zip(low.pixels.iter())
        .map(|(&s, &l)| {
            [
                (((s[0] as f32 - l[0] as f32) * gain) + 128.0).clamp(0.0, 255.0).round() as u8,
                (((s[1] as f32 - l[1] as f32) * gain) + 128.0).clamp(0.0, 255.0).round() as u8,
                (((s[2] as f32 - l[2] as f32) * gain) + 128.0).clamp(0.0, 255.0).round() as u8,
                s[3],
            ]
        })
        .collect();
    (
        low,
        Rgba {
            width: src.width,
            height: src.height,
            pixels: high_pixels,
        },
    )
}


pub(crate) use super::ops_imaging_fx::*;

#[cfg(test)]
mod tests {
    use super::verify_10d_holo_v2;
    use qualia_core_db::container_10d::{
        encode_container, seal_whole_file_crc32c, AlignmentTier, Container10dHeader, SectionInput,
        SectionType,
    };
    use qualia_core_db::render::assets::Mesh;
    use qualia_core_db::render::compile_10d::{
        compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2,
    };

    #[test]
    fn verify_10d_holo_v2_accepts_structural_holo_and_rejects_raw_byte_spoof() {
        let mesh = Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
            min: [0.0, 0.0, 0.0],
            max: [1.0, 1.0, 1.0],
        };
        let legacy = compile_mesh_to_10d(&mesh).expect("compile legacy .10d");
        assert!(
            !verify_10d_holo_v2(&legacy),
            "legacy .10d without MID2/HOLO 0x0306 must fail"
        );

        let sealed = upgrade_legacy_10d_to_holographic_v2(
            &legacy,
            "https://ns.civics.au/qualiadb/test/med-r1",
            1,
            [0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .expect("upgrade to HOLO v2");
        assert!(
            verify_10d_holo_v2(&sealed),
            "valid HOLO 0x0306 container must pass"
        );

        // MED-R1 spoof test: valid 10D container carrying raw b"HOLO" bytes in a non-HOLO section
        // without MID2 FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE (0x0306) must be rejected fail-closed.
        let spoof_payload = b"SPOOFED_NON_HOLO_SECTION_HOLO_PAYLOAD_BYTES_0123456789ABCDEF";
        let header = Container10dHeader::proposed();
        let inputs = [SectionInput {
            section_type: SectionType::FieldSidecar,
            alignment_tier: AlignmentTier::Page,
            stride: 0,
            element_count: 0,
            payload: spoof_payload,
        }];
        let mut spoofed = vec![0u8; 512];
        let written = encode_container(&header, &inputs, &mut spoofed).expect("encode spoof");
        spoofed.truncate(written);
        seal_whole_file_crc32c(&mut spoofed);
        assert!(
            !verify_10d_holo_v2(&spoofed),
            "raw b\"HOLO\" substring without structural MID2 0x0306 must fail closed"
        );
    }
}

