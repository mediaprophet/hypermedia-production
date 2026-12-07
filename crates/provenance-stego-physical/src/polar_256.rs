//! `#![no_std]`, zero-heap `CA-Polar(256, 112)` encoder & `SCL-8` soft-decision decoder.
//!
//! Features:
//! - Standard Bhattacharyya reliability sequence for `N = 256`, `K = 112`
//!   (`96` payload bits + `16` CRC-16-CCITT bits, `144` frozen bits = `0`).
//! - 2D toroidal `16x16` coprime-stride shear bit interleaver scattering contiguous
//!   physical scratches/bursts across Polar dyadic cosets.
//! - Deterministic lazy-copy `SCL-8` decoder omitting stage `s = 7` float storage
//!   for a `< 6.5 KiB` stack footprint (`< 8 KiB` budget) and zero heap allocation.
//! - Pure-Rust IEEE-754 `f16` (`u16`) <-> `f32` conversion helpers and multi-frame
//!   temporal LLR accumulation (`accumulate_llrs`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::anchor_v2::{
    crc16_ccitt, Anchor92, AnchorV2Error, ANCHOR_V2_BITS, ANCHOR_V2_BYTES,
};

/// Polar mother codeword length `N = 2^8`.
pub const POLAR_N: usize = 256;
/// Number of information + CRC bits (`K = 112`).
pub const POLAR_K: usize = ANCHOR_V2_BITS;
/// Number of frozen zero-padded sub-channels (`N - K = 144`).
pub const POLAR_FROZEN_COUNT: usize = POLAR_N - POLAR_K;
/// Successive Cancellation List width (`L = 8`).
pub const POLAR_LIST_SIZE: usize = 8;
/// Row count of the 2D toroidal interleaver matrix.
pub const POLAR_INTERLEAVER_ROWS: usize = 16;
/// Column count of the 2D toroidal interleaver matrix.
pub const POLAR_INTERLEAVER_COLS: usize = 16;
/// Maximum internal clamp magnitude for finite/infinite input LLRs (prevents `inf - inf = NaN`).
pub const MAX_LLR_MAGNITUDE: f32 = 1024.0;

/// Exact Bhattacharyya sub-channel reliability sequence for `N = 256`, ordered from
/// least reliable (`[0] = 0`) to most reliable (`[255] = 255`).
pub const RELIABILITY_SEQ_256: [u8; POLAR_N] = [
    0, 1, 2, 4, 8, 16, 32, 64, 3, 5, 6, 9, 10, 12, 17, 18,
    20, 128, 24, 33, 34, 36, 40, 65, 66, 68, 48, 7, 11, 72, 13, 19,
    14, 21, 129, 22, 130, 25, 35, 80, 26, 37, 132, 38, 28, 41, 42, 136,
    67, 96, 44, 69, 49, 70, 50, 73, 144, 15, 74, 52, 23, 131, 81, 76,
    27, 133, 56, 82, 39, 29, 134, 160, 43, 30, 137, 84, 97, 45, 138, 71,
    51, 98, 46, 145, 88, 140, 192, 75, 53, 146, 100, 77, 54, 57, 83, 148,
    78, 135, 161, 104, 31, 58, 85, 162, 139, 152, 86, 60, 99, 47, 112, 164,
    89, 141, 193, 147, 101, 90, 55, 142, 194, 168, 102, 149, 79, 92, 196, 105,
    59, 176, 150, 163, 106, 200, 153, 87, 61, 113, 165, 108, 154, 208, 62, 114,
    166, 91, 156, 143, 195, 224, 169, 116, 103, 170, 93, 120, 197, 177, 172, 94,
    151, 198, 107, 178, 201, 180, 202, 109, 155, 209, 184, 204, 63, 110, 115, 210,
    167, 157, 225, 212, 117, 158, 226, 216, 118, 171, 228, 121, 232, 122, 173, 95,
    240, 199, 124, 174, 179, 181, 203, 182, 185, 205, 111, 186, 206, 211, 188, 213,
    159, 214, 227, 217, 119, 218, 229, 220, 230, 233, 123, 234, 241, 236, 125, 242,
    175, 126, 244, 248, 183, 187, 207, 189, 190, 215, 219, 221, 222, 231, 235, 237,
    238, 243, 127, 245, 246, 249, 250, 252, 191, 223, 239, 247, 251, 253, 254, 255,
];

const fn build_info_mask() -> [bool; POLAR_N] {
    let mut mask = [false; POLAR_N];
    let mut rank = POLAR_FROZEN_COUNT;
    while rank < POLAR_N {
        mask[RELIABILITY_SEQ_256[rank] as usize] = true;
        rank += 1;
    }
    mask
}

/// Boolean mask (`true` = information/CRC bit, `false` = frozen zero bit).
pub const INFO_MASK_256: [bool; POLAR_N] = build_info_mask();

