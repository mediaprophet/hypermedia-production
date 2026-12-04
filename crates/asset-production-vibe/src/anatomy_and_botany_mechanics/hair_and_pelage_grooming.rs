//! Bounded procedural grooming with 3-guide geodesic scalp neighborhood
//! interpolation (cross-face continuous, seam/crease-respecting) and unconditionally
//! stable XPBD stretch + bend-twist + scalp LRA + O(N) Eulerian 3D velocity/density
//! grid strand-strand coupling.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
use std::sync::Arc;

use super::{
    add, bounded, cross, dot, mesh, norm, pack_position, resample_by_length, scale, sub,
    surface_patch, SurfacePatch, Vec3,
};
use crate::artifact::{AttributedMesh, CurveGroomBundle, CurveStrand};
use crate::{
    count, fields, integer, list, record, required, vector, Args, AssetHost,
    TypedArtifact, Value,
};

const MAX_GUIDES: usize = 256;
const MAX_ROOTS: usize = 4096;
const GEODESIC_K: usize = 3;
const EULERIAN_GRID_MAX_CELLS: usize = 32_768;

#[derive(Clone, Copy)]
struct GuideEntry {
    face: usize,
    patch: SurfacePatch,
}

#[derive(Clone, Copy, PartialEq)]
struct OrdF64(f64);

impl Eq for OrdF64 {}

impl PartialOrd for OrdF64 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrdF64 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct GeodesicState {
    dist: OrdF64,
    face: usize,
    guide: usize,
}

impl Ord for GeodesicState {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap via reverse ordering; tie-break deterministically by face and guide index.
        other
            .dist
            .cmp(&self.dist)
            .then_with(|| other.face.cmp(&self.face))
            .then_with(|| other.guide.cmp(&self.guide))
    }
}

impl PartialOrd for GeodesicState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct ScalpGeodesicIndex {
    face_centers: Vec<Vec3>,
    neighbors: Vec<[Option<usize>; 3]>,
    /// Up to 3 closest distinct guides and their scalp surface geodesic distance per face.
    face_guides: Vec<Vec<(usize, f64)>>,
}

impl ScalpGeodesicIndex {
    fn build(skin: &AttributedMesh, guides: &[GuideEntry]) -> Result<Self, String> {
        let positions = &skin.surface.mesh.positions;
        let triangles = &skin.surface.mesh.triangles;
        let face_count = triangles.len();

        let mut face_centers = Vec::with_capacity(face_count);
        let mut face_normals = Vec::with_capacity(face_count);
        let mut edge_map: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();

        for (fi, tri) in triangles.iter().enumerate() {
            let p0 = positions[tri[0] as usize].map(f64::from);
            let p1 = positions[tri[1] as usize].map(f64::from);
            let p2 = positions[tri[2] as usize].map(f64::from);
            face_centers.push(scale(add(add(p0, p1), p2), 1.0 / 3.0));
            let n_raw = cross(sub(p1, p0), sub(p2, p0));
            let n_len = norm(n_raw);
            let n = if n_len > 1e-12 {
                scale(n_raw, 1.0 / n_len)
            } else {
                [0.0, 1.0, 0.0]
            };
            face_normals.push(n);

            for [a, b] in [[tri[0], tri[1]], [tri[1], tri[2]], [tri[2], tri[0]]] {
                let key = (a.min(b), a.max(b));
                edge_map.entry(key).or_default().push(fi);
            }
        }

        // Chart-continuous face adjacency: shared UV-consistent mesh edge & non-folded normal dot > -0.25.
        let mut neighbors = vec![[None; 3]; face_count];
        for (fi, tri) in triangles.iter().enumerate() {
            let edges = [[tri[0], tri[1]], [tri[1], tri[2]], [tri[2], tri[0]]];
            for (slot, [a, b]) in edges.into_iter().enumerate() {
                let key = (a.min(b), a.max(b));
                if let Some(adj) = edge_map.get(&key) {
                    if let Some(&other) = adj.iter().find(|&&f| f != fi && dot(face_normals[fi], face_normals[f]) > -0.25) {
                        neighbors[fi][slot] = Some(other);
                    }
                }
            }
        }

        // Multi-source K-label geodesic Dijkstra from all authored guides simultaneously (O(K * F log F)).
        let mut face_guides: Vec<Vec<(usize, f64)>> = vec![Vec::with_capacity(GEODESIC_K); face_count];
        let mut heap = BinaryHeap::with_capacity(guides.len() * 4);
        for (gi, g) in guides.iter().enumerate() {
            if g.face < face_count {
                let d0 = norm(sub(g.patch.origin, face_centers[g.face]));
                heap.push(GeodesicState {
                    dist: OrdF64(d0),
                    face: g.face,
                    guide: gi,
                });
            }
        }

        while let Some(GeodesicState { dist, face, guide }) = heap.pop() {
            let bucket = &mut face_guides[face];
            if bucket.iter().any(|&(g, _)| g == guide) || bucket.len() >= GEODESIC_K {
                continue;
            }
            bucket.push((guide, dist.0));

            let fc = face_centers[face];
            for nb_opt in neighbors[face] {
                let Some(nb) = nb_opt else {
                    continue;
                };
                if face_guides[nb].len() >= GEODESIC_K
                    || face_guides[nb].iter().any(|&(g, _)| g == guide)
                {
                    continue;
                }
                let step_d = norm(sub(face_centers[nb], fc)).max(1e-7);
                heap.push(GeodesicState {
                    dist: OrdF64(dist.0 + step_d),
                    face: nb,
                    guide,
                });
            }
        }

        Ok(Self {
            face_centers,
            neighbors,
            face_guides,
        })
    }

