//! Bounded 2.5D terrain, multi-story 3D compact-heightfield navigation, and authored funnel portals.

mod halfspace_enclosure;

use crate::{
    artifact::FieldLattice, boolean, fields, num, number, required, text, vector, Args, Artifact,
    AssetHost, TypedArtifact, Value,
};
use qualia_core_db::{
    render::assets::Mesh,
    simulation::navigation::{
        ZeroHeapNavMesh, MAX_NAVMESH_NODES, MAX_PATH_WAYPOINTS, MAX_POLY_VERTICES,
    },
    specialized_libs::computational_geometry::{
        orient_3d, ray_triangle_intersect_3d, Point3, RayTriangleResult,
    },
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque},
    sync::Arc,
};

const MAX_AXIS: usize = 129;
const ROW_WIDTH: usize = 1 + 3 + 3 * MAX_POLY_VERTICES + MAX_POLY_VERTICES;
const VOXEL3D_ROW_WIDTH: usize = 20;
const NO_NEIGHBOR: u8 = 255;

#[derive(Clone, Copy)]
enum Diagonal {
    Descending,
    Ascending,
}

impl Diagonal {
    const fn triangles(self) -> [[usize; 3]; 2] {
        match self {
            Self::Descending => [[0, 1, 2], [0, 2, 3]],
            Self::Ascending => [[0, 1, 3], [1, 2, 3]],
        }
    }
}

struct Terrain {
    x: Vec<f32>,
    z: Vec<f32>,
    heights: Vec<Option<f32>>,
    cells: Vec<Option<Diagonal>>,
}

impl Terrain {
    fn cell_width(&self) -> usize {
        self.x.len() - 1
    }
    fn cell_height(&self) -> usize {
        self.z.len() - 1
    }
    fn cell_index(&self, x: usize, z: usize) -> usize {
        z * self.cell_width() + x
    }
    fn corner(&self, x: usize, z: usize) -> usize {
        z * self.x.len() + x
    }
    fn quad(&self, x0: usize, z0: usize, x1: usize, z1: usize) -> [usize; 4] {
        [
            self.corner(x0, z0),
            self.corner(x1, z0),
            self.corner(x1, z1),
            self.corner(x0, z1),
        ]
    }
    fn point(&self, index: usize) -> Option<[f32; 3]> {
        Some([
            self.x[index % self.x.len()],
            self.heights[index]?,
            self.z[index / self.x.len()],
        ])
    }
    fn bounds(&self, x: usize, z: usize) -> [[f64; 2]; 2] {
        [
            [f64::from(self.x[x]), f64::from(self.z[z])],
            [f64::from(self.x[x + 1]), f64::from(self.z[z + 1])],
        ]
    }
}

struct NavTerrain {
    native: ZeroHeapNavMesh,
    heights: [[f32; MAX_POLY_VERTICES]; MAX_NAVMESH_NODES],
    centre_heights: [f32; MAX_NAVMESH_NODES],
}

