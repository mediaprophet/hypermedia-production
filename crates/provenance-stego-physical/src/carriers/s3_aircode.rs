//! `S3` AirCode carrier: subsurface NIR-transmissive dielectric voids (`carrier = 3`).
//!
//! Encodes the 512-bit Profile A `RS(64,32)` [`CreationTreeAnchor`] (`carrier = 3`)
//! as subsurface micro-cavities (`0.5..=1.0 mm` diameter at `0.6..=1.2 mm` skin depth),
//! strictly gated by `.m64` NIR optical transmittance (`>= 0.15`, never carbon-black),
//! `ProtectedFaceMask` datum invariance, and FEMC yield limit (`vm_yield_permille < 250`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::math::{abs_f32, exp_f32};
use super::{
    check_femc_stress, decode_bits_with_erasures, encode_anchor_for_carrier, packet_bit,
    validate_carrier_material, CarrierError, CarrierModality, MaterialOpticalProfile,
    ANCHOR_CODEWORD_BITS,
};
use crate::CreationTreeAnchor;

/// Numeric carrier identifier for `S3` AirCode.
pub const S3_CARRIER_ID: u8 = CarrierModality::S3AirCode.id();
/// Minimum subsurface void cavity diameter in millimeters (`0.5 mm`).
pub const S3_MIN_CAVITY_DIAMETER_MM: f32 = 0.5;
/// Maximum subsurface void cavity diameter in millimeters (`1.0 mm`).
pub const S3_MAX_CAVITY_DIAMETER_MM: f32 = 1.0;
/// Minimum subsurface depth beneath the outer skin in millimeters (`0.6 mm`).
pub const S3_MIN_SKIN_DEPTH_MM: f32 = 0.6;
/// Maximum subsurface depth beneath the outer skin in millimeters (`1.2 mm`).
pub const S3_MAX_SKIN_DEPTH_MM: f32 = 1.2;
/// Minimum remaining backing wall thickness behind the cavity in millimeters (`0.4 mm`).
pub const S3_MIN_BACK_WALL_MM: f32 = 0.4;
/// Total physical bit slots required by one `RS(64,32)` codeword (`512`).
pub const S3_SLOT_COUNT: usize = ANCHOR_CODEWORD_BITS;

/// Configuration governing `S3` subsurface void placement and NIR decoding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct S3AirCodeConfig {
    /// Subsurface spherical/cylindrical void diameter (`0.5..=1.0 mm`).
    pub cavity_diameter_mm: f32,
    /// Depth beneath the outer skin (`0.6..=1.2 mm`).
    pub skin_depth_mm: f32,
    /// Minimum center-to-center spacing between adjacent slots (`>= 1.25 * cavity_diameter_mm`).
    pub min_center_pitch_mm: f32,
    /// Calibrated normalized NIR contrast threshold (`0.0..=1.0`, default `0.5`).
    pub nir_threshold: f32,
    /// Ambiguity deadband around `nir_threshold` mapped to `RS(64,32)` erasures.
    pub erasure_deadband: f32,
}

impl Default for S3AirCodeConfig {
    fn default() -> Self {
        Self {
            cavity_diameter_mm: 0.75,
            skin_depth_mm: 0.90,
            min_center_pitch_mm: 1.50,
            nir_threshold: 0.50,
            erasure_deadband: 0.10,
        }
    }
}

impl S3AirCodeConfig {
    /// Validate that cavity diameter, skin depth, pitch, and NIR decode thresholds lie within specification bounds.
    pub const fn validate(&self) -> Result<(), CarrierError> {
        if !self.cavity_diameter_mm.is_finite()
            || self.cavity_diameter_mm < S3_MIN_CAVITY_DIAMETER_MM
            || self.cavity_diameter_mm > S3_MAX_CAVITY_DIAMETER_MM
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.skin_depth_mm.is_finite()
            || self.skin_depth_mm < S3_MIN_SKIN_DEPTH_MM
            || self.skin_depth_mm > S3_MAX_SKIN_DEPTH_MM
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.min_center_pitch_mm.is_finite()
            || self.min_center_pitch_mm < self.cavity_diameter_mm * 1.25
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.nir_threshold.is_finite()
            || self.nir_threshold <= 0.0
            || self.nir_threshold >= 1.0
            || !self.erasure_deadband.is_finite()
            || self.erasure_deadband < 0.0
            || self.erasure_deadband >= 0.49
        {
            return Err(CarrierError::CalibrationError);
        }
        Ok(())
    }

