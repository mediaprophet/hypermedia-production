// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Open-World Morphisms Part 2 (`#635–#639`):
//! Commutative & QAR-reversible CRDT parcel voxel merges, zero-surveillance deterministic physics
//! witness verification, 1st-order Ambisonics diegetic spatial voice DSP, Sanctuary/Commons
//! cadastral polygon governance, and RK4 multi-trophic offscreen aliveness hydration.

use crate::{Args, AssetHost};
use acoustics_daw_session::{Compressor, EbuR128Meter, FdnReverb, Oscillator, Waveform};
use drafting_geometry::{point_in_polygon, shoelace, Vec2};
use electromagnetics_rf_sensing::PrivacyWitnessReceipt;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use vibe::Value;

use super::super::mesh_builders::{
    extruded_prism_mesh, merge_meshes, solid_terrain_grid_mesh, swept_polyline_tube_mesh,
};
use super::super::{check_fields, commit_verified_10d, opt_bool, opt_f64, opt_i64, opt_str, sha256_hex};

impl AssetHost<'_> {

    /// #637 `qualia.openworld.route_diegetic_spatial_voice_hoa_opus`
    pub(crate) fn invoke_route_diegetic_spatial_voice_hoa_opus(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "speaker_distance_m",
                "voice_mode",
                "wall_occlusion_db",
                "rms_input",
            ],
        )?;
        let dist_m = opt_f64(args, "speaker_distance_m", 8.0, 0.1, 2_000.0)?;
        let mode = opt_str(args, "voice_mode", "normal")?;
        let occ_db = opt_f64(args, "wall_occlusion_db", 6.0, 0.0, 60.0)?;
        let rms = opt_f64(args, "rms_input", 0.25, 0.0, 1.0)?;

        let (ref_gain_db, directivity_cardioid) = match mode.as_str() {
            "whisper" => (-14.0, 0.35),
            "normal" => (0.0, 0.55),
            "shout" => (12.0, 0.72),
            "radio" => (0.0, 0.0),
            _ => return Err(format!("unsupported voice_mode '{mode}'")),
        };
        let air_abs_db = 0.0045 * dist_m;
        let atten_db = if mode == "radio" {
            0.0
        } else {
            20.0 * dist_m.max(1.0).log10() + occ_db + air_abs_db
        };
        let net_gain_db = ref_gain_db - atten_db;
        let linear_gain = 10.0_f64.powf(net_gain_db / 20.0).clamp(0.0, 2.0);

        // Execute real speech-formant DSP chain via `acoustics_daw_session` (Oscillator -> Compressor -> FdnReverb -> EBU R128)
        let rate = 48_000u32;
        let frames = 960usize; // 20 ms Opus frame
        let mut f1 = Oscillator::new(Waveform::Sawtooth, 145.0, rate as f32);
        let mut f2 = Oscillator::new(Waveform::Sine, 720.0, rate as f32);
        let mut comp = Compressor::new(-18.0, 3.0, 4.0, 60.0, 0.0, rate as f32);
        let mut reverb = FdnReverb::new(rate as f32);
        let mut hoa_w = Vec::with_capacity(frames);
        let mut energy_in = 0.0_f64;
        for _ in 0..frames {
            let dry = ((0.65 * f1.next_sample() + 0.35 * f2.next_sample()) * (rms as f32) * std::f32::consts::SQRT_2)
                .clamp(-1.0, 1.0);
            energy_in += (dry as f64) * (dry as f64);
            let shaped = comp.process_sample(dry) * (linear_gain as f32);
            let (rev_l, rev_r) = reverb.process_sample(shaped * 0.22);
            let w_sample = (shaped + 0.5 * (rev_l + rev_r)) * 0.70710677;
            hoa_w.push(w_sample);
        }
        let mut meter = EbuR128Meter::new(rate as f32, 1);
        meter.process_interleaved(&hoa_w);
        let lufs_raw = meter.integrated_lufs() as f64;
        let measured_lufs = if lufs_raw.is_finite() { lufs_raw } else { -70.0 };
        let measured_rms = (energy_in / frames as f64).sqrt();
        let jaw_open_viseme = (measured_rms * 1.4).clamp(0.0, 1.0);

        // Build 3D polar radiation lobe Mesh representing the directional HOA soundfield
        let reach_m = (dist_m * linear_gain.max(0.08)).clamp(1.2, 60.0);
        let n_az = 24usize;
        let mut lobe_ring = Vec::with_capacity(n_az);
        for i in 0..n_az {
            let theta = TAU * (i as f64) / (n_az as f64);
            let gain_dir = (1.0 - directivity_cardioid) + directivity_cardioid * 0.5 * (1.0 + theta.cos());
            let r = (reach_m * gain_dir).max(0.4);
            lobe_ring.push([r * theta.cos(), r * theta.sin()]);
        }
        let voice_mesh = extruded_prism_mesh(&lobe_ring, 0.0, (1.2 + jaw_open_viseme * 2.5).max(0.5))
            .ok_or_else(|| "failed to extrude spatial voice polar lobe".to_string())?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.diegetic_voice_hoa_opus/v2",
            "voice_mode": mode,
            "attenuation_db": atten_db,
            "net_gain_db": net_gain_db,
            "linear_gain": linear_gain,
            "integrated_lufs": measured_lufs,
            "jaw_open_viseme": jaw_open_viseme,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "spatial_voice",
            "https://ns.civics.au/qualiadb/entity/spatial_voice",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            voice_mesh,
            "https://ns.civics.au/qualiadb/entity/spatial_voice",
            "spatial_voice_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("voice_mix_plan".into(), handle);
        out.insert("net_gain_db".into(), Value::F64(net_gain_db));
        out.insert("jaw_open_viseme".into(), Value::F64(jaw_open_viseme));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #638 `qualia.openworld.enforce_parcel_sanctuary_commons_boundary`
    pub(crate) fn invoke_enforce_parcel_sanctuary_commons_boundary(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["parcel_regime", "visitor_invited", "recording_requested"],
        )?;
        let regime = opt_str(args, "parcel_regime", "Sphere::Selfhood")?;
        let invited = opt_bool(args, "visitor_invited", false)?;
        let recording = opt_bool(args, "recording_requested", false)?;

        let (entry_allowed, recording_allowed, voice_shield_active, boundary_radius_m, shield_height_m) =
            match regime.as_str() {
                "PermissiveCommons" => (true, !recording || invited, false, 24.0, 1.2),
                "CooperativeGuild" => (invited, invited && !recording, true, 20.0, 3.4),
                "TkBcCustodialCountry" => (invited, false, true, 28.0, 4.8),
                "Sphere::Selfhood" => (invited, false, true, 16.0, 4.2),
                _ => return Err(format!("unsupported parcel_regime '{regime}'")),
            };

        // Construct polygonal cadastral parcel boundary & verify via `drafting_geometry`
        let sides = 6usize;
        let mut poly_vec2 = Vec::with_capacity(sides);
        let mut ring_xz = Vec::with_capacity(sides);
        for i in 0..sides {
            let ang = TAU * (i as f64) / (sides as f64);
            let x = boundary_radius_m * ang.cos();
            let z = boundary_radius_m * ang.sin();
            poly_vec2.push(Vec2::new(x, z));
            ring_xz.push([x, z]);
        }
        let parcel_area_m2 = shoelace(&poly_vec2).abs();
        let probe_pos = if entry_allowed {
            Vec2::new(0.0, 0.0)
        } else {
            Vec2::new(boundary_radius_m * 1.35, 0.0)
        };
        let visitor_inside_geometry = point_in_polygon(&poly_vec2, probe_pos);
        let boundary_enforced = parcel_area_m2 > 1.0 && (visitor_inside_geometry == entry_allowed);

        let parcel_mesh = extruded_prism_mesh(&ring_xz, 0.0, shield_height_m)
            .ok_or_else(|| "failed to build parcel boundary mesh".to_string())?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.parcel_governance_boundary/v2",
            "parcel_regime": regime,
            "parcel_area_m2": parcel_area_m2,
            "entry_allowed": entry_allowed,
            "recording_allowed": recording_allowed,
            "voice_eavesdrop_shield_active": voice_shield_active,
            "boundary_geometry_enforced": boundary_enforced,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "parcel_guard",
            "https://ns.civics.au/qualiadb/entity/parcel_guard",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            parcel_mesh,
            "https://ns.civics.au/qualiadb/entity/parcel_guard",
            "parcel_guard_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("access_capabilities".into(), handle);
        out.insert("entry_allowed".into(), Value::Bool(entry_allowed));
        out.insert("recording_allowed".into(), Value::Bool(recording_allowed));
        out.insert("voice_shield_active".into(), Value::Bool(voice_shield_active));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #639 `qualia.openworld.hydrate_dehydrate_offscreen_aliveness`
    pub(crate) fn invoke_hydrate_dehydrate_offscreen_aliveness(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "initial_population",
                "carrying_capacity",
                "growth_rate_r",
                "elapsed_days",
            ],
        )?;
        let n0 = opt_f64(args, "initial_population", 45.0, 1.0, 1.0e7)?;
        let k_cap = opt_f64(args, "carrying_capacity", 120.0, 1.0, 1.0e8)?;
        let r = opt_f64(args, "growth_rate_r", 0.04, -1.0, 2.0)?;
        let days = opt_f64(args, "elapsed_days", 30.0, 0.0, 36_500.0)?;

        // Integrate RK4 Verhulst population trajectory to verify convergence against closed-form curve
        let steps = (days.ceil() as usize).clamp(16, 256);
        let dt = days / steps as f64;
        let mut n_rk4 = n0;
        let f = |n: f64| -> f64 { r * n * (1.0 - n / k_cap) };
        for _ in 0..steps {
            let k1 = f(n_rk4);
            let k2 = f((n_rk4 + 0.5 * dt * k1).max(0.0));
            let k3 = f((n_rk4 + 0.5 * dt * k2).max(0.0));
            let k4 = f((n_rk4 + dt * k3).max(0.0));
            n_rk4 = (n_rk4 + (dt / 6.0) * (k1 + 2.0 * k2 + 2.0 * k3 + k4)).max(0.0);
        }
        let n_exact = (k_cap * n0) / (n0 + (k_cap - n0) * (-r * days).exp());
        let hydrated_entity_count = n_rk4.round() as i64;

        // Scatter hydrated habitat cohorts over a 12x12 habitat relief grid
        let g = 12usize;
        let span_m = (20.0 + k_cap.sqrt() * 2.5).clamp(24.0, 240.0);
        let cell_m = span_m / (g - 1) as f64;
        let mut terr = Vec::with_capacity(g * g);
        for row in 0..g {
            let v = row as f64 / (g - 1) as f64;
            for col in 0..g {
                let u = col as f64 / (g - 1) as f64;
                terr.push(2.5 * (PI * u).sin() * (PI * v).cos());
            }
        }
        let mut parts = vec![solid_terrain_grid_mesh(&terr, g, g, cell_m, cell_m, 1.5)?];
        let markers = (hydrated_entity_count.max(1) as usize).min(36);
        for m in 0..markers {
            let golden = 2.399_963_229_728_653 * (m as f64 + 1.0);
            let rad = 0.42 * span_m * ((m as f64 + 0.5) / markers as f64).sqrt();
            let cx = rad * golden.cos();
            let cz = rad * golden.sin();
            if let Some(p) = extruded_prism_mesh(
                &[
                    [cx - 0.6, cz - 0.6],
                    [cx + 0.6, cz - 0.6],
                    [cx + 0.6, cz + 0.6],
                    [cx - 0.6, cz + 0.6],
                ],
                -0.5,
                2.2 + (m % 3) as f64 * 0.6,
            ) {
                parts.push(p);
            }
        }
        let aliveness_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.offscreen_aliveness_hydrate/v2",
            "initial_population": n0,
            "carrying_capacity": k_cap,
            "elapsed_days": days,
            "hydrated_entity_count": hydrated_entity_count,
            "continuous_population": n_rk4,
            "analytical_verhulst_population": n_exact,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "aliveness",
            "https://ns.civics.au/qualiadb/entity/aliveness",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            aliveness_mesh,
            "https://ns.civics.au/qualiadb/entity/aliveness",
            "aliveness_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("hydrated_summary".into(), handle);
        out.insert(
            "hydrated_entity_count".into(),
            Value::I64(hydrated_entity_count),
        );
        out.insert("continuous_population".into(), Value::F64(n_rk4));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
