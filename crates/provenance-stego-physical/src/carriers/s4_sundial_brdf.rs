//! `S4` Differential "Maker's Sundial Crest" & BRDF micro-facet carrier (`carrier = 4`).
//!
//! Encodes the 512-bit Profile A `RS(64,32)` [`CreationTreeAnchor`] (`carrier = 4`)
//! inside a recessed circular crest (`12.0..=18.0 mm` diameter) combining:
//! - Unified 16-chip `0xF9AD` [`Ring16`](crate::dihedral_sync::SyncTopology::Ring16) `D_4` sync notches
//! - `8 x 64 = 512` azimuthal surface-normal opposition pairs (`+0.2 mm` ridge adjacent to `-0.2 mm` groove)
//!   mapped in `2-track x 4-sector` RS byte blocks for joint radial-scratch and concentric-wear tolerance
//! - Optional BRDF micro-facet tilt angles (`±1.5..=3.0 deg`) for `< 5 ms` matte-black readback
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use core::f32::consts::TAU;

use super::math::abs_f32;
use super::{
    check_femc_stress, decode_bytes_with_erasures, encode_anchor_for_carrier, packet_bit,
    validate_carrier_material, CarrierError, CarrierModality, MaterialOpticalProfile,
};
use crate::dihedral_sync::{
    deorient_ring16, detect_ring16, orient_ring16, pilot_ring16_bits, D4Detection, D4Orientation,
    Mirror,
};
use crate::{CreationTreeAnchor, CODEWORD_BYTES};

/// Numeric carrier identifier for `S4` Maker's Sundial Crest / BRDF.
pub const S4_CARRIER_ID: u8 = CarrierModality::S4SundialBrdf.id();
/// Minimum recessed circular crest diameter in millimeters (`12.0 mm`).
pub const SUNDIAL_MIN_DIAMETER_MM: f32 = 12.0;
/// Maximum recessed circular crest diameter in millimeters (`18.0 mm`).
pub const SUNDIAL_MAX_DIAMETER_MM: f32 = 18.0;
/// Canonical ridge/groove relief amplitude in millimeters (`±0.2 mm`).
pub const SUNDIAL_RELIEF_HEIGHT_MM: f32 = 0.2;
/// Minimum BRDF micro-facet tilt angle magnitude in degrees (`1.5 deg`).
pub const BRDF_MIN_TILT_DEG: f32 = 1.5;
/// Maximum BRDF micro-facet tilt angle magnitude in degrees (`3.0 deg`).
pub const BRDF_MAX_TILT_DEG: f32 = 3.0;
/// Number of `0xF9AD` `Ring16` dihedral sync notches on the crest outer sync annulus.
pub const SUNDIAL_SYNC_NOTCHES: usize = 16;
/// Number of concentric differential data tracks inside the recessed crest.
pub const SUNDIAL_DATA_TRACKS: usize = 8;
/// Number of azimuthal sectors per concentric track (`D_4` quarter-turn aligned: `64 / 4 = 16`).
pub const SUNDIAL_SECTORS_PER_TRACK: usize = 64;
/// Total physical opposition pairs across the data tracks (`8 * 64 = 512`).
pub const SUNDIAL_DATA_BITS: usize = SUNDIAL_DATA_TRACKS * SUNDIAL_SECTORS_PER_TRACK;

/// Configuration for the `S4` recessed circular Sundial Crest & BRDF micro-facets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SundialCrestConfig {
    /// Recessed circular crest diameter (`12.0..=18.0 mm`, default `15.0 mm`).
    pub diameter_mm: f32,
    /// Ridge/groove height magnitude (`±0.2 mm` nominal, allowed tolerance `0.18..=0.22 mm`).
    pub relief_amplitude_mm: f32,
    /// Optional BRDF micro-facet tilt magnitude (`1.5..=3.0 deg`).
    pub brdf_tilt_deg: Option<f32>,
    /// Minimum differential magnitude `|bin_a - bin_b|` below which a pair becomes an erasure.
    pub erasure_deadband: f32,
    /// Minimum `D_4` correlation margin required for `0xF9AD` `Ring16` sync lock.
    pub min_sync_margin: f32,
}

