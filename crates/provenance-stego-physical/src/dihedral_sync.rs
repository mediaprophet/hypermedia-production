//! Unified 16-chip `0xF9AD` dihedral (`D_4`) sync coset detector.
//!
//! Resolves all 8 orientation/mirror states (`Rotation::{Deg0, Deg90, Deg180, Deg270}`
//! crossed with `Mirror::{Normal, Mirrored}`) on either a 2D `4x4` pilot patch or
//! a 16-chip azimuthal ring (`S4` Sundial Crest / Profile A preamble alignment) in a
//! single zero-heap pass.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

/// Unified 16-chip sync root matching Profile A `PREAMBLE = [0xf9, 0xad]`.
pub const SYNC_ROOT_16: u16 = 0xF9AD;

/// Coset XOR mask turning row-major `0xF9AD` (whose transpose symmetry would
/// otherwise collapse `Normal` and `Mirrored` states) into a DC-balanced,
/// mutually orthogonal `4x4` `D_4` coset (`HD = 8` across all 28 pairs).
pub const SYNC_COSET_4X4_MASK: u16 = 0xE006;

/// Canonical DC-balanced `4x4` `D_4` pilot pattern (`0xF9AD ^ 0xE006 = 0x19AB`).
/// Every pair of the 8 `D_4` orientations has exact Hamming distance 8 (`corr = 0`).
pub const SYNC_COSET_4X4_BALANCED: u16 = SYNC_ROOT_16 ^ SYNC_COSET_4X4_MASK;

/// Canonical `4x4` Hilbert-curve layout of the unmasked 16 chips of `0xF9AD`
/// (`0xEE6D`), yielding 8 distinct `D_4` states with `min_hd = 6`.
pub const SYNC_HILBERT_4X4: u16 = 0xEE6D;

/// Clockwise rotation states of the dihedral group `D_4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rotation {
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Rotation {
    /// Return the inverse rotation (`R^{-1}`).
    pub const fn inverse(self) -> Self {
        match self {
            Self::Deg0 => Self::Deg0,
            Self::Deg90 => Self::Deg270,
            Self::Deg180 => Self::Deg180,
            Self::Deg270 => Self::Deg90,
        }
    }

    /// Number of 90-degree clockwise steps (`0..=3`).
    pub const fn quarter_turns(self) -> usize {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 1,
            Self::Deg180 => 2,
            Self::Deg270 => 3,
        }
    }
}

/// Mirror reflection state of the dihedral group `D_4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mirror {
    Normal,
    Mirrored,
}

/// Combined `D_4` orientation state (`Mirror` followed by `Rotation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct D4Orientation {
    pub rotation: Rotation,
    pub mirror: Mirror,
}

impl D4Orientation {
    /// All 8 elements of `D_4` in deterministic canonical order.
    pub const ALL: [Self; 8] = [
        Self {
            rotation: Rotation::Deg0,
            mirror: Mirror::Normal,
        },
        Self {
            rotation: Rotation::Deg90,
            mirror: Mirror::Normal,
        },
        Self {
            rotation: Rotation::Deg180,
            mirror: Mirror::Normal,
        },
        Self {
            rotation: Rotation::Deg270,
            mirror: Mirror::Normal,
        },
        Self {
            rotation: Rotation::Deg0,
            mirror: Mirror::Mirrored,
        },
        Self {
            rotation: Rotation::Deg90,
            mirror: Mirror::Mirrored,
        },
        Self {
            rotation: Rotation::Deg180,
            mirror: Mirror::Mirrored,
        },
        Self {
            rotation: Rotation::Deg270,
            mirror: Mirror::Mirrored,
        },
    ];

    /// Canonical index `0..8` into [`Self::ALL`].
    pub const fn index(self) -> usize {
        let r = self.rotation.quarter_turns();
        match self.mirror {
            Mirror::Normal => r,
            Mirror::Mirrored => 4 + r,
        }
    }
}

