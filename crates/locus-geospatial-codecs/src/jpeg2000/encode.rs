// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Full pure-Rust JPEG 2000 (`.j2k` and `.jp2` / `GeoJP2` / `GMLJP2`) encoder.
//!
//! Supports lossless 5/3 reversible DWT + RCT and lossy 9/7 irreversible DWT + ICT,
//! multi-tile partitioning, 1..16 bands, 1..16-bit signed/unsigned samples, and all
//! 5 progression orders (`LRCP`, `RLCP`, `RPCL`, `PCRL`, `CPRL`).

use super::codestream::{
    compute_subbands, MARKER_COD, MARKER_EOC, MARKER_QCD, MARKER_SIZ, MARKER_SOC, MARKER_SOD,
    MARKER_SOT,
};
use super::color::{apply_ict, apply_rct};
use super::dwt::{dwt2d_53_forward, dwt2d_97_forward, quantize_97};
use super::ebcot_t1::encode_codeblock;
use super::ebcot_t2::{encode_packet, progression_order_coords, PacketBlockEntry};
use super::jp2_boxes::{build_jp2_container, Jp2ColorSpace};
use super::{J2kEncodeOptions, J2kError};

/// Encode raw interleaved pixels (`u8` for `bit_depth <= 8`, LE `i16`/`u16` for `9..=16`) to `.j2k`.
pub fn encode_j2k(samples: &[u8], opts: &J2kEncodeOptions) -> Result<Vec<u8>, J2kError> {
    let bps = if opts.bit_depth <= 8 { 1usize } else { 2usize };
    let comps = usize::from(opts.num_components);
    if opts.width == 0 || opts.height == 0 || comps == 0 || comps > 16 || !(1..=16).contains(&opts.bit_depth) {
        return Err(J2kError::EncodeError("invalid J2K dimensions/components/bit_depth".into()));
    }
    let expected = (opts.width as usize)
        .checked_mul(opts.height as usize)
        .and_then(|v| v.checked_mul(comps))
        .and_then(|v| v.checked_mul(bps))
        .ok_or_else(|| J2kError::EncodeError("sample buffer overflow".into()))?;
    if samples.len() != expected {
        return Err(J2kError::EncodeError(format!(
            "sample buffer {} != expected {}",
            samples.len(),
            expected
        )));
    }

    let mut planes = vec![vec![0i32; (opts.width as usize) * (opts.height as usize)]; comps];
    let w = opts.width as usize;
    let h = opts.height as usize;
    for y in 0..h {
        for x in 0..w {
            for c in 0..comps {
                let off = ((y * w + x) * comps + c) * bps;
                let v = if bps == 1 {
                    if opts.signed { i32::from(samples[off] as i8) } else { i32::from(samples[off]) }
                } else if opts.signed {
                    i32::from(i16::from_le_bytes([samples[off], samples[off + 1]]))
                } else {
                    i32::from(u16::from_le_bytes([samples[off], samples[off + 1]]))
                };
                planes[c][y * w + x] = v;
            }
        }
    }
    encode_j2k_i32_planes(&planes, opts)
}