impl Default for SundialCrestConfig {
    fn default() -> Self {
        Self {
            diameter_mm: 15.0,
            relief_amplitude_mm: SUNDIAL_RELIEF_HEIGHT_MM,
            brdf_tilt_deg: Some(2.25),
            erasure_deadband: 0.05,
            min_sync_margin: 4.0,
        }
    }
}

impl SundialCrestConfig {
    /// Validate crest diameter, relief amplitude, BRDF micro-facet tilt angle, and decoder tolerances.
    pub const fn validate(&self) -> Result<(), CarrierError> {
        if !self.diameter_mm.is_finite()
            || self.diameter_mm < SUNDIAL_MIN_DIAMETER_MM
            || self.diameter_mm > SUNDIAL_MAX_DIAMETER_MM
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.relief_amplitude_mm.is_finite()
            || self.relief_amplitude_mm < 0.18
            || self.relief_amplitude_mm > 0.22
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if let Some(tilt) = self.brdf_tilt_deg
            && (!tilt.is_finite() || tilt < BRDF_MIN_TILT_DEG || tilt > BRDF_MAX_TILT_DEG)
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.erasure_deadband.is_finite()
            || self.erasure_deadband < 0.0
            || !self.min_sync_margin.is_finite()
            || self.min_sync_margin <= 0.0
        {
            return Err(CarrierError::CalibrationError);
        }
        Ok(())
    }
}

/// Physical surface-normal opposition pair at one azimuthal sector.
///
/// Adjacent inner/outer bevel bins carry opposing ridge (`+0.2 mm`) and groove (`-0.2 mm`)
/// geometry so subtracting the pair cancels directional grazing-light bias while preserving
/// bit polarity across all 8 `D_4` rotation and mirror orientations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SundialPairSample {
    /// First / inner bin surface offset in millimeters (`+0.2` or `-0.2`).
    pub first_bin_mm: f32,
    /// Second / outer adjacent bin surface offset in millimeters (`-0.2` or `+0.2`).
    pub second_bin_mm: f32,
    /// Optional BRDF micro-facet tilt differential in degrees (`±1.5..=3.0` or `0.0`).
    pub microfacet_tilt_deg: f32,
}

impl SundialPairSample {
    #[inline]
    const fn from_bit(bit: bool, amp_mm: f32, brdf_tilt_deg: Option<f32>) -> Self {
        let sign = if bit { 1.0 } else { -1.0 };
        let tilt = match brdf_tilt_deg {
            Some(t) => sign * t,
            None => 0.0,
        };
        Self {
            first_bin_mm: sign * amp_mm,
            second_bin_mm: -sign * amp_mm,
            microfacet_tilt_deg: tilt,
        }
    }
}

/// Encoded Maker's Sundial Crest containing 16 `0xF9AD` sync notches and 8×64 data opposition pairs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SundialCrest {
    pub config: SundialCrestConfig,
    /// Outer `0xF9AD` `Ring16` dihedral sync notches.
    pub sync_ring: [SundialPairSample; SUNDIAL_SYNC_NOTCHES],
    /// Concentric data tracks (`8` tracks × `64` azimuthal opposition pairs = `512` bits).
    pub data_tracks: [[SundialPairSample; SUNDIAL_SECTORS_PER_TRACK]; SUNDIAL_DATA_TRACKS],
}

/// Captured camera/normal-map differential bin observations for an `S4` crest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SundialCrestReadout {
    pub sync_pairs: [Option<(f32, f32)>; SUNDIAL_SYNC_NOTCHES],
    pub data_pairs: [[Option<(f32, f32)>; SUNDIAL_SECTORS_PER_TRACK]; SUNDIAL_DATA_TRACKS],
}

/// Decoded `S4` Sundial Crest report including locked `D_4` orientation and erasure count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SundialDecodeReport {
    pub anchor: CreationTreeAnchor,
    pub orientation: D4Orientation,
    pub sync_detection: D4Detection,
    pub erased_symbols: usize,
}

