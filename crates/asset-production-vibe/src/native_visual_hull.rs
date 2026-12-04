//! Calibrated silhouette intersection, sparse 8^3 colored TSDF fusion,
//! regularized Hermite QEF Dual Contouring, and native .10d SDFB+HOLO sealing.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use crate::artifact::{AttributedMesh, FieldLattice};
use crate::*;
use qualia_core_db::{
    bundle::entity_verifier::verify_entity_10d,
    container_10d::sdf_brick_section::{
        encode_sdfb_into, read_container_sdfb, sdfb_encoded_len, seal_10d_with_sdfb, SdfBrickGrid,
        SdfBrickKey, SdfBrickRecord, SdfSampleEncoding, SDFB_OCCUPANCY_BYTES, SDFB_SAMPLES,
    },
    q_hash,
    render::{
        assets::{ImportedMesh, Mesh},
        compile_10d::{
            compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
            Compile10dExtras,
        },
    },
    specialized_libs::computational_geometry::{
        isosurface::{
            dual_contour_hermite_3d, marching_cubes, required_dual_contour_capacity,
            HermiteQefConfig,
        },
        Point3,
    },
};
use surface_pbr_studio::{Bvh, Mesh as StudioMesh, Ray, Vec3 as StudioVec3};

struct Silhouette<'a> {
    raster: &'a crate::graphics::Rgba,
    /// Row-major clip-from-local transform. Vertical NDC is positive upward.
    clip: [[f64; 4]; 4],
}

impl Silhouette<'_> {
    fn contains(&self, position: [f64; 3], threshold: u8) -> bool {
        let clip = self
            .clip
            .map(|row| row[0] * position[0] + row[1] * position[1] + row[2] * position[2] + row[3]);
        let [x, y, z, w] = clip;
        if w <= 0.0 || x.abs() > w || y.abs() > w || z.abs() > w {
            return false;
        }
        let width = self.raster.width as usize;
        let height = self.raster.height as usize;
        let x = (((x / w + 1.0) * 0.5 * width as f64).floor() as usize).min(width - 1);
        let y = (((1.0 - y / w) * 0.5 * height as f64).floor() as usize).min(height - 1);
        self.raster.pixels[y * width + x][3] >= threshold
    }
}

const BRICK_DIM: usize = 8;
const BRICK_VOXELS: usize = BRICK_DIM * BRICK_DIM * BRICK_DIM;

#[derive(Clone)]
struct SparseBrick8 {
    tsdf: [f32; BRICK_VOXELS],
    weight: [f32; BRICK_VOXELS],
    rgb: [[f32; 3]; BRICK_VOXELS],
    normal: [[f32; 3]; BRICK_VOXELS],
    color_weight: [f32; BRICK_VOXELS],
}

impl Default for SparseBrick8 {
    fn default() -> Self {
        Self {
            tsdf: [1.0; BRICK_VOXELS],
            weight: [0.0; BRICK_VOXELS],
            rgb: [[0.0; 3]; BRICK_VOXELS],
            normal: [[0.0; 3]; BRICK_VOXELS],
            color_weight: [0.0; BRICK_VOXELS],
        }
    }
}

#[derive(Clone)]
struct DepthNormalRgbView {
    width: usize,
    height: usize,
    origin: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    forward: [f64; 3],
    half_extent_x: f64,
    half_extent_y: f64,
    depth_m: Vec<f32>,
    normals: Vec<[f32; 3]>,
    rgb: Vec<[f32; 3]>,
    channel_id: u16,
}

impl DepthNormalRgbView {
    fn sample_voxel(
        &self,
        p: [f64; 3],
        depth_jump_thresh: f64,
    ) -> Option<(f64, [f32; 3], [f32; 3], f32)> {
        let dx = p[0] - self.origin[0];
        let dy = p[1] - self.origin[1];
        let dz = p[2] - self.origin[2];
        let u_m = dx * self.right[0] + dy * self.right[1] + dz * self.right[2];
        let v_m = dx * self.up[0] + dy * self.up[1] + dz * self.up[2];
        let z_vox = dx * self.forward[0] + dy * self.forward[1] + dz * self.forward[2];
        if z_vox <= 0.0 {
            return None;
        }
        let u_norm = (u_m / self.half_extent_x + 1.0) * 0.5;
        let v_norm = (v_m / self.half_extent_y + 1.0) * 0.5;
        if !(0.0..1.0).contains(&u_norm) || !(0.0..1.0).contains(&v_norm) {
            return None;
        }
        let px = ((u_norm * self.width as f64).floor() as usize).min(self.width - 1);
        let py = ((v_norm * self.height as f64).floor() as usize).min(self.height - 1);
        let idx = py * self.width + px;
        let d = f64::from(self.depth_m[idx]);
        if !d.is_finite() || d <= 0.0 {
            return None;
        }
        // Depth-jump border guard across 8-neighborhood to suppress foreground-background bleed.
        let mut jump = false;
        let y0 = py.saturating_sub(1);
        let y1 = (py + 1).min(self.height - 1);
        let x0 = px.saturating_sub(1);
        let x1 = (px + 1).min(self.width - 1);
        for ny in y0..=y1 {
            for nx in x0..=x1 {
                let nb_d = f64::from(self.depth_m[ny * self.width + nx]);
                if nb_d <= 0.0 || !nb_d.is_finite() || (nb_d - d).abs() > depth_jump_thresh {
                    jump = true;
                    break;
                }
            }
            if jump {
                break;
            }
        }
        let normal = self.normals[idx];
        let cos_inc = (-(f64::from(normal[0]) * self.forward[0]
            + f64::from(normal[1]) * self.forward[1]
            + f64::from(normal[2]) * self.forward[2]))
        .clamp(0.15, 1.0) as f32;
        let weight = if jump { cos_inc * 0.2 } else { cos_inc };
        Some((d - z_vox, normal, self.rgb[idx], weight))
    }
}

#[derive(Clone, Copy)]
struct BoxBounds {
    min: [f64; 3],
    max: [f64; 3],
}