impl AssetHost<'_> {
    pub(crate) fn build_navmesh(&mut self, args: &Args) -> Result<Value, String> {
        let mode = args.get("mode").map(text).transpose()?.unwrap_or("terrain_25d");
        match mode {
            "terrain_25d" => self.build_navmesh_terrain_25d(args),
            "voxel_3d" => self.build_navmesh_voxel_3d(args),
            other => Err(format!("Unknown navmesh mode: {other}")),
        }
    }

    fn build_navmesh_terrain_25d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mode",
                "source",
                "cell_size_m",
                "origin_m",
                "agent_radius_m",
                "max_slope_deg",
                "step_height_m",
                "start",
                "goal",
            ],
        )?;
        let radius = metric(args, "agent_radius_m", 0.0, 10.0)?;
        let slope = metric(args, "max_slope_deg", 0.0, 85.0)?;
        let step = metric(args, "step_height_m", 0.0, 10.0)?;
        let terrain = terrain(self, required(args, "source")?, args)?;
        let cell_count = terrain.cells.len();
        self.charge(cell_count * 72, cell_count * 192)?;
        let walkable = walkable_cells(&terrain, slope.to_radians().tan(), step)?;
        let walkable_count = walkable.iter().filter(|&&value| value).count();
        if radius > 0.0 {
            self.charge(
                walkable_count * (cell_count - walkable_count + 1) * 8,
                cell_count * 40,
            )?;
        }
        let planar = if radius > 0.0 && walkable_count == cell_count {
            inset_planar(&terrain, radius)?
        } else {
            None
        };
        let (tile, retained_count) = if let Some((plane, clipped_cells)) = planar {
            (
                assemble(&plane, &[plane.quad(0, 0, 1, 1).to_vec()])?,
                clipped_cells,
            )
        } else {
            let retained = erode_cells(&terrain, &walkable, radius);
            let retained_count = retained.iter().filter(|&&value| value).count();
            if retained_count == 0 {
                return Err("The source contains no navigable cells at the requested slope, step, and radius".into());
            }
            let polygons = compact(&terrain, &retained)?;
            (assemble(&terrain, &polygons)?, retained_count)
        };
        let route = match (args.get("start"), args.get("goal")) {
            (Some(start), Some(goal)) => Some(route(&tile, vector(start)?, vector(goal)?)?),
            (None, None) => None,
            _ => return Err("Supply both XZ route endpoints or neither".into()),
        };
        let native = &tile.native;
        let mut rows = Vec::with_capacity(native.node_count * ROW_WIDTH);
        for (index, polygon) in native.polygons[..native.node_count].iter().enumerate() {
            rows.extend([
                f32::from(polygon.vertex_count),
                polygon.center[0],
                tile.centre_heights[index],
                polygon.center[1],
            ]);
            for (point, &height) in polygon.vertices.iter().zip(&tile.heights[index]) {
                rows.extend([point[0], height, point[1]]);
            }
            rows.extend(polygon.neighbors.map(f32::from));
        }
        let field = self.admit_artifact(TypedArtifact::FieldLattice(Arc::new(
            FieldLattice::DenseF32 {
                axes: vec![native.node_count as u32, ROW_WIDTH as u32],
                samples: rows,
            },
        )))?;
        let mut out = BTreeMap::from([
            ("navmesh".into(), field),
            ("layout".into(), Value::String("navmesh25d.xyz-v1".into())),
            ("polygon_count".into(), Value::U64(native.node_count as u64)),
            (
                "retained_cell_count".into(),
                Value::U64(retained_count as u64),
            ),
            (
                "walkable_before_radius".into(),
                Value::U64(walkable_count as u64),
            ),
            ("vertex_slots".into(), Value::U64(MAX_POLY_VERTICES as u64)),
            ("wall_neighbor".into(), Value::U64(u64::from(NO_NEIGHBOR))),
        ]);
        if let Some(route) = route {
            out.insert("route".into(), route);
        }
        Ok(Value::Record(out))
    }

    /// Multi-story 3D compact-heightfield voxel navmesh builder supporting overlapping floors,
    /// bridges, tunnels, staircases, doorways, 3D A* routing, and spatial affordance metrics.
    fn build_navmesh_voxel_3d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mode",
                "source",
                "cell_size_m",
                "cell_height_m",
                "origin_m",
                "agent_radius_m",
                "agent_height_m",
                "crouch_height_m",
                "allow_crouch",
                "max_slope_deg",
                "step_height_m",
                "eye_height_m",
                "sight_range_m",
                "start",
                "goal",
            ],
        )?;

        let cs = metric_opt(args, "cell_size_m", 0.03, 5.0, 0.20)?;
        let ch = metric_opt(args, "cell_height_m", 0.01, 2.0, 0.05)?;
        let agent_radius = metric_opt(args, "agent_radius_m", 0.0, 5.0, 0.25)?;
        let agent_height = metric_opt(args, "agent_height_m", 0.2, 5.0, 1.8)?;
        let crouch_height = metric_opt(args, "crouch_height_m", 0.2, 5.0, 1.0)?;
        let allow_crouch = boolean(args, "allow_crouch", false)?;
        let max_slope_deg = metric_opt(args, "max_slope_deg", 0.0, 85.0, 45.0)?;
        let step_height = metric_opt(args, "step_height_m", 0.0, 5.0, 0.40)?;
        let eye_height = metric_opt(args, "eye_height_m", 0.1, 4.0, 1.5)?;
        let sight_range = metric_opt(args, "sight_range_m", 0.5, 100.0, 8.0)?;

        let eff_height = if allow_crouch {
            crouch_height.min(agent_height)
        } else {
            agent_height
        };
        let mesh = extract_mesh_3d(self, required(args, "source")?)?.clone();
        if mesh.positions.is_empty() || mesh.triangles.is_empty() {
            return Err("voxel_3d navmesh requires a non-empty triangle mesh".into());
        }
        if mesh
            .positions
            .iter()
            .flatten()
            .any(|&v| !valid_coordinate(v))
        {
            return Err("voxel_3d mesh contains non-finite or out-of-range coordinates".into());
        }

        let mut bmin = [f64::INFINITY; 3];
        let mut bmax = [f64::NEG_INFINITY; 3];
        let positions_f64: Vec<[f64; 3]> = mesh
            .positions
            .iter()
            .map(|&p| {
                let pf = [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])];
                for k in 0..3 {
                    bmin[k] = bmin[k].min(pf[k]);
                    bmax[k] = bmax[k].max(pf[k]);
                }
                pf
            })
            .collect();

        let origin = args
            .get("origin_m")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or(bmin);

        let nx = (((bmax[0] - origin[0] - 1e-6) / cs).ceil().max(1.0) as usize).max(1);
        let nz = (((bmax[2] - origin[2] - 1e-6) / cs).ceil().max(1.0) as usize).max(1);
        if nx > 256 || nz > 256 || nx.saturating_mul(nz) > 65_536 {
            return Err(format!(
                "voxel_3d column grid {nx}x{nz} exceeds bounded 256x256 capacity"
            ));
        }

        self.charge(
            mesh.triangles.len().saturating_mul(48) + nx * nz * 48,
            nx * nz * 256,
        )?;

        let mut any_positive_walk_normal = false;
        let slope_tan = max_slope_deg.to_radians().tan();
        for &[ia, ib, ic] in &mesh.triangles {
            let (Some(&a), Some(&b), Some(&c)) = (
                positions_f64.get(ia as usize),
                positions_f64.get(ib as usize),
                positions_f64.get(ic as usize),
            ) else {
                return Err("voxel_3d triangle index out of bounds".into());
            };
            let n = cross3(sub3(b, a), sub3(c, a));
            let horiz = n[0].hypot(n[2]);
            if n[1] > 1e-9 && horiz <= n[1] * slope_tan + 1e-9 {
                any_positive_walk_normal = true;
                break;
            }
        }

        // Conservative 3D triangle clipping into (ix, iz) columns.
        let mut columns: Vec<Vec<SolidSpan>> = vec![Vec::new(); nx * nz];
        for &[ia, ib, ic] in &mesh.triangles {
            let [a, b, c] = [ia, ib, ic].map(|idx| positions_f64[idx as usize]);
            let n = cross3(sub3(b, a), sub3(c, a));
            let len_sq = dot3(n, n);
            if len_sq <= 1e-18 {
                continue;
            }
            let horiz = n[0].hypot(n[2]);
            let ny_check = if any_positive_walk_normal {
                n[1]
            } else {
                n[1].abs()
            };
            let tri_walkable = ny_check > 1e-9 && horiz <= ny_check * slope_tan + 1e-9;

            let tmin_x = a[0].min(b[0]).min(c[0]);
            let tmax_x = a[0].max(b[0]).max(c[0]);
            let tmin_z = a[2].min(b[2]).min(c[2]);
            let tmax_z = a[2].max(b[2]).max(c[2]);

            let ix0 = (((tmin_x - origin[0] + 1e-6) / cs).floor().max(0.0) as usize).min(nx - 1);
            let ix1 = (((tmax_x - origin[0] - 1e-6) / cs).floor().max(0.0) as usize).min(nx - 1);
            let iz0 = (((tmin_z - origin[2] + 1e-6) / cs).floor().max(0.0) as usize).min(nz - 1);
            let iz1 = (((tmax_z - origin[2] - 1e-6) / cs).floor().max(0.0) as usize).min(nz - 1);

            for iz in iz0..=iz1 {
                let z0 = origin[2] + iz as f64 * cs;
                let z1 = z0 + cs;
                for ix in ix0..=ix1 {
                    let x0 = origin[0] + ix as f64 * cs;
                    let x1 = x0 + cs;
                    if let Some((min_y, max_y, mean_y)) =
                        clip_tri_xz_bounds([a, b, c], x0 - 1e-6, x1 + 1e-6, z0 - 1e-6, z1 + 1e-6)
                    {
                        columns[iz * nx + ix].push(SolidSpan {
                            bot_y: min_y,
                            top_y: max_y,
                            walk_y: mean_y,
                            walkable: tri_walkable,
                        });
                    }
                }
            }
        }

        // Merge overlapping solid spans per column cleanly while keeping vertically distinct floors separate.
        let merge_tol = 0.5 * ch;
        for col in &mut columns {
            merge_column_spans(col, merge_tol);
        }

        // Build multi-story open walkable spans with standing / crouching ceiling clearance.
        let mut open_spans: Vec<OpenSpan> = Vec::new();
        let mut col_ranges: Vec<(usize, usize)> = vec![(0, 0); nx * nz];
        let mut max_layers_per_col = 0usize;

        for iz in 0..nz {
            for ix in 0..nx {
                let cid = iz * nx + ix;
                let col = &columns[cid];
                let start = open_spans.len();
                for (si, span) in col.iter().enumerate() {
                    if !span.walkable {
                        continue;
                    }
                    let ceil_y = col
                        .get(si + 1)
                        .map_or(f64::INFINITY, |above| above.bot_y);
                    let clearance = ceil_y - span.walk_y;
                    if clearance + 1e-6 < eff_height {
                        continue;
                    }
                    open_spans.push(OpenSpan {
                        ix,
                        iz,
                        walk_y: span.walk_y,
                        ceil_y,
                        crouched: clearance + 1e-6 < agent_height,
                        neighbors: [None; 4],
                        dist_half_cs: u32::MAX,
                        retained: false,
                        node_id: None,
                    });
                }
                let end = open_spans.len();
                col_ranges[cid] = (start, end);
                max_layers_per_col = max_layers_per_col.max(end - start);
            }
        }

        if open_spans.is_empty() {
            return Err(
                "voxel_3d source contains no walkable spans meeting slope and height clearance"
                    .into(),
            );
        }

        // Link 4-cardinal neighbors satisfying step_height and overlapping headroom passage.
        let dirs_xz: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        for u in 0..open_spans.len() {
            let (ix, iz, uy, uceil) = (
                open_spans[u].ix,
                open_spans[u].iz,
                open_spans[u].walk_y,
                open_spans[u].ceil_y,
            );
            for (d, &(dx, dz)) in dirs_xz.iter().enumerate() {
                let nx_i = ix as isize + dx;
                let nz_i = iz as isize + dz;
                if nx_i < 0 || nz_i < 0 || nx_i >= nx as isize || nz_i >= nz as isize {
                    continue;
                }
                let (s, e) = col_ranges[nz_i as usize * nx + nx_i as usize];
                let mut best: Option<(f64, usize)> = None;
                for v in s..e {
                    let vy = open_spans[v].walk_y;
                    let vceil = open_spans[v].ceil_y;
                    let dy = (uy - vy).abs();
                    let passage_headroom = uceil.min(vceil) - uy.max(vy);
                    if dy <= step_height + 1e-6 && passage_headroom + 1e-6 >= eff_height {
                        if best.is_none_or(|(bd, _)| dy < bd) {
                            best = Some((dy, v));
                        }
                    }
                }
                if let Some((_, v)) = best {
                    open_spans[u].neighbors[d] = Some(v);
                }
            }
        }

        // Chamfer boundary distance field in units of 0.5 * cs (+2 cardinal, +3 diagonal).
        compute_boundary_distance_field(&mut open_spans);
        let half_cs = 0.5 * cs;
        let mut walkable_before_radius = 0usize;
        let mut retained_count = 0usize;
        for s in &mut open_spans {
            walkable_before_radius += 1;
            let border_m = (s.dist_half_cs as f64) * half_cs;
            if agent_radius <= 1e-9 || border_m + 1e-6 >= agent_radius {
                s.retained = true;
                retained_count += 1;
            }
        }
        if retained_count == 0 {
            return Err("voxel_3d source contains no navigable spans after agent_radius erosion".into());
        }

        // Watershed / greedy planar rectangle merging per layer (strictly 1 span per (x,z) per region).
        let nodes = build_multi_story_nodes(&mut open_spans, origin, cs, half_cs);
        let crouch_span_count = open_spans.iter().filter(|s| s.retained && s.crouched).count();
        if nodes.is_empty() {
            return Err("voxel_3d failed to assemble navigable sector polygons".into());
        }

        let start_node_hint;
        let goal_node_hint;
        let route_val = match (args.get("start"), args.get("goal")) {
            (Some(s_val), Some(g_val)) => {
                let s_pt = parse_route_point_3d(s_val)?;
                let g_pt = parse_route_point_3d(g_val)?;
                let sn = locate_node_3d(&nodes, s_pt, cs, agent_radius, agent_height)?;
                let gn = locate_node_3d(&nodes, g_pt, cs, agent_radius, agent_height)?;
                start_node_hint = Some(sn);
                goal_node_hint = Some(gn);
                Some(route_astar_3d(&nodes, sn, gn)?)
            }
            (None, None) => {
                start_node_hint = None;
                goal_node_hint = None;
                None
            }
            _ => return Err("Supply both 3D route endpoints or neither".into()),
        };

        // Spatial affordance metrics: min_throat_m, flank independence, sightline openness, cover ratio.
        let (min_throat_m, flank_independence_ratio) = compute_graph_throat_and_flank(
            &nodes,
            start_node_hint,
            goal_node_hint,
        );
        let (eye_height_sightline_openness, sheltered_cover_sample_ratio) =
            compute_sightline_and_cover_metrics(
                &open_spans,
                &positions_f64,
                &mesh.triangles,
                origin,
                cs,
                agent_height,
                eye_height,
                sight_range,
            );

        // Pack 3D navmesh polygons into FieldLattice::DenseF32.
        let mut samples = Vec::with_capacity(nodes.len() * VOXEL3D_ROW_WIDTH);
        for node in &nodes {
            samples.push(4.0);
            samples.push(node.center[0] as f32);
            samples.push(node.center[1] as f32);
            samples.push(node.center[2] as f32);
            for corner in &node.corners {
                samples.push(corner[0] as f32);
                samples.push(corner[1] as f32);
                samples.push(corner[2] as f32);
            }
            samples.push(node.area_m2 as f32);
            samples.push(node.max_clearance_m as f32);
            samples.push(
                node.portals
                    .iter()
                    .map(|p| p.width_m)
                    .fold(f64::INFINITY, f64::min)
                    .min(2.0 * node.max_clearance_m) as f32,
            );
            samples.push(node.portals.len() as f32);
        }

        let field = self.admit_artifact(TypedArtifact::FieldLattice(Arc::new(
            FieldLattice::DenseF32 {
                axes: vec![nodes.len() as u32, VOXEL3D_ROW_WIDTH as u32],
                samples,
            },
        )))?;

        let layer_count = max_layers_per_col.max(1);
        let mut out = BTreeMap::from([
            ("navmesh".into(), field),
            ("layout".into(), Value::String("navmesh3d.voxel-v1".into())),
            ("mode".into(), Value::String("voxel_3d".into())),
            ("polygon_count".into(), Value::U64(nodes.len() as u64)),
            ("retained_cell_count".into(), Value::U64(retained_count as u64)),
            (
                "walkable_before_radius".into(),
                Value::U64(walkable_before_radius as u64),
            ),
            ("max_layers_per_column".into(), Value::U64(layer_count as u64)),
            ("crouch_span_count".into(), Value::U64(crouch_span_count as u64)),
            ("min_throat_m".into(), Value::F64(min_throat_m)),
            (
                "flank_route_independence_ratio".into(),
                Value::F64(flank_independence_ratio),
            ),
            (
                "eye_height_sightline_openness".into(),
                Value::F64(eye_height_sightline_openness),
            ),
            (
                "sheltered_cover_sample_ratio".into(),
                Value::F64(sheltered_cover_sample_ratio),
            ),
        ]);
        if let Some(r) = route_val {
            out.insert("route".into(), r);
        }
        Ok(Value::Record(out))
    }
}

fn metric(args: &Args, key: &str, min: f64, max: f64) -> Result<f64, String> {
    let value = num(required(args, key)?)?;
    (min..=max)
        .contains(&value)
        .then_some(value)
        .ok_or_else(|| format!("{key} is outside {min}..={max}"))
}

fn metric_opt(args: &Args, key: &str, min: f64, max: f64, default: f64) -> Result<f64, String> {
    let value = number(args, key, default)?;
    (min..=max)
        .contains(&value)
        .then_some(value)
        .ok_or_else(|| format!("{key} is outside {min}..={max}"))
}

fn extract_mesh_3d<'a>(host: &'a AssetHost<'_>, source: &Value) -> Result<&'a Mesh, String> {
    if let Ok(TypedArtifact::AttributedMesh(mesh)) = host.workspace.typed(source) {
        return Ok(&mesh.surface.mesh);
    }
    if let Ok(Artifact::Mesh(mesh)) = host.workspace.get(source) {
        return Ok(mesh);
    }
    Err("Navmesh voxel_3d source must be an AttributedMesh or Mesh handle".into())
}

#[derive(Clone, Debug)]
struct SolidSpan {
    bot_y: f64,
    top_y: f64,
    walk_y: f64,
    walkable: bool,
}