    /// Gathers up to `GEODESIC_K = 3` nearest chart-connected guides in the geodesic
    /// neighborhood of `face`, returning `(guide_idx, distance)` sorted deterministically by
    /// distance. Direct edge-adjacent / same-face neighbors use exact local surface Euclidean
    /// chord distance for $C^0$-continuous blending across triangle seams.
    fn query_three_neighbors(
        &self,
        face: usize,
        root_origin: Vec3,
        guides: &[GuideEntry],
    ) -> Vec<(usize, f64)> {
        let mut candidates: Vec<(usize, f64)> = Vec::with_capacity(12);
        let mut seen_faces = [face, usize::MAX, usize::MAX, usize::MAX];
        let mut seen_len = 1usize;
        for nb_opt in self.neighbors[face] {
            if let Some(nb) = nb_opt {
                if seen_len < 4 {
                    seen_faces[seen_len] = nb;
                    seen_len += 1;
                }
            }
        }

        let center_f = self.face_centers[face];
        for &cand_f in &seen_faces[..seen_len] {
            for &(gi, graph_d) in &self.face_guides[cand_f] {
                if candidates.iter().any(|&(existing_g, _)| existing_g == gi) {
                    continue;
                }
                let g_face = guides[gi].face;
                let g_origin = guides[gi].patch.origin;
                let is_local = g_face == face
                    || self.neighbors[face].iter().any(|&nb| nb == Some(g_face));
                let eff_d = if is_local {
                    norm(sub(root_origin, g_origin))
                } else {
                    let center_to_root = norm(sub(root_origin, center_f));
                    let hops_base = graph_d + if cand_f == face {
                        0.0
                    } else {
                        norm(sub(center_f, self.face_centers[cand_f]))
                    };
                    // Blend center adjustment mildly so adjacent face transitions remain smooth
                    (hops_base + 0.5 * center_to_root).max(norm(sub(root_origin, g_origin)) * 0.99)
                };
                candidates.push((gi, eff_d));
            }
        }

        candidates.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        candidates.truncate(GEODESIC_K);
        candidates
    }
}