/// Geometry used to project the 16-chip `0xF9AD` coset onto a physical patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncTopology {
    /// 4x4 grid using the orthogonal DC-balanced `0xF9AD ^ 0xE006` (`0x19AB`) coset (`HD = 8`).
    Coset4x4Balanced,
    /// 4x4 grid placing `0xF9AD` along the canonical 4x4 Hilbert curve (`0xEE6D`, `min_hd = 6`).
    Hilbert4x4,
    /// 16-chip azimuthal/linear ring directly carrying `0xF9AD` (`min_hd = 6`).
    Ring16,
}

/// Output of single-pass 8-state `D_4` correlation detection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct D4Detection {
    pub orientation: D4Orientation,
    /// Bipolar correlation score of the winning state (`+16.0` for unit-magnitude ideal match).
    pub score: f32,
    /// Margin above the second-highest state (`score - second_best_score`).
    pub margin: f32,
    /// Correlation score of the runner-up `D_4` hypothesis.
    pub second_best_score: f32,
}

impl D4Detection {
    /// Returns `true` when the correlation margin strictly exceeds `min_margin`
    /// and the winning correlation is positive.
    pub fn is_locked(&self, min_margin: f32) -> bool {
        self.score > 0.0 && self.margin > min_margin
    }
}

#[inline]
const fn sanitize_sample(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else if x.is_nan() {
        0.0
    } else if x.is_sign_negative() {
        -1.0
    } else {
        1.0
    }
}

#[inline]
const fn map_coord_forward(r: usize, c: usize, n: usize, o: D4Orientation) -> (usize, usize) {
    let mc = match o.mirror {
        Mirror::Normal => c,
        Mirror::Mirrored => n - 1 - c,
    };
    match o.rotation {
        Rotation::Deg0 => (r, mc),
        Rotation::Deg90 => (mc, n - 1 - r),
        Rotation::Deg180 => (n - 1 - r, n - 1 - mc),
        Rotation::Deg270 => (n - 1 - mc, r),
    }
}

#[inline]
const fn map_coord_inverse(r: usize, c: usize, n: usize, o: D4Orientation) -> (usize, usize) {
    let (rr, rc) = match o.rotation {
        Rotation::Deg0 => (r, c),
        Rotation::Deg90 => (n - 1 - c, r),
        Rotation::Deg180 => (n - 1 - r, n - 1 - c),
        Rotation::Deg270 => (c, n - 1 - r),
    };
    let oc = match o.mirror {
        Mirror::Normal => rc,
        Mirror::Mirrored => n - 1 - rc,
    };
    (rr, oc)
}

/// Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `4x4` patch.
pub fn orient_4x4<T: Copy>(grid: &[T; 16], orientation: D4Orientation) -> [T; 16] {
    let mut out = *grid;
    for r in 0..4 {
        for c in 0..4 {
            let (dr, dc) = map_coord_forward(r, c, 4, orientation);
            out[dr * 4 + dc] = grid[r * 4 + c];
        }
    }
    out
}

/// Invert a `D_4` orientation on a `4x4` patch (`deorient_4x4(orient_4x4(g, o), o) == g`).
pub fn deorient_4x4<T: Copy>(grid: &[T; 16], orientation: D4Orientation) -> [T; 16] {
    let mut out = *grid;
    for r in 0..4 {
        for c in 0..4 {
            let (sr, sc) = map_coord_inverse(r, c, 4, orientation);
            out[sr * 4 + sc] = grid[r * 4 + c];
        }
    }
    out
}

/// Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `16x16` codeword grid.
pub fn orient_16x16<T: Copy>(grid: &[T; 256], orientation: D4Orientation) -> [T; 256] {
    let mut out = *grid;
    for r in 0..16 {
        for c in 0..16 {
            let (dr, dc) = map_coord_forward(r, c, 16, orientation);
            out[dr * 16 + dc] = grid[r * 16 + c];
        }
    }
    out
}

/// Invert a `D_4` orientation on a `16x16` codeword grid (`deorient_16x16(orient_16x16(g, o), o) == g`).
pub fn deorient_16x16<T: Copy>(grid: &[T; 256], orientation: D4Orientation) -> [T; 256] {
    let mut out = *grid;
    for r in 0..16 {
        for c in 0..16 {
            let (sr, sc) = map_coord_inverse(r, c, 16, orientation);
            out[sr * 16 + sc] = grid[r * 16 + c];
        }
    }
    out
}