#[derive(Clone, Debug)]
struct OpenSpan {
    ix: usize,
    iz: usize,
    walk_y: f64,
    ceil_y: f64,
    crouched: bool,
    neighbors: [Option<usize>; 4],
    dist_half_cs: u32,
    retained: bool,
    node_id: Option<usize>,
}

#[derive(Clone, Debug)]
struct NavPortal3D {
    neighbor: usize,
    left: [f64; 3],
    right: [f64; 3],
    midpoint: [f64; 3],
    width_m: f64,
    aperture_clearance_m: f64,
}

#[derive(Clone, Debug)]
struct NavNode3D {
    bounds_xz: [f64; 4],
    corners: [[f64; 3]; 4],
    center: [f64; 3],
    corner_y: [f64; 4],
    area_m2: f64,
    max_clearance_m: f64,
    portals: Vec<NavPortal3D>,
}

impl NavNode3D {
    fn elevation_at(&self, x: f64, z: f64) -> f64 {
        let [x0, z0, x1, z1] = self.bounds_xz;
        let tx = ((x - x0) / (x1 - x0).max(1e-6)).clamp(0.0, 1.0);
        let tz = ((z - z0) / (z1 - z0).max(1e-6)).clamp(0.0, 1.0);
        let y00 = self.corner_y[0];
        let y10 = self.corner_y[1];
        let y11 = self.corner_y[2];
        let y01 = self.corner_y[3];
        let a = y00 * (1.0 - tx) + y10 * tx;
        let b = y01 * (1.0 - tx) + y11 * tx;
        a * (1.0 - tz) + b * tz
    }
}

fn clip_tri_xz_bounds(
    tri: [[f64; 3]; 3],
    x0: f64,
    x1: f64,
    z0: f64,
    z1: f64,
) -> Option<(f64, f64, f64)> {
    let mut poly = tri.to_vec();
    let clip_axis = |pts: Vec<[f64; 3]>, axis: usize, val: f64, keep_ge: bool| -> Vec<[f64; 3]> {
        if pts.is_empty() {
            return pts;
        }
        let inside = |p: &[f64; 3]| -> bool {
            if keep_ge {
                p[axis] >= val
            } else {
                p[axis] <= val
            }
        };
        let mut out = Vec::with_capacity(pts.len() + 2);
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let ia = inside(&a);
            let ib = inside(&b);
            if ia {
                out.push(a);
            }
            if ia ^ ib {
                let denom = b[axis] - a[axis];
                let t = if denom.abs() > 1e-18 {
                    ((val - a[axis]) / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                out.push([
                    a[0] + t * (b[0] - a[0]),
                    a[1] + t * (b[1] - a[1]),
                    a[2] + t * (b[2] - a[2]),
                ]);
            }
        }
        out
    };

    poly = clip_axis(poly, 0, x0, true);
    poly = clip_axis(poly, 0, x1, false);
    poly = clip_axis(poly, 2, z0, true);
    poly = clip_axis(poly, 2, z1, false);
    if poly.is_empty() {
        return None;
    }

    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut sum_y = 0.0;
    for &p in &poly {
        min_y = min_y.min(p[1]);
        max_y = max_y.max(p[1]);
        sum_y += p[1];
    }
    Some((min_y, max_y, sum_y / poly.len() as f64))
}

fn merge_column_spans(col: &mut Vec<SolidSpan>, merge_tol: f64) {
    if col.is_empty() {
        return;
    }
    col.sort_by(|a, b| {
        a.bot_y
            .total_cmp(&b.bot_y)
            .then_with(|| a.top_y.total_cmp(&b.top_y))
    });
    let mut out: Vec<SolidSpan> = Vec::with_capacity(col.len());
    for s in col.drain(..) {
        if let Some(prev) = out.last_mut() {
            if s.bot_y <= prev.top_y + merge_tol {
                let old_top = prev.top_y;
                prev.bot_y = prev.bot_y.min(s.bot_y);
                prev.top_y = prev.top_y.max(s.top_y);
                if s.top_y > old_top + 1e-3 {
                    prev.walkable = s.walkable;
                    if s.walkable {
                        prev.walk_y = s.walk_y;
                    }
                } else if (s.top_y - old_top).abs() <= 1e-3 {
                    if !prev.walkable && s.walkable {
                        prev.walk_y = s.walk_y;
                    } else if prev.walkable && s.walkable {
                        prev.walk_y = prev.walk_y.max(s.walk_y);
                    }
                    prev.walkable |= s.walkable;
                }
                continue;
            }
        }
        out.push(s);
    }
    *col = out;
}

fn compute_boundary_distance_field(spans: &mut [OpenSpan]) {
    let n = spans.len();
    for s in spans.iter_mut() {
        if s.neighbors.iter().any(Option::is_none) {
            s.dist_half_cs = 1;
        }
    }

    // Two-pass forward/backward relaxation over cardinal and linked diagonal neighbors.
    let relax_one = |spans: &mut [OpenSpan], u: usize| {
        let cur = spans[u].dist_half_cs;
        let mut best = cur;
        let nbs = spans[u].neighbors;
        for (d, nb_opt) in nbs.iter().enumerate() {
            let Some(v) = *nb_opt else {
                best = best.min(1);
                continue;
            };
            best = best.min(spans[v].dist_half_cs.saturating_add(2));
            let perp = (d + 1) & 3;
            if let Some(w) = spans[v].neighbors[perp] {
                best = best.min(spans[w].dist_half_cs.saturating_add(3));
            }
        }
        spans[u].dist_half_cs = best;
    };

    for _pass in 0..2 {
        for u in 0..n {
            relax_one(spans, u);
        }
        for u in (0..n).rev() {
            relax_one(spans, u);
        }
    }
}

fn build_multi_story_nodes(
    spans: &mut [OpenSpan],
    origin: [f64; 3],
    cs: f64,
    half_cs: f64,
) -> Vec<NavNode3D> {
    let mut order: Vec<usize> = (0..spans.len()).filter(|&i| spans[i].retained).collect();
    order.sort_by(|&a, &b| {
        spans[a]
            .walk_y
            .total_cmp(&spans[b].walk_y)
            .then_with(|| spans[a].iz.cmp(&spans[b].iz))
            .then_with(|| spans[a].ix.cmp(&spans[b].ix))
    });

    const DIR_PX: usize = 0;
    const DIR_PZ: usize = 1;

    let slope_plane_tol = 0.05;
    let mut nodes: Vec<NavNode3D> = Vec::new();
    let mut node_span_lists: Vec<Vec<usize>> = Vec::new();

    for &seed in &order {
        if spans[seed].node_id.is_some() {
            continue;
        }
        let nid = nodes.len();
        let ix0 = spans[seed].ix;
        let iz0 = spans[seed].iz;

        // Expand row 0 along +X (dir = 0) while connected & planar.
        let mut row0 = vec![seed];
        let mut cur = seed;
        while let Some(nxt) = spans[cur].neighbors[DIR_PX] {
            if !spans[nxt].retained || spans[nxt].node_id.is_some() {
                break;
            }
            if row0.len() >= 2 {
                let prev_y = spans[row0[row0.len() - 1]].walk_y;
                let prev2_y = spans[row0[row0.len() - 2]].walk_y;
                let pred = 2.0 * prev_y - prev2_y;
                if (spans[nxt].walk_y - pred).abs() > slope_plane_tol {
                    break;
                }
            }
            row0.push(nxt);
            cur = nxt;
        }

        let width_cells = row0.len();
        let mut rows: Vec<Vec<usize>> = vec![row0];

        // Expand along +Z (dir = 1) keeping rectangular grid consistency & planarity.
        loop {
            let prev_row = rows.last().unwrap();
            let mut next_row: Vec<usize> = Vec::with_capacity(width_cells);
            let mut ok = true;
            for c in 0..width_cells {
                let above = prev_row[c];
                let Some(cand) = spans[above].neighbors[DIR_PZ] else {
                    ok = false;
                    break;
                };
                if !spans[cand].retained || spans[cand].node_id.is_some() {
                    ok = false;
                    break;
                }
                if c > 0 && spans[next_row[c - 1]].neighbors[DIR_PX] != Some(cand) {
                    ok = false;
                    break;
                }
                if rows.len() >= 2 {
                    let prev2_y = spans[rows[rows.len() - 2][c]].walk_y;
                    let pred = 2.0 * spans[above].walk_y - prev2_y;
                    if (spans[cand].walk_y - pred).abs() > slope_plane_tol {
                        ok = false;
                        break;
                    }
                } else if (spans[cand].walk_y - spans[above].walk_y).abs() > slope_plane_tol
                    && width_cells > 1
                {
                    let dy_x = spans[prev_row[1]].walk_y - spans[prev_row[0]].walk_y;
                    if dy_x.abs() > slope_plane_tol && (spans[cand].walk_y - spans[above].walk_y).abs() > slope_plane_tol {
                        ok = false;
                        break;
                    }
                }
                if rows.len() == 1 && (spans[cand].walk_y - spans[above].walk_y).abs() > 0.25 {
                    ok = false;
                    break;
                }
                next_row.push(cand);
            }
            if !ok {
                break;
            }
            rows.push(next_row);
        }

        let depth_cells = rows.len();
        let ix1 = ix0 + width_cells;
        let iz1 = iz0 + depth_cells;

        let mut flat_spans = Vec::with_capacity(width_cells * depth_cells);
        let mut max_clr = 0.0f64;
        let mut sum_y = 0.0f64;
        for row in &rows {
            for &sid in row {
                spans[sid].node_id = Some(nid);
                flat_spans.push(sid);
                max_clr = max_clr.max((spans[sid].dist_half_cs as f64) * half_cs);
                sum_y += spans[sid].walk_y;
            }
        }

        let x0 = origin[0] + ix0 as f64 * cs;
        let x1 = origin[0] + ix1 as f64 * cs;
        let z0 = origin[2] + iz0 as f64 * cs;
        let z1 = origin[2] + iz1 as f64 * cs;

        let y00 = spans[rows[0][0]].walk_y;
        let y10 = spans[rows[0][width_cells - 1]].walk_y;
        let y11 = spans[rows[depth_cells - 1][width_cells - 1]].walk_y;
        let y01 = spans[rows[depth_cells - 1][0]].walk_y;
        let cy = sum_y / (flat_spans.len() as f64);

        nodes.push(NavNode3D {
            bounds_xz: [x0, z0, x1, z1],
            corners: [
                [x0, y00, z0],
                [x1, y10, z0],
                [x1, y11, z1],
                [x0, y01, z1],
            ],
            center: [0.5 * (x0 + x1), cy, 0.5 * (z0 + z1)],
            corner_y: [y00, y10, y11, y01],
            area_m2: (x1 - x0) * (z1 - z0),
            max_clearance_m: max_clr,
            portals: Vec::new(),
        });
        node_span_lists.push(flat_spans);
    }

    // Group contiguous shared perimeter runs between region pairs into crisp 3D portals.
    for nid in 0..nodes.len() {
        let mut grouped: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        for &sid in &node_span_lists[nid] {
            for (d, nb_opt) in spans[sid].neighbors.iter().enumerate() {
                if let Some(nb_sid) = *nb_opt {
                    if let Some(nb_nid) = spans[nb_sid].node_id {
                        if nb_nid != nid {
                            grouped.entry((d, nb_nid)).or_default().push(sid);
                        }
                    }
                }
            }
        }
        let mut portals = Vec::new();
        for ((dir, nb_nid), mut boundary_spans) in grouped {
            boundary_spans.sort_by_key(|&sid| (spans[sid].iz, spans[sid].ix));
            // Split disconnected runs on the same face edge.
            let mut runs: Vec<Vec<usize>> = Vec::new();
            for sid in boundary_spans {
                let s = &spans[sid];
                let contiguous = runs.last().is_some_and(|r| {
                    let prev = &spans[*r.last().unwrap()];
                    if dir == 0 || dir == 2 {
                        prev.ix == s.ix && prev.iz + 1 == s.iz
                    } else {
                        prev.iz == s.iz && prev.ix + 1 == s.ix
                    }
                });
                if contiguous {
                    runs.last_mut().unwrap().push(sid);
                } else {
                    runs.push(vec![sid]);
                }
            }

            for run in runs {
                let first = &spans[*run.first().unwrap()];
                let last = &spans[*run.last().unwrap()];
                let (left, right) = match dir {
                    // Edge +X (seen from center looking +X): right = (x1, z0), left = (x1, z1)
                    0 => {
                        let x = origin[0] + (first.ix + 1) as f64 * cs;
                        let z0 = origin[2] + first.iz as f64 * cs;
                        let z1 = origin[2] + (last.iz + 1) as f64 * cs;
                        ([x, last.walk_y, z1], [x, first.walk_y, z0])
                    }
                    // Edge +Z (looking +Z): right = (x1, z1), left = (x0, z1)
                    1 => {
                        let z = origin[2] + (first.iz + 1) as f64 * cs;
                        let x0 = origin[0] + first.ix as f64 * cs;
                        let x1 = origin[0] + (last.ix + 1) as f64 * cs;
                        ([x0, first.walk_y, z], [x1, last.walk_y, z])
                    }
                    // Edge -X:
                    2 => {
                        let x = origin[0] + first.ix as f64 * cs;
                        let z0 = origin[2] + first.iz as f64 * cs;
                        let z1 = origin[2] + (last.iz + 1) as f64 * cs;
                        ([x, first.walk_y, z0], [x, last.walk_y, z1])
                    }
                    // Edge -Z:
                    _ => {
                        let z = origin[2] + first.iz as f64 * cs;
                        let x0 = origin[0] + first.ix as f64 * cs;
                        let x1 = origin[0] + (last.ix + 1) as f64 * cs;
                        ([x1, last.walk_y, z], [x0, first.walk_y, z])
                    }
                };
                let d = sub3(left, right);
                let width_m = dot3(d, d).sqrt();
                let mid = [
                    0.5 * (left[0] + right[0]),
                    0.5 * (left[1] + right[1]),
                    0.5 * (left[2] + right[2]),
                ];
                let max_b = run
                    .iter()
                    .map(|&sid| (spans[sid].dist_half_cs as f64) * half_cs)
                    .fold(0.0f64, f64::max);
                portals.push(NavPortal3D {
                    neighbor: nb_nid,
                    left,
                    right,
                    midpoint: mid,
                    width_m,
                    aperture_clearance_m: (2.0 * max_b).max(width_m),
                });
            }
        }
        nodes[nid].portals = portals;
    }

    nodes
}

fn parse_route_point_3d(v: &Value) -> Result<[f64; 3], String> {
    if let Ok(p) = vector::<3>(v) {
        return Ok(p);
    }
    let xz = vector::<2>(v)?;
    Ok([xz[0], 0.0, xz[1]])
}

fn locate_node_3d(
    nodes: &[NavNode3D],
    pt: [f64; 3],
    cs: f64,
    agent_radius: f64,
    agent_height: f64,
) -> Result<(usize, [f64; 3]), String> {
    if pt.iter().any(|v| !v.is_finite() || v.abs() > 1e8) {
        return Err("3D route endpoint is outside finite navigation bounds".into());
    }
    let y_tol = agent_height.max(1.5);
    let mut best_inside: Option<(f64, usize, f64)> = None;
    for (nid, node) in nodes.iter().enumerate() {
        let [x0, z0, x1, z1] = node.bounds_xz;
        if pt[0] >= x0 - 1e-6 && pt[0] <= x1 + 1e-6 && pt[2] >= z0 - 1e-6 && pt[2] <= z1 + 1e-6 {
            let ey = node.elevation_at(pt[0], pt[2]);
            let dy = (ey - pt[1]).abs();
            if dy <= y_tol && best_inside.is_none_or(|(bd, _, _)| dy < bd) {
                best_inside = Some((dy, nid, ey));
            }
        }
    }
    if let Some((_, nid, ey)) = best_inside {
        return Ok((nid, [pt[0], ey, pt[2]]));
    }

    // Snap fallback for points near eroded wall clearances within agent_radius + cs.
    let snap_lim_sq = (agent_radius + cs * 1.5).powi(2) + 1e-6;
    let mut best_near: Option<(f64, usize, [f64; 3])> = None;
    for (nid, node) in nodes.iter().enumerate() {
        let [x0, z0, x1, z1] = node.bounds_xz;
        let cx = pt[0].clamp(x0, x1);
        let cz = pt[2].clamp(z0, z1);
        let ey = node.elevation_at(cx, cz);
        let dy = (ey - pt[1]).abs();
        if dy > y_tol {
            continue;
        }
        let d2_xz = (cx - pt[0]).powi(2) + (cz - pt[2]).powi(2);
        if d2_xz <= snap_lim_sq {
            let score = d2_xz + dy * dy;
            if best_near.is_none_or(|(bs, _, _)| score < bs) {
                best_near = Some((score, nid, [cx, ey, cz]));
            }
        }
    }
    if let Some((_, nid, snapped)) = best_near {
        return Ok((nid, snapped));
    }

    Err("3D route endpoint does not match any navigable multi-story layer".into())
}

#[derive(Clone, Copy, PartialEq)]
struct OrdF64(f64);
impl Eq for OrdF64 {}
impl Ord for OrdF64 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}
impl PartialOrd for OrdF64 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn astar_nodes_3d(
    nodes: &[NavNode3D],
    start: usize,
    goal: usize,
    forbidden_edges: &BTreeSet<(usize, usize)>,
) -> Option<(Vec<usize>, f64)> {
    if start == goal {
        return Some((vec![start], 0.0));
    }
    let n = nodes.len();
    let mut g = vec![f64::INFINITY; n];
    let mut parent = vec![usize::MAX; n];
    let mut closed = vec![false; n];
    let mut heap: BinaryHeap<(std::cmp::Reverse<OrdF64>, usize)> = BinaryHeap::new();

    let h = |u: usize| -> f64 { dist3(nodes[u].center, nodes[goal].center) };
    g[start] = 0.0;
    heap.push((std::cmp::Reverse(OrdF64(h(start))), start));

    while let Some((_, u)) = heap.pop() {
        if closed[u] {
            continue;
        }
        if u == goal {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != usize::MAX {
                path.push(cur);
                if cur == start {
                    break;
                }
                cur = parent[cur];
            }
            path.reverse();
            return Some((path, g[goal]));
        }
        closed[u] = true;

        for portal in &nodes[u].portals {
            let v = portal.neighbor;
            if closed[v] {
                continue;
            }
            let edge_key = (u.min(v), u.max(v));
            if forbidden_edges.contains(&edge_key) {
                continue;
            }
            let step_cost =
                dist3(nodes[u].center, portal.midpoint) + dist3(portal.midpoint, nodes[v].center);
            let cand_g = g[u] + step_cost;
            if cand_g < g[v] {
                g[v] = cand_g;
                parent[v] = u;
                heap.push((std::cmp::Reverse(OrdF64(cand_g + h(v))), v));
            }
        }
    }
    None
}

