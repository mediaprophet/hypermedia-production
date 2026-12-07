//! `S5` Vibro-Acoustic TPMS Gyroid carrier (`carrier = 5`), `.qac` CQT modal compatible.
//!
//! Encodes the 512-bit Profile A `RS(64,32)` [`CreationTreeAnchor`] (`carrier = 5`)
//! as a mass-neutral `±3%` Gyroid strut thickness perturbation schedule across
//! `64` lattice zones, decoded from scale- and temperature-invariant eigenfrequency
//! ratios `(f_2/f_1 .. f_10/f_1)` (or `.qac` Constant-Q Transform spectral peak bins).
//! Residual modal frequency drift beyond tolerance flags structural delamination or cracks.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::math::{abs_f32, exp2_f32};
use super::{
    check_femc_stress, decode_bytes_with_erasures, encode_anchor_for_carrier, packet_bit,
    validate_carrier_material, CarrierError, CarrierModality, MaterialOpticalProfile,
};
use crate::{CreationTreeAnchor, CODEWORD_BYTES};

/// Numeric carrier identifier for `S5` TPMS vibro-acoustic eigenmodes.
pub const S5_CARRIER_ID: u8 = CarrierModality::S5TpmsAcoustic.id();
/// Maximum allowed relative Gyroid strut thickness perturbation (`±3%`).
pub const TPMS_MAX_PERTURBATION_FRAC: f32 = 0.03;
/// Number of eigenmodes tracked per Gyroid zone (`f_1` fundamental + `f_2..=f_10` overtones).
pub const TPMS_MODE_COUNT: usize = 10;
/// Number of scale/temperature-invariant frequency ratios `(f_2/f_1 .. f_10/f_1)`.
pub const TPMS_RATIO_COUNT: usize = TPMS_MODE_COUNT - 1;
/// Number of Gyroid acoustic probe cells matching the 64 `RS(64,32)` symbols.
pub const TPMS_CELL_COUNT: usize = CODEWORD_BYTES;

/// Canonical unperturbed TPMS Gyroid eigenmode ratios `(f_2/f_1 .. f_10/f_1)`.
pub const DEFAULT_GYROID_RATIOS: [f32; TPMS_RATIO_COUNT] =
    [1.58, 2.04, 2.41, 2.89, 3.16, 3.61, 4.02, 4.47, 4.91];

/// Configuration governing `S5` mass-neutral Gyroid perturbation and `.qac` CQT modal decode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TpmsQacConfig {
    /// Unperturbed nominal eigenfrequency ratios `(f_2/f_1 .. f_10/f_1)`.
    pub baseline_ratios: [f32; TPMS_RATIO_COUNT],
    /// Relative strut thickness perturbation magnitude (`(0.0, 0.03]`, default `0.025`).
    pub perturbation_frac: f32,
    /// Linearized modal ratio sensitivity `(df_k/f_k) / (dt/t)` (`0.2..=2.0`, default `1.0`).
    pub modal_sensitivity: f32,
    /// Maximum tolerated residual frequency-ratio drift (`0.008` = `0.8%` = `8,000 ppm`).
    pub residual_drift_tolerance_frac: f32,
    /// When `true` (default), any cell exceeding `residual_drift_tolerance_frac` fails closed with
    /// [`CarrierError::DelaminationOrCrackDetected`]. When `false`, localized anomalies degrade
    /// to `RS(64,32)` erasures while still reporting `structural_integrity_ok = false`.
    pub fail_on_delamination: bool,
}

impl Default for TpmsQacConfig {
    fn default() -> Self {
        Self {
            baseline_ratios: DEFAULT_GYROID_RATIOS,
            perturbation_frac: 0.025,
            modal_sensitivity: 1.0,
            residual_drift_tolerance_frac: 0.008,
            fail_on_delamination: true,
        }
    }
}