/// Apply forward `D_4` orientation to a 16-chip azimuthal ring (`0..16` clockwise).
pub fn orient_ring16<T: Copy>(ring: &[T; 16], orientation: D4Orientation) -> [T; 16] {
    let mut out = *ring;
    let shift = orientation.rotation.quarter_turns() * 4;
    for (i, &val) in ring.iter().enumerate() {
        let mir_idx = match orientation.mirror {
            Mirror::Normal => i,
            Mirror::Mirrored => 15 - i,
        };
        let dst = (mir_idx + shift) & 15;
        out[dst] = val;
    }
    out
}

/// Invert a `D_4` orientation on a 16-chip azimuthal ring (`deorient_ring16(orient_ring16(r, o), o) == r`).
pub fn deorient_ring16<T: Copy>(ring: &[T; 16], orientation: D4Orientation) -> [T; 16] {
    let mut out = *ring;
    let shift = orientation.rotation.quarter_turns() * 4;
    for (i, &val) in ring.iter().enumerate() {
        let mir_idx = (i + 16 - shift) & 15;
        let orig_idx = match orientation.mirror {
            Mirror::Normal => mir_idx,
            Mirror::Mirrored => 15 - mir_idx,
        };
        out[orig_idx] = val;
    }
    out
}

#[inline]
const fn u16_to_bits(val: u16) -> [u8; 16] {
    let mut bits = [0u8; 16];
    let mut i = 0;
    while i < 16 {
        bits[i] = ((val >> (15 - i)) & 1) as u8;
        i += 1;
    }
    bits
}

