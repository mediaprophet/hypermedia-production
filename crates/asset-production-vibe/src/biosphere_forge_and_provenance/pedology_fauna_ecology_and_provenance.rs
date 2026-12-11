//! Wave 4A morphisms #471–#475: Pedology/Thixotropy, Fauna CPG/Respiration/LWIR/Magnetoreception,
//! Ecological Trampling/Epizoochory/Horizons, Taxa Catalog + Holosonic Sector,
//! and "My Agents" Non-Vendor 10D CBLD Provenance Compiler.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{f32_slice, opt_f32, opt_str, opt_usize, rec, sha256_hex, store_encoded};
use crate::my_agents_10d_provenance::{
    compile_my_agents_10d_provenance, ContractedAgent10dReceipt, CooperativeWorkScope10d,
    DualLicensingRegime10d, MyAgents10dProvenanceSpec, QarConstruct10dAttempt,
};
use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    build_default_review_checklist, compile_fauna_catalog_manifest, compile_flora_catalog_manifest,
    emit_sonic_token, eval_acoustic_refraction_loss_db, eval_bio_adhesive_pad_capacity,
    eval_brewster_polarization_and_nocturnal_sky, eval_prospect_leaf_emf_bands,
    eval_quantum_and_emf_receptors, eval_underwater_cdom_and_snell_window,
    evaluate_fauna_cpg_locomotion_zero_heap, evaluate_isochoric_muscle_belly_deformation,
    evaluate_pelage_plumage_hydro_thermal_response, evaluate_undulatory_spine_curvature,
    evaluate_vogel_phyllotaxis_and_vernation_zero_heap, parse_fauna_catalog_json,
    parse_flora_catalog_json, step_bio_acoustic_emitters, step_desiccation_fracture_network,
    step_eucalypt_bvoc_blue_haze, step_fauna_respiration, step_hygromorph_bilayers,
    step_pelage_debris_and_epizoochory, step_plant_wound_kino_and_galls,
    step_thixotropic_mire_contact, step_vascular_thermoregulation_lwir, step_vegetation_trampling,
    step_wet_sand_dilatancy, step_xylem_cavitation_and_wilt, verify_species_authored_review,
    AcousticGuildBand, AcousticRayProfile, AcousticStemEmitter, BioAcousticEmitter,
    BioAdhesivePadContact, BiosphereHolosonicSoundscape, BioturbationAgent, BrewsterNocturnalSky,
    BvocBlueHazeCell, DesiccationCrackNode, FauprismitArchetype, FaunaRespirationState,
    HygromorphBilayerOrgan, LeafSpectralPigments, PelageDebrisAttachment, PhyllotaxisPrimordium,
    PlantWoundKinoGall, QuantumSensoryReceptor, SoundscapeEnvironmentState, ThixotropicSoilCell,
    TramplingPersistenceCell, UnderwaterBioOpticsCell, VascularThermoZone, WetSandDilatancyCell,
    XylemHydraulicNode,
};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #471 `qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation`
    pub(crate) fn step_pedology_thixotropy_cracks_and_bioturbation(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "foot_radius_m",
                "sink_depth_m",
                "lift_velocity_m_s",
                "vent_fraction",
                "cyclic_csr",
                "sat_effective",
                "evap_flux_m_s",
                "dt_s",
                "bioturbation_species",
            ],
        )?;
        let foot_r = opt_f32(args, "foot_radius_m", 0.08, 0.01, 0.5)?;
        let sink_m = opt_f32(args, "sink_depth_m", 0.09, 0.0, 1.0)?;
        let lift_v = opt_f32(args, "lift_velocity_m_s", 0.35, -2.0, 5.0)?;
        let vent = opt_f32(args, "vent_fraction", 0.1, 0.0, 1.0)?;
        let csr = opt_f32(args, "cyclic_csr", 0.25, 0.0, 2.0)?;
        let sat = opt_f32(args, "sat_effective", 0.85, 0.02, 1.0)?;
        let evap = opt_f32(args, "evap_flux_m_s", 2.0e-6, 0.0, 1.0e-3)?;
        let dt_s = opt_f32(args, "dt_s", 0.05, 1.0e-4, 60.0)?;
        let species_kind = match opt_str(args, "bioturbation_species", "wombat")? {
            "wombat" => 0u32,
            "woylie" | "bandicoot" => 1u32,
            "magnetic_termite" => 2u32,
            "earthworm" => 3u32,
            other => return Err(format!("Unsupported bioturbation_species '{other}'")),
        };

        let mut soil = [ThixotropicSoilCell {
            lambda_struct: 1.8,
            eta_zero_pa_s: 12.0,
            omega_struct: 4.5,
            hb_index_n: 0.65,
            rest_time_t0_s: 12.0,
            alpha_shear: 0.8,
            pore_ratio_ru: 0.15,
            sat_effective: sat,
            hydraulic_k_m_s: 1.0e-6,
            clay_thickness_m: 0.25,
            seg_pot_sp0: 2.0e-9,
            heave_accum_m: 0.0,
            stone_frac: 0.08,
            biodiff_m2_s: 1.5e-7,
            macropore_density: 14.0,
            flags_and_cycles: 3,
        }];
        let mut pullout_n = [0.0f32; 1];
        let mut m64_mm = [0i32; 1];
        let mired = step_thixotropic_mire_contact(
            &mut soil,
            &[0],
            &[foot_r],
            &[sink_m],
            &[lift_v],
            &[vent],
            &[csr],
            dt_s,
            &mut pullout_n,
            &mut m64_mm,
        );

        let mut cracks = [DesiccationCrackNode {
            pos_xz_m: [0.0, 0.0],
            aperture_m: 0.004,
            depth_m: 0.02,
            curl_curvature: 0.0,
            matric_suction_pa: 0.0,
            tensile_stress_pa: 0.0,
            neighbors: [u32::MAX; 3],
            generation: 1,
            junction_deg: 3,
            angle_relax_t: 0.2,
        }];
        let dry_soil = [ThixotropicSoilCell {
            sat_effective: (1.0 - sat).clamp(0.08, 0.45),
            ..soil[0]
        }];
        let active_cracks = step_desiccation_fracture_network(&mut cracks, &dry_soil, evap, dt_s);
        let agent = BioturbationAgent {
            pos_xyz_m: [0.0, 0.0, 0.0],
            axis_azimuth_rad: if species_kind == 2 { 0.0 } else { 0.75 },
            turnover_kg_s: if species_kind == 0 { 0.08 } else { 0.02 },
            tunnel_length_m: if species_kind == 0 { 12.0 } else { 2.5 },
            mound_volume_m3: if species_kind == 2 { 1.4 } else { 0.25 },
            internal_temp_c: 19.5,
            water_ponding_s: 0.0,
            nitrogen_boost: 1.35,
            species_kind,
            active_mask: 1,
        };

        self.charge(64, 0)?;
        Ok(rec(BTreeMap::from([
            ("mired_contacts".into(), Value::U64(mired as u64)),
            ("pullout_force_n".into(), Value::F64(f64::from(pullout_n[0]))),
            ("m64_delta_mm".into(), Value::I64(i64::from(m64_mm[0]))),
            ("lambda_struct".into(), Value::F64(f64::from(soil[0].lambda_struct))),
            ("pore_ratio_ru".into(), Value::F64(f64::from(soil[0].pore_ratio_ru))),
            ("active_cracks".into(), Value::U64(u64::from(active_cracks))),
            ("crack_aperture_m".into(), Value::F64(f64::from(cracks[0].aperture_m))),
            ("crack_angle_relax_t".into(), Value::F64(f64::from(cracks[0].angle_relax_t))),
            ("bioturbation_tunnel_m".into(), Value::F64(f64::from(agent.tunnel_length_m))),
            ("bioturbation_nitrogen_boost".into(), Value::F64(f64::from(agent.nitrogen_boost))),
        ])))
    }

    /// #472 `qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception`
    pub(crate) fn step_fauna_cpg_respiration_lwir_and_magnetoreception(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "gait",
                "phase_01",
                "forward_speed_m_s",
                "hip_height_m",
                "surface_friction_mu",
                "body_mass_kg",
                "ambient_temp_c",
                "ambient_rh",
                "wind_speed_m_s",
                "dt_s",
                "rf_b1_nt",
                "receptor_modality",
            ],
        )?;
        let gait = match opt_str(args, "gait", "macropod_hop")? {
            "tetrapod_walk" => FauprismitArchetype::TetrapodWalk,
            "tetrapod_trot" => FauprismitArchetype::TetrapodTrot,
            "tetrapod_gallop" => FauprismitArchetype::TetrapodGallop,
            "macropod_hop" => FauprismitArchetype::MacropodSaltatorialHop,
            "serpentine" => FauprismitArchetype::SerpentineUndulation,
            "avian_wingbeat" => FauprismitArchetype::AvianWingbeat,
            other => return Err(format!("Unsupported fauna gait '{other}'")),
        };
        let phase_01 = opt_f32(args, "phase_01", 0.35, 0.0, 1.0)?;
        let speed = opt_f32(args, "forward_speed_m_s", 5.5, 0.0, 60.0)?;
        let hip_h = opt_f32(args, "hip_height_m", 0.85, 0.02, 5.0)?;
        let mu = opt_f32(args, "surface_friction_mu", 0.72, 0.05, 1.5)?;
        let mass_kg = opt_f32(args, "body_mass_kg", 38.0, 1.0e-4, 200_000.0)?;
        let temp_c = opt_f32(args, "ambient_temp_c", 8.0, -50.0, 55.0)?;
        let rh = opt_f32(args, "ambient_rh", 0.75, 0.0, 1.0)?;
        let wind_m_s = opt_f32(args, "wind_speed_m_s", 3.0, 0.0, 60.0)?;
        let dt_s = opt_f32(args, "dt_s", 0.05, 1.0e-4, 10.0)?;
        let rf_b1_nt = opt_f32(args, "rf_b1_nt", 0.5, 0.0, 500.0)?;
        let modality_kind = match opt_str(args, "receptor_modality", "avian_cry4")? {
            "avian_cry4" => 0u32,
            "platypus_electro" => 1u32,
            "shark_lorenzini" => 2u32,
            "pit_viper_ir" => 3u32,
            other => return Err(format!("Unsupported receptor_modality '{other}'")),
        };

        let cpg = evaluate_fauna_cpg_locomotion_zero_heap(gait, phase_01, speed, hip_h, mu);
        let spine_kappa = evaluate_undulatory_spine_curvature(0.5, phase_01, 2.0, 1.2, 1.5, 0.6);
        let muscle = evaluate_isochoric_muscle_belly_deformation(0.28, 0.24, 0.045, 0.75, 0.9, 650.0);
        let coat = evaluate_pelage_plumage_hydro_thermal_response(0.018, 0.2, temp_c, 15.0, 0.0);

        let mut resp = [FaunaRespirationState {
            body_mass_kg: mass_kg,
            exertion_frac: 0.45,
            resp_freq_hz: 0.4,
            tidal_vol_ml: 320.0,
            cycle_phase_rad: 0.0,
            thorax_expand_frac: 0.0,
            exhaled_temp_c: 36.5,
            plume_lwc_g_m3: 0.0,
            co2_tracheal_frac: 0.02,
            wingbeat_sync_ratio: 1.0,
            breath_vel_m_s: 1.4,
            dgc_phase_timer_s: 0.0,
            taxa_class: 0,
            dgc_state: 3,
            skl2_rib_bone_idx: 2,
            flags: 0,
        }];
        let visible_plumes = step_fauna_respiration(&mut resp, temp_c, rh, dt_s);

        let mut thermo = [VascularThermoZone {
            core_temp_c: 36.8,
            skin_temp_c: 33.0,
            vasodilation: 0.6,
            counter_curr_eff: 0.9,
            blood_perf_ml_100g_m: 45.0,
            saliva_wetness: 0.4,
            evap_heat_loss_w_m2: 0.0,
            lwir_exitance_w_m2: 0.0,
            wien_peak_nm: 9300.0,
            emissivity: 0.97,
            pelage_insul_k_m2_w: 0.08,
            zone_area_m2: 0.04,
            zone_kind: 2,
            skl2_zone_bone: 4,
            emf_cell_idx: 0,
            flags: 1,
        }];
        step_vascular_thermoregulation_lwir(&mut thermo, temp_c, wind_m_s, dt_s);

        let mut pad = BioAdhesivePadContact {
            surface_normal: [0.0, 1.0, 0.0],
            pull_dir_local: [0.2, 0.98, 0.0],
            peel_angle_rad: 0.35,
            crit_peel_rad: 0.5236,
            work_adhesion_j_m2: 0.04,
            mucus_gap_m: 1.0e-6,
            max_normal_adh_n: 0.0,
            pad_mode: 0,
        };
        let mut pad_shear_n = 0.0f32;
        let pad_normal_n = eval_bio_adhesive_pad_capacity(&mut pad, 500_000.0, 0.01, &mut pad_shear_n);

        let mut receptors = [QuantumSensoryReceptor {
            head_forward: [0.0, 0.0, 1.0],
            cry4_singlet_yield: 0.0,
            mag_inclination_rad: 0.0,
            blue_light_gate: 0.9,
            rf_noise_disrupt: 1.0,
            electro_field_v_m: 0.0,
            electro_mech_lag_s: 0.0,
            pit_delta_t_k: 0.0,
            pit_ap_sin2: 0.25,
            trpa1_firing_rate: 0.0,
            sensitivity_thresh: 1.0e-3,
            modality_kind,
            host_entity_id: 1,
            signal_valid: 0,
        }];
        let valid_receptors = eval_quantum_and_emf_receptors(
            &mut receptors,
            &[[0.0, -4.5e-5, 2.2e-5]],
            &[[0.008, 0.0, 0.0]],
            &[15.0],
            &[480.0],
            rf_b1_nt,
        );

        self.charge(112, 0)?;
        Ok(rec(BTreeMap::from([
            ("com_vertical_heave_m".into(), Value::F64(f64::from(cpg.com_vertical_heave_m))),
            (
                "tendon_elastic_recovery".into(),
                Value::F64(f64::from(cpg.tendon_elastic_recovery_fraction)),
            ),
            ("tail_counter_pitch_rad".into(), Value::F64(f64::from(cpg.tail_counter_pitch_rad))),
            ("undulatory_spine_kappa".into(), Value::F64(f64::from(spine_kappa))),
            ("muscle_radial_bulge_lambda2".into(), Value::F64(f64::from(muscle.radial_bulge_lambda2))),
            ("coat_insulation_efficiency".into(), Value::F64(f64::from(coat.thermal_insulation_efficiency))),
            ("resp_freq_hz".into(), Value::F64(f64::from(resp[0].resp_freq_hz))),
            ("breath_plume_lwc_g_m3".into(), Value::F64(f64::from(resp[0].plume_lwc_g_m3))),
            ("visible_breath_plumes".into(), Value::U64(visible_plumes as u64)),
            ("lwir_exitance_w_m2".into(), Value::F64(f64::from(thermo[0].lwir_exitance_w_m2))),
            ("bio_adhesive_normal_n".into(), Value::F64(f64::from(pad_normal_n))),
            ("bio_adhesive_shear_n".into(), Value::F64(f64::from(pad_shear_n))),
            ("quantum_receptors_valid".into(), Value::U64(valid_receptors as u64)),
            ("cry4_singlet_yield".into(), Value::F64(f64::from(receptors[0].cry4_singlet_yield))),
            ("trpa1_firing_rate".into(), Value::F64(f64::from(receptors[0].trpa1_firing_rate))),
        ])))
    }

    /// #473 `qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons`
    pub(crate) fn step_ecological_trampling_epizoochory_and_horizons(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "trampling_passes",
                "ambient_rh",
                "soil_psi_mpa",
                "leaf_temp_k",
                "par_umol_m2_s",
                "cdom_a412_m_inv",
                "incidence_angle_rad",
                "sand_shear_impulse",
                "is_raining",
                "dt_s",
            ],
        )?;
        let passes = opt_f32(args, "trampling_passes", 12.0, 0.0, 10_000.0)?;
        let ambient_rh = opt_f32(args, "ambient_rh", 0.35, 0.0, 1.0)?;
        let soil_psi = opt_f32(args, "soil_psi_mpa", -1.8, -10.0, 0.0)?;
        let leaf_temp_k = opt_f32(args, "leaf_temp_k", 306.0, 260.0, 330.0)?;
        let par = opt_f32(args, "par_umol_m2_s", 1200.0, 0.0, 2600.0)?;
        let cdom_a412 = opt_f32(args, "cdom_a412_m_inv", 2.4, 0.01, 40.0)?;
        let inc_rad = opt_f32(args, "incidence_angle_rad", 0.927, 0.01, 1.55)?;
        let sand_shear = opt_f32(args, "sand_shear_impulse", 0.25, 0.0, 5.0)?;
        let is_raining = crate::boolean(args, "is_raining", false)?;
        let dt_s = opt_f32(args, "dt_s", 1.0, 1.0e-3, 3600.0)?;

        let mut tramp = [TramplingPersistenceCell {
            bend_dir_xz: [1.0, 0.0],
            elastic_bend_rad: 0.0,
            plastic_damage: 0.0,
            resistance_n50: 420.0,
            resilience_rate: 1.0e-6,
            elastic_tau_s: 900.0,
            cumulative_passes: 0.0,
            bare_soil_frac: 0.0,
            trail_compaction_m: 0.0,
            life_form_kind: 0,
            cell_xy_idx: 0,
        }];
        let mut m64_mm = [0i32; 1];
        let active_trails =
            step_vegetation_trampling(&mut tramp, &[passes], &[[1.0, 0.0]], dt_s, &mut m64_mm);

        let mut pelage = [PelageDebrisAttachment {
            body_zone_height_m: 0.45,
            hair_length_m: 0.06,
            fur_roughness_catch: 0.75,
            burr_count_f: 2.0,
            pollen_mass_mg: 0.5,
            mud_mass_kg: 0.0,
            snow_mass_kg: 0.0,
            moisture_tack: 0.2,
            detach_hazard_s_inv: 0.0,
            seed_species_id: 1,
            skl2_zone_bone: 3,
            fauna_entity_id: 1,
        }];
        let mut dropped = [0u32; 1];
        let dropped_seeds = step_pelage_debris_and_epizoochory(
            &mut pelage,
            &[0.42],
            &[25.0],
            &[1.8],
            is_raining,
            dt_s,
            &mut dropped,
        );

        let mut lesions = [PlantWoundKinoGall {
            local_pos_m: [0.0, 1.5, 0.0],
            wound_area_m2: 0.015,
            kino_drip_len_m: 0.05,
            kino_viscosity_pa_s: 12.0,
            kino_cure_frac: 0.1,
            auxin_iaa_conc: 0.6,
            cytokinin_ck_conc: 0.5,
            gall_radius_m: 0.004,
            mine_tunnel_len_m: 0.0,
            green_island_chl: 40.0,
            host_entity_id: 1,
            uv_patch_id: 1,
            lesion_kind: 0,
            active_larva_flag: 1,
        }];
        let active_lesions = step_plant_wound_kino_and_galls(&mut lesions, dt_s);

        let mut prims = [PhyllotaxisPrimordium {
            local_pos_m: [0.0; 3],
            azimuth_rad: 0.0,
            divergence_rad: 0.6,
            scale_factor: 1.0,
            arc_s_norm: 0.0,
            coil_curvature: 0.0,
            uncoil_front_s: 0.5,
            organ_index: 0,
            parent_node: 0,
            organ_kind: 1,
        }; 8];
        evaluate_vogel_phyllotaxis_and_vernation_zero_heap(&mut prims, 0.02, 0.18, 12.0, 0.6);

        let mut xylem = [XylemHydraulicNode {
            psi_xylem_mpa: -1.0,
            psi_min_hist_mpa: -1.0,
            p50_mpa: -2.8,
            vc_slope_a: 2.2,
            plc_frac: 0.0,
            k_max_kg_s_mpa: 0.005,
            turgor_pa: 6.0e5,
            turgor_loss_mpa: -2.2,
            wilt_droop_rad: 0.0,
            curl_curvature_m_inv: 0.0,
            vpd_kpa: 2.1,
            transpiration_kg_s: 0.0008,
            refill_rate_s_inv: 1.0e-5,
            height_z_m: 14.0,
            parent_branch_id: 0,
            state_flags: 0,
        }];
        let cavitated = step_xylem_cavitation_and_wilt(&mut xylem, &[soil_psi], dt_s);

        let mut leaf = LeafSpectralPigments {
            chl_ug_cm2: 46.0,
            car_ug_cm2: 9.0,
            ant_ug_cm2: 2.0,
            water_ewt_cm: 0.015,
            dry_matter_g_cm2: 0.01,
            structure_n: 1.8,
            red_edge_nm: 718.0,
            refl_bands: [0.0; 4],
            senescence_rate: 1.0e-6,
        };
        let mut leaf_refl = [0.0f32; 6];
        let mut leaf_trans = [0.0f32; 6];
        eval_prospect_leaf_emf_bands(&mut leaf, 0.2, dt_s, &mut leaf_refl, &mut leaf_trans);

        let mut hygro = [HygromorphBilayerOrgan {
            thick_passive_m: 0.0004,
            thick_active_m: 0.0005,
            modulus_ratio_n: 5.0,
            diff_alpha_rh: 0.08,
            ref_rh: 0.85,
            internal_rh: 0.7,
            wetting_front_zm: 0.001,
            curvature_m_inv: 0.0,
            twist_pitch_rad: 0.0,
            skl2_scale_bone: 1,
            organ_kind: 1,
            buried_flag: 0,
        }];
        let _hygro_active = step_hygromorph_bilayers(&mut hygro, ambient_rh, 1.0e-6, dt_s);

        let mut bvoc = [BvocBlueHazeCell {
            eps_isoprene_ug_m2_s: 6.5,
            eps_monoterp_ug_m2_s: 1.8,
            eucalypt_lai: 3.2,
            leaf_temp_k,
            par_umol_m2_s: par,
            flux_iso_ug_m2_s: 0.0,
            flux_mono_ug_m2_s: 0.0,
            soa_mass_ug_m3: 2.0,
            blue_scatter_m_inv: 0.0,
            ozone_oxidant_ppb: 38.0,
            cell_xy_idx: 0,
            flags: 0,
        }];
        let mut blue_tau = [0.0f32; 1];
        let _haze_n = step_eucalypt_bvoc_blue_haze(&mut bvoc, 0.002, dt_s, &mut blue_tau);

        let mut underwater = UnderwaterBioOpticsCell {
            cdom_a412_m_inv: cdom_a412,
            cdom_slope_nm_inv: 0.0156,
            chl_water_mg_m3: 1.8,
            turbidity_ntu: 3.5,
            water_depth_m: 2.0,
            band_abs_m_inv: [0.0; 6],
            snell_crit_rad: [0.0; 4],
            cell_xy_idx: 0,
        };
        eval_underwater_cdom_and_snell_window(&mut underwater);

        let mut brewster = BrewsterNocturnalSky {
            surface_ior: 1.333,
            brewster_rad: 0.0,
            reflected_dolp: 0.0,
            polarotaxis_attract: 0.0,
            lunar_phase_rad: 0.4,
            lunar_zenith_rad: 0.7,
            lunar_mag_v: -11.5,
            opp_surge_factor: 1.0,
            airglow_557nm_rayl: 250.0,
            airglow_nir_oh: 120.0,
            zodiacal_flux: 50.0,
            zenith_sky_mag: 21.4,
            stokes_q_water: 0.0,
            stokes_u_water: 0.0,
            night_mode_flag: 1,
            trap_surface_flag: 0,
        };
        eval_brewster_polarization_and_nocturnal_sky(&mut brewster, inc_rad, 120.0);

        let mut sand = [WetSandDilatancyCell {
            void_ratio_e: 0.62,
            void_ratio_max: 0.85,
            dilatancy_angle_rad: 0.14,
            pore_suction_pa: 0.0,
            air_entry_frac: 0.0,
            bearing_boost: 1.0,
            darcy_relax_s: 1.8,
            water_table_depth_m: 0.0,
            shear_impulse: 0.0,
            albedo_lift: 0.0,
            cell_xy_idx: 0,
            active_halo_flag: 0,
        }];
        let active_halos = step_wet_sand_dilatancy(&mut sand, &[sand_shear], dt_s);

        self.charge(160, 0)?;
        Ok(rec(BTreeMap::from([
            ("active_trails".into(), Value::U64(active_trails as u64)),
            ("trampling_plastic_damage".into(), Value::F64(f64::from(tramp[0].plastic_damage))),
            ("trail_m64_delta_mm".into(), Value::I64(i64::from(m64_mm[0]))),
            ("epizoochory_dropped_seeds".into(), Value::U64(u64::from(dropped_seeds))),
            ("active_kino_gall_lesions".into(), Value::U64(active_lesions as u64)),
            ("xylem_cavitated_nodes".into(), Value::U64(cavitated as u64)),
            ("xylem_plc_frac".into(), Value::F64(f64::from(xylem[0].plc_frac))),
            ("prospect_leaf_6band_refl".into(), f32_slice(&leaf_refl)),
            ("hygromorph_curvature_m_inv".into(), Value::F64(f64::from(hygro[0].curvature_m_inv))),
            ("eucalypt_blue_scatter_m_inv".into(), Value::F64(f64::from(bvoc[0].blue_scatter_m_inv))),
            ("underwater_snell_crit_rad".into(), f32_slice(&underwater.snell_crit_rad)),
            ("brewster_reflected_dolp".into(), Value::F64(f64::from(brewster.reflected_dolp))),
            ("wet_sand_active_halos".into(), Value::U64(active_halos as u64)),
            ("wet_sand_bearing_boost".into(), Value::F64(f64::from(sand[0].bearing_boost))),
        ])))
    }

    /// #474 `qualia.biosphere.compile_taxa_catalog_and_holosonic_sector`
    pub(crate) fn compile_taxa_catalog_and_holosonic_sector(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "kingdom",
                "catalog_json",
                "sector_slug",
                "hour_of_day",
                "wind_speed_mps",
                "rain_rate_mm_hr",
                "ambient_temp_c",
                "distance_m",
                "freq_hz",
                "dc_eff_dz_s_inv",
            ],
        )?;
        let kingdom = opt_str(args, "kingdom", "flora")?;
        let sector_slug = opt_str(args, "sector_slug", "east_coast_sclerophyll_01")?;
        let hour = opt_f32(args, "hour_of_day", 6.5, 0.0, 24.0)?;
        let wind_mps = opt_f32(args, "wind_speed_mps", 4.0, 0.0, 60.0)?;
        let rain_mm_hr = opt_f32(args, "rain_rate_mm_hr", 0.0, 0.0, 300.0)?;
        let temp_c = opt_f32(args, "ambient_temp_c", 22.0, -40.0, 55.0)?;
        let dist_m = opt_f32(args, "distance_m", 120.0, 1.0, 10_000.0)?;
        let freq_hz = opt_f32(args, "freq_hz", 2400.0, 20.0, 24_000.0)?;
        let dc_dz = opt_f32(args, "dc_eff_dz_s_inv", 0.04, -1.0, 1.0)?;

        let compiled = match kingdom {
            "flora" => {
                let default_json = r#"[{"taxon_slug":"eucalyptus_pilularis","scientific_name":"Eucalyptus pilularis","family":"Myrtaceae","stratum":"canopy","max_height_m":45.0,"canopy_width_m":18.0,"wood_density_kg_m3":880.0,"sla_m2_per_kg":6.5,"leaf_chlorophyll_ug_cm2":48.0,"leaf_water_ewt_cm":0.016,"leaf_dry_matter_g_cm2":0.012,"fire_strategy":"epicormic"}]"#;
                let json_str = opt_str(args, "catalog_json", default_json)?;
                let entries = parse_flora_catalog_json(json_str)?;
                compile_flora_catalog_manifest(&entries)?
            }
            "fauna" => {
                let default_json = r#"[{"taxon_slug":"macropus_giganteus","scientific_name":"Macropus giganteus","common_name":"Eastern Grey Kangaroo","class":"Mammalia","order":"Diprotodontia","biomechanical_archetype":"saltatorial_macropod","adult_mass_kg":45.0,"body_length_m":1.45,"trophic_guild":"grazer","activity_cycle":"crepuscular","habitat_stratum":"terrestrial"}]"#;
                let json_str = opt_str(args, "catalog_json", default_json)?;
                let entries = parse_fauna_catalog_json(json_str)?;
                compile_fauna_catalog_manifest(&entries)?
            }
            other => return Err(format!("Unsupported kingdom '{other}' (expected flora|fauna)")),
        };

        let mut verified_reviews = 0usize;
        for profile in &compiled.profiles {
            let checklist = build_default_review_checklist(profile, 1, &compiled.catalog_sha256_hex);
            let report = verify_species_authored_review(profile, &checklist)?;
            if report.technical_gates_passed {
                verified_reviews += 1;
            }
        }

        let mut soundscape = BiosphereHolosonicSoundscape::new(sector_slug);
        soundscape.env = SoundscapeEnvironmentState {
            hour_of_day: hour,
            wind_speed_mps: wind_mps,
            rain_rate_mm_hr: rain_mm_hr,
            canopy_cover_01: 0.65,
            ambient_temp_c: temp_c,
        };
        soundscape
            .add_emitter(AcousticStemEmitter {
                emitter_id: 1,
                label: "casuarina_wind".into(),
                guild: AcousticGuildBand::AbioticWind,
                position_m: [12.0, 8.0, 0.0],
                center_freq_hz: 680.0,
                bandwidth_hz: 240.0,
                base_gain_01: 0.65,
                coherence_radius_m: 40.0,
                origin_quin_hash: 0x1001,
            })
            .map_err(str::to_string)?;
        soundscape
            .add_emitter(AcousticStemEmitter {
                emitter_id: 2,
                label: "cicada_chorus".into(),
                guild: AcousticGuildBand::CicadaTymbal,
                position_m: [8.0, 5.0, 4.0],
                center_freq_hz: 4300.0,
                bandwidth_hz: 600.0,
                base_gain_01: 0.85,
                coherence_radius_m: 60.0,
                origin_quin_hash: 0x1002,
            })
            .map_err(str::to_string)?;
        let collisions = soundscape.check_band_occupancy_collisions();
        let token = emit_sonic_token(2, 0x1002, freq_hz, [0.5, 0.5], 0.8, 0.25);

        let mut bio_emitters = [
            BioAcousticEmitter {
                pos_xyz_m: [12.0, 8.0, 0.0],
                dipole_axis: [0.0, 1.0, 0.0],
                carrier_freq_hz: 600.0,
                quality_q: 8.0,
                pulse_rate_hz: 12.0,
                acoustic_power_w: 0.0,
                sac_radius_m: 0.0011,
                sac_strain: 1.0,
                phase_rad: 0.0,
                env_amp: 0.5,
                source_kind: 0,
                host_entity_id: 1,
            },
            BioAcousticEmitter {
                pos_xyz_m: [8.0, 5.0, 4.0],
                dipole_axis: [0.0, 1.0, 0.0],
                carrier_freq_hz: 4300.0,
                quality_q: 8.0,
                pulse_rate_hz: 468.0,
                acoustic_power_w: 0.0,
                sac_radius_m: 0.012,
                sac_strain: 1.0,
                phase_rad: 0.0,
                env_amp: 0.8,
                source_kind: 3,
                host_entity_id: 2,
            },
        ];
        let active_bio = step_bio_acoustic_emitters(
            &mut bio_emitters,
            &[[wind_mps, 0.0, 0.0], [wind_mps, 0.0, 0.0]],
            &[temp_c, temp_c],
            0.05,
        );
        let ray = AcousticRayProfile {
            c_eff_ground_m_s: 343.0,
            dc_eff_dz_s_inv: dc_dz,
            ray_curvature_m_inv: dc_dz / 343.0,
            duct_height_m: 25.0,
            shadow_dist_m: 80.0,
            spreading_exp: 2.0,
            air_abs_db_km_1k: 5.0,
            air_abs_db_km_4k: 28.0,
            forest_scatter_db_m: 0.015,
            ground_impedance_re: 8.0,
            ground_impedance_im: 6.0,
            regime_flags: if dc_dz > 0.0 { 3 } else { 1 },
        };
        let mut delay_s = 0.0f32;
        let loss_db = eval_acoustic_refraction_loss_db(&ray, dist_m, freq_hz, &mut delay_s);

        let catalog_bytes = serde_json::to_vec(&compiled)
            .map_err(|e| format!("Failed serializing compiled taxon catalog: {e}"))?;
        let catalog_res = store_encoded(
            self,
            format!("{sector_slug}_{kingdom}_catalog.json"),
            "application/json",
            catalog_bytes,
        )?;

        self.charge(compiled.entry_count * 64 + 64, 0)?;
        Ok(rec(BTreeMap::from([
            ("catalog_resource".into(), catalog_res),
            ("kingdom".into(), Value::String(kingdom.into())),
            ("entry_count".into(), Value::U64(compiled.entry_count as u64)),
            ("verified_review_gates".into(), Value::U64(verified_reviews as u64)),
            ("catalog_sha256_hex".into(), Value::String(compiled.catalog_sha256_hex)),
            ("active_bio_emitters".into(), Value::U64(active_bio as u64)),
            ("band_collision_count".into(), Value::U64(collisions.len() as u64)),
            ("sonic_token_u64".into(), Value::U64(token.token_u64)),
            ("refraction_loss_db".into(), Value::F64(f64::from(loss_db))),
            ("propagation_delay_s".into(), Value::F64(f64::from(delay_s))),
            ("aeolian_needle_freq_hz".into(), Value::F64(f64::from(bio_emitters[0].carrier_freq_hz))),
        ])))
    }

    /// #475 `qualia.provenance.compile_my_agents_10d_cbld_lineage`
    pub(crate) fn compile_my_agents_10d_cbld_lineage(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "asset_iri",
                "principal_did",
                "directory_scope_id",
                "work_scope",
                "regime",
                "roi_multiplier_bps",
                "royalty_rate_bps",
                "wellfair_review_passed",
                "is_ephemeral_scratch",
                "require_directory_gate",
                "agent_software_id",
                "supply_provider_entity_id",
                "supply_expense_cents",
                "energy_millijoules",
                "compute_seconds",
                "qar_digest",
                "qar_expense_cents",
                "qar_employed",
            ],
        )?;
        let asset_iri = opt_str(args, "asset_iri", "urn:qualia:asset:default")?;
        let principal_did = opt_str(args, "principal_did", "did:qi:natural-person-principal")?;
        let directory_scope_id = opt_str(args, "directory_scope_id", "urn:qualia:directory:studio")?;
        let work_scope_kind = match opt_str(args, "work_scope", "defined_project")? {
            "defined_project" => CooperativeWorkScope10d::DefinedProject,
            "group_work" => CooperativeWorkScope10d::GroupWork,
            "inquiry" => CooperativeWorkScope10d::TopicOrServicePatternInquiry {
                target_statute_or_service_uri: None,
            },
            "bootstrapping" => CooperativeWorkScope10d::FoundationalBootstrappingTranche {
                tranche_id: "tranche-001".into(),
            },
            other => return Err(format!("Unsupported work_scope '{other}'")),
        };
        let regime_str = opt_str(args, "regime", "self_extinguishing_commons")?;
        let roi_bps = opt_usize(args, "roi_multiplier_bps", 20_000, 10_000, 100_000)? as u32;
        let royalty_bps = opt_usize(args, "royalty_rate_bps", 500, 0, 10_000)? as u32;
        let wellfair_passed = crate::boolean(args, "wellfair_review_passed", true)?;
        let is_ephemeral = crate::boolean(args, "is_ephemeral_scratch", false)?;
        let require_dir = crate::boolean(args, "require_directory_gate", true)?;
        let licensing_regime = match regime_str {
            "self_extinguishing_commons" | "regime_a" => {
                DualLicensingRegime10d::SelfExtinguishingCommonsProfile {
                    roi_multiplier_bps: roi_bps,
                    transitioned_to_commons: false,
                }
            }
            "ongoing_commercial_royalty" | "regime_b" => {
                DualLicensingRegime10d::OngoingCommercialRoyaltyProfile {
                    wellfair_fairness_rights_review_passed: wellfair_passed,
                    royalty_rate_bps: royalty_bps,
                    natural_person_humanitarian_exempt: true,
                }
            }
            other => return Err(format!("Unsupported licensing regime '{other}'")),
        };

        let mut agents = Vec::new();
        if let Some(agent_val) = args.get("agent_software_id") {
            let agent_id = crate::text(agent_val)?.to_string();
            let provider_id = opt_str(args, "supply_provider_entity_id", "urn:qualia:supply:compute")?;
            let expense = opt_usize(args, "supply_expense_cents", 0, 0, 1_000_000_000)? as i64;
            let energy_mj = opt_usize(args, "energy_millijoules", 1_000, 0, usize::MAX)? as u64;
            let compute_s = opt_usize(args, "compute_seconds", 10, 0, usize::MAX)? as u64;
            agents.push(ContractedAgent10dReceipt {
                agent_software_id: agent_id,
                supply_provider_entity_id: provider_id.into(),
                token_or_subscription_expense_cents: expense,
                energy_millijoules: energy_mj,
                compute_seconds: compute_s,
                acts_for_principal_did: principal_did.into(),
            });
        }
        let mut qars = Vec::new();
        if let Some(qar_val) = args.get("qar_digest") {
            let digest = crate::text(qar_val)?.to_string();
            let expense = opt_usize(args, "qar_expense_cents", 0, 0, 1_000_000_000)? as i64;
            let employed = crate::boolean(args, "qar_employed", true)?;
            qars.push(QarConstruct10dAttempt {
                qar_digest: digest,
                human_effort_minutes: 30,
                expense_cents: expense,
                energy_millijoules: 500,
                employed_in_final_asset: employed,
            });
        }

        let spec = MyAgents10dProvenanceSpec {
            asset_iri: asset_iri.into(),
            principal_natural_person_did: principal_did.into(),
            attributed_to_dids: vec![principal_did.into()],
            directory_entry_or_scope_id: directory_scope_id.into(),
            social_or_guardianship_relation_ref: None,
            entity_contexts: Vec::new(),
            is_ephemeral_scratch: is_ephemeral,
            require_directory_gate: require_dir,
            contracted_software_agents: agents,
            qar_construct_attempts: qars,
            work_scope_kind,
            licensing_regime,
        };
        let compiled = compile_my_agents_10d_provenance(&spec)?;
        let cbld_sha256 = sha256_hex(&compiled.cbld_bytes);
        let nquin_count = compiled.quins.len();
        let cbld_len = compiled.cbld_bytes.len();
        let cbld_handle = store_encoded(
            self,
            "my_agents_provenance.cbld".into(),
            "application/vnd.qualia.cbld+cbor",
            compiled.cbld_bytes,
        )?;
        let wire_handle = store_encoded(
            self,
            "my_agents_provenance.cborld".into(),
            "application/ld+cbor",
            compiled.cbor_ld_wire_bytes,
        )?;

        self.charge(nquin_count * 16 + 32, 0)?;
        let mut out = BTreeMap::from([
            ("cbld_resource".into(), cbld_handle),
            ("cbor_ld_resource".into(), wire_handle),
            ("nquin_count".into(), Value::U64(nquin_count as u64)),
            ("cbld_bytes_len".into(), Value::U64(cbld_len as u64)),
            ("cbld_sha256_hex".into(), Value::String(cbld_sha256)),
            (
                "total_underlying_creation_cost_cents".into(),
                Value::I64(compiled.total_underlying_creation_cost_cents),
            ),
            ("employed_qar_cost_cents".into(), Value::I64(compiled.employed_qar_cost_cents)),
            ("unemployed_qar_cost_cents".into(), Value::I64(compiled.unemployed_qar_cost_cents)),
        ]);
        if let Some(cap) = compiled.obligation_pool_cap_cents {
            out.insert("obligation_pool_cap_cents".into(), Value::I64(cap));
        }
        Ok(rec(out))
    }
}
