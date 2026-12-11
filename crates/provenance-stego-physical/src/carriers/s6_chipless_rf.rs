//! `S6` Chipless RF / Dielectric Permittivity Notch carrier (`carrier = 6`).
//!
//! Encodes the 512-bit Profile A `RS(64,32)` [`CreationTreeAnchor`] (`carrier = 6`)
//! using a multi-notch dielectric permittivity contrast schedule (`20%` vs `100%`
//! infill slots) across either UWB `2.4..=24.0 GHz` or `13.56 MHz` NFC harmonics,
//! arranged in `2-zone x 4-band` `RS(64,32)` byte blocks to tolerate both spatial
//! mud/foil shielding and narrowband RF interference erasures.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::math::{abs_f32, powf_f32, sqrt_f32};
use super::{
    CarrierError, CarrierModality, MaterialOpticalProfile, check_femc_stress,
    decode_bytes_with_erasures, encode_anchor_for_carrier, packet_bit, validate_carrier_material,
};
use crate::{CODEWORD_BYTES, CreationTreeAnchor};

/// Numeric carrier identifier for `S6` chipless RF dielectric cavity notches.
pub const S6_CARRIER_ID: u8 = CarrierModality::S6ChiplessRf.id();
/// Low-permittivity slot infill percentage (`20%`, bit `0`).
pub const S6_INFILL_LOW_PERCENT: u8 = 20;
/// High-permittivity solid slot infill percentage (`100%`, bit `1`).
pub const S6_INFILL_HIGH_PERCENT: u8 = 100;
/// Lower bound of the UWB chipless RF band in GHz (`2.4 GHz`).
pub const S6_UWB_MIN_GHZ: f32 = 2.4;
/// Upper bound of the UWB chipless RF band in GHz (`24.0 GHz`).
pub const S6_UWB_MAX_GHZ: f32 = 24.0;
/// Fundamental NFC carrier frequency in MHz (`13.56 MHz`).
pub const S6_NFC_FUNDAMENTAL_MHZ: f32 = 13.56;
/// Number of spatial cavity zones.
pub const S6_SPATIAL_ZONES: usize = 8;
/// Number of frequency notch channels per spatial zone.
pub const S6_FREQ_BANDS: usize = 64;
/// Total permittivity slots across all zones and frequency bands (`8 * 64 = 512`).
pub const S6_SLOT_COUNT: usize = S6_SPATIAL_ZONES * S6_FREQ_BANDS;

/// Frequency plan used by the multi-notch chipless RF dielectric array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RfBandPlan {
    /// 64 dielectric cavity notch bands spanning `2.4..=24.0 GHz`.
    Uwb24Ghz,
    /// 64 NFC harmonic channels (`k * 13.56 MHz`, `k = 1..=64`).
    NfcHarmonics,
}

/// Configuration for `S6` chipless RF dielectric permittivity contrast encoding and decoding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChiplessRfConfig {
    /// Selected RF frequency band plan (`2.4..=24.0 GHz` UWB or NFC harmonics).
    pub band_plan: RfBandPlan,
    /// Relative permittivity (`epsilon_r`) of the `100%` solid host polymer (e.g. `2.8` for PLA/PETG).
    pub solid_permittivity: f32,
    /// Fractional deadband around the permittivity/frequency midpoint classified as an erasure (`0.0..0.9`).
    pub erasure_margin_frac: f32,
}

impl Default for ChiplessRfConfig {
    fn default() -> Self {
        Self {
            band_plan: RfBandPlan::Uwb24Ghz,
            solid_permittivity: 2.8,
            erasure_margin_frac: 0.15,
        }
    }
}

impl ChiplessRfConfig {
    /// Validate solid relative permittivity (`1.5..=25.0`) and erasure margin bounds.
    pub const fn validate(&self) -> Result<(), CarrierError> {
        if !self.solid_permittivity.is_finite()
            || self.solid_permittivity < 1.5
            || self.solid_permittivity > 25.0
        {
            return Err(CarrierError::CalibrationError);
        }
        if !self.erasure_margin_frac.is_finite()
            || self.erasure_margin_frac < 0.0
            || self.erasure_margin_frac >= 0.9
        {
            return Err(CarrierError::CalibrationError);
        }
        Ok(())
    }
}

