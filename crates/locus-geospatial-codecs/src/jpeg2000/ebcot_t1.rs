// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO/IEC 15444-1 Annex D EBCOT Tier-1 code-block bitplane coder.
//!
//! Implements all three coding passes per bitplane (**Significance Propagation**,
//! **Magnitude Refinement**, and **Cleanup**), the 19-context adaptive probability
//! model (ZC 0..8, SC 9..13, MR 14..16, RUN 17, UNIFORM 18), sign coding with XOR
//! prediction, and 4-row stripe run-length coding using `MqEncoder` / `MqDecoder`.

use super::mq_coder::{MqContext, MqDecoder, MqEncoder};
use super::J2kError;

pub const CTX_ZC_BASE: usize = 0;
pub const CTX_SC_BASE: usize = 9;
pub const CTX_MR_BASE: usize = 14;
pub const CTX_RUN: usize = 17;
pub const CTX_UNIFORM: usize = 18;
pub const NUM_CONTEXTS: usize = 19;

const FLAG_SIG: u8 = 0x01;
const FLAG_SIGN: u8 = 0x02;
const FLAG_VISIT: u8 = 0x04;
const FLAG_FIRST_REF: u8 = 0x08;

/// Subband orientation determining the Zero Coding (ZC) context table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubbandKind {
    Ll,
    Lh,
    Hl,
    Hh,
}

fn initial_contexts() -> [MqContext; NUM_CONTEXTS] {
    let mut ctx = [MqContext::new(0, 0); NUM_CONTEXTS];
    ctx[0] = MqContext::new(4, 0); // ZC0
    ctx[CTX_RUN] = MqContext::new(3, 0); // RUN
    ctx[CTX_UNIFORM] = MqContext::new(46, 0); // UNIFORM (non-adaptive)
    ctx
}

#[inline]
fn get_sig(flags: &[u8], w: usize, h: usize, x: isize, y: isize) -> u8 {
    if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
        0
    } else {
        flags[(y as usize) * w + (x as usize)] & FLAG_SIG
    }
}

#[inline]
fn get_sign_contrib(flags: &[u8], w: usize, h: usize, x: isize, y: isize) -> i8 {
    if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
        return 0;
    }
    let f = flags[(y as usize) * w + (x as usize)];
    if (f & FLAG_SIG) == 0 {
        0
    } else if (f & FLAG_SIGN) != 0 {
        -1
    } else {
        1
    }
}

#[inline]
fn has_sig_neighbor(flags: &[u8], w: usize, h: usize, x: usize, y: usize) -> bool {
    let xi = x as isize;
    let yi = y as isize;
    (get_sig(flags, w, h, xi - 1, yi)
        | get_sig(flags, w, h, xi + 1, yi)
        | get_sig(flags, w, h, xi, yi - 1)
        | get_sig(flags, w, h, xi, yi + 1)
        | get_sig(flags, w, h, xi - 1, yi - 1)
        | get_sig(flags, w, h, xi + 1, yi - 1)
        | get_sig(flags, w, h, xi - 1, yi + 1)
        | get_sig(flags, w, h, xi + 1, yi + 1))
        != 0
}

fn zc_context(flags: &[u8], w: usize, h: usize, x: usize, y: usize, band: SubbandKind) -> usize {
    let xi = x as isize;
    let yi = y as isize;
    let horiz = get_sig(flags, w, h, xi - 1, yi) + get_sig(flags, w, h, xi + 1, yi);
    let vert = get_sig(flags, w, h, xi, yi - 1) + get_sig(flags, w, h, xi, yi + 1);
    let diag = get_sig(flags, w, h, xi - 1, yi - 1)
        + get_sig(flags, w, h, xi + 1, yi - 1)
        + get_sig(flags, w, h, xi - 1, yi + 1)
        + get_sig(flags, w, h, xi + 1, yi + 1);

    let (ho, ve) = match band {
        SubbandKind::Hl => (vert, horiz),
        _ => (horiz, vert),
    };
    let idx = match band {
        SubbandKind::Hh => {
            let hv = ho + ve;
            if diag == 0 {
                if hv == 0 { 0 } else if hv == 1 { 1 } else { 2 }
            } else if diag == 1 {
                if hv == 0 { 3 } else if hv == 1 { 4 } else { 5 }
            } else if diag == 2 {
                if hv == 0 { 6 } else { 7 }
            } else {
                8
            }
        }
        SubbandKind::Ll | SubbandKind::Lh | SubbandKind::Hl => {
            if ho == 2 {
                8
            } else if ho == 1 {
                if ve >= 1 { 7 } else if diag >= 1 { 6 } else { 5 }
            } else if ve == 2 {
                4
            } else if ve == 1 {
                3
            } else if diag >= 2 {
                2
            } else if diag == 1 {
                1
            } else {
                0
            }
        }
    };
    CTX_ZC_BASE + idx
}

