//! Zero-heap 2D Luby/RaptorQ-style phase-permuted parity micro-block fountain tiler.
//!
//! Each spatial micro-tile (`TILE_SYMBOLS = 64`) carries `32` phase-permuted degree-1
//! direct codeword observations plus `32` Luby degree-2/3 XOR parity checks over the
//! 256-slot Profile B `CA-Polar(256, 112)` codeword. Soft min-sum belief propagation in
//! [`FountainAccumulator::finalize_llrs`] reconstructs the 256-slot soft LLR codeword
//! when any ~45% subset of tiles survives.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::anchor_v2::Anchor92;
use crate::polar_256::{
    decode_anchor92_scl8, f16_to_f32, PolarError, MAX_LLR_MAGNITUDE, POLAR_N,
};

/// Number of modulated soft symbols carried by each 2D micro-block tile (`32` degree-1 + `32` degree-2/3).
pub const TILE_SYMBOLS: usize = 64;
/// Number of direct phase-permuted degree-1 slots inside each tile.
pub const TILE_DEG1_SLOTS: usize = 32;
/// Fixed stack capacity of stored degree-2/3 parity constraints in [`FountainAccumulator`].
pub const MAX_PARITY_CONSTRAINTS: usize = 384;
/// Number of damped soft min-sum belief-propagation iterations during [`FountainAccumulator::finalize_llrs`].
pub const FOUNTAIN_BP_ITERATIONS: usize = 6;

/// 2D micro-block tile coordinate on a printed, woven, or display surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileCoord {
    pub row: u16,
    pub col: u16,
}

impl TileCoord {
    /// Construct a 2D tile coordinate from row and column indices.
    pub const fn new(row: u16, col: u16) -> Self {
        Self { row, col }
    }

    /// Construct a tile coordinate from a linear tile index (`0..=u32::MAX`).
    pub const fn from_index(index: u32) -> Self {
        Self {
            row: (index >> 16) as u16,
            col: (index & 0xFFFF) as u16,
        }
    }

    /// Deterministic 32-bit avalanche seed for this tile.
    pub const fn seed(&self) -> u32 {
        let packed = ((self.row as u32) << 16) | (self.col as u32);
        mix32(packed)
    }
}