#[inline]
const fn bits_to_bipolar(bits: [u8; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    let mut i = 0;
    while i < 16 {
        out[i] = if bits[i] != 0 { 1.0 } else { -1.0 };
        i += 1;
    }
    out
}

/// Canonical `0xF9AD` 4x4 Hilbert coordinates verifying `SYNC_HILBERT_4X4 == 0xEE6D`.
pub const HILBERT_4X4_COORDS: [(u8, u8); 16] = [
    (0, 0),
    (1, 0),
    (1, 1),
    (0, 1),
    (0, 2),
    (0, 3),
    (1, 3),
    (1, 2),
    (2, 2),
    (2, 3),
    (3, 3),
    (3, 2),
    (3, 1),
    (2, 1),
    (2, 0),
    (3, 0),
];

/// Generate the canonical 16-chip `{0, 1}` pattern for a `4x4` pilot topology
/// under the given `D_4` orientation.
pub fn pilot_4x4_bits(topology: SyncTopology, orientation: D4Orientation) -> [u8; 16] {
    let base = match topology {
        SyncTopology::Coset4x4Balanced => u16_to_bits(SYNC_COSET_4X4_BALANCED),
        SyncTopology::Hilbert4x4 => {
            let mut grid = [0u8; 16];
            for (k, &(r, c)) in HILBERT_4X4_COORDS.iter().enumerate() {
                grid[r as usize * 4 + c as usize] = ((SYNC_ROOT_16 >> (15 - k)) & 1) as u8;
            }
            grid
        }
        SyncTopology::Ring16 => u16_to_bits(SYNC_ROOT_16),
    };
    match topology {
        SyncTopology::Ring16 => orient_ring16(&base, orientation),
        SyncTopology::Coset4x4Balanced | SyncTopology::Hilbert4x4 => orient_4x4(&base, orientation),
    }
}

/// Generate the signed bipolar `{-1.0, +1.0}` reference pilot (`1 -> +1.0`, `0 -> -1.0`).
pub fn pilot_4x4_bipolar(topology: SyncTopology, orientation: D4Orientation) -> [f32; 16] {
    bits_to_bipolar(pilot_4x4_bits(topology, orientation))
}

/// Generate the canonical 16-chip `{0, 1}` ring pilot (`0xF9AD`) for a given `D_4` state.
pub fn pilot_ring16_bits(orientation: D4Orientation) -> [u8; 16] {
    orient_ring16(&u16_to_bits(SYNC_ROOT_16), orientation)
}

/// Generate the signed bipolar `{-1.0, +1.0}` ring pilot for a given `D_4` state.
pub fn pilot_ring16_bipolar(orientation: D4Orientation) -> [f32; 16] {
    bits_to_bipolar(pilot_ring16_bits(orientation))
}

/// Precomputed sign table `(+1.0 / -1.0)` for all 8 `D_4` states of a given topology.
const fn build_sign_table(pattern_u16: u16, is_ring: bool) -> [[f32; 16]; 8] {
    let base = u16_to_bits(pattern_u16);
    let mut table = [[0.0f32; 16]; 8];
    let mut state_idx = 0;
    while state_idx < 8 {
        let o = D4Orientation::ALL[state_idx];
        if is_ring {
            let shift = o.rotation.quarter_turns() * 4;
            let mut i = 0;
            while i < 16 {
                let mir_idx = match o.mirror {
                    Mirror::Normal => i,
                    Mirror::Mirrored => 15 - i,
                };
                let dst = (mir_idx + shift) & 15;
                table[state_idx][dst] = if base[i] != 0 { 1.0 } else { -1.0 };
                i += 1;
            }
        } else {
            let mut r = 0;
            while r < 4 {
                let mut c = 0;
                while c < 4 {
                    let (dr, dc) = map_coord_forward(r, c, 4, o);
                    let bit = base[r * 4 + c];
                    table[state_idx][dr * 4 + dc] = if bit != 0 { 1.0 } else { -1.0 };
                    c += 1;
                }
                r += 1;
            }
        }
        state_idx += 1;
    }
    table
}

const TABLE_COSET_4X4: [[f32; 16]; 8] = build_sign_table(SYNC_COSET_4X4_BALANCED, false);
const TABLE_HILBERT_4X4: [[f32; 16]; 8] = build_sign_table(SYNC_HILBERT_4X4, false);
const TABLE_RING_16: [[f32; 16]; 8] = build_sign_table(SYNC_ROOT_16, true);

#[inline]
fn correlate_single_pass(samples: &[f32; 16], table: &[[f32; 16]; 8]) -> D4Detection {
    let mut scores = [0.0f32; 8];
    // Single pass across the 16 pilot chips accumulating all 8 D4 states simultaneously.
    for chip_idx in 0..16 {
        let s = sanitize_sample(samples[chip_idx]);
        for state_idx in 0..8 {
            scores[state_idx] += s * table[state_idx][chip_idx];
        }
    }
    let mut best_idx = 0usize;
    let mut best_score = scores[0];
    let mut second_best = f32::NEG_INFINITY;
    for (state_idx, &sc) in scores.iter().enumerate().skip(1) {
        if sc > best_score {
            second_best = best_score;
            best_score = sc;
            best_idx = state_idx;
        } else if sc > second_best {
            second_best = sc;
        }
    }
    D4Detection {
        orientation: D4Orientation::ALL[best_idx],
        score: best_score,
        margin: best_score - second_best,
        second_best_score: second_best,
    }
}

/// Detect all 8 `D_4` orientation/mirror states on a `4x4` pilot patch in a single
/// zero-heap pass using the default orthogonal `0xF9AD ^ 0xE006` balanced coset.
pub fn detect_4x4(samples: &[f32; 16]) -> D4Detection {
    correlate_single_pass(samples, &TABLE_COSET_4X4)
}

/// Detect all 8 `D_4` orientation/mirror states using an explicit [`SyncTopology`].
pub fn detect_4x4_with(topology: SyncTopology, samples: &[f32; 16]) -> D4Detection {
    match topology {
        SyncTopology::Coset4x4Balanced => correlate_single_pass(samples, &TABLE_COSET_4X4),
        SyncTopology::Hilbert4x4 => correlate_single_pass(samples, &TABLE_HILBERT_4X4),
        SyncTopology::Ring16 => correlate_single_pass(samples, &TABLE_RING_16),
    }
}

/// Detect all 8 `D_4` orientation/mirror states on a 16-chip circular/linear
/// `0xF9AD` pilot ring (`S4` Sundial Crest / Profile A sync alignment) in a single pass.
pub fn detect_ring16(samples: &[f32; 16]) -> D4Detection {
    correlate_single_pass(samples, &TABLE_RING_16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hilbert_4x4_constant_matches_packed_0xf9ad() {
        let bits = pilot_4x4_bits(
            SyncTopology::Hilbert4x4,
            D4Orientation {
                rotation: Rotation::Deg0,
                mirror: Mirror::Normal,
            },
        );
        let mut packed = 0u16;
        for b in bits {
            packed = (packed << 1) | u16::from(b);
        }
        assert_eq!(packed, SYNC_HILBERT_4X4);
    }

    #[test]
    fn detects_all_8_d4_states_on_coset_4x4_hilbert_4x4_and_ring16() {
        for topology in [
            SyncTopology::Coset4x4Balanced,
            SyncTopology::Hilbert4x4,
            SyncTopology::Ring16,
        ] {
            for &expected in &D4Orientation::ALL {
                let pilot = pilot_4x4_bipolar(topology, expected);
                let det = detect_4x4_with(topology, &pilot);
                assert_eq!(det.orientation, expected);
                assert!((det.score - 16.0).abs() < 1e-6);
                let expected_min_margin = match topology {
                    SyncTopology::Coset4x4Balanced => 15.9, // HD = 8 => second_best = 0.0
                    SyncTopology::Hilbert4x4 | SyncTopology::Ring16 => 11.9, // HD >= 6 => second_best <= 4.0
                };
                assert!(
                    det.margin >= expected_min_margin,
                    "topology {topology:?} orientation {expected:?} margin {} < {expected_min_margin}",
                    det.margin
                );
                assert!(det.is_locked(8.0));
            }
        }
    }

    #[test]
    fn coset_4x4_is_dc_balanced_and_pairwise_orthogonal() {
        assert_eq!(SYNC_COSET_4X4_BALANCED.count_ones(), 8);
        for (i, &oi) in D4Orientation::ALL.iter().enumerate() {
            let pi = pilot_4x4_bipolar(SyncTopology::Coset4x4Balanced, oi);
            for &oj in &D4Orientation::ALL[(i + 1)..] {
                let pj = pilot_4x4_bipolar(SyncTopology::Coset4x4Balanced, oj);
                let dot: f32 = pi.iter().zip(pj.iter()).map(|(a, b)| a * b).sum();
                assert!((dot - 0.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn deorient_4x4_16x16_and_ring16_invert_all_8_states() {
        let mut grid16 = [0u16; 16];
        for (i, slot) in grid16.iter_mut().enumerate() {
            *slot = i as u16;
        }
        let mut grid256 = [0u16; 256];
        for (i, slot) in grid256.iter_mut().enumerate() {
            *slot = i as u16;
        }
        for &o in &D4Orientation::ALL {
            assert_eq!(deorient_4x4(&orient_4x4(&grid16, o), o), grid16);
            assert_eq!(deorient_16x16(&orient_16x16(&grid256, o), o), grid256);
            assert_eq!(deorient_ring16(&orient_ring16(&grid16, o), o), grid16);
        }
    }

    #[test]
    fn detects_under_40_percent_noise_and_erasures() {
        for &expected in &D4Orientation::ALL {
            let mut noisy = pilot_4x4_bipolar(SyncTopology::Coset4x4Balanced, expected);
            // Zero out 6 chips (37.5% erasure) and flip 1 chip; 9 chips intact -> score = 9 - 1 = 8, wrong <= 0 +/- flips.
            for slot in &mut noisy[..6] {
                *slot = 0.0;
            }
            noisy[15] = -noisy[15];
            let det = detect_4x4(&noisy);
            assert_eq!(det.orientation, expected);
            assert!(det.score > det.second_best_score);
        }
    }
}
