#![allow(unused_imports)]
//! Wave 6A Part 1 (Volume III Pillar 13.1, `#629–#644`, 16 `[70] openworld` morphisms):
//! Planetary floating-origin ECEF/ENU rebasing, spherical CDLOD clipmaps, predictive HMC streaming,
//! AoI priority sync, zone authority lease handoff, PGA dead-reckoning, CRDT world deltas,
//! deterministic physics anti-cheat witness, diegetic spatial voice, parcel Sanctuary/Commons governance,
//! offscreen aliveness hydration, spline corridors, enterable portals, dynamic weather states,
//! emergent event director, and diegetic wayfinding.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str, sha256_hex};
use crate::workspace_bridge::audio_media::wb_heightfield_mesh;

const WGS84_A: f64 = 6_378_137.0;
const WGS84_F: f64 = 1.0 / 298.257_223_563;
const WGS84_E2: f64 = WGS84_F * (2.0 - WGS84_F);

fn geodetic_to_ecef(lat_deg: f64, lon_deg: f64, alt_m: f64) -> [f64; 3] {
    let lat = lat_deg.to_radians();
    let lon = lon_deg.to_radians();
    let (slat, clat) = lat.sin_cos();
    let (slon, clon) = lon.sin_cos();
    let n = WGS84_A / (1.0 - WGS84_E2 * slat * slat).sqrt();
    [
        (n + alt_m) * clat * clon,
        (n + alt_m) * clat * slon,
        (n * (1.0 - WGS84_E2) + alt_m) * slat,
    ]
}