/// Returns `(context_index, sign_prediction_bit)` per ISO/IEC 15444-1 Table D.2/D.3.
fn sc_context(flags: &[u8], w: usize, h: usize, x: usize, y: usize) -> (usize, u8) {
    let xi = x as isize;
    let yi = y as isize;
    let h_c = (get_sign_contrib(flags, w, h, xi - 1, yi)
        + get_sign_contrib(flags, w, h, xi + 1, yi))
    .clamp(-1, 1);
    let v_c = (get_sign_contrib(flags, w, h, xi, yi - 1)
        + get_sign_contrib(flags, w, h, xi, yi + 1))
    .clamp(-1, 1);
    match (h_c, v_c) {
        (1, 1) => (CTX_SC_BASE + 4, 0),
        (1, 0) => (CTX_SC_BASE + 3, 0),
        (1, -1) => (CTX_SC_BASE + 2, 0),
        (0, 1) => (CTX_SC_BASE + 1, 0),
        (0, 0) => (CTX_SC_BASE, 0),
        (0, -1) => (CTX_SC_BASE + 1, 1),
        (-1, 1) => (CTX_SC_BASE + 2, 1),
        (-1, 0) => (CTX_SC_BASE + 3, 1),
        (-1, -1) => (CTX_SC_BASE + 4, 1),
        _ => (CTX_SC_BASE, 0),
    }
}

fn mr_context(flags: &[u8], w: usize, h: usize, x: usize, y: usize) -> usize {
    let f = flags[y * w + x];
    if (f & FLAG_FIRST_REF) != 0 {
        CTX_MR_BASE + 2
    } else if has_sig_neighbor(flags, w, h, x, y) {
        CTX_MR_BASE + 1
    } else {
        CTX_MR_BASE
    }
}

/// Encoded Tier-1 code-block output ready for Tier-2 packetization.
#[derive(Debug, Clone)]
pub struct EncodedCodeBlock {
    pub bytes: Vec<u8>,
    pub num_passes: u8,
    pub zero_bitplanes: u8,
}