impl TpmsQacConfig {
    /// Validate baseline ratios, `±3%` perturbation bound, modal sensitivity, and residual tolerance.
    pub fn validate(&self) -> Result<(), CarrierError> {
        let mut prev = 1.0f32;
        for &r in &self.baseline_ratios {
            if !r.is_finite() || r <= prev {
                return Err(CarrierError::CalibrationError);
            }
            prev = r;
        }
        if !self.perturbation_frac.is_finite()
            || self.perturbation_frac <= 0.0
            || self.perturbation_frac > TPMS_MAX_PERTURBATION_FRAC
        {
            return Err(CarrierError::GeometryOutOfBounds);
        }
        if !self.modal_sensitivity.is_finite()
            || self.modal_sensitivity < 0.2
            || self.modal_sensitivity > 2.0
        {
            return Err(CarrierError::CalibrationError);
        }
        let max_valid_tol = self.perturbation_frac * self.modal_sensitivity * 0.5;
        if !self.residual_drift_tolerance_frac.is_finite()
            || self.residual_drift_tolerance_frac <= 0.0
            || self.residual_drift_tolerance_frac >= max_valid_tol
        {
            return Err(CarrierError::CalibrationError);
        }
        Ok(())
    }

    #[inline]
    const fn expected_ratio_shift(&self) -> f32 {
        self.perturbation_frac * self.modal_sensitivity
    }
}

/// Mass-neutral `±3%` strut schedule and expected eigenmode ratios for one Gyroid cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TpmsCellSchedule {
    pub cell_index: u8,
    /// Thickness delta (`±perturbation_frac`) for the 8 primary data strut groups (`f_2..=f_9`).
    pub primary_strut_delta: [f32; 8],
    /// Complementary balancing strut delta (`-primary_strut_delta`) keeping net mass `== 0`.
    pub complementary_strut_delta: [f32; 8],
    /// Unperturbed `f_10/f_1` sentinel strut delta (`0.0`).
    pub sentinel_strut_delta: f32,
    /// Target scale- and temperature-invariant ratios `(f_2/f_1 .. f_10/f_1)`.
    pub expected_ratios: [f32; TPMS_RATIO_COUNT],
}

/// Complete 64-cell TPMS Gyroid modulation schedule encoding one `CreationTreeAnchor` (`carrier = 5`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TpmsGyroidSchedule {
    pub config: TpmsQacConfig,
    pub cells: [TpmsCellSchedule; TPMS_CELL_COUNT],
    /// Sum of all strut thickness perturbations across all cells (verified `0.0`).
    pub net_mass_delta_frac: f32,
}

/// Decoded `S5` TPMS modal report including delamination/crack structural telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TpmsDecodeReport {
    pub anchor: CreationTreeAnchor,
    pub erased_symbols: usize,
    pub anomalous_cells: usize,
    pub max_residual_ppm: u32,
    pub structural_integrity_ok: bool,
}

/// Verify that every strut perturbation in `schedule` stays within `±3%` and sums to zero net mass change.
pub fn verify_tpms_mass_neutrality(schedule: &TpmsGyroidSchedule) -> bool {
    let mut sum = 0.0f32;
    for cell in &schedule.cells {
        for (&pos, &neg) in cell
            .primary_strut_delta
            .iter()
            .zip(cell.complementary_strut_delta.iter())
        {
            if abs_f32(pos) > TPMS_MAX_PERTURBATION_FRAC + 1e-6
                || abs_f32(neg) > TPMS_MAX_PERTURBATION_FRAC + 1e-6
            {
                return false;
            }
            sum += pos + neg;
        }
        sum += cell.sentinel_strut_delta;
    }
    abs_f32(sum) < 1e-5
}