/// Compute the 2D `16x16` toroidal coprime-stride shear interleaver channel slot
/// for a Polar codeword index `0..256`.
pub const fn interleave_slot(codeword_idx: usize) -> usize {
    let k = codeword_idx & 0xFF;
    let r0 = k >> 4;
    let c0 = k & 0x0F;
    let r1 = (r0 * 5 + ((c0 * (c0 + 1)) >> 1) + 3 * c0) & 0x0F;
    let c1 = (c0 * 11 + ((r1 * (r1 + 1)) >> 1) + 7 * r1) & 0x0F;
    let r2 = (r1 * 7 + ((c1 * 3 + (c1 >> 1)) ^ (c1 >> 2))) & 0x0F;
    let c2 = (c1 * 13 + ((r2 * 5 + (r2 >> 1)) ^ (r2 >> 2))) & 0x0F;
    r2 * POLAR_INTERLEAVER_COLS + c2
}

const fn build_interleave_perm() -> [u8; POLAR_N] {
    let mut perm = [0u8; POLAR_N];
    let mut k = 0;
    while k < POLAR_N {
        perm[k] = interleave_slot(k) as u8;
        k += 1;
    }
    perm
}

const fn build_deinterleave_perm(perm: &[u8; POLAR_N]) -> [u8; POLAR_N] {
    let mut inv = [0u8; POLAR_N];
    let mut k = 0;
    while k < POLAR_N {
        inv[perm[k] as usize] = k as u8;
        k += 1;
    }
    inv
}

/// Precomputed forward permutation `channel_idx = INTERLEAVE_PERM_256[codeword_idx]`.
pub const INTERLEAVE_PERM_256: [u8; POLAR_N] = build_interleave_perm();
/// Precomputed inverse permutation `codeword_idx = DEINTERLEAVE_PERM_256[channel_idx]`.
pub const DEINTERLEAVE_PERM_256: [u8; POLAR_N] = build_deinterleave_perm(&INTERLEAVE_PERM_256);

/// Map a Polar codeword bit index to its 2D interleaved channel index.
#[inline]
pub const fn deinterleave_slot(channel_idx: usize) -> usize {
    DEINTERLEAVE_PERM_256[channel_idx & 0xFF] as usize
}

/// Scatter 256 Polar codeword bits onto the `16x16` toroidal channel matrix.
pub fn interleave_bits(codeword: &[u8; POLAR_N]) -> [u8; POLAR_N] {
    let mut out = [0u8; POLAR_N];
    for (cw_idx, &bit) in codeword.iter().enumerate() {
        out[INTERLEAVE_PERM_256[cw_idx] as usize] = bit & 1;
    }
    out
}

/// Gather and sanitize 256 channel LLRs back into Polar codeword index order.
pub fn deinterleave_llrs(channel_llrs: &[f32; POLAR_N]) -> [f32; POLAR_N] {
    let mut out = [0.0f32; POLAR_N];
    for (cw_idx, dst) in out.iter_mut().enumerate() {
        *dst = sanitize_llr(channel_llrs[INTERLEAVE_PERM_256[cw_idx] as usize]);
    }
    out
}

/// Errors produced by `CA-Polar(256, 112)` decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarError {
    /// None of the 8 surviving SCL paths passed the 16-bit CRC-16-CCITT check.
    CrcMismatch,
    /// Surviving CRC-verified frame failed [`Anchor92`] semantic validation.
    InvalidAnchor(AnchorV2Error),
}

impl From<AnchorV2Error> for PolarError {
    fn from(err: AnchorV2Error) -> Self {
        Self::InvalidAnchor(err)
    }
}

/// Convert an IEEE-754 binary16 (`f16`) bit pattern into `f32` without external crates.
pub const fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits & 0x8000) as u32) << 16;
    let exp = (bits >> 10) & 0x1F;
    let frac = (bits & 0x03FF) as u32;
    let out_bits = if exp == 0 {
        if frac == 0 {
            sign
        } else {
            let mut f = frac;
            let mut e: u32 = 127 - 14;
            while (f & 0x0400) == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((f & 0x03FF) << 13)
        }
    } else if exp == 0x1F {
        if frac == 0 {
            sign | 0x7F80_0000
        } else {
            sign | 0x7FC0_0000 | (frac << 13)
        }
    } else {
        let exp32 = (exp as u32) + (127 - 15);
        sign | (exp32 << 23) | (frac << 13)
    };
    f32::from_bits(out_bits)
}