/// Emitted dielectric infill specification for one `S6` RF notch slot (`0..512`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RfNotchSlot {
    pub slot_index: u16,
    pub spatial_zone: u8,
    pub band_index: u8,
    /// Resonant design center frequency in GHz.
    pub center_freq_ghz: f32,
    /// Target fabrication infill percentage (`20` or `100`).
    pub infill_percent: u8,
    /// Lichtenecker effective relative permittivity (`epsilon_eff`).
    pub effective_permittivity: f32,
    /// Normalized resonant frequency shift ratio (`f_loaded / f_air = 1 / sqrt(epsilon_eff)`).
    pub resonant_shift_ratio: f32,
    pub bit: bool,
}

/// Decoded `S6` chipless RF result with `RS(64,32)` erasure telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RfDecodeReport {
    pub anchor: CreationTreeAnchor,
    pub erased_symbols: usize,
}

/// Compute effective relative permittivity via Lichtenecker dielectric mixing
/// (`epsilon_eff = epsilon_solid ^ (infill_percent / 100)`).
pub fn effective_permittivity_for_infill(
    solid_permittivity: f32,
    infill_percent: u8,
) -> Result<f32, CarrierError> {
    if !solid_permittivity.is_finite()
        || !(1.5..=25.0).contains(&solid_permittivity)
        || infill_percent > 100
    {
        return Err(CarrierError::CalibrationError);
    }
    let vol_frac = f32::from(infill_percent) * 0.01;
    Ok(powf_f32(solid_permittivity, vol_frac))
}

/// Compute the nominal slot center frequency in GHz for `band_index` (`0..64`).
pub fn slot_center_freq_ghz(band_plan: RfBandPlan, band_index: u8) -> f32 {
    let idx = f32::from(band_index.min((S6_FREQ_BANDS - 1) as u8));
    match band_plan {
        RfBandPlan::Uwb24Ghz => {
            S6_UWB_MIN_GHZ + idx * (S6_UWB_MAX_GHZ - S6_UWB_MIN_GHZ) / ((S6_FREQ_BANDS - 1) as f32)
        }
        RfBandPlan::NfcHarmonics => (idx + 1.0) * (S6_NFC_FUNDAMENTAL_MHZ * 0.001),
    }
}

#[inline]
const fn zone_band_to_byte_bit(zone: usize, band: usize) -> (usize, usize) {
    let zp = zone / 2;
    let fq = band / 4;
    let byte_idx = zp * 16 + fq;
    let bit_idx = (zone % 2) * 4 + (band % 4);
    (byte_idx, bit_idx)
}

#[inline]
const fn byte_bit_to_zone_band(byte_idx: usize, bit_idx: usize) -> (usize, usize) {
    let zp = byte_idx / 16;
    let fq = byte_idx % 16;
    let zone = zp * 2 + (bit_idx / 4);
    let band = fq * 4 + (bit_idx % 4);
    (zone, band)
}

/// Encode a `CreationTreeAnchor` (`carrier = 6`) into 512 chipless RF dielectric permittivity slots.
///
/// Validates RF accessibility via [`validate_carrier_material`], `ProtectedFaceMask` exclusion,
/// and FEMC yield stress (`< 250` permille) across all 512 slots.
pub fn encode_chipless_rf(
    anchor: CreationTreeAnchor,
    profile: &MaterialOpticalProfile,
    config: &ChiplessRfConfig,
    slot_vm_yield_permille: &[u16; S6_SLOT_COUNT],
    protected_slots: &[bool; S6_SLOT_COUNT],
) -> Result<[RfNotchSlot; S6_SLOT_COUNT], CarrierError> {
    validate_carrier_material(CarrierModality::S6ChiplessRf, profile)?;
    config.validate()?;
    for (&stress, &is_protected) in slot_vm_yield_permille.iter().zip(protected_slots.iter()) {
        if is_protected {
            return Err(CarrierError::ProtectedDatumViolation);
        }
        check_femc_stress(stress)?;
    }

    let packet = encode_anchor_for_carrier(anchor, CarrierModality::S6ChiplessRf)?;
    let eps_low =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_LOW_PERCENT)?;
    let eps_high =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_HIGH_PERCENT)?;
    let shift_low = 1.0 / sqrt_f32(eps_low);
    let shift_high = 1.0 / sqrt_f32(eps_high);

    let mut out = [RfNotchSlot {
        slot_index: 0,
        spatial_zone: 0,
        band_index: 0,
        center_freq_ghz: 0.0,
        infill_percent: S6_INFILL_LOW_PERCENT,
        effective_permittivity: eps_low,
        resonant_shift_ratio: shift_low,
        bit: false,
    }; S6_SLOT_COUNT];

    for zone in 0..S6_SPATIAL_ZONES {
        for band in 0..S6_FREQ_BANDS {
            let slot_index = zone * S6_FREQ_BANDS + band;
            let (byte_idx, bit_idx) = zone_band_to_byte_bit(zone, band);
            let bit = packet_bit(&packet, byte_idx, bit_idx);
            let (infill_percent, effective_permittivity, resonant_shift_ratio) = if bit {
                (S6_INFILL_HIGH_PERCENT, eps_high, shift_high)
            } else {
                (S6_INFILL_LOW_PERCENT, eps_low, shift_low)
            };
            out[slot_index] = RfNotchSlot {
                slot_index: slot_index as u16,
                spatial_zone: zone as u8,
                band_index: band as u8,
                center_freq_ghz: slot_center_freq_ghz(config.band_plan, band as u8),
                infill_percent,
                effective_permittivity,
                resonant_shift_ratio,
                bit,
            };
        }
    }

    Ok(out)
}

