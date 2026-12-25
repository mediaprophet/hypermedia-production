# `crates/provenance-stego-physical`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Material-gated physical 3D carrier selection and `S3`–`S6` encoding/decoding.

Covers:
- [`s3_aircode`]: Subsurface NIR-transmissive dielectric voids (`carrier = 3`)
- [`s4_sundial_brdf`]: Differential Maker's Sundial Crest & BRDF micro-facets (`carrier = 4`)
- [`s5_tpms_qac`]: Mass-neutral `±3%` TPMS Gyroid eigenmode ratios for `.qac` CQT (`carrier = 5`)
- [`s6_chipless_rf`]: Multi-notch `20%` vs `100%` infill dielectric permittivity slots (`carrier = 6`)

Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl AnchorMode::from_nibble` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:33` | - | Decode a 4-bit mode nibble fail-closed. |
| `impl AnchorMode::to_nibble` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:45` | - | Encode this mode into its 4-bit wire discriminant (`1..=5`). |
| `crc16_ccitt` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:69` | - | Compute CRC-16/CCITT-FALSE (`poly = 0x1021`, `init = 0xFFFF`, MSB-first). |
| `bits_to_bytes` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:89` | - | Convert 112 MSB-first `{0, 1}` bits into 14 bytes (masking bit `0` LSB). |
| `bytes_to_bits` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:106` | - | Expand 14 bytes into 112 MSB-first `{0, 1}` bits. |
| `verify_crc16_bytes` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:122` | - | Verify only the trailing 16-bit CRC-16-CCITT over the first 12 bytes. |
| `impl Anchor92::new` | 3 | `crates/provenance-stego-physical/src/anchor_v2.rs:133` | - | Construct a validated [`Anchor92`], rejecting out-of-range 12-bit shard keys. |
| `impl Anchor92::from_digest_128_prefix` | 2 | `crates/provenance-stego-physical/src/anchor_v2.rs:151` | - | Construct a Profile B anchor sharing the exact 12-bit `shard_id` of a |
| `impl Anchor92::try_to_bytes` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:168` | - | Encode this anchor into the canonical 14-byte (112-bit) wire frame, |
| `impl Anchor92::to_bytes` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:177` | - | Encode this anchor into the 14-byte (112-bit) wire frame (masking `shard_id` |
| `impl Anchor92::to_bits` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:197` | - | Encode this anchor into 112 MSB-first `{0, 1}` bits. |
| `impl Anchor92::from_bytes` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:203` | - | Decode and fail-closed verify a 14-byte Profile B frame. |
| `impl Anchor92::from_bits` | 1 | `crates/provenance-stego-physical/src/anchor_v2.rs:229` | - | Decode and fail-closed verify a 112-bit `{0, 1}` slice. |
| `crc16_ccitt_matches_standard_check_vector` | 0 | `crates/provenance-stego-physical/src/anchor_v2.rs:249` | - |  |
| `round_trips_all_modes_bytes_and_bits` | 0 | `crates/provenance-stego-physical/src/anchor_v2.rs:255` | - |  |
| `fails_closed_on_crc_mismatch_invalid_mode_and_bad_shard` | 0 | `crates/provenance-stego-physical/src/anchor_v2.rs:279` | - |  |
| `impl MaterialOpticalProfile::validate` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:128` | - | Validate that transmittance fields are finite normalized fractions in `0.0..=1.0`. |
| `impl CarrierModality::id` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:156` | - | Numeric Profile A carrier identifier (`1..=6`). |
| `impl CarrierModality::from_id` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:161` | - | Decode a numeric carrier identifier (`1..=6`) fail-closed. |
| `impl From<AnchorError> for CarrierError::from` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:213` | - |  |
| `check_femc_stress` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:219` | - | Validate that a single slot's von Mises stress lies strictly below [`FEMC_MAX_YIELD_PERMILLE`] (`< 250`). |
| `check_femc_stress_slice` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:231` | - | Validate a non-empty slice of per-slot von Mises stresses against [`FEMC_MAX_YIELD_PERMILLE`]. |
| `validate_carrier_material` | 2 | `crates/provenance-stego-physical/src/carriers/mod.rs:249` | - | Validate whether `carrier` is physically admissible under `profile` fail-closed. |
| `select_carrier_for_material` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:314` | - | Deterministically select the highest-priority valid physical carrier for `profile`. |
| `encode_anchor_for_carrier` | 2 | `crates/provenance-stego-physical/src/carriers/mod.rs:336` | - |  |
| `packet_bit` | 3 | `crates/provenance-stego-physical/src/carriers/mod.rs:350` | - |  |
| `decode_bytes_with_erasures` | 2 | `crates/provenance-stego-physical/src/carriers/mod.rs:359` | - |  |
| `decode_bits_with_erasures` | 2 | `crates/provenance-stego-physical/src/carriers/mod.rs:375` | - |  |
| `abs_f32` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:403` | - |  |
| `sqrt_f32` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:408` | - |  |
| `exp2_f32` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:427` | - |  |
| `exp_f32` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:458` | - |  |
| `ln_f32` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:463` | - |  |
| `powf_f32` | 2 | `crates/provenance-stego-physical/src/carriers/mod.rs:493` | - |  |
| `round_f64` | 1 | `crates/provenance-stego-physical/src/carriers/mod.rs:511` | - |  |
| `carbon_black_and_low_nir_reject_s3_fail_closed` | 0 | `crates/provenance-stego-physical/src/carriers/mod.rs:525` | - |  |
| `carrier_selection_routes_s2_s3_s4_s5_s6_deterministically` | 0 | `crates/provenance-stego-physical/src/carriers/mod.rs:565` | - |  |
| `carbon_black_lattice_rf_accepts_s2_s4_s5_s6_and_rejects_s3` | 0 | `crates/provenance-stego-physical/src/carriers/mod.rs:597` | - |  |
| `rejects_invalid_profiles_and_enforces_femc_yield_threshold` | 0 | `crates/provenance-stego-physical/src/carriers/mod.rs:628` | - |  |
| `no_std_math_helpers_are_accurate` | 0 | `crates/provenance-stego-physical/src/carriers/mod.rs:660` | - |  |
| `impl Default for S3AirCodeConfig::default` | 0 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:48` | - |  |
| `impl S3AirCodeConfig::validate` | 1 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:61` | - | Validate that cavity diameter, skin depth, pitch, and NIR decode thresholds lie within specification bounds. |
| `impl S3AirCodeConfig::min_wall_thickness_mm` | 1 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:92` | - | Minimum total local wall thickness (`skin_depth + cavity_diameter + back_wall`) required to keep a void subsurface. |
| `validate_candidate_geometry` | 2 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:135` | - |  |
| `select_safe_aircode_slots` | 2 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:155` | - | Filter an arbitrary caller slice of shell candidates down to `512` non-protected, |
| `encode_aircode` | 4 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:205` | - | Encode a `CreationTreeAnchor` (`carrier = 3`) into 512 subsurface `S3` AirCode placements. |
| `simulate_aircode_nir_contrast` | 4 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:253` | physics | Simulate calibrated Beer-Lambert NIR transillumination contrast (`0.0` solid -> `~1.0` void) |
| `decode_aircode_nir` | 2 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:294` | - | Decode normalized NIR transillumination observations (`None` or deadband values become `RS(64,32)` erasures). |
| `decode_aircode_voids` | 2 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:316` | - | Decode direct subsurface tomography / void placement observations with erasure tolerance. |
| `make_grid_slots` | 0 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:354` | - |  |
| `round_trips_nir_and_void_tomography_with_erasures_and_errors` | 0 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:365` | - |  |
| `fails_closed_on_carbon_black_femc_stress_protected_datum_and_geometry` | 0 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:414` | - |  |
| `selects_safe_slots_around_protected_and_high_stress_zones` | 0 | `crates/provenance-stego-physical/src/carriers/s3_aircode.rs:506` | - |  |
| `impl Default for SundialCrestConfig::default` | 0 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:62` | - |  |
| `impl SundialCrestConfig::validate` | 1 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:75` | - | Validate crest diameter, relief amplitude, BRDF micro-facet tilt angle, and decoder tolerances. |
| `impl SundialPairSample::from_bit` | 3 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:121` | - |  |
| `track_sector_to_byte_bit` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:162` | - |  |
| `byte_bit_to_track_sector` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:171` | - |  |
| `orient_ring64` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:180` | - | Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a 64-sector ring. |
| `deorient_ring64` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:198` | - | Invert a `D_4` orientation on a 64-sector ring (`deorient_ring64(orient_ring64(r, o), o) == r`). |
| `orient_sundial_readout` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:216` | - | Apply forward `D_4` rotation/mirror transform to a [`SundialCrestReadout`]. |
| `deorient_sundial_readout` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:232` | - | Invert a `D_4` rotation/mirror transform on a [`SundialCrestReadout`]. |
| `approx_cos` | 1 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:248` | - |  |
| `impl SundialCrest::to_readout` | 1 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:262` | - | Convert the encoded crest directly into an unoriented differential readout. |
| `impl SundialCrest::simulate_biased_readout` | 6 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:281` | physics, 3d | Simulate camera/grazing-light observation under strong directional illumination bias |
| `encode_sundial_crest` | 5 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:320` | - | Encode a `CreationTreeAnchor` (`carrier = 4`) into an `S4` Maker's Sundial Crest. |
| `decode_sundial_crest` | 2 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:376` | - | Decode an `S4` Maker's Sundial Crest readout using differential adjacent-bin subtraction |
| `carbon_black_matte_and_all_8_d4_states_cancel_directional_lighting_bias` | 0 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:459` | 3d |  |
| `survives_concentric_gouge_and_brdf_disabled_mode` | 0 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:494` | - |  |
| `fails_closed_on_bounds_femc_protected_and_missing_sync` | 0 | `crates/provenance-stego-physical/src/carriers/s4_sundial_brdf.rs:528` | - |  |
| `impl Default for TpmsQacConfig::default` | 0 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:51` | - |  |
| `impl TpmsQacConfig::validate` | 1 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:64` | - | Validate baseline ratios, `±3%` perturbation bound, modal sensitivity, and residual tolerance. |
| `impl TpmsQacConfig::expected_ratio_shift` | 1 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:95` | - |  |
| `verify_tpms_mass_neutrality` | 1 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:134` | physics | Verify that every strut perturbation in `schedule` stays within `±3%` and sums to zero net mass change. |
| `encode_tpms_gyroid` | 5 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:158` | physics | Encode a `CreationTreeAnchor` (`carrier = 5`) into a mass-neutral `±3%` TPMS Gyroid strut schedule. |
| `simulate_tpms_eigenfrequencies` | 3 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:219` | physics | Simulate physical tap/ultrasonic eigenfrequencies `[f_1..=f_10]` (Hz) under arbitrary |
| `decode_tpms_ratios` | 2 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:243` | - | Decode scale- and temperature-invariant eigenfrequency ratios `(f_2/f_1 .. f_10/f_1)` directly. |
| `decode_tpms_eigenmodes` | 2 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:320` | - | Decode raw acoustic modal frequencies `[f_1..=f_10]` (Hz, e.g. from `.qac` `ModalRecord`s). |
| `decode_tpms_cqt_bins` | 3 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:342` | - | Decode `.qac` Constant-Q Transform (CQT) spectral peak bin positions `[b_1..=b_10]` |
| `mass_neutral_and_scale_temperature_invariant_across_carbon_black_and_dmls` | 0 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:381` | physics |  |
| `decodes_from_qac_cqt_bins_invariant_to_frequency_shift` | 0 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:412` | - |  |
| `detects_delamination_and_crack_drift_and_enforces_bounds` | 0 | `crates/provenance-stego-physical/src/carriers/s5_tpms_qac.rs:443` | - |  |
| `impl Default for ChiplessRfConfig::default` | 0 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:58` | - |  |
| `impl ChiplessRfConfig::validate` | 1 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:69` | - | Validate solid relative permittivity (`1.5..=25.0`) and erasure margin bounds. |
| `effective_permittivity_for_infill` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:112` | - | Compute effective relative permittivity via Lichtenecker dielectric mixing |
| `slot_center_freq_ghz` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:127` | - | Compute the nominal slot center frequency in GHz for `band_index` (`0..64`). |
| `zone_band_to_byte_bit` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:138` | - |  |
| `byte_bit_to_zone_band` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:147` | - |  |
| `encode_chipless_rf` | 5 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:159` | - | Encode a `CreationTreeAnchor` (`carrier = 6`) into 512 chipless RF dielectric permittivity slots. |
| `decode_chipless_rf_permittivity` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:221` | - | Decode `S6` chipless RF measurements expressed as effective relative permittivity (`epsilon_eff`). |
| `decode_chipless_rf_notch_shifts` | 2 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:264` | - | Decode `S6` chipless RF measurements expressed as resonant frequency-shift ratios (`1 / sqrt(epsilon_eff)`). |
| `round_trips_uwb_2_4_to_24_ghz_and_nfc_harmonics_on_carbon_black` | 0 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:321` | - |  |
| `survives_spatial_mud_shielding_and_narrowband_rf_interference` | 0 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:361` | - |  |
| `fails_closed_when_rf_inaccessible_or_femc_or_protected_violated` | 0 | `crates/provenance-stego-physical/src/carriers/s6_chipless_rf.rs:390` | - |  |
| `impl Rotation::inverse` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:37` | - | Return the inverse rotation (`R^{-1}`). |
| `impl Rotation::quarter_turns` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:47` | - | Number of 90-degree clockwise steps (`0..=3`). |
| `impl D4Orientation::index` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:109` | - | Canonical index `0..8` into [`Self::ALL`]. |
| `impl D4Detection::is_locked` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:144` | - | Returns `true` when the correlation margin strictly exceeds `min_margin` |
| `sanitize_sample` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:150` | - |  |
| `map_coord_forward` | 4 | `crates/provenance-stego-physical/src/dihedral_sync.rs:163` | - |  |
| `map_coord_inverse` | 4 | `crates/provenance-stego-physical/src/dihedral_sync.rs:177` | - |  |
| `orient_4x4` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:192` | - | Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `4x4` patch. |
| `deorient_4x4` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:204` | - | Invert a `D_4` orientation on a `4x4` patch (`deorient_4x4(orient_4x4(g, o), o) == g`). |
| `orient_16x16` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:216` | - | Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `16x16` codeword grid. |
| `deorient_16x16` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:228` | - | Invert a `D_4` orientation on a `16x16` codeword grid (`deorient_16x16(orient_16x16(g, o), o) == g`). |
| `orient_ring16` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:240` | - | Apply forward `D_4` orientation to a 16-chip azimuthal ring (`0..16` clockwise). |
| `deorient_ring16` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:255` | - | Invert a `D_4` orientation on a 16-chip azimuthal ring (`deorient_ring16(orient_ring16(r, o), o) == r`). |
| `u16_to_bits` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:270` | - |  |
| `bits_to_bipolar` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:281` | - |  |
| `pilot_4x4_bits` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:313` | - | Generate the canonical 16-chip `{0, 1}` pattern for a `4x4` pilot topology |
| `pilot_4x4_bipolar` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:332` | - | Generate the signed bipolar `{-1.0, +1.0}` reference pilot (`1 -> +1.0`, `0 -> -1.0`). |
| `pilot_ring16_bits` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:337` | - | Generate the canonical 16-chip `{0, 1}` ring pilot (`0xF9AD`) for a given `D_4` state. |
| `pilot_ring16_bipolar` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:342` | - | Generate the signed bipolar `{-1.0, +1.0}` ring pilot for a given `D_4` state. |
| `build_sign_table` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:347` | - | Precomputed sign table `(+1.0 / -1.0)` for all 8 `D_4` states of a given topology. |
| `correlate_single_pass` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:388` | - |  |
| `detect_4x4` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:419` | - | Detect all 8 `D_4` orientation/mirror states on a `4x4` pilot patch in a single |
| `detect_4x4_with` | 2 | `crates/provenance-stego-physical/src/dihedral_sync.rs:424` | - | Detect all 8 `D_4` orientation/mirror states using an explicit [`SyncTopology`]. |
| `detect_ring16` | 1 | `crates/provenance-stego-physical/src/dihedral_sync.rs:434` | numerics | Detect all 8 `D_4` orientation/mirror states on a 16-chip circular/linear |
| `hilbert_4x4_constant_matches_packed_0xf9ad` | 0 | `crates/provenance-stego-physical/src/dihedral_sync.rs:443` | - |  |
| `detects_all_8_d4_states_on_coset_4x4_hilbert_4x4_and_ring16` | 0 | `crates/provenance-stego-physical/src/dihedral_sync.rs:459` | - |  |
| `coset_4x4_is_dc_balanced_and_pairwise_orthogonal` | 0 | `crates/provenance-stego-physical/src/dihedral_sync.rs:485` | - |  |
| `deorient_4x4_16x16_and_ring16_invert_all_8_states` | 0 | `crates/provenance-stego-physical/src/dihedral_sync.rs:498` | - |  |
| `detects_under_40_percent_noise_and_erasures` | 0 | `crates/provenance-stego-physical/src/dihedral_sync.rs:515` | - |  |
| `impl TileCoord::new` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:32` | - | Construct a 2D tile coordinate from row and column indices. |
| `impl TileCoord::from_index` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:37` | numerics | Construct a tile coordinate from a linear tile index (`0..=u32::MAX`). |
| `impl TileCoord::seed` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:45` | - | Deterministic 32-bit avalanche seed for this tile. |
| `mix32` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:52` | - |  |
| `abs_f32` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:60` | - |  |
| `sanitize_llr` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:65` | - |  |
| `clamp_llr` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:80` | - |  |
| `f_minsum` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:91` | - |  |
| `slot_rule` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:115` | - |  |
| `encode_tile` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:154` | - | Encode one 64-symbol Luby/RaptorQ micro-block tile `{0, 1}` from a 256-bit |
| `encode_tile_bipolar` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:172` | - | Encode one 64-symbol micro-block tile directly into bipolar LLRs (`0 -> +1.0`, `1 -> -1.0`). |
| `impl Default for FountainAccumulator::default` | 0 | `crates/provenance-stego-physical/src/fountain_tile.rs:213` | - |  |
| `impl FountainAccumulator::new` | 0 | `crates/provenance-stego-physical/src/fountain_tile.rs:220` | - | Construct an empty zero-heap accumulator. |
| `impl FountainAccumulator::reset` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:230` | - | Clear all accumulated tile observations. |
| `impl FountainAccumulator::ingested_tiles` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:237` | - | Number of tiles ingested since initialization or [`Self::reset`]. |
| `impl FountainAccumulator::parity_count` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:242` | - | Number of active degree-2/3 parity constraints held in the fixed pool. |
| `impl FountainAccumulator::ingest_tile` | 3 | `crates/provenance-stego-physical/src/fountain_tile.rs:250` | - | Ingest a 64-symbol surviving tile of `f32` LLRs. |
| `impl FountainAccumulator::ingest_tile_f16` | 3 | `crates/provenance-stego-physical/src/fountain_tile.rs:275` | - | Ingest a 64-symbol surviving tile of IEEE-754 `f16` (`u16`) LLRs. |
| `impl FountainAccumulator::push_parity` | 2 | `crates/provenance-stego-physical/src/fountain_tile.rs:284` | - |  |
| `impl FountainAccumulator::finalize_llrs` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:307` | - | Run damped soft min-sum belief propagation over all ingested direct and |
| `impl FountainAccumulator::decode_anchor92` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:332` | - | Reconstruct the 256-slot soft LLR codeword and decode via `CA-Polar(256, 112) SCL-8`. |
| `impl XorShift64::next_u64` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:348` | - |  |
| `impl XorShift64::next_uniform` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:356` | - |  |
| `impl XorShift64::next_normal` | 1 | `crates/provenance-stego-physical/src/fountain_tile.rs:359` | 3d |  |
| `accumulator_is_compact_and_zero_heap` | 0 | `crates/provenance-stego-physical/src/fountain_tile.rs:367` | - |  |
| `recovers_anchor_when_only_45_percent_of_tiles_survive` | 0 | `crates/provenance-stego-physical/src/fountain_tile.rs:375` | - |  |
| `handles_partial_tile_erasures_and_reset` | 0 | `crates/provenance-stego-physical/src/fountain_tile.rs:439` | - |  |
| `crc8` | 1 | `crates/provenance-stego-physical/src/lib.rs:38` | - |  |
| `impl CreationTreeAnchor::shard_id` | 1 | `crates/provenance-stego-physical/src/lib.rs:52` | - | Return the top 12 bits of `self.digest_128` (`0..=4095`), matching the |
| `impl CreationTreeAnchor::to_bytes` | 1 | `crates/provenance-stego-physical/src/lib.rs:56` | - |  |
| `impl CreationTreeAnchor::from_bytes` | 1 | `crates/provenance-stego-physical/src/lib.rs:70` | - |  |
| `multiply` | 2 | `crates/provenance-stego-physical/src/lib.rs:96` | - |  |
| `inverse` | 1 | `crates/provenance-stego-physical/src/lib.rs:108` | - |  |
| `evaluate` | 2 | `crates/provenance-stego-physical/src/lib.rs:121` | - |  |
| `channel_slot` | 1 | `crates/provenance-stego-physical/src/lib.rs:128` | - |  |
| `encode_anchor` | 1 | `crates/provenance-stego-physical/src/lib.rs:133` | - | Encode the anchor in a 512-bit RS(64,32) block with fixed zero padding. |
| `decode_anchor` | 1 | `crates/provenance-stego-physical/src/lib.rs:146` | - | Decode a framed RS block. Missing or low-confidence symbols are erasures. |
| `decode_message` | 2 | `crates/provenance-stego-physical/src/lib.rs:166` | - |  |
| `recovers_184_bits_from_19_erasures_and_six_symbol_errors` | 0 | `crates/provenance-stego-physical/src/lib.rs:264` | - |  |
| `rejects_invalid_framing_and_excessive_erasures` | 0 | `crates/provenance-stego-physical/src/lib.rs:274` | - |  |
| `shared_12bit_shard_id_aligns_profile_a_and_profile_b` | 0 | `crates/provenance-stego-physical/src/lib.rs:288` | - |  |
| `end_to_end_dihedral_orient_scratch_and_decode` | 0 | `crates/provenance-stego-physical/src/lib.rs:308` | - |  |
| `build_info_mask` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:50` | - |  |
| `interleave_slot` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:65` | - | Compute the 2D `16x16` toroidal coprime-stride shear interleaver channel slot |
| `build_interleave_perm` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:76` | - |  |
| `build_deinterleave_perm` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:86` | - |  |
| `deinterleave_slot` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:103` | - | Map a Polar codeword bit index to its 2D interleaved channel index. |
| `interleave_bits` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:108` | numerics | Scatter 256 Polar codeword bits onto the `16x16` toroidal channel matrix. |
| `deinterleave_llrs` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:117` | - | Gather and sanitize 256 channel LLRs back into Polar codeword index order. |
| `impl From<AnchorV2Error> for PolarError::from` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:135` | - |  |
| `f16_to_f32` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:141` | - | Convert an IEEE-754 binary16 (`f16`) bit pattern into `f32` without external crates. |
| `f32_to_f16` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:171` | - | Convert an `f32` into IEEE-754 binary16 (`f16`) using round-to-nearest-ties-to-even. |
| `abs_f32` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:220` | - |  |
| `sanitize_llr` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:225` | - |  |
| `f_minsum` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:240` | - |  |
| `g_node` | 3 | `crates/provenance-stego-physical/src/polar_256.rs:252` | graph |  |
| `accumulate_llrs` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:259` | - | Sum multi-frame temporal `f32` LLRs in-place (clamping NaN to `0.0` erasure |
| `accumulate_llrs_f16` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:266` | - | Sum a temporal frame of IEEE-754 `f16` (`u16`) LLRs into an `f32` accumulator. |
| `encode_polar_256_uninterleaved` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:274` | - | Encode 112 information/CRC bits directly into 256 uninterleaved Polar codeword bits |
| `encode_polar_256` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:300` | - | Encode a 14-byte (`112`-bit) block through `CA-Polar(256, 112)` and the `16x16` |
| `encode_anchor92` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:312` | - | Encode a validated [`Anchor92`] directly into 256 2D-interleaved channel bits. |
| `impl Scl8Workspace::new` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:358` | - |  |
| `impl Scl8Workspace::get_write_slot` | 3 | `crates/provenance-stego-physical/src/polar_256.rs:382` | - |  |
| `impl Scl8Workspace::update_llrs` | 4 | `crates/provenance-stego-physical/src/polar_256.rs:398` | - |  |
| `impl Scl8Workspace::update_bits` | 4 | `crates/provenance-stego-physical/src/polar_256.rs:482` | - |  |
| `impl Scl8Workspace::leaf_llr` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:509` | - |  |
| `update_stage_slice` | 5 | `crates/provenance-stego-physical/src/polar_256.rs:515` | - |  |
| `run_scl8` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:528` | - |  |
| `decode_polar_256_scl8` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:631` | - | Decode 256 2D-interleaved soft `f32` LLRs using `CA-Polar(256, 112) SCL-8`, |
| `decode_polar_256_scl8_f16` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:638` | - | Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs using `CA-Polar(256, 112) SCL-8`. |
| `decode_anchor92_scl8` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:649` | - | Decode 256 2D-interleaved soft `f32` LLRs directly into a validated [`Anchor92`]. |
| `decode_anchor92_scl8_f16` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:656` | - | Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs into a validated [`Anchor92`]. |
| `impl XorShift64::next_u64` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:673` | - |  |
| `impl XorShift64::next_uniform` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:681` | - |  |
| `impl XorShift64::next_normal` | 1 | `crates/provenance-stego-physical/src/polar_256.rs:684` | 3d |  |
| `sample_anchor` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:691` | - |  |
| `to_bpsk_llrs` | 2 | `crates/provenance-stego-physical/src/polar_256.rs:711` | - |  |
| `reliability_sequence_and_interleaver_are_valid_bijections` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:720` | - |  |
| `scl8_stack_budget_is_under_8_kib_and_zero_heap` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:738` | - |  |
| `f16_exhaustive_non_nan_round_trip` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:752` | - |  |
| `decodes_clean_f32_f16_and_noisy_awgn_llrs` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:764` | - |  |
| `recovers_from_120_of_256_zeroed_scratches_contiguous_and_random` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:800` | - |  |
| `multi_frame_accumulate_llrs_recovers_heavy_noise` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:857` | - |  |
| `fails_closed_on_total_erasure_and_corrupted_crc` | 0 | `crates/provenance-stego-physical/src/polar_256.rs:891` | - |  |