fn route_astar_3d(
    nodes: &[NavNode3D],
    (start_node, start_pt): (usize, [f64; 3]),
    (goal_node, goal_pt): (usize, [f64; 3]),
) -> Result<Value, String> {
    let empty_ban = BTreeSet::new();
    let (node_path, _) = astar_nodes_3d(nodes, start_node, goal_node, &empty_ban)
        .ok_or("No connected 3D navigation route between start and goal")?;

    let mut waypoints = Vec::with_capacity(node_path.len() + 2);
    waypoints.push(start_pt);
    let mut portals_out = Vec::with_capacity(node_path.len().saturating_sub(1));

    for pair in node_path.windows(2) {
        let portal = nodes[pair[0]]
            .portals
            .iter()
            .filter(|p| p.neighbor == pair[1])
            .min_by(|a, b| a.width_m.total_cmp(&b.width_m).reverse())
            .ok_or("Missing portal edge on 3D route")?;
        waypoints.push(portal.midpoint);
        portals_out.push(Value::Record(BTreeMap::from([
            ("left".into(), coordinates(portal.left)),
            ("right".into(), coordinates(portal.right)),
            ("width_m".into(), Value::F64(portal.width_m)),
        ])));
    }
    waypoints.push(goal_pt);

    let path_length_m: f64 = waypoints.windows(2).map(|w| dist3(w[0], w[1])).sum();
    Ok(Value::Record(BTreeMap::from([
        ("start".into(), coordinates(start_pt)),
        ("goal".into(), coordinates(goal_pt)),
        (
            "waypoints".into(),
            Value::List(waypoints.into_iter().map(coordinates).collect()),
        ),
        ("portals".into(), Value::List(portals_out)),
        ("path_length_m".into(), Value::F64(path_length_m)),
        (
            "node_path".into(),
            Value::List(node_path.into_iter().map(|i| Value::U64(i as u64)).collect()),
        ),
    ])))
}

