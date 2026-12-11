//! Material-gated physical 3D carrier selection and `S3`–`S6` encoding/decoding.
//!
//! Covers:
//! - [`s3_aircode`]: Subsurface NIR-transmissive dielectric voids (`carrier = 3`)
//! - [`s4_sundial_brdf`]: Differential Maker's Sundial Crest & BRDF micro-facets (`carrier = 4`)
//! - [`s5_tpms_qac`]: Mass-neutral `±3%` TPMS Gyroid eigenmode ratios for `.qac` CQT (`carrier = 5`)
//! - [`s6_chipless_rf`]: Multi-notch `20%` vs `100%` infill dielectric permittivity slots (`carrier = 6`)
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

pub mod s3_aircode;
pub mod s4_sundial_brdf;
pub mod s5_tpms_qac;
pub mod s6_chipless_rf;

use crate::{AnchorError, CODEWORD_BYTES, CreationTreeAnchor, decode_anchor, encode_anchor};

/// Maximum permitted von Mises stress (`25%` of material yield strength, in permille)
/// for any physical anchor slot (`sigma_vM < 0.25 * sigma_yield`).
pub const FEMC_MAX_YIELD_PERMILLE: u16 = 250;

/// Minimum required NIR transmittance (`0.15`) for subsurface [`CarrierModality::S3AirCode`] voids.
pub const S3_MIN_NIR_TRANSMITTANCE: f32 = 0.15;

/// Total channel bit count of one Profile A `RS(64,32)` codeword (`64 * 8 = 512`).
pub const ANCHOR_CODEWORD_BITS: usize = CODEWORD_BYTES * 8;

/// Primary fabrication process used to produce the physical part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FabricationProcess {
    Fff,
    Sla,
    Msla,
    Sls,
    Cnc,
    Dmls,
}

/// Physical, optical, and electromagnetic material properties derived from `.m64` / `.10d` profiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOpticalProfile {
    /// Visible-band transmittance (`0.0..=1.0`).
    pub transmittance_vis: f32,
    /// Near-infrared (850–940 nm) transmittance (`0.0..=1.0`).
    pub transmittance_nir: f32,
    /// True for carbon-black or heavily NIR-absorbing opaque polymers.
    pub is_carbon_black_opaque: bool,
    /// Fabrication process used for the part.
    pub process: FabricationProcess,
    /// True if the part geometry incorporates an internal TPMS/structural lattice.
    pub has_internal_lattice: bool,
    /// True if an RF probe (`2.4..=24.0 GHz` or NFC harmonics) can couple to the part.
    pub rf_accessible: bool,
}

impl MaterialOpticalProfile {
    /// Clear photopolymer SLA resin supporting subsurface `S3` AirCode voids.
    pub const CLEAR_SLA: Self = Self {
        transmittance_vis: 0.85,
        transmittance_nir: 0.88,
        is_carbon_black_opaque: false,
        process: FabricationProcess::Sla,
        has_internal_lattice: false,
        rf_accessible: true,
    };

    /// Natural unpigmented PLA FFF filament supporting subsurface `S3` AirCode voids.
    pub const NATURAL_PLA_FFF: Self = Self {
        transmittance_vis: 0.35,
        transmittance_nir: 0.72,
        is_carbon_black_opaque: false,
        process: FabricationProcess::Fff,
        has_internal_lattice: false,
        rf_accessible: true,
    };

    /// Opaque carbon-black FFF polymer (must reject `S3` fail-closed).
    pub const CARBON_BLACK_FFF: Self = Self {
        transmittance_vis: 0.0,
        transmittance_nir: 0.01,
        is_carbon_black_opaque: true,
        process: FabricationProcess::Fff,
        has_internal_lattice: false,
        rf_accessible: false,
    };

    /// Opaque carbon-black FFF polymer with an internal TPMS Gyroid lattice.
    pub const CARBON_BLACK_LATTICE_FFF: Self = Self {
        transmittance_vis: 0.0,
        transmittance_nir: 0.01,
        is_carbon_black_opaque: true,
        process: FabricationProcess::Fff,
        has_internal_lattice: true,
        rf_accessible: false,
    };

    /// Opaque carbon-black FFF polymer accessible to RF dielectric probing.
    pub const CARBON_BLACK_RF_FFF: Self = Self {
        transmittance_vis: 0.0,
        transmittance_nir: 0.01,
        is_carbon_black_opaque: true,
        process: FabricationProcess::Fff,
        has_internal_lattice: false,
        rf_accessible: true,
    };