/// Convert an `f32` into IEEE-754 binary16 (`f16`) using round-to-nearest-ties-to-even.
pub const fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let frac = bits & 0x007F_FFFF;

    if exp == 0xFF {
        if frac == 0 {
            return sign | 0x7C00;
        }
        let nan_payload = ((frac >> 13) as u16) | 0x0200;
        return sign | 0x7C00 | nan_payload;
    }
    if exp == 0 {
        // Zero or f32 subnormal (< 2^-126) underflows cleanly to signed zero in f16.
        return sign;
    }

    let h_exp = (exp - 127) + 15;
    if h_exp >= 31 {
        return sign | 0x7C00;
    }
    if h_exp <= 0 {
        if h_exp < -10 {
            return sign;
        }
        let full_mant = 0x0080_0000u32 | frac;
        let shift = (14 - h_exp) as u32;
        let mant = full_mant >> shift;
        let half_bit = 1u32 << (shift - 1);
        let rem_mask = (1u32 << shift) - 1;
        let rem = full_mant & rem_mask;
        let round_up = rem > half_bit || (rem == half_bit && (mant & 1) == 1);
        let rounded = mant + if round_up { 1 } else { 0 };
        return sign | (rounded as u16);
    }

    let mant = frac >> 13;
    let rem = frac & 0x1FFF;
    let round_up = rem > 0x1000 || (rem == 0x1000 && (mant & 1) == 1);
    let rounded = ((h_exp as u32) << 10) | (mant + if round_up { 1 } else { 0 });
    if rounded >= 0x7C00 {
        sign | 0x7C00
    } else {
        sign | (rounded as u16)
    }
}

#[inline]
const fn abs_f32(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7FFF_FFFF)
}

#[inline]
const fn sanitize_llr(x: f32) -> f32 {
    if x.is_nan() {
        0.0
    } else if x > MAX_LLR_MAGNITUDE {
        MAX_LLR_MAGNITUDE
    } else if x < -MAX_LLR_MAGNITUDE {
        -MAX_LLR_MAGNITUDE
    } else if x == 0.0 {
        0.0
    } else {
        x
    }
}

#[inline]
const fn f_minsum(a: f32, b: f32) -> f32 {
    if a == 0.0 || b == 0.0 {
        return 0.0;
    }
    let aa = abs_f32(a);
    let ab = abs_f32(b);
    let mag = if aa < ab { aa } else { ab };
    let same_sign = a.is_sign_negative() == b.is_sign_negative();
    if same_sign {
        mag
    } else {
        -mag
    }
}

#[inline]
const fn g_node(a: f32, b: f32, u: u8) -> f32 {
    let signed_a = if (u & 1) == 0 { a } else { -a };
    signed_a + b
}

/// Sum multi-frame temporal `f32` LLRs in-place (clamping NaN to `0.0` erasure
/// and bounding accumulated magnitude to `[-MAX_LLR_MAGNITUDE, MAX_LLR_MAGNITUDE]`).
pub fn accumulate_llrs(acc: &mut [f32; POLAR_N], frame: &[f32; POLAR_N]) {
    for (slot, &sample) in acc.iter_mut().zip(frame.iter()) {
        *slot = sanitize_llr(sanitize_llr(*slot) + sanitize_llr(sample));
    }
}

/// Sum a temporal frame of IEEE-754 `f16` (`u16`) LLRs into an `f32` accumulator.
pub fn accumulate_llrs_f16(acc: &mut [f32; POLAR_N], frame_f16: &[u16; POLAR_N]) {
    for (slot, &bits) in acc.iter_mut().zip(frame_f16.iter()) {
        *slot = sanitize_llr(sanitize_llr(*slot) + sanitize_llr(f16_to_f32(bits)));
    }
}

/// Encode 112 information/CRC bits directly into 256 uninterleaved Polar codeword bits
/// via `x = u * F^{\otimes 8}` without dynamic allocation.
pub fn encode_polar_256_uninterleaved(info_bits: &[u8; POLAR_K]) -> [u8; POLAR_N] {
    let mut x = [0u8; POLAR_N];
    let mut info_idx = 0usize;
    for (i, slot) in x.iter_mut().enumerate() {
        if INFO_MASK_256[i] {
            *slot = info_bits[info_idx] & 1;
            info_idx += 1;
        }
    }
    let mut step = 1usize;
    while step < POLAR_N {
        let block = step << 1;
        let mut base = 0usize;
        while base < POLAR_N {
            for j in 0..step {
                x[base + j] ^= x[base + j + step];
            }
            base += block;
        }
        step = block;
    }
    x
}

/// Encode a 14-byte (`112`-bit) block through `CA-Polar(256, 112)` and the `16x16`
/// 2D toroidal bit interleaver.
pub fn encode_polar_256(info_bytes: &[u8; ANCHOR_V2_BYTES]) -> [u8; POLAR_N] {
    let mut bits = [0u8; POLAR_K];
    for (byte_idx, &b) in info_bytes.iter().enumerate() {
        for bit_idx in 0..8 {
            bits[byte_idx * 8 + bit_idx] = (b >> (7 - bit_idx)) & 1;
        }
    }
    let cw = encode_polar_256_uninterleaved(&bits);
    interleave_bits(&cw)
}