/// Encode a single code-block of signed integer wavelet coefficients using EBCOT Tier-1.
pub fn encode_codeblock(
    coeffs: &[i32],
    width: usize,
    height: usize,
    band: SubbandKind,
    max_bitplanes: u8,
) -> EncodedCodeBlock {
    let count = width * height;
    let mut max_mag = 0u32;
    let mut mags = vec![0u32; count];
    let mut signs = vec![0u8; count];
    for i in 0..count {
        let v = coeffs[i];
        let m = v.unsigned_abs();
        mags[i] = m;
        signs[i] = u8::from(v < 0);
        if m > max_mag {
            max_mag = m;
        }
    }
    if max_mag == 0 || max_bitplanes == 0 {
        return EncodedCodeBlock {
            bytes: Vec::new(),
            num_passes: 0,
            zero_bitplanes: max_bitplanes,
        };
    }

    let sig_bits = 32 - max_mag.leading_zeros();
    let active_planes = sig_bits.min(u32::from(max_bitplanes)) as i32;
    let zero_bitplanes = max_bitplanes.saturating_sub(active_planes as u8);

    let mut enc = MqEncoder::new();
    let mut ctx = initial_contexts();
    let mut flags = vec![0u8; count];
    let mut num_passes = 0u8;

    for bp in (0..active_planes).rev() {
        let mask = 1u32 << bp;
        let is_first_bp = bp == active_planes - 1;

        // Pass 1: Significance Propagation (skipped on first active bitplane).
        if !is_first_bp {
            for sy in (0..height).step_by(4) {
                let sh = (height - sy).min(4);
                for x in 0..width {
                    for r in 0..sh {
                        let y = sy + r;
                        let idx = y * width + x;
                        let f = flags[idx];
                        if (f & FLAG_SIG) == 0 && has_sig_neighbor(&flags, width, height, x, y) {
                            let bit = u8::from((mags[idx] & mask) != 0);
                            let zc = zc_context(&flags, width, height, x, y, band);
                            enc.encode(&mut ctx[zc], bit);
                            if bit != 0 {
                                let (sc, pred) = sc_context(&flags, width, height, x, y);
                                enc.encode(&mut ctx[sc], signs[idx] ^ pred);
                                flags[idx] |= FLAG_SIG | if signs[idx] != 0 { FLAG_SIGN } else { 0 };
                            }
                            flags[idx] |= FLAG_VISIT;
                        }
                    }
                }
            }
            num_passes += 1;

            // Pass 2: Magnitude Refinement.
            for sy in (0..height).step_by(4) {
                let sh = (height - sy).min(4);
                for x in 0..width {
                    for r in 0..sh {
                        let y = sy + r;
                        let idx = y * width + x;
                        let f = flags[idx];
                        if (f & FLAG_SIG) != 0 && (f & FLAG_VISIT) == 0 {
                            let bit = u8::from((mags[idx] & mask) != 0);
                            let mr = mr_context(&flags, width, height, x, y);
                            enc.encode(&mut ctx[mr], bit);
                            flags[idx] |= FLAG_FIRST_REF;
                        }
                    }
                }
            }
            num_passes += 1;
        }

        // Pass 3: Cleanup Pass (with 4-row stripe run-length coding).
        for sy in (0..height).step_by(4) {
            let sh = (height - sy).min(4);
            for x in 0..width {
                let mut r = 0usize;
                let all_eligible = sh == 4
                    && (0..4).all(|k| {
                        let y = sy + k;
                        let f = flags[y * width + x];
                        (f & (FLAG_SIG | FLAG_VISIT)) == 0
                            && !has_sig_neighbor(&flags, width, height, x, y)
                    });
                if all_eligible {
                    let first_sig = (0..4).position(|k| (mags[(sy + k) * width + x] & mask) != 0);
                    match first_sig {
                        None => {
                            enc.encode(&mut ctx[CTX_RUN], 0);
                            continue;
                        }
                        Some(pos) => {
                            enc.encode(&mut ctx[CTX_RUN], 1);
                            enc.encode(&mut ctx[CTX_UNIFORM], ((pos >> 1) & 1) as u8);
                            enc.encode(&mut ctx[CTX_UNIFORM], (pos & 1) as u8);
                            let y = sy + pos;
                            let idx = y * width + x;
                            let (sc, pred) = sc_context(&flags, width, height, x, y);
                            enc.encode(&mut ctx[sc], signs[idx] ^ pred);
                            flags[idx] |= FLAG_SIG | if signs[idx] != 0 { FLAG_SIGN } else { 0 };
                            r = pos + 1;
                        }
                    }
                }
                while r < sh {
                    let y = sy + r;
                    let idx = y * width + x;
                    let f = flags[idx];
                    if (f & (FLAG_SIG | FLAG_VISIT)) == 0 {
                        let bit = u8::from((mags[idx] & mask) != 0);
                        let zc = zc_context(&flags, width, height, x, y, band);
                        enc.encode(&mut ctx[zc], bit);
                        if bit != 0 {
                            let (sc, pred) = sc_context(&flags, width, height, x, y);
                            enc.encode(&mut ctx[sc], signs[idx] ^ pred);
                            flags[idx] |= FLAG_SIG | if signs[idx] != 0 { FLAG_SIGN } else { 0 };
                        }
                    }
                    flags[idx] &= !FLAG_VISIT;
                    r += 1;
                }
                // Clear visit flags for rows skipped before run start.
                for k in 0..sh {
                    flags[(sy + k) * width + x] &= !FLAG_VISIT;
                }
            }
        }
        num_passes += 1;
    }

    EncodedCodeBlock {
        bytes: enc.flush(),
        num_passes,
        zero_bitplanes,
    }
}