fn greedy_graph_color_instances(boxes: &[BoxBounds], proximity_gap: f64) -> Vec<u16> {
    let n = boxes.len();
    if n <= 1 {
        return vec![0; n];
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in (i + 1)..n {
            let mut close = true;
            for axis in 0..3 {
                if boxes[i].max[axis] + proximity_gap < boxes[j].min[axis]
                    || boxes[j].max[axis] + proximity_gap < boxes[i].min[axis]
                {
                    close = false;
                    break;
                }
            }
            if close {
                adj[i].push(j);
                adj[j].push(i);
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| adj[b].len().cmp(&adj[a].len()).then(a.cmp(&b)));
    let mut colors = vec![u16::MAX; n];
    for u in order {
        let mut used = BTreeSet::new();
        for &v in &adj[u] {
            if colors[v] != u16::MAX {
                used.insert(colors[v]);
            }
        }
        let mut c = 0u16;
        while used.contains(&c) {
            c = c.saturating_add(1);
        }
        colors[u] = c;
    }
    colors
}

fn extract_mesh_components(mesh: &Mesh) -> Vec<Vec<usize>> {
    let nf = mesh.triangles.len();
    if nf == 0 {
        return Vec::new();
    }
    let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); mesh.positions.len()];
    for (fi, tri) in mesh.triangles.iter().enumerate() {
        for &v in tri {
            if let Some(slot) = vert_faces.get_mut(v as usize) {
                slot.push(fi);
            }
        }
    }
    let mut visited = vec![false; nf];
    let mut comps = Vec::new();
    for start in 0..nf {
        if visited[start] {
            continue;
        }
        let mut comp = Vec::new();
        let mut q = VecDeque::new();
        visited[start] = true;
        q.push_back(start);
        while let Some(f) = q.pop_front() {
            comp.push(f);
            for &v in &mesh.triangles[f] {
                if let Some(inc) = vert_faces.get(v as usize) {
                    for &nb in inc {
                        if !visited[nb] {
                            visited[nb] = true;
                            q.push_back(nb);
                        }
                    }
                }
            }
        }
        comps.push(comp);
    }
    comps
}

fn synthesize_views_from_mesh(
    mesh: &Mesh,
    bmin: [f64; 3],
    bmax: [f64; 3],
    view_res: usize,
    proximity_gap: f64,
) -> (Vec<DepthNormalRgbView>, usize) {
    let mut studio = StudioMesh::new();
    studio.positions = mesh
        .positions
        .iter()
        .map(|p| StudioVec3::new(p[0], p[1], p[2]))
        .collect();
    studio.indices.reserve(mesh.triangles.len() * 3);
    for t in &mesh.triangles {
        studio.indices.push(t[0]);
        studio.indices.push(t[1]);
        studio.indices.push(t[2]);
    }
    studio.compute_normals();
    let bvh = Bvh::build(&studio);

    // Compute per-component AABBs and graph-color proximate components into distinct channels.
    let comps = extract_mesh_components(mesh);
    let comp_boxes: Vec<BoxBounds> = comps
        .iter()
        .map(|tris| {
            let mut min = [f64::INFINITY; 3];
            let mut max = [f64::NEG_INFINITY; 3];
            for &fi in tris {
                for &vi in &mesh.triangles[fi] {
                    let p = mesh.positions[vi as usize];
                    for a in 0..3 {
                        min[a] = min[a].min(f64::from(p[a]));
                        max[a] = max[a].max(f64::from(p[a]));
                    }
                }
            }
            BoxBounds { min, max }
        })
        .collect();
    let comp_colors = greedy_graph_color_instances(&comp_boxes, proximity_gap);
    let mut tri_channel = vec![0u16; mesh.triangles.len()];
    let mut max_channel = 0u16;
    for (ci, tris) in comps.iter().enumerate() {
        let ch = comp_colors[ci];
        max_channel = max_channel.max(ch);
        for &fi in tris {
            tri_channel[fi] = ch;
        }
    }
    let channel_count = (max_channel as usize) + 1;

    let center = [
        0.5 * (bmin[0] + bmax[0]),
        0.5 * (bmin[1] + bmax[1]),
        0.5 * (bmin[2] + bmax[2]),
    ];
    let extent = [
        (bmax[0] - bmin[0]).max(1e-4),
        (bmax[1] - bmin[1]).max(1e-4),
        (bmax[2] - bmin[2]).max(1e-4),
    ];
    let diag = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2])
        .sqrt()
        .max(1e-3);
    let cam_dist = diag * 1.6;
    let half_ext = diag * 0.62;

    let dirs: [[f64; 3]; 14] = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0],
        [-1.0, 1.0, 1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0],
    ];

    let mut views = Vec::new();
    for dir_raw in dirs {
        let dlen = (dir_raw[0] * dir_raw[0] + dir_raw[1] * dir_raw[1] + dir_raw[2] * dir_raw[2]).sqrt();
        let fwd = [dir_raw[0] / dlen, dir_raw[1] / dlen, dir_raw[2] / dlen];
        let world_up = if fwd[1].abs() > 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let rx = fwd[1] * world_up[2] - fwd[2] * world_up[1];
        let ry = fwd[2] * world_up[0] - fwd[0] * world_up[2];
        let rz = fwd[0] * world_up[1] - fwd[1] * world_up[0];
        let rlen = (rx * rx + ry * ry + rz * rz).sqrt().max(1e-9);
        let right = [rx / rlen, ry / rlen, rz / rlen];
        let up = [
            right[1] * fwd[2] - right[2] * fwd[1],
            right[2] * fwd[0] - right[0] * fwd[2],
            right[0] * fwd[1] - right[1] * fwd[0],
        ];
        let origin = [
            center[0] - fwd[0] * cam_dist,
            center[1] - fwd[1] * cam_dist,
            center[2] - fwd[2] * cam_dist,
        ];

        for ch in 0..channel_count {
            let mut depth_m = vec![f32::NAN; view_res * view_res];
            let mut normals = vec![[0.0f32; 3]; view_res * view_res];
            let mut rgb = vec![[0.0f32; 3]; view_res * view_res];
            let mut hit_any = false;
            for py in 0..view_res {
                let v_m = (-1.0 + 2.0 * (py as f64 + 0.5) / view_res as f64) * half_ext;
                for px in 0..view_res {
                    let u_m = (-1.0 + 2.0 * (px as f64 + 0.5) / view_res as f64) * half_ext;
                    let ray_origin = StudioVec3::new(
                        (origin[0] + u_m * right[0] + v_m * up[0]) as f32,
                        (origin[1] + u_m * right[1] + v_m * up[1]) as f32,
                        (origin[2] + u_m * right[2] + v_m * up[2]) as f32,
                    );
                    let ray = Ray::new(
                        ray_origin,
                        StudioVec3::new(fwd[0] as f32, fwd[1] as f32, fwd[2] as f32),
                    );
                    if let Some(hit) = bvh.intersect(&studio, &ray) {
                        let tri_idx = hit.triangle_index as usize;
                        if tri_idx < tri_channel.len() && tri_channel[tri_idx] as usize == ch {
                            let idx = py * view_res + px;
                            let mut n = hit.normal;
                            if n.dot(ray.direction) > 0.0 {
                                n = -n;
                            }
                            depth_m[idx] = hit.distance;
                            normals[idx] = [n.x, n.y, n.z];
                            let palette_r = 0.35 + 0.55 * ((ch as f32 * 0.618_034) % 1.0);
                            let palette_g = 0.45 + 0.45 * (((ch as f32 + 1.0) * 0.381_966) % 1.0);
                            let palette_b = 0.55 + 0.40 * (0.5 + 0.5 * n.z);
                            rgb[idx] = [palette_r, palette_g, palette_b];
                            hit_any = true;
                        }
                    }
                }
            }
            if hit_any {
                views.push(DepthNormalRgbView {
                    width: view_res,
                    height: view_res,
                    origin,
                    right,
                    up,
                    forward: fwd,
                    half_extent_x: half_ext,
                    half_extent_y: half_ext,
                    depth_m,
                    normals,
                    rgb,
                    channel_id: ch as u16,
                });
            }
        }
    }
    (views, channel_count)
}