/// Encode a validated [`Anchor92`] directly into 256 2D-interleaved channel bits.
pub fn encode_anchor92(anchor: &Anchor92) -> [u8; POLAR_N] {
    encode_polar_256(&anchor.to_bytes())
}

/// Fixed-size stack workspace for zero-heap `CA-Polar(256, 112) SCL-8` decoding.
///
/// Omits stage `s = 7` (`8 x 128` floats = `4 KiB`) by evaluating `s = 7` on the fly
/// from read-only `channel_llrs` and packed `bits_s7: [u128; 8]`.
#[repr(C)]
pub struct Scl8Workspace {
    bits_lo: [u128; POLAR_LIST_SIZE],
    bits_s7: [u128; POLAR_LIST_SIZE],
    s6: [[f32; 64]; POLAR_LIST_SIZE],
    s5: [[f32; 32]; POLAR_LIST_SIZE],
    s4: [[f32; 16]; POLAR_LIST_SIZE],
    s3: [[f32; 8]; POLAR_LIST_SIZE],
    s2: [[f32; 4]; POLAR_LIST_SIZE],
    s1: [[f32; 2]; POLAR_LIST_SIZE],
    s0: [f32; POLAR_LIST_SIZE],
    pms: [f32; POLAR_LIST_SIZE],
    active: usize,
    refcnt: [[u8; POLAR_LIST_SIZE]; 7],
    llr_ptr: [[u8; 7]; POLAR_LIST_SIZE],
    u_info: [[u8; ANCHOR_V2_BYTES]; POLAR_LIST_SIZE],
}

/// Exact stack byte size of [`Scl8Workspace`] (`< 5 KiB`).
pub const SCL8_WORKSPACE_BYTES: usize = core::mem::size_of::<Scl8Workspace>();

#[repr(C)]
struct ForkSnapshot {
    bits_lo: [u128; POLAR_LIST_SIZE],
    bits_s7: [u128; POLAR_LIST_SIZE],
    llr_ptr: [[u8; 7]; POLAR_LIST_SIZE],
    u_info: [[u8; ANCHOR_V2_BYTES]; POLAR_LIST_SIZE],
    cands: [(f32, u8, u8); POLAR_LIST_SIZE * 2],
}

/// Total static stack buffer footprint across workspace, fork snapshot, and
/// deinterleaved LLR buffer (`< 8 KiB`).
pub const SCL8_TOTAL_STACK_BUDGET_BYTES: usize =
    core::mem::size_of::<Scl8Workspace>()
        + core::mem::size_of::<ForkSnapshot>()
        + POLAR_N * core::mem::size_of::<f32>();

impl Scl8Workspace {
    #[inline]
    fn new() -> Self {
        let mut refcnt = [[0u8; POLAR_LIST_SIZE]; 7];
        for row in &mut refcnt {
            row[0] = 1;
        }
        Self {
            bits_lo: [0u128; POLAR_LIST_SIZE],
            bits_s7: [0u128; POLAR_LIST_SIZE],
            s6: [[0.0; 64]; POLAR_LIST_SIZE],
            s5: [[0.0; 32]; POLAR_LIST_SIZE],
            s4: [[0.0; 16]; POLAR_LIST_SIZE],
            s3: [[0.0; 8]; POLAR_LIST_SIZE],
            s2: [[0.0; 4]; POLAR_LIST_SIZE],
            s1: [[0.0; 2]; POLAR_LIST_SIZE],
            s0: [0.0; POLAR_LIST_SIZE],
            pms: [0.0; POLAR_LIST_SIZE],
            active: 1,
            refcnt,
            llr_ptr: [[0u8; 7]; POLAR_LIST_SIZE],
            u_info: [[0u8; ANCHOR_V2_BYTES]; POLAR_LIST_SIZE],
        }
    }

    #[inline]
    fn get_write_slot(&mut self, path: usize, stage: usize) -> usize {
        let cur = self.llr_ptr[path][stage] as usize;
        if self.refcnt[stage][cur] == 1 {
            return cur;
        }
        self.refcnt[stage][cur] -= 1;
        for slot in 0..POLAR_LIST_SIZE {
            if self.refcnt[stage][slot] == 0 {
                self.refcnt[stage][slot] = 1;
                self.llr_ptr[path][stage] = slot as u8;
                return slot;
            }
        }
        unreachable!("active list size <= 8 guarantees a free slot")
    }

