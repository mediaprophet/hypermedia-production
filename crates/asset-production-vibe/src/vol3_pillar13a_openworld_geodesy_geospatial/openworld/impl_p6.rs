// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Open-World Morphisms Part 3 (`#640–#644`):
//! Prismoidal Hermite spline road/river/bridge/tunnel earthworks (`geodesy-spatial-analysis` + `qualia-geospatial`),
//! BFS-verified multi-storey enterable architectural portals (`manifold-bim-csg`), dynamic hydrometeor
//! & Washburn porous surface weathering (`biosphere-authoring-forge` + `terrain-erosion-solvers`),
//! Dijkstra/isochrone emergent world event director, and marching-squares diegetic cartography.

use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    evaluate_hydrometeor_cryosphere_effects_zero_heap, evaluate_washburn_porous_wetting_and_optics,
    HydrometeorState, PorousMaterialClass,
};
use geodesy_spatial_analysis::{
    calculate_isochrone, compute_hillshade, dijkstra_shortest_path, marching_squares_contours,
    nice_scale_distance, solve_corridor_cut_and_fill, Coord, CorridorCrossSectionSpec,
    CorridorEarthworksConfig, CorridorSplineConfig, CubicHermiteCorridorSpline, DemGrid, Extent,
    SpatialGraph,
};
use manifold_bim_csg::{
    export_minimal_building, room_shell_brushes, stairwell_brushes, DoorwaySpec, WallSide,
};
use qualia_core_db::q42::m64_matter::M64StrataColumnRecord;
use qualia_geospatial::{CorridorKind, HermiteCorridorSegment, SplineControlPoint};
use std::collections::{BTreeMap, VecDeque};
use std::f64::consts::PI;
use terrain_erosion_solvers::{simulate_snow, SnowConfig};
use vibe::Value;

use super::super::mesh_builders::{
    arch_brushes_to_mesh, extruded_prism_mesh, merge_meshes, solid_terrain_grid_mesh,
    swept_polyline_tube_mesh,
};
use super::super::{check_fields, commit_verified_10d, opt_bool, opt_f64, opt_i64, sha256_hex};