    /// Minimum total local wall thickness (`skin_depth + cavity_diameter + back_wall`) required to keep a void subsurface.
    pub const fn min_wall_thickness_mm(&self) -> f32 {
        self.skin_depth_mm + self.cavity_diameter_mm + S3_MIN_BACK_WALL_MM
    }
}

/// Candidate subsurface coordinate evaluated for `S3` AirCode placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct S3SlotCandidate {
    /// Planar coordinate X on the host shell in millimeters.
    pub x_mm: f32,
    /// Planar coordinate Y on the host shell in millimeters.
    pub y_mm: f32,
    /// Local shell wall thickness in millimeters.
    pub wall_thickness_mm: f32,
    /// Local FEMC von Mises stress in permille of material yield (`< 250` required).
    pub vm_yield_permille: u16,
    /// True if this region belongs to a `ProtectedFaceMask` datum (`0.0 µm` deviation enforced).
    pub protected: bool,
}

/// Emitted subsurface void instruction for one bit slot (`0..512`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct S3VoidPlacement {
    /// Bit slot index inside the 512-bit `RS(64,32)` codeword (`0..512`).
    pub slot_index: u16,
    pub x_mm: f32,
    pub y_mm: f32,
    /// Subsurface depth in millimeters (`0.6..=1.2` when `bit == true`, `0.0` when solid).
    pub skin_depth_mm: f32,
    /// Cavity diameter in millimeters (`0.5..=1.0` when `bit == true`, `0.0` when solid).
    pub cavity_diameter_mm: f32,
    /// Logical encoded bit (`true` = subsurface dielectric void, `false` = solid polymer).
    pub bit: bool,
}

/// Decoded `S3` AirCode result with RS erasure telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct S3DecodeReport {
    pub anchor: CreationTreeAnchor,
    pub erased_symbols: usize,
}

#[inline]
fn validate_candidate_geometry(
    candidate: &S3SlotCandidate,
    config: &S3AirCodeConfig,
) -> Result<(), CarrierError> {
    if candidate.protected {
        return Err(CarrierError::ProtectedDatumViolation);
    }
    check_femc_stress(candidate.vm_yield_permille)?;
    if !candidate.x_mm.is_finite()
        || !candidate.y_mm.is_finite()
        || !candidate.wall_thickness_mm.is_finite()
        || candidate.wall_thickness_mm < config.min_wall_thickness_mm()
    {
        return Err(CarrierError::GeometryOutOfBounds);
    }
    Ok(())
}

/// Filter an arbitrary caller slice of shell candidates down to `512` non-protected,
/// low-stress (`< 250` permille), sufficiently spaced subsurface slots.
pub fn select_safe_aircode_slots(
    candidates: &[S3SlotCandidate],
    config: &S3AirCodeConfig,
) -> Result<[S3SlotCandidate; S3_SLOT_COUNT], CarrierError> {
    config.validate()?;
    let min_pitch_sq = config.min_center_pitch_mm * config.min_center_pitch_mm;
    let mut selected = [S3SlotCandidate {
        x_mm: 0.0,
        y_mm: 0.0,
        wall_thickness_mm: 0.0,
        vm_yield_permille: 0,
        protected: false,
    }; S3_SLOT_COUNT];
    let mut count = 0usize;

    for candidate in candidates {
        if validate_candidate_geometry(candidate, config).is_err() {
            continue;
        }
        let mut spaced = true;
        for existing in &selected[..count] {
            let dx = candidate.x_mm - existing.x_mm;
            let dy = candidate.y_mm - existing.y_mm;
            if dx * dx + dy * dy < min_pitch_sq {
                spaced = false;
                break;
            }
        }
        if spaced {
            selected[count] = *candidate;
            count += 1;
            if count == S3_SLOT_COUNT {
                return Ok(selected);
            }
        }
    }

    Err(CarrierError::InsufficientSlots {
        provided: count,
        required: S3_SLOT_COUNT,
    })
}

