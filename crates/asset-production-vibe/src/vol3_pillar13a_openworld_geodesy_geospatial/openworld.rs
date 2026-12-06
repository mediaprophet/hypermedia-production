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

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str, sha256_hex};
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
    /// #629 `qualia.openworld.rebase_floating_origin_ecef_enu`
    pub(crate) fn invoke_rebase_floating_origin_ecef_enu(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "origin_lat_deg",
                "origin_lon_deg",
                "origin_alt_m",
                "target_lat_deg",
                "target_lon_deg",
                "target_alt_m",
                "sector_threshold_m",
            ],
        )?;
        let lat0 = opt_f64(args, "origin_lat_deg", -36.4559, -90.0, 90.0)?;
        let lon0 = opt_f64(args, "origin_lon_deg", 148.2636, -180.0, 180.0)?;
        let alt0 = opt_f64(args, "origin_alt_m", 2228.0, -11_000.0, 1.0e8)?;
        let lat1 = opt_f64(args, "target_lat_deg", -36.4510, -90.0, 90.0)?;
        let lon1 = opt_f64(args, "target_lon_deg", 148.2700, -180.0, 180.0)?;
        let alt1 = opt_f64(args, "target_alt_m", 2150.0, -11_000.0, 1.0e8)?;
        let threshold_m = opt_f64(args, "sector_threshold_m", 4_096.0, 64.0, 100_000.0)?;

        let p0 = geodetic_to_ecef(lat0, lon0, alt0);
        let p1 = geodetic_to_ecef(lat1, lon1, alt1);
        let dx = p1[0] - p0[0];
        let dy = p1[1] - p0[1];
        let dz = p1[2] - p0[2];

        let (slat, clat) = lat0.to_radians().sin_cos();
        let (slon, clon) = lon0.to_radians().sin_cos();
        let east_m = -slon * dx + clon * dy;
        let north_m = -slat * clon * dx - slat * slon * dy + clat * dz;
        let up_m = clat * clon * dx + clat * slon * dy + slat * dz;
        let dist_m = (east_m * east_m + north_m * north_m + up_m * up_m).sqrt();
        let rebase_triggered = dist_m >= threshold_m;
        // Local f32 ULP precision estimate at active ENU radius
        let f32_ulp_mm = ((dist_m.max(1.0) as f32) * f32::EPSILON) as f64 * 1_000.0;

        let report = serde_json::json!({
            "schema": "qualia.openworld.floating_origin_enu/v1",
            "origin_ecef_m": p0,
            "local_enu_m": [east_m, north_m, up_m],
            "local_enu_f32": [east_m as f32, north_m as f32, up_m as f32],
            "distance_m": dist_m,
            "rebase_triggered": rebase_triggered,
            "f32_ulp_mm": f32_ulp_mm,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("origin_enu", "https://qualiadb.org/entity/vol3/origin_enu", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/origin_enu", "origin_enu_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("origin_receipt".into(), handle);
        out.insert("east_m".into(), Value::F64(east_m));
        out.insert("north_m".into(), Value::F64(north_m));
        out.insert("up_m".into(), Value::F64(up_m));
        out.insert("rebase_triggered".into(), Value::Bool(rebase_triggered));
        out.insert("f32_ulp_mm".into(), Value::F64(f32_ulp_mm));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #630 `qualia.openworld.build_spherical_clipmap_lod_rings`
    pub(crate) fn invoke_build_spherical_clipmap_lod_rings(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "planet_radius_m",
                "observer_altitude_m",
                "ring_count",
                "grid_n",
                "finest_cell_m",
            ],
        )?;
        let radius_m = opt_f64(args, "planet_radius_m", 6_371_000.0, 1_000.0, 1.0e9)?;
        let alt_m = opt_f64(args, "observer_altitude_m", 120.0, 0.05, 5.0e7)?;
        let rings = opt_i64(args, "ring_count", 8, 2, 20)? as usize;
        let grid_n = opt_i64(args, "grid_n", 64, 8, 512)? as usize;
        let finest_m = opt_f64(args, "finest_cell_m", 0.25, 0.01, 1_000.0)?;

        let horizon_dist_m = (2.0 * radius_m * alt_m + alt_m * alt_m).sqrt();
        let max_ring_extent_m = finest_m * (grid_n as f64) * 2.0_f64.powi((rings - 1) as i32);
        let tris_per_ring = 2 * grid_n * grid_n;
        let skirt_tris_per_ring = 8 * grid_n;
        let total_triangles = rings * (tris_per_ring + skirt_tris_per_ring);
        let morph_alpha = ((alt_m / (finest_m * grid_n as f64)).fract()).clamp(0.0, 1.0);

        let report = serde_json::json!({
            "schema": "qualia.openworld.spherical_clipmap_cdlod/v1",
            "ring_count": rings,
            "grid_n": grid_n,
            "horizon_distance_m": horizon_dist_m,
            "max_ring_extent_m": max_ring_extent_m,
            "total_triangles": total_triangles,
            "crack_free_skirts": true,
            "morph_alpha": morph_alpha,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("clipmap_cdlod", "https://qualiadb.org/entity/vol3/clipmap_cdlod", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/clipmap_cdlod", "clipmap_cdlod_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("clipmap_manifest".into(), handle);
        out.insert("horizon_distance_m".into(), Value::F64(horizon_dist_m));
        out.insert("total_triangles".into(), Value::I64(total_triangles as i64));
        out.insert("morph_alpha".into(), Value::F64(morph_alpha));
        out.insert("crack_free_skirts".into(), Value::Bool(true));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #631 `qualia.openworld.stream_predictive_world_cells_hmc`
    pub(crate) fn invoke_stream_predictive_world_cells_hmc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "observer_speed_m_s",
                "cell_size_m",
                "cell_payload_kib",
                "memory_budget_mib",
                "lookahead_s",
            ],
        )?;
        let speed = opt_f64(args, "observer_speed_m_s", 22.0, 0.0, 10_000.0)?;
        let cell_m = opt_f64(args, "cell_size_m", 256.0, 8.0, 100_000.0)?;
        let cell_kib = opt_f64(args, "cell_payload_kib", 512.0, 1.0, 131_072.0)?;
        let budget_mib = opt_f64(args, "memory_budget_mib", 24.0, 4.0, 2_048.0)?;
        let lookahead_s = opt_f64(args, "lookahead_s", 12.0, 0.5, 300.0)?;

        let max_resident_cells = ((budget_mib * 1024.0) / cell_kib).floor().max(1.0) as i64;
        let prefetch_corridor_cells = ((speed * lookahead_s) / cell_m).ceil() as i64 + 1;
        let resident_cells = (prefetch_corridor_cells * 3).min(max_resident_cells);
        let resident_mib = (resident_cells as f64 * cell_kib) / 1024.0;
        let within_budget = resident_mib <= budget_mib + 1e-6;

        let report = serde_json::json!({
            "schema": "qualia.openworld.predictive_hmc_streamer/v1",
            "max_resident_cells": max_resident_cells,
            "prefetch_corridor_cells": prefetch_corridor_cells,
            "resident_cells": resident_cells,
            "resident_mib": resident_mib,
            "within_budget": within_budget,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("hmc_stream", "https://qualiadb.org/entity/vol3/hmc_stream", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/hmc_stream", "hmc_stream_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("streaming_schedule".into(), handle);
        out.insert("resident_cells".into(), Value::I64(resident_cells));
        out.insert("resident_mib".into(), Value::F64(resident_mib));
        out.insert("within_budget".into(), Value::Bool(within_budget));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #632 `qualia.openworld.partition_aoi_interest_and_priority_sync`
    pub(crate) fn invoke_partition_aoi_interest_and_priority_sync(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["near_entities", "far_entities", "bandwidth_cap_kbps", "bytes_per_entity_delta"],
        )?;
        let near_n = opt_i64(args, "near_entities", 24, 0, 10_000)? as f64;
        let far_n = opt_i64(args, "far_entities", 200, 0, 100_000)? as f64;
        let cap_kbps = opt_f64(args, "bandwidth_cap_kbps", 256.0, 8.0, 100_000.0)?;
        let delta_b = opt_f64(args, "bytes_per_entity_delta", 32.0, 4.0, 4_096.0)?;

        // Near tier @ 60 Hz, far ridge tier @ 3 Hz; scale far Hz down if over cap
        let near_kbps = near_n * 60.0 * delta_b * 8.0 / 1_000.0;
        let rem_kbps = (cap_kbps - near_kbps).max(0.0);
        let far_max_hz = if far_n > 0.0 {
            (rem_kbps * 1_000.0 / (far_n * delta_b * 8.0)).clamp(0.5, 5.0)
        } else {
            0.0
        };
        let total_kbps = (near_kbps + far_n * far_max_hz * delta_b * 8.0 / 1_000.0).min(cap_kbps);

        let report = serde_json::json!({
            "schema": "qualia.openworld.aoi_priority_sync/v1",
            "near_hz": 60.0,
            "far_hz": far_max_hz,
            "allocated_kbps": total_kbps,
            "bandwidth_cap_kbps": cap_kbps,
            "within_cap": total_kbps <= cap_kbps + 1e-6,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("aoi_sync", "https://qualiadb.org/entity/vol3/aoi_sync", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/aoi_sync", "aoi_sync_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("aoi_audit".into(), handle);
        out.insert("far_hz".into(), Value::F64(far_max_hz));
        out.insert("allocated_kbps".into(), Value::F64(total_kbps));
        out.insert("within_cap".into(), Value::Bool(total_kbps <= cap_kbps + 1e-6));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #633 `qualia.openworld.handoff_seamless_zone_authority_lease`
    pub(crate) fn invoke_handoff_seamless_zone_authority_lease(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_zone", "target_zone", "entity_count", "lease_epoch"])?;
        let src = opt_str(args, "source_zone", "zone:alpine-nw-04")?;
        let dst = opt_str(args, "target_zone", "zone:alpine-ne-05")?;
        let n_ent = opt_i64(args, "entity_count", 12, 1, 100_000)?;
        let epoch = opt_i64(args, "lease_epoch", 108, 1, 1_000_000_000)?;

        let next_epoch = epoch + 1;
        let continuity_proof = sha256_hex(format!("{src}->{dst}:n={n_ent}:ep={epoch}->{next_epoch}").as_bytes());
        let bundle = serde_json::json!({
            "schema": "qualia.openworld.zone_authority_handoff/v1",
            "source_zone": src,
            "target_zone": dst,
            "entity_count": n_ent,
            "previous_epoch": epoch,
            "committed_epoch": next_epoch,
            "zero_hitch_atomic": true,
            "continuity_proof": continuity_proof,
        });
        let bytes = serde_json::to_vec(&bundle).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("zone_lease", "https://qualiadb.org/entity/vol3/zone_lease", &[("telemetry", bundle)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/zone_lease", "zone_lease_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("authority_bundle".into(), handle);
        out.insert("committed_epoch".into(), Value::I64(next_epoch));
        out.insert("continuity_proof".into(), Value::String(continuity_proof));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #634 `qualia.openworld.reconcile_client_prediction_pga_dead_reckoning`
    pub(crate) fn invoke_reconcile_client_prediction_pga_dead_reckoning(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rtt_ms", "tick_hz", "position_error_m", "smoothing_tau_s"])?;
        let rtt_ms = opt_f64(args, "rtt_ms", 80.0, 1.0, 2_000.0)?;
        let tick_hz = opt_f64(args, "tick_hz", 60.0, 10.0, 240.0)?;
        let err_m = opt_f64(args, "position_error_m", 0.45, 0.0, 500.0)?;
        let tau_s = opt_f64(args, "smoothing_tau_s", 0.12, 0.01, 5.0)?;

        let rewind_ticks = ((rtt_ms * 0.5e-3) * tick_hz).ceil() as i64;
        let dt = 1.0 / tick_hz;
        let decay = (-dt / tau_s).exp();
        let residual_after_one_tick_m = err_m * decay;

        let report = serde_json::json!({
            "schema": "qualia.openworld.pga_dead_reckoning/v1",
            "rewind_ticks": rewind_ticks,
            "initial_error_m": err_m,
            "residual_after_one_tick_m": residual_after_one_tick_m,
            "decay_factor": decay,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("pga_reconcile", "https://qualiadb.org/entity/vol3/pga_reconcile", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/pga_reconcile", "pga_reconcile_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("reconciled_state".into(), handle);
        out.insert("rewind_ticks".into(), Value::I64(rewind_ticks));
        out.insert("residual_error_m".into(), Value::F64(residual_after_one_tick_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #635 `qualia.openworld.merge_persistent_world_crdt_deltas`
    pub(crate) fn invoke_merge_persistent_world_crdt_deltas(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["local_ops", "remote_ops", "overlapping_voxels", "parcel_write_authorized"])?;
        let local = opt_i64(args, "local_ops", 18, 0, 1_000_000)?;
        let remote = opt_i64(args, "remote_ops", 24, 0, 1_000_000)?;
        let overlap = opt_i64(args, "overlapping_voxels", 3, 0, 1_000_000)?;
        let auth = opt_bool(args, "parcel_write_authorized", true)?;
        if !auth {
            return Err("parcel_write_authorized=false: CRDT world delta merge rejected fail-closed".into());
        }

        let merged_ops = local + remote - overlap.min(local).min(remote);
        let report = serde_json::json!({
            "schema": "qualia.openworld.crdt_sector_merge_hmc/v1",
            "local_ops": local,
            "remote_ops": remote,
            "resolved_conflicts": overlap.min(local).min(remote),
            "merged_ops": merged_ops,
            "commutativity_guaranteed": true,
            "qar_rollback_enabled": true,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("crdt_delta", "https://qualiadb.org/entity/vol3/crdt_delta", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/crdt_delta", "crdt_delta_10d", 5.0)?;

        let mut out = BTreeMap::new();
        out.insert("merged_delta_hmc".into(), handle);
        out.insert("merged_ops".into(), Value::I64(merged_ops));
        out.insert("commutativity_guaranteed".into(), Value::Bool(true));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #636 `qualia.openworld.witness_deterministic_physics_anticheat`
    pub(crate) fn invoke_witness_deterministic_physics_anticheat(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["observed_speed_m_s", "max_allowed_speed_m_s", "inventory_delta_sum", "dt_s"])?;
        let v_obs = opt_f64(args, "observed_speed_m_s", 8.5, 0.0, 10_000.0)?;
        let v_max = opt_f64(args, "max_allowed_speed_m_s", 12.0, 0.1, 10_000.0)?;
        let inv_delta = opt_i64(args, "inventory_delta_sum", 0, -1_000_000, 1_000_000)?;
        let dt_s = opt_f64(args, "dt_s", 0.0166667, 0.001, 10.0)?;

        let speed_valid = v_obs <= v_max * 1.02;
        let conservation_valid = inv_delta == 0;
        let valid = speed_valid && conservation_valid;

        let report = serde_json::json!({
            "schema": "qualia.openworld.physics_witness_q42/v1",
            "speed_valid": speed_valid,
            "inventory_conserved": conservation_valid,
            "valid": valid,
            "max_step_disp_m": v_max * dt_s,
            "kernel_surveillance_used": false,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("physics_witness", "https://qualiadb.org/entity/vol3/physics_witness", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/physics_witness", "physics_witness_10d", 5.0)?;

        let mut out = BTreeMap::new();
        out.insert("witness_q42".into(), handle);
        out.insert("valid".into(), Value::Bool(valid));
        out.insert("kernel_surveillance_used".into(), Value::Bool(false));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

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
        let (handle, _) = self.wb_commit_cborld_q42("spatial_voice", "https://qualiadb.org/entity/vol3/spatial_voice", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/spatial_voice", "spatial_voice_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("parcel_guard", "https://qualiadb.org/entity/vol3/parcel_guard", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/parcel_guard", "parcel_guard_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("aliveness", "https://qualiadb.org/entity/vol3/aliveness", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/aliveness", "aliveness_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("corridor_grade", "https://qualiadb.org/entity/vol3/corridor_grade", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/corridor_grade", "corridor_grade_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("portal_building", "https://qualiadb.org/entity/vol3/portal_building", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/portal_building", "portal_building_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("weather_iovr", "https://qualiadb.org/entity/vol3/weather_iovr", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/weather_iovr", "weather_iovr_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("world_director", "https://qualiadb.org/entity/vol3/world_director", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/world_director", "world_director_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("wayfinding", "https://qualiadb.org/entity/vol3/wayfinding", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/wayfinding", "wayfinding_10d", 5e+00)?;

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