    /// Matte-black SLA resin without internal lattice or RF clearance.
    pub const MATTE_BLACK_SLA: Self = Self {
        transmittance_vis: 0.0,
        transmittance_nir: 0.02,
        is_carbon_black_opaque: true,
        process: FabricationProcess::Sla,
        has_internal_lattice: false,
        rf_accessible: false,
    };

    /// DMLS sintered metal part with internal TPMS lattice.
    pub const DMLS_METAL_LATTICE: Self = Self {
        transmittance_vis: 0.0,
        transmittance_nir: 0.0,
        is_carbon_black_opaque: false,
        process: FabricationProcess::Dmls,
        has_internal_lattice: true,
        rf_accessible: false,
    };

    /// Validate that transmittance fields are finite normalized fractions in `0.0..=1.0`.
    pub const fn validate(&self) -> Result<(), CarrierError> {
        if !self.transmittance_vis.is_finite()
            || self.transmittance_vis < 0.0
            || self.transmittance_vis > 1.0
            || !self.transmittance_nir.is_finite()
            || self.transmittance_nir < 0.0
            || self.transmittance_nir > 1.0
        {
            return Err(CarrierError::InvalidMaterialProfile);
        }
        Ok(())
    }
}

/// Physical 3D provenance carrier modalities (`1..=6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CarrierModality {
    S1Sdfb = 1,
    S2LayerCode = 2,
    S3AirCode = 3,
    S4SundialBrdf = 4,
    S5TpmsAcoustic = 5,
    S6ChiplessRf = 6,
}

impl CarrierModality {
    /// Numeric Profile A carrier identifier (`1..=6`).
    pub const fn id(self) -> u8 {
        self as u8
    }

    /// Decode a numeric carrier identifier (`1..=6`) fail-closed.
    pub const fn from_id(id: u8) -> Result<Self, CarrierError> {
        match id {
            1 => Ok(Self::S1Sdfb),
            2 => Ok(Self::S2LayerCode),
            3 => Ok(Self::S3AirCode),
            4 => Ok(Self::S4SundialBrdf),
            5 => Ok(Self::S5TpmsAcoustic),
            6 => Ok(Self::S6ChiplessRf),
            _ => Err(CarrierError::InvalidCarrierId {
                expected: 1,
                actual: id,
            }),
        }
    }
}

/// Errors produced by carrier selection, material/FEMC gating, or carrier codecs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarrierError {
    InvalidMaterialProfile,
    OpaqueCarbonBlackRejected,
    InsufficientNirTransmittance,
    UnsupportedProcessForCarrier {
        carrier: CarrierModality,
        process: FabricationProcess,
    },
    MissingInternalLattice,
    RfInaccessible,
    FemcStressLimitExceeded {
        vm_yield_permille: u16,
        limit_permille: u16,
    },
    ProtectedDatumViolation,
    GeometryOutOfBounds,
    InsufficientSlots {
        provided: usize,
        required: usize,
    },
    InvalidCarrierId {
        expected: u8,
        actual: u8,
    },
    Anchor(AnchorError),
    SyncLockFailed,
    DelaminationOrCrackDetected {
        max_residual_ppm: u32,
        tolerance_ppm: u32,
    },
    CalibrationError,
}

impl From<AnchorError> for CarrierError {
    fn from(err: AnchorError) -> Self {
        Self::Anchor(err)
    }
}

/// Validate that a single slot's von Mises stress lies strictly below [`FEMC_MAX_YIELD_PERMILLE`] (`< 250`).
pub const fn check_femc_stress(vm_yield_permille: u16) -> Result<(), CarrierError> {
    if vm_yield_permille < FEMC_MAX_YIELD_PERMILLE {
        Ok(())
    } else {
        Err(CarrierError::FemcStressLimitExceeded {
            vm_yield_permille,
            limit_permille: FEMC_MAX_YIELD_PERMILLE,
        })
    }
}

/// Validate a non-empty slice of per-slot von Mises stresses against [`FEMC_MAX_YIELD_PERMILLE`].
pub fn check_femc_stress_slice(stress_permille: &[u16]) -> Result<(), CarrierError> {
    if stress_permille.is_empty() {
        return Err(CarrierError::InsufficientSlots {
            provided: 0,
            required: 1,
        });
    }
    for &stress in stress_permille {
        check_femc_stress(stress)?;
    }
    Ok(())
}