fn compute_graph_throat_and_flank(
    nodes: &[NavNode3D],
    start_hint: Option<(usize, [f64; 3])>,
    goal_hint: Option<(usize, [f64; 3])>,
) -> (f64, f64) {
    let mut min_portal_throat = f64::INFINITY;
    for node in nodes {
        for p in &node.portals {
            min_portal_throat = min_portal_throat.min(p.aperture_clearance_m);
        }
    }
    let min_throat_m = if min_portal_throat.is_finite() {
        min_portal_throat
    } else {
        nodes
            .iter()
            .map(|n| 2.0 * n.max_clearance_m)
            .fold(0.0f64, f64::max)
    };

    let pair = match (start_hint, goal_hint) {
        (Some((s, _)), Some((g, _))) if s != g => Some((s, g)),
        _ => furthest_connected_pair(nodes),
    };
    let Some((s, g)) = pair else {
        return (min_throat_m, 0.0);
    };

    let empty = BTreeSet::new();
    let Some((p1, l1)) = astar_nodes_3d(nodes, s, g, &empty) else {
        return (min_throat_m, 0.0);
    };
    if p1.len() < 2 || l1 <= 1e-9 {
        return (min_throat_m, 0.0);
    }

    let mut banned = BTreeSet::new();
    for pair in p1.windows(2) {
        banned.insert((pair[0].min(pair[1]), pair[0].max(pair[1])));
    }
    let Some((p2, l2)) = astar_nodes_3d(nodes, s, g, &banned) else {
        return (min_throat_m, 0.0);
    };

    let p1_inner: BTreeSet<usize> = p1[1..p1.len() - 1].iter().copied().collect();
    let p2_inner: BTreeSet<usize> = p2[1..p2.len() - 1].iter().copied().collect();
    let shared_inner = p1_inner.intersection(&p2_inner).count();
    let union_inner = p1_inner.union(&p2_inner).count().max(1);
    let node_disjointness = 1.0 - 0.5 * (shared_inner as f64 / union_inner as f64);
    let flank_ratio = ((l1 / l2.max(l1)).clamp(0.0, 1.0) * node_disjointness).clamp(0.0, 1.0);
    (min_throat_m, flank_ratio)
}

fn furthest_connected_pair(nodes: &[NavNode3D]) -> Option<(usize, usize)> {
    if nodes.len() < 2 {
        return None;
    }
    let mut visited = vec![false; nodes.len()];
    let mut best_pair = None;
    let mut best_dist = 0.0f64;
    for seed in 0..nodes.len() {
        if visited[seed] {
            continue;
        }
        let mut comp = Vec::new();
        let mut q = VecDeque::new();
        visited[seed] = true;
        q.push_back(seed);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for p in &nodes[u].portals {
                if !visited[p.neighbor] {
                    visited[p.neighbor] = true;
                    q.push_back(p.neighbor);
                }
            }
        }
        if comp.len() < 2 {
            continue;
        }
        let a = comp[0];
        let b = *comp
            .iter()
            .max_by(|&&x, &&y| {
                dist3(nodes[a].center, nodes[x].center)
                    .total_cmp(&dist3(nodes[a].center, nodes[y].center))
            })
            .unwrap();
        let c = *comp
            .iter()
            .max_by(|&&x, &&y| {
                dist3(nodes[b].center, nodes[x].center)
                    .total_cmp(&dist3(nodes[b].center, nodes[y].center))
            })
            .unwrap();
        let d = dist3(nodes[b].center, nodes[c].center);
        if d > best_dist {
            best_dist = d;
            best_pair = Some((b, c));
        }
    }
    best_pair
}