fn close_sparse_micro_gaps(
    bricks: &mut BTreeMap<(u16, [i32; 3]), SparseBrick8>,
    tau: f32,
) {
    let keys: Vec<(u16, [i32; 3])> = bricks.keys().copied().collect();
    let sample_val = |map: &BTreeMap<(u16, [i32; 3]), SparseBrick8>,
                      ch: u16,
                      gx: i32,
                      gy: i32,
                      gz: i32|
     -> Option<(f32, f32, [f32; 3], [f32; 3])> {
        let bx = gx.div_euclid(BRICK_DIM as i32);
        let by = gy.div_euclid(BRICK_DIM as i32);
        let bz = gz.div_euclid(BRICK_DIM as i32);
        let lx = gx.rem_euclid(BRICK_DIM as i32) as usize;
        let ly = gy.rem_euclid(BRICK_DIM as i32) as usize;
        let lz = gz.rem_euclid(BRICK_DIM as i32) as usize;
        let b = map.get(&(ch, [bx, by, bz]))?;
        let idx = lx + BRICK_DIM * (ly + BRICK_DIM * lz);
        if b.weight[idx] > 0.0 {
            Some((b.tsdf[idx], b.weight[idx], b.normal[idx], b.rgb[idx]))
        } else {
            None
        }
    };

    const PAIRS: [[i32; 3]; 13] = [
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
        [1, 1, 0],
        [1, -1, 0],
        [1, 0, 1],
        [1, 0, -1],
        [0, 1, 1],
        [0, 1, -1],
        [1, 1, 1],
        [1, 1, -1],
        [1, -1, 1],
        [-1, 1, 1],
    ];

    let mut fills: Vec<((u16, [i32; 3]), usize, f32, f32, [f32; 3], [f32; 3])> = Vec::new();
    for &(ch, [bx, by, bz]) in &keys {
        let Some(brick) = bricks.get(&(ch, [bx, by, bz])) else {
            continue;
        };
        for lz in 0..BRICK_DIM {
            for ly in 0..BRICK_DIM {
                for lx in 0..BRICK_DIM {
                    let idx = lx + BRICK_DIM * (ly + BRICK_DIM * lz);
                    if brick.weight[idx] > 0.0 {
                        continue;
                    }
                    let gx = bx * BRICK_DIM as i32 + lx as i32;
                    let gy = by * BRICK_DIM as i32 + ly as i32;
                    let gz = bz * BRICK_DIM as i32 + lz as i32;
                    let mut sum_s = 0.0f32;
                    let mut sum_w = 0.0f32;
                    let mut sum_n = [0.0f32; 3];
                    let mut sum_c = [0.0f32; 3];
                    let mut pair_hits = 0u32;
                    for d in PAIRS {
                        if let (Some(a), Some(b)) = (
                            sample_val(bricks, ch, gx - d[0], gy - d[1], gz - d[2]),
                            sample_val(bricks, ch, gx + d[0], gy + d[1], gz + d[2]),
                        ) {
                            if a.0.abs() <= tau && b.0.abs() <= tau && (a.0 <= 0.0) == (b.0 <= 0.0) {
                                sum_s += 0.5 * (a.0 + b.0);
                                sum_w += 0.25 * (a.1 + b.1);
                                for axis in 0..3 {
                                    sum_n[axis] += 0.5 * (a.2[axis] + b.2[axis]);
                                    sum_c[axis] += 0.5 * (a.3[axis] + b.3[axis]);
                                }
                                pair_hits += 1;
                            }
                        }
                    }
                    if pair_hits >= 2 {
                        let inv = 1.0 / pair_hits as f32;
                        let n = [sum_n[0] * inv, sum_n[1] * inv, sum_n[2] * inv];
                        let nlen = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                        fills.push((
                            (ch, [bx, by, bz]),
                            idx,
                            sum_s * inv,
                            sum_w * inv,
                            [n[0] / nlen, n[1] / nlen, n[2] / nlen],
                            [sum_c[0] * inv, sum_c[1] * inv, sum_c[2] * inv],
                        ));
                    }
                }
            }
        }
    }

    for (key, idx, s, w, n, c) in fills {
        if let Some(b) = bricks.get_mut(&key) {
            b.tsdf[idx] = s;
            b.weight[idx] = w;
            b.normal[idx] = n;
            b.rgb[idx] = c;
            b.color_weight[idx] = w;
        }
    }
}

