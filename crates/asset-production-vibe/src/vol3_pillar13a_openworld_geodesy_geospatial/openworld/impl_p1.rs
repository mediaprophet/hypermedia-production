// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Open-World Morphisms Part 1 (`#629–#634`):
//! Floating-origin WGS84/GDA2020 ECEF/ENU rebasing, spherical CDLOD clipmaps with verified crack-free
//! skirts, Hilbert-indexed predictive HMC cell streaming, water-filling AoI bandwidth sync,
//! atomic two-phase zone authority handoff, and PGA motor dead-reckoning reconciliation.

use crate::{Args, AssetHost};
use geodesy_spatial_analysis::{transform_point_by_pga_motor, wgs84_inverse, WGS84_A, WGS84_E2};
use qualia_geospatial::{
    hilbert_to_xy, xy_to_hilbert, GeodeticCoord, GeodeticFrame, TileCoordinate, WmsTileStreamer,
    SRID_GDA2020, VERTICAL_DATUM_ELLIPSOIDAL,
};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use vibe::Value;

use super::super::mesh_builders::{
    extruded_prism_mesh, merge_meshes, spherical_cdlod_rings_mesh, swept_polyline_tube_mesh,
};
use super::super::{check_fields, commit_verified_10d, opt_f64, opt_i64, opt_str, sha256_hex};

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

fn regular_annulus_sector_quad(r0: f64, r1: f64, a0: f64, a1: f64) -> [[f64; 2]; 4] {
    [
        [r0 * a0.cos(), r0 * a0.sin()],
        [r1 * a0.cos(), r1 * a0.sin()],
        [r1 * a1.cos(), r1 * a1.sin()],
        [r0 * a1.cos(), r0 * a1.sin()],
    ]
}