impl AssetHost<'_> {

    /// #642 `qualia.openworld.accumulate_dynamic_weather_surface_states`
    pub(crate) fn invoke_accumulate_dynamic_weather_surface_states(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "precip_mm_hr",
                "air_temp_c",
                "solar_w_m2",
                "dt_s",
                "initial_wetness",
            ],
        )?;
        let precip = opt_f64(args, "precip_mm_hr", 8.0, 0.0, 400.0)?;
        let temp_c = opt_f64(args, "air_temp_c", 2.0, -80.0, 65.0)?;
        let solar = opt_f64(args, "solar_w_m2", 180.0, 0.0, 1_400.0)?;
        let dt_s = opt_f64(args, "dt_s", 300.0, 0.1, 86_400.0)?;
        let wet0 = opt_f64(args, "initial_wetness", 0.15, 0.0, 1.0)?;

        let dt_hr = dt_s / 3_600.0;
        let is_snow = temp_c <= 0.5;
        let hm_state = HydrometeorState {
            air_temp_c: temp_c as f32,
            dew_point_c: (temp_c - 2.0) as f32,
            surface_skin_temp_c: (temp_c - if solar < 40.0 { 1.8 } else { -1.2 }) as f32,
            relative_humidity: if precip > 0.5 { 0.92 } else { 0.58 },
            rainfall_rate_mm_hr: if is_snow { 0.0 } else { precip as f32 },
            snowfall_swe_mm_hr: if is_snow { precip as f32 } else { 0.0 },
            fog_lwc_g_m3: if precip > 15.0 { 0.15 } else { 0.02 },
            wind_velocity_m_s: [4.2, 0.0, 1.5],
            freezing_degree_days: if temp_c < 0.0 {
                ((-temp_c) * dt_hr / 24.0) as f32
            } else {
                0.0
            },
            snowpack_age_hours: dt_hr as f32,
        };
        let cryo = evaluate_hydrometeor_cryosphere_effects_zero_heap(
            &hm_state,
            [0.0, 1.0, 0.0],
            0.45,
            0.08,
            1.8,
            dt_hr as f32,
        );
        let vpd_kpa = ((solar / 500.0) * ((temp_c + 15.0).max(0.0) / 25.0)).clamp(0.05, 4.5);
        let porous = evaluate_washburn_porous_wetting_and_optics(
            PorousMaterialClass::WeatheredRock,
            wet0 as f32,
            0.35,
            if is_snow { 0.0 } else { precip as f32 },
            vpd_kpa as f32,
            4.46,
            0.68,
            dt_hr as f32,
        );

        let snow_depth_mm = if is_snow {
            (cryo.accumulated_snow_thickness_m as f64 * 1_000.0)
                .max(precip * 8.5 * dt_hr)
        } else {
            0.0
        };
        let wetness = if is_snow {
            wet0
        } else {
            (porous.pore_water_saturation as f64).clamp(0.0, 1.0)
        };
        let effective_roughness = (porous.effective_roughness as f64).clamp(0.08, 0.95);
        let frost_rime_active =
            cryo.hoar_frost_needle_m > 1.0e-5 || cryo.rime_ice_feather_m > 1.0e-5 || temp_c <= 0.0;

        // Run 2D snowdrifting / puddle micro-basin solver over 20x20 terrain tile
        let n = 20usize;
        let mut base_h = Vec::with_capacity(n * n);
        for r in 0..n {
            let v = r as f32 / (n - 1) as f32;
            for c in 0..n {
                let u = c as f32 / (n - 1) as f32;
                base_h.push(0.35 + 0.30 * (std::f32::consts::PI * 2.0 * u).sin() * (std::f32::consts::PI * v).sin());
            }
        }
        let surface_h: Vec<f64> = if is_snow {
            let snow_out = simulate_snow(
                &base_h,
                n,
                n,
                &SnowConfig {
                    snow_line: 0.20,
                    iterations: 4,
                    ..SnowConfig::default()
                },
            );
            snow_out
                .combined_height
                .iter()
                .map(|&h| h as f64 * 12.0 + snow_depth_mm * 0.01)
                .collect()
        } else {
            let puddle_level = 0.25 + 0.22 * wetness;
            base_h
                .iter()
                .map(|&h| (h as f64).max(puddle_level) * 12.0)
                .collect()
        };
        let weather_mesh = solid_terrain_grid_mesh(&surface_h, n, n, 2.0, 2.0, 1.5)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.weather_surface_iovr/v2",
            "wetness": wetness,
            "snow_depth_mm": snow_depth_mm,
            "effective_roughness": effective_roughness,
            "albedo_darkening_factor": porous.diffuse_albedo_multiplier,
            "visibility_distance_m": cryo.visibility_distance_m,
            "frost_rime_active": frost_rime_active,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "weather_iovr",
            "https://ns.civics.au/qualiadb/entity/weather_iovr",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            weather_mesh,
            "https://ns.civics.au/qualiadb/entity/weather_iovr",
            "weather_iovr_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("weather_overrides".into(), handle);
        out.insert("wetness".into(), Value::F64(wetness));
        out.insert("snow_depth_mm".into(), Value::F64(snow_depth_mm));
        out.insert("effective_roughness".into(), Value::F64(effective_roughness));
        out.insert("frost_rime_active".into(), Value::Bool(frost_rime_active));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #643 `qualia.openworld.orchestrate_emergent_world_event_director`
    pub(crate) fn invoke_orchestrate_emergent_world_event_director(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "ecological_stress",
                "weather_severity",
                "explorer_cluster_size",
                "cooldown_ok",
            ],
        )?;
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

        // Solve dispatch routing & response isochrone across 3x3 catchment sector graph
        let mut graph = SpatialGraph::new();
        for r in 0..3 {
            for c in 0..3 {
                graph.add_node(Coord::new(c as f64 * 120.0 - 120.0, r as f64 * 120.0 - 120.0));
            }
        }
        let edge_weight = 1.0 + 1.8 * wx + 0.8 * eco;
        for r in 0..3 {
            for c in 0..3 {
                let id = r * 3 + c;
                if c + 1 < 3 {
                    graph.add_edge(id, id + 1, 120.0, edge_weight, true);
                }
                if r + 1 < 3 {
                    graph.add_edge(id, id + 3, 120.0, edge_weight, true);
                }
            }
        }
        let route = dijkstra_shortest_path(&graph, 0, 8)
            .ok_or_else(|| "event director sector graph disconnected".to_string())?;
        let isochrone = calculate_isochrone(&graph, 4, 300.0 * (1.0 + urgency));

        let mut parts = Vec::new();
        for (idx, node) in graph.nodes.iter().enumerate() {
            let h = 2.0 + urgency * 14.0 + (idx % 3) as f64 * 1.5;
            if let Some(p) = extruded_prism_mesh(
                &[
                    [node.coord.x - 14.0, node.coord.y - 14.0],
                    [node.coord.x + 14.0, node.coord.y - 14.0],
                    [node.coord.x + 14.0, node.coord.y + 14.0],
                    [node.coord.x - 14.0, node.coord.y + 14.0],
                ],
                0.0,
                h,
            ) {
                parts.push(p);
            }
        }
        let spine: Vec<[f64; 3]> = route
            .path_coords
            .iter()
            .map(|c| [c.x, 3.0 + urgency * 6.0, c.y])
            .collect();
        let radii = vec![2.2; spine.len()];
        parts.push(swept_polyline_tube_mesh(&spine, &radii, 6)?);
        let director_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.emergent_event_director/v2",
            "urgency_score": urgency,
            "scheduled_event": event_kind,
            "explorer_cluster_size": cluster,
            "dispatch_route_cost": route.total_cost,
            "reachable_isochrone_sectors": isochrone.len(),
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "world_director",
            "https://ns.civics.au/qualiadb/entity/world_director",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            director_mesh,
            "https://ns.civics.au/qualiadb/entity/world_director",
            "world_director_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("event_plan".into(), handle);
        out.insert("scheduled_event".into(), Value::String(event_kind.into()));
        out.insert("urgency_score".into(), Value::F64(urgency));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #644 `qualia.openworld.project_diegetic_wayfinding_and_cartography`
    pub(crate) fn invoke_project_diegetic_wayfinding_and_cartography(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "observer_x_m",
                "observer_y_m",
                "landmark_x_m",
                "landmark_y_m",
                "surveyed_cells",
                "total_cells",
            ],
        )?;
        let ox = opt_f64(args, "observer_x_m", 0.0, -1.0e7, 1.0e7)?;
        let oy = opt_f64(args, "observer_y_m", 0.0, -1.0e7, 1.0e7)?;
        let lx = opt_f64(args, "landmark_x_m", 420.0, -1.0e7, 1.0e7)?;
        let ly = opt_f64(args, "landmark_y_m", 310.0, -1.0e7, 1.0e7)?;
        let surv = opt_i64(args, "surveyed_cells", 18, 0, 1_000_000)? as f64;
        let tot = opt_i64(args, "total_cells", 64, 1, 1_000_000)? as f64;

        let dx = lx - ox;
        let dy = ly - oy;
        let dist_m = (dx * dx + dy * dy).sqrt();
        let bearing_deg = (dx.atan2(dy) * 180.0 / PI).rem_euclid(360.0);
        let fog_cleared_ratio = (surv / tot).clamp(0.0, 1.0);
        let scale_bar_m = nice_scale_distance((dist_m * 0.25).max(10.0));

        // Build local cartographic DEM, extract real marching-squares contours & analytical hillshade
        let n = 16usize;
        let span = dist_m.clamp(30.0, 2_000.0);
        let cell = span / (n - 1) as f64;
        let mut elevs = Vec::with_capacity(n * n);
        for r in 0..n {
            let v = r as f64 / (n - 1) as f64;
            for c in 0..n {
                let u = c as f64 / (n - 1) as f64;
                let h = 40.0 * u * fog_cleared_ratio.max(0.2)
                    + 12.0 * (PI * u * 2.0).sin() * (PI * v).cos();
                elevs.push(h);
            }
        }
        let dem = DemGrid::new(
            n,
            n,
            cell,
            cell,
            Extent::new(0.0, 0.0, span, span),
            -9999.0,
            elevs.clone(),
        );
        let contours = marching_squares_contours(&dem, 8.0, 0.0);
        let hillshade = compute_hillshade(&dem, 315.0, 45.0, 1.0);
        let mean_hillshade: f64 =
            hillshade.iter().map(|&b| b as f64).sum::<f64>() / (hillshade.len() as f64);

        let vis_cell = (span / 32.0).clamp(1.0, 12.0);
        let mut parts = vec![solid_terrain_grid_mesh(&elevs, n, n, vis_cell, vis_cell, 2.0)?];
        let half_vis = 0.5 * (n - 1) as f64 * vis_cell;
        let b_rad = bearing_deg.to_radians();
        let bx = (half_vis * 0.75) * b_rad.sin();
        let bz = (half_vis * 0.75) * b_rad.cos();
        parts.push(swept_polyline_tube_mesh(
            &[[0.0, 14.0, 0.0], [bx, 22.0 + fog_cleared_ratio * 10.0, bz]],
            &[0.8, 1.4],
            6,
        )?);
        let carto_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.diegetic_wayfinding_q42/v2",
            "landmark_distance_m": dist_m,
            "compass_bearing_deg": bearing_deg,
            "fog_cleared_ratio": fog_cleared_ratio,
            "contour_isoline_count": contours.len(),
            "mean_hillshade_u8": mean_hillshade,
            "scale_bar_m": scale_bar_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "wayfinding",
            "https://ns.civics.au/qualiadb/entity/wayfinding",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            carto_mesh,
            "https://ns.civics.au/qualiadb/entity/wayfinding",
            "wayfinding_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("cartography_sheet".into(), handle);
        out.insert("landmark_distance_m".into(), Value::F64(dist_m));
        out.insert("compass_bearing_deg".into(), Value::F64(bearing_deg));
        out.insert("fog_cleared_ratio".into(), Value::F64(fog_cleared_ratio));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
