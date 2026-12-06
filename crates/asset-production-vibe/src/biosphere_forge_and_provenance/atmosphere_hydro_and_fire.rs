//! Wave 4A morphisms #466–#470: Hydrometeor/Cryosphere, Orographic Wind & Canopy FSI,
//! Hydro-Capillary Intertidal & Dinoflagellate Wakes, Atmospheric Electricity/Aeolian/Halos,
//! and Australian Pyro-Botany, Serotiny & Pyrocumulus.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    emf_cell_to_value, f32_slice, f32_vec2, f32_vec3, opt_f32, opt_str, opt_usize, opt_vec2_f32,
    opt_vec3_f32, rec,
};
use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    eval_atmo_electro_field_cell, eval_atmo_optics_wavefront,
    evaluate_3d_wind_pressure_field_zero_heap, evaluate_fauna_wind_posture_compensation,
    evaluate_hierarchical_flora_wind_response, evaluate_honami_meadow_wave_at,
    evaluate_hydrometeor_cryosphere_effects_zero_heap, evaluate_pyrocumulus_column_zero_heap,
    evaluate_shallow_water_obstacle_interaction_zero_heap,
    evaluate_spectral_sky_dome_and_polarization_zero_heap,
    evaluate_surface_pressure_coefficient_cp, evaluate_topographic_microclimate_zero_heap,
    evaluate_washburn_porous_wetting_and_optics, sample_dust_devil_wind_and_dp,
    step_aeolian_saltation_field, step_dinoflagellate_bioluminescence, step_pyro_botany_stems,
    step_serotinous_follicles, step_water_strider_meniscus, AeolianSaltationCell,
    AtmoElectroFieldCell, AtmoOpticsWavefront, CapillaryMeniscusLeg, DinoflagellateWakeCell,
    DustDevilVortex, HydrometeorState, PorousMaterialClass, PyroBotanyStemState, PyroPlumeColumn,
    SerotinousFolliclePod, WindWakeObstacle,
};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #466 `qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow`
    pub(crate) fn evaluate_hydrometeor_icing_and_nakaya_snow(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "air_temp_c",
                "dew_point_c",
                "surface_skin_temp_c",
                "relative_humidity",
                "rainfall_rate_mm_hr",
                "snowfall_swe_mm_hr",
                "fog_lwc_g_m3",
                "wind_velocity_m_s",
                "freezing_degree_days",
                "snowpack_age_hours",
                "surface_normal",
                "edge_curvature",
                "branch_radius_m",
                "canopy_lai",
                "exposure_hours",
            ],
        )?;
        let state = HydrometeorState {
            air_temp_c: opt_f32(args, "air_temp_c", -4.0, -70.0, 60.0)?,
            dew_point_c: opt_f32(args, "dew_point_c", -5.0, -80.0, 45.0)?,
            surface_skin_temp_c: opt_f32(args, "surface_skin_temp_c", -6.0, -80.0, 75.0)?,
            relative_humidity: opt_f32(args, "relative_humidity", 0.88, 0.0, 1.0)?,
            rainfall_rate_mm_hr: opt_f32(args, "rainfall_rate_mm_hr", 0.0, 0.0, 300.0)?,
            snowfall_swe_mm_hr: opt_f32(args, "snowfall_swe_mm_hr", 3.5, 0.0, 300.0)?,
            fog_lwc_g_m3: opt_f32(args, "fog_lwc_g_m3", 0.15, 0.0, 3.0)?,
            wind_velocity_m_s: opt_vec3_f32(args, "wind_velocity_m_s", [5.0, 0.0, 0.0])?,
            freezing_degree_days: opt_f32(args, "freezing_degree_days", 25.0, 0.0, 5000.0)?,
            snowpack_age_hours: opt_f32(args, "snowpack_age_hours", 4.0, 0.0, 5000.0)?,
        };
        let surface_normal = opt_vec3_f32(args, "surface_normal", [0.0, 1.0, 0.0])?;
        let edge_curvature = opt_f32(args, "edge_curvature", 0.5, 0.0, 1.0)?;
        let branch_radius_m = opt_f32(args, "branch_radius_m", 0.04, 1.0e-3, 2.0)?;
        let canopy_lai = opt_f32(args, "canopy_lai", 3.0, 0.0, 12.0)?;
        let exposure_hours = opt_f32(args, "exposure_hours", 2.0, 0.0, 240.0)?;

        let fx = evaluate_hydrometeor_cryosphere_effects_zero_heap(
            &state,
            surface_normal,
            edge_curvature,
            branch_radius_m,
            canopy_lai,
            exposure_hours,
        );
        self.charge(64, 0)?;
        Ok(rec(BTreeMap::from([
            ("crystal_habit".into(), Value::String(format!("{:?}", fx.crystal_habit))),
            (
                "median_raindrop_diameter_mm".into(),
                Value::F64(f64::from(fx.median_raindrop_diameter_mm)),
            ),
            (
                "raindrop_terminal_velocity_m_s".into(),
                Value::F64(f64::from(fx.raindrop_terminal_velocity_m_s)),
            ),
            ("rain_incidence_dir".into(), f32_vec3(fx.rain_incidence_dir)),
            (
                "single_drop_impulse_n_s".into(),
                Value::F64(f64::from(fx.single_drop_impulse_n_s)),
            ),
            (
                "effective_throughfall_mm_hr".into(),
                Value::F64(f64::from(fx.effective_throughfall_mm_hr)),
            ),
            ("visibility_distance_m".into(), Value::F64(f64::from(fx.visibility_distance_m))),
            ("occult_fog_drip_mm_hr".into(), Value::F64(f64::from(fx.occult_fog_drip_mm_hr))),
            ("snow_density_kg_m3".into(), Value::F64(f64::from(fx.snow_density_kg_m3))),
            (
                "accumulated_snow_thickness_m".into(),
                Value::F64(f64::from(fx.accumulated_snow_thickness_m)),
            ),
            ("snow_albedo".into(), Value::F64(f64::from(fx.snow_albedo))),
            ("hoar_frost_needle_m".into(), Value::F64(f64::from(fx.hoar_frost_needle_m))),
            ("rime_ice_feather_m".into(), Value::F64(f64::from(fx.rime_ice_feather_m))),
            ("glaze_ice_thickness_m".into(), Value::F64(f64::from(fx.glaze_ice_thickness_m))),
            (
                "overhang_icicle_length_m".into(),
                Value::F64(f64::from(fx.overhang_icicle_length_m)),
            ),
            (
                "branch_cryo_line_load_n_per_m".into(),
                Value::F64(f64::from(fx.branch_cryo_line_load_n_per_m)),
            ),
            (
                "effective_surface_friction_mu".into(),
                Value::F64(f64::from(fx.effective_surface_friction_mu)),
            ),
            (
                "water_body_ice_thickness_m".into(),
                Value::F64(f64::from(fx.water_body_ice_thickness_m)),
            ),
            (
                "ice_sheet_breakthrough_load_n".into(),
                Value::F64(f64::from(fx.ice_sheet_breakthrough_load_n)),
            ),
        ])))
    }

    /// #467 `qualia.environment.evaluate_orographic_wind_and_canopy_fsi`
    pub(crate) fn evaluate_orographic_wind_and_canopy_fsi(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "free_stream_wind_10m",
                "air_density_kg_m3",
                "query_pos_m",
                "terrain_elevation_m",
                "terrain_slope_gradient",
                "ridge_crest_prominence_m",
                "ridge_half_length_m",
                "surface_normal",
                "frontal_area_m2",
                "vogel_exponent",
                "branch_length_m",
                "basal_radius_m",
                "cryo_line_load_n_per_m",
                "time_s",
                "fauna_mass_kg",
                "is_arthropod",
            ],
        )?;
        let free_stream = opt_vec2_f32(args, "free_stream_wind_10m", [14.0, 0.0])?;
        let wind_mag = free_stream[0].hypot(free_stream[1]);
        if wind_mag > 90.0 {
            return Err(format!("free_stream_wind_10m magnitude ({wind_mag}) exceeds 90 m/s"));
        }
        let air_density = opt_f32(args, "air_density_kg_m3", 1.225, 0.4, 1.6)?;
        let query_pos = opt_vec3_f32(args, "query_pos_m", [25.0, 12.0, 0.0])?;
        let terrain_elev = opt_f32(args, "terrain_elevation_m", 0.0, -500.0, 9000.0)?;
        let slope = opt_vec2_f32(args, "terrain_slope_gradient", [0.18, 0.0])?;
        let ridge_prom = opt_f32(args, "ridge_crest_prominence_m", 35.0, 0.0, 3000.0)?;
        let ridge_half = opt_f32(args, "ridge_half_length_m", 120.0, 10.0, 20_000.0)?;
        let surface_normal = opt_vec3_f32(args, "surface_normal", [-1.0, 0.0, 0.0])?;
        let frontal_area = opt_f32(args, "frontal_area_m2", 4.5, 0.01, 500.0)?;
        let vogel_exp = opt_f32(args, "vogel_exponent", -0.55, -0.95, 0.0)?;
        let branch_len = opt_f32(args, "branch_length_m", 4.0, 0.1, 40.0)?;
        let basal_r = opt_f32(args, "basal_radius_m", 0.16, 0.005, 3.0)?;
        let cryo_load = opt_f32(args, "cryo_line_load_n_per_m", 0.0, 0.0, 500.0)?;
        let time_s = opt_f32(args, "time_s", 1.2, 0.0, 1.0e6)?;
        let fauna_mass = opt_f32(args, "fauna_mass_kg", 35.0, 1.0e-5, 10_000.0)?;
        let is_arthropod = crate::boolean(args, "is_arthropod", false)?;

        let upwind = [WindWakeObstacle {
            center_m: [0.0, terrain_elev + 10.0, 0.0],
            crown_radius_m: 6.0,
            height_m: 18.0,
            optical_porosity: 0.45,
        }];
        let field = evaluate_3d_wind_pressure_field_zero_heap(
            free_stream,
            air_density,
            query_pos,
            terrain_elev,
            slope,
            ridge_prom,
            ridge_half,
            &upwind,
        );
        let (cp, surf_pressure_pa) =
            evaluate_surface_pressure_coefficient_cp(&field, surface_normal);
        let flora = evaluate_hierarchical_flora_wind_response(
            &field,
            frontal_area,
            vogel_exp,
            branch_len,
            basal_r,
            10.0e9,
            65.0e6,
            0.06,
            cryo_load,
            time_s,
        );
        let (honami_disp_xz, honami_wave) = evaluate_honami_meadow_wave_at(
            &field,
            0.8,
            1.4,
            query_pos[0],
            query_pos[2],
            time_s,
        );
        let (lean_vec, lean_angle_rad, crouch_factor) = evaluate_fauna_wind_posture_compensation(
            &field,
            fauna_mass,
            0.35,
            0.75,
            is_arthropod,
        );

        self.charge(96, 0)?;
        Ok(rec(BTreeMap::from([
            ("wind_velocity_m_s".into(), f32_vec3(field.velocity_m_s)),
            ("wind_speed_m_s".into(), Value::F64(f64::from(field.speed_m_s))),
            ("dynamic_pressure_pa".into(), Value::F64(f64::from(field.dynamic_pressure_pa))),
            (
                "orographic_speedup_factor".into(),
                Value::F64(f64::from(field.orographic_speedup_factor)),
            ),
            ("in_lee_separation_eddy".into(), Value::Bool(field.in_lee_separation_eddy)),
            (
                "canopy_wake_transmission".into(),
                Value::F64(f64::from(field.canopy_wake_transmission)),
            ),
            ("surface_cp".into(), Value::F64(f64::from(cp))),
            ("surface_pressure_pa".into(), Value::F64(f64::from(surf_pressure_pa))),
            ("trunk_bough_bend_rad".into(), Value::F64(f64::from(flora.trunk_bough_bend_rad))),
            (
                "vogel_streamlined_area_ratio".into(),
                Value::F64(f64::from(flora.vogel_streamlined_area_ratio)),
            ),
            (
                "reconfigured_drag_force_n".into(),
                Value::F64(f64::from(flora.reconfigured_drag_force_n)),
            ),
            (
                "leaf_flutter_frequency_hz".into(),
                Value::F64(f64::from(flora.leaf_flutter_frequency_hz)),
            ),
            ("leaf_abscission_triggered".into(), Value::Bool(flora.leaf_abscission_triggered)),
            (
                "structural_branch_fracture".into(),
                Value::Bool(flora.structural_branch_fracture),
            ),
            ("honami_displacement_xz".into(), f32_vec2(honami_disp_xz)),
            ("honami_wave_phase".into(), Value::F64(f64::from(honami_wave))),
            ("fauna_lean_vector".into(), f32_vec3(lean_vec)),
            ("fauna_lean_angle_rad".into(), Value::F64(f64::from(lean_angle_rad))),
            ("fauna_crouch_factor".into(), Value::F64(f64::from(crouch_factor))),
        ])))
    }

    /// #468 `qualia.environment.couple_hydro_capillary_intertidal_and_wakes`
    pub(crate) fn couple_hydro_capillary_intertidal_and_wakes(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "water_depth_m",
                "bed_slope_vector",
                "manning_roughness_n",
                "riparian_root_density",
                "obstacle_diameter_m",
                "porous_material",
                "current_saturation",
                "height_above_waterline_m",
                "rainfall_throughfall_mm_hr",
                "solar_irradiance_w_m2",
                "fluid_shear_pa",
                "dt_s",
            ],
        )?;
        let water_depth_m = opt_f32(args, "water_depth_m", 0.35, 0.0, 50.0)?;
        let bed_slope = opt_vec2_f32(args, "bed_slope_vector", [0.04, 0.0])?;
        let manning_n = opt_f32(args, "manning_roughness_n", 0.035, 0.01, 0.3)?;
        let root_density = opt_f32(args, "riparian_root_density", 0.3, 0.0, 1.0)?;
        let obs_diam = opt_f32(args, "obstacle_diameter_m", 0.4, 0.01, 20.0)?;
        let material = match opt_str(args, "porous_material", "loam_soil")? {
            "loam_soil" => PorousMaterialClass::LoamSoil,
            "coarse_sand" => PorousMaterialClass::CoarseSand,
            "weathered_rock" => PorousMaterialClass::WeatheredRock,
            "fibrous_bark" => PorousMaterialClass::FibrousBark,
            "pelage" | "plumage" => PorousMaterialClass::PelageOrPlumage,
            "bryophyte" | "fungal_cap" => PorousMaterialClass::BryophyteOrFungalCap,
            other => return Err(format!("Unsupported porous_material '{other}'")),
        };
        let current_sat = opt_f32(args, "current_saturation", 0.3, 0.0, 1.0)?;
        let height_above = opt_f32(args, "height_above_waterline_m", 0.08, -5.0, 10.0)?;
        let rain_mm_hr = opt_f32(args, "rainfall_throughfall_mm_hr", 8.0, 0.0, 300.0)?;
        let solar_w_m2 = opt_f32(args, "solar_irradiance_w_m2", 0.1, 0.0, 1500.0)?;
        let shear_pa = opt_f32(args, "fluid_shear_pa", 0.45, 0.0, 100.0)?;
        let dt_s = opt_f32(args, "dt_s", 0.05, 1.0e-4, 10.0)?;

        let hydro = evaluate_shallow_water_obstacle_interaction_zero_heap(
            water_depth_m,
            bed_slope,
            manning_n,
            root_density,
            obs_diam,
            water_depth_m * 0.8,
            1.05,
        );
        let wet = evaluate_washburn_porous_wetting_and_optics(
            material,
            current_sat,
            height_above,
            rain_mm_hr,
            0.8,
            2.5,
            0.78,
            dt_s / 3600.0 + 0.25,
        );
        let mut legs = [CapillaryMeniscusLeg {
            tip_pos_xyz_m: [0.0, 0.0, 0.0],
            stroke_vel_xyz: [0.25, 0.0, 0.0],
            wetted_len_m: 0.005,
            dimple_depth_m: 0.001,
            contact_angle_rad: 2.93,
            support_force_n: 0.0,
            vortex_impulse_n: 0.0,
            pierced_flag: 0,
        }; 6];
        let strider_force = step_water_strider_meniscus(&mut legs, 0.0728, 1000.0, 1.5e-5);

        let mut dino = [DinoflagellateWakeCell {
            shear_stress_pa: shear_pa,
            threshold_pa: 0.08,
            luciferin_pool: 1.0,
            flash_intensity: 0.0,
            circadian_gate: 1.0,
            cell_density_l: 45_000.0,
            wavelength_nm: 475.0,
            species_id: 0,
        }];
        let mut blue_flux = [0.0f32; 1];
        let flashing = step_dinoflagellate_bioluminescence(
            &mut dino,
            &[shear_pa],
            solar_w_m2,
            dt_s,
            &mut blue_flux,
        );

        self.charge(96, 0)?;
        Ok(rec(BTreeMap::from([
            ("flow_velocity_m_s".into(), f32_vec2(hydro.flow_velocity_m_s)),
            ("froude_number".into(), Value::F64(f64::from(hydro.froude_number))),
            ("is_supercritical_rapids".into(), Value::Bool(hydro.is_supercritical_rapids)),
            ("obstacle_bow_runup_m".into(), Value::F64(f64::from(hydro.obstacle_bow_runup_m))),
            (
                "karman_vortex_frequency_hz".into(),
                Value::F64(f64::from(hydro.karman_vortex_frequency_hz)),
            ),
            ("buoyancy_uplift_n".into(), Value::F64(f64::from(hydro.buoyancy_uplift_n))),
            (
                "pore_water_saturation".into(),
                Value::F64(f64::from(wet.pore_water_saturation)),
            ),
            (
                "diffuse_albedo_multiplier".into(),
                Value::F64(f64::from(wet.diffuse_albedo_multiplier)),
            ),
            ("effective_roughness".into(), Value::F64(f64::from(wet.effective_roughness))),
            ("water_strider_net_force_n".into(), f32_vec3(strider_force)),
            ("dinoflagellate_flashing_cells".into(), Value::U64(flashing as u64)),
            ("dinoflagellate_blue_flux_w_m2".into(), Value::F64(f64::from(blue_flux[0]))),
        ])))
    }

    /// #469 `qualia.environment.evaluate_atmo_electricity_aeolian_and_halos`
    pub(crate) fn evaluate_atmo_electricity_aeolian_and_halos(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "sun_dir",
                "view_dir",
                "aerosol_turbidity",
                "ozone_dobson_units",
                "ambient_temp_2m_c",
                "ambient_rh",
                "e_field_v_m",
                "wind_u_star_m_s",
                "grain_d50_m",
                "dt_dz_k_m",
                "dt_s",
            ],
        )?;
        let sun_dir = opt_vec3_f32(args, "sun_dir", [0.4, 0.65, 0.64])?;
        let view_dir = opt_vec3_f32(args, "view_dir", [-0.6, 0.55, 0.58])?;
        let turbidity = opt_f32(args, "aerosol_turbidity", 2.2, 1.0, 12.0)?;
        let ozone_du = opt_f32(args, "ozone_dobson_units", 300.0, 150.0, 500.0)?;
        let temp_c = opt_f32(args, "ambient_temp_2m_c", 22.0, -60.0, 60.0)?;
        let rh = opt_f32(args, "ambient_rh", 0.45, 0.0, 1.0)?;
        let ez_v_m = opt_f32(args, "e_field_v_m", 120.0, -2.0e5, 2.0e5)?;
        let u_star = opt_f32(args, "wind_u_star_m_s", 0.55, 0.0, 5.0)?;
        let grain_d50 = opt_f32(args, "grain_d50_m", 2.5e-4, 2.0e-5, 2.0e-3)?;
        let dt_dz = opt_f32(args, "dt_dz_k_m", -3.5, -30.0, 30.0)?;
        let dt_s = opt_f32(args, "dt_s", 0.5, 1.0e-3, 60.0)?;

        let sky = evaluate_spectral_sky_dome_and_polarization_zero_heap(
            sun_dir, view_dir, turbidity, ozone_du,
        );
        let micro = evaluate_topographic_microclimate_zero_heap(
            temp_c,
            rh,
            950.0,
            sun_dir,
            [0.0, 1.0, 0.0],
            0.2,
            2.2,
            0.45,
        );

        let mut ecell = AtmoElectroFieldCell {
            e_field_v_m: [0.0, ez_v_m, 0.0],
            space_charge_c_m3: 0.0,
            air_density_rel: 1.0,
            tip_radius_cm: 0.25,
            geom_enhance_beta: 45.0,
            corona_crit_v_m: 0.0,
            corona_current_a: 0.0,
            floral_bias_v: 0.0,
            pollinator_decay_s: 30.0,
            balloon_lift_n: 0.0,
            leader_step_prob: 0.0,
            uv_corona_flux: 0.0,
            cell_id: 1,
            storm_flags: 0,
        };
        eval_atmo_electro_field_cell(&mut ecell, 0.6);

        let mut salt = [AeolianSaltationCell {
            grain_d50_m: grain_d50,
            u_star_m_s: u_star,
            u_star_thresh_m_s: 0.0,
            flux_kg_m_s: 0.0,
            flux_sat_kg_m_s: 0.0,
            saltation_height_m: 0.0,
            ripple_wavelength_m: 0.12,
            ripple_height_m: 0.008,
            ripple_phase_rad: 0.0,
            moisture_cohesion: 1.0,
            bed_slope_rad: 0.0,
            active_flag: 0,
        }];
        let mut m64_mm = [0i32; 1];
        let active_salt = step_aeolian_saltation_field(&mut salt, &[u_star], dt_s, &mut m64_mm);

        let vortex = [DustDevilVortex {
            pos_xz_m: [0.0, 0.0],
            drift_vel_xz: [1.5, 0.2],
            core_radius_m: 3.5,
            height_m: 45.0,
            v_tan_max_m_s: 14.0,
            v_updraft_m_s: 6.0,
            core_dp_pa: 240.0,
            sensible_flux_w_m2: 380.0,
            dust_load_kg_m3: 0.015,
            tilt_rad: 0.05,
            spin_sign: 1.0,
            lifetime_s: 90.0,
            vortex_id: 1,
            state_flags: 2,
        }];
        let mut dd_wind = [0.0f32; 3];
        let mut dd_dp = 0.0f32;
        sample_dust_devil_wind_and_dp(&vortex, [3.5, 2.0, 0.0], &mut dd_wind, &mut dd_dp);

        let mut optics = AtmoOpticsWavefront {
            dt_dz_k_m: dt_dz,
            thermal_scale_beta_m: 1.5,
            ray_curv_m_inv: 0.0,
            v_point_height_m: 0.0,
            rb1_rad_bands: [0.0; 4],
            halo22_rad_bands: [0.0; 4],
            rb1_dolp: 0.0,
            glory_r_eff_um: 12.0,
            heiligenschein_gain: 1.0,
            optics_flags: 0,
        };
        eval_atmo_optics_wavefront(&mut optics, 1013.25, temp_c + 273.15);

        self.charge(112, 0)?;
        Ok(rec(BTreeMap::from([
            ("sky_spectral_bands_w_m2_sr".into(), f32_slice(&sky.spectral_bands_w_m2_sr)),
            ("sky_par_umol_m2_s".into(), Value::F64(f64::from(sky.par_umol_m2_s))),
            ("sky_dolp".into(), Value::F64(f64::from(sky.degree_of_linear_polarization))),
            ("sky_emf_cell".into(), emf_cell_to_value(&sky.emf_cell)),
            ("local_air_temp_c".into(), Value::F64(f64::from(micro.local_air_temp_c))),
            ("thermal_slope_wind_m_s".into(), f32_vec2(micro.thermal_slope_wind_m_s)),
            ("is_katabatic_frost_hollow".into(), Value::Bool(micro.is_katabatic_frost_hollow)),
            ("corona_crit_v_m".into(), Value::F64(f64::from(ecell.corona_crit_v_m))),
            ("balloon_lift_n".into(), Value::F64(f64::from(ecell.balloon_lift_n))),
            ("floral_bias_v".into(), Value::F64(f64::from(ecell.floral_bias_v))),
            ("aeolian_saltating_cells".into(), Value::U64(active_salt as u64)),
            ("aeolian_flux_kg_m_s".into(), Value::F64(f64::from(salt[0].flux_kg_m_s))),
            ("dust_devil_wind_add_m_s".into(), f32_vec3(dd_wind)),
            ("dust_devil_dp_pa".into(), Value::F64(f64::from(dd_dp))),
            ("mirage_ray_curv_m_inv".into(), Value::F64(f64::from(optics.ray_curv_m_inv))),
            ("rainbow_primary_rad_bands".into(), f32_slice(&optics.rb1_rad_bands)),
            ("halo22_rad_bands".into(), f32_slice(&optics.halo22_rad_bands)),
        ])))
    }

    /// #470 `qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus`
    pub(crate) fn step_pyro_botany_serotiny_and_pyrocumulus(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "fireline_intensity_kw_m",
                "crown_base_height_m",
                "foliar_moisture_pct",
                "ambient_temp_c",
                "in_stand_wind_m_s",
                "bark_thickness_m",
                "bark_type",
                "dt_s",
                "steps",
                "rh_delta",
            ],
        )?;
        let fireline_kw_m = opt_f32(args, "fireline_intensity_kw_m", 4500.0, 0.0, 1.0e5)?;
        let crown_base_h = opt_f32(args, "crown_base_height_m", 5.0, 0.5, 50.0)?;
        let fmc_pct = opt_f32(args, "foliar_moisture_pct", 85.0, 30.0, 200.0)?;
        let ambient_temp_c = opt_f32(args, "ambient_temp_c", 36.0, -10.0, 52.0)?;
        let wind_m_s = opt_f32(args, "in_stand_wind_m_s", 4.5, 0.1, 45.0)?;
        let bark_thickness = opt_f32(args, "bark_thickness_m", 0.032, 0.002, 0.25)?;
        let bark_type = match opt_str(args, "bark_type", "stringybark")? {
            "smooth_gum" => 0u32,
            "stringybark" => 1u32,
            "ironbark" => 2u32,
            "tessellated" => 3u32,
            other => return Err(format!("Unsupported bark_type '{other}'")),
        };
        let dt_s = opt_f32(args, "dt_s", 1.0, 0.01, 60.0)?;
        let steps = opt_usize(args, "steps", 8, 1, 64)?;
        let rh_delta = opt_f32(args, "rh_delta", -0.25, -1.0, 1.0)?;

        let mut stems = [PyroBotanyStemState {
            bark_thickness_m: bark_thickness,
            char_depth_m: 0.0,
            bark_density_kg_m3: 480.0,
            bark_moisture_frac: 0.14,
            surface_temp_c: ambient_temp_c,
            cambium_temp_c: ambient_temp_c,
            cambium_viability: 1.0,
            crown_scorch_frac: 0.0,
            crown_consumed_frac: 0.0,
            epicormic_vigor: 0.0,
            lignotuber_viability: 1.0,
            ember_shed_rate: 0.0,
            shoot_length_m: 0.0,
            time_since_fire_s: 0.0,
            bark_type,
            strategy_flags: 0b11,
        }];
        let mut pods = [SerotinousFolliclePod {
            pos_local_m: [0.2, 3.2, 0.0],
            follicle_temp_c: ambient_temp_c,
            seed_core_temp_c: ambient_temp_c,
            wax_melt_temp_c: 50.0,
            open_temp_to_c: 68.0,
            open_fraction: 0.0,
            floret_fuel_kg: 0.12,
            seeds_remaining: 32,
            stem_index: 0,
            serotiny_class: 2,
        }];
        let mut released_buf = [0u32; 1];
        let mut total_seeds = 0u32;
        let mut resprouting = 0u32;
        let flame_t = (ambient_temp_c + 18.0 * fireline_kw_m.sqrt()).clamp(ambient_temp_c, 950.0);
        for _ in 0..steps {
            resprouting = step_pyro_botany_stems(
                &mut stems,
                &[fireline_kw_m],
                &[crown_base_h],
                &[fmc_pct],
                ambient_temp_c,
                wind_m_s,
                dt_s,
            );
            total_seeds = total_seeds.saturating_add(step_serotinous_follicles(
                &mut pods,
                &[flame_t],
                rh_delta,
                dt_s,
                &mut released_buf,
            ));
        }
        let mut plume = PyroPlumeColumn {
            origin_xz_m: [0.0, 0.0],
            fireline_i_kw_m: fireline_kw_m,
            buoyancy_flux_m4_s3: 0.0,
            byram_nc: 0.0,
            plume_top_z_m: 0.0,
            lcl_height_m: 1800.0,
            pyro_cu_lwc_kg_m3: 0.0,
            ash_deposit_m: 0.0,
            subsurf_hydrophob: 0.0,
            hydrophobic_depth_m: 0.02,
            updraft_max_m_s: 0.0,
            ember_loft_max_m: 0.0,
            wind_shear_s_inv: 0.008,
            brunt_vaisala_s_inv: 0.011,
            plume_flags: 0,
        };
        evaluate_pyrocumulus_column_zero_heap(&mut plume, ambient_temp_c + 273.15);

        self.charge(steps * 32, 0)?;
        Ok(rec(BTreeMap::from([
            ("char_depth_m".into(), Value::F64(f64::from(stems[0].char_depth_m))),
            ("cambium_temp_c".into(), Value::F64(f64::from(stems[0].cambium_temp_c))),
            ("cambium_viability".into(), Value::F64(f64::from(stems[0].cambium_viability))),
            ("crown_scorch_frac".into(), Value::F64(f64::from(stems[0].crown_scorch_frac))),
            ("crown_consumed_frac".into(), Value::F64(f64::from(stems[0].crown_consumed_frac))),
            ("ember_shed_rate".into(), Value::F64(f64::from(stems[0].ember_shed_rate))),
            ("resprouting_stems".into(), Value::U64(u64::from(resprouting))),
            ("follicle_open_fraction".into(), Value::F64(f64::from(pods[0].open_fraction))),
            ("seeds_released_total".into(), Value::U64(u64::from(total_seeds))),
            ("byram_nc".into(), Value::F64(f64::from(plume.byram_nc))),
            ("plume_top_z_m".into(), Value::F64(f64::from(plume.plume_top_z_m))),
            ("updraft_max_m_s".into(), Value::F64(f64::from(plume.updraft_max_m_s))),
            ("subsurf_hydrophob".into(), Value::F64(f64::from(plume.subsurf_hydrophob))),
            ("plume_flags".into(), Value::U64(u64::from(plume.plume_flags))),
        ])))
    }
}