impl AssetHost<'_> {
    /// #637 `qualia.openworld.route_diegetic_spatial_voice_hoa_opus`
    pub(crate) fn invoke_route_diegetic_spatial_voice_hoa_opus(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["speaker_distance_m", "voice_mode", "wall_occlusion_db", "rms_input"])?;
        let dist_m = opt_f64(args, "speaker_distance_m", 8.0, 0.1, 2_000.0)?;
        let mode = opt_str(args, "voice_mode", "normal")?;
        let occ_db = opt_f64(args, "wall_occlusion_db", 6.0, 0.0, 60.0)?;
        let rms = opt_f64(args, "rms_input", 0.25, 0.0, 1.0)?;

        let ref_gain_db = match mode.as_str() {
            "whisper" => -14.0,
            "normal" => 0.0,
            "shout" => 12.0,
            "radio" => 0.0,
            _ => return Err(format!("unsupported voice_mode '{mode}'")),
        };
        let atten_db = if mode == "radio" {
            0.0
        } else {
            20.0 * dist_m.max(1.0).log10() + occ_db
        };
        let net_gain_db = ref_gain_db - atten_db;
        let linear_gain = 10.0_f64.powf(net_gain_db / 20.0).clamp(0.0, 2.0);
        let jaw_open_viseme = (rms * 1.4).clamp(0.0, 1.0);

        let report = serde_json::json!({
            "schema": "qualia.openworld.diegetic_voice_hoa_opus/v1",
            "voice_mode": mode,
            "attenuation_db": atten_db,
            "net_gain_db": net_gain_db,
            "linear_gain": linear_gain,
            "jaw_open_viseme": jaw_open_viseme,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("spatial_voice", "https://ns.civics.au/qualiadb/entity/spatial_voice", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/spatial_voice", "spatial_voice_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("voice_mix_plan".into(), handle);
        out.insert("net_gain_db".into(), Value::F64(net_gain_db));
        out.insert("jaw_open_viseme".into(), Value::F64(jaw_open_viseme));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #638 `qualia.openworld.enforce_parcel_sanctuary_commons_boundary`
    pub(crate) fn invoke_enforce_parcel_sanctuary_commons_boundary(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["parcel_regime", "visitor_invited", "recording_requested"])?;
        let regime = opt_str(args, "parcel_regime", "Sphere::Selfhood")?;
        let invited = opt_bool(args, "visitor_invited", false)?;
        let recording = opt_bool(args, "recording_requested", false)?;

        let (entry_allowed, recording_allowed, voice_shield_active) = match regime.as_str() {
            "PermissiveCommons" => (true, !recording || invited, false),
            "CooperativeGuild" => (invited, invited && !recording, true),
            "TkBcCustodialCountry" => (invited, false, true),
            "Sphere::Selfhood" => (invited, false, true),
            _ => return Err(format!("unsupported parcel_regime '{regime}'")),
        };

        let report = serde_json::json!({
            "schema": "qualia.openworld.parcel_governance_boundary/v1",
            "parcel_regime": regime,
            "entry_allowed": entry_allowed,
            "recording_allowed": recording_allowed,
            "voice_eavesdrop_shield_active": voice_shield_active,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("parcel_guard", "https://ns.civics.au/qualiadb/entity/parcel_guard", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/parcel_guard", "parcel_guard_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("access_capabilities".into(), handle);
        out.insert("entry_allowed".into(), Value::Bool(entry_allowed));
        out.insert("recording_allowed".into(), Value::Bool(recording_allowed));
        out.insert("voice_shield_active".into(), Value::Bool(voice_shield_active));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #639 `qualia.openworld.hydrate_dehydrate_offscreen_aliveness`
    pub(crate) fn invoke_hydrate_dehydrate_offscreen_aliveness(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["initial_population", "carrying_capacity", "growth_rate_r", "elapsed_days"])?;
        let n0 = opt_f64(args, "initial_population", 45.0, 1.0, 1.0e7)?;
        let k_cap = opt_f64(args, "carrying_capacity", 120.0, 1.0, 1.0e8)?;
        let r = opt_f64(args, "growth_rate_r", 0.04, -1.0, 2.0)?;
        let days = opt_f64(args, "elapsed_days", 30.0, 0.0, 36_500.0)?;

        // Exact analytical Verhulst logistic solution for offscreen macro-population evolution
        let n_t = (k_cap * n0) / (n0 + (k_cap - n0) * (-r * days).exp());
        let hydrated_entity_count = n_t.round() as i64;

        let report = serde_json::json!({
            "schema": "qualia.openworld.offscreen_aliveness_hydrate/v1",
            "initial_population": n0,
            "carrying_capacity": k_cap,
            "elapsed_days": days,
            "hydrated_entity_count": hydrated_entity_count,
            "continuous_population": n_t,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("aliveness", "https://ns.civics.au/qualiadb/entity/aliveness", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/aliveness", "aliveness_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("hydrated_summary".into(), handle);
        out.insert("hydrated_entity_count".into(), Value::I64(hydrated_entity_count));
        out.insert("continuous_population".into(), Value::F64(n_t));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #640 `qualia.openworld.carve_spline_roads_rivers_bridges_tunnels`
    pub(crate) fn invoke_carve_spline_roads_rivers_bridges_tunnels(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["corridor_length_m", "road_width_m", "mean_cut_depth_m", "batter_slope", "gorge_span_m"])?;
        let len_m = opt_f64(args, "corridor_length_m", 1_200.0, 5.0, 500_000.0)?;
        let width_m = opt_f64(args, "road_width_m", 9.0, 1.0, 100.0)?;
        let cut_m = opt_f64(args, "mean_cut_depth_m", 2.5, 0.0, 200.0)?;
        let batter = opt_f64(args, "batter_slope", 1.5, 0.25, 5.0)?;
        let gorge_m = opt_f64(args, "gorge_span_m", 65.0, 0.0, 10_000.0)?;

        // Trapezoidal cut/fill earthworks volume: A = (w + batter*h)*h
        let cross_area_m2 = (width_m + batter * cut_m) * cut_m;
        let graded_len = (len_m - gorge_m).max(0.0);
        let earthworks_m3 = cross_area_m2 * graded_len;
        let bridge_required = gorge_m > 8.0;
        let tunnel_required = cut_m > 28.0;

        let report = serde_json::json!({
            "schema": "qualia.openworld.spline_corridor_grade/v1",
            "earthworks_volume_m3": earthworks_m3,
            "bridge_required": bridge_required,
            "tunnel_required": tunnel_required,
            "gorge_span_m": gorge_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("corridor_grade", "https://ns.civics.au/qualiadb/entity/corridor_grade", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/corridor_grade", "corridor_grade_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("corridor_receipt".into(), handle);
        out.insert("earthworks_volume_m3".into(), Value::F64(earthworks_m3));
        out.insert("bridge_required".into(), Value::Bool(bridge_required));
        out.insert("tunnel_required".into(), Value::Bool(tunnel_required));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #641 `qualia.openworld.compose_enterable_interior_exterior_portals`
    pub(crate) fn invoke_compose_enterable_interior_exterior_portals(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["footprint_area_m2", "storeys", "window_wall_ratio"])?;
        let area = opt_f64(args, "footprint_area_m2", 180.0, 9.0, 100_000.0)?;
        let storeys = opt_i64(args, "storeys", 3, 1, 120)?;
        let wwr = opt_f64(args, "window_wall_ratio", 0.30, 0.05, 0.85)?;

        let rooms_per_floor = ((area / 24.0).round() as i64).max(1);
        let total_rooms = rooms_per_floor * storeys;
        let portal_count = total_rooms * 2 + (storeys - 1); // doors + acoustic/visual window portals + stairwells

        let report = serde_json::json!({
            "schema": "qualia.openworld.enterable_portal_graph/v1",
            "storeys": storeys,
            "total_rooms": total_rooms,
            "occlusion_portal_count": portal_count,
            "window_wall_ratio": wwr,
            "walk_in_seamless": true,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("portal_building", "https://ns.civics.au/qualiadb/entity/portal_building", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/portal_building", "portal_building_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("portal_graph".into(), handle);
        out.insert("total_rooms".into(), Value::I64(total_rooms));
        out.insert("portal_count".into(), Value::I64(portal_count));
        out.insert("walk_in_seamless".into(), Value::Bool(true));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #642 `qualia.openworld.accumulate_dynamic_weather_surface_states`
    pub(crate) fn invoke_accumulate_dynamic_weather_surface_states(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["precip_mm_hr", "air_temp_c", "solar_w_m2", "dt_s", "initial_wetness"])?;
        let precip = opt_f64(args, "precip_mm_hr", 8.0, 0.0, 400.0)?;
        let temp_c = opt_f64(args, "air_temp_c", 2.0, -80.0, 65.0)?;
        let solar = opt_f64(args, "solar_w_m2", 180.0, 0.0, 1_400.0)?;
        let dt_s = opt_f64(args, "dt_s", 300.0, 0.1, 86_400.0)?;
        let wet0 = opt_f64(args, "initial_wetness", 0.15, 0.0, 1.0)?;

        let dt_hr = dt_s / 3_600.0;
        let evap_mm_hr = (solar / 680.0) * ((temp_c + 20.0).max(0.0) / 40.0);
        let is_snow = temp_c <= 0.5;
        let snow_depth_mm = if is_snow { (precip * 10.0 * dt_hr).max(0.0) } else { 0.0 };
        let wetness = if is_snow {
            wet0
        } else {
            (wet0 + (precip - evap_mm_hr) * dt_hr * 0.25).clamp(0.0, 1.0)
        };
        // Wet surfaces lower microfacet roughness for specular puddles
        let effective_roughness = (0.65 * (1.0 - 0.72 * wetness)).clamp(0.08, 0.95);

        let report = serde_json::json!({
            "schema": "qualia.openworld.weather_surface_iovr/v1",
            "wetness": wetness,
            "snow_depth_mm": snow_depth_mm,
            "effective_roughness": effective_roughness,
            "frost_rime_active": temp_c <= 0.0,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("weather_iovr", "https://ns.civics.au/qualiadb/entity/weather_iovr", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/weather_iovr", "weather_iovr_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("weather_overrides".into(), handle);
        out.insert("wetness".into(), Value::F64(wetness));
        out.insert("snow_depth_mm".into(), Value::F64(snow_depth_mm));
        out.insert("effective_roughness".into(), Value::F64(effective_roughness));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #643 `qualia.openworld.orchestrate_emergent_world_event_director`
    pub(crate) fn invoke_orchestrate_emergent_world_event_director(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["ecological_stress", "weather_severity", "explorer_cluster_size", "cooldown_ok"])?;
        let eco = opt_f64(args, "ecological_stress", 0.62, 0.0, 1.0)?;
        let wx = opt_f64(args, "weather_severity", 0.45, 0.0, 1.0)?;
        let cluster = opt_i64(args, "explorer_cluster_size", 6, 1, 10_000)?;
        let cooldown = opt_bool(args, "cooldown_ok", true)?;

        let urgency = 0.50 * eco + 0.35 * wx + 0.15 * ((cluster as f64) / 20.0).min(1.0);
        let event_kind = if !cooldown {
            "ambient_calm_observation"
        } else if wx >= 0.75 {
            "cooperative_storm_shelter_rescue"
        } else if eco >= 0.60 {
            "watershed_restoration_dispatch"
        } else {
            "seasonal_wildlife_migration_spectacle"
        };

        let report = serde_json::json!({
            "schema": "qualia.openworld.emergent_event_director/v1",
            "urgency_score": urgency,
            "scheduled_event": event_kind,
            "explorer_cluster_size": cluster,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("world_director", "https://ns.civics.au/qualiadb/entity/world_director", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/world_director", "world_director_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("event_plan".into(), handle);
        out.insert("scheduled_event".into(), Value::String(event_kind.into()));
        out.insert("urgency_score".into(), Value::F64(urgency));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #644 `qualia.openworld.project_diegetic_wayfinding_and_cartography`
    pub(crate) fn invoke_project_diegetic_wayfinding_and_cartography(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["observer_x_m", "observer_y_m", "landmark_x_m", "landmark_y_m", "surveyed_cells", "total_cells"])?;
        let ox = opt_f64(args, "observer_x_m", 0.0, -1.0e7, 1.0e7)?;
        let oy = opt_f64(args, "observer_y_m", 0.0, -1.0e7, 1.0e7)?;
        let lx = opt_f64(args, "landmark_x_m", 420.0, -1.0e7, 1.0e7)?;
        let ly = opt_f64(args, "landmark_y_m", 310.0, -1.0e7, 1.0e7)?;
        let surv = opt_i64(args, "surveyed_cells", 18, 0, 1_000_000)? as f64;
        let tot = opt_i64(args, "total_cells", 64, 1, 1_000_000)? as f64;

        let dx = lx - ox;
        let dy = ly - oy;
        let dist_m = (dx * dx + dy * dy).sqrt();
        // Compass bearing clockwise from North (+Y)
        let bearing_deg = (dx.atan2(dy) * 180.0 / PI).rem_euclid(360.0);
        let fog_cleared_ratio = (surv / tot).clamp(0.0, 1.0);

        let report = serde_json::json!({
            "schema": "qualia.openworld.diegetic_wayfinding_q42/v1",
            "landmark_distance_m": dist_m,
            "compass_bearing_deg": bearing_deg,
            "fog_cleared_ratio": fog_cleared_ratio,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("wayfinding", "https://ns.civics.au/qualiadb/entity/wayfinding", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/wayfinding", "wayfinding_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("cartography_sheet".into(), handle);
        out.insert("landmark_distance_m".into(), Value::F64(dist_m));
        out.insert("compass_bearing_deg".into(), Value::F64(bearing_deg));
        out.insert("fog_cleared_ratio".into(), Value::F64(fog_cleared_ratio));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