/// Encode a `CreationTreeAnchor` (`carrier = 5`) into a mass-neutral `±3%` TPMS Gyroid strut schedule.
///
/// Validates internal lattice presence via [`validate_carrier_material`], `ProtectedFaceMask`
/// exclusion, and FEMC yield stress (`< 250` permille) across all 64 Gyroid cells.
pub fn encode_tpms_gyroid(
    anchor: CreationTreeAnchor,
    profile: &MaterialOpticalProfile,
    config: TpmsQacConfig,
    cell_vm_yield_permille: &[u16; TPMS_CELL_COUNT],
    protected_cells: &[bool; TPMS_CELL_COUNT],
) -> Result<TpmsGyroidSchedule, CarrierError> {
    validate_carrier_material(CarrierModality::S5TpmsAcoustic, profile)?;
    config.validate()?;
    for (&stress, &is_protected) in cell_vm_yield_permille.iter().zip(protected_cells.iter()) {
        if is_protected {
            return Err(CarrierError::ProtectedDatumViolation);
        }
        check_femc_stress(stress)?;
    }

    let packet = encode_anchor_for_carrier(anchor, CarrierModality::S5TpmsAcoustic)?;
    let shift = config.expected_ratio_shift();
    let mut cells = [TpmsCellSchedule {
        cell_index: 0,
        primary_strut_delta: [0.0; 8],
        complementary_strut_delta: [0.0; 8],
        sentinel_strut_delta: 0.0,
        expected_ratios: [0.0; TPMS_RATIO_COUNT],
    }; TPMS_CELL_COUNT];

    let mut net_mass_delta_frac = 0.0f32;
    for (cell_idx, dst) in cells.iter_mut().enumerate() {
        let mut primary = [0.0f32; 8];
        let mut comp = [0.0f32; 8];
        let mut ratios = [0.0f32; TPMS_RATIO_COUNT];
        for bit_idx in 0..8 {
            let sign = if packet_bit(&packet, cell_idx, bit_idx) {
                1.0
            } else {
                -1.0
            };
            primary[bit_idx] = sign * config.perturbation_frac;
            comp[bit_idx] = -primary[bit_idx];
            ratios[bit_idx] = config.baseline_ratios[bit_idx] * (1.0 + sign * shift);
            net_mass_delta_frac += primary[bit_idx] + comp[bit_idx];
        }
        ratios[8] = config.baseline_ratios[8]; // Unperturbed f_10 / f_1 structural sentinel.
        *dst = TpmsCellSchedule {
            cell_index: cell_idx as u8,
            primary_strut_delta: primary,
            complementary_strut_delta: comp,
            sentinel_strut_delta: 0.0,
            expected_ratios: ratios,
        };
    }

    Ok(TpmsGyroidSchedule {
        config,
        cells,
        net_mass_delta_frac,
    })
}

/// Simulate physical tap/ultrasonic eigenfrequencies `[f_1..=f_10]` (Hz) under arbitrary
/// isotropic scale and thermal modulus scaling (`scale_and_temp_factor`).
pub fn simulate_tpms_eigenfrequencies(
    schedule: &TpmsGyroidSchedule,
    base_f1_hz: f32,
    scale_and_temp_factor: f32,
) -> Result<[[f32; TPMS_MODE_COUNT]; TPMS_CELL_COUNT], CarrierError> {
    if !base_f1_hz.is_finite()
        || base_f1_hz <= 0.0
        || !scale_and_temp_factor.is_finite()
        || scale_and_temp_factor <= 0.0
    {
        return Err(CarrierError::CalibrationError);
    }
    let f1 = base_f1_hz * scale_and_temp_factor;
    let mut out = [[0.0f32; TPMS_MODE_COUNT]; TPMS_CELL_COUNT];
    for (dst, cell) in out.iter_mut().zip(schedule.cells.iter()) {
        dst[0] = f1;
        for (m, &ratio) in cell.expected_ratios.iter().enumerate() {
            dst[m + 1] = f1 * ratio;
        }
    }
    Ok(out)
}

/// Decode scale- and temperature-invariant eigenfrequency ratios `(f_2/f_1 .. f_10/f_1)` directly.
pub fn decode_tpms_ratios(
    observed_ratios: &[Option<[f32; TPMS_RATIO_COUNT]>; TPMS_CELL_COUNT],
    config: &TpmsQacConfig,
) -> Result<TpmsDecodeReport, CarrierError> {
    config.validate()?;
    let target_shift = config.expected_ratio_shift();
    let tol = config.residual_drift_tolerance_frac;
    let tolerance_ppm = (tol * 1_000_000.0) as u32;

    let mut packet = [None; CODEWORD_BYTES];
    let mut anomalous_cells = 0usize;
    let mut max_residual = 0.0f32;

    for (cell_idx, obs) in observed_ratios.iter().enumerate() {
        let Some(ratios) = obs else {
            continue;
        };
        if ratios.iter().any(|r| !r.is_finite() || *r <= 0.0) {
            continue;
        }

        let sentinel_base = config.baseline_ratios[8];
        let mut cell_max_res = abs_f32(ratios[8] - sentinel_base) / sentinel_base;
        let mut byte_val = 0u8;

        for m in 0..8 {
            let base = config.baseline_ratios[m];
            let rel_shift = (ratios[m] - base) / base;
            let bit = rel_shift >= 0.0;
            let expected = if bit { target_shift } else { -target_shift };
            let res = abs_f32(rel_shift - expected);
            if res > cell_max_res {
                cell_max_res = res;
            }
            byte_val = (byte_val << 1) | u8::from(bit);
        }

        if cell_max_res > max_residual {
            max_residual = cell_max_res;
        }
        if cell_max_res > tol {
            anomalous_cells += 1;
            continue;
        }
        packet[cell_idx] = Some(byte_val);
    }

    let max_residual_ppm = (max_residual * 1_000_000.0) as u32;
    if config.fail_on_delamination && anomalous_cells > 0 {
        return Err(CarrierError::DelaminationOrCrackDetected {
            max_residual_ppm,
            tolerance_ppm,
        });
    }

    match decode_bytes_with_erasures(&packet, CarrierModality::S5TpmsAcoustic) {
        Ok((anchor, erased_symbols)) => Ok(TpmsDecodeReport {
            anchor,
            erased_symbols,
            anomalous_cells,
            max_residual_ppm,
            structural_integrity_ok: anomalous_cells == 0,
        }),
        Err(err) => {
            if anomalous_cells > 0 {
                Err(CarrierError::DelaminationOrCrackDetected {
                    max_residual_ppm,
                    tolerance_ppm,
                })
            } else {
                Err(err)
            }
        }
    }
}