/// Validate whether `carrier` is physically admissible under `profile` fail-closed.
///
/// Crucially, [`CarrierModality::S3AirCode`] is deterministically rejected whenever
/// `profile.is_carbon_black_opaque || profile.transmittance_nir < 0.15` or when the
/// fabrication process cannot embed enclosed dielectric voids (`Cnc` / `Dmls`).
pub const fn validate_carrier_material(
    carrier: CarrierModality,
    profile: &MaterialOpticalProfile,
) -> Result<(), CarrierError> {
    if let Err(e) = profile.validate() {
        return Err(e);
    }
    match carrier {
        CarrierModality::S1Sdfb => Ok(()),
        CarrierModality::S2LayerCode => match profile.process {
            FabricationProcess::Fff
            | FabricationProcess::Sla
            | FabricationProcess::Msla
            | FabricationProcess::Sls => Ok(()),
            FabricationProcess::Cnc | FabricationProcess::Dmls => {
                Err(CarrierError::UnsupportedProcessForCarrier {
                    carrier,
                    process: profile.process,
                })
            }
        },
        CarrierModality::S3AirCode => {
            if profile.is_carbon_black_opaque {
                return Err(CarrierError::OpaqueCarbonBlackRejected);
            }
            if profile.transmittance_nir < S3_MIN_NIR_TRANSMITTANCE {
                return Err(CarrierError::InsufficientNirTransmittance);
            }
            match profile.process {
                FabricationProcess::Fff
                | FabricationProcess::Sla
                | FabricationProcess::Msla
                | FabricationProcess::Sls => Ok(()),
                FabricationProcess::Cnc | FabricationProcess::Dmls => {
                    Err(CarrierError::UnsupportedProcessForCarrier {
                        carrier,
                        process: profile.process,
                    })
                }
            }
        }
        CarrierModality::S4SundialBrdf => Ok(()),
        CarrierModality::S5TpmsAcoustic => {
            if profile.has_internal_lattice {
                Ok(())
            } else {
                Err(CarrierError::MissingInternalLattice)
            }
        }
        CarrierModality::S6ChiplessRf => {
            if profile.rf_accessible {
                Ok(())
            } else {
                Err(CarrierError::RfInaccessible)
            }
        }
    }
}

/// Deterministically select the highest-priority valid physical carrier for `profile`.
///
/// Rejects [`CarrierModality::S3AirCode`] on opaque/carbon-black polymers
/// (`is_carbon_black_opaque || transmittance_nir < 0.15`) and falls back across
/// `S5` (internal TPMS lattice), `S6` (chipless RF dielectric slots),
/// `S2` (FFF/additive directional LayerCode), and `S4` (Maker's Sundial Crest / BRDF).
pub const fn select_carrier_for_material(
    profile: &MaterialOpticalProfile,
) -> Result<CarrierModality, CarrierError> {
    if let Err(e) = profile.validate() {
        return Err(e);
    }
    if validate_carrier_material(CarrierModality::S3AirCode, profile).is_ok() {
        return Ok(CarrierModality::S3AirCode);
    }
    if profile.has_internal_lattice {
        return Ok(CarrierModality::S5TpmsAcoustic);
    }
    if profile.rf_accessible && !matches!(profile.process, FabricationProcess::Dmls) {
        return Ok(CarrierModality::S6ChiplessRf);
    }
    if matches!(profile.process, FabricationProcess::Fff) {
        return Ok(CarrierModality::S2LayerCode);
    }
    Ok(CarrierModality::S4SundialBrdf)
}

#[inline]
pub(crate) fn encode_anchor_for_carrier(
    anchor: CreationTreeAnchor,
    expected: CarrierModality,
) -> Result<[u8; CODEWORD_BYTES], CarrierError> {
    if anchor.carrier != expected.id() {
        return Err(CarrierError::InvalidCarrierId {
            expected: expected.id(),
            actual: anchor.carrier,
        });
    }
    Ok(encode_anchor(anchor)?)
}

#[inline]
pub(crate) const fn packet_bit(
    packet: &[u8; CODEWORD_BYTES],
    byte_idx: usize,
    bit_idx: usize,
) -> bool {
    ((packet[byte_idx] >> (7 - bit_idx)) & 1) != 0
}

#[inline]
pub(crate) fn decode_bytes_with_erasures(
    packet: &[Option<u8>; CODEWORD_BYTES],
    expected: CarrierModality,
) -> Result<(CreationTreeAnchor, usize), CarrierError> {
    let erased_symbols = packet.iter().filter(|s| s.is_none()).count();
    let anchor = decode_anchor(packet)?;
    if anchor.carrier != expected.id() {
        return Err(CarrierError::InvalidCarrierId {
            expected: expected.id(),
            actual: anchor.carrier,
        });
    }
    Ok((anchor, erased_symbols))
}