#[inline]
const fn track_sector_to_byte_bit(track: usize, sector: usize) -> (usize, usize) {
    let tp = track / 2;
    let sq = sector / 4;
    let byte_idx = tp * 16 + sq;
    let bit_idx = (track % 2) * 4 + (sector % 4);
    (byte_idx, bit_idx)
}

#[inline]
const fn byte_bit_to_track_sector(byte_idx: usize, bit_idx: usize) -> (usize, usize) {
    let tp = byte_idx / 16;
    let sq = byte_idx % 16;
    let track = tp * 2 + (bit_idx / 4);
    let sector = sq * 4 + (bit_idx % 4);
    (track, sector)
}

/// Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a 64-sector ring.
pub fn orient_ring64<T: Copy>(
    ring: &[T; SUNDIAL_SECTORS_PER_TRACK],
    orientation: D4Orientation,
) -> [T; SUNDIAL_SECTORS_PER_TRACK] {
    let mut out = *ring;
    let shift = orientation.rotation.quarter_turns() * (SUNDIAL_SECTORS_PER_TRACK / 4);
    for (i, &val) in ring.iter().enumerate() {
        let mir_idx = match orientation.mirror {
            Mirror::Normal => i,
            Mirror::Mirrored => (SUNDIAL_SECTORS_PER_TRACK - 1) - i,
        };
        let dst = (mir_idx + shift) & (SUNDIAL_SECTORS_PER_TRACK - 1);
        out[dst] = val;
    }
    out
}

/// Invert a `D_4` orientation on a 64-sector ring (`deorient_ring64(orient_ring64(r, o), o) == r`).
pub fn deorient_ring64<T: Copy>(
    ring: &[T; SUNDIAL_SECTORS_PER_TRACK],
    orientation: D4Orientation,
) -> [T; SUNDIAL_SECTORS_PER_TRACK] {
    let mut out = *ring;
    let shift = orientation.rotation.quarter_turns() * (SUNDIAL_SECTORS_PER_TRACK / 4);
    for (i, &val) in ring.iter().enumerate() {
        let mir_idx = (i + SUNDIAL_SECTORS_PER_TRACK - shift) & (SUNDIAL_SECTORS_PER_TRACK - 1);
        let orig_idx = match orientation.mirror {
            Mirror::Normal => mir_idx,
            Mirror::Mirrored => (SUNDIAL_SECTORS_PER_TRACK - 1) - mir_idx,
        };
        out[orig_idx] = val;
    }
    out
}

/// Apply forward `D_4` rotation/mirror transform to a [`SundialCrestReadout`].
pub fn orient_sundial_readout(
    readout: &SundialCrestReadout,
    orientation: D4Orientation,
) -> SundialCrestReadout {
    let sync_pairs = orient_ring16(&readout.sync_pairs, orientation);
    let mut data_pairs = readout.data_pairs;
    for (dst, src) in data_pairs.iter_mut().zip(readout.data_pairs.iter()) {
        *dst = orient_ring64(src, orientation);
    }
    SundialCrestReadout {
        sync_pairs,
        data_pairs,
    }
}

/// Invert a `D_4` rotation/mirror transform on a [`SundialCrestReadout`].
pub fn deorient_sundial_readout(
    readout: &SundialCrestReadout,
    orientation: D4Orientation,
) -> SundialCrestReadout {
    let sync_pairs = deorient_ring16(&readout.sync_pairs, orientation);
    let mut data_pairs = readout.data_pairs;
    for (dst, src) in data_pairs.iter_mut().zip(readout.data_pairs.iter()) {
        *dst = deorient_ring64(src, orientation);
    }
    SundialCrestReadout {
        sync_pairs,
        data_pairs,
    }
}

#[inline]
fn approx_cos(theta: f32) -> f32 {
    // Reduce theta to [-pi, pi] and evaluate 7th-order even Taylor polynomial.
    let mut x = theta % TAU;
    if x > core::f32::consts::PI {
        x -= TAU;
    } else if x < -core::f32::consts::PI {
        x += TAU;
    }
    let x2 = x * x;
    1.0 - x2 * (0.5 - x2 * (1.0 / 24.0 - x2 * (1.0 / 720.0)))
}