/// Decode raw acoustic modal frequencies `[f_1..=f_10]` (Hz, e.g. from `.qac` `ModalRecord`s).
pub fn decode_tpms_eigenmodes(
    observed_freqs_hz: &[Option<[f32; TPMS_MODE_COUNT]>; TPMS_CELL_COUNT],
    config: &TpmsQacConfig,
) -> Result<TpmsDecodeReport, CarrierError> {
    let mut ratios = [None; TPMS_CELL_COUNT];
    for (dst, obs) in ratios.iter_mut().zip(observed_freqs_hz.iter()) {
        if let Some(freqs) = obs {
            let f1 = freqs[0];
            if f1.is_finite() && f1 > 0.0 && freqs[1..].iter().all(|f| f.is_finite() && *f > 0.0)
            {
                let mut r = [0.0f32; TPMS_RATIO_COUNT];
                for m in 0..TPMS_RATIO_COUNT {
                    r[m] = freqs[m + 1] / f1;
                }
                *dst = Some(r);
            }
        }
    }
    decode_tpms_ratios(&ratios, config)
}

/// Decode `.qac` Constant-Q Transform (CQT) spectral peak bin positions `[b_1..=b_10]`
/// using `f_k / f_1 = 2^((b_k - b_1) / bins_per_octave)`.
pub fn decode_tpms_cqt_bins(
    observed_cqt_bins: &[Option<[f32; TPMS_MODE_COUNT]>; TPMS_CELL_COUNT],
    bins_per_octave: u16,
    config: &TpmsQacConfig,
) -> Result<TpmsDecodeReport, CarrierError> {
    if bins_per_octave == 0 {
        return Err(CarrierError::CalibrationError);
    }
    let inv_b = 1.0f32 / f32::from(bins_per_octave);
    let mut ratios = [None; TPMS_CELL_COUNT];
    for (dst, obs) in ratios.iter_mut().zip(observed_cqt_bins.iter()) {
        if let Some(bins) = obs {
            let b1 = bins[0];
            if b1.is_finite() && bins[1..].iter().all(|b| b.is_finite()) {
                let mut r = [0.0f32; TPMS_RATIO_COUNT];
                for m in 0..TPMS_RATIO_COUNT {
                    r[m] = exp2_f32((bins[m + 1] - b1) * inv_b);
                }
                *dst = Some(r);
            }
        }
    }
    decode_tpms_ratios(&ratios, config)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    const SAMPLE_ANCHOR: CreationTreeAnchor = CreationTreeAnchor {
        carrier: S5_CARRIER_ID,
        digest_128: [0x91; 16],
        bom_slot: 77,
        governance_flags: 0x1A,
    };

    #[test]
    fn mass_neutral_and_scale_temperature_invariant_across_carbon_black_and_dmls() {
        let cfg = TpmsQacConfig::default();
        let stresses = [40u16; TPMS_CELL_COUNT];
        let protected = [false; TPMS_CELL_COUNT];

        for profile in [
            MaterialOpticalProfile::CARBON_BLACK_LATTICE_FFF,
            MaterialOpticalProfile::DMLS_METAL_LATTICE,
        ] {
            let schedule =
                encode_tpms_gyroid(SAMPLE_ANCHOR, &profile, cfg, &stresses, &protected).unwrap();
            assert!(verify_tpms_mass_neutrality(&schedule));
            assert!(abs_f32(schedule.net_mass_delta_frac) < 1e-5);

            // Simulate +45 C thermal softening (12% drop in resonant frequency) and 0.9x isotropic rescaling.
            let shifted_freqs =
                simulate_tpms_eigenfrequencies(&schedule, 1420.0, 0.88 * 0.9).unwrap();
            let mut obs = shifted_freqs.map(Some);
            // Erase 18 acoustic cells (e.g. damped contact probes).
            for slot in &mut obs[10..28] {
                *slot = None;
            }
            let report = decode_tpms_eigenmodes(&obs, &cfg).unwrap();
            assert_eq!(report.anchor, SAMPLE_ANCHOR);
            assert_eq!(report.erased_symbols, 18);
            assert_eq!(report.anomalous_cells, 0);
            assert!(report.structural_integrity_ok);
        }
    }

    #[test]
    fn decodes_from_qac_cqt_bins_invariant_to_frequency_shift() {
        let cfg = TpmsQacConfig::default();
        let stresses = [0u16; TPMS_CELL_COUNT];
        let protected = [false; TPMS_CELL_COUNT];
        let schedule = encode_tpms_gyroid(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::CARBON_BLACK_LATTICE_FFF,
            cfg,
            &stresses,
            &protected,
        )
        .unwrap();

        let bins_per_octave = 192u16;
        let f_min = 100.0f32;
        let freqs = simulate_tpms_eigenfrequencies(&schedule, 850.0, 1.15).unwrap();
        let mut cqt_bins = [None; TPMS_CELL_COUNT];
        for (dst, f_arr) in cqt_bins.iter_mut().zip(freqs.iter()) {
            let mut b = [0.0f32; TPMS_MODE_COUNT];
            for (k, &freq) in f_arr.iter().enumerate() {
                b[k] = f32::from(bins_per_octave) * (freq / f_min).log2();
            }
            *dst = Some(b);
        }

        let report = decode_tpms_cqt_bins(&cqt_bins, bins_per_octave, &cfg).unwrap();
        assert_eq!(report.anchor, SAMPLE_ANCHOR);
        assert!(report.structural_integrity_ok);
    }

    #[test]
    fn detects_delamination_and_crack_drift_and_enforces_bounds() {
        let cfg = TpmsQacConfig::default();
        let stresses = [0u16; TPMS_CELL_COUNT];
        let protected = [false; TPMS_CELL_COUNT];
        let schedule = encode_tpms_gyroid(
            SAMPLE_ANCHOR,
            &MaterialOpticalProfile::CARBON_BLACK_LATTICE_FFF,
            cfg,
            &stresses,
            &protected,
        )
        .unwrap();
        let mut freqs = simulate_tpms_eigenfrequencies(&schedule, 1000.0, 1.0).unwrap();

        // Inject a delamination/crack shifting mode f_10 (and f_4) on 3 cells by +2.5% (> 0.8% tolerance).
        for cell in &mut freqs[4..7] {
            cell[9] *= 1.025;
            cell[3] *= 1.019;
        }
        let obs = freqs.map(Some);

        // Strict integrity mode (default) must fail closed with DelaminationOrCrackDetected.
        assert!(matches!(
            decode_tpms_eigenmodes(&obs, &cfg),
            Err(CarrierError::DelaminationOrCrackDetected { .. })
        ));

        // Erasure-tolerant diagnostic mode isolates the 3 cracked cells via RS(64,32) while flagging anomaly.
        let diag_cfg = TpmsQacConfig {
            fail_on_delamination: false,
            ..cfg
        };
        let report = decode_tpms_eigenmodes(&obs, &diag_cfg).unwrap();
        assert_eq!(report.anchor, SAMPLE_ANCHOR);
        assert_eq!(report.anomalous_cells, 3);
        assert!(!report.structural_integrity_ok);
        assert!(report.max_residual_ppm > 8000);

        // Reject missing internal lattice and >3% perturbation.
        assert_eq!(
            encode_tpms_gyroid(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_FFF,
                cfg,
                &stresses,
                &protected,
            ),
            Err(CarrierError::MissingInternalLattice)
        );
        let over_perturb = TpmsQacConfig {
            perturbation_frac: 0.031,
            ..cfg
        };
        assert_eq!(
            encode_tpms_gyroid(
                SAMPLE_ANCHOR,
                &MaterialOpticalProfile::CARBON_BLACK_LATTICE_FFF,
                over_perturb,
                &stresses,
                &protected,
            ),
            Err(CarrierError::GeometryOutOfBounds)
        );
    }
}