#[inline]
pub(crate) fn decode_bits_with_erasures(
    bits: &[Option<bool>; ANCHOR_CODEWORD_BITS],
    expected: CarrierModality,
) -> Result<(CreationTreeAnchor, usize), CarrierError> {
    let mut packet = [None; CODEWORD_BYTES];
    for (byte_idx, slot) in packet.iter_mut().enumerate() {
        let mut val = 0u8;
        let mut intact = true;
        for bit_idx in 0..8 {
            match bits[byte_idx * 8 + bit_idx] {
                Some(b) => val = (val << 1) | u8::from(b),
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
    decode_bytes_with_erasures(&packet, expected)
}

pub(crate) mod math {
    use core::f64::consts::LN_2;

    #[inline]
    pub(crate) const fn abs_f32(x: f32) -> f32 {
        f32::from_bits(x.to_bits() & 0x7FFF_FFFF)
    }

    #[inline]
    pub(crate) fn sqrt_f32(x: f32) -> f32 {
        if x < 0.0 || x.is_nan() {
            return f32::NAN;
        }
        if x == 0.0 {
            return 0.0;
        }
        if x.is_infinite() {
            return f32::INFINITY;
        }
        let xd = f64::from(x);
        let mut y = f64::from(f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5));
        for _ in 0..5 {
            y = 0.5 * (y + xd / y);
        }
        y as f32
    }

    #[inline]
    pub(crate) fn exp2_f32(x: f32) -> f32 {
        if !x.is_finite() {
            if x.is_nan() {
                return f32::NAN;
            }
            return if x.is_sign_negative() {
                0.0
            } else {
                f32::INFINITY
            };
        }
        if x >= 128.0 {
            return f32::INFINITY;
        }
        if x <= -150.0 {
            return 0.0;
        }
        let xd = f64::from(x);
        let n = round_f64(xd);
        let frac = xd - (n as f64);
        let u = frac * LN_2;
        let poly = 1.0
            + u * (1.0
                + u * (0.5
                    + u * (1.0 / 6.0
                        + u * (1.0 / 24.0 + u * (1.0 / 120.0 + u * (1.0 / 720.0 + u / 5040.0))))));
        let pow2_n = f64::from_bits(((1023i64 + n as i64) as u64) << 52);
        (poly * pow2_n) as f32
    }

    #[inline]
    pub(crate) fn exp_f32(x: f32) -> f32 {
        exp2_f32((f64::from(x) / LN_2) as f32)
    }

    #[inline]
    pub(crate) fn ln_f32(x: f32) -> f32 {
        if x.is_nan() || x < 0.0 {
            return f32::NAN;
        }
        if x == 0.0 {
            return f32::NEG_INFINITY;
        }
        if x.is_infinite() {
            return f32::INFINITY;
        }
        let xd = f64::from(x);
        let bits = xd.to_bits();
        let mut exp = ((bits >> 52) & 0x7FF) as i32 - 1023;
        let mant_bits = (bits & 0x000F_FFFF_FFFF_FFFF) | (1023u64 << 52);
        let mut m = f64::from_bits(mant_bits);
        if m > core::f64::consts::SQRT_2 {
            m *= 0.5;
            exp += 1;
        }
        let t = (m - 1.0) / (m + 1.0);
        let t2 = t * t;
        let ln_m = 2.0
            * t
            * (1.0
                + t2 * (1.0 / 3.0
                    + t2 * (1.0 / 5.0 + t2 * (1.0 / 7.0 + t2 * (1.0 / 9.0 + t2 / 11.0)))));
        (ln_m + f64::from(exp) * LN_2) as f32
    }

    #[inline]
    pub(crate) fn powf_f32(base: f32, exp: f32) -> f32 {
        if exp == 0.0 {
            return 1.0;
        }
        if base == 1.0 {
            return 1.0;
        }
        if base <= 0.0 {
            return if base == 0.0 && exp > 0.0 {
                0.0
            } else {
                f32::NAN
            };
        }
        exp_f32(exp * ln_f32(base))
    }

    #[inline]
    const fn round_f64(x: f64) -> i32 {
        if x >= 0.0 {
            (x + 0.5) as i32
        } else {
            (x - 0.5) as i32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carbon_black_and_low_nir_reject_s3_fail_closed() {
        let mut profile = MaterialOpticalProfile::CARBON_BLACK_FFF;
        assert_eq!(
            validate_carrier_material(CarrierModality::S3AirCode, &profile),
            Err(CarrierError::OpaqueCarbonBlackRejected)
        );

        // Even if NIR transmittance is overridden, carbon-black opacity still rejects S3.
        profile.transmittance_nir = 0.80;
        assert_eq!(
            validate_carrier_material(CarrierModality::S3AirCode, &profile),
            Err(CarrierError::OpaqueCarbonBlackRejected)
        );

        // Non-carbon-black polymer below the 0.15 NIR threshold also rejects S3.
        let low_nir = MaterialOpticalProfile {
            transmittance_vis: 0.05,
            transmittance_nir: 0.149,
            is_carbon_black_opaque: false,
            process: FabricationProcess::Sla,
            has_internal_lattice: false,
            rf_accessible: false,
        };
        assert_eq!(
            validate_carrier_material(CarrierModality::S3AirCode, &low_nir),
            Err(CarrierError::InsufficientNirTransmittance)
        );

        // Exactly at 0.15 NIR threshold without carbon-black opacity is allowed.
        let boundary_nir = MaterialOpticalProfile {
            transmittance_nir: S3_MIN_NIR_TRANSMITTANCE,
            ..low_nir
        };
        assert_eq!(
            validate_carrier_material(CarrierModality::S3AirCode, &boundary_nir),
            Ok(())
        );
    }

    #[test]
    fn carrier_selection_routes_s2_s3_s4_s5_s6_deterministically() {
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::CLEAR_SLA),
            Ok(CarrierModality::S3AirCode)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::NATURAL_PLA_FFF),
            Ok(CarrierModality::S3AirCode)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::CARBON_BLACK_FFF),
            Ok(CarrierModality::S2LayerCode)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::MATTE_BLACK_SLA),
            Ok(CarrierModality::S4SundialBrdf)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::CARBON_BLACK_LATTICE_FFF),
            Ok(CarrierModality::S5TpmsAcoustic)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::DMLS_METAL_LATTICE),
            Ok(CarrierModality::S5TpmsAcoustic)
        );
        assert_eq!(
            select_carrier_for_material(&MaterialOpticalProfile::CARBON_BLACK_RF_FFF),
            Ok(CarrierModality::S6ChiplessRf)
        );
    }

    #[test]
    fn carbon_black_lattice_rf_accepts_s2_s4_s5_s6_and_rejects_s3() {
        let cb_all = MaterialOpticalProfile {
            transmittance_vis: 0.0,
            transmittance_nir: 0.01,
            is_carbon_black_opaque: true,
            process: FabricationProcess::Fff,
            has_internal_lattice: true,
            rf_accessible: true,
        };
        assert!(validate_carrier_material(CarrierModality::S3AirCode, &cb_all).is_err());
        assert_eq!(
            validate_carrier_material(CarrierModality::S2LayerCode, &cb_all),
            Ok(())
        );
        assert_eq!(
            validate_carrier_material(CarrierModality::S4SundialBrdf, &cb_all),
            Ok(())
        );
        assert_eq!(
            validate_carrier_material(CarrierModality::S5TpmsAcoustic, &cb_all),
            Ok(())
        );
        assert_eq!(
            validate_carrier_material(CarrierModality::S6ChiplessRf, &cb_all),
            Ok(())
        );
        let chosen = select_carrier_for_material(&cb_all).unwrap();
        assert_ne!(chosen, CarrierModality::S3AirCode);
    }

    #[test]
    fn rejects_invalid_profiles_and_enforces_femc_yield_threshold() {
        let bad_nan = MaterialOpticalProfile {
            transmittance_nir: f32::NAN,
            ..MaterialOpticalProfile::CLEAR_SLA
        };
        assert_eq!(
            select_carrier_for_material(&bad_nan),
            Err(CarrierError::InvalidMaterialProfile)
        );
        let bad_neg = MaterialOpticalProfile {
            transmittance_vis: -0.01,
            ..MaterialOpticalProfile::CLEAR_SLA
        };
        assert_eq!(
            select_carrier_for_material(&bad_neg),
            Err(CarrierError::InvalidMaterialProfile)
        );

        assert_eq!(check_femc_stress(0), Ok(()));
        assert_eq!(check_femc_stress(249), Ok(()));
        assert_eq!(
            check_femc_stress(250),
            Err(CarrierError::FemcStressLimitExceeded {
                vm_yield_permille: 250,
                limit_permille: 250,
            })
        );
        assert!(check_femc_stress_slice(&[10, 120, 249]).is_ok());
        assert!(check_femc_stress_slice(&[10, 250, 20]).is_err());
    }

    #[test]
    fn no_std_math_helpers_are_accurate() {
        assert!((math::sqrt_f32(2.0) - core::f32::consts::SQRT_2).abs() < 1e-6);
        assert!((math::exp2_f32(3.5) - 11.313708).abs() < 1e-5);
        assert!((math::powf_f32(2.8, 0.2) - 1.2286615).abs() < 1e-5);
    }
}