#[inline]
const fn mix32(mut x: u32) -> u32 {
    x = x.wrapping_add(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    x ^ (x >> 16)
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
const fn clamp_llr(x: f32, bound: f32) -> f32 {
    if x > bound {
        bound
    } else if x < -bound {
        -bound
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
    if a.is_sign_negative() == b.is_sign_negative() {
        mag
    } else {
        -mag
    }
}

/// Deterministic descriptor for one symbol slot inside a tile.
#[derive(Debug, Clone, Copy)]
struct SlotRule {
    a: u8,
    b: u8,
    c: u8,
    degree: u8,
}

#[inline]
const fn slot_rule(seed: u32, slot_idx: usize) -> SlotRule {
    if slot_idx < TILE_DEG1_SLOTS {
        // Odd stride guarantees gcd(stride, 256) == 1 -> 32 strictly distinct indices per tile.
        let stride = ((mix32(seed ^ 0xA5A5_A5A5) & 0x7F) * 2 + 1) & 0xFF;
        let offset = mix32(seed ^ 0x5A5A_5A5A) & 0xFF;
        let idx = (offset + (slot_idx as u32) * stride) & 0xFF;
        SlotRule {
            a: idx as u8,
            b: 0,
            c: 0,
            degree: 1,
        }
    } else {
        let j = (slot_idx - TILE_DEG1_SLOTS) as u32;
        let h = mix32(seed ^ j.wrapping_mul(0x9E37_79B9));
        let a = (h & 0xFF) as u8;
        let mut b = ((h >> 8) & 0xFF) as u8;
        if b == a {
            b = a.wrapping_add(1);
        }
        if (j & 3) == 3 {
            let mut c = ((h >> 16) & 0xFF) as u8;
            while c == a || c == b {
                c = c.wrapping_add(1);
            }
            SlotRule {
                a,
                b,
                c,
                degree: 3,
            }
        } else {
            SlotRule {
                a,
                b,
                c: 0,
                degree: 2,
            }
        }
    }
}

/// Encode one 64-symbol Luby/RaptorQ micro-block tile `{0, 1}` from a 256-bit
/// Polar codeword (typically from [`crate::polar_256::encode_polar_256`]).
pub fn encode_tile(codeword: &[u8; POLAR_N], tile: TileCoord) -> [u8; TILE_SYMBOLS] {
    let seed = tile.seed();
    let mut out = [0u8; TILE_SYMBOLS];
    for (slot_idx, dst) in out.iter_mut().enumerate() {
        let rule = slot_rule(seed, slot_idx);
        *dst = match rule.degree {
            1 => codeword[rule.a as usize] & 1,
            2 => (codeword[rule.a as usize] ^ codeword[rule.b as usize]) & 1,
            _ => (codeword[rule.a as usize]
                ^ codeword[rule.b as usize]
                ^ codeword[rule.c as usize])
                & 1,
        };
    }
    out
}

/// Encode one 64-symbol micro-block tile directly into bipolar LLRs (`0 -> +1.0`, `1 -> -1.0`).
pub fn encode_tile_bipolar(codeword: &[u8; POLAR_N], tile: TileCoord) -> [f32; TILE_SYMBOLS] {
    let bits = encode_tile(codeword, tile);
    let mut out = [0.0f32; TILE_SYMBOLS];
    for (dst, &b) in out.iter_mut().zip(bits.iter()) {
        *dst = if b == 0 { 1.0 } else { -1.0 };
    }
    out
}

#[derive(Clone, Copy)]
struct ParityCheck {
    a: u8,
    b: u8,
    c: u8,
    degree: u8,
    llr: f32,
}

impl ParityCheck {
    const EMPTY: Self = Self {
        a: 0,
        b: 0,
        c: 0,
        degree: 0,
        llr: 0.0,
    };
}

/// Zero-heap stack-allocated soft-decision fountain combiner reconstructing all
/// 256 Polar codeword LLRs from arbitrary surviving micro-tiles.
pub struct FountainAccumulator {
    direct: [f32; POLAR_N],
    parities: [ParityCheck; MAX_PARITY_CONSTRAINTS],
    parity_len: usize,
    ingested_tiles: u32,
}

/// Byte size of [`FountainAccumulator`] (`~4.1 KiB`, zero heap).
pub const FOUNTAIN_ACCUMULATOR_BYTES: usize = core::mem::size_of::<FountainAccumulator>();

impl Default for FountainAccumulator {
    fn default() -> Self {
        Self::new()
    }
}

impl FountainAccumulator {
    /// Construct an empty zero-heap accumulator.
    pub const fn new() -> Self {
        Self {
            direct: [0.0f32; POLAR_N],
            parities: [ParityCheck::EMPTY; MAX_PARITY_CONSTRAINTS],
            parity_len: 0,
            ingested_tiles: 0,
        }
    }

    /// Clear all accumulated tile observations.
    pub fn reset(&mut self) {
        self.direct = [0.0f32; POLAR_N];
        self.parity_len = 0;
        self.ingested_tiles = 0;
    }

    /// Number of tiles ingested since initialization or [`Self::reset`].
    pub const fn ingested_tiles(&self) -> u32 {
        self.ingested_tiles
    }

    /// Number of active degree-2/3 parity constraints held in the fixed pool.
    pub const fn parity_count(&self) -> usize {
        self.parity_len
    }

    /// Ingest a 64-symbol surviving tile of `f32` LLRs.
    ///
    /// Zero (`0.0`) or `NaN` LLRs (erased/scratched slots inside a surviving tile)
    /// are ignored without poisoning direct slots or consuming parity capacity.
    pub fn ingest_tile(&mut self, tile: TileCoord, llrs: &[f32; TILE_SYMBOLS]) {
        let seed = tile.seed();
        for (slot_idx, &raw_llr) in llrs.iter().enumerate() {
            let llr = sanitize_llr(raw_llr);
            if llr == 0.0 {
                continue;
            }
            let rule = slot_rule(seed, slot_idx);
            if rule.degree == 1 {
                let idx = rule.a as usize;
                self.direct[idx] = sanitize_llr(self.direct[idx] + llr);
            } else {
                self.push_parity(ParityCheck {
                    a: rule.a,
                    b: rule.b,
                    c: rule.c,
                    degree: rule.degree,
                    llr,
                });
            }
        }
        self.ingested_tiles = self.ingested_tiles.saturating_add(1);
    }

    /// Ingest a 64-symbol surviving tile of IEEE-754 `f16` (`u16`) LLRs.
    pub fn ingest_tile_f16(&mut self, tile: TileCoord, llrs_f16: &[u16; TILE_SYMBOLS]) {
        let mut llrs = [0.0f32; TILE_SYMBOLS];
        for (dst, &bits) in llrs.iter_mut().zip(llrs_f16.iter()) {
            *dst = f16_to_f32(bits);
        }
        self.ingest_tile(tile, &llrs);
    }

    #[inline]
    fn push_parity(&mut self, entry: ParityCheck) {
        if self.parity_len < MAX_PARITY_CONSTRAINTS {
            self.parities[self.parity_len] = entry;
            self.parity_len += 1;
            return;
        }
        // Pool full: replace the weakest stored parity if the incoming check has higher |LLR|.
        let mut weakest_idx = 0usize;
        let mut weakest_mag = abs_f32(self.parities[0].llr);
        for (i, item) in self.parities.iter().enumerate().skip(1) {
            let m = abs_f32(item.llr);
            if m < weakest_mag {
                weakest_mag = m;
                weakest_idx = i;
            }
        }
        if abs_f32(entry.llr) > weakest_mag {
            self.parities[weakest_idx] = entry;
        }
    }

    /// Run damped soft min-sum belief propagation over all ingested direct and
    /// degree-2/3 parity constraints to reconstruct the 256-slot soft LLR codeword.
    pub fn finalize_llrs(&self) -> [f32; POLAR_N] {
        let mut est = self.direct;
        for _ in 0..FOUNTAIN_BP_ITERATIONS {
            let mut upd = [0.0f32; POLAR_N];
            for p in &self.parities[..self.parity_len] {
                let a = p.a as usize;
                let b = p.b as usize;
                if p.degree == 2 {
                    upd[a] += f_minsum(p.llr, est[b]) * 0.5;
                    upd[b] += f_minsum(p.llr, est[a]) * 0.5;
                } else if p.degree == 3 {
                    let c = p.c as usize;
                    upd[a] += f_minsum(p.llr, f_minsum(est[b], est[c])) * 0.4;
                    upd[b] += f_minsum(p.llr, f_minsum(est[a], est[c])) * 0.4;
                    upd[c] += f_minsum(p.llr, f_minsum(est[a], est[b])) * 0.4;
                }
            }
            for i in 0..POLAR_N {
                est[i] = clamp_llr(self.direct[i] + upd[i], 32.0);
            }
        }
        est
    }

    /// Reconstruct the 256-slot soft LLR codeword and decode via `CA-Polar(256, 112) SCL-8`.
    pub fn decode_anchor92(&self) -> Result<Anchor92, PolarError> {
        let llrs = self.finalize_llrs();
        decode_anchor92_scl8(&llrs)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::anchor_v2::AnchorMode;
    use crate::polar_256::{encode_anchor92, f32_to_f16};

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

    #[test]
    fn accumulator_is_compact_and_zero_heap() {
        const {
            assert!(FOUNTAIN_ACCUMULATOR_BYTES < 4608);
        }
        std::println!("FOUNTAIN_ACCUMULATOR_BYTES={FOUNTAIN_ACCUMULATOR_BYTES}");
    }

    #[test]
    fn recovers_anchor_when_only_45_percent_of_tiles_survive() {
        let anchor = Anchor92::new(
            AnchorMode::Custody,
            0xB4E,
            [0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xA9],
        )
        .unwrap();
        let cw = encode_anchor92(&anchor);
        let mut rng = XorShift64(0x1234_5678_9ABC_DEF0);

        // 1. 4x5 grid = 20 tiles, keep arbitrary 9 tiles (45.0% survival) with AWGN noise.
        let mut tiles20 = [TileCoord::new(0, 0); 20];
        for r in 0..4u16 {
            for c in 0..5u16 {
                tiles20[(r * 5 + c) as usize] = TileCoord::new(r, c);
            }
        }
        for _ in 0..25 {
            let mut perm = tiles20;
            for i in (1..20).rev() {
                let j = (rng.next_u64() as usize) % (i + 1);
                perm.swap(i, j);
            }
            let mut acc = FountainAccumulator::new();
            for &coord in &perm[..9] {
                let mut llrs = encode_tile_bipolar(&cw, coord);
                for val in &mut llrs {
                    *val = (*val * 4.5) + rng.next_normal();
                }
                acc.ingest_tile(coord, &llrs);
            }
            assert_eq!(acc.ingested_tiles(), 9);
            assert_eq!(acc.decode_anchor92(), Ok(anchor));
        }

        // 2. 4x4 grid = 16 tiles, keep contiguous 7-tile torn crop (43.75% survival < 45%) via f16.
        let mut acc = FountainAccumulator::new();
        let kept_4x4 = [
            TileCoord::new(0, 0),
            TileCoord::new(0, 1),
            TileCoord::new(0, 2),
            TileCoord::new(1, 0),
            TileCoord::new(1, 1),
            TileCoord::new(2, 0),
            TileCoord::new(2, 1),
        ];
        for &coord in &kept_4x4 {
            let llrs = encode_tile_bipolar(&cw, coord);
            let mut f16_tile = [0u16; TILE_SYMBOLS];
            for (dst, &v) in f16_tile.iter_mut().zip(llrs.iter()) {
                *dst = f32_to_f16(v * 5.0);
            }
            acc.ingest_tile_f16(coord, &f16_tile);
        }
        let reconstructed = acc.finalize_llrs();
        let populated = reconstructed.iter().filter(|&&x| x != 0.0).count();
        assert!(populated >= 200, "expected >=200 reconstructed slots, got {populated}");
        assert_eq!(acc.decode_anchor92(), Ok(anchor));
    }

    #[test]
    fn handles_partial_tile_erasures_and_reset() {
        let anchor = Anchor92::new(AnchorMode::Whisper, 0x3C7, [0x77; 10]).unwrap();
        let cw = encode_anchor92(&anchor);
        let mut acc = FountainAccumulator::new();

        for idx in 0..9u32 {
            let coord = TileCoord::from_index(idx);
            let mut llrs = encode_tile_bipolar(&cw, coord);
            // Zero 12 symbols per surviving tile and scale intact symbols.
            for slot in &mut llrs[..12] {
                *slot = 0.0;
            }
            for slot in &mut llrs[12..] {
                *slot *= 6.0;
            }
            acc.ingest_tile(coord, &llrs);
        }
        assert_eq!(acc.decode_anchor92(), Ok(anchor));

        acc.reset();
        assert_eq!(acc.ingested_tiles(), 0);
        assert_eq!(acc.parity_count(), 0);
        assert_eq!(acc.decode_anchor92(), Err(PolarError::CrcMismatch));
    }
}