fn compute_sightline_and_cover_metrics(
    spans: &[OpenSpan],
    positions: &[[f64; 3]],
    triangles: &[[u32; 3]],
    origin: [f64; 3],
    cs: f64,
    agent_height: f64,
    eye_height: f64,
    sight_range: f64,
) -> (f64, f64) {
    let retained: Vec<&OpenSpan> = spans.iter().filter(|s| s.retained).collect();
    if retained.is_empty() || triangles.is_empty() {
        return (1.0, 0.0);
    }
    let step = (retained.len() / 48).max(1);
    let mut sight_sum = 0.0f64;
    let mut sight_rays = 0usize;
    let mut cover_hits = 0usize;
    let mut cover_samples = 0usize;
    let cover_probe_h = (0.65 * agent_height).clamp(0.5, 1.2);
    let cover_range = (1.5 * cs + 1.2).clamp(1.2, 2.5);

    for (idx, s) in retained.iter().enumerate() {
        if idx % step != 0 {
            continue;
        }
        let cx = origin[0] + (s.ix as f64 + 0.5) * cs;
        let cz = origin[2] + (s.iz as f64 + 0.5) * cs;
        let eye = [cx, s.walk_y + eye_height.min((s.ceil_y - s.walk_y) * 0.85), cz];
        let waist = [cx, s.walk_y + cover_probe_h.min((s.ceil_y - s.walk_y) * 0.65), cz];

        let mut nearby_cover = 0usize;
        let mut open_dirs = 0usize;
        for r in 0..8 {
            let ang = std::f64::consts::TAU * (r as f64) / 8.0;
            let (sa, ca) = ang.sin_cos();
            let dir = [ca, 0.0, sa];

            let eye_hit = horizontal_ray_dist(eye, dir, positions, triangles, sight_range);
            sight_sum += eye_hit / sight_range;
            sight_rays += 1;

            let waist_hit = horizontal_ray_dist(waist, dir, positions, triangles, cover_range + 0.25);
            if waist_hit <= cover_range {
                nearby_cover += 1;
            } else {
                open_dirs += 1;
            }
        }
        cover_samples += 1;
        let has_overhead = s.ceil_y.is_finite() && (s.ceil_y - s.walk_y) <= agent_height * 2.0;
        if has_overhead || (nearby_cover >= 1 && open_dirs >= 2) {
            cover_hits += 1;
        }
    }

    let openness = if sight_rays > 0 {
        (sight_sum / sight_rays as f64).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let cover_ratio = if cover_samples > 0 {
        (cover_hits as f64 / cover_samples as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (openness, cover_ratio)
}

fn horizontal_ray_dist(
    origin: [f64; 3],
    dir: [f64; 3],
    positions: &[[f64; 3]],
    triangles: &[[u32; 3]],
    max_range: f64,
) -> f64 {
    let o = Point3::new(origin[0], origin[1], origin[2]);
    let d = Point3::new(dir[0], dir[1], dir[2]);
    let mut best = max_range;
    for &[ia, ib, ic] in triangles {
        let a = positions[ia as usize];
        let b = positions[ib as usize];
        let c = positions[ic as usize];
        let min_y = a[1].min(b[1]).min(c[1]);
        let max_y = a[1].max(b[1]).max(c[1]);
        if origin[1] < min_y - 1e-6 || origin[1] > max_y + 1e-6 {
            continue;
        }
        if let RayTriangleResult::Hit(hit) = ray_triangle_intersect_3d(
            o,
            d,
            Point3::new(a[0], a[1], a[2]),
            Point3::new(b[0], b[1], b[2]),
            Point3::new(c[0], c[1], c[2]),
        ) {
            if hit.t > 1e-4 && hit.t < best {
                best = hit.t;
            }
        }
    }
    best
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}

fn terrain(host: &AssetHost<'_>, source: &Value, args: &Args) -> Result<Terrain, String> {
    match host.workspace.typed(source) {
        Ok(TypedArtifact::AttributedMesh(mesh)) => {
            forbid_overrides(args)?;
            mesh_grid(&mesh.surface.mesh)
        }
        Ok(TypedArtifact::FieldLattice(field)) => {
            let FieldLattice::DenseF32 { axes, samples } = field.as_ref() else {
                return Err("Navmesh FieldLattice source requires DenseF32 height samples".into());
            };
            let [height, width] = axes.as_slice() else {
                return Err("Navmesh FieldLattice axes must be [height, width]".into());
            };
            let origin = args
                .get("origin_m")
                .map(vector::<3>)
                .transpose()?
                .unwrap_or([0.0; 3]);
            let spacing = metric(args, "cell_size_m", 1e-5, 10_000.0)?;
            regular_grid(*width as usize, *height as usize, spacing, origin, samples)
        }
        Ok(_) => Err("Navmesh source must be a heightfield or an AttributedMesh".into()),
        Err(_) => {
            forbid_overrides(args)?;
            let (side, spacing, [east, north, up], height) =
                crate::geodesy_ops::parse_heightfield(source)?;
            regular_grid(side, side, spacing, [east, up, north], &height)
        }
    }
}

fn forbid_overrides(args: &Args) -> Result<(), String> {
    if args.contains_key("cell_size_m") || args.contains_key("origin_m") {
        return Err("cell_size_m and origin_m only configure a DenseF32 heightfield".into());
    }
    Ok(())
}

fn grid_size(width: usize, height: usize) -> Result<(), String> {
    if !(2..=MAX_AXIS).contains(&width) || !(2..=MAX_AXIS).contains(&height) {
        return Err(format!(
            "Navmesh terrain requires axes of 2..={MAX_AXIS} samples"
        ));
    }
    Ok(())
}

fn regular_grid(
    width: usize,
    height: usize,
    spacing: f64,
    origin: [f64; 3],
    samples: &[f32],
) -> Result<Terrain, String> {
    grid_size(width, height)?;
    if samples.len() != width * height {
        return Err("Navmesh height count differs from its raster shape".into());
    }
    let x = (0..width)
        .map(|i| (origin[0] + i as f64 * spacing) as f32)
        .collect::<Vec<_>>();
    let z = (0..height)
        .map(|i| (origin[2] + i as f64 * spacing) as f32)
        .collect::<Vec<_>>();
    let heights = samples
        .iter()
        .map(|&h| Some((origin[1] + f64::from(h)) as f32))
        .collect::<Vec<_>>();
    if !valid_axis(&x) || !valid_axis(&z) || heights.iter().flatten().any(|&h| !valid_coordinate(h))
    {
        return Err("Heightfield calibration loses sample precision or exceeds finite navigation coordinates".into());
    }
    Ok(Terrain {
        x,
        z,
        heights,
        cells: vec![Some(Diagonal::Descending); (width - 1) * (height - 1)],
    })
}

fn valid_coordinate(value: f32) -> bool {
    value.is_finite() && value.abs() <= 1e8
}
fn valid_axis(axis: &[f32]) -> bool {
    axis.iter().all(|&v| valid_coordinate(v)) && axis.windows(2).all(|pair| pair[0] < pair[1])
}

fn canonical_zero(value: f32) -> f32 {
    if value == 0.0 {
        0.0
    } else {
        value
    }
}

fn mesh_grid(mesh: &Mesh) -> Result<Terrain, String> {
    if mesh.positions.len() > MAX_AXIS * MAX_AXIS
        || mesh.triangles.len() > (MAX_AXIS - 1) * (MAX_AXIS - 1) * 2
        || mesh
            .positions
            .iter()
            .flatten()
            .any(|&value| !valid_coordinate(value))
    {
        return Err("AttributedMesh exceeds the bounded single-sheet terrain domain".into());
    }
    let axis = |lane: usize| {
        let mut values: Vec<_> = mesh
            .positions
            .iter()
            .map(|p| canonical_zero(p[lane]))
            .collect();
        values.sort_unstable_by(f32::total_cmp);
        values.dedup();
        values
    };
    let (x, z) = (axis(0), axis(2));
    grid_size(x.len(), z.len())?;
    let mut heights = vec![None; x.len() * z.len()];
    let mut tags = Vec::with_capacity(mesh.positions.len());
    for &[px, py, pz] in &mesh.positions {
        let lookup = |axis: &[f32], value| {
            axis.binary_search_by(|entry| entry.total_cmp(&canonical_zero(value)))
                .map_err(|_| "AttributedMesh coordinate escaped its rectilinear terrain grid")
        };
        let coord = [lookup(&x, px)?, lookup(&z, pz)?];
        let height = &mut heights[coord[1] * x.len() + coord[0]];
        if height.is_some_and(|previous| previous != py) {
            return Err("AttributedMesh must have one elevation per XZ node".into());
        }
        *height = Some(py);
        tags.push(coord);
    }
    let mut triangles = vec![[0u8; 2]; (x.len() - 1) * (z.len() - 1)];
    for &[a, b, c] in &mesh.triangles {
        let tag = |index: u32| {
            tags.get(index as usize)
                .copied()
                .ok_or("AttributedMesh triangle index is out of bounds")
        };
        let coordinates = [tag(a)?, tag(b)?, tag(c)?];
        let [x0, z0] = std::array::from_fn(|axis| {
            coordinates[0][axis]
                .min(coordinates[1][axis])
                .min(coordinates[2][axis])
        });
        let [x1, z1] = std::array::from_fn(|axis| {
            coordinates[0][axis]
                .max(coordinates[1][axis])
                .max(coordinates[2][axis])
        });
        if x1 - x0 != 1 || z1 - z0 != 1 {
            return Err("AttributedMesh triangles must occupy one rectilinear terrain cell".into());
        }
        let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        let mut tag = 0u8;
        for point in coordinates {
            let corner = corners
                .iter()
                .position(|&candidate| candidate == point)
                .ok_or("Invalid terrain grid corner")?;
            tag |= 1 << corner;
        }
        if tag.count_ones() != 3 {
            return Err("AttributedMesh contains a collapsed terrain triangle".into());
        }
        let masks = &mut triangles[z0 * (x.len() - 1) + x0];
        let lane = masks
            .iter_mut()
            .find(|entry| **entry == 0)
            .ok_or("Terrain cell has more than two triangles")?;
        *lane = tag;
    }
    let cells = triangles
        .into_iter()
        .map(|mut masks| {
            masks.sort_unstable();
            match masks {
                [0, _] => Ok(None),
                [0b0111, 0b1101] => Ok(Some(Diagonal::Descending)),
                [0b1011, 0b1110] => Ok(Some(Diagonal::Ascending)),
                _ => Err("AttributedMesh has overlapping triangles or an invalid cell diagonal"),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Terrain {
        x,
        z,
        heights,
        cells,
    })
}

fn walkable_cells(terrain: &Terrain, tangent: f64, step: f64) -> Result<Vec<bool>, String> {
    let mut accepted = Vec::with_capacity(terrain.cells.len());
    for (index, diagonal) in terrain.cells.iter().enumerate() {
        let Some(diagonal) = diagonal else {
            accepted.push(false);
            continue;
        };
        let x = index % terrain.cell_width();
        let z = index / terrain.cell_width();
        let [a, b, c, d] = terrain.quad(x, z, x + 1, z + 1).map(|corner| {
            terrain
                .point(corner)
                .ok_or("Walkable terrain cell lacks an elevation")
        });
        let points = [a?, b?, c?, d?].map(|p| p.map(f64::from));
        let within_step = (0..4).all(|i| (points[i][1] - points[(i + 1) % 4][1]).abs() <= step);
        accepted.push(
            within_step
                && diagonal.triangles().into_iter().all(|indices| {
                    let [a, b, c] = indices.map(|i| points[i]);
                    let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
                    let v: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
                    let horizontal = (u[1] * v[2] - u[2] * v[1]).hypot(u[0] * v[1] - u[1] * v[0]);
                    let up = (u[2] * v[0] - u[0] * v[2]).abs();
                    horizontal <= up * tangent
                }),
        );
    }
    Ok(accepted)
}

fn erode_cells(terrain: &Terrain, walkable: &[bool], radius: f64) -> Vec<bool> {
    if radius == 0.0 {
        return walkable.to_vec();
    }
    let width = terrain.cell_width();
    let height = terrain.cell_height();
    let blocked: Vec<_> = walkable
        .iter()
        .enumerate()
        .filter_map(|(i, &walk)| (!walk).then(|| terrain.bounds(i % width, i / width)))
        .collect();
    let outer_min = terrain.bounds(0, 0)[0];
    let outer_max = terrain.bounds(width - 1, height - 1)[1];
    walkable
        .iter()
        .enumerate()
        .map(|(i, &walk)| {
            if !walk {
                return false;
            }
            let [lo, hi] = terrain.bounds(i % width, i / width);
            (0..2).all(|axis| {
                lo[axis] - outer_min[axis] >= radius && outer_max[axis] - hi[axis] >= radius
            }) && blocked.iter().all(|&[blocked_lo, blocked_hi]| {
                let distance2: f64 = (0..2)
                    .map(|axis| {
                        (blocked_lo[axis] - hi[axis])
                            .max(lo[axis] - blocked_hi[axis])
                            .max(0.0)
                            .powi(2)
                    })
                    .sum();
                distance2 >= radius * radius
            })
        })
        .collect()
}

fn point3(point: [f32; 3]) -> Point3 {
    Point3::new(
        f64::from(point[0]),
        f64::from(point[1]),
        f64::from(point[2]),
    )
}

fn inset_planar(terrain: &Terrain, radius: f64) -> Result<Option<(Terrain, usize)>, String> {
    let [a, b, c, d] = terrain
        .quad(0, 0, 1, 1)
        .map(|index| terrain.point(index).map(point3));
    let (Some(a), Some(b), Some(d)) = (a, b, d) else {
        return Ok(None);
    };
    if c.is_none()
        || (0..terrain.heights.len()).any(|i| {
            terrain
                .point(i)
                .is_none_or(|p| orient_3d(a, b, d, point3(p)) as i32 != 0)
        })
    {
        return Ok(None);
    }
    let inset_axis = |axis: &[f32]| {
        let min = f64::from(axis[0]) + radius;
        let max = f64::from(axis[axis.len() - 1]) - radius;
        let (mut lo, mut hi) = (min as f32, max as f32);
        if f64::from(lo) < min {
            lo = lo.next_up();
        }
        if f64::from(hi) > max {
            hi = hi.next_down();
        }
        (lo < hi).then_some([lo, hi])
    };
    let (Some(x), Some(z)) = (inset_axis(&terrain.x), inset_axis(&terrain.z)) else {
        return Ok(None);
    };
    let dy_dx = (b.y - a.y) / (b.x - a.x);
    let dy_dz = (d.y - a.y) / (d.z - a.z);
    let elevation = |x: f32, z: f32| {
        Some((a.y + (f64::from(x) - a.x) * dy_dx + (f64::from(z) - a.z) * dy_dz) as f32)
    };
    let heights = vec![
        elevation(x[0], z[0]),
        elevation(x[1], z[0]),
        elevation(x[0], z[1]),
        elevation(x[1], z[1]),
    ];
    let crossed = |axis: &[f32], [low, high]: [f32; 2]| {
        axis.windows(2)
            .filter(|pair| pair[0] < high && pair[1] > low)
            .count()
    };
    let clipped_cells = crossed(&terrain.x, x) * crossed(&terrain.z, z);
    Ok(Some((
        Terrain {
            x: x.to_vec(),
            z: z.to_vec(),
            heights,
            cells: vec![Some(Diagonal::Descending)],
        },
        clipped_cells,
    )))
}

fn compact(terrain: &Terrain, retained: &[bool]) -> Result<Vec<Vec<usize>>, String> {
    let width = terrain.cell_width();
    let height = terrain.cell_height();
    let planar_patch = |x: usize, z: usize| {
        let quad = terrain
            .quad(x, z, x + 1, z + 1)
            .map(|i| terrain.point(i).map(point3));
        match quad {
            [Some(a), Some(b), Some(c), Some(d)] if orient_3d(a, b, c, d) as i32 == 0 => {
                Some([a, b, c, d])
            }
            _ => None,
        }
    };
    let can_join = |(ax, az), (bx, bz)| {
        let a = retained[terrain.cell_index(ax, az)];
        let b = retained[terrain.cell_index(bx, bz)];
        match (a, b) {
            (false, false) => true,
            (true, true) => match (planar_patch(ax, az), planar_patch(bx, bz)) {
                (Some([a, b, c, _]), Some(other)) => {
                    other.into_iter().all(|p| orient_3d(a, b, c, p) as i32 == 0)
                }
                _ => false,
            },
            _ => false,
        }
    };
    let mut x_cuts = vec![0];
    x_cuts.extend((1..width).filter(|&x| (0..height).any(|z| !can_join((x - 1, z), (x, z)))));
    x_cuts.push(width);
    let mut z_cuts = vec![0];
    z_cuts.extend((1..height).filter(|&z| (0..width).any(|x| !can_join((x, z - 1), (x, z)))));
    z_cuts.push(height);
    let mut polygons = Vec::with_capacity(MAX_NAVMESH_NODES);
    for z in z_cuts.windows(2) {
        for x in x_cuts.windows(2) {
            let cell = terrain.cell_index(x[0], z[0]);
            if !retained[cell] {
                continue;
            }
            let corners = terrain.quad(x[0], z[0], x[1], z[1]);
            if planar_patch(x[0], z[0]).is_some() {
                polygons.push(corners.to_vec());
            } else {
                let diagonal = terrain.cells[cell]
                    .ok_or("Retained terrain cell lacks its authored diagonal")?;
                polygons.extend(
                    diagonal
                        .triangles()
                        .map(|face| face.map(|index| corners[index]).to_vec()),
                );
            }
            if polygons.len() > MAX_NAVMESH_NODES {
                return Err(format!(
                    "Convex terrain sector exceeds the native {MAX_NAVMESH_NODES}-polygon capacity"
                ));
            }
        }
    }
    Ok(polygons)
}

fn assemble(terrain: &Terrain, polygons: &[Vec<usize>]) -> Result<NavTerrain, String> {
    let mut native = ZeroHeapNavMesh::default();
    native.node_count = polygons.len();
    let mut heights = [[0.0; MAX_POLY_VERTICES]; MAX_NAVMESH_NODES];
    let mut centre_heights = [0.0; MAX_NAVMESH_NODES];
    let mut half_edges = BTreeMap::new();
    for (index, face) in polygons.iter().enumerate() {
        let polygon = &mut native.polygons[index];
        polygon.vertex_count = face.len() as u8;
        let mut centre = [0.0; 3];
        for (lane, &vertex) in face.iter().enumerate() {
            let p = terrain
                .point(vertex)
                .ok_or("Navmesh polygon refers to an absent terrain vertex")?;
            polygon.vertices[lane] = [p[0], p[2]];
            heights[index][lane] = p[1];
            for axis in 0..3 {
                centre[axis] += f64::from(p[axis]);
            }
        }
        let centre = centre.map(|v| (v / face.len() as f64) as f32);
        polygon.center = [centre[0], centre[2]];
        centre_heights[index] = centre[1];
        for (edge, &a) in face.iter().enumerate() {
            let b = face[(edge + 1) % face.len()];
            if half_edges.insert([a, b], (index, edge)).is_some() {
                return Err("Navmesh has a nonmanifold oriented edge".into());
            }
        }
    }
    for (&[a, b], &(node, edge)) in &half_edges {
        if let Some(&(neighbor, _)) = half_edges.get(&[b, a]) {
            native.polygons[node].neighbors[edge] = neighbor as u8;
        }
    }
    Ok(NavTerrain {
        native,
        heights,
        centre_heights,
    })
}

fn area(a: [f32; 2], b: [f32; 2], p: [f64; 2]) -> f64 {
    let [a, b] = [a, b].map(|point| point.map(f64::from));
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn locate(nav: &NavTerrain, xz: [f64; 2]) -> Result<(usize, [f64; 3]), String> {
    if xz.iter().any(|v| !v.is_finite() || v.abs() > 1e8) {
        return Err("Route endpoint is outside the finite navigation coordinate domain".into());
    }
    let (node, polygon) = nav.native.polygons[..nav.native.node_count]
        .iter()
        .enumerate()
        .find(|(_, polygon)| {
            let vertices = &polygon.vertices[..usize::from(polygon.vertex_count)];
            (0..vertices.len())
                .all(|i| area(vertices[i], vertices[(i + 1) % vertices.len()], xz) >= 0.0)
        })
        .ok_or("Route endpoint is outside radius-cleared navigation polygons")?;
    let [a, b, c, ..] = polygon.vertices;
    let denom = area(a, b, c.map(f64::from));
    let weights = [
        area(b, c, xz) / denom,
        area(c, a, xz) / denom,
        area(a, b, xz) / denom,
    ];
    let elevation = weights
        .into_iter()
        .zip(nav.heights[node])
        .map(|(w, h)| w * f64::from(h))
        .sum();
    Ok((node, [xz[0], elevation, xz[1]]))
}

fn coordinates(point: [f64; 3]) -> Value {
    Value::List(point.into_iter().map(Value::F64).collect())
}

fn route(nav: &NavTerrain, start: [f64; 2], goal: [f64; 2]) -> Result<Value, String> {
    let (start_node, start) = locate(nav, start)?;
    let (goal_node, goal) = locate(nav, goal)?;
    let native = &nav.native;
    let a = native.polygons[start_node].center;
    let b = native.polygons[goal_node].center;
    if native.find_containing_polygon(a) != Some(start_node)
        || native.find_containing_polygon(b) != Some(goal_node)
    {
        return Err(
            "Route polygon centres are ambiguous at the native navigation precision".into(),
        );
    }
    let mut points = [[0.0; 2]; MAX_PATH_WAYPOINTS];
    let count = native.find_path(a, b, &mut points);
    if count == 0 {
        return Err("No connected navigation corridor between the supplied route endpoints".into());
    }
    let mut nodes = vec![start_node];
    for point in &points[1..count - 1] {
        let node = native.polygons[..nav.native.node_count]
            .iter()
            .position(|polygon| polygon.center == *point)
            .ok_or("Native navigation waypoint cannot be matched to its polygon")?;
        nodes.push(node);
    }
    if goal_node != start_node {
        nodes.push(goal_node);
    }
    let mut portals = Vec::with_capacity(nodes.len().saturating_sub(1));
    for pair in nodes.windows(2) {
        let polygon = &native.polygons[pair[0]];
        let count = usize::from(polygon.vertex_count);
        let edge = polygon.neighbors[..count]
            .iter()
            .position(|&id| id as usize == pair[1])
            .ok_or("Native route exceeded the bounded corridor waypoint count")?;
        let endpoint = |i: usize| {
            coordinates([
                f64::from(polygon.vertices[i][0]),
                f64::from(nav.heights[pair[0]][i]),
                f64::from(polygon.vertices[i][1]),
            ])
        };
        portals.push(Value::Record(BTreeMap::from([
            ("left".into(), endpoint((edge + 1) % count)),
            ("right".into(), endpoint(edge)),
        ])));
    }
    Ok(Value::Record(BTreeMap::from([
        ("start".into(), coordinates(start)),
        ("goal".into(), coordinates(goal)),
        ("portals".into(), Value::List(portals)),
    ])))
}

#[cfg(test)]
mod wp19_tests {
    use super::*;
    use crate::{artifact::AttributedMesh, record, AssetWorkspace, ToolLimits};
    use qualia_core_db::{
        bundle::semantic_model::SemanticModelBuilder,
        container_10d::{
            read_texture_coordinate_section_into, TypedFieldRecord, TypedPayloadResolver,
            FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
            FIELD_KIND_INSTANCE_BATCH, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
        },
        render::{assets::ImportedMesh, compile_10d::decode_10d_mesh},
    };
    use std::sync::atomic::AtomicBool;

    fn test_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    fn box_brush_val(id: &str, min: [f64; 3], max: [f64; 3]) -> Value {
        let plane = |n: [f64; 3], d: f64| {
            Value::List(vec![
                Value::F64(n[0]),
                Value::F64(n[1]),
                Value::F64(n[2]),
                Value::F64(d),
            ])
        };
        Value::Record(BTreeMap::from([
            ("id".into(), Value::String(id.into())),
            ("kind".into(), Value::String("generic".into())),
            ("material".into(), Value::String("concrete".into())),
            (
                "planes".into(),
                Value::List(vec![
                    plane([1.0, 0.0, 0.0], max[0]),
                    plane([-1.0, 0.0, 0.0], -min[0]),
                    plane([0.0, 1.0, 0.0], max[1]),
                    plane([0.0, -1.0, 0.0], -min[1]),
                    plane([0.0, 0.0, 1.0], max[2]),
                    plane([0.0, 0.0, -1.0], -min[2]),
                ]),
            ),
        ]))
    }

    #[test]
    fn halfspace_room_ramp_and_arch_compile_watertight_and_seal_two_tier_10d() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // (1) Sealed Room preset with .map + .usda interchange
        let room_res = host
            .compile_halfspace_convex_10d(&BTreeMap::from([
                ("preset".into(), Value::String("room".into())),
                (
                    "origin".into(),
                    Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
                ),
                (
                    "size".into(),
                    Value::List(vec![Value::F64(4.0), Value::F64(3.0), Value::F64(4.0)]),
                ),
                ("wall_thickness_m".into(), Value::F64(0.2)),
                ("emit_map".into(), Value::Bool(true)),
                ("emit_usda".into(), Value::Bool(true)),
            ]))
            .unwrap();
        let room_rec = record(&room_res).unwrap();
        assert_eq!(room_rec.get("all_watertight"), Some(&Value::Bool(true)));
        assert!(room_rec.contains_key("map"));
        assert!(room_rec.contains_key("usda"));
        let assembly_handle = room_rec.get("assembly").unwrap();
        let assembly_bytes = &host.workspace.encoded(assembly_handle).unwrap().bytes;
        let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut recs = scratch;
        let view = TypedPayloadResolver::new(assembly_bytes, &[], &mut scratch, &mut recs).unwrap();
        assert!(view
            .payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
            .next()
            .is_some());
        assert!(view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).next().is_some());
        assert!(view
            .payloads_of_kind(FIELD_KIND_INSTANCE_BATCH)
            .next()
            .is_some());
        assert!(SemanticModelBuilder::new(16 * 1024 * 1024)
            .merge_10d(assembly_bytes)
            .is_ok());

        // (2) Sloped Ramp preset + UV01 check on first archetype
        let ramp_res = host
            .compile_halfspace_convex_10d(&BTreeMap::from([
                ("preset".into(), Value::String("ramp".into())),
                (
                    "min".into(),
                    Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
                ),
                (
                    "max".into(),
                    Value::List(vec![Value::F64(4.0), Value::F64(1.0), Value::F64(2.0)]),
                ),
            ]))
            .unwrap();
        let ramp_rec = record(&ramp_res).unwrap();
        assert_eq!(ramp_rec.get("all_watertight"), Some(&Value::Bool(true)));
        let Value::F64(vol) = ramp_rec.get("total_volume_m3").unwrap() else {
            panic!("expected volume");
        };
        assert!((vol - 4.0).abs() < 1e-6);
        let Value::List(archs) = ramp_rec.get("archetypes").unwrap() else {
            panic!("expected archetypes");
        };
        let arch0 = record(&archs[0]).unwrap();
        assert_eq!(arch0.get("euler_characteristic"), Some(&Value::I64(2)));
        assert_eq!(arch0.get("boundary_half_edges"), Some(&Value::U64(0)));
        let arch_bytes = &host.workspace.encoded(arch0.get("resource").unwrap()).unwrap().bytes;
        let Value::U64(rvcount) = arch0.get("render_vertex_count").unwrap() else {
            panic!("expected render_vertex_count");
        };
        let rv_len = *rvcount as usize;
        let decoded_ramp = decode_10d_mesh(arch_bytes).unwrap();
        assert_eq!(decoded_ramp.positions.len(), rv_len);
        let mut uv_buf = vec![[0.0f32; 2]; rv_len];
        let uv_n = read_texture_coordinate_section_into(arch_bytes, rv_len, &mut uv_buf).unwrap();
        assert_eq!(uv_n, rv_len);

        // (3) Vaulted Arch preset
        let arch_res = host
            .compile_halfspace_convex_10d(&BTreeMap::from([
                ("preset".into(), Value::String("arch".into())),
                ("segments".into(), Value::U64(7)),
            ]))
            .unwrap();
        let arch_rec = record(&arch_res).unwrap();
        assert_eq!(arch_rec.get("all_watertight"), Some(&Value::Bool(true)));
        assert_eq!(arch_rec.get("brush_count"), Some(&Value::U64(9)));
    }

    #[test]
    fn intentional_quarter_meter_gap_emits_3d_polyline_leak_witness() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // Sealed room: expect sealed = true
        let sealed_room = host
            .compile_halfspace_convex_10d(&BTreeMap::from([
                ("preset".into(), Value::String("room".into())),
                (
                    "size".into(),
                    Value::List(vec![Value::F64(4.0), Value::F64(3.0), Value::F64(4.0)]),
                ),
                ("wall_thickness_m".into(), Value::F64(0.2)),
            ]))
            .unwrap();
        let sealed_mesh = record(&sealed_room).unwrap().get("mesh").unwrap().clone();
        let ok = host
            .verify_cavity_enclosure_witness(&BTreeMap::from([
                ("mesh".into(), sealed_mesh),
                (
                    "seed".into(),
                    Value::List(vec![Value::F64(2.0), Value::F64(1.5), Value::F64(2.0)]),
                ),
                ("voxel_size_m".into(), Value::F64(0.08)),
            ]))
            .unwrap();
        let ok_rec = record(&ok).unwrap();
        assert_eq!(ok_rec.get("sealed"), Some(&Value::Bool(true)));

        // Room with an intentional 0.25 m vertical gap on East wall centered around z = 2.0
        let leak_room = host
            .compile_halfspace_convex_10d(&BTreeMap::from([
                ("preset".into(), Value::String("room".into())),
                (
                    "size".into(),
                    Value::List(vec![Value::F64(4.0), Value::F64(3.0), Value::F64(4.0)]),
                ),
                ("wall_thickness_m".into(), Value::F64(0.2)),
                (
                    "openings".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("wall".into(), Value::String("east".into())),
                        ("offset_m".into(), Value::F64(1.675)),
                        ("width_m".into(), Value::F64(0.25)),
                        ("height_m".into(), Value::F64(2.4)),
                        ("sill_m".into(), Value::F64(0.1)),
                    ]))]),
                ),
            ]))
            .unwrap();
        let leak_mesh = record(&leak_room).unwrap().get("mesh").unwrap().clone();
        let breach = host
            .verify_cavity_enclosure_witness(&BTreeMap::from([
                ("mesh".into(), leak_mesh),
                (
                    "seed".into(),
                    Value::List(vec![Value::F64(2.0), Value::F64(1.5), Value::F64(2.0)]),
                ),
                ("voxel_size_m".into(), Value::F64(0.08)),
            ]))
            .unwrap();
        let b_rec = record(&breach).unwrap();
        assert_eq!(b_rec.get("sealed"), Some(&Value::Bool(false)));
        let Value::List(poly) = b_rec.get("witness_polyline").unwrap() else {
            panic!("expected polyline");
        };
        assert!(poly.len() >= 2);
        let Value::List(bc) = b_rec.get("breach_coordinate").unwrap() else {
            panic!("expected breach coordinate");
        };
        let bz = num(&bc[2]).unwrap();
        assert!((bz - 2.0).abs() < 0.25, "witness missed 0.25m gap: bz={bz}");
        let throat = num(b_rec.get("min_aperture_throat_width_m").unwrap()).unwrap();
        assert!((throat - 0.25).abs() < 0.06, "expected ~0.25m gap, got {throat}");
    }

    #[test]
    fn multi_story_two_floor_staircase_rejected_in_2d_succeeds_and_routes_in_voxel_3d() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // Compose a genuine 2-story stacked structure:
        // Floor 1: x in [0, 6], z in [0, 4], y in [0.0, 0.2]
        // Floor 2: x in [0, 6], z in [2.2, 4.0], y in [2.6, 2.8] (overhanging z=[2.2..4.0] above Floor 1!)
        // Staircase in z in [0.4..1.8] climbing along +X from x=1.0 (y=0.2) to x=4.6 (y=2.8) with 13 steps (0.20m rise each)
        // Bridge landing connecting stair top to Floor 2 at x in [4.6, 6.0], z in [0.4, 2.2], y in [2.6, 2.8]
        let mut brushes = vec![
            box_brush_val("floor1", [0.0, 0.0, 0.0], [6.0, 0.2, 4.0]),
            box_brush_val("floor2", [0.0, 2.6, 2.2], [6.0, 2.8, 4.0]),
            box_brush_val("upper_landing", [4.4, 2.6, 0.4], [6.0, 2.8, 2.2]),
        ];
        let risers = 13usize;
        let dx_step = (4.4 - 1.8) / risers as f64;
        let dy_step = (2.8 - 0.2) / risers as f64;
        for i in 0..risers {
            let x0 = 1.8 + i as f64 * dx_step;
            let x1 = x0 + dx_step;
            let y1 = 0.2 + (i + 1) as f64 * dy_step;
            let y0 = (y1 - dy_step * 2.0).max(0.0);
            brushes.push(box_brush_val(
                &format!("step_{i}"),
                [x0, y0, 0.4],
                [x1, y1, 1.8],
            ));
        }

        let compiled = host
            .compile_halfspace_convex_10d(&BTreeMap::from([(
                "brushes".into(),
                Value::List(brushes),
            )]))
            .unwrap();
        let mesh_handle = record(&compiled).unwrap().get("mesh").unwrap().clone();
        let Artifact::Mesh(raw_mesh) = host.workspace.get(&mesh_handle).unwrap().clone() else {
            panic!("expected mesh");
        };
        let attr_handle = host
            .admit_artifact(TypedArtifact::AttributedMesh(Arc::new(AttributedMesh {
                surface: ImportedMesh {
                    mesh: raw_mesh.clone(),
                    normals: None,
                    tangents: None,
                    texture_coordinates_0: None,
                    materials: Vec::new(),
                    texture_dependencies: Vec::new(),
                    submeshes: Vec::new(),
                },
                uv1: Vec::new(),
                vertex_colors: Vec::new(),
                skin_weights: Vec::new(),
                morph_targets: Arc::from([]),
                protected_faces: Vec::new(),
            })))
            .unwrap();

        // Legacy 2D terrain mode must reject overlapping multi-height geometry!
        let legacy_err = host.build_navmesh(&BTreeMap::from([
            ("source".into(), attr_handle.clone()),
            ("agent_radius_m".into(), Value::F64(0.25)),
            ("max_slope_deg".into(), Value::F64(45.0)),
            ("step_height_m".into(), Value::F64(0.30)),
        ]));
        assert!(legacy_err.is_err(), "Legacy 2D must reject stacked 2-story mesh");

        // mode = "voxel_3d" succeeds and routes A* from Floor 1 up stairs to Floor 2!
        let nav3d = host
            .build_navmesh(&BTreeMap::from([
                ("mode".into(), Value::String("voxel_3d".into())),
                ("source".into(), attr_handle),
                ("cell_size_m".into(), Value::F64(0.20)),
                ("cell_height_m".into(), Value::F64(0.05)),
                ("agent_radius_m".into(), Value::F64(0.25)),
                ("agent_height_m".into(), Value::F64(1.8)),
                ("max_slope_deg".into(), Value::F64(45.0)),
                ("step_height_m".into(), Value::F64(0.30)),
                (
                    "start".into(),
                    Value::List(vec![Value::F64(0.8), Value::F64(0.2), Value::F64(3.2)]),
                ),
                (
                    "goal".into(),
                    Value::List(vec![Value::F64(1.0), Value::F64(2.8), Value::F64(3.2)]),
                ),
            ]))
            .unwrap();
        let rec = record(&nav3d).unwrap();
        assert_eq!(rec.get("layout"), Some(&Value::String("navmesh3d.voxel-v1".into())));
        let Value::U64(layers) = rec.get("max_layers_per_column").unwrap() else {
            panic!();
        };
        assert!(*layers >= 2, "expected >= 2 stacked layers in overlapping column, got {layers}");

        let route = record(rec.get("route").unwrap()).unwrap();
        let Value::List(wps) = route.get("waypoints").unwrap() else {
            panic!();
        };
        assert!(wps.len() >= 3);
        let Value::List(r_start) = route.get("start").unwrap() else {
            panic!();
        };
        let Value::List(r_goal) = route.get("goal").unwrap() else {
            panic!();
        };
        assert!(num(&r_start[1]).unwrap() < 0.5, "start should be on floor 1");
        assert!(num(&r_goal[1]).unwrap() > 2.4, "goal should be on floor 2");

        // Verify all 4 spatial affordance metrics are finite and physically bounded
        let throat = num(rec.get("min_throat_m").unwrap()).unwrap();
        let flank = num(rec.get("flank_route_independence_ratio").unwrap()).unwrap();
        let sight = num(rec.get("eye_height_sightline_openness").unwrap()).unwrap();
        let cover = num(rec.get("sheltered_cover_sample_ratio").unwrap()).unwrap();
        assert!(throat.is_finite() && throat > 0.0);
        assert!(flank.is_finite() && (0.0..=1.0).contains(&flank));
        assert!(sight.is_finite() && (0.0..=1.0).contains(&sight));
        assert!(cover.is_finite() && (0.0..=1.0).contains(&cover));
    }

    #[test]
    fn legacy_25d_heightfield_mode_remains_compatible() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);
        let hf = host
            .admit_artifact(TypedArtifact::FieldLattice(Arc::new(
                FieldLattice::DenseF32 {
                    axes: vec![9, 9],
                    samples: vec![0.0; 81],
                },
            )))
            .unwrap();
        let out = host
            .build_navmesh(&BTreeMap::from([
                ("source".into(), hf),
                ("cell_size_m".into(), Value::F64(1.0)),
                ("agent_radius_m".into(), Value::F64(0.5)),
                ("max_slope_deg".into(), Value::F64(45.0)),
                ("step_height_m".into(), Value::F64(0.5)),
                ("start".into(), Value::List(vec![Value::F64(1.5), Value::F64(1.5)])),
                ("goal".into(), Value::List(vec![Value::F64(6.5), Value::F64(6.5)])),
            ]))
            .unwrap();
        let rec = record(&out).unwrap();
        assert_eq!(rec.get("layout"), Some(&Value::String("navmesh25d.xyz-v1".into())));
    }

    #[test]
    fn voxel_3d_detects_flank_route_independence_on_ring_courtyard() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // Build a hollow rectangular ring platform around a courtyard hole:
        // North walkway: x in [0, 6], z in [0, 1.4], y in [0, 0.2]
        // South walkway: x in [0, 6], z in [3.6, 5.0], y in [0, 0.2]
        // West bridge:   x in [0, 1.4], z in [1.4, 3.6], y in [0, 0.2]
        // East bridge:   x in [4.6, 6.0], z in [1.4, 3.6], y in [0, 0.2]
        // Two independent routes connect West center (0.7, 2.5) <-> East center (5.3, 2.5)
        // around the open center courtyard hole x in [1.4..4.6], z in [1.4..3.6]!
        let ring = host
            .compile_halfspace_convex_10d(&BTreeMap::from([(
                "brushes".into(),
                Value::List(vec![
                    box_brush_val("north_walk", [0.0, 0.0, 0.0], [6.0, 0.2, 1.4]),
                    box_brush_val("south_walk", [0.0, 0.0, 3.6], [6.0, 0.2, 5.0]),
                    box_brush_val("west_bridge", [0.0, 0.0, 1.4], [1.4, 0.2, 3.6]),
                    box_brush_val("east_bridge", [4.6, 0.0, 1.4], [6.0, 0.2, 3.6]),
                ]),
            )]))
            .unwrap();
        let ring_mesh = record(&ring).unwrap().get("mesh").unwrap().clone();
        let nav = host
            .build_navmesh(&BTreeMap::from([
                ("mode".into(), Value::String("voxel_3d".into())),
                ("source".into(), ring_mesh),
                ("cell_size_m".into(), Value::F64(0.20)),
                ("agent_radius_m".into(), Value::F64(0.25)),
                ("agent_height_m".into(), Value::F64(1.8)),
                ("max_slope_deg".into(), Value::F64(45.0)),
                ("step_height_m".into(), Value::F64(0.30)),
                (
                    "start".into(),
                    Value::List(vec![Value::F64(0.7), Value::F64(0.2), Value::F64(2.5)]),
                ),
                (
                    "goal".into(),
                    Value::List(vec![Value::F64(5.3), Value::F64(0.2), Value::F64(2.5)]),
                ),
            ]))
            .unwrap();
        let rec = record(&nav).unwrap();
        let flank = num(rec.get("flank_route_independence_ratio").unwrap()).unwrap();
        assert!(
            flank > 0.5,
            "symmetric dual-route ring courtyard should report high flank independence, got {flank}"
        );
    }
}