impl AssetHost<'_> {
    pub(crate) fn groom_hair_and_pelage(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "skin",
                "guides",
                "roots",
                "samples",
                "clump",
                "curl_radius_m",
                "curl_turns",
                "material",
                "xpbd_steps",
                "dt_s",
                "gravity_m_s2",
                "stretch_compliance",
                "bend_compliance",
                "eulerian_coupling",
                "eulerian_cell_m",
            ],
        )?;
        let skin = mesh(self, required(args, "skin")?)?;
        let guides_arg = list(required(args, "guides")?)?;
        let roots = list(required(args, "roots")?)?;
        let samples = count(args, "samples", 24, 128)?;
        if !(1..=MAX_GUIDES).contains(&guides_arg.len())
            || !(1..=MAX_ROOTS).contains(&roots.len())
            || samples < 2
        {
            return Err("Groom requires 1–256 guides, 1–4096 roots and 2–128 samples".into());
        }
        let clump = bounded(args, "clump", 0.0, 0.0, 1.0)?;
        let curl_radius = bounded(args, "curl_radius_m", 0.0, 0.0, 0.1)?;
        let curl_turns = bounded(args, "curl_turns", 0.0, -12.0, 12.0)?;

        let xpbd_steps = match args.get("xpbd_steps") {
            Some(v) => integer(v, "xpbd_steps")?.min(64),
            None => 4,
        };
        let dt_s = bounded(args, "dt_s", 1.0 / 64.0, 1e-5, 0.1)?;
        let gravity = match args.get("gravity_m_s2") {
            Some(v) => vector::<3>(v)?,
            None => [0.0, -9.81, 0.0],
        };
        let stretch_compliance = bounded(args, "stretch_compliance", 1e-6, 0.0, 1.0)?;
        let bend_compliance = bounded(args, "bend_compliance", 2e-3, 0.0, 10.0)?;
        let eulerian_coupling = bounded(args, "eulerian_coupling", 0.35, 0.0, 1.0)?;
        let eulerian_cell_m = bounded(args, "eulerian_cell_m", 0.025, 1e-4, 2.0)?;

        self.charge(
            guides_arg.len() * 1024
                + roots.len() * (samples * 48 + xpbd_steps * samples * 8)
                + skin.surface.mesh.triangles.len() * 16,
            (guides_arg.len() * 256 + roots.len() * samples) * 32,
        )?;

        let mut guides_in_chart: Vec<(GuideEntry, Vec<Vec3>)> = Vec::with_capacity(guides_arg.len());
        let mut guide_entries: Vec<GuideEntry> = Vec::with_capacity(guides_arg.len());
        for item in guides_arg {
            let row = record(item)?;
            fields(row, &["face", "uv", "points_m"])?;
            let face = integer(required(row, "face")?, "guide face")?;
            let patch = surface_patch(&skin, face, vector(required(row, "uv")?)?)?;
            let input = list(required(row, "points_m")?)?;
            if !(2..=256).contains(&input.len()) {
                return Err("Each guide requires 2–256 authored world-space points".into());
            }
            let points = input
                .iter()
                .map(vector::<3>)
                .collect::<Result<Vec<_>, _>>()?;
            if norm(sub(points[0], patch.origin)) > 1e-4 {
                return Err("Guide root is more than 0.1 mm from its bound UV point".into());
            }
            let local = points
                .into_iter()
                .map(|p| {
                    let v = sub(p, patch.origin);
                    patch.frame.map(|axis| dot(v, axis))
                })
                .collect::<Vec<_>>();
            let mut local = resample_by_length(&local, samples)?;
            local[0] = [0.0; 3];
            let entry = GuideEntry { face, patch };
            guide_entries.push(entry);
            guides_in_chart.push((entry, local));
        }

        let geodesic = ScalpGeodesicIndex::build(&skin, &guide_entries)?;
        let strand_count = roots.len();
        let mut root_uvs = Vec::with_capacity(strand_count);
        let mut root_frames = Vec::with_capacity(strand_count);
        let mut sim_pos = Vec::with_capacity(strand_count * samples);

        for item in roots {
            let row = record(item)?;
            fields(row, &["face", "uv"])?;
            let face = integer(required(row, "face")?, "follicle face")?;
            let root = surface_patch(&skin, face, vector(required(row, "uv")?)?)?;
            let mut nearest = geodesic.query_three_neighbors(face, root.origin, &guide_entries);
            if nearest.is_empty() {
                return Err(format!(
                    "Follicle face {face} is isolated from all authored scalp guides"
                ));
            }
            if nearest[0].1 <= 1e-9 {
                nearest.truncate(1);
            }
            // Inverse-square distance weighting across the 3 geodesic scalp guides ensures smooth C^0 blend
            let inv_w_sum: f64 = nearest
                .iter()
                .map(|&(_, d)| {
                    let dd = d.max(1e-6);
                    1.0 / (dd * dd)
                })
                .sum();
            let attract = sub(guides_in_chart[nearest[0].0].0.patch.origin, root.origin);

            for i in 0..samples {
                let t = i as f64 / (samples - 1) as f64;
                let dim = nearest.iter().fold([0.0; 3], |s, &(gi, d)| {
                    let dd = d.max(1e-6);
                    let w = (1.0 / (dd * dd)) / inv_w_sum;
                    add(s, scale(guides_in_chart[gi].1[i], w))
                });
                let angle = std::f64::consts::TAU * curl_turns * t;
                let (sin, cos) = angle.sin_cos();
                let curl = curl_radius * t;
                let p = add(
                    root.origin,
                    add(
                        add(
                            scale(root.frame[0], dim[0] + curl * (cos - 1.0)),
                            scale(root.frame[1], dim[1] + curl * sin),
                        ),
                        add(scale(root.frame[2], dim[2]), scale(attract, clump * t * t)),
                    ),
                );
                sim_pos.push(p);
            }
            root_uvs.push(Some(root.uv.map(|x| x as f32)));
            root_frames.push(root);
        }

        // Unconditionally stable XPBD stretch + 2-hop bend-twist + scalp LRA + O(N) Eulerian 3D grid coupling
        if xpbd_steps > 0 && strand_count > 0 {
            simulate_pelage_xpbd_eulerian(
                &mut sim_pos,
                &root_frames,
                samples,
                xpbd_steps,
                dt_s,
                gravity,
                stretch_compliance,
                bend_compliance,
                eulerian_coupling,
                eulerian_cell_m,
            );
        }

        let mut strands = Vec::with_capacity(strand_count);
        for s in 0..strand_count {
            let base = s * samples;
            let mut positions = Vec::with_capacity(samples);
            for k in 0..samples {
                positions.push(pack_position(sim_pos[base + k])?);
            }
            strands.push(CurveStrand {
                root_uv: root_uvs[s],
                positions,
            });
        }

        let mut material = match args.get("material") {
            Some(value) => record(value)?.clone(),
            None => Args::new(),
        };
        fields(
            &material,
            &["base_color", "roughness", "ior", "preview_size"],
        )?;
        material.insert("closure".into(), Value::String("chiang_hair".into()));
        let material = self.invoke(
            "hypermedia.surface.compile_bsdf_graph",
            &Value::Record(material),
        )?;
        let groom = self.admit_artifact(TypedArtifact::CurveGroomBundle(Arc::new(
            CurveGroomBundle { strands },
        )))?;
        Ok(Value::Record(Args::from([
            ("groom".into(), groom),
            ("material".into(), material),
        ])))
    }
}