/// Decode `S6` chipless RF measurements expressed as effective relative permittivity (`epsilon_eff`).
pub fn decode_chipless_rf_permittivity(
    observed_eps: &[Option<f32>; S6_SLOT_COUNT],
    config: &ChiplessRfConfig,
) -> Result<RfDecodeReport, CarrierError> {
    config.validate()?;
    let eps_low =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_LOW_PERCENT)?;
    let eps_high =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_HIGH_PERCENT)?;
    let mid = 0.5 * (eps_low + eps_high);
    let deadband = 0.5 * (eps_high - eps_low) * config.erasure_margin_frac;

    let mut packet = [None; CODEWORD_BYTES];
    for (byte_idx, slot) in packet.iter_mut().enumerate() {
        let mut val = 0u8;
        let mut intact = true;
        for bit_idx in 0..8 {
            let (zone, band) = byte_bit_to_zone_band(byte_idx, bit_idx);
            let slot_idx = zone * S6_FREQ_BANDS + band;
            match observed_eps[slot_idx] {
                Some(eps) if eps.is_finite() && abs_f32(eps - mid) >= deadband => {
                    val = (val << 1) | u8::from(eps > mid);
                }
                _ => {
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
        decode_bytes_with_erasures(&packet, CarrierModality::S6ChiplessRf)?;
    Ok(RfDecodeReport {
        anchor,
        erased_symbols,
    })
}

/// Decode `S6` chipless RF measurements expressed as resonant frequency-shift ratios (`1 / sqrt(epsilon_eff)`).
pub fn decode_chipless_rf_notch_shifts(
    observed_shift_ratios: &[Option<f32>; S6_SLOT_COUNT],
    config: &ChiplessRfConfig,
) -> Result<RfDecodeReport, CarrierError> {
    config.validate()?;
    let eps_low =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_LOW_PERCENT)?;
    let eps_high =
        effective_permittivity_for_infill(config.solid_permittivity, S6_INFILL_HIGH_PERCENT)?;
    let shift_low = 1.0 / sqrt_f32(eps_low);
    let shift_high = 1.0 / sqrt_f32(eps_high);
    let mid = 0.5 * (shift_low + shift_high);
    let deadband = 0.5 * (shift_low - shift_high) * config.erasure_margin_frac;

    let mut packet = [None; CODEWORD_BYTES];
    for (byte_idx, slot) in packet.iter_mut().enumerate() {
        let mut val = 0u8;
        let mut intact = true;
        for bit_idx in 0..8 {
            let (zone, band) = byte_bit_to_zone_band(byte_idx, bit_idx);
            let slot_idx = zone * S6_FREQ_BANDS + band;
            match observed_shift_ratios[slot_idx] {
                // High permittivity (bit 1) produces a lower shift ratio (< mid).
                Some(r) if r.is_finite() && abs_f32(r - mid) >= deadband => {
                    val = (val << 1) | u8::from(r < mid);
                }
                _ => {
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
        decode_bytes_with_erasures(&packet, CarrierModality::S6ChiplessRf)?;
    Ok(RfDecodeReport {
        anchor,
        erased_symbols,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ANCHOR: CreationTreeAnchor = CreationTreeAnchor {
        carrier: S6_CARRIER_ID,
        digest_128: [0x3D; 16],
        bom_slot: 2048,
        governance_flags: 0x09,
    };

    #[test]
    fn round_trips_uwb_2_4_to_24_ghz_and_nfc_harmonics_on_carbon_black() {
        let stresses = [30u16; S6_SLOT_COUNT];
        let protected = [false; S6_SLOT_COUNT];

        for plan in [RfBandPlan::Uwb24Ghz, RfBandPlan::NfcHarmonics] {
            let cfg = ChiplessRfConfig {
                band_plan: plan,
                ..ChiplessRfConfig::default()
            };
            let slots = encode_chipless_rf(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_RF_FFF,
                &cfg,
                &stresses,
                &protected,
            )
            .unwrap();

            for s in &slots {
                assert!(s.infill_percent == 20 || s.infill_percent == 100);
                if plan == RfBandPlan::Uwb24Ghz {
                    assert!((S6_UWB_MIN_GHZ..=S6_UWB_MAX_GHZ).contains(&s.center_freq_ghz));
                } else {
                    assert!(s.center_freq_ghz >= 0.013 && s.center_freq_ghz <= 0.87);
                }
            }

            let eps_obs = slots.map(|s| Some(s.effective_permittivity));
            let r1 = decode_chipless_rf_permittivity(&eps_obs, &cfg).unwrap();
            assert_eq!(r1.anchor, SAMPLE_ANCHOR);
            assert_eq!(r1.erased_symbols, 0);

            let shift_obs = slots.map(|s| Some(s.resonant_shift_ratio));
            let r2 = decode_chipless_rf_notch_shifts(&shift_obs, &cfg).unwrap();
            assert_eq!(r2.anchor, SAMPLE_ANCHOR);
            assert_eq!(r2.erased_symbols, 0);
        }
    }

    #[test]
    fn survives_spatial_mud_shielding_and_narrowband_rf_interference() {
        let cfg = ChiplessRfConfig::default();
        let stresses = [0u16; S6_SLOT_COUNT];
        let protected = [false; S6_SLOT_COUNT];
        let slots = encode_chipless_rf(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::CARBON_BLACK_RF_FFF,
            &cfg,
            &stresses,
            &protected,
        )
        .unwrap();

        // 1. Wipe out 2 full spatial zones (zones 0 and 1 -> 16 erased RS bytes)
        //    plus 16 contiguous frequency bands across all remaining zones (4 freq quads * 3 zone-pairs = 12 more RS bytes = 28 total).
        let mut obs = slots.map(|s| Some(s.resonant_shift_ratio));
        for (i, slot) in obs.iter_mut().enumerate() {
            let zone = i / S6_FREQ_BANDS;
            let band = i % S6_FREQ_BANDS;
            if zone < 2 || (8..24).contains(&band) {
                *slot = None;
            }
        }
        let report = decode_chipless_rf_notch_shifts(&obs, &cfg).unwrap();
        assert_eq!(report.anchor, SAMPLE_ANCHOR);
        assert_eq!(report.erased_symbols, 28);
    }

    #[test]
    fn fails_closed_when_rf_inaccessible_or_femc_or_protected_violated() {
        let cfg = ChiplessRfConfig::default();
        let stresses = [0u16; S6_SLOT_COUNT];
        let protected = [false; S6_SLOT_COUNT];

        assert_eq!(
            encode_chipless_rf(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                &cfg,
                &stresses,
                &protected,
            ),
            Err(CarrierError::RfInaccessible)
        );

        let mut high_stress = stresses;
        high_stress[255] = 250;
        assert!(
            encode_chipless_rf(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_RF_FFF,
                &cfg,
                &high_stress,
                &protected,
            )
            .is_err()
        );

        let mut prot = protected;
        prot[3] = true;
        assert_eq!(
            encode_chipless_rf(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_RF_FFF,
                &cfg,
                &stresses,
                &prot,
            ),
            Err(CarrierError::ProtectedDatumViolation)
        );
    }
}