impl SundialCrest {
    /// Convert the encoded crest directly into an unoriented differential readout.
    pub fn to_readout(&self) -> SundialCrestReadout {
        let brdf_gain = match self.config.brdf_tilt_deg {
            Some(tilt) => 1.0 + 0.25 * (tilt / BRDF_MAX_TILT_DEG),
            None => 1.0,
        };
        let sync_pairs = self.sync_ring.map(|s| {
            Some((
                s.first_bin_mm * brdf_gain,
                s.second_bin_mm * brdf_gain,
            ))
        });
        let data_pairs = self.data_tracks.map(|track| {
            track.map(|s| {
                Some((
                    s.first_bin_mm * brdf_gain,
                    s.second_bin_mm * brdf_gain,
                ))
            })
        });
        SundialCrestReadout {
            sync_pairs,
            data_pairs,
        }
    }

    /// Simulate camera/grazing-light observation under strong directional illumination bias
    /// `B(theta) = bias_dc + bias_amp * cos(theta - light_azimuth_rad)` and `D_4` orientation.
    pub fn simulate_biased_readout(
        &self,
        orientation: D4Orientation,
        bias_dc: f32,
        bias_amp: f32,
        light_azimuth_rad: f32,
        signal_gain: f32,
    ) -> SundialCrestReadout {
        let base = self.to_readout();
        let oriented = orient_sundial_readout(&base, orientation);

        let mut sync_pairs = oriented.sync_pairs;
        for (i, slot) in sync_pairs.iter_mut().enumerate() {
            let theta = (i as f32) * (TAU / (SUNDIAL_SYNC_NOTCHES as f32));
            let bias = bias_dc + bias_amp * approx_cos(theta - light_azimuth_rad);
            *slot = slot.map(|(a, b)| (bias + signal_gain * a, bias + signal_gain * b));
        }

        let mut data_pairs = oriented.data_pairs;
        for track in &mut data_pairs {
            for (s, slot) in track.iter_mut().enumerate() {
                let theta = (s as f32) * (TAU / (SUNDIAL_SECTORS_PER_TRACK as f32));
                let bias = bias_dc + bias_amp * approx_cos(theta - light_azimuth_rad);
                *slot = slot.map(|(a, b)| (bias + signal_gain * a, bias + signal_gain * b));
            }
        }

        SundialCrestReadout {
            sync_pairs,
            data_pairs,
        }
    }
}

/// Encode a `CreationTreeAnchor` (`carrier = 4`) into an `S4` Maker's Sundial Crest.
///
/// Validates material admissibility, recessed diameter (`12..=18 mm`), relief (`±0.2 mm`),
/// optional BRDF micro-facet tilt (`±1.5..=3.0 deg`), `ProtectedFaceMask` exclusion, and
/// FEMC von Mises stress (`< 250` permille) across all 512 data sectors.
pub fn encode_sundial_crest(
    anchor: CreationTreeAnchor,
    profile: &MaterialOpticalProfile,
    config: SundialCrestConfig,
    slot_vm_yield_permille: &[u16; SUNDIAL_DATA_BITS],
    protected_slots: &[bool; SUNDIAL_DATA_BITS],
) -> Result<SundialCrest, CarrierError> {
    validate_carrier_material(CarrierModality::S4SundialBrdf, profile)?;
    config.validate()?;
    for (&stress, &is_protected) in slot_vm_yield_permille.iter().zip(protected_slots.iter()) {
        if is_protected {
            return Err(CarrierError::ProtectedDatumViolation);
        }
        check_femc_stress(stress)?;
    }

    let packet = encode_anchor_for_carrier(anchor, CarrierModality::S4SundialBrdf)?;
    let pilot_bits = pilot_ring16_bits(D4Orientation {
        rotation: crate::dihedral_sync::Rotation::Deg0,
        mirror: Mirror::Normal,
    });
    let mut sync_ring = [SundialPairSample {
        first_bin_mm: 0.0,
        second_bin_mm: 0.0,
        microfacet_tilt_deg: 0.0,
    }; SUNDIAL_SYNC_NOTCHES];
    for (dst, &b) in sync_ring.iter_mut().zip(pilot_bits.iter()) {
        *dst = SundialPairSample::from_bit(b != 0, config.relief_amplitude_mm, config.brdf_tilt_deg);
    }

    let mut data_tracks = [[SundialPairSample {
        first_bin_mm: 0.0,
        second_bin_mm: 0.0,
        microfacet_tilt_deg: 0.0,
    }; SUNDIAL_SECTORS_PER_TRACK]; SUNDIAL_DATA_TRACKS];

    for (track_idx, track) in data_tracks.iter_mut().enumerate() {
        for (sector_idx, dst) in track.iter_mut().enumerate() {
            let (byte_idx, bit_idx) = track_sector_to_byte_bit(track_idx, sector_idx);
            let bit = packet_bit(&packet, byte_idx, bit_idx);
            *dst =
                SundialPairSample::from_bit(bit, config.relief_amplitude_mm, config.brdf_tilt_deg);
        }
    }

    Ok(SundialCrest {
        config,
        sync_ring,
        data_tracks,
    })
}