    fn update_llrs(&mut self, ch: &[f32; POLAR_N], path: usize, phi: usize) {
        let s_top = if phi == 0 {
            6usize
        } else {
            let tz = phi.trailing_zeros() as usize;
            if tz >= 7 { 6 } else { tz }
        };

        for stage in (0..=s_top).rev() {
            let dst_slot = self.get_write_slot(path, stage);
            let use_g = ((phi >> stage) & 1) == 1;
            match stage {
                6 => {
                    let use_g7 = ((phi >> 7) & 1) == 1;
                    let bs7 = self.bits_s7[path];
                    let bl6 = self.bits_lo[path] >> 63;
                    let dst = &mut self.s6[dst_slot];
                    for i in 0..64 {
                        let (a, b) = if !use_g7 {
                            (
                                f_minsum(ch[i], ch[i + 128]),
                                f_minsum(ch[i + 64], ch[i + 192]),
                            )
                        } else {
                            let ua = ((bs7 >> i) & 1) as u8;
                            let ub = ((bs7 >> (i + 64)) & 1) as u8;
                            (
                                g_node(ch[i], ch[i + 128], ua),
                                g_node(ch[i + 64], ch[i + 192], ub),
                            )
                        };
                        dst[i] = if !use_g {
                            f_minsum(a, b)
                        } else {
                            let u6 = ((bl6 >> i) & 1) as u8;
                            g_node(a, b, u6)
                        };
                    }
                }
                5 => {
                    let parent = &self.s6[self.llr_ptr[path][6] as usize];
                    let dst = &mut self.s5[dst_slot];
                    let bl = self.bits_lo[path] >> 31;
                    update_stage_slice(parent, dst, 32, use_g, bl);
                }
                4 => {
                    let parent = &self.s5[self.llr_ptr[path][5] as usize];
                    let dst = &mut self.s4[dst_slot];
                    let bl = self.bits_lo[path] >> 15;
                    update_stage_slice(parent, dst, 16, use_g, bl);
                }
                3 => {
                    let parent = &self.s4[self.llr_ptr[path][4] as usize];
                    let dst = &mut self.s3[dst_slot];
                    let bl = self.bits_lo[path] >> 7;
                    update_stage_slice(parent, dst, 8, use_g, bl);
                }
                2 => {
                    let parent = &self.s3[self.llr_ptr[path][3] as usize];
                    let dst = &mut self.s2[dst_slot];
                    let bl = self.bits_lo[path] >> 3;
                    update_stage_slice(parent, dst, 4, use_g, bl);
                }
                1 => {
                    let parent = &self.s2[self.llr_ptr[path][2] as usize];
                    let dst = &mut self.s1[dst_slot];
                    let bl = self.bits_lo[path] >> 1;
                    update_stage_slice(parent, dst, 2, use_g, bl);
                }
                0 => {
                    let parent = &self.s1[self.llr_ptr[path][1] as usize];
                    let bl = self.bits_lo[path];
                    self.s0[dst_slot] = if !use_g {
                        f_minsum(parent[0], parent[1])
                    } else {
                        g_node(parent[0], parent[1], (bl & 1) as u8)
                    };
                }
                _ => unreachable!(),
            }
        }
    }

    #[inline]
    fn update_bits(&mut self, path: usize, phi: usize, leaf_bit: u8) {
        let bit_u128 = u128::from(leaf_bit & 1);
        if (phi & 1) == 0 {
            self.bits_lo[path] = (self.bits_lo[path] & !1u128) | bit_u128;
            return;
        }
        let mut cur_right = bit_u128;
        let mut stage = 0usize;
        while stage < 7 && ((phi >> stage) & 1) == 1 {
            let sz = 1usize << stage;
            let off = sz - 1;
            let width_mask = (1u128 << sz) - 1;
            let left = (self.bits_lo[path] >> off) & width_mask;
            cur_right = (left ^ cur_right) | (cur_right << sz);
            stage += 1;
        }
        if stage == 7 {
            self.bits_s7[path] = cur_right;
        } else {
            let sz = 1usize << stage;
            let off = sz - 1;
            let width_mask = (1u128 << sz) - 1;
            self.bits_lo[path] =
                (self.bits_lo[path] & !(width_mask << off)) | (cur_right << off);
        }
    }

    #[inline]
    fn leaf_llr(&self, path: usize) -> f32 {
        self.s0[self.llr_ptr[path][0] as usize]
    }
}

#[inline]
fn update_stage_slice(parent: &[f32], dst: &mut [f32], sz: usize, use_g: bool, bl: u128) {
    if !use_g {
        for i in 0..sz {
            dst[i] = f_minsum(parent[i], parent[i + sz]);
        }
    } else {
        for i in 0..sz {
            let u = ((bl >> i) & 1) as u8;
            dst[i] = g_node(parent[i], parent[i + sz], u);
        }
    }
}