/// Encode a `CreationTreeAnchor` (`carrier = 3`) into 512 subsurface `S3` AirCode placements.
///
/// Fails closed on:
/// - Opaque / carbon-black or low-NIR (`< 0.15`) materials
/// - Any protected slot (`ProtectedFaceMask`)
/// - Any slot with `vm_yield_permille >= 250`
/// - Out-of-bounds cavity diameter, skin depth, wall thickness, or overlapping pitches
pub fn encode_aircode(
    anchor: CreationTreeAnchor,
    profile: &MaterialOpticalProfile,
    config: &S3AirCodeConfig,
    slots: &[S3SlotCandidate; S3_SLOT_COUNT],
) -> Result<[S3VoidPlacement; S3_SLOT_COUNT], CarrierError> {
    validate_carrier_material(CarrierModality::S3AirCode, profile)?;
    config.validate()?;
    let packet = encode_anchor_for_carrier(anchor, CarrierModality::S3AirCode)?;

    let min_pitch_sq = config.min_center_pitch_mm * config.min_center_pitch_mm;
    for (i, slot) in slots.iter().enumerate() {
        validate_candidate_geometry(slot, config)?;
        for other in &slots[(i + 1)..] {
            let dx = slot.x_mm - other.x_mm;
            let dy = slot.y_mm - other.y_mm;
            if dx * dx + dy * dy < min_pitch_sq {
                return Err(CarrierError::GeometryOutOfBounds);
            }
        }
    }

    let mut placements = [S3VoidPlacement {
        slot_index: 0,
        x_mm: 0.0,
        y_mm: 0.0,
        skin_depth_mm: 0.0,
        cavity_diameter_mm: 0.0,
        bit: false,
    }; S3_SLOT_COUNT];

    for (idx, dst) in placements.iter_mut().enumerate() {
        let bit = packet_bit(&packet, idx / 8, idx % 8);
        let slot = slots[idx];
        *dst = S3VoidPlacement {
            slot_index: idx as u16,
            x_mm: slot.x_mm,
            y_mm: slot.y_mm,
            skin_depth_mm: if bit { config.skin_depth_mm } else { 0.0 },
            cavity_diameter_mm: if bit { config.cavity_diameter_mm } else { 0.0 },
            bit,
        };
    }
    Ok(placements)
}

/// Simulate calibrated Beer-Lambert NIR transillumination contrast (`0.0` solid -> `~1.0` void)
/// across all 512 subsurface placements.
pub fn simulate_aircode_nir_contrast(
    placements: &[S3VoidPlacement; S3_SLOT_COUNT],
    profile: &MaterialOpticalProfile,
    absorption_per_mm: f32,
    reference_wall_mm: f32,
) -> Result<[f32; S3_SLOT_COUNT], CarrierError> {
    validate_carrier_material(CarrierModality::S3AirCode, profile)?;
    if !absorption_per_mm.is_finite()
        || absorption_per_mm <= 0.0
        || !reference_wall_mm.is_finite()
        || reference_wall_mm < S3_MAX_CAVITY_DIAMETER_MM
    {
        return Err(CarrierError::CalibrationError);
    }

    let bg_trans = profile.transmittance_nir * exp_f32(-absorption_per_mm * reference_wall_mm);
    let mut ref_diam = 0.75f32;
    for p in placements {
        if p.bit && p.cavity_diameter_mm > 0.0 {
            ref_diam = p.cavity_diameter_mm;
            break;
        }
    }
    let ref_void_trans =
        profile.transmittance_nir * exp_f32(-absorption_per_mm * (reference_wall_mm - ref_diam));
    let span = ref_void_trans - bg_trans;
    if !span.is_finite() || span <= 1e-7 {
        return Err(CarrierError::CalibrationError);
    }

    let mut out = [0.0f32; S3_SLOT_COUNT];
    for (dst, p) in out.iter_mut().zip(placements.iter()) {
        let d = if p.bit { p.cavity_diameter_mm } else { 0.0 };
        let measured =
            profile.transmittance_nir * exp_f32(-absorption_per_mm * (reference_wall_mm - d));
        *dst = (measured - bg_trans) / span;
    }
    Ok(out)
}

