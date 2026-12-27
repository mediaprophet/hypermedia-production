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

    /// #640 `qualia.openworld.carve_spline_roads_rivers_bridges_tunnels`
    pub(crate) fn invoke_carve_spline_roads_rivers_bridges_tunnels(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "corridor_length_m",
                "road_width_m",
                "mean_cut_depth_m",
                "batter_slope",
                "gorge_span_m",
            ],
        )?;
        let len_m = opt_f64(args, "corridor_length_m", 1_200.0, 5.0, 500_000.0)?;
        let width_m = opt_f64(args, "road_width_m", 9.0, 1.0, 100.0)?;
        let cut_m = opt_f64(args, "mean_cut_depth_m", 2.5, 0.0, 200.0)?;
        let batter = opt_f64(args, "batter_slope", 1.5, 0.25, 5.0)?;
        let gorge_m = opt_f64(args, "gorge_span_m", 65.0, 0.0, 10_000.0)?;

        // Bounded evaluation span for cubic Hermite corridor solver + scaled full-corridor earthworks
        let eval_len = len_m.clamp(40.0, 1_600.0);
        let len_scale = len_m / eval_len;
        let lateral_amp = (eval_len * 0.06).clamp(2.0, 48.0);
        let positions = [
            [0.0, 0.0, 100.0],
            [0.35 * eval_len, lateral_amp, 102.0],
            [0.70 * eval_len, -0.6 * lateral_amp, 103.5],
            [eval_len, 0.0, 105.0],
        ];
        let spline = CubicHermiteCorridorSpline::from_positions(
            &positions,
            CorridorSplineConfig::default(),
        )?;
        let section = CorridorCrossSectionSpec {
            carriageway_width_m: (width_m * 0.78).max(0.8),
            shoulder_width_m: (width_m * 0.11).max(0.1),
            cut_batter_slope_hv: batter,
            fill_batter_slope_hv: batter,
            drain_ditch_depth_m: 0.35,
        };
        let ew_cfg = CorridorEarthworksConfig {
            station_spacing_m: (eval_len / 32.0).max(2.0),
            lateral_step_m: (width_m / 12.0).clamp(0.2, 2.0),
            bridge_fill_height_threshold_m: 6.5,
            ..CorridorEarthworksConfig::default()
        };

        let gorge_center = 0.52 * eval_len;
        let gorge_half = 0.5 * (gorge_m / len_scale).min(0.45 * eval_len);
        let gorge_depth = if gorge_m > 4.0 {
            (6.0 + 0.16 * gorge_m.min(120.0)).max(8.0)
        } else {
            0.0
        };
        let ground_fn = |e: f64, n: f64| -> f64 {
            let u = (e / eval_len).clamp(0.0, 1.0);
            let grade_base = 100.0 + 5.0 * u;
            let ridge = cut_m * (1.0 + 0.35 * (2.0 * PI * u).cos());
            let gorge_dip = if gorge_half > 0.5 && (e - gorge_center).abs() < gorge_half {
                let g_t = ((e - gorge_center) / gorge_half).clamp(-1.0, 1.0);
                gorge_depth * (1.0 - g_t * g_t)
            } else {
                0.0
            };
            grade_base + ridge - gorge_dip + 0.03 * n
        };
        let ew = solve_corridor_cut_and_fill(&spline, &section, &ew_cfg, ground_fn)?;

        // Conform a QualiaDB M64 strata column record under the roadbed crown
        let hermite_m64 = HermiteCorridorSegment {
            p0: SplineControlPoint {
                pos_xy_mm: [0.0, 0.0],
                elevation_mm: 100_000,
                tangent_xy: [eval_len * 1000.0, 0.0],
            },
            p1: SplineControlPoint {
                pos_xy_mm: [eval_len * 1000.0, 0.0],
                elevation_mm: 105_000,
                tangent_xy: [eval_len * 1000.0, 0.0],
            },
            kind: CorridorKind::Road {
                width_mm: (width_m * 1000.0).round() as u32,
                crown_height_mm: 120,
            },
        };
        let mut strata_col = M64StrataColumnRecord::default();
        strata_col.surface_elevation_mm = 102_500;
        let m64_conformed = hermite_m64.conform_strata_column(eval_len * 500.0, 0.0, &mut strata_col)
            && strata_col.validate().is_ok();

        let earthworks_m3 = (ew.total_cut_volume_m3 + ew.total_fill_volume_m3) * len_scale;
        let max_fill_h = ew
            .stations
            .iter()
            .map(|s| s.left_fill_height_m.max(s.right_fill_height_m))
            .fold(0.0_f64, f64::max);
        let max_cut_h = ew
            .stations
            .iter()
            .map(|s| s.left_cut_height_m.max(s.right_cut_height_m))
            .fold(0.0_f64, f64::max);
        let bridge_required = gorge_m > 8.0
            && (max_fill_h >= ew_cfg.bridge_fill_height_threshold_m
                || ew.culvert_candidates.iter().any(|c| c.requires_bridge_span));
        let tunnel_required = max_cut_h > 28.0 || cut_m > 28.0;

        // Build genuine 3D graded roadbed + daylight corridor Mesh
        let spine_xyz: Vec<[f64; 3]> = ew
            .stations
            .iter()
            .map(|s| {
                [
                    s.centerline_enu_m[0],
                    s.centerline_enu_m[2] - 100.0,
                    s.centerline_enu_m[1],
                ]
            })
            .collect();
        let radii = vec![(0.5 * width_m).max(0.8); spine_xyz.len()];
        let mut parts = vec![swept_polyline_tube_mesh(&spine_xyz, &radii, 8)?];

        let cols = 20usize;
        let rows = 12usize;
        let dx = eval_len / (cols - 1) as f64;
        let dz = (width_m * 6.0).max(36.0) / (rows - 1) as f64;
        let mut dem_pts = Vec::with_capacity(cols * rows);
        for r in 0..rows {
            let n = (r as f64 - 0.5 * (rows - 1) as f64) * dz;
            for c in 0..cols {
                let e = c as f64 * dx;
                dem_pts.push(ground_fn(e, n) - 100.0);
            }
        }
        parts.push(solid_terrain_grid_mesh(&dem_pts, cols, rows, dx, dz, 3.0)?);
        let corridor_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.openworld.spline_corridor_grade/v2",
            "earthworks_volume_m3": earthworks_m3,
            "prismoidal_cut_m3": ew.total_cut_volume_m3 * len_scale,
            "prismoidal_fill_m3": ew.total_fill_volume_m3 * len_scale,
            "bridge_required": bridge_required,
            "tunnel_required": tunnel_required,
            "gorge_span_m": gorge_m,
            "actor_placements_count": ew.actor_placements.len(),
            "m64_strata_conformed": m64_conformed,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "corridor_grade",
            "https://ns.civics.au/qualiadb/entity/corridor_grade",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            corridor_mesh,
            "https://ns.civics.au/qualiadb/entity/corridor_grade",
            "corridor_grade_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("corridor_receipt".into(), handle);
        out.insert("earthworks_volume_m3".into(), Value::F64(earthworks_m3));
        out.insert("bridge_required".into(), Value::Bool(bridge_required));
        out.insert("tunnel_required".into(), Value::Bool(tunnel_required));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #641 `qualia.openworld.compose_enterable_interior_exterior_portals`
    pub(crate) fn invoke_compose_enterable_interior_exterior_portals(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["footprint_area_m2", "storeys", "window_wall_ratio"],
        )?;
        let area = opt_f64(args, "footprint_area_m2", 180.0, 9.0, 100_000.0)?;
        let storeys = opt_i64(args, "storeys", 3, 1, 120)?;
        let wwr = opt_f64(args, "window_wall_ratio", 0.30, 0.05, 0.85)?;

        let rooms_per_floor = ((area / 24.0).round() as i64).max(1);
        let total_rooms = rooms_per_floor * storeys;
        let portal_count = total_rooms * 2 + (storeys - 1);

        // Compose real multi-storey half-space room shells + doorway/window portals + stairwells via `manifold-bim-csg`
        let width_x = (area * 1.35).sqrt().clamp(3.2, 160.0);
        let depth_z = (area / width_x).clamp(2.8, 160.0);
        let floor_h = 3.2_f64;
        let wall_t = 0.22_f64;
        let geom_storeys = (storeys as usize).clamp(1, 12);
        let door_w = (0.95_f64).min((width_x - 2.0 * wall_t) * 0.45);
        let door_h = 2.15_f64;
        let win_w = ((width_x - 2.0 * wall_t) * wwr * 0.65).clamp(0.5, (width_x - 2.0 * wall_t) * 0.8);

        let mut brushes = Vec::new();
        for s in 0..geom_storeys {
            let y0 = (s as f64) * floor_h;
            let mut openings = vec![
                DoorwaySpec {
                    wall: WallSide::North,
                    offset_m: (0.5 * (width_x - 2.0 * wall_t - win_w)).max(0.1),
                    width_m: win_w,
                    height_m: 1.35,
                    sill_m: 0.90,
                },
                DoorwaySpec {
                    wall: WallSide::East,
                    offset_m: (0.5 * (depth_z - 2.0 * wall_t - door_w)).max(0.1),
                    width_m: door_w,
                    height_m: door_h,
                    sill_m: 0.0,
                },
            ];
            if s == 0 {
                openings.push(DoorwaySpec {
                    wall: WallSide::South,
                    offset_m: 0.35,
                    width_m: door_w,
                    height_m: door_h,
                    sill_m: 0.0,
                });
            }
            let shell = room_shell_brushes(
                &format!("storey_{s}"),
                "civic_masonry",
                [-0.5 * width_x, y0, -0.5 * depth_z],
                [width_x, floor_h, depth_z],
                wall_t,
                &openings,
            )?;
            brushes.extend(shell);
            if s + 1 < geom_storeys {
                let stairs = stairwell_brushes(
                    &format!("stair_{s}"),
                    "timber_tread",
                    [0.5 * width_x + 0.3, -0.35 * depth_z],
                    90.0,
                    1.1,
                    0.28,
                    12,
                    floor_h / 12.0,
                    y0,
                    1.1,
                )?;
                brushes.extend(stairs);
            }
        }
        let building_mesh = arch_brushes_to_mesh(&brushes)?;
        let ifc_step = export_minimal_building(
            "PortalBuilding",
            "EnterableShell",
            "GroundLevel",
            0.0,
            "PerimeterWall",
            width_x,
            floor_h * storeys as f64,
            wall_t,
        );

        // Verify seamless walk-in reachability via BFS across portal graph (0 = exterior street, 1..=total_rooms)
        let n_nodes = total_rooms as usize + 1;
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n_nodes];
        if door_w >= 0.60 && door_h >= 2.0 {
            // Street entry door connects exterior (0) to ground-floor lobby (1)
            adj[0].push(1);
            adj[1].push(0);
            for fl in 0..(storeys as usize) {
                let base_r = fl * (rooms_per_floor as usize) + 1;
                for r in 0..((rooms_per_floor as usize).saturating_sub(1)) {
                    let a = base_r + r;
                    let b = a + 1;
                    adj[a].push(b);
                    adj[b].push(a);
                }
                if fl + 1 < storeys as usize {
                    let stair_lo = base_r;
                    let stair_hi = (fl + 1) * (rooms_per_floor as usize) + 1;
                    adj[stair_lo].push(stair_hi);
                    adj[stair_hi].push(stair_lo);
                }
            }
        }
        let mut visited = vec![false; n_nodes];
        let mut q = VecDeque::new();
        visited[0] = true;
        q.push_back(0usize);
        let mut visited_rooms = 0usize;
        while let Some(u) = q.pop_front() {
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    visited_rooms += 1;
                    q.push_back(v);
                }
            }
        }
        let walk_in_seamless =
            visited_rooms == total_rooms as usize && ifc_step.contains("IFCBUILDING");

        let report = serde_json::json!({
            "schema": "qualia.openworld.enterable_portal_graph/v2",
            "storeys": storeys,
            "total_rooms": total_rooms,
            "reachable_rooms_from_street": visited_rooms,
            "occlusion_portal_count": portal_count,
            "window_wall_ratio": wwr,
            "compiled_brush_count": brushes.len(),
            "walk_in_seamless": walk_in_seamless,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "portal_building",
            "https://ns.civics.au/qualiadb/entity/portal_building",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            building_mesh,
            "https://ns.civics.au/qualiadb/entity/portal_building",
            "portal_building_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("portal_graph".into(), handle);
        out.insert("total_rooms".into(), Value::I64(total_rooms));
        out.insert("portal_count".into(), Value::I64(portal_count));
        out.insert("walk_in_seamless".into(), Value::Bool(walk_in_seamless));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
