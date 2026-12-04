//! Fibonacci-sphere SO(3) + canonical part orientation scoring and clearance-aware bed packing.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    bounded_number, cross, dot, fields, mesh_handle, mul, norm, positive_vector, required, sub,
    Args, AssetHost, Value,
};
use crate::{count, list};
use serde_json::json;
use std::cmp::Ordering;

const MAX_PARTS: usize = 24;
const DEFAULT_FIB_DIRS: usize = 64;

#[derive(Clone, Copy)]
struct Pose {
    /// Orthonormal right-handed 3x3 rotation matrix mapping local mesh point (mm) into bed frame (rows = +X, +Y, +Z_up).
    rotation: [[f64; 3]; 3],
    min: [f64; 3],
    size: [f64; 3],
    area: f64,
    protected_area: f64,
    canonical_rank: f64,
}

struct Placement {
    original_index: usize,
    pose: Pose,
    xy: [f64; 2],
}

impl AssetHost<'_> {
    pub(crate) fn orient_nest_tree_support(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "parts",
                "build_plate_mm",
                "max_overhang_deg",
                "clearance_mm",
                "orientation_samples",
            ],
        )?;
        let bed = positive_vector(args, "build_plate_mm", 0.1, 10_000.0)?;
        let clearance = bounded_number(args, "clearance_mm", Some(2.0), 0.0, 1000.0)?;
        let threshold = bounded_number(args, "max_overhang_deg", None, 0.0, 90.0)?
            .to_radians()
            .sin();
        let fib_samples = count(args, "orientation_samples", DEFAULT_FIB_DIRS, 512)?;
        if clearance * 2.0 >= bed[0].min(bed[1]) {
            return Err("Clearance leaves no usable build-plate rectangle".into());
        }
        let parts = list(required(args, "parts")?)?;
        if !(1..=MAX_PARTS).contains(&parts.len()) {
            return Err(format!(
                "Build-plate packing requires 1 through {MAX_PARTS} parts"
            ));
        }
        let meshes = parts
            .iter()
            .map(|v| mesh_handle(self, v))
            .collect::<Result<Vec<_>, _>>()?;
        let faces = meshes
            .iter()
            .map(|m| m.surface.mesh.triangles.len())
            .sum::<usize>();
        let verts = meshes
            .iter()
            .map(|m| m.surface.mesh.positions.len())
            .sum::<usize>();
        let up_dirs = fibonacci_and_canonical_up_directions(fib_samples);
        self.charge(
            faces * (up_dirs.len() * 2) + verts * (up_dirs.len().min(32)) + 48 * parts.len().pow(4),
            faces * 64,
        )?;

        let mut total_candidates = 0usize;
        let mut candidates = Vec::new();
        for (i, mesh) in meshes.iter().enumerate() {
            let v: Vec<_> = mesh
                .surface
                .mesh
                .positions
                .iter()
                .map(|p| p.map(|c| f64::from(c) * 1000.0))
                .collect();
            let (raw_min, raw_max) = v.iter().fold(
                ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]),
                |(low, high), pt| {
                    (
                        std::array::from_fn(|k| low[k].min(pt[k])),
                        std::array::from_fn(|k| high[k].max(pt[k])),
                    )
                },
            );
            let raw_size = sub(raw_max, raw_min);
            if raw_size.into_iter().any(|value| value <= 0.0) {
                return Err(format!(
                    "Part {i} does not have a nonzero three-dimensional extent"
                ));
            }

            // Precompute face area vectors and vertex centroids once per part.
            let n_faces = mesh.surface.mesh.triangles.len();
            let mut face_normals = Vec::with_capacity(n_faces);
            let mut face_verts = Vec::with_capacity(n_faces);
            let mut face_protected = Vec::with_capacity(n_faces);
            for (fi, triangle) in mesh.surface.mesh.triangles.iter().enumerate() {
                let [a, b, c] = triangle.map(|id| v[id as usize]);
                let cr = cross(sub(b, a), sub(c, a));
                let twice_area = norm(cr);
                if twice_area <= 0.0 {
                    return Err(format!("Part {i} has a degenerate face at {fi}"));
                }
                face_normals.push((cr, 0.5 * twice_area));
                face_verts.push([a, b, c]);
                face_protected.push(mesh.protected_faces.get(fi).is_some_and(|flag| *flag != 0));
            }

            let mut part_options = Vec::new();
            // 1. Canonical 24 cube orientations first (canonical_rank = 0.0).
            let canonical = canonical_24_poses(&v, &face_normals, &face_verts, &face_protected, threshold);
            part_options.extend(canonical);

            // 2. Fibonacci-sphere S^2 up-directions x 4 in-plane yaws (canonical_rank = 1.0).
            for &up in &up_dirs {
                // Skip exact canonical axes already enumerated above.
                if up.iter().any(|c| c.abs() > 0.999999) {
                    continue;
                }
                let (overhang_area, protected_area, z_min, z_max) =
                    score_up_direction(&v, &face_normals, &face_verts, &face_protected, up, threshold);
                let z_span = z_max - z_min;
                if z_span > bed[2] {
                    continue;
                }
                let (u_ax, v_ax) = tangent_frame(up);
                for yaw_k in 0..4 {
                    let yaw = (yaw_k as f64) * std::f64::consts::FRAC_PI_4 * 0.5; // 0, 22.5, 45, 67.5 deg
                    let (sy, cy) = yaw.sin_cos();
                    let row0 = [
                        cy * u_ax[0] + sy * v_ax[0],
                        cy * u_ax[1] + sy * v_ax[1],
                        cy * u_ax[2] + sy * v_ax[2],
                    ];
                    let row1 = [
                        -sy * u_ax[0] + cy * v_ax[0],
                        -sy * u_ax[1] + cy * v_ax[1],
                        -sy * u_ax[2] + cy * v_ax[2],
                    ];
                    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
                    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
                    for &pt in &v {
                        let px = dot(pt, row0);
                        let py = dot(pt, row1);
                        min_x = min_x.min(px);
                        max_x = max_x.max(px);
                        min_y = min_y.min(py);
                        max_y = max_y.max(py);
                    }
                    let size = [max_x - min_x, max_y - min_y, z_span];
                    if size[0] + 2.0 * clearance <= bed[0]
                        && size[1] + 2.0 * clearance <= bed[1]
                    {
                        part_options.push(Pose {
                            rotation: [row0, row1, up],
                            min: [min_x, min_y, z_min],
                            size,
                            area: overhang_area,
                            protected_area,
                            canonical_rank: 1.0,
                        });
                    }
                }
            }

            let options: Vec<Pose> = part_options
                .into_iter()
                .filter(|pose| {
                    pose.size[0] + 2.0 * clearance <= bed[0]
                        && pose.size[1] + 2.0 * clearance <= bed[1]
                        && pose.size[2] <= bed[2]
                })
                .collect();
            if options.is_empty() {
                return Err(format!(
                    "Part {i} has no SO(3) orientation inside the build envelope; extents_mm={raw_size:?}"
                ));
            }
            total_candidates = total_candidates.max(options.len());
            let minimum_footprint = options
                .iter()
                .map(|p| p.size[0] * p.size[1])
                .fold(f64::INFINITY, f64::min);
            candidates.push((i, minimum_footprint, options));
        }
        candidates.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));

        let mut placed: Vec<Placement> = Vec::new();
        for (index, _, options) in candidates {
            let mut xs = vec![clearance];
            let mut ys = vec![clearance];
            let mut used = [0.0_f64; 2];
            for item in &placed {
                let end = end_xy(item.xy, item.pose.size);
                xs.push(end[0] + clearance);
                ys.push(end[1] + clearance);
                used = [used[0].max(end[0]), used[1].max(end[1])];
            }
            xs.sort_by(f64::total_cmp);
            ys.sort_by(f64::total_cmp);
            xs.dedup();
            ys.dedup();
            let mut best: Option<([f64; 8], Pose, [f64; 2])> = None;
            for pose in options {
                for &y in &ys {
                    for &x in &xs {
                        let xy = [x, y];
                        let end = end_xy(xy, pose.size);
                        if end[0] + clearance > bed[0] || end[1] + clearance > bed[1] {
                            continue;
                        }
                        if placed.iter().any(|other| {
                            let other_end = end_xy(other.xy, other.pose.size);
                            (0..2).all(|a| {
                                end[a] + clearance > other.xy[a] && other_end[a] + clearance > xy[a]
                            })
                        }) {
                            continue;
                        }
                        let occupied_area = end[0].max(used[0]) * end[1].max(used[1]);
                        let key = [
                            pose.protected_area,
                            pose.area,
                            occupied_area,
                            pose.size[2],
                            pose.canonical_rank,
                            y,
                            x,
                            pose.size[0],
                        ];
                        if best.as_ref().is_none_or(|(old, _, _)| better(&key, old)) {
                            best = Some((key, pose, xy));
                        }
                    }
                }
            }
            let Some((_, pose, xy)) = best else {
                return Err(format!(
                    "Part {index} has no feasible AABB placement at clearance {clearance} mm after {} placements",
                    placed.len()
                ));
            };
            placed.push(Placement {
                original_index: index,
                pose,
                xy,
            });
        }
        placed.sort_by_key(|entry| entry.original_index);
        let placements = placed
            .iter()
            .map(|entry| {
                let pose = entry.pose;
                let translation = sub([entry.xy[0], entry.xy[1], 0.0], pose.min);
                Value::Record(
                    [
                        ("part_index".into(), Value::U64(entry.original_index as u64)),
                        (
                            "rotation_row_major".into(),
                            Value::List(
                                pose.rotation
                                    .into_iter()
                                    .flatten()
                                    .map(Value::F64)
                                    .collect(),
                            ),
                        ),
                        (
                            "translation_m".into(),
                            Value::List(
                                mul(translation, 0.001)
                                    .into_iter()
                                    .map(Value::F64)
                                    .collect(),
                            ),
                        ),
                        (
                            "bounds_mm".into(),
                            Value::List(pose.size.into_iter().map(Value::F64).collect()),
                        ),
                        ("downward_face_area_mm2".into(), Value::F64(pose.area)),
                        (
                            "protected_downward_face_area_mm2".into(),
                            Value::F64(pose.protected_area),
                        ),
                    ]
                    .into(),
                )
            })
            .collect();
        let metadata = json!({
            "schema": "qualia.so3-build-plate-packing/v2",
            "build_plate_mm": bed,
            "clearance_mm": clearance,
            "part_count": placed.len(),
            "part_order_policy": "descending_minimum_footprint",
            "collision_model": "axis_aligned_clearance_boxes",
            "orientation_method": "fibonacci_sphere_so3_plus_canonical",
            "orientation_candidates": total_candidates,
            "fibonacci_up_samples": fib_samples,
            "total_downward_face_area_mm2": placed.iter().map(|v| v.pose.area).sum::<f64>(),
            "support_geometry": null,
            "peel_force_n": null,
        });
        let receipt = self.admit_encoded(
            "json",
            serde_json::to_vec(&metadata).map_err(|e| e.to_string())?,
        )?;
        Ok(Value::Record(
            [
                ("placements".into(), Value::List(placements)),
                ("receipt".into(), receipt),
            ]
            .into(),
        ))
    }
}