/// Encode signed/unsigned integer component planes directly into a raw `.j2k` codestream.
pub fn encode_j2k_i32_planes(planes: &[Vec<i32>], opts: &J2kEncodeOptions) -> Result<Vec<u8>, J2kError> {
    let comps = usize::from(opts.num_components);
    let w = opts.width as usize;
    let h = opts.height as usize;
    if planes.len() != comps || planes.iter().any(|p| p.len() != w * h) {
        return Err(J2kError::EncodeError("plane dimensions mismatch".into()));
    }
    let tw_cfg = opts.tile_width.max(1).min(opts.width);
    let th_cfg = opts.tile_height.max(1).min(opts.height);
    let use_mct = opts.use_mct && comps >= 3;
    let guard_bits = 2u8;
    let quant_step = f64::from(opts.quantization_step.max(1e-4));

    let mut out = Vec::new();
    // SOC
    out.extend_from_slice(&MARKER_SOC.to_be_bytes());
    // SIZ
    write_siz(&mut out, opts, tw_cfg, th_cfg);
    // COD
    write_cod(&mut out, opts, use_mct);
    // QCD
    write_qcd(&mut out, opts, guard_bits, quant_step);

    let ntx = opts.width.div_ceil(tw_cfg);
    let nty = opts.height.div_ceil(th_cfg);
    let cbw = 1usize << (usize::from(opts.codeblock_width_exp & 0x0F) + 2).min(10);
    let cbh = 1usize << (usize::from(opts.codeblock_height_exp & 0x0F) + 2).min(10);
    let max_bp = opts.bit_depth.saturating_add(guard_bits).saturating_add(4).min(30);

    for ty in 0..nty {
        for tx in 0..ntx {
            let tile_idx = (ty * ntx + tx) as u16;
            let tx0 = (tx * tw_cfg) as usize;
            let ty0 = (ty * th_cfg) as usize;
            let tw = ((tx + 1) * tw_cfg).min(opts.width) as usize - tx0;
            let th = ((ty + 1) * th_cfg).min(opts.height) as usize - ty0;

            let mut tile_body = Vec::new();
            let subbands = compute_subbands(tw, th, opts.decomposition_levels);
            let mut dwt_planes = vec![vec![0i32; tw * th]; comps];

            if opts.reversible {
                let mut ints = extract_tile_ints(planes, w, tx0, ty0, tw, th, opts.bit_depth, opts.signed);
                if use_mct {
                    let (head, rest) = ints.split_at_mut(1);
                    let (mid, tail) = rest.split_at_mut(1);
                    apply_rct(&mut head[0], &mut mid[0], &mut tail[0]);
                }
                for (c, plane) in ints.iter_mut().enumerate() {
                    dwt2d_53_forward(plane, tw, th, opts.decomposition_levels);
                    dwt_planes[c] = std::mem::take(plane);
                }
            } else {
                let mut floats: Vec<Vec<f64>> = extract_tile_ints(planes, w, tx0, ty0, tw, th, opts.bit_depth, opts.signed)
                    .into_iter()
                    .map(|p| p.into_iter().map(f64::from).collect())
                    .collect();
                if use_mct {
                    let (head, rest) = floats.split_at_mut(1);
                    let (mid, tail) = rest.split_at_mut(1);
                    apply_ict(&mut head[0], &mut mid[0], &mut tail[0]);
                }
                for (c, plane) in floats.iter_mut().enumerate() {
                    dwt2d_97_forward(plane, tw, th, opts.decomposition_levels);
                    dwt_planes[c] = quantize_97(plane, quant_step);
                }
            }

            let coords = progression_order_coords(
                opts.progression_order,
                1,
                opts.decomposition_levels + 1,
                opts.num_components,
                1,
            );
            for coord in coords {
                let c = usize::from(coord.comp);
                for sb in subbands.iter().filter(|sb| sb.res_level == coord.res) {
                    let nx = sb.w.div_ceil(cbw);
                    let ny = sb.h.div_ceil(cbh);
                    let mut entries = Vec::with_capacity(nx * ny);
                    for by_i in 0..ny {
                        for bx_i in 0..nx {
                            let bx = bx_i * cbw;
                            let by = by_i * cbh;
                            let bw = (sb.w - bx).min(cbw);
                            let bh = (sb.h - by).min(cbh);
                            let mut blk = vec![0i32; bw * bh];
                            for ry in 0..bh {
                                for rx in 0..bw {
                                    blk[ry * bw + rx] = dwt_planes[c][(sb.y + by + ry) * tw + (sb.x + bx + rx)];
                                }
                            }
                            let enc = encode_codeblock(&blk, bw, bh, sb.kind, max_bp);
                            entries.push(PacketBlockEntry {
                                num_passes: enc.num_passes,
                                zero_bitplanes: enc.zero_bitplanes,
                                data: enc.bytes,
                            });
                        }
                    }
                    let pkt = encode_packet(&entries, nx, ny);
                    tile_body.extend_from_slice(&pkt);
                }
            }

            // SOT (12 bytes) + SOD (2 bytes) + tile_body
            let psot = (14 + tile_body.len()) as u32;
            out.extend_from_slice(&MARKER_SOT.to_be_bytes());
            out.extend_from_slice(&10u16.to_be_bytes());
            out.extend_from_slice(&tile_idx.to_be_bytes());
            out.extend_from_slice(&psot.to_be_bytes());
            out.push(0); // TPsot
            out.push(1); // TNsot
            out.extend_from_slice(&MARKER_SOD.to_be_bytes());
            out.extend_from_slice(&tile_body);
        }
    }

    // EOC
    out.extend_from_slice(&MARKER_EOC.to_be_bytes());
    Ok(out)
}

/// Encode raw interleaved pixels into a standards-compliant `.jp2` container file.
pub fn encode_jp2(samples: &[u8], opts: &J2kEncodeOptions) -> Result<Vec<u8>, J2kError> {
    encode_jp2_with_geojp2(samples, opts, None, None)
}