impl AssetHost<'_> {
    pub(crate) fn reconstruct_multiview_3d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "views",
                "bounds_min_m",
                "bounds_max_m",
                "resolution",
                "alpha_threshold",
            ],
        )?;
        let source = list(required(args, "views")?)?;
        if !(2..=16).contains(&source.len()) {
            return Err("Visual hull requires 2 to 16 calibrated silhouette views".into());
        }
        let resolution = count(args, "resolution", 32, 56)?;
        if resolution < 8 {
            return Err("Visual hull resolution must be at least 8".into());
        }
        let threshold = count(args, "alpha_threshold", 128, 255)? as u8;
        let min: [f64; 3] = vector(required(args, "bounds_min_m")?)?;
        let max: [f64; 3] = vector(required(args, "bounds_max_m")?)?;
        if min.iter().chain(&max).any(|v| v.abs() > 1e6)
            || min.iter().zip(max).any(|(&a, b)| b - a < 1e-5)
        {
            return Err("Visual hull needs increasing local metre bounds".into());
        }
        let samples = resolution.pow(3);
        let cells = (resolution - 1).pow(3);
        self.charge(
            samples.saturating_mul(source.len() * 64 + 128),
            samples
                .saturating_mul(12)
                .saturating_add(cells.saturating_mul(864)),
        )?;
        let mut views = Vec::with_capacity(source.len());
        for view in source {
            let view = record(view)?;
            fields(view, &["image", "clip_from_local"])?;
            let raster = self.rgba(required(view, "image")?)?;
            let matrix = list(required(view, "clip_from_local")?)?;
            let matrix = matrix
                .iter()
                .map(vector::<4>)
                .collect::<Result<Vec<_>, _>>()?;
            let clip: [[f64; 4]; 4] = matrix
                .try_into()
                .map_err(|_| "Visual hull camera requires four matrix rows")?;
            if raster.width == 0
                || raster.height == 0
                || clip.iter().flatten().any(|v| v.abs() > 1e9)
                || clip.iter().any(|row| row.iter().all(|&v| v == 0.0))
                || views.iter().any(|view: &Silhouette<'_>| view.clip == clip)
            {
                return Err("Invalid or duplicate calibrated silhouette camera".into());
            }
            views.push(Silhouette { raster, clip });
        }
        let spacing = std::array::from_fn::<_, 3, _>(|axis| {
            (max[axis] - min[axis]) / (resolution - 1) as f64
        });
        let mut grid = vec![1.0_f64; samples];
        let mut inside = 0usize;
        for z in 0..resolution {
            for y in 0..resolution {
                for x in 0..resolution {
                    let index = [x, y, z];
                    let point =
                        std::array::from_fn(|axis| min[axis] + index[axis] as f64 * spacing[axis]);
                    if views.iter().all(|view| view.contains(point, threshold)) {
                        if index.iter().any(|&v| v == 0 || v + 1 == resolution) {
                            return Err(
                                "Visual hull reaches the volume boundary; supply enclosing bounds"
                                    .into(),
                            );
                        }
                        grid[x + resolution * (y + resolution * z)] = -1.0;
                        inside += 1;
                    }
                }
            }
        }
        if inside == 0 {
            return Err("The calibrated silhouettes have no common sampled volume".into());
        }
        let mut vertices = vec![Point3::new(0.0, 0.0, 0.0); cells * 30];
        let mut triangles = vec![[0; 3]; cells * 10];
        let (vertex_count, face_count) = marching_cubes(
            &grid,
            resolution,
            resolution,
            resolution,
            spacing[0],
            spacing[1],
            spacing[2],
            min[0],
            min[1],
            min[2],
            0.0,
            &mut vertices,
            &mut triangles,
        )
        .map_err(|err| format!("Visual hull isosurface: {err:?}"))?;
        if !(1..=200_000).contains(&vertex_count) || !(1..=400_000).contains(&face_count) {
            return Err("Visual hull exceeds admitted mesh complexity or has no isosurface".into());
        }
        triangles.truncate(face_count);
        let mut indices = BTreeMap::<[u32; 3], u32>::new();
        let mut positions = Vec::with_capacity(vertex_count);
        let remap: Vec<_> = vertices[..vertex_count]
            .iter()
            .map(|p| {
                let position = [p.x as f32, p.y as f32, p.z as f32];
                let bits = position.map(|v| if v == 0.0 { 0 } else { v.to_bits() });
                *indices.entry(bits).or_insert_with(|| {
                    let slot = positions.len() as u32;
                    positions.push(position);
                    slot
                })
            })
            .collect();
        drop(vertices);
        for triangle in &mut triangles {
            *triangle = triangle.map(|slot| remap[slot as usize]);
        }
        if triangles.iter().any(|[a, b, c]| a == b || b == c || c == a) {
            return Err("Visual hull mesh degenerates at output coordinate precision".into());
        }
        let mut bounds_min = positions[0];
        let mut bounds_max = positions[0];
        for position in &positions {
            for axis in 0..3 {
                bounds_min[axis] = bounds_min[axis].min(position[axis]);
                bounds_max[axis] = bounds_max[axis].max(position[axis]);
            }
        }
        let mesh =
            self.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(AttributedMesh {
                surface: ImportedMesh {
                    mesh: Mesh {
                        positions,
                        triangles,
                        min: bounds_min,
                        max: bounds_max,
                    },
                    normals: None,
                    tangents: None,
                    texture_coordinates_0: None,
                    materials: vec![],
                    texture_dependencies: vec![],
                    submeshes: vec![],
                },
                uv1: vec![],
                vertex_colors: vec![],
                skin_weights: vec![],
                morph_targets: Arc::from([]),
                protected_faces: vec![],
            })))?;
        let field = self.admit_artifact(TypedArtifact::FieldLattice(Arc::new(
            FieldLattice::DenseF32 {
                axes: vec![resolution as u32; 3],
                samples: grid.into_iter().map(|v| v as f32).collect(),
            },
        )))?;
        Ok(Value::Record(Args::from([
            ("mesh".into(), mesh),
            ("field".into(), field),
            ("occupied_samples".into(), Value::U64(inside as u64)),
            (
                "origin_m".into(),
                Value::List(min.into_iter().map(Value::F64).collect()),
            ),
            (
                "spacing_m".into(),
                Value::List(spacing.into_iter().map(Value::F64).collect()),
            ),
        ])))
    }

    /// Sparse $8^3$ block-hashed Colored TSDF fusion with graph-colored multi-instance channels,
    /// cross-volume carving, depth-jump border guards, 26-neighbor gap closing, Hermite QEF
    /// Dual Contouring extraction, and `.10d` `SDFB` + `HOLO` (`0x0306`) sealing.
    pub(crate) fn fuse_sparse_colored_tsdf_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "views",
                "mesh",
                "bounds_min_m",
                "bounds_max_m",
                "voxel_size_m",
                "truncation_m",
                "resolution",
                "entity_iri",
            ],
        )?;
        let resolution = count(args, "resolution", 24, 40)?;
        if resolution < 8 {
            return Err("TSDF resolution must be in 8..=40".into());
        }
        let entity_iri = match args.get("entity_iri") {
            Some(v) => text(v)?.to_owned(),
            None => "urn:qualia:tsdf:sparse-colored-fusion:v1".to_owned(),
        };

        let source_mesh: Option<Mesh> = match args.get("mesh") {
            Some(val) => {
                let m = match self.workspace.get(val) {
                    Ok(Artifact::Mesh(m)) => m.clone(),
                    _ => match self.workspace.typed(val) {
                        Ok(TypedArtifact::AttributedMesh(am)) => am.surface.mesh.clone(),
                        _ => return Err("Expected Mesh or AttributedMesh handle".into()),
                    },
                };
                if m.positions.is_empty() || m.triangles.is_empty() {
                    return Err("fuse_sparse_colored_tsdf_10d requires non-empty mesh".into());
                }
                Some(m)
            }
            None => None,
        };

        // Determine bounding box and voxel size.
        let (mut bmin, mut bmax) = match (args.get("bounds_min_m"), args.get("bounds_max_m")) {
            (Some(lo), Some(hi)) => (vector::<3>(lo)?, vector::<3>(hi)?),
            _ => {
                let m = source_mesh
                    .as_ref()
                    .ok_or("Provide 'mesh' or both 'bounds_min_m'/'bounds_max_m'")?;
                let mut lo = [f64::INFINITY; 3];
                let mut hi = [f64::NEG_INFINITY; 3];
                for p in &m.positions {
                    for a in 0..3 {
                        lo[a] = lo[a].min(f64::from(p[a]));
                        hi[a] = hi[a].max(f64::from(p[a]));
                    }
                }
                (lo, hi)
            }
        };
        if bmin.iter().chain(&bmax).any(|v| !v.is_finite() || v.abs() > 1e6)
            || bmin.iter().zip(bmax).any(|(&a, b)| b - a <= 1e-6)
        {
            return Err("TSDF bounds must be finite and strictly increasing".into());
        }

        let raw_span = [bmax[0] - bmin[0], bmax[1] - bmin[1], bmax[2] - bmin[2]];
        let max_span = raw_span[0].max(raw_span[1]).max(raw_span[2]);
        let voxel_size = match args.get("voxel_size_m") {
            Some(v) => num(v)?,
            None => (max_span * 1.35) / (resolution.saturating_sub(2) as f64),
        };
        if !voxel_size.is_finite() || voxel_size <= 1e-5 {
            return Err("voxel_size_m must be finite and > 1e-5".into());
        }
        let tau = match args.get("truncation_m") {
            Some(v) => num(v)?,
            None => voxel_size * 2.5,
        };
        if !tau.is_finite() || tau <= voxel_size * 0.5 {
            return Err("truncation_m must exceed 0.5 * voxel_size_m".into());
        }

        // Pad bounds cleanly by truncation + 2 voxels so isosurface sits strictly interior.
        let pad = tau + 2.0 * voxel_size;
        for a in 0..3 {
            bmin[a] -= pad;
            bmax[a] += pad;
        }
        let nx = (((bmax[0] - bmin[0]) / voxel_size).ceil() as usize + 1).clamp(8, resolution + 8);
        let ny = (((bmax[1] - bmin[1]) / voxel_size).ceil() as usize + 1).clamp(8, resolution + 8);
        let nz = (((bmax[2] - bmin[2]) / voxel_size).ceil() as usize + 1).clamp(8, resolution + 8);
        let voxels_total = nx * ny * nz;
        self.charge(
            voxels_total.saturating_mul(64).saturating_add(32_768),
            voxels_total.saturating_mul(96).saturating_add(512 * 1024),
        )?;

        // Collect or synthesize calibrated depth/normal/RGB frames.
        let (views, color_channel_count) = if let Some(vlist) = args.get("views") {
            let items = list(vlist)?;
            if items.is_empty() || items.len() > 64 {
                return Err("TSDF fusion requires 1..=64 calibrated views".into());
            }
            let mut parsed = Vec::with_capacity(items.len());
            let mut max_ch = 0u16;
            for item in items {
                let rec = record(item)?;
                fields(
                    rec,
                    &[
                        "width",
                        "height",
                        "origin_m",
                        "right_m",
                        "up_m",
                        "forward_m",
                        "half_extent_x_m",
                        "half_extent_y_m",
                        "depth_m",
                        "normals",
                        "rgb",
                        "channel_id",
                    ],
                )?;
                let width = count(rec, "width", 32, 256)?;
                let height = count(rec, "height", 32, 256)?;
                let expected = width * height;
                let origin = vector::<3>(required(rec, "origin_m")?)?;
                let right = vector::<3>(required(rec, "right_m")?)?;
                let up = vector::<3>(required(rec, "up_m")?)?;
                let forward = vector::<3>(required(rec, "forward_m")?)?;
                let half_extent_x = num(required(rec, "half_extent_x_m")?)?;
                let half_extent_y = num(required(rec, "half_extent_y_m")?)?;
                let depth_list = list(required(rec, "depth_m")?)?;
                if depth_list.len() != expected {
                    return Err("TSDF view depth_m count != width * height".into());
                }
                let depth_m: Vec<f32> = depth_list
                    .iter()
                    .map(|v| num(v).map(|x| x as f32))
                    .collect::<Result<Vec<_>, _>>()?;
                let normals: Vec<[f32; 3]> = if let Some(nv) = rec.get("normals") {
                    let nl = list(nv)?;
                    if nl.len() != expected {
                        return Err("TSDF view normals count != width * height".into());
                    }
                    nl.iter()
                        .map(|n| {
                            let arr = vector::<3>(n)?;
                            Ok([arr[0] as f32, arr[1] as f32, arr[2] as f32])
                        })
                        .collect::<Result<Vec<_>, String>>()?
                } else {
                    vec![
                        [-forward[0] as f32, -forward[1] as f32, -forward[2] as f32];
                        expected
                    ]
                };
                let rgb: Vec<[f32; 3]> = if let Some(cv) = rec.get("rgb") {
                    let cl = list(cv)?;
                    if cl.len() != expected {
                        return Err("TSDF view rgb count != width * height".into());
                    }
                    cl.iter()
                        .map(|c| {
                            let arr = vector::<3>(c)?;
                            Ok([arr[0] as f32, arr[1] as f32, arr[2] as f32])
                        })
                        .collect::<Result<Vec<_>, String>>()?
                } else {
                    vec![[0.65, 0.72, 0.80]; expected]
                };
                let channel_id = rec
                    .get("channel_id")
                    .map(|v| integer(v, "channel_id"))
                    .transpose()?
                    .unwrap_or(0) as u16;
                max_ch = max_ch.max(channel_id);
                parsed.push(DepthNormalRgbView {
                    width,
                    height,
                    origin,
                    right,
                    up,
                    forward,
                    half_extent_x,
                    half_extent_y,
                    depth_m,
                    normals,
                    rgb,
                    channel_id,
                });
            }
            (parsed, max_ch as usize + 1)
        } else if let Some(mesh) = source_mesh.as_ref() {
            synthesize_views_from_mesh(mesh, bmin, bmax, resolution.max(32), voxel_size * 2.5)
        } else {
            return Err("fuse_sparse_colored_tsdf_10d requires 'views' or 'mesh'".into());
        };

        // 1. Sparsely identify active 8^3 bricks whose world voxels overlap valid view surface bands.
        let mut active_keys: BTreeSet<(u16, [i32; 3])> = BTreeSet::new();
        let band_steps = ((tau / voxel_size).ceil() as i32).max(2);
        for view in &views {
            for py in 0..view.height {
                let v_m = (-1.0 + 2.0 * (py as f64 + 0.5) / view.height as f64) * view.half_extent_y;
                for px in 0..view.width {
                    let d = f64::from(view.depth_m[py * view.width + px]);
                    if !d.is_finite() || d <= 0.0 {
                        continue;
                    }
                    let u_m =
                        (-1.0 + 2.0 * (px as f64 + 0.5) / view.width as f64) * view.half_extent_x;
                    for step in -band_steps..=band_steps {
                        let depth_sample = (d + step as f64 * (voxel_size * 0.8)).max(1e-5);
                        let wx = view.origin[0]
                            + u_m * view.right[0]
                            + v_m * view.up[0]
                            + depth_sample * view.forward[0];
                        let wy = view.origin[1]
                            + u_m * view.right[1]
                            + v_m * view.up[1]
                            + depth_sample * view.forward[1];
                        let wz = view.origin[2]
                            + u_m * view.right[2]
                            + v_m * view.up[2]
                            + depth_sample * view.forward[2];
                        let gx = ((wx - bmin[0]) / voxel_size).floor() as i32;
                        let gy = ((wy - bmin[1]) / voxel_size).floor() as i32;
                        let gz = ((wz - bmin[2]) / voxel_size).floor() as i32;
                        if gx < 0
                            || gy < 0
                            || gz < 0
                            || gx >= nx as i32
                            || gy >= ny as i32
                            || gz >= nz as i32
                        {
                            continue;
                        }
                        active_keys.insert((
                            view.channel_id,
                            [
                                gx.div_euclid(BRICK_DIM as i32),
                                gy.div_euclid(BRICK_DIM as i32),
                                gz.div_euclid(BRICK_DIM as i32),
                            ],
                        ));
                    }
                }
            }
        }
        if active_keys.is_empty() {
            return Err("Sparse TSDF views hit zero active 8^3 bricks".into());
        }

        // Allocate sparse bricks and fuse calibrated views (with cross-volume free-space carving).
        let mut bricks: BTreeMap<(u16, [i32; 3]), SparseBrick8> =
            active_keys.into_iter().map(|k| (k, SparseBrick8::default())).collect();
        let depth_jump_thresh = voxel_size * 4.0;

        let view_by_channel: Vec<&DepthNormalRgbView> = views.iter().collect();
        for ((ch, [bx, by, bz]), brick) in bricks.iter_mut() {
            for lz in 0..BRICK_DIM {
                let gz = bz * BRICK_DIM as i32 + lz as i32;
                if gz < 0 || gz >= nz as i32 {
                    continue;
                }
                for ly in 0..BRICK_DIM {
                    let gy = by * BRICK_DIM as i32 + ly as i32;
                    if gy < 0 || gy >= ny as i32 {
                        continue;
                    }
                    for lx in 0..BRICK_DIM {
                        let gx = bx * BRICK_DIM as i32 + lx as i32;
                        if gx < 0 || gx >= nx as i32 {
                            continue;
                        }
                        let idx = lx + BRICK_DIM * (ly + BRICK_DIM * lz);
                        let p = [
                            bmin[0] + gx as f64 * voxel_size,
                            bmin[1] + gy as f64 * voxel_size,
                            bmin[2] + gz as f64 * voxel_size,
                        ];
                        for view in &view_by_channel {
                            let Some((sd, vnrm, vrgb, w)) = view.sample_voxel(p, depth_jump_thresh) else {
                                continue;
                            };
                            if view.channel_id == *ch {
                                if sd < -tau {
                                    continue;
                                }
                                let sdf = sd.clamp(-tau, tau) as f32;
                                let w_old = brick.weight[idx];
                                let w_new = w_old + w;
                                brick.tsdf[idx] = if w_old == 0.0 {
                                    sdf
                                } else {
                                    (brick.tsdf[idx] * w_old + sdf * w) / w_new
                                };
                                brick.weight[idx] = w_new.min(64.0);
                                for a in 0..3 {
                                    brick.normal[idx][a] += vnrm[a] * w;
                                }
                                if sd.abs() <= tau {
                                    let cw_old = brick.color_weight[idx];
                                    let cw_new = cw_old + w;
                                    for a in 0..3 {
                                        brick.rgb[idx][a] = if cw_old == 0.0 {
                                            vrgb[a]
                                        } else {
                                            (brick.rgb[idx][a] * cw_old + vrgb[a] * w) / cw_new
                                        };
                                    }
                                    brick.color_weight[idx] = cw_new.min(64.0);
                                }
                            } else if sd > tau && brick.weight[idx] > 0.0 && brick.tsdf[idx] < 0.0 {
                                // Cross-volume free-space carving outside truncation band.
                                let w_carve = w * 0.5;
                                let w_sum = brick.weight[idx] + w_carve;
                                brick.tsdf[idx] =
                                    (brick.tsdf[idx] * brick.weight[idx] + (tau as f32) * w_carve)
                                        / w_sum;
                                brick.weight[idx] = w_sum.min(64.0);
                            }
                        }
                    }
                }
            }
        }

        // 1-pass opposing-axis 26-neighbor micro-gap closing.
        close_sparse_micro_gaps(&mut bricks, tau as f32);

        let active_brick_count = bricks.len();

        // 2. Compose sparse channels onto dense window for Hermite QEF Dual Contouring & exterior BFS fill.
        let mut grid = vec![tau; voxels_total];
        let mut observed = vec![false; voxels_total];
        let mut field_normals = vec![Point3::new(0.0, 1.0, 0.0); voxels_total];
        let mut field_colors = vec![[0.65f32, 0.72, 0.80]; voxels_total];
        let mut best_abs = vec![f64::INFINITY; voxels_total];

        for ((_, [bx, by, bz]), brick) in &bricks {
            for lz in 0..BRICK_DIM {
                let gz = bz * BRICK_DIM as i32 + lz as i32;
                if gz < 0 || gz >= nz as i32 {
                    continue;
                }
                for ly in 0..BRICK_DIM {
                    let gy = by * BRICK_DIM as i32 + ly as i32;
                    if gy < 0 || gy >= ny as i32 {
                        continue;
                    }
                    for lx in 0..BRICK_DIM {
                        let gx = bx * BRICK_DIM as i32 + lx as i32;
                        if gx < 0 || gx >= nx as i32 {
                            continue;
                        }
                        let bidx = lx + BRICK_DIM * (ly + BRICK_DIM * lz);
                        if brick.weight[bidx] <= 0.0 {
                            continue;
                        }
                        let gidx = gx as usize + nx * (gy as usize + ny * gz as usize);
                        let val = f64::from(brick.tsdf[bidx]);
                        if val.abs() < best_abs[gidx] || (!observed[gidx] && val < 0.0) {
                            best_abs[gidx] = val.abs();
                            grid[gidx] = val;
                            observed[gidx] = true;
                            let n = brick.normal[bidx];
                            let nlen =
                                (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                            field_normals[gidx] = Point3::new(
                                f64::from(n[0] / nlen),
                                f64::from(n[1] / nlen),
                                f64::from(n[2] / nlen),
                            );
                            if brick.color_weight[bidx] > 0.0 {
                                field_colors[gidx] = brick.rgb[bidx];
                            }
                        }
                    }
                }
            }
        }

        // Propagate exterior air via BFS from volume boundary through unobserved / positive air;
        // enclosed unobserved voxels deep inside thick shells become solid (-tau) so no double-wall forms.
        let mut air_reachable = vec![false; voxels_total];
        let mut queue = VecDeque::new();
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    if x == 0 || x + 1 == nx || y == 0 || y + 1 == ny || z == 0 || z + 1 == nz {
                        let gidx = x + nx * (y + ny * z);
                        if !observed[gidx] || grid[gidx] >= 0.0 {
                            air_reachable[gidx] = true;
                            queue.push_back([x, y, z]);
                        }
                    }
                }
            }
        }
        while let Some([x, y, z]) = queue.pop_front() {
            for (dx, dy, dz) in [
                (-1isize, 0, 0),
                (1, 0, 0),
                (0, -1, 0),
                (0, 1, 0),
                (0, 0, -1),
                (0, 0, 1),
            ] {
                let nx_i = x as isize + dx;
                let ny_i = y as isize + dy;
                let nz_i = z as isize + dz;
                if nx_i < 0
                    || ny_i < 0
                    || nz_i < 0
                    || nx_i >= nx as isize
                    || ny_i >= ny as isize
                    || nz_i >= nz as isize
                {
                    continue;
                }
                let nidx = nx_i as usize + nx * (ny_i as usize + ny * nz_i as usize);
                if air_reachable[nidx] {
                    continue;
                }
                if !observed[nidx] || grid[nidx] >= 0.0 {
                    air_reachable[nidx] = true;
                    queue.push_back([nx_i as usize, ny_i as usize, nz_i as usize]);
                }
            }
        }
        for i in 0..voxels_total {
            if !observed[i] {
                grid[i] = if air_reachable[i] { tau } else { -tau };
            }
        }

        // 3. Regularized Hermite QEF Dual Contouring surface extraction.
        let (cell_cap, vert_cap, tri_cap) = required_dual_contour_capacity(nx, ny, nz);
        let mut cell_scratch = vec![0u32; cell_cap];
        let mut raw_verts = vec![Point3::default(); vert_cap];
        let mut raw_tris = vec![[0u32; 3]; tri_cap];
        let qef_cfg = HermiteQefConfig::default();
        let (v_count, t_count) = dual_contour_hermite_3d(
            &grid,
            nx,
            ny,
            nz,
            voxel_size,
            voxel_size,
            voxel_size,
            bmin[0],
            bmin[1],
            bmin[2],
            0.0,
            Some(&field_normals),
            qef_cfg,
            &mut cell_scratch,
            &mut raw_verts,
            &mut raw_tris,
        )
        .map_err(|e| format!("Hermite QEF Dual Contouring failed: {e:?}"))?;

        if v_count < 3 || t_count == 0 {
            return Err("Sparse TSDF produced empty Dual Contouring isosurface".into());
        }
        let mut positions = Vec::with_capacity(v_count);
        let mut vertex_colors = Vec::with_capacity(v_count);
        let mut vertex_normals = Vec::with_capacity(v_count);
        let mut sharp_cells = 0usize;

        for v in &raw_verts[..v_count] {
            let fx = ((v.x - bmin[0]) / voxel_size).clamp(0.0, (nx - 1) as f64);
            let fy = ((v.y - bmin[1]) / voxel_size).clamp(0.0, (ny - 1) as f64);
            let fz = ((v.z - bmin[2]) / voxel_size).clamp(0.0, (nz - 1) as f64);
            let gx = (fx.floor() as usize).min(nx - 1);
            let gy = (fy.floor() as usize).min(ny - 1);
            let gz = (fz.floor() as usize).min(nz - 1);
            let gidx = gx + nx * (gy + ny * gz);
            let col = field_colors[gidx];
            let nrm = field_normals[gidx];
            positions.push([v.x as f32, v.y as f32, v.z as f32]);
            vertex_colors.push([
                col[0].clamp(0.0, 1.0),
                col[1].clamp(0.0, 1.0),
                col[2].clamp(0.0, 1.0),
                1.0,
            ]);
            vertex_normals.push([nrm.x as f32, nrm.y as f32, nrm.z as f32]);
            // Count cells placed noticeably away from cell center (sharp feature placement).
            let cx_off = (fx - (gx as f64 + 0.5)).abs();
            let cy_off = (fy - (gy as f64 + 0.5)).abs();
            let cz_off = (fz - (gz as f64 + 0.5)).abs();
            if cx_off > 0.1 || cy_off > 0.1 || cz_off > 0.1 {
                sharp_cells += 1;
            }
        }
        let triangles: Vec<[u32; 3]> = raw_tris[..t_count]
            .iter()
            .copied()
            .filter(|&[a, b, c]| a != b && b != c && c != a && (a as usize) < v_count && (b as usize) < v_count && (c as usize) < v_count)
            .collect();
        if triangles.is_empty() {
            return Err("Sparse TSDF produced zero valid non-degenerate triangles".into());
        }
        let sharp_feature_preserved = sharp_cells > 0;

        // 4. Build QualiaDB Mesh + SDFB + HOLO (0x0306) sealed `.10d` asset.
        let mut mmin = [f32::INFINITY; 3];
        let mut mmax = [f32::NEG_INFINITY; 3];
        for p in &positions {
            for a in 0..3 {
                mmin[a] = mmin[a].min(p[a]);
                mmax[a] = mmax[a].max(p[a]);
            }
        }
        let qualia_mesh = Mesh {
            positions: positions.clone(),
            triangles: triangles.clone(),
            min: mmin,
            max: mmax,
        };
        let cx = 0.5 * (mmin[0] + mmax[0]);
        let cy = 0.5 * (mmin[1] + mmax[1]);
        let cz = 0.5 * (mmin[2] + mmax[2]);

        let base_bricks = [
            ((nx + BRICK_DIM - 1) / BRICK_DIM).max(1) as u32,
            ((ny + BRICK_DIM - 1) / BRICK_DIM).max(1) as u32,
            ((nz + BRICK_DIM - 1) / BRICK_DIM).max(1) as u32,
        ];
        let meters_per_i16 = ((tau as f32) / 16_384.0).max((voxel_size as f32) / 4096.0);
        let sdfb_grid = SdfBrickGrid {
            origin_m: [bmin[0] as f32, bmin[1] as f32, bmin[2] as f32],
            voxel_spacing_m: [voxel_size as f32; 3],
            base_bricks,
            encoding: SdfSampleEncoding::ScaledI16,
            meters_per_i16,
        };

        let wall_iri = "urn:qualia:tsdf:sparse-wall:v1";
        let lumen_iri = "urn:qualia:tsdf:sparse-lumen:v1";
        let wall_id = q_hash(wall_iri);
        let lumen_id = q_hash(lumen_iri);

        // Emit sorted brick records directly from non-negative-coordinate bricks in [0..base_bricks].
        let mut merged_coords: BTreeSet<[u32; 3]> = BTreeSet::new();
        for (_, [bx, by, bz]) in bricks.keys() {
            if *bx >= 0
                && *by >= 0
                && *bz >= 0
                && (*bx as u32) < base_bricks[0]
                && (*by as u32) < base_bricks[1]
                && (*bz as u32) < base_bricks[2]
            {
                merged_coords.insert([*bx as u32, *by as u32, *bz as u32]);
            }
        }
        let mut sdfb_records = Vec::with_capacity(merged_coords.len());
        for coord in merged_coords {
            let mut samples = [0u16; SDFB_SAMPLES];
            let mut occupancy = [0u8; SDFB_OCCUPANCY_BYTES];
            for lz in 0..BRICK_DIM {
                let gz = coord[2] as usize * BRICK_DIM + lz;
                for ly in 0..BRICK_DIM {
                    let gy = coord[1] as usize * BRICK_DIM + ly;
                    for lx in 0..BRICK_DIM {
                        let gx = coord[0] as usize * BRICK_DIM + lx;
                        let sidx = lx + BRICK_DIM * (ly + BRICK_DIM * lz);
                        let dist = if gx < nx && gy < ny && gz < nz {
                            grid[gx + nx * (gy + ny * gz)] as f32
                        } else {
                            tau as f32
                        };
                        let q = (dist / meters_per_i16)
                            .round()
                            .clamp(i16::MIN as f32, i16::MAX as f32) as i16;
                        samples[sidx] = q as u16;
                        if dist < 0.0 {
                            occupancy[sidx / 8] |= 1 << (sidx % 8);
                        }
                    }
                }
            }
            sdfb_records.push(SdfBrickRecord {
                key: SdfBrickKey {
                    refinement_level: 0,
                    coordinate: coord,
                },
                wall_semantic_id: wall_id,
                lumen_semantic_id: lumen_id,
                samples,
                occupancy,
            });
        }
        if sdfb_records.is_empty() {
            return Err("No valid in-grid SDFB bricks produced".into());
        }

        let sdfb_len = sdfb_encoded_len(sdfb_records.len()).map_err(|e| e.to_string())?;
        let mut sdfb_bytes = vec![0u8; sdfb_len];
        encode_sdfb_into(sdfb_grid, &sdfb_records, &mut sdfb_bytes).map_err(|e| e.to_string())?;

        let compiled = compile_mesh_to_10d_with_extras_and_frames(
            &qualia_mesh,
            &[],
            None,
            Compile10dExtras::default(),
            Some(&vertex_colors),
            Some(&vertex_normals),
            None,
        )
        .map_err(|e| format!("TSDF 10d compile: {e}"))?;
        let holo_base = upgrade_legacy_10d_to_holographic_v2(
            &compiled,
            &entity_iri,
            1,
            [0.0, 3.0, 2.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("TSDF HOLO upgrade: {e:?}"))?;
        let sealed = seal_10d_with_sdfb(&holo_base, &sdfb_bytes, wall_iri, lumen_iri)?;

        let verification = verify_entity_10d(&sealed);
        if !verification.valid || !verification.crc32c_valid {
            return Err(format!(
                "TSDF sealed .10d failed entity verification: {:?}",
                verification.violations
            ));
        }
        let sdfb_check = read_container_sdfb(&sealed)?
            .ok_or("Sealed TSDF .10d missing readable SDFB section")?;
        if sdfb_check.bricks().count() != sdfb_records.len() {
            return Err("Sealed TSDF .10d brick count mismatch".into());
        }

        let tri_len = triangles.len();
        let vert_len = positions.len();
        let mesh_handle = self.store_mesh_artifact(positions, triangles)?;
        let asset_handle = self.encode("10d", sealed)?;

        Ok(Value::Record(Args::from([
            ("asset".into(), asset_handle),
            ("mesh".into(), mesh_handle),
            ("active_brick_count".into(), Value::U64(active_brick_count as u64)),
            ("color_channel_count".into(), Value::U64(color_channel_count as u64)),
            ("triangle_count".into(), Value::U64(tri_len as u64)),
            ("vertex_count".into(), Value::U64(vert_len as u64)),
            ("sharp_feature_preserved".into(), Value::Bool(sharp_feature_preserved)),
        ])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::container_10d::{
        read_container_mesh_frames, TypedFieldRecord, TypedPayloadResolver,
        FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    };
    use std::sync::atomic::AtomicBool;

    fn make_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    #[test]
    fn sparse_colored_tsdf_fuses_dual_protrusions_preserving_sharp_corners_and_10d_sdfb_holo() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // Two adjacent boxes within proximity gap so graph-coloring assigns 2 distinct channels.
        let mut positions = Vec::new();
        let mut triangles = Vec::new();
        for &(ox, oy, oz) in &[(-0.32_f32, 0.0_f32, 0.0_f32), (0.32, 0.0, 0.0)] {
            let base = positions.len() as u32;
            let h = 0.25_f32;
            for &[dx, dy, dz] in &[
                [-h, -h, -h], [h, -h, -h], [h, h, -h], [-h, h, -h],
                [-h, -h,  h], [h, -h,  h], [h, h,  h], [-h, h,  h],
            ] {
                positions.push([ox + dx, oy + dy, oz + dz]);
            }
            for [a, b, c] in [
                [0, 3, 2], [0, 2, 1],
                [4, 5, 6], [4, 6, 7],
                [0, 1, 5], [0, 5, 4],
                [2, 3, 7], [2, 7, 6],
                [0, 4, 7], [0, 7, 3],
                [1, 2, 6], [1, 6, 5],
            ] {
                triangles.push([base + a, base + b, base + c]);
            }
        }
        let mesh_h = host
            .store_mesh_artifact(positions, triangles)
            .expect("insert dual-protrusion box mesh");

        let args = Args::from([
            ("mesh".into(), mesh_h),
            ("resolution".into(), Value::U64(24)),
        ]);
        let res = host
            .fuse_sparse_colored_tsdf_10d(&args)
            .expect("fuse_sparse_colored_tsdf_10d succeeds");
        let rec = record(&res).unwrap();

        let brick_count = integer(required(rec, "active_brick_count").unwrap(), "active_brick_count").unwrap();
        let ch_count = integer(required(rec, "color_channel_count").unwrap(), "color_channel_count").unwrap();
        let tri_count = integer(required(rec, "triangle_count").unwrap(), "triangle_count").unwrap();
        let vert_count = integer(required(rec, "vertex_count").unwrap(), "vertex_count").unwrap();
        assert!(brick_count >= 2, "expected multiple sparse 8^3 bricks, got {brick_count}");
        assert_eq!(ch_count, 2, "adjacent twin boxes must graph-color into 2 channels");
        assert!(tri_count >= 24 && vert_count >= 16);
        assert_eq!(rec.get("sharp_feature_preserved"), Some(&Value::Bool(true)));

        let asset_bytes = &host.workspace.encoded(required(rec, "asset").unwrap()).unwrap().bytes;
        let sdfb = read_container_sdfb(asset_bytes).unwrap().expect("SDFB present");
        assert!(sdfb.bricks().count() >= 2);
        let mut s0 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut s1 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let resolver = TypedPayloadResolver::new(asset_bytes, &[], &mut s0, &mut s1).unwrap();
        assert!(resolver.payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE).next().is_some());
        assert!(read_container_mesh_frames(asset_bytes, vert_count).unwrap().is_some());
    }
}