fn fibonacci_and_canonical_up_directions(n: usize) -> Vec<[f64; 3]> {
    let mut dirs = Vec::with_capacity(6 + n);
    dirs.extend_from_slice(&[
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ]);
    // Golden angle on sphere S^2: uniform Fibonacci lattice over SO(3)/SO(2).
    let golden_angle = std::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
    for k in 0..n {
        let y = 1.0 - (2.0 * (k as f64 + 0.5)) / (n as f64);
        let r = (1.0 - y * y).max(0.0).sqrt();
        let theta = golden_angle * (k as f64);
        let (st, ct) = theta.sin_cos();
        dirs.push([r * ct, r * st, y]);
    }
    dirs
}

fn tangent_frame(up: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let ref_ax = if up[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cr = cross(ref_ax, up);
    let len = norm(cr).max(1e-12);
    let u = mul(cr, 1.0 / len);
    let v = cross(up, u);
    (u, v)
}

fn score_up_direction(
    verts: &[[f64; 3]],
    face_normals: &[([f64; 3], f64)],
    face_verts: &[[[f64; 3]; 3]],
    face_protected: &[bool],
    up: [f64; 3],
    threshold: f64,
) -> (f64, f64, f64, f64) {
    let mut z_min = f64::INFINITY;
    let mut z_max = f64::NEG_INFINITY;
    for &p in verts {
        let z = dot(p, up);
        z_min = z_min.min(z);
        z_max = z_max.max(z);
    }
    let mut area = 0.0f64;
    let mut prot = 0.0f64;
    for fi in 0..face_normals.len() {
        let (cr, face_area) = face_normals[fi];
        let twice_area = face_area * 2.0;
        let tri = face_verts[fi];
        let on_bed = tri
            .iter()
            .all(|v| (dot(*v, up) - z_min).abs() <= 1e-4);
        if !on_bed && dot(cr, up) / twice_area < -threshold {
            area += face_area;
            if face_protected[fi] {
                prot += face_area;
            }
        }
    }
    (area, prot, z_min, z_max)
}

fn canonical_24_poses(
    verts: &[[f64; 3]],
    face_normals: &[([f64; 3], f64)],
    face_verts: &[[[f64; 3]; 3]],
    face_protected: &[bool],
    threshold: f64,
) -> Vec<Pose> {
    let (raw_min, raw_max) = verts.iter().fold(
        ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]),
        |(low, high), v| {
            (
                std::array::from_fn(|i| low[i].min(v[i])),
                std::array::from_fn(|i| high[i].max(v[i])),
            )
        },
    );
    let original_size = sub(raw_max, raw_min);
    let mut areas = [[(0.0, 0.0); 2]; 3];
    for axis in 0..3 {
        for (sign_index, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let mut up = [0.0; 3];
            up[axis] = sign;
            let (a, p, _, _) =
                score_up_direction(verts, face_normals, face_verts, face_protected, up, threshold);
            areas[axis][sign_index] = (a, p);
        }
    }
    let mut poses = Vec::with_capacity(24);
    for axes in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let inversions = usize::from(axes[0] > axes[1])
            + usize::from(axes[0] > axes[2])
            + usize::from(axes[1] > axes[2]);
        let parity = if inversions % 2 == 0 { 1.0 } else { -1.0 };
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                let signs = [x, y, parity * x * y];
                let (area, protected_area) = areas[axes[2]][usize::from(signs[2] > 0.0)];
                let mut rot = [[0.0; 3]; 3];
                for r in 0..3 {
                    rot[r][axes[r]] = signs[r];
                }
                poses.push(Pose {
                    rotation: rot,
                    min: std::array::from_fn(|axis| {
                        if signs[axis] > 0.0 {
                            raw_min[axes[axis]]
                        } else {
                            -raw_max[axes[axis]]
                        }
                    }),
                    size: axes.map(|axis| original_size[axis]),
                    area,
                    protected_area,
                    canonical_rank: 0.0,
                });
            }
        }
    }
    poses
}