/// Encode raw interleaved pixels into a `.jp2` container with optional `GeoJP2` UUID GeoTIFF
/// and/or `GMLJP2` XML georeferencing boxes.
pub fn encode_jp2_with_geojp2(
    samples: &[u8],
    opts: &J2kEncodeOptions,
    geojp2_geotiff: Option<&[u8]>,
    gmljp2_xml: Option<&str>,
) -> Result<Vec<u8>, J2kError> {
    let cs = encode_j2k(samples, opts)?;
    let color_space = if opts.num_components == 1 {
        Jp2ColorSpace::Grayscale
    } else {
        opts.color_space
    };
    Ok(build_jp2_container(
        &cs,
        opts.width,
        opts.height,
        opts.num_components,
        opts.bit_depth,
        opts.signed,
        color_space,
        geojp2_geotiff,
        gmljp2_xml,
    ))
}

fn extract_tile_ints(
    planes: &[Vec<i32>],
    full_w: usize,
    tx0: usize,
    ty0: usize,
    tw: usize,
    th: usize,
    bit_depth: u8,
    signed: bool,
) -> Vec<Vec<i32>> {
    let shift = if signed { 0i32 } else { 1i32 << (bit_depth - 1) };
    planes
        .iter()
        .map(|src| {
            let mut dst = Vec::with_capacity(tw * th);
            for y in 0..th {
                let row = &src[(ty0 + y) * full_w + tx0..(ty0 + y) * full_w + tx0 + tw];
                for &v in row {
                    dst.push(v - shift);
                }
            }
            dst
        })
        .collect()
}

fn write_siz(out: &mut Vec<u8>, opts: &J2kEncodeOptions, tw: u32, th: u32) {
    let csiz = opts.num_components;
    let lsiz = 38u16 + csiz * 3;
    out.extend_from_slice(&MARKER_SIZ.to_be_bytes());
    out.extend_from_slice(&lsiz.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // Rsiz (baseline)
    out.extend_from_slice(&opts.width.to_be_bytes());
    out.extend_from_slice(&opts.height.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes()); // XOsiz
    out.extend_from_slice(&0u32.to_be_bytes()); // YOsiz
    out.extend_from_slice(&tw.to_be_bytes());
    out.extend_from_slice(&th.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes()); // XTOsiz
    out.extend_from_slice(&0u32.to_be_bytes()); // YTOsiz
    out.extend_from_slice(&csiz.to_be_bytes());
    let ssiz = (opts.bit_depth.saturating_sub(1) & 0x7F) | if opts.signed { 0x80 } else { 0 };
    for _ in 0..csiz {
        out.push(ssiz);
        out.push(1);
        out.push(1);
    }
}

fn write_cod(out: &mut Vec<u8>, opts: &J2kEncodeOptions, use_mct: bool) {
    out.extend_from_slice(&MARKER_COD.to_be_bytes());
    out.extend_from_slice(&12u16.to_be_bytes());
    out.push(0); // Scod
    out.push(opts.progression_order as u8);
    out.extend_from_slice(&1u16.to_be_bytes()); // layers
    out.push(u8::from(use_mct));
    out.push(opts.decomposition_levels);
    out.push(opts.codeblock_width_exp & 0x0F);
    out.push(opts.codeblock_height_exp & 0x0F);
    out.push(0); // code-block style
    out.push(if opts.reversible { 1 } else { 0 });
}

fn write_qcd(out: &mut Vec<u8>, opts: &J2kEncodeOptions, guard_bits: u8, step: f64) {
    out.extend_from_slice(&MARKER_QCD.to_be_bytes());
    if opts.reversible {
        out.extend_from_slice(&4u16.to_be_bytes());
        out.push((guard_bits << 5) | 0); // style 0 = no quantization
        out.push(opts.bit_depth << 3);
    } else {
        // Encode scalar step size into ISO 15444-1 16-bit `(exp, mantissa)` representation.
        let mut exp = 0i32;
        let mut norm = step;
        while norm < 1.0 && exp < 31 {
            norm *= 2.0;
            exp += 1;
        }
        while norm >= 2.0 && exp > 0 {
            norm *= 0.5;
            exp -= 1;
        }
        let mant = ((norm - 1.0) * 2048.0).round().clamp(0.0, 2047.0) as u16;
        let spqcd = ((exp as u16) << 11) | mant;
        let n_sb = 1 + 3 * usize::from(opts.decomposition_levels);
        let lqcd = (3 + 2 * n_sb) as u16;
        out.extend_from_slice(&lqcd.to_be_bytes());
        out.push((guard_bits << 5) | 2); // style 2 = scalar expounded per-subband
        for _ in 0..n_sb {
            out.extend_from_slice(&spqcd.to_be_bytes());
        }
    }
}