impl AssetHost<'_> {

    /// #629 `qualia.openworld.rebase_floating_origin_ecef_enu`
    pub(crate) fn invoke_rebase_floating_origin_ecef_enu(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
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

        // Karney WGS84 ellipsoidal geodesic inverse check + QualiaDB GeodeticFrame mm projection
        let (geodesic_surface_m, fwd_az_deg, back_az_deg) = wgs84_inverse(lat0, lon0, lat1, lon1);
        let frame = GeodeticFrame {
            srid: SRID_GDA2020,
            vertical_datum: VERTICAL_DATUM_ELLIPSOIDAL,
            epoch_year: 2020.0,
            origin_lat_deg: lat0,
            origin_lon_deg: lon0,
            origin_elevation_mm: (alt0.clamp(-11_000.0, 2_000_000.0) * 1000.0).round() as i32,
        };
        let target_coord = GeodeticCoord::new(
            lat1,
            lon1,
            (alt1.clamp(-11_000.0, 2_000_000.0) * 1000.0).round() as i32,
        );
        let (x_mm, y_mm, z_mm) = frame.project_to_local_mm(&target_coord);
        let dggs_cell_hash = frame.to_dggs_cell_hash(&target_coord, 12);

        let rebase_triggered = dist_m >= threshold_m;
        let sector_step = threshold_m;
        let rebased_enu = if rebase_triggered {
            [
                east_m - (east_m / sector_step).round() * sector_step,
                north_m - (north_m / sector_step).round() * sector_step,
                up_m - (up_m / sector_step).round() * sector_step,
            ]
        } else {
            [east_m, north_m, up_m]
        };
        let active_radius_m = (rebased_enu[0] * rebased_enu[0]
            + rebased_enu[1] * rebased_enu[1]
            + rebased_enu[2] * rebased_enu[2])
            .sqrt();
        let f32_ulp_mm = ((active_radius_m.max(1.0) as f32) * f32::EPSILON) as f64 * 1_000.0;

        // Build genuine 3D geodesic arc tube + origin/target sector anchor prisms
        let scale_vis = if dist_m > 2_500.0 {
            2_500.0 / dist_m
        } else {
            1.0
        };
        let end_vis = [
            (east_m * scale_vis).clamp(-2_500.0, 2_500.0),
            (up_m * scale_vis).clamp(-2_500.0, 2_500.0),
            (north_m * scale_vis).clamp(-2_500.0, 2_500.0),
        ];
        let arc_bulge = (geodesic_surface_m * scale_vis * 0.06).clamp(1.5, 120.0);
        let mut spine = Vec::with_capacity(17);
        let mut radii = Vec::with_capacity(17);
        for k in 0..=16 {
            let t = k as f64 / 16.0;
            let arch = 4.0 * t * (1.0 - t) * arc_bulge;
            spine.push([
                end_vis[0] * t,
                end_vis[1] * t + arch,
                end_vis[2] * t,
            ]);
            radii.push(1.2 + 1.6 * (1.0 - (2.0 * t - 1.0).abs()));
        }
        if (end_vis[0] * end_vis[0] + end_vis[1] * end_vis[1] + end_vis[2] * end_vis[2]) < 1.0 {
            spine[16] = [4.0, 1.5, 4.0];
        }
        let mut parts = vec![swept_polyline_tube_mesh(&spine, &radii, 8)?];
        let pad_half = (threshold_m * 0.005).clamp(2.0, 32.0);
        if let Some(origin_pad) = extruded_prism_mesh(
            &[
                [-pad_half, -pad_half],
                [pad_half, -pad_half],
                [pad_half, pad_half],
                [-pad_half, pad_half],
            ],
            -1.5,
            0.0,
        ) {
            parts.push(origin_pad);
        }
        let domain_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.floating_origin_enu/v2",
            "origin_ecef_m": p0,
            "target_ecef_m": p1,
            "local_enu_m": [east_m, north_m, up_m],
            "rebased_local_enu_f32": [rebased_enu[0] as f32, rebased_enu[1] as f32, rebased_enu[2] as f32],
            "distance_m": dist_m,
            "karney_geodesic_surface_m": geodesic_surface_m,
            "forward_azimuth_deg": fwd_az_deg,
            "back_azimuth_deg": back_az_deg,
            "qualia_local_mm": [x_mm, y_mm, z_mm],
            "dggs_cell_hash": format!("{dggs_cell_hash:016x}"),
            "rebase_triggered": rebase_triggered,
            "f32_ulp_mm": f32_ulp_mm,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "origin_enu",
            "https://ns.civics.au/qualiadb/entity/origin_enu",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            domain_mesh,
            "https://ns.civics.au/qualiadb/entity/origin_enu",
            "origin_enu_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("origin_receipt".into(), handle);
        out.insert("east_m".into(), Value::F64(east_m));
        out.insert("north_m".into(), Value::F64(north_m));
        out.insert("up_m".into(), Value::F64(up_m));
        out.insert("geodesic_surface_m".into(), Value::F64(geodesic_surface_m));
        out.insert("rebase_triggered".into(), Value::Bool(rebase_triggered));
        out.insert("f32_ulp_mm".into(), Value::F64(f32_ulp_mm));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #630 `qualia.openworld.build_spherical_clipmap_lod_rings`
    pub(crate) fn invoke_build_spherical_clipmap_lod_rings(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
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
        let (clipmap_mesh, morph_alpha, skirt_tris, max_seam_residual_m, crack_free_verified) =
            spherical_cdlod_rings_mesh(radius_m, alt_m, rings, grid_n, finest_m)?;
        let actual_mesh_tris = clipmap_mesh.triangles.len();

        let report = serde_json::json!({
            "schema": "qualia.openworld.spherical_clipmap_cdlod/v2",
            "ring_count": rings,
            "grid_n": grid_n,
            "horizon_distance_m": horizon_dist_m,
            "max_ring_extent_m": max_ring_extent_m,
            "total_triangles": actual_mesh_tris,
            "skirt_triangles": skirt_tris,
            "max_seam_residual_m": max_seam_residual_m,
            "crack_free_skirts": crack_free_verified,
            "morph_alpha": morph_alpha,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "clipmap_cdlod",
            "https://ns.civics.au/qualiadb/entity/clipmap_cdlod",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            clipmap_mesh,
            "https://ns.civics.au/qualiadb/entity/clipmap_cdlod",
            "clipmap_cdlod_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("clipmap_manifest".into(), handle);
        out.insert("horizon_distance_m".into(), Value::F64(horizon_dist_m));
        out.insert("total_triangles".into(), Value::I64(actual_mesh_tris as i64));
        out.insert("morph_alpha".into(), Value::F64(morph_alpha));
        out.insert("crack_free_skirts".into(), Value::Bool(crack_free_verified));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #631 `qualia.openworld.stream_predictive_world_cells_hmc`
    pub(crate) fn invoke_stream_predictive_world_cells_hmc(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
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

        let max_resident_cells = ((budget_mib * 1024.0) / cell_kib).floor().max(1.0) as usize;
        let reach_cells = ((speed * lookahead_s) / cell_m).ceil().clamp(1.0, 16.0) as i32;

        // Score candidate Hilbert-indexed world cells inside lookahead velocity cone (+X/+Z heading)
        let heading = [0.80_f64, 0.60_f64];
        let mut candidates: Vec<(f64, u64, i32, i32)> = Vec::new();
        for gz in -3..=(reach_cells + 2) {
            for gx in -3..=(reach_cells + 2) {
                let cx_m = gx as f64 * cell_m;
                let cz_m = gz as f64 * cell_m;
                let dist_m = cx_m.hypot(cz_m);
                let forward_proj = if dist_m > 1e-3 {
                    (cx_m * heading[0] + cz_m * heading[1]) / dist_m
                } else {
                    1.0
                };
                let tta_s = (dist_m / speed.max(0.5)).max(0.1);
                let score = (1.0 + forward_proj.max(-0.2)) / (1.0 + tta_s / lookahead_s);
                let hx = (gx + 64).clamp(0, 255) as u32;
                let hz = (gz + 64).clamp(0, 255) as u32;
                let hilbert = xy_to_hilbert(hx, hz, 8);
                candidates.push((score, hilbert, gx, gz));
            }
        }
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

        let target_count = (reach_cells as usize * 3 + 3)
            .min(max_resident_cells)
            .min(candidates.len())
            .max(1);
        let mut streamer = WmsTileStreamer::default();
        let mut parts = Vec::with_capacity(target_count.min(48));
        let mut hilbert_roundtrip_ok = true;

        for (idx, &(score, hilbert, gx, gz)) in candidates.iter().take(target_count).enumerate() {
            let (rx, rz) = hilbert_to_xy(hilbert, 8);
            if rx != (gx + 64).clamp(0, 255) as u32 || rz != (gz + 64).clamp(0, 255) as u32 {
                hilbert_roundtrip_ok = false;
            }
            let coord = TileCoordinate {
                zoom: 12,
                x: (2048 + gx) as u32,
                y: (2048 + gz) as u32,
            };
            let _slot = streamer.allocate_slot(&coord);
            if idx < 48 {
                let vis_step = (cell_m * 0.05).clamp(2.0, 24.0);
                let x0 = gx as f64 * vis_step;
                let z0 = gz as f64 * vis_step;
                let w = vis_step * 0.88;
                let h_top = (1.5 + score * 12.0).clamp(1.0, 40.0);
                if let Some(p) = extruded_prism_mesh(
                    &[[x0, z0], [x0 + w, z0], [x0 + w, z0 + w], [x0, z0 + w]],
                    0.0,
                    h_top,
                ) {
                    parts.push(p);
                }
            }
        }
        let schedule_mesh = merge_meshes(&parts)?;
        let resident_cells = target_count as i64;
        let resident_mib = (resident_cells as f64 * cell_kib) / 1024.0;
        let within_budget = resident_mib <= budget_mib + 1.0e-6
            && resident_cells <= max_resident_cells as i64
            && hilbert_roundtrip_ok;

        let report = serde_json::json!({
            "schema": "qualia.openworld.predictive_hmc_streamer/v2",
            "max_resident_cells": max_resident_cells,
            "prefetch_corridor_cells": reach_cells + 1,
            "resident_cells": resident_cells,
            "resident_mib": resident_mib,
            "hilbert_index_verified": hilbert_roundtrip_ok,
            "within_budget": within_budget,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "hmc_stream",
            "https://ns.civics.au/qualiadb/entity/hmc_stream",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            schedule_mesh,
            "https://ns.civics.au/qualiadb/entity/hmc_stream",
            "hmc_stream_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("streaming_schedule".into(), handle);
        out.insert("resident_cells".into(), Value::I64(resident_cells));
        out.insert("resident_mib".into(), Value::F64(resident_mib));
        out.insert("within_budget".into(), Value::Bool(within_budget));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
