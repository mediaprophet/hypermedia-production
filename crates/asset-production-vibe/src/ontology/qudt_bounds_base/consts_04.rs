//! Base QUDT v3.5.3 bounds constants — consts_04.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::ParamQudtBoundsSpec;

pub(super) const VOL3_P14_737_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("host_c_export_mg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("soil_p_mg_kg", "http://qudt.org/vocab/unit/KiloGM", 0.1, 500.0),
];
pub(super) const VOL3_P14_738_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("e_acceptor_v", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.5),
    ParamQudtBoundsSpec::bounded_f64("e_donor_v", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.5),
];
pub(super) const VOL3_P14_739_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("producer_biomass", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e9),
    ParamQudtBoundsSpec::bounded_f64("herbivore_biomass", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e9),
];
pub(super) const VOL3_P14_740_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("phenology_mismatch_days", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 120.0),
    ParamQudtBoundsSpec::bounded_f64("bloom_window_days", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 180.0),
];
pub(super) const VOL3_P14_741_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("effective_pop_ne", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("generations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000.0),
];
pub(super) const VOL3_P14_742_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stand_age_yr", "http://qudt.org/vocab/unit/YR", 0.0, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("max_biomass_t_ha", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 2000.0),
];
pub(super) const VOL3_P14_743_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("biophony_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("anthrophony_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
];
pub(super) const VOL3_P14_744_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("leg_length_m", "http://qudt.org/vocab/unit/M", 0.05, 5.0),
    ParamQudtBoundsSpec::bounded_f64("step_height_m", "http://qudt.org/vocab/unit/M", 0.0, 20.0),
];
pub(super) const VOL3_P14_745_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hunger_drive", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ParamQudtBoundsSpec::bounded_f64("predator_threat", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_746_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("prior_mean", "http://qudt.org/vocab/unit/UNITLESS", -1.0e6, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("prior_var", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-6, 1.0e9),
];
pub(super) const VOL3_P14_747_BOUNDS: &[ParamQudtBoundsSpec] = &[ParamQudtBoundsSpec::bounded_f64("deterministic", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0)];
pub(super) const VOL3_P14_748_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hr_bpm", "http://qudt.org/vocab/unit/UNITLESS", 25.0, 240.0),
    ParamQudtBoundsSpec::bounded_f64("qt_ms", "http://qudt.org/vocab/unit/MilliSEC", 200.0, 700.0),
];
pub(super) const VOL3_P14_749_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("doppler_shift_hz", "http://qudt.org/vocab/unit/HZ", -50000.0, 50000.0),
    ParamQudtBoundsSpec::bounded_f64("probe_mhz", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 20.0),
];
pub(super) const VOL3_P14_750_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_css_mg_l", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 500.0),
    ParamQudtBoundsSpec::bounded_f64("clearance_l_hr", "http://qudt.org/vocab/unit/HR", 0.05, 100.0),
];
pub(super) const VOL3_P14_751_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("axial_load_n", "http://qudt.org/vocab/unit/N", 20.0, 5000.0),
    ParamQudtBoundsSpec::bounded_f64("socket_area_cm2", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 2000.0),
];
pub(super) const VOL3_P14_752_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_dose_gy", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 120.0),
    ParamQudtBoundsSpec::bounded_f64("tcd50_gy", "http://qudt.org/vocab/unit/UNITLESS", 5.0, 100.0),
];
pub(super) const VOL3_P14_753_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("baseline_mean", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("baseline_sd", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 5000.0),
];
pub(super) const VOL3_P14_754_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("severity_level", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5.0),
];
pub(super) const VOL3_P14_755_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("age_months", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 228.0),
    ParamQudtBoundsSpec::bounded_f64("weight_kg", "http://qudt.org/vocab/unit/KiloGM", 0.4, 150.0),
];
pub(super) const VOL3_P14_756_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("medication_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50.0),
    ParamQudtBoundsSpec::bounded_f64("acb_score", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
];
pub(super) const VOL3_P14_757_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("doorway_clear_mm", "http://qudt.org/vocab/unit/MilliM", 400.0, 2500.0),
    ParamQudtBoundsSpec::bounded_f64("ramp_rise_mm", "http://qudt.org/vocab/unit/MilliM", 0.0, 3000.0),
];
pub(super) const VOL3_P14_758_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("household_income_units", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e9),
    ParamQudtBoundsSpec::bounded_f64("eligibility_ceiling_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e9),
];
pub(super) const VOL3_P14_759_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("strata_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 7.0),
    ParamQudtBoundsSpec::bounded_f64("base_yield_t_ha", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100.0),
];
pub(super) const VOL3_P14_760_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pest_density", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("predator_density", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5000.0),
];
pub(super) const VOL3_P14_761_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("p_distance", "http://qudt.org/vocab/unit/UNITLESS", 0.0001, 0.74),
    ParamQudtBoundsSpec::bounded_f64("clock_rate_per_myr", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-6, 1.0),
];
pub(super) const VOL3_P14_762_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("centroid_size_a", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("centroid_size_b", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100000.0),
];
pub(super) const VOL3_P14_763_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("load_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.1, 200.0),
    ParamQudtBoundsSpec::bounded_f64("horiz_cm", "http://qudt.org/vocab/unit/CentiM", 15.0, 100.0),
];
pub(super) const VOL3_P14_764_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stature_p5_m", "http://qudt.org/vocab/unit/M", 0.80, 2.20),
    ParamQudtBoundsSpec::bounded_f64("stature_p95_m", "http://qudt.org/vocab/unit/M", 1.00, 2.50),
];
pub(super) const VOL3_P13_690_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("population", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("egress_lanes", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
];