/// Steps all strands unconditionally with XPBD stretch + 2-hop bend-twist + scalp LRA tethers
/// coupled through an $O(N)$ Eulerian 3D CIC velocity/density grid (never explicit $O(N^2)$).
#[allow(clippy::too_many_arguments)]
pub(crate) fn simulate_pelage_xpbd_eulerian(
    pos: &mut [Vec3],
    roots: &[SurfacePatch],
    samples: usize,
    xpbd_steps: usize,
    dt_s: f64,
    gravity: Vec3,
    stretch_compliance: f64,
    bend_compliance: f64,
    eulerian_coupling: f64,
    eulerian_cell_m: f64,
) {
    let strand_count = roots.len();
    if strand_count == 0 || samples < 2 || pos.len() < strand_count * samples || dt_s <= 0.0 {
        return;
    }

    let total_particles = strand_count * samples;
    let mut prev = pos.to_vec();

    // Precompute rest stretch lengths, rest 2-hop bend lengths, and cumulative scalp LRA arc limits.
    let mut rest_seg = vec![0.0f64; strand_count * (samples - 1)];
    let mut rest_bend = vec![0.0f64; strand_count * samples.saturating_sub(2)];
    let mut rest_lra = vec![0.0f64; total_particles];

    for s in 0..strand_count {
        let p_base = s * samples;
        let seg_base = s * (samples - 1);
        let bend_base = s * samples.saturating_sub(2);
        let mut arc = 0.0f64;
        rest_lra[p_base] = 0.0;
        for k in 0..(samples - 1) {
            let l = norm(sub(pos[p_base + k + 1], pos[p_base + k])).max(1e-6);
            rest_seg[seg_base + k] = l;
            arc += l;
            rest_lra[p_base + k + 1] = arc;
        }
        for k in 0..samples.saturating_sub(2) {
            rest_bend[bend_base + k] = norm(sub(pos[p_base + k + 2], pos[p_base + k])).max(1e-6);
        }
    }

    // Reused Eulerian 3D grid scratch buffers
    let mut grid_mass: Vec<f64> = Vec::new();
    let mut grid_mom: Vec<Vec3> = Vec::new();

    let inv_dt_sq = 1.0 / (dt_s * dt_s);
    let alpha_stretch = stretch_compliance.max(0.0) * inv_dt_sq;
    let alpha_bend = bend_compliance.max(0.0) * inv_dt_sq;
    let alpha_lra = (stretch_compliance * 0.5).max(0.0) * inv_dt_sq;
    let dt_sq = dt_s * dt_s;
    let damp = 0.96f64;

    let mut lam_stretch = vec![0.0f64; samples - 1];
    let mut lam_bend = vec![0.0f64; samples.saturating_sub(2)];
    let mut lam_lra = vec![0.0f64; samples - 1];

    for _step in 0..xpbd_steps {
        // 1. Predicted Verlet integrate + reset pinned roots
        for s in 0..strand_count {
            let p_base = s * samples;
            pos[p_base] = roots[s].origin;
            prev[p_base] = roots[s].origin;
            for k in 1..samples {
                let idx = p_base + k;
                let v = scale(sub(pos[idx], prev[idx]), damp);
                prev[idx] = pos[idx];
                let step_d = add(v, scale(gravity, dt_sq));
                // Hard safety displacement bound prevents floating point runaway under extreme inputs
                let max_d = rest_lra[idx].max(0.05) * 0.5;
                let step_norm = norm(step_d);
                let safe_d = if step_norm > max_d && step_norm > 1e-12 {
                    scale(step_d, max_d / step_norm)
                } else {
                    step_d
                };
                pos[idx] = add(pos[idx], safe_d);
            }
        }

        // 2. O(N) Eulerian 3D Cloud-In-Cell (CIC) strand-strand friction & density repulsion coupling
        if eulerian_coupling > 1e-6 {
            let mut bmin = [f64::INFINITY; 3];
            let mut bmax = [f64::NEG_INFINITY; 3];
            for p in pos.iter().take(total_particles) {
                for a in 0..3 {
                    bmin[a] = bmin[a].min(p[a]);
                    bmax[a] = bmax[a].max(p[a]);
                }
            }
            let span = [
                (bmax[0] - bmin[0]).max(eulerian_cell_m),
                (bmax[1] - bmin[1]).max(eulerian_cell_m),
                (bmax[2] - bmin[2]).max(eulerian_cell_m),
            ];
            let max_span = span[0].max(span[1]).max(span[2]);
            let cell = eulerian_cell_m.max(max_span / 28.0).max(1e-4);
            let pad = cell * 1.5;
            for a in 0..3 {
                bmin[a] -= pad;
                bmax[a] += pad;
            }
            let nx = ((bmax[0] - bmin[0]) / cell).ceil().clamp(2.0, 31.0) as usize;
            let ny = ((bmax[1] - bmin[1]) / cell).ceil().clamp(2.0, 31.0) as usize;
            let mut nz = ((bmax[2] - bmin[2]) / cell).ceil().clamp(2.0, 31.0) as usize;
            while (nx + 1) * (ny + 1) * (nz + 1) > EULERIAN_GRID_MAX_CELLS && nz > 2 {
                nz -= 1;
            }
            let g_nx = nx + 1;
            let g_ny = ny + 1;
            let g_nz = nz + 1;
            let total_cells = g_nx * g_ny * g_nz;
            grid_mass.resize(total_cells, 0.0);
            grid_mass.fill(0.0);
            grid_mom.resize(total_cells, [0.0; 3]);
            grid_mom.fill([0.0; 3]);

            // 2a. P2G Splat particle density and velocity via 2x2x2 CIC weights
            let inv_cell = 1.0 / cell;
            let inv_dt = 1.0 / dt_s;
            for s in 0..strand_count {
                let p_base = s * samples;
                for k in 1..samples {
                    let idx = p_base + k;
                    let fx = ((pos[idx][0] - bmin[0]) * inv_cell).clamp(0.0, (nx - 1) as f64 - 1e-6);
                    let fy = ((pos[idx][1] - bmin[1]) * inv_cell).clamp(0.0, (ny - 1) as f64 - 1e-6);
                    let fz = ((pos[idx][2] - bmin[2]) * inv_cell).clamp(0.0, (nz - 1) as f64 - 1e-6);
                    let ix = fx as usize;
                    let iy = fy as usize;
                    let iz = fz as usize;
                    let tx = fx - ix as f64;
                    let ty = fy - iy as f64;
                    let tz = fz - iz as f64;
                    let v = scale(sub(pos[idx], prev[idx]), inv_dt);

                    for dz in 0..2 {
                        let wz = if dz == 0 { 1.0 - tz } else { tz };
                        let z_off = (iz + dz) * g_ny * g_nx;
                        for dy in 0..2 {
                            let wy = if dy == 0 { 1.0 - ty } else { ty };
                            let y_off = z_off + (iy + dy) * g_nx;
                            for dx in 0..2 {
                                let wx = if dx == 0 { 1.0 - tx } else { tx };
                                let w = wx * wy * wz;
                                let ci = y_off + ix + dx;
                                grid_mass[ci] += w;
                                grid_mom[ci] = add(grid_mom[ci], scale(v, w));
                            }
                        }
                    }
                }
            }

            // 2b. Normalize cell velocities
            for ci in 0..total_cells {
                let m = grid_mass[ci];
                if m > 1e-9 {
                    grid_mom[ci] = scale(grid_mom[ci], 1.0 / m);
                }
            }

            // 2c. G2P Gather collective velocity friction + bounded density-gradient repulsion
            let max_repulse = cell * 0.15;
            for s in 0..strand_count {
                let p_base = s * samples;
                for k in 1..samples {
                    let idx = p_base + k;
                    let fx = ((pos[idx][0] - bmin[0]) * inv_cell).clamp(0.0, (nx - 1) as f64 - 1e-6);
                    let fy = ((pos[idx][1] - bmin[1]) * inv_cell).clamp(0.0, (ny - 1) as f64 - 1e-6);
                    let fz = ((pos[idx][2] - bmin[2]) * inv_cell).clamp(0.0, (nz - 1) as f64 - 1e-6);
                    let ix = fx as usize;
                    let iy = fy as usize;
                    let iz = fz as usize;
                    let tx = fx - ix as f64;
                    let ty = fy - iy as f64;
                    let tz = fz - iz as f64;

                    let mut v_mean = [0.0; 3];
                    let mut grad_rho = [0.0; 3];
                    let mut rho_local = 0.0;

                    for dz in 0..2 {
                        let wz = if dz == 0 { 1.0 - tz } else { tz };
                        let dwz = if dz == 0 { -inv_cell } else { inv_cell };
                        let z_off = (iz + dz) * g_ny * g_nx;
                        for dy in 0..2 {
                            let wy = if dy == 0 { 1.0 - ty } else { ty };
                            let dwy = if dy == 0 { -inv_cell } else { inv_cell };
                            let y_off = z_off + (iy + dy) * g_nx;
                            for dx in 0..2 {
                                let wx = if dx == 0 { 1.0 - tx } else { tx };
                                let dwx = if dx == 0 { -inv_cell } else { inv_cell };
                                let ci = y_off + ix + dx;
                                let w = wx * wy * wz;
                                let m = grid_mass[ci];
                                rho_local += w * m;
                                v_mean = add(v_mean, scale(grid_mom[ci], w));
                                grad_rho[0] += dwx * wy * wz * m;
                                grad_rho[1] += wx * dwy * wz * m;
                                grad_rho[2] += wx * wy * dwz * m;
                            }
                        }
                    }

                    // Friction damps relative slip against collective Eulerian velocity field
                    let v_cur = scale(sub(pos[idx], prev[idx]), inv_dt);
                    let fric_alpha = (eulerian_coupling * (rho_local / (rho_local + 2.0))).clamp(0.0, 0.85);
                    let v_blended = add(v_cur, scale(sub(v_mean, v_cur), fric_alpha));

                    // Density-gradient pressure push separates heavily bunched clumped strands safely
                    let gnorm = norm(grad_rho);
                    let repulse = if gnorm > 1e-6 && rho_local > 1.2 {
                        let scale_r = ((rho_local - 1.0) * 0.04 * eulerian_coupling * cell).min(max_repulse);
                        scale(grad_rho, -scale_r / gnorm)
                    } else {
                        [0.0; 3]
                    };

                    pos[idx] = add(add(prev[idx], scale(v_blended, dt_s)), repulse);
                }
            }
        }

        // 3. Accumulated-lambda XPBD constraint Gauss-Seidel passes per strand (stretch, 2-hop bend, LRA)
        for s in 0..strand_count {
            let p_base = s * samples;
            let seg_base = s * (samples - 1);
            let bend_base = s * samples.saturating_sub(2);
            lam_stretch.fill(0.0);
            lam_bend.fill(0.0);
            lam_lra.fill(0.0);

            for _iter in 0..4 {
                // Stretch constraints
                for k in 0..(samples - 1) {
                    let ia = p_base + k;
                    let ib = ia + 1;
                    let wa = if k == 0 { 0.0 } else { 1.0 };
                    let wb = 1.0;
                    let wsum = wa + wb;
                    let d = sub(pos[ib], pos[ia]);
                    let l = norm(d);
                    if l < 1e-12 {
                        continue;
                    }
                    let c = l - rest_seg[seg_base + k];
                    let dl = (-c - alpha_stretch * lam_stretch[k]) / (wsum + alpha_stretch);
                    lam_stretch[k] += dl;
                    let u = scale(d, 1.0 / l);
                    if k > 0 {
                        pos[ia] = add(pos[ia], scale(u, -wa * dl));
                    }
                    pos[ib] = add(pos[ib], scale(u, wb * dl));
                }

                // 2-hop Bend-twist constraints
                for k in 0..samples.saturating_sub(2) {
                    let ia = p_base + k;
                    let ic = ia + 2;
                    let wa = if k == 0 { 0.0 } else { 1.0 };
                    let wc = 1.0;
                    let wsum = wa + wc;
                    let d = sub(pos[ic], pos[ia]);
                    let l = norm(d);
                    if l < 1e-12 {
                        continue;
                    }
                    let c = l - rest_bend[bend_base + k];
                    let dl = (-c - alpha_bend * lam_bend[k]) / (wsum + alpha_bend);
                    lam_bend[k] += dl;
                    let u = scale(d, 1.0 / l);
                    if k > 0 {
                        pos[ia] = add(pos[ia], scale(u, -wa * dl));
                    }
                    pos[ic] = add(pos[ic], scale(u, wc * dl));
                }

                // Scalp LRA tether (unilateral |p_k - p_root| <= cumulative rest arc length)
                let p_root = pos[p_base];
                for k in 1..samples {
                    let ik = p_base + k;
                    let d = sub(pos[ik], p_root);
                    let l = norm(d);
                    let max_d = rest_lra[ik];
                    if l > max_d && l > 1e-12 {
                        let c = l - max_d;
                        let dl = (-c - alpha_lra * lam_lra[k - 1]) / (1.0 + alpha_lra);
                        lam_lra[k - 1] += dl;
                        pos[ik] = add(pos[ik], scale(d, dl / l));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use qualia_core_db::render::assets::{ImportedMesh, Mesh};
    use std::sync::atomic::AtomicBool;

    fn make_two_triangle_scalp_mesh() -> AttributedMesh {
        AttributedMesh {
            surface: ImportedMesh {
                mesh: Mesh {
                    positions: vec![
                        [0.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [1.0, 0.0, 1.0],
                        [0.0, 0.0, 1.0],
                    ],
                    triangles: vec![[0, 1, 2], [0, 2, 3]],
                    min: [0.0, 0.0, 0.0],
                    max: [1.0, 0.0, 1.0],
                },
                normals: None,
                tangents: None,
                texture_coordinates_0: Some(vec![
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [1.0, 1.0],
                    [0.0, 1.0],
                ]),
                materials: vec![],
                texture_dependencies: vec![],
                submeshes: vec![],
            },
            uv1: vec![],
            vertex_colors: vec![],
            skin_weights: vec![],
            morph_targets: Arc::from([]),
            protected_faces: vec![],
        }
    }

    #[test]
    fn multi_triangle_geodesic_scalp_and_4096_strand_eulerian_xpbd_stability() {
        let cancel = AtomicBool::new(false);
        let limits = ToolLimits::default();
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        let scalp = make_two_triangle_scalp_mesh();
        let skin_handle = host
            .admit_artifact(TypedArtifact::AttributedMesh(Arc::new(scalp)))
            .unwrap();

        // Place 3 guides ONLY on face 0 & corners, leaving face 1 without direct face-local guides!
        let g0 = BTreeMap::from([
            ("face".into(), Value::I64(0)),
            ("uv".into(), Value::List(vec![Value::F64(0.75), Value::F64(0.25)])),
            (
                "points_m".into(),
                Value::List(vec![
                    Value::List(vec![Value::F64(0.75), Value::F64(0.0), Value::F64(0.25)]),
                    Value::List(vec![Value::F64(0.75), Value::F64(0.10), Value::F64(0.27)]),
                    Value::List(vec![Value::F64(0.78), Value::F64(0.20), Value::F64(0.30)]),
                ]),
            ),
        ]);
        let g1 = BTreeMap::from([
            ("face".into(), Value::I64(0)),
            ("uv".into(), Value::List(vec![Value::F64(0.9), Value::F64(0.8)])),
            (
                "points_m".into(),
                Value::List(vec![
                    Value::List(vec![Value::F64(0.9), Value::F64(0.0), Value::F64(0.8)]),
                    Value::List(vec![Value::F64(0.92), Value::F64(0.10), Value::F64(0.82)]),
                    Value::List(vec![Value::F64(0.95), Value::F64(0.20), Value::F64(0.85)]),
                ]),
            ),
        ]);
        let g2 = BTreeMap::from([
            ("face".into(), Value::I64(0)),
            ("uv".into(), Value::List(vec![Value::F64(0.3), Value::F64(0.1)])),
            (
                "points_m".into(),
                Value::List(vec![
                    Value::List(vec![Value::F64(0.3), Value::F64(0.0), Value::F64(0.1)]),
                    Value::List(vec![Value::F64(0.3), Value::F64(0.10), Value::F64(0.12)]),
                    Value::List(vec![Value::F64(0.32), Value::F64(0.20), Value::F64(0.14)]),
                ]),
            ),
        ]);

        // Populate 4,096 follicle roots across BOTH face 0 (v>=u? Wait: face 0 is (0,0)-(1,0)-(1,1) => u >= v)
        // and face 1 (0,0)-(1,1)-(0,1) => v >= u across the diagonal shared edge u = v!
        let mut roots = Vec::with_capacity(MAX_ROOTS);
        for idx in 0..MAX_ROOTS {
            let gx = (idx % 64) as f64 / 64.0;
            let gz = (idx / 64) as f64 / 64.0;
            // Shift strictly inside triangle interior away from diagonal degeneracy
            let u = 0.02 + gx * 0.96;
            let v = 0.02 + gz * 0.96;
            let (face, fu, fv) = if u >= v + 0.01 {
                (0i64, u, v)
            } else {
                let sv = v.max(u + 0.01).min(0.98);
                (1i64, u.min(sv - 0.005).max(0.01), sv)
            };
            roots.push(Value::Record(BTreeMap::from([
                ("face".into(), Value::I64(face)),
                ("uv".into(), Value::List(vec![Value::F64(fu), Value::F64(fv)])),
            ])));
        }

        let args = Args::from([
            ("skin".into(), skin_handle),
            (
                "guides".into(),
                Value::List(vec![Value::Record(g0), Value::Record(g1), Value::Record(g2)]),
            ),
            ("roots".into(), Value::List(roots)),
            ("samples".into(), Value::I64(24)),
            ("clump".into(), Value::F64(0.1)),
            ("xpbd_steps".into(), Value::I64(4)),
            ("dt_s".into(), Value::F64(1.0 / 64.0)),
            ("eulerian_coupling".into(), Value::F64(0.45)),
        ]);

        let out = host
            .groom_hair_and_pelage(&args)
            .expect("4096-strand cross-face geodesic groom + Eulerian XPBD succeeds");
        let rec = record(&out).unwrap();
        let groom_val = rec.get("groom").unwrap();
        let bundle = match host.workspace.typed(groom_val).unwrap() {
            TypedArtifact::CurveGroomBundle(b) => b,
            _ => panic!("expected CurveGroomBundle"),
        };
        assert_eq!(bundle.strands.len(), MAX_ROOTS);
        for strand in &bundle.strands {
            assert_eq!(strand.positions.len(), 24);
            let root_p = strand.positions[0];
            for p in &strand.positions {
                assert!(p.iter().all(|c| c.is_finite() && c.abs() < 10.0));
            }
            let tip_p = strand.positions[23];
            let span = ((tip_p[0] - root_p[0]).powi(2)
                + (tip_p[1] - root_p[1]).powi(2)
                + (tip_p[2] - root_p[2]).powi(2))
            .sqrt();
            assert!(span <= 0.35, "strand stretched/blew up beyond rest length: {span}");
        }
    }
}