/// Decode normalized NIR transillumination observations (`None` or deadband values become `RS(64,32)` erasures).
pub fn decode_aircode_nir(
    nir_contrast: &[Option<f32>; S3_SLOT_COUNT],
    config: &S3AirCodeConfig,
) -> Result<S3DecodeReport, CarrierError> {
    config.validate()?;
    let mut bits = [None; S3_SLOT_COUNT];
    for (dst, &obs) in bits.iter_mut().zip(nir_contrast.iter()) {
        if let Some(val) = obs
            && val.is_finite()
            && abs_f32(val - config.nir_threshold) >= config.erasure_deadband
        {
            *dst = Some(val > config.nir_threshold);
        }
    }
    let (anchor, erased_symbols) = decode_bits_with_erasures(&bits, CarrierModality::S3AirCode)?;
    Ok(S3DecodeReport {
        anchor,
        erased_symbols,
    })
}

/// Decode direct subsurface tomography / void placement observations with erasure tolerance.
pub fn decode_aircode_voids(
    placements: &[Option<S3VoidPlacement>; S3_SLOT_COUNT],
    config: &S3AirCodeConfig,
) -> Result<S3DecodeReport, CarrierError> {
    config.validate()?;
    let mut bits = [None; S3_SLOT_COUNT];
    for (dst, obs) in bits.iter_mut().zip(placements.iter()) {
        if let Some(p) = obs {
            if p.bit {
                let valid_geom = (S3_MIN_CAVITY_DIAMETER_MM..=S3_MAX_CAVITY_DIAMETER_MM)
                    .contains(&p.cavity_diameter_mm)
                    && (S3_MIN_SKIN_DEPTH_MM..=S3_MAX_SKIN_DEPTH_MM).contains(&p.skin_depth_mm);
                if valid_geom {
                    *dst = Some(true);
                }
            } else {
                *dst = Some(false);
            }
        }
    }
    let (anchor, erased_symbols) = decode_bits_with_erasures(&bits, CarrierModality::S3AirCode)?;
    Ok(S3DecodeReport {
        anchor,
        erased_symbols,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ANCHOR: CreationTreeAnchor = CreationTreeAnchor {
        carrier: S3_CARRIER_ID,
        digest_128: [0x5A; 16],
        bom_slot: 412,
        governance_flags: 0x07,
    };

    fn make_grid_slots() -> [S3SlotCandidate; S3_SLOT_COUNT] {
        core::array::from_fn(|i| S3SlotCandidate {
            x_mm: ((i % 32) as f32) * 2.0,
            y_mm: ((i / 32) as f32) * 2.0,
            wall_thickness_mm: 2.5,
            vm_yield_permille: 45,
            protected: false,
        })
    }

    #[test]
    fn round_trips_nir_and_void_tomography_with_erasures_and_errors() {
        let cfg = S3AirCodeConfig::default();
        let slots = make_grid_slots();
        let placements = encode_aircode(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::NATURAL_PLA_FFF,
            &cfg,
            &slots,
        )
        .unwrap();

        // Direct tomography decode with 20 erased bytes (160 slots) + 5 flipped bytes.
        let mut obs_voids = placements.map(Some);
        for slot in &mut obs_voids[..160] {
            *slot = None;
        }
        for byte_idx in 20..25 {
            let slot_idx = byte_idx * 8;
            if let Some(ref mut p) = obs_voids[slot_idx] {
                p.bit = !p.bit;
                p.cavity_diameter_mm = if p.bit { cfg.cavity_diameter_mm } else { 0.0 };
                p.skin_depth_mm = if p.bit { cfg.skin_depth_mm } else { 0.0 };
            }
        }
        let report = decode_aircode_voids(&obs_voids, &cfg).unwrap();
        assert_eq!(report.anchor, SAMPLE_ANCHOR);
        assert_eq!(report.erased_symbols, 20);

        // Simulated NIR transillumination decode with deadband ambiguities and occlusions.
        let nir = simulate_aircode_nir_contrast(
            &placements,
            &MaterialOpticalProfile::CLEAR_SLA,
            1.2,
            2.5,
        )
        .unwrap();
        let mut obs_nir = nir.map(Some);
        for slot in &mut obs_nir[0..96] {
            *slot = None; // 12 occluded bytes
        }
        for slot in &mut obs_nir[96..136] {
            *slot = Some(0.51); // Inside deadband [0.40, 0.60] -> treated as 5 erased bytes
        }
        let nir_report = decode_aircode_nir(&obs_nir, &cfg).unwrap();
        assert_eq!(nir_report.anchor, SAMPLE_ANCHOR);
        assert_eq!(nir_report.erased_symbols, 17);
    }

    #[test]
    fn fails_closed_on_carbon_black_femc_stress_protected_datum_and_geometry() {
        let cfg = S3AirCodeConfig::default();
        let slots = make_grid_slots();

        // 1. Carbon-black polymer must fail closed.
        assert_eq!(
            encode_aircode(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                &cfg,
                &slots,
            ),
            Err(CarrierError::OpaqueCarbonBlackRejected)
        );

        // 2. FEMC >= 250 permille must fail closed.
        let mut high_stress = slots;
        high_stress[17].vm_yield_permille = 250;
        assert_eq!(
            encode_aircode(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CLEAR_SLA,
                &cfg,
                &high_stress,
            ),
            Err(CarrierError::FemcStressLimitExceeded {
                vm_yield_permille: 250,
                limit_permille: 250,
            })
        );

        // 3. Protected face datum must fail closed.
        let mut protected_slots = slots;
        protected_slots[511].protected = true;
        assert_eq!(
            encode_aircode(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CLEAR_SLA,
                &cfg,
                &protected_slots,
            ),
            Err(CarrierError::ProtectedDatumViolation)
        );

        // 4. Out-of-bounds cavity diameter / skin depth must fail closed.
        let bad_diam = S3AirCodeConfig {
            cavity_diameter_mm: 1.05,
            ..cfg
        };
        assert_eq!(
            encode_aircode(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CLEAR_SLA,
                &bad_diam,
                &slots,
            ),
            Err(CarrierError::GeometryOutOfBounds)
        );
        let bad_depth = S3AirCodeConfig {
            skin_depth_mm: 0.55,
            ..cfg
        };
        assert_eq!(
            encode_aircode(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CLEAR_SLA,
                &bad_depth,
                &slots,
            ),
            Err(CarrierError::GeometryOutOfBounds)
        );

        // 5. Wrong carrier ID fails closed.
        let wrong_carrier = CreationTreeAnchor {
            carrier: 4,
            ..SAMPLE_ANCHOR
        };
        assert_eq!(
            encode_aircode(
                wrong_carrier,
                &MaterialOpticalProfile::CLEAR_SLA,
                &cfg,
                &slots,
            ),
            Err(CarrierError::InvalidCarrierId {
                expected: 3,
                actual: 4,
            })
        );
    }

    #[test]
    fn selects_safe_slots_around_protected_and_high_stress_zones() {
        let cfg = S3AirCodeConfig::default();
        let mut pool = [S3SlotCandidate {
            x_mm: 0.0,
            y_mm: 0.0,
            wall_thickness_mm: 2.6,
            vm_yield_permille: 30,
            protected: false,
        }; 600];
        for (i, cand) in pool.iter_mut().enumerate() {
            cand.x_mm = ((i % 30) as f32) * 1.8;
            cand.y_mm = ((i / 30) as f32) * 1.8;
            if i < 40 {
                cand.protected = true;
            } else if i < 70 {
                cand.vm_yield_permille = 280;
            }
        }
        let selected = select_safe_aircode_slots(&pool, &cfg).unwrap();
        let placements = encode_aircode(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::NATURAL_PLA_FFF,
            &cfg,
            &selected,
        )
        .unwrap();
        let decoded = decode_aircode_voids(&placements.map(Some), &cfg).unwrap();
        assert_eq!(decoded.anchor, SAMPLE_ANCHOR);
    }
}