fn run_scl8<T, F>(channel_llrs: &[f32; POLAR_N], validate: F) -> Result<T, PolarError>
where
    F: Fn([u8; ANCHOR_V2_BYTES]) -> Result<T, PolarError>,
{
    let ch = deinterleave_llrs(channel_llrs);
    let mut ws = Scl8Workspace::new();
    let mut snap = ForkSnapshot {
        bits_lo: [0u128; POLAR_LIST_SIZE],
        bits_s7: [0u128; POLAR_LIST_SIZE],
        llr_ptr: [[0u8; 7]; POLAR_LIST_SIZE],
        u_info: [[0u8; ANCHOR_V2_BYTES]; POLAR_LIST_SIZE],
        cands: [(0.0, 0, 0); POLAR_LIST_SIZE * 2],
    };

    let mut info_idx = 0usize;
    for (phi, &is_info) in INFO_MASK_256.iter().enumerate() {
        for p in 0..ws.active {
            ws.update_llrs(&ch, p, phi);
        }
        if !is_info {
            for p in 0..ws.active {
                let lam = ws.leaf_llr(p);
                if lam < 0.0 {
                    ws.pms[p] += -lam;
                }
                ws.update_bits(p, phi, 0);
            }
        } else {
            let cand_len = ws.active * 2;
            for p in 0..ws.active {
                let lam = ws.leaf_llr(p);
                let pen0 = if lam < 0.0 { -lam } else { 0.0 };
                let pen1 = if lam > 0.0 { lam } else { 0.0 };
                snap.cands[p * 2] = (ws.pms[p] + pen0, p as u8, 0);
                snap.cands[p * 2 + 1] = (ws.pms[p] + pen1, p as u8, 1);
            }
            // Insertion sort on <= 16 entries using total_cmp for deterministic tie handling.
            for i in 1..cand_len {
                let key = snap.cands[i];
                let mut j = i;
                while j > 0 && snap.cands[j - 1].0.total_cmp(&key.0).is_gt() {
                    snap.cands[j] = snap.cands[j - 1];
                    j -= 1;
                }
                snap.cands[j] = key;
            }
            let next_active = cand_len.min(POLAR_LIST_SIZE);

            for p in 0..ws.active {
                snap.bits_lo[p] = ws.bits_lo[p];
                snap.bits_s7[p] = ws.bits_s7[p];
                snap.llr_ptr[p] = ws.llr_ptr[p];
                snap.u_info[p] = ws.u_info[p];
                for s in 0..7 {
                    ws.refcnt[s][snap.llr_ptr[p][s] as usize] -= 1;
                }
            }

            let byte_i = info_idx >> 3;
            let bit_mask = 1u8 << (7 - (info_idx & 7));
            for (idx, &(pm, src_p, bitval)) in snap.cands[..next_active].iter().enumerate() {
                let src = src_p as usize;
                ws.pms[idx] = pm;
                ws.llr_ptr[idx] = snap.llr_ptr[src];
                for s in 0..7 {
                    ws.refcnt[s][ws.llr_ptr[idx][s] as usize] += 1;
                }
                ws.bits_lo[idx] = snap.bits_lo[src];
                ws.bits_s7[idx] = snap.bits_s7[src];
                ws.u_info[idx] = snap.u_info[src];
                if bitval != 0 {
                    ws.u_info[idx][byte_i] |= bit_mask;
                } else {
                    ws.u_info[idx][byte_i] &= !bit_mask;
                }
                ws.update_bits(idx, phi, bitval);
            }
            ws.active = next_active;
            info_idx += 1;
        }
    }

    let mut first_err: Option<PolarError> = None;
    for p in 0..ws.active {
        let candidate = ws.u_info[p];
        let expected_crc = crc16_ccitt(&candidate[..12]);
        let actual_crc = u16::from_be_bytes([candidate[12], candidate[13]]);
        if expected_crc == actual_crc {
            match validate(candidate) {
                Ok(val) => return Ok(val),
                Err(e) => {
                    if first_err.is_none() {
                        first_err = Some(e);
                    }
                }
            }
        }
    }
    Err(first_err.unwrap_or(PolarError::CrcMismatch))
}

/// Decode 256 2D-interleaved soft `f32` LLRs using `CA-Polar(256, 112) SCL-8`,
/// returning the highest-metric surviving 14-byte block whose CRC-16-CCITT passes.
pub fn decode_polar_256_scl8(
    channel_llrs: &[f32; POLAR_N],
) -> Result<[u8; ANCHOR_V2_BYTES], PolarError> {
    run_scl8(channel_llrs, Ok)
}

/// Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs using `CA-Polar(256, 112) SCL-8`.
pub fn decode_polar_256_scl8_f16(
    channel_llrs_f16: &[u16; POLAR_N],
) -> Result<[u8; ANCHOR_V2_BYTES], PolarError> {
    let mut llrs = [0.0f32; POLAR_N];
    for (dst, &bits) in llrs.iter_mut().zip(channel_llrs_f16.iter()) {
        *dst = f16_to_f32(bits);
    }
    decode_polar_256_scl8(&llrs)
}

/// Decode 256 2D-interleaved soft `f32` LLRs directly into a validated [`Anchor92`].
pub fn decode_anchor92_scl8(channel_llrs: &[f32; POLAR_N]) -> Result<Anchor92, PolarError> {
    run_scl8(channel_llrs, |bytes| {
        Anchor92::from_bytes(bytes).map_err(PolarError::InvalidAnchor)
    })
}

/// Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs into a validated [`Anchor92`].
pub fn decode_anchor92_scl8_f16(
    channel_llrs_f16: &[u16; POLAR_N],
) -> Result<Anchor92, PolarError> {
    let mut llrs = [0.0f32; POLAR_N];
    for (dst, &bits) in llrs.iter_mut().zip(channel_llrs_f16.iter()) {
        *dst = f16_to_f32(bits);
    }
    decode_anchor92_scl8(&llrs)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::anchor_v2::AnchorMode;

    struct XorShift64(u64);
    impl XorShift64 {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn next_uniform(&mut self) -> f32 {
            ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
        }
        fn next_normal(&mut self) -> f32 {
            let u1 = self.next_uniform().max(1e-7);
            let u2 = self.next_uniform();
            (-2.0 * u1.ln()).sqrt() * (2.0 * core::f32::consts::PI * u2).cos()
        }
    }

    fn sample_anchor(seed: u8, mode: AnchorMode) -> Anchor92 {
        Anchor92::new(
            mode,
            ((seed as u16) * 137 + 0x2A3) & 0x0FFF,
            [
                seed,
                seed.wrapping_add(1),
                seed.wrapping_mul(3),
                0xA5 ^ seed,
                0x5A ^ seed,
                seed.rotate_left(2),
                0x99 ^ seed,
                seed.wrapping_add(0x37),
                0xC3 ^ seed,
                seed.wrapping_add(0x7F),
            ],
        )
        .unwrap()
    }

    fn to_bpsk_llrs(bits: &[u8; POLAR_N], mag: f32) -> [f32; POLAR_N] {
        let mut llrs = [0.0f32; POLAR_N];
        for (dst, &b) in llrs.iter_mut().zip(bits.iter()) {
            *dst = if b == 0 { mag } else { -mag };
        }
        llrs
    }

    #[test]
    fn reliability_sequence_and_interleaver_are_valid_bijections() {
        let mut seen_seq = [false; POLAR_N];
        for &idx in &RELIABILITY_SEQ_256 {
            seen_seq[idx as usize] = true;
        }
        assert!(seen_seq.iter().all(|&v| v));
        assert_eq!(INFO_MASK_256.iter().filter(|&&b| b).count(), POLAR_K);

        let mut seen_perm = [false; POLAR_N];
        for (k, &slot) in INTERLEAVE_PERM_256.iter().enumerate() {
            let p = slot as usize;
            seen_perm[p] = true;
            assert_eq!(DEINTERLEAVE_PERM_256[p] as usize, k);
        }
        assert!(seen_perm.iter().all(|&v| v));
    }

    #[test]
    fn scl8_stack_budget_is_under_8_kib_and_zero_heap() {
        // The crate is `#![no_std]` with zero `extern crate alloc` and zero external
        // dependencies, statically proving zero dynamic heap allocations in
        // `encode_polar_256` and `decode_polar_256_scl8`.
        const {
            assert!(SCL8_WORKSPACE_BYTES < 5120);
            assert!(SCL8_TOTAL_STACK_BUDGET_BYTES < 8192);
        }
        std::println!(
            "SCL8_WORKSPACE_BYTES={SCL8_WORKSPACE_BYTES}, SCL8_TOTAL_STACK_BUDGET_BYTES={SCL8_TOTAL_STACK_BUDGET_BYTES}"
        );
    }

    #[test]
    fn f16_exhaustive_non_nan_round_trip() {
        for raw in 0u16..=u16::MAX {
            let f = f16_to_f32(raw);
            if f.is_nan() {
                assert!(f16_to_f32(f32_to_f16(f)).is_nan());
            } else {
                assert_eq!(f32_to_f16(f), raw, "failed round-trip for f16 0x{raw:04X}");
            }
        }
    }

    #[test]
    fn decodes_clean_f32_f16_and_noisy_awgn_llrs() {
        let mut rng = XorShift64(0x9E37_79B9_7F4A_7C15);
        for (trial, &mode) in [
            AnchorMode::Public,
            AnchorMode::Custody,
            AnchorMode::Whisper,
            AnchorMode::Live,
            AnchorMode::Physical3D,
        ]
        .iter()
        .enumerate()
        {
            let anchor = sample_anchor((trial as u8) + 10, mode);
            let encoded = encode_anchor92(&anchor);
            let clean = to_bpsk_llrs(&encoded, 8.0);
            assert_eq!(decode_anchor92_scl8(&clean), Ok(anchor));

            let mut f16_llrs = [0u16; POLAR_N];
            for (dst, &x) in f16_llrs.iter_mut().zip(clean.iter()) {
                *dst = f32_to_f16(x);
            }
            assert_eq!(decode_anchor92_scl8_f16(&f16_llrs), Ok(anchor));

            // AWGN at Eb/N0 ~ 3.5 dB (rate 112/256 = 0.4375 -> Es/N0 ~ -0.09 dB, sigma ~ 0.71)
            let sigma = 0.70f32;
            let mut noisy = [0.0f32; POLAR_N];
            for (i, dst) in noisy.iter_mut().enumerate() {
                let tx = if encoded[i] == 0 { 1.0 } else { -1.0 };
                let y = tx + sigma * rng.next_normal();
                *dst = 2.0 * y / (sigma * sigma);
            }
            assert_eq!(decode_anchor92_scl8(&noisy), Ok(anchor));
        }
    }

    #[test]
    fn recovers_from_120_of_256_zeroed_scratches_contiguous_and_random() {
        let anchor = sample_anchor(0x42, AnchorMode::Physical3D);
        let encoded = encode_anchor92(&anchor);
        let base_llrs = to_bpsk_llrs(&encoded, 10.0);

        // 1. Contiguous 1D burst across every 8-slot stride (32 shifts).
        for start in (0..POLAR_N).step_by(8) {
            let mut scratched = base_llrs;
            for offset in 0..120 {
                scratched[(start + offset) % POLAR_N] = 0.0;
            }
            assert_eq!(
                decode_anchor92_scl8(&scratched),
                Ok(anchor),
                "failed contiguous 120/256 erasure at start={start}"
            );
        }

        // 2. Vertical column swath (7.5 columns = 120 slots on 16x16 grid).
        for col_start in 0..16 {
            let mut scratched = base_llrs;
            let mut erased = 0usize;
            for dc in 0..8 {
                let c = (col_start + dc) & 15;
                for r in 0..16 {
                    if erased < 120 {
                        scratched[r * 16 + c] = 0.0;
                        erased += 1;
                    }
                }
            }
            assert_eq!(decode_anchor92_scl8(&scratched), Ok(anchor));
        }

        // 3. Random 120/256 erasures in f16 format.
        let mut rng = XorShift64(0xCAFE_BABE_1234_5678);
        for _ in 0..20 {
            let mut idx = [0usize; POLAR_N];
            for (i, v) in idx.iter_mut().enumerate() {
                *v = i;
            }
            for i in (1..POLAR_N).rev() {
                let j = (rng.next_u64() as usize) % (i + 1);
                idx.swap(i, j);
            }
            let mut f16_llrs = [0u16; POLAR_N];
            for (i, &v) in base_llrs.iter().enumerate() {
                f16_llrs[i] = f32_to_f16(v);
            }
            for &pos in &idx[..120] {
                f16_llrs[pos] = f32_to_f16(0.0);
            }
            assert_eq!(decode_anchor92_scl8_f16(&f16_llrs), Ok(anchor));
        }
    }

    #[test]
    fn multi_frame_accumulate_llrs_recovers_heavy_noise() {
        let anchor = sample_anchor(0x7E, AnchorMode::Live);
        let encoded = encode_anchor92(&anchor);
        let mut rng = XorShift64(0xDEAD_BEEF_F00D_1337);

        // High per-frame noise (sigma = 1.65) where single frame fails, 5-frame accumulation recovers cleanly.
        let sigma = 1.65f32;
        let mut acc = [0.0f32; POLAR_N];
        let mut single_failures = 0usize;
        for frame_idx in 0..5 {
            let mut frame = [0.0f32; POLAR_N];
            for (i, dst) in frame.iter_mut().enumerate() {
                // Also clamp 30 random specular-glare slots per frame to 0.0.
                if (i + frame_idx * 31) % 9 == 0 {
                    *dst = 0.0;
                } else {
                    let tx = if encoded[i] == 0 { 1.0 } else { -1.0 };
                    let y = tx + sigma * rng.next_normal();
                    *dst = 2.0 * y / (sigma * sigma);
                }
            }
            if decode_anchor92_scl8(&frame).is_err() {
                single_failures += 1;
            }
            accumulate_llrs(&mut acc, &frame);
        }
        assert!(single_failures >= 1, "expected noisy single frame to fail before summing");
        assert_eq!(decode_anchor92_scl8(&acc), Ok(anchor));
    }

    #[test]
    fn fails_closed_on_total_erasure_and_corrupted_crc() {
        assert_eq!(
            decode_polar_256_scl8(&[0.0f32; POLAR_N]),
            Err(PolarError::CrcMismatch)
        );
        assert_eq!(
            decode_anchor92_scl8(&[0.0f32; POLAR_N]),
            Err(PolarError::CrcMismatch)
        );

        let anchor = sample_anchor(0x11, AnchorMode::Public);
        let mut bytes = anchor.to_bytes();
        bytes[13] ^= 0xFF;
        let bad_encoded = encode_polar_256(&bytes);
        let bad_llrs = to_bpsk_llrs(&bad_encoded, 12.0);
        assert_eq!(decode_polar_256_scl8(&bad_llrs), Err(PolarError::CrcMismatch));
    }
}