/// Decode a single EBCOT Tier-1 code-block back into signed integer wavelet coefficients.
pub fn decode_codeblock(
    bytes: &[u8],
    width: usize,
    height: usize,
    band: SubbandKind,
    max_bitplanes: u8,
    zero_bitplanes: u8,
    num_passes: u8,
) -> Result<Vec<i32>, J2kError> {
    let count = width
        .checked_mul(height)
        .ok_or_else(|| J2kError::CorruptCodestream("code-block size overflow".into()))?;
    if count > 4096 {
        return Err(J2kError::CorruptCodestream(format!(
            "code-block area {count} exceeds ISO/IEC 15444-1 limit 4096"
        )));
    }
    let mut mags = vec![0u32; count];
    let mut signs = vec![0u8; count];
    if num_passes == 0 || bytes.is_empty() {
        return Ok(vec![0i32; count]);
    }
    let active_planes = max_bitplanes.saturating_sub(zero_bitplanes) as i32;
    if active_planes <= 0 {
        return Ok(vec![0i32; count]);
    }

    let mut dec = MqDecoder::new(bytes);
    let mut ctx = initial_contexts();
    let mut flags = vec![0u8; count];
    let mut pass_done = 0u8;

    for bp in (0..active_planes).rev() {
        let mask = 1u32 << bp;
        let is_first_bp = bp == active_planes - 1;

        if !is_first_bp {
            if pass_done >= num_passes {
                break;
            }
            for sy in (0..height).step_by(4) {
                let sh = (height - sy).min(4);
                for x in 0..width {
                    for r in 0..sh {
                        let y = sy + r;
                        let idx = y * width + x;
                        let f = flags[idx];
                        if (f & FLAG_SIG) == 0 && has_sig_neighbor(&flags, width, height, x, y) {
                            let zc = zc_context(&flags, width, height, x, y, band);
                            let bit = dec.decode(&mut ctx[zc]);
                            if bit != 0 {
                                mags[idx] |= mask;
                                let (sc, pred) = sc_context(&flags, width, height, x, y);
                                let sbit = dec.decode(&mut ctx[sc]) ^ pred;
                                signs[idx] = sbit;
                                flags[idx] |= FLAG_SIG | if sbit != 0 { FLAG_SIGN } else { 0 };
                            }
                            flags[idx] |= FLAG_VISIT;
                        }
                    }
                }
            }
            pass_done += 1;

            if pass_done >= num_passes {
                break;
            }
            for sy in (0..height).step_by(4) {
                let sh = (height - sy).min(4);
                for x in 0..width {
                    for r in 0..sh {
                        let y = sy + r;
                        let idx = y * width + x;
                        let f = flags[idx];
                        if (f & FLAG_SIG) != 0 && (f & FLAG_VISIT) == 0 {
                            let mr = mr_context(&flags, width, height, x, y);
                            let bit = dec.decode(&mut ctx[mr]);
                            if bit != 0 {
                                mags[idx] |= mask;
                            }
                            flags[idx] |= FLAG_FIRST_REF;
                        }
                    }
                }
            }
            pass_done += 1;
        }

        if pass_done >= num_passes {
            break;
        }
        for sy in (0..height).step_by(4) {
            let sh = (height - sy).min(4);
            for x in 0..width {
                let mut r = 0usize;
                let all_eligible = sh == 4
                    && (0..4).all(|k| {
                        let y = sy + k;
                        let f = flags[y * width + x];
                        (f & (FLAG_SIG | FLAG_VISIT)) == 0
                            && !has_sig_neighbor(&flags, width, height, x, y)
                    });
                if all_eligible {
                    let run_bit = dec.decode(&mut ctx[CTX_RUN]);
                    if run_bit == 0 {
                        continue;
                    }
                    let hi = dec.decode(&mut ctx[CTX_UNIFORM]);
                    let lo = dec.decode(&mut ctx[CTX_UNIFORM]);
                    let pos = ((hi << 1) | lo) as usize;
                    let y = sy + pos;
                    let idx = y * width + x;
                    mags[idx] |= mask;
                    let (sc, pred) = sc_context(&flags, width, height, x, y);
                    let sbit = dec.decode(&mut ctx[sc]) ^ pred;
                    signs[idx] = sbit;
                    flags[idx] |= FLAG_SIG | if sbit != 0 { FLAG_SIGN } else { 0 };
                    r = pos + 1;
                }
                while r < sh {
                    let y = sy + r;
                    let idx = y * width + x;
                    let f = flags[idx];
                    if (f & (FLAG_SIG | FLAG_VISIT)) == 0 {
                        let zc = zc_context(&flags, width, height, x, y, band);
                        let bit = dec.decode(&mut ctx[zc]);
                        if bit != 0 {
                            mags[idx] |= mask;
                            let (sc, pred) = sc_context(&flags, width, height, x, y);
                            let sbit = dec.decode(&mut ctx[sc]) ^ pred;
                            signs[idx] = sbit;
                            flags[idx] |= FLAG_SIG | if sbit != 0 { FLAG_SIGN } else { 0 };
                        }
                    }
                    flags[idx] &= !FLAG_VISIT;
                    r += 1;
                }
                for k in 0..sh {
                    flags[(sy + k) * width + x] &= !FLAG_VISIT;
                }
            }
        }
        pass_done += 1;
    }

    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let v = mags[i] as i32;
        out.push(if signs[i] != 0 { -v } else { v });
    }
    Ok(out)
}