/// Decode an `S4` Maker's Sundial Crest readout using differential adjacent-bin subtraction
/// (`bin_a - bin_b`) to cancel directional illumination bias, `0xF9AD` `Ring16` `D_4` dihedral
/// synchronization, and `RS(64,32)` erasure recovery.
pub fn decode_sundial_crest(
    readout: &SundialCrestReadout,
    config: &SundialCrestConfig,
) -> Result<SundialDecodeReport, CarrierError> {
    config.validate()?;

    let mut sync_diffs = [0.0f32; SUNDIAL_SYNC_NOTCHES];
    let mut mag_sum = 0.0f32;
    let mut active_notches = 0usize;
    for (dst, &pair) in sync_diffs.iter_mut().zip(readout.sync_pairs.iter()) {
        if let Some((a, b)) = pair {
            let diff = a - b;
            let mag = abs_f32(diff);
            if diff.is_finite() && mag >= config.erasure_deadband {
                *dst = diff;
                mag_sum += mag;
                active_notches += 1;
            }
        }
    }
    if active_notches == 0 || mag_sum <= 1e-6 {
        return Err(CarrierError::SyncLockFailed);
    }
    let scale = (active_notches as f32) / mag_sum;
    for slot in &mut sync_diffs {
        *slot *= scale;
    }

    let sync_detection = detect_ring16(&sync_diffs);
    if !sync_detection.is_locked(config.min_sync_margin) {
        return Err(CarrierError::SyncLockFailed);
    }

    let aligned = deorient_sundial_readout(readout, sync_detection.orientation);

    let mut packet = [None; CODEWORD_BYTES];
    for (byte_idx, slot) in packet.iter_mut().enumerate() {
        let mut val = 0u8;
        let mut intact = true;
        for bit_idx in 0..8 {
            let (track, sector) = byte_bit_to_track_sector(byte_idx, bit_idx);
            match aligned.data_pairs[track][sector] {
                Some((a, b)) => {
                    let diff = a - b;
                    if !diff.is_finite() || abs_f32(diff) < config.erasure_deadband {
                        intact = false;
                        break;
                    }
                    val = (val << 1) | u8::from(diff > 0.0);
                }
                None => {
                    intact = false;
                    break;
                }
            }
        }
        if intact {
            *slot = Some(val);
        }
    }

    let (anchor, erased_symbols) =
        decode_bytes_with_erasures(&packet, CarrierModality::S4SundialBrdf)?;
    Ok(SundialDecodeReport {
        anchor,
        orientation: sync_detection.orientation,
        sync_detection,
        erased_symbols,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ANCHOR: CreationTreeAnchor = CreationTreeAnchor {
        carrier: S4_CARRIER_ID,
        digest_128: [0xC7; 16],
        bom_slot: 1029,
        governance_flags: 0x3B,
    };

    #[test]
    fn carbon_black_matte_and_all_8_d4_states_cancel_directional_lighting_bias() {
        let cfg = SundialCrestConfig::default();
        let stresses = [15u16; SUNDIAL_DATA_BITS];
        let protected = [false; SUNDIAL_DATA_BITS];

        let crest = encode_sundial_crest(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::CARBON_BLACK_FFF,
            cfg,
            &stresses,
            &protected,
        )
        .unwrap();

        for &orientation in &D4Orientation::ALL {
            // Heavy directional illumination bias: DC=4.5, cosine gradient=3.2 along 1.15 rad.
            let mut readout = crest.simulate_biased_readout(orientation, 4.5, 3.2, 1.15, 0.85);
            // Also inject radial scratch erasing 6 contiguous sectors across all 8 tracks
            // (= 2 sector-quads * 4 track-pairs = 8 erased RS bytes) plus 3 erased sync notches.
            for slot in &mut readout.sync_pairs[..3] {
                *slot = None;
            }
            for track in &mut readout.data_pairs {
                for slot in &mut track[8..14] {
                    *slot = None;
                }
            }
            let report = decode_sundial_crest(&readout, &cfg).unwrap();
            assert_eq!(report.anchor, SAMPLE_ANCHOR);
            assert_eq!(report.orientation, orientation);
            assert!(report.erased_symbols <= 12);
        }
    }

    #[test]
    fn survives_concentric_gouge_and_brdf_disabled_mode() {
        let cfg = SundialCrestConfig {
            diameter_mm: 12.0,
            brdf_tilt_deg: None,
            ..SundialCrestConfig::default()
        };
        let stresses = [0u16; SUNDIAL_DATA_BITS];
        let protected = [false; SUNDIAL_DATA_BITS];
        let crest = encode_sundial_crest(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::MATTE_BLACK_SLA,
            cfg,
            &stresses,
            &protected,
        )
        .unwrap();
        assert_eq!(crest.sync_ring[0].microfacet_tilt_deg, 0.0);

        let mut readout = crest.to_readout();
        // Concentric gouge wipes out tracks 2 and 3 around the entire 360-degree crest (16 RS bytes).
        readout.data_pairs[2].fill(None);
        readout.data_pairs[3].fill(None);
        // Corrupt 4 additional isolated pairs inside track 0.
        for s in [0, 4, 8, 12] {
            if let Some((a, b)) = readout.data_pairs[0][s] {
                readout.data_pairs[0][s] = Some((b, a));
            }
        }
        let report = decode_sundial_crest(&readout, &cfg).unwrap();
        assert_eq!(report.anchor, SAMPLE_ANCHOR);
        assert_eq!(report.erased_symbols, 16);
    }

    #[test]
    fn fails_closed_on_bounds_femc_protected_and_missing_sync() {
        let stresses = [0u16; SUNDIAL_DATA_BITS];
        let protected = [false; SUNDIAL_DATA_BITS];

        let bad_diam = SundialCrestConfig {
            diameter_mm: 18.1,
            ..SundialCrestConfig::default()
        };
        assert_eq!(
            encode_sundial_crest(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                bad_diam,
                &stresses,
                &protected,
            ),
            Err(CarrierError::GeometryOutOfBounds)
        );

        let bad_tilt = SundialCrestConfig {
            brdf_tilt_deg: Some(1.4),
            ..SundialCrestConfig::default()
        };
        assert_eq!(
            encode_sundial_crest(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                bad_tilt,
                &stresses,
                &protected,
            ),
            Err(CarrierError::GeometryOutOfBounds)
        );

        let mut bad_stress = stresses;
        bad_stress[42] = 250;
        assert!(encode_sundial_crest(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::CARBON_BLACK_FFF,
            SundialCrestConfig::default(),
            &bad_stress,
            &protected,
        )
        .is_err());

        let mut has_protected = protected;
        has_protected[10] = true;
        assert_eq!(
            encode_sundial_crest(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                SundialCrestConfig::default(),
                &stresses,
                &has_protected,
            ),
            Err(CarrierError::ProtectedDatumViolation)
        );

        let empty_readout = SundialCrestReadout {
            sync_pairs: [None; SUNDIAL_SYNC_NOTCHES],
            data_pairs: [[None; SUNDIAL_SECTORS_PER_TRACK]; SUNDIAL_DATA_TRACKS],
        };
        assert_eq!(
            decode_sundial_crest(&empty_readout, &SundialCrestConfig::default()),
            Err(CarrierError::SyncLockFailed)
        );
    }
}