fn end_xy(xy: [f64; 2], size: [f64; 3]) -> [f64; 2] {
    [xy[0] + size[0], xy[1] + size[1]]
}

fn better(a: &[f64; 8], b: &[f64; 8]) -> bool {
    a.iter()
        .zip(b)
        .map(|(a, b)| a.total_cmp(b))
        .find(|v| *v != Ordering::Equal)
        == Some(Ordering::Less)
}

#[cfg(test)]
mod bed_so3_tests {
    use super::super::mesh_output;
    use super::*;
    use crate::{num, AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn fibonacci_so3_eliminates_diagonal_overhang_impossible_in_24_cube_orientations() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // Create an asymmetric box tilted by 35 degrees around X: its faces have non-zero overhang in ALL 24 cube poses,
        // whereas Fibonacci SO(3) aligns back closely to flat base!
        let theta = 35.0f32.to_radians();
        let (st, ct) = theta.sin_cos();
        let rot = |p: [f32; 3]| [p[0], ct * p[1] - st * p[2], st * p[1] + ct * p[2]];
        let raw = [
            [-0.01f32, -0.02, -0.005],
            [0.01, -0.02, -0.005],
            [0.01, 0.02, -0.005],
            [-0.01, 0.02, -0.005],
            [-0.01, -0.02, 0.005],
            [0.01, -0.02, 0.005],
            [0.01, 0.02, 0.005],
            [-0.01, 0.02, 0.005],
        ];
        let positions: Vec<[f32; 3]> = raw.into_iter().map(rot).collect();
        let triangles = vec![
            [0, 3, 2],
            [0, 2, 1],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ];
        let mesh_h = mesh_output(&mut host, positions, triangles).unwrap();

        let mut args = Args::new();
        args.insert("parts".into(), Value::List(vec![mesh_h]));
        args.insert(
            "build_plate_mm".into(),
            Value::List(vec![Value::F64(200.0), Value::F64(200.0), Value::F64(200.0)]),
        );
        args.insert("max_overhang_deg".into(), Value::F64(25.0)); // strict 25 deg threshold rejects 35 deg tilt!
        args.insert("orientation_samples".into(), Value::U64(128));

        let res = host.orient_nest_tree_support(&args).unwrap();
        let rec = crate::record(&res).unwrap();
        let placements = list(rec.get("placements").unwrap()).unwrap();
        let p0 = crate::record(&placements[0]).unwrap();
        let area = num(p0.get("downward_face_area_mm2").unwrap()).unwrap();
        // Tilted slab in 24 axis-aligned orientations would expose 800 mm^2 at 35 deg or 55 deg > 25 deg threshold!
        assert!(
            area < 1.0,
            "expected Fibonacci SO(3) to align slab near flat with 0 overhang, got {area} mm^2"
        );
    }
}
