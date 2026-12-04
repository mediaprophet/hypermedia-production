//! PGA MotorFTI ScLERP interpolation, 6-DOF Island-Parallel XPBD rigid-body solver
//! (`WorldMotor64`, `TriangleBlockSoA4` active-edge meshes, Union-Find islands & coloring),
//! and `QuadBvh64`-accelerated DirectSpaceState ray / swept-capsule / swept-sphere queries.

use super::{len, normalize_quat, optional_point3, optional_quat4, point3, string, Dsu};
use crate::*;
use qualia_core_db::etalon_render::skeletal::Motor as PgaMotor;
use qualia_core_db::etalon_render::spatial_math::pga::Motor as MotorF32;
use qualia_core_db::simulation::physics3d::{
    cast_capsule, cast_capsule_triangle_blocks, cast_sphere,
    collide_capsule_triangle_block, collide_sphere_triangle_block,
    raycast_collider, raycast_triangle_block_soa4,
    step_xpbd_world64, Aabb3D, BroadphaseBvh, ColliderShape3D, ContactManifold3D, QuadBvh64,
    RigidBody3D, RigidBodyType3D, TriangleBlockSoA4, WorldMotor64, XpbdSolverConfig,
    cook_triangle_blocks_soa4_into, MAX_CONVEX_HULL_POINTS,
};
use std::collections::BTreeMap;
use vibe::Value;

const DIRECT_SPACE_BVH_CAP: usize = 256;

impl AssetHost<'_> {
    /// PGA MotorFTI Screw-Linear Interpolation (ScLERP) between physics ticks and render frames.
    pub(super) fn interpolate_motor_fti(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &["prev_position", "prev_rotation", "curr_position", "curr_rotation", "alpha", "teleport"],
        )?;

        let prev_pos = optional_point3(a, "prev_position", [0.0, 0.0, 0.0])?;
        let prev_rot = optional_quat4(a, "prev_rotation", [0.0, 0.0, 0.0, 1.0])?;
        let curr_pos = point3(a, "curr_position")?;
        let curr_rot = optional_quat4(a, "curr_rotation", [0.0, 0.0, 0.0, 1.0])?;

        let alpha = number(a, "alpha", 0.5)?;
        if !(0.0..=1.0).contains(&alpha) {
            return Err("alpha outside 0.0..=1.0".into());
        }

        let teleport = boolean(a, "teleport", false)?;
        self.charge(64, 128)?;

        let norm_prev_rot = normalize_quat(prev_rot);
        let norm_curr_rot = normalize_quat(curr_rot);

        let rot_prev_wxyz = [norm_prev_rot[3], norm_prev_rot[0], norm_prev_rot[1], norm_prev_rot[2]];
        let rot_curr_wxyz = [norm_curr_rot[3], norm_curr_rot[0], norm_curr_rot[1], norm_curr_rot[2]];

        let m_prev = PgaMotor::from_rotation_translation(rot_prev_wxyz, prev_pos);
        let m_curr = PgaMotor::from_rotation_translation(rot_curr_wxyz, curr_pos);

        let (res_motor, res_pos, res_rot) = if teleport {
            let m_snap = m_curr.normalize();
            let (rot_wxyz, trans) = m_snap.to_rotation_translation();
            let rot_xyzw = [rot_wxyz[1], rot_wxyz[2], rot_wxyz[3], rot_wxyz[0]];
            (m_snap, trans, rot_xyzw)
        } else {
            let m_interp = PgaMotor::sclerp(&m_prev, &m_curr, alpha).normalize();
            let (rot_wxyz, trans) = m_interp.to_rotation_translation();
            let rot_xyzw = [rot_wxyz[1], rot_wxyz[2], rot_wxyz[3], rot_wxyz[0]];
            (m_interp, trans, rot_xyzw)
        };

        let mut out = BTreeMap::new();
        out.insert(
            "position".into(),
            Value::List(vec![Value::F64(res_pos[0]), Value::F64(res_pos[1]), Value::F64(res_pos[2])]),
        );
        out.insert(
            "rotation".into(),
            Value::List(vec![
                Value::F64(res_rot[0]),
                Value::F64(res_rot[1]),
                Value::F64(res_rot[2]),
                Value::F64(res_rot[3]),
            ]),
        );
        out.insert("motor_8f".into(), encode_motor_8f(&res_motor));
        out.insert("alpha".into(), Value::F64(alpha));
        out.insert("teleported".into(), Value::Bool(teleport));

        Ok(Value::Record(out))
    }

    /// ID-sorted deterministic Island-Parallel XPBD rigid-body simulation.
    ///
    /// Preserves the legacy particle-sphere path when called without 6-DOF parameters, and
    /// switches automatically (or via `solver: "etalon_6dof"`) to the full 6-DOF `etalon-sim`
    /// solver with [`WorldMotor64`] geodetic rebasing, `TriangleBlockSoA4` active-edge meshes,
    /// Union-Find islands, conflict-free graph coloring, and `INST`-ready PGA `Motor` trajectories.
    pub(super) fn step_island_xpbd(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "bodies",
                "area_override",
                "dt",
                "steps",
                "substeps",
                "ground_y",
                "solver",
                "world_origin_f64",
                "static_meshes",
            ],
        )?;

        let raw_bodies = list(required(a, "bodies")?)?;
        if raw_bodies.is_empty() || raw_bodies.len() > 128 {
            return Err("bodies count outside 1..128".into());
        }

        let dt = number(a, "dt", 0.015625)?;
        if !(1e-4..=0.25).contains(&dt) {
            return Err("dt outside 1e-4..=0.25".into());
        }

        let steps = count(a, "steps", 4, 120)?;
        let substeps = count(a, "substeps", 4, 16)?;
        let ground_y = number(a, "ground_y", 0.0)?;
        let solver_mode = string(a, "solver", "auto")?;
        if !matches!(solver_mode, "auto" | "legacy" | "etalon_6dof") {
            return Err(format!("Unknown XPBD solver mode: {solver_mode}"));
        }

        let has_world_origin = a.contains_key("world_origin_f64");
        let world_origin = optional_point3(a, "world_origin_f64", [0.0, 0.0, 0.0])?;
        let has_static_meshes = a.contains_key("static_meshes");

        let area_override = if let Some(area_val) = a.get("area_override") {
            let area_rec = record(area_val)?;
            fields(
                area_rec,
                &["bounds_min", "bounds_max", "gravity", "linear_damping", "wind"],
            )?;
            let bounds_min = point3(area_rec, "bounds_min")?;
            let bounds_max = point3(area_rec, "bounds_max")?;
            let gravity = optional_point3(area_rec, "gravity", [0.0, -9.81, 0.0])?;
            let linear_damping = number(area_rec, "linear_damping", 0.01)?.clamp(0.0, 1.0);
            let wind = optional_point3(area_rec, "wind", [0.0, 0.0, 0.0])?;
            Some(AreaOverride {
                bounds_min,
                bounds_max,
                gravity,
                linear_damping,
                wind,
            })
        } else {
            None
        };

        let mut any_6dof_body_key = false;
        for b_val in raw_bodies {
            let b_rec = record(b_val)?;
            if b_rec.contains_key("shape")
                || b_rec.contains_key("orientation")
                || b_rec.contains_key("angular_velocity")
                || b_rec.contains_key("world_position_f64")
                || b_rec.contains_key("half_extents")
                || b_rec.contains_key("half_height")
                || b_rec.contains_key("points")
                || b_rec.contains_key("restitution")
                || b_rec.contains_key("friction")
                || b_rec.contains_key("body_type")
            {
                any_6dof_body_key = true;
                break;
            }
        }

        let use_6dof = match solver_mode {
            "etalon_6dof" => true,
            "legacy" => false,
            _ => has_world_origin || has_static_meshes || any_6dof_body_key,
        };

        if use_6dof {
            return self.step_island_xpbd_6dof(
                raw_bodies,
                area_override.as_ref(),
                dt,
                steps,
                substeps,
                ground_y,
                world_origin,
                a.get("static_meshes"),
            );
        }

        self.charge(128 * steps * substeps, 2048)?;

        let mut bodies = Vec::with_capacity(raw_bodies.len());
        for b_val in raw_bodies {
            let b_rec = record(b_val)?;
            fields(b_rec, &["id", "position", "velocity", "radius", "inv_mass"])?;
            let id = text(required(b_rec, "id")?)?.to_string();
            let position = point3(b_rec, "position")?;
            let velocity = optional_point3(b_rec, "velocity", [0.0, 0.0, 0.0])?;
            let radius = number(b_rec, "radius", 0.5)?;
            if radius <= 0.0 {
                return Err("radius must be positive".into());
            }
            let inv_mass = number(b_rec, "inv_mass", 1.0)?;
            if inv_mass < 0.0 {
                return Err("inv_mass must be non-negative".into());
            }
            bodies.push(XpbdBody {
                id,
                position,
                velocity,
                radius,
                inv_mass,
            });
        }

        bodies.sort_by(|lhs, rhs| lhs.id.cmp(&rhs.id));

        let n = bodies.len();
        let mut dsu = Dsu::new(n);
        let mut contact_count: usize = 0;
        let mut prev_positions = vec![[0.0, 0.0, 0.0]; n];
        let h = dt / substeps as f64;

        for _step in 0..steps {
            for _sub in 0..substeps {
                for (i, b) in bodies.iter_mut().enumerate() {
                    if b.inv_mass > 0.0 {
                        let in_area = if let Some(area) = &area_override {
                            b.position[0] >= area.bounds_min[0]
                                && b.position[0] <= area.bounds_max[0]
                                && b.position[1] >= area.bounds_min[1]
                                && b.position[1] <= area.bounds_max[1]
                                && b.position[2] >= area.bounds_min[2]
                                && b.position[2] <= area.bounds_max[2]
                        } else {
                            false
                        };

                        let (grav, damp, wind) = if in_area {
                            let area = area_override.as_ref().unwrap();
                            (area.gravity, area.linear_damping, area.wind)
                        } else {
                            ([0.0, -9.81, 0.0], 0.01, [0.0, 0.0, 0.0])
                        };

                        b.velocity[0] += grav[0] * h;
                        b.velocity[1] += grav[1] * h;
                        b.velocity[2] += grav[2] * h;

                        let drag = (damp * h).clamp(0.0, 1.0);
                        b.velocity[0] += (wind[0] - b.velocity[0]) * drag;
                        b.velocity[1] += (wind[1] - b.velocity[1]) * drag;
                        b.velocity[2] += (wind[2] - b.velocity[2]) * drag;

                        prev_positions[i] = b.position;
                        b.position[0] += b.velocity[0] * h;
                        b.position[1] += b.velocity[1] * h;
                        b.position[2] += b.velocity[2] * h;
                    } else {
                        prev_positions[i] = b.position;
                    }
                }

                for b in bodies.iter_mut() {
                    if b.inv_mass > 0.0 {
                        let min_y = ground_y + b.radius;
                        if b.position[1] < min_y {
                            b.position[1] = min_y;
                            contact_count += 1;
                        }
                    }
                }

                for i in 0..n {
                    for j in (i + 1)..n {
                        let dx = bodies[j].position[0] - bodies[i].position[0];
                        let dy = bodies[j].position[1] - bodies[i].position[1];
                        let dz = bodies[j].position[2] - bodies[i].position[2];
                        let dist_sq = dx * dx + dy * dy + dz * dz;
                        let r_sum = bodies[i].radius + bodies[j].radius;

                        if dist_sq <= (r_sum + 0.05) * (r_sum + 0.05) {
                            dsu.union(i, j);
                        }

                        if dist_sq < r_sum * r_sum {
                            contact_count += 1;
                            let dist = dist_sq.sqrt();
                            let (nx, ny, nz) = if dist > 1e-9 {
                                (dx / dist, dy / dist, dz / dist)
                            } else {
                                (0.0, 1.0, 0.0)
                            };

                            let penetration = r_sum - dist;
                            let w = bodies[i].inv_mass + bodies[j].inv_mass;
                            if w > 0.0 {
                                let delta_lambda = penetration / w;
                                if bodies[i].inv_mass > 0.0 {
                                    let factor = delta_lambda * bodies[i].inv_mass;
                                    bodies[i].position[0] -= nx * factor;
                                    bodies[i].position[1] -= ny * factor;
                                    bodies[i].position[2] -= nz * factor;
                                }
                                if bodies[j].inv_mass > 0.0 {
                                    let factor = delta_lambda * bodies[j].inv_mass;
                                    bodies[j].position[0] += nx * factor;
                                    bodies[j].position[1] += ny * factor;
                                    bodies[j].position[2] += nz * factor;
                                }
                            }
                        }
                    }
                }

                for (i, b) in bodies.iter_mut().enumerate() {
                    if b.inv_mass > 0.0 {
                        b.velocity[0] = (b.position[0] - prev_positions[i][0]) / h;
                        b.velocity[1] = (b.position[1] - prev_positions[i][1]) / h;
                        b.velocity[2] = (b.position[2] - prev_positions[i][2]) / h;

                        if (b.position[1] - (ground_y + b.radius)).abs() < 1e-4 && b.velocity[1] < 0.0 {
                            b.velocity[1] = 0.0;
                            b.velocity[0] *= 0.95;
                            b.velocity[2] *= 0.95;
                        }
                    }
                }
            }
        }

        let mut sleeping_count: usize = 0;
        for b in &bodies {
            if b.inv_mass > 0.0 {
                let speed_sq =
                    b.velocity[0] * b.velocity[0] + b.velocity[1] * b.velocity[1] + b.velocity[2] * b.velocity[2];
                if speed_sq < 0.04 && (b.position[1] - (ground_y + b.radius)).abs() < 0.05 {
                    sleeping_count += 1;
                }
            }
        }

        let body_values: Vec<Value> = bodies
            .iter()
            .map(|b| {
                let mut rec = BTreeMap::new();
                rec.insert("id".into(), Value::String(b.id.clone()));
                rec.insert(
                    "position".into(),
                    Value::List(vec![
                        Value::F64(b.position[0]),
                        Value::F64(b.position[1]),
                        Value::F64(b.position[2]),
                    ]),
                );
                rec.insert(
                    "velocity".into(),
                    Value::List(vec![
                        Value::F64(b.velocity[0]),
                        Value::F64(b.velocity[1]),
                        Value::F64(b.velocity[2]),
                    ]),
                );
                rec.insert("radius".into(), Value::F64(b.radius));
                rec.insert("inv_mass".into(), Value::F64(b.inv_mass));
                Value::Record(rec)
            })
            .collect();

        let mut out = BTreeMap::new();
        out.insert("island_count".into(), Value::I64(dsu.count_islands() as i64));
        out.insert("contact_count".into(), Value::I64(contact_count as i64));
        out.insert("sleeping_count".into(), Value::I64(sleeping_count as i64));
        out.insert("bodies".into(), Value::List(body_values));

        Ok(Value::Record(out))
    }

    #[allow(clippy::too_many_arguments)]
    fn step_island_xpbd_6dof(
        &mut self,
        raw_bodies: &[Value],
        area_override: Option<&AreaOverride>,
        dt: f64,
        steps: usize,
        substeps: usize,
        ground_y: f64,
        world_origin: [f64; 3],
        raw_static_meshes: Option<&Value>,
    ) -> Result<Value, String> {
        self.charge(256 * steps * substeps, 4096)?;

        struct Parsed6DofBody {
            id: String,
            world_pose: WorldMotor64,
            body: RigidBody3D,
            radius_scalar: f64,
        }

        let mut parsed = Vec::with_capacity(raw_bodies.len());
        for b_val in raw_bodies {
            let b_rec = record(b_val)?;
            fields(
                b_rec,
                &[
                    "id",
                    "position",
                    "world_position_f64",
                    "velocity",
                    "angular_velocity",
                    "orientation",
                    "radius",
                    "half_extents",
                    "half_height",
                    "points",
                    "inv_mass",
                    "shape",
                    "restitution",
                    "friction",
                    "body_type",
                ],
            )?;
            let id = text(required(b_rec, "id")?)?.to_string();
            let world_pos = if b_rec.contains_key("world_position_f64") {
                point3(b_rec, "world_position_f64")?
            } else {
                let rel_pos = point3(b_rec, "position")?;
                [
                    world_origin[0] + rel_pos[0],
                    world_origin[1] + rel_pos[1],
                    world_origin[2] + rel_pos[2],
                ]
            };
            let velocity = optional_point3(b_rec, "velocity", [0.0, 0.0, 0.0])?;
            let angular_velocity = optional_point3(b_rec, "angular_velocity", [0.0, 0.0, 0.0])?;
            let orient_xyzw = normalize_quat(optional_quat4(b_rec, "orientation", [0.0, 0.0, 0.0, 1.0])?);
            let orient_wxyz = [
                orient_xyzw[3] as f32,
                orient_xyzw[0] as f32,
                orient_xyzw[1] as f32,
                orient_xyzw[2] as f32,
            ];
            let radius = number(b_rec, "radius", 0.5)?;
            if radius <= 0.0 {
                return Err("radius must be positive".into());
            }
            let inv_mass = number(b_rec, "inv_mass", 1.0)?;
            if inv_mass < 0.0 {
                return Err("inv_mass must be non-negative".into());
            }
            let shape_name = string(b_rec, "shape", "sphere")?;
            let collider_shape = match shape_name {
                "sphere" => ColliderShape3D::Sphere {
                    radius: radius as f32,
                },
                "box" | "cuboid" => {
                    let he = optional_point3(b_rec, "half_extents", [radius, radius, radius])?;
                    if he.iter().any(|&v| v <= 0.0) {
                        return Err("half_extents must be positive".into());
                    }
                    ColliderShape3D::Cuboid {
                        half_extents: [he[0] as f32, he[1] as f32, he[2] as f32],
                    }
                }
                "capsule" => {
                    let half_h = number(b_rec, "half_height", radius)?;
                    if half_h < 0.0 {
                        return Err("half_height must be non-negative".into());
                    }
                    ColliderShape3D::Capsule {
                        radius: radius as f32,
                        half_height: half_h as f32,
                    }
                }
                "convex_hull" => {
                    let pts_val = list(required(b_rec, "points")?)?;
                    if pts_val.is_empty() || pts_val.len() > MAX_CONVEX_HULL_POINTS {
                        return Err(format!(
                            "convex_hull requires 1..={MAX_CONVEX_HULL_POINTS} points"
                        ));
                    }
                    let mut hull_pts = [[0.0f32; 3]; MAX_CONVEX_HULL_POINTS];
                    for (idx, pv) in pts_val.iter().enumerate() {
                        let p = vector::<3>(pv)?;
                        hull_pts[idx] = [p[0] as f32, p[1] as f32, p[2] as f32];
                    }
                    ColliderShape3D::ConvexHull {
                        points: hull_pts,
                        point_count: pts_val.len() as u8,
                    }
                }
                other => return Err(format!("Unsupported 6-DOF body shape: {other}")),
            };

            let body_type_str = string(b_rec, "body_type", if inv_mass == 0.0 { "static" } else { "dynamic" })?;
            let body_type = match body_type_str {
                "dynamic" => RigidBodyType3D::Dynamic,
                "static" => RigidBodyType3D::Static,
                "kinematic_position" | "kinematic" => RigidBodyType3D::KinematicPosition,
                "kinematic_velocity" => RigidBodyType3D::KinematicVelocity,
                other => return Err(format!("Unknown body_type: {other}")),
            };

            let world_pose = WorldMotor64::from_quat_translation(orient_wxyz, world_pos);
            let mut body = if body_type == RigidBodyType3D::Dynamic && inv_mass > 0.0 {
                RigidBody3D::new_dynamic(MotorF32::identity(), (1.0 / inv_mass) as f32, collider_shape)
            } else {
                let mut sb = RigidBody3D::new_static(MotorF32::identity(), collider_shape);
                sb.body_type = body_type;
                sb
            };
            body.linear_velocity = [velocity[0] as f32, velocity[1] as f32, velocity[2] as f32];
            body.angular_velocity = [
                angular_velocity[0] as f32,
                angular_velocity[1] as f32,
                angular_velocity[2] as f32,
            ];
            body.restitution = number(b_rec, "restitution", 0.15)?.clamp(0.0, 1.0) as f32;
            body.friction = number(b_rec, "friction", 0.65)?.clamp(0.0, 2.0) as f32;

            parsed.push(Parsed6DofBody {
                id,
                world_pose,
                body,
                radius_scalar: radius,
            });
        }

        // Parse optional cooked active-edge static TriangleBlockSoA4 terrain/mesh obstacles
        let mut cooked_blocks: Vec<TriangleBlockSoA4> = Vec::new();
        let mut tri_mesh_bounds: Vec<Aabb3D> = Vec::new();
        let mut tri_mesh_origin = world_origin;
        if let Some(mesh_val) = raw_static_meshes {
            // Compute centroid in world_f64 if available so static mesh blocks match dynamic cluster origin
            let mut sum = [0.0f64; 3];
            let mut dyn_c = 0usize;
            for pb in &parsed {
                if pb.body.body_type == RigidBodyType3D::Dynamic {
                    sum[0] += pb.world_pose.translation_f64[0];
                    sum[1] += pb.world_pose.translation_f64[1];
                    sum[2] += pb.world_pose.translation_f64[2];
                    dyn_c += 1;
                }
            }
            if dyn_c > 0 {
                tri_mesh_origin = [sum[0] / dyn_c as f64, sum[1] / dyn_c as f64, sum[2] / dyn_c as f64];
            }

            let mesh_list = list(mesh_val)?;
            for mv in mesh_list {
                let mrec = record(mv)?;
                fields(mrec, &["id", "vertices", "triangles", "crease_angle_rad", "world_origin_f64"])?;
                let _ = text(required(mrec, "id")?)?;
                let mesh_orig = optional_point3(mrec, "world_origin_f64", world_origin)?;
                let raw_verts = list(required(mrec, "vertices")?)?;
                let raw_tris = list(required(mrec, "triangles")?)?;
                let crease_angle = number(mrec, "crease_angle_rad", 0.25)? as f32;

                let mut verts_f32 = Vec::with_capacity(raw_verts.len());
                for vv in raw_verts {
                    let v = vector::<3>(vv)?;
                    verts_f32.push([
                        (mesh_orig[0] + v[0] - tri_mesh_origin[0]) as f32,
                        (mesh_orig[1] + v[1] - tri_mesh_origin[1]) as f32,
                        (mesh_orig[2] + v[2] - tri_mesh_origin[2]) as f32,
                    ]);
                }
                let mut tris_u32 = Vec::with_capacity(raw_tris.len());
                for tv in raw_tris {
                    let t_vals = list(tv)?;
                    if t_vals.len() != 3 {
                        return Err("Each mesh triangle requires 3 vertex indices".into());
                    }
                    tris_u32.push([
                        integer(&t_vals[0], "tri_i0")? as u32,
                        integer(&t_vals[1], "tri_i1")? as u32,
                        integer(&t_vals[2], "tri_i2")? as u32,
                    ]);
                }
                if !tris_u32.is_empty() {
                    let block_cap = (tris_u32.len() + 3) / 4;
                    let start = cooked_blocks.len();
                    cooked_blocks.resize(start + block_cap, TriangleBlockSoA4::default());
                    let mut edge_scratch = vec![Default::default(); tris_u32.len() * 3];
                    let mut tri_masks = vec![0u8; tris_u32.len()];
                    let mut vert_active = vec![false; verts_f32.len()];
                    let written = cook_triangle_blocks_soa4_into(
                        &verts_f32,
                        &tris_u32,
                        crease_angle,
                        &mut edge_scratch,
                        &mut tri_masks,
                        &mut vert_active,
                        &mut cooked_blocks[start..],
                    );
                    cooked_blocks.truncate(start + written);
                    for blk in &cooked_blocks[start..] {
                        let mut aabb = Aabb3D::EMPTY;
                        for lane in 0..(blk.count as usize).min(4) {
                            aabb = aabb.union(&qualia_core_db::simulation::physics3d::triangle_aabb_in_block(blk, lane));
                        }
                        tri_mesh_bounds.push(aabb);
                    }
                }
            }
        }

        // Deterministic ID sort
        parsed.sort_by(|lhs, rhs| lhs.id.cmp(&rhs.id));

        let user_count = parsed.len();
        let mut trajectories: Vec<Vec<Value>> = vec![Vec::with_capacity(steps); user_count];
        let mut world_poses: Vec<WorldMotor64> = parsed.iter().map(|p| p.world_pose).collect();
        let mut bodies: Vec<RigidBody3D> = parsed.iter().map(|p| p.body).collect();

        // Append static floor plane slab at `ground_y` unless disabled (`ground_y <= -1e6`)
        let has_floor = ground_y.is_finite() && ground_y > -1e6;
        if has_floor {
            let floor_origin_y = if user_count > 0 {
                // Keep static floor horizontally aligned with scene origin and top face at ground_y
                ground_y - 50.0
            } else {
                ground_y - 50.0
            };
            world_poses.push(WorldMotor64::from_translation_f64([
                world_origin[0],
                world_origin[1] + floor_origin_y,
                world_origin[2],
            ]));
            bodies.push(RigidBody3D::new_static(
                MotorF32::identity(),
                ColliderShape3D::Cuboid {
                    half_extents: [1.0e5, 50.0, 1.0e5],
                },
            ));
        }

        let total_bodies = bodies.len();
        if total_bodies > 256 {
            return Err("6-DOF XPBD world exceeded 256-body static capacity".into());
        }

        let mut bvh = BroadphaseBvh::<256>::new(0.10);
        let mut manifolds = [ContactManifold3D::default(); 256];
        let mut manifold_count = 0usize;
        let mut solver_cfg = XpbdSolverConfig::default();

        let default_gravity = [0.0f32, -9.81, 0.0];
        let mut last_islands = 0usize;
        let mut last_colors = 0usize;
        let mut total_contacts = 0usize;

        for _step in 0..steps {
            // Apply optional AreaOverride wind/gravity/damping before each step
            if let Some(area) = area_override {
                for i in 0..user_count {
                    if bodies[i].body_type != RigidBodyType3D::Dynamic {
                        continue;
                    }
                    let wp = world_poses[i].translation_f64;
                    let rel_p = [
                        wp[0] - world_origin[0],
                        wp[1] - world_origin[1],
                        wp[2] - world_origin[2],
                    ];
                    if rel_p[0] >= area.bounds_min[0]
                        && rel_p[0] <= area.bounds_max[0]
                        && rel_p[1] >= area.bounds_min[1]
                        && rel_p[1] <= area.bounds_max[1]
                        && rel_p[2] >= area.bounds_min[2]
                        && rel_p[2] <= area.bounds_max[2]
                    {
                        let mass = bodies[i].effective_inv_mass().recip();
                        // Apply extra gravity difference + wind drag directly to external_force
                        bodies[i].external_force[0] +=
                            mass * ((area.gravity[0] as f32 - default_gravity[0])
                                + (area.wind[0] as f32 - bodies[i].linear_velocity[0])
                                    * area.linear_damping as f32);
                        bodies[i].external_force[1] +=
                            mass * ((area.gravity[1] as f32 - default_gravity[1])
                                + (area.wind[1] as f32 - bodies[i].linear_velocity[1])
                                    * area.linear_damping as f32);
                        bodies[i].external_force[2] +=
                            mass * ((area.gravity[2] as f32 - default_gravity[2])
                                + (area.wind[2] as f32 - bodies[i].linear_velocity[2])
                                    * area.linear_damping as f32);
                    }
                }
            }

            let (islands, colors) = step_xpbd_world64(
                &mut world_poses,
                &mut bodies,
                &mut [],
                &mut manifolds,
                &mut manifold_count,
                &mut bvh,
                default_gravity,
                dt as f32,
                substeps,
                &mut solver_cfg,
            );
            last_islands = islands;
            last_colors = colors;
            total_contacts += manifold_count;

            // Active-edge triangle mesh terrain collision (if any static meshes attached)
            if !cooked_blocks.is_empty() {
                for i in 0..user_count {
                    if bodies[i].body_type != RigidBodyType3D::Dynamic {
                        continue;
                    }
                    let rel_p = [
                        (world_poses[i].translation_f64[0] - tri_mesh_origin[0]) as f32,
                        (world_poses[i].translation_f64[1] - tri_mesh_origin[1]) as f32,
                        (world_poses[i].translation_f64[2] - tri_mesh_origin[2]) as f32,
                    ];
                    let rel_motor = world_poses[i].to_relative_motor(tri_mesh_origin);
                    let body_aabb = bodies[i].collider_shape.world_aabb(&rel_motor).fatten(0.05);

                    for (bidx, blk) in cooked_blocks.iter().enumerate() {
                        if !body_aabb.intersects(&tri_mesh_bounds[bidx]) {
                            continue;
                        }
                        let contact = match bodies[i].collider_shape {
                            ColliderShape3D::Sphere { radius } => {
                                collide_sphere_triangle_block(blk, rel_p, radius)
                            }
                            ColliderShape3D::Capsule { radius, half_height } => {
                                collide_capsule_triangle_block(blk, &rel_motor, radius, half_height)
                            }
                            _ => {
                                let he = bodies[i].collider_shape.local_aabb().half_extents();
                                let approx_r = he[0].min(he[1]).min(he[2]).max(0.05);
                                collide_sphere_triangle_block(blk, rel_p, approx_r)
                            }
                        };
                        if let Some(c) = contact {
                            total_contacts += 1;
                            let n = c.normal;
                            world_poses[i].translation_f64[0] += (n[0] * c.penetration) as f64;
                            world_poses[i].translation_f64[1] += (n[1] * c.penetration) as f64;
                            world_poses[i].translation_f64[2] += (n[2] * c.penetration) as f64;
                            let vn = bodies[i].linear_velocity[0] * n[0]
                                + bodies[i].linear_velocity[1] * n[1]
                                + bodies[i].linear_velocity[2] * n[2];
                            if vn < 0.0 {
                                let bounce = if vn < -0.5 { bodies[i].restitution } else { 0.0 };
                                let jn = -(1.0 + bounce) * vn;
                                bodies[i].linear_velocity[0] += n[0] * jn;
                                bodies[i].linear_velocity[1] += n[1] * jn;
                                bodies[i].linear_velocity[2] += n[2] * jn;
                            }
                        }
                    }
                }
            }

            // Record INST-ready PGA Motor trajectory sample per step
            for i in 0..user_count {
                let pga = world_poses[i].to_pga_f64().normalize();
                trajectories[i].push(encode_motor_8f(&pga));
            }
        }

        let mut sleeping_count = 0usize;
        let mut body_values = Vec::with_capacity(user_count);
        for i in 0..user_count {
            let b = &bodies[i];
            if b.body_type == RigidBodyType3D::Dynamic && b.is_sleeping {
                sleeping_count += 1;
            }
            let wp = world_poses[i].translation_f64;
            let rel_pos = [
                wp[0] - world_origin[0],
                wp[1] - world_origin[1],
                wp[2] - world_origin[2],
            ];
            let qwxyz = world_poses[i].orientation_f32;
            let pga = world_poses[i].to_pga_f64().normalize();

            let mut rec = BTreeMap::new();
            rec.insert("id".into(), Value::String(parsed[i].id.clone()));
            rec.insert(
                "position".into(),
                Value::List(vec![
                    Value::F64(rel_pos[0]),
                    Value::F64(rel_pos[1]),
                    Value::F64(rel_pos[2]),
                ]),
            );
            rec.insert(
                "world_position_f64".into(),
                Value::List(vec![Value::F64(wp[0]), Value::F64(wp[1]), Value::F64(wp[2])]),
            );
            rec.insert(
                "orientation".into(),
                Value::List(vec![
                    Value::F64(qwxyz[1] as f64),
                    Value::F64(qwxyz[2] as f64),
                    Value::F64(qwxyz[3] as f64),
                    Value::F64(qwxyz[0] as f64),
                ]),
            );
            rec.insert(
                "velocity".into(),
                Value::List(vec![
                    Value::F64(b.linear_velocity[0] as f64),
                    Value::F64(b.linear_velocity[1] as f64),
                    Value::F64(b.linear_velocity[2] as f64),
                ]),
            );
            rec.insert(
                "angular_velocity".into(),
                Value::List(vec![
                    Value::F64(b.angular_velocity[0] as f64),
                    Value::F64(b.angular_velocity[1] as f64),
                    Value::F64(b.angular_velocity[2] as f64),
                ]),
            );
            rec.insert("motor_8f".into(), encode_motor_8f(&pga));
            rec.insert(
                "trajectory_motors_8f".into(),
                Value::List(std::mem::take(&mut trajectories[i])),
            );
            rec.insert("radius".into(), Value::F64(parsed[i].radius_scalar));
            rec.insert("inv_mass".into(), Value::F64(b.effective_inv_mass() as f64));
            body_values.push(Value::Record(rec));
        }

        let mut out = BTreeMap::new();
        out.insert("island_count".into(), Value::I64(last_islands as i64));
        out.insert("color_count".into(), Value::I64(last_colors as i64));
        out.insert("contact_count".into(), Value::I64(total_contacts as i64));
        out.insert("sleeping_count".into(), Value::I64(sleeping_count as i64));
        out.insert("bodies".into(), Value::List(body_values));
        Ok(Value::Record(out))
    }

    /// Synchronous DirectSpaceState spatial queries backed by `QuadBvh64` (SAH) and
    /// `TriangleBlockSoA4` active-edge geometry over `Sphere`, `Box`, `Capsule`, `ConvexHull`,
    /// and `TriangleMesh` colliders.
    pub(super) fn query_direct_space(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "colliders",
                "query_mode",
                "ray_origin",
                "ray_dir",
                "motion_delta",
                "probe_radius",
                "probe_half_height",
                "probe_shape",
                "collision_mask",
            ],
        )?;

        let raw_colliders = list(required(a, "colliders")?)?;
        let query_mode = string(a, "query_mode", "intersect_ray")?;
        let ray_origin = optional_point3(a, "ray_origin", [0.0, 1.0, -5.0])?;
        let ray_dir = optional_point3(a, "ray_dir", [0.0, 0.0, 1.0])?;
        let motion_delta = optional_point3(a, "motion_delta", [0.0, 0.0, 4.0])?;
        let probe_radius = number(a, "probe_radius", 0.25)?;
        if !(0.0..=50.0).contains(&probe_radius) {
            return Err("probe_radius outside 0.0..=50.0".into());
        }
        let probe_half_height = number(a, "probe_half_height", 0.5)?;
        if !(0.0..=50.0).contains(&probe_half_height) {
            return Err("probe_half_height outside 0.0..=50.0".into());
        }
        let probe_shape = string(a, "probe_shape", "sphere")?;
        if !matches!(probe_shape, "sphere" | "capsule") {
            return Err(format!("Unsupported probe_shape: {probe_shape}"));
        }

        let collision_mask = match a.get("collision_mask") {
            Some(v) => integer(v, "collision_mask")? as u64,
            None => 0xFFFF_FFFFu64,
        };

        self.charge(raw_colliders.len() * 32, 1024)?;

        struct SpaceEntry {
            id: String,
            shape: Option<ColliderShape3D>,
            motor: MotorF32,
            tri_range: Option<std::ops::Range<usize>>,
            aabb: Aabb3D,
        }

        let mut static_count = 0usize;
        let mut dynamic_count = 0usize;
        let mut entries: Vec<SpaceEntry> = Vec::with_capacity(raw_colliders.len());
        let mut tri_blocks: Vec<TriangleBlockSoA4> = Vec::new();
        let mut any_triangle_mesh = false;

        for c_val in raw_colliders {
            let c_rec = record(c_val)?;
            fields(
                c_rec,
                &[
                    "id",
                    "center",
                    "half_extents",
                    "radius",
                    "half_height",
                    "orientation",
                    "points",
                    "vertices",
                    "triangles",
                    "shape",
                    "layer_mask",
                    "is_static",
                ],
            )?;
            let id = text(required(c_rec, "id")?)?.to_string();
            let center = optional_point3(c_rec, "center", [0.0, 0.0, 0.0])?;
            let half_extents = optional_point3(c_rec, "half_extents", [0.5, 0.5, 0.5])?;
            let radius = number(c_rec, "radius", half_extents[0])?;
            let half_height = number(c_rec, "half_height", half_extents[1])?;
            let orient_xyzw = normalize_quat(optional_quat4(c_rec, "orientation", [0.0, 0.0, 0.0, 1.0])?);
            let orient_wxyz = [
                orient_xyzw[3] as f32,
                orient_xyzw[0] as f32,
                orient_xyzw[1] as f32,
                orient_xyzw[2] as f32,
            ];
            let motor = MotorF32::from_quat_translation(
                orient_wxyz,
                [center[0] as f32, center[1] as f32, center[2] as f32],
            )
            .unwrap_or_else(MotorF32::identity);

            let layer_mask = match c_rec.get("layer_mask") {
                Some(v) => integer(v, "layer_mask")? as u64,
                None => 1u64,
            };
            let is_static = boolean(c_rec, "is_static", true)?;
            if (layer_mask & collision_mask) == 0 {
                continue;
            }
            if is_static {
                static_count += 1;
            } else {
                dynamic_count += 1;
            }

            let shape_str = string(c_rec, "shape", "box")?;
            match shape_str {
                "box" | "cuboid" => {
                    let s = ColliderShape3D::Cuboid {
                        half_extents: [
                            half_extents[0] as f32,
                            half_extents[1] as f32,
                            half_extents[2] as f32,
                        ],
                    };
                    let aabb = s.world_aabb(&motor);
                    entries.push(SpaceEntry {
                        id,
                        shape: Some(s),
                        motor,
                        tri_range: None,
                        aabb,
                    });
                }
                "sphere" => {
                    let s = ColliderShape3D::Sphere {
                        radius: radius.max(1e-4) as f32,
                    };
                    let aabb = s.world_aabb(&motor);
                    entries.push(SpaceEntry {
                        id,
                        shape: Some(s),
                        motor,
                        tri_range: None,
                        aabb,
                    });
                }
                "capsule" => {
                    let s = ColliderShape3D::Capsule {
                        radius: radius.max(1e-4) as f32,
                        half_height: half_height.max(0.0) as f32,
                    };
                    let aabb = s.world_aabb(&motor);
                    entries.push(SpaceEntry {
                        id,
                        shape: Some(s),
                        motor,
                        tri_range: None,
                        aabb,
                    });
                }
                "convex_hull" => {
                    let pts_val = list(required(c_rec, "points")?)?;
                    if pts_val.is_empty() || pts_val.len() > MAX_CONVEX_HULL_POINTS {
                        return Err(format!(
                            "convex_hull requires 1..={MAX_CONVEX_HULL_POINTS} points"
                        ));
                    }
                    let mut hull_pts = [[0.0f32; 3]; MAX_CONVEX_HULL_POINTS];
                    for (idx, pv) in pts_val.iter().enumerate() {
                        let p = vector::<3>(pv)?;
                        hull_pts[idx] = [p[0] as f32, p[1] as f32, p[2] as f32];
                    }
                    let s = ColliderShape3D::ConvexHull {
                        points: hull_pts,
                        point_count: pts_val.len() as u8,
                    };
                    let aabb = s.world_aabb(&motor);
                    entries.push(SpaceEntry {
                        id,
                        shape: Some(s),
                        motor,
                        tri_range: None,
                        aabb,
                    });
                }
                "triangle_mesh" => {
                    any_triangle_mesh = true;
                    let raw_verts = list(required(c_rec, "vertices")?)?;
                    let raw_tris = list(required(c_rec, "triangles")?)?;
                    let mut verts = Vec::with_capacity(raw_verts.len());
                    for vv in raw_verts {
                        let p = vector::<3>(vv)?;
                        let world_p = motor.transform_point([p[0] as f32, p[1] as f32, p[2] as f32]);
                        verts.push(world_p);
                    }
                    let mut tris = Vec::with_capacity(raw_tris.len());
                    for tv in raw_tris {
                        let t = list(tv)?;
                        if t.len() != 3 {
                            return Err("triangle requires 3 indices".into());
                        }
                        tris.push([
                            integer(&t[0], "tri_i0")? as u32,
                            integer(&t[1], "tri_i1")? as u32,
                            integer(&t[2], "tri_i2")? as u32,
                        ]);
                    }
                    let start = tri_blocks.len();
                    if !tris.is_empty() {
                        let block_cap = (tris.len() + 3) / 4;
                        tri_blocks.resize(start + block_cap, TriangleBlockSoA4::default());
                        let mut scratch = vec![Default::default(); tris.len() * 3];
                        let mut tri_masks = vec![0u8; tris.len()];
                        let mut vert_active = vec![false; verts.len()];
                        let written = cook_triangle_blocks_soa4_into(
                            &verts,
                            &tris,
                            0.25,
                            &mut scratch,
                            &mut tri_masks,
                            &mut vert_active,
                            &mut tri_blocks[start..],
                        );
                        tri_blocks.truncate(start + written);
                    }
                    let end = tri_blocks.len();
                    let mut aabb = Aabb3D::EMPTY;
                    for blk in &tri_blocks[start..end] {
                        for lane in 0..(blk.count as usize).min(4) {
                            aabb = aabb.union(
                                &qualia_core_db::simulation::physics3d::triangle_aabb_in_block(blk, lane),
                            );
                        }
                    }
                    entries.push(SpaceEntry {
                        id,
                        shape: None,
                        motor,
                        tri_range: Some(start..end),
                        aabb,
                    });
                }
                other => return Err(format!("Unknown DirectSpace collider shape: {other}")),
            }
        }

        // Build QuadBvh64 acceleration hierarchy whenever colliders fit within the 256-entry window
        let mut qbvh = QuadBvh64::<DIRECT_SPACE_BVH_CAP, DIRECT_SPACE_BVH_CAP>::new();
        let use_qbvh = !entries.is_empty() && entries.len() <= DIRECT_SPACE_BVH_CAP;
        if use_qbvh {
            let aabbs: Vec<Aabb3D> = entries.iter().map(|e| e.aabb).collect();
            qbvh.build_sah(&aabbs);
        }

        // Shape/motor slices when running exact 3D broadphase ray/sphere/capsule queries
        let shapes_vec: Vec<ColliderShape3D> = entries
            .iter()
            .map(|e| {
                e.shape.unwrap_or(ColliderShape3D::Cuboid {
                    half_extents: e.aabb.half_extents(),
                })
            })
            .collect();
        let motors_vec: Vec<MotorF32> = entries
            .iter()
            .map(|e| {
                if e.shape.is_some() {
                    e.motor
                } else {
                    MotorF32::from_quat_translation([1.0, 0.0, 0.0, 0.0], e.aabb.center())
                        .unwrap_or_else(MotorF32::identity)
                }
            })
            .collect();

        match query_mode {
            "intersect_ray" => {
                let dir_len = len(ray_dir);
                let dir = if dir_len > 1e-9 {
                    [ray_dir[0] / dir_len, ray_dir[1] / dir_len, ray_dir[2] / dir_len]
                } else {
                    [0.0, 0.0, 1.0]
                };

                let o32 = [ray_origin[0] as f32, ray_origin[1] as f32, ray_origin[2] as f32];
                let d32 = [dir[0] as f32, dir[1] as f32, dir[2] as f32];
                let mut cand_buf = [0u32; DIRECT_SPACE_BVH_CAP];
                let cand_count = if use_qbvh {
                    qbvh.query_ray_candidates(o32, d32, 1.0e6, &mut cand_buf)
                } else {
                    0
                };

                let mut closest_t = f64::INFINITY;
                let mut best_hit_id = String::new();
                let mut best_normal = [0.0, 1.0, 0.0];

                let iter_indices: Vec<usize> = if use_qbvh {
                    cand_buf[..cand_count].iter().map(|&x| x as usize).collect()
                } else {
                    (0..entries.len()).collect()
                };

                for idx in iter_indices {
                    let entry = &entries[idx];
                    if let Some(ref tri_range) = entry.tri_range {
                        for blk in &tri_blocks[tri_range.clone()] {
                            if let Some((_tri_id, toi, n)) =
                                raycast_triangle_block_soa4(blk, o32, d32, 1.0e6)
                            {
                                if (toi as f64) < closest_t {
                                    closest_t = toi as f64;
                                    best_hit_id = entry.id.clone();
                                    best_normal = [n[0] as f64, n[1] as f64, n[2] as f64];
                                }
                            }
                        }
                    } else if let Some(ref shape) = entry.shape {
                        if let Some((toi, n)) = raycast_collider(o32, d32, 1.0e6, shape, &entry.motor)
                        {
                            if (toi as f64) < closest_t {
                                closest_t = toi as f64;
                                best_hit_id = entry.id.clone();
                                best_normal = [n[0] as f64, n[1] as f64, n[2] as f64];
                            }
                        }
                    }
                }

                let mut out = BTreeMap::new();
                if closest_t.is_finite() {
                    let hit_point = [
                        ray_origin[0] + dir[0] * closest_t,
                        ray_origin[1] + dir[1] * closest_t,
                        ray_origin[2] + dir[2] * closest_t,
                    ];
                    out.insert("hit".into(), Value::Bool(true));
                    out.insert("hit_id".into(), Value::String(best_hit_id));
                    out.insert(
                        "hit_point".into(),
                        Value::List(vec![
                            Value::F64(hit_point[0]),
                            Value::F64(hit_point[1]),
                            Value::F64(hit_point[2]),
                        ]),
                    );
                    out.insert(
                        "hit_normal".into(),
                        Value::List(vec![
                            Value::F64(best_normal[0]),
                            Value::F64(best_normal[1]),
                            Value::F64(best_normal[2]),
                        ]),
                    );
                    out.insert("safe_fraction".into(), Value::F64(closest_t));
                    out.insert("unsafe_fraction".into(), Value::F64(closest_t));
                } else {
                    out.insert("hit".into(), Value::Bool(false));
                    out.insert("hit_id".into(), Value::String("".into()));
                    out.insert(
                        "hit_point".into(),
                        Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
                    );
                    out.insert(
                        "hit_normal".into(),
                        Value::List(vec![Value::F64(0.0), Value::F64(1.0), Value::F64(0.0)]),
                    );
                    out.insert("safe_fraction".into(), Value::F64(1.0));
                    out.insert("unsafe_fraction".into(), Value::F64(1.0));
                }

                out.insert("static_leaves".into(), Value::I64(static_count as i64));
                out.insert("dynamic_leaves".into(), Value::I64(dynamic_count as i64));
                Ok(Value::Record(out))
            }

            "cast_motion" | "body_test_motion" => {
                let motion_len = len(motion_delta);
                let mut closest_s = f64::INFINITY;
                let mut best_hit_id = String::new();
                let mut best_normal = [0.0, 1.0, 0.0];
                let mut best_point = [0.0; 3];

                if motion_len > 1e-8 && !entries.is_empty() {
                    let dir = [
                        (motion_delta[0] / motion_len) as f32,
                        (motion_delta[1] / motion_len) as f32,
                        (motion_delta[2] / motion_len) as f32,
                    ];
                    let o32 = [ray_origin[0] as f32, ray_origin[1] as f32, ray_origin[2] as f32];
                    let max_d = motion_len as f32;

                    // Test geometric primitive shapes via BroadphaseBvh + exact cast_capsule / cast_sphere
                    if entries.len() <= 256 && entries.iter().any(|e| e.shape.is_some()) {
                        let mut bvh = BroadphaseBvh::<256>::new(0.05);
                        for (idx, e) in entries.iter().enumerate() {
                            if e.shape.is_some() {
                                let _ = bvh.insert(idx as u32, e.aabb);
                            }
                        }
                        let prim_hit = if probe_shape == "capsule" {
                            cast_capsule(
                                &bvh,
                                &shapes_vec,
                                &motors_vec,
                                o32,
                                probe_radius as f32,
                                probe_half_height as f32,
                                dir,
                                max_d,
                                None,
                            )
                        } else {
                            cast_sphere(
                                &bvh,
                                &shapes_vec,
                                &motors_vec,
                                o32,
                                probe_radius as f32,
                                dir,
                                max_d,
                                None,
                            )
                        };
                        if let Some(hit) = prim_hit {
                            closest_s = (hit.toi as f64) / motion_len;
                            best_hit_id = entries[hit.collider_id as usize].id.clone();
                            best_normal = [
                                hit.normal[0] as f64,
                                hit.normal[1] as f64,
                                hit.normal[2] as f64,
                            ];
                            best_point = [
                                hit.point[0] as f64,
                                hit.point[1] as f64,
                                hit.point[2] as f64,
                            ];
                        }
                    }

                    // Test any TriangleMesh colliders via active-edge TriangleBlockSoA4
                    if any_triangle_mesh {
                        let pad = (probe_radius
                            + if probe_shape == "capsule" {
                                probe_half_height
                            } else {
                                0.0
                            }) as f32;
                        let query_box = Aabb3D::from_center_half_extents(o32, [pad; 3]).union(
                            &Aabb3D::from_center_half_extents(
                                [
                                    o32[0] + motion_delta[0] as f32,
                                    o32[1] + motion_delta[1] as f32,
                                    o32[2] + motion_delta[2] as f32,
                                ],
                                [pad; 3],
                            ),
                        );
                        let mut cand_buf = [0u32; DIRECT_SPACE_BVH_CAP];
                        let cand_indices: Vec<usize> = if use_qbvh {
                            let cnt = qbvh.overlap_aabb(&query_box, &mut cand_buf);
                            cand_buf[..cnt].iter().map(|&x| x as usize).collect()
                        } else {
                            (0..entries.len()).collect()
                        };
                        for idx in cand_indices {
                            let entry = &entries[idx];
                            let Some(ref range) = entry.tri_range else {
                                continue;
                            };
                            if probe_shape == "capsule" {
                                if let Some(hit) = cast_capsule_triangle_blocks(
                                    &tri_blocks[range.clone()],
                                    o32,
                                    probe_radius as f32,
                                    probe_half_height as f32,
                                    dir,
                                    max_d,
                                ) {
                                    let s = (hit.toi as f64) / motion_len;
                                    if s < closest_s {
                                        closest_s = s;
                                        best_hit_id = entry.id.clone();
                                        best_normal = [
                                            hit.normal[0] as f64,
                                            hit.normal[1] as f64,
                                            hit.normal[2] as f64,
                                        ];
                                        best_point = [
                                            hit.point[0] as f64,
                                            hit.point[1] as f64,
                                            hit.point[2] as f64,
                                        ];
                                    }
                                }
                            } else {
                                // Conservative bisection/stepped sphere sweep against active-edge blocks
                                let steps = 16usize;
                                for step_i in 0..=steps {
                                    let frac = step_i as f32 / steps as f32;
                                    if (frac as f64) >= closest_s {
                                        break;
                                    }
                                    let center = [
                                        o32[0] + motion_delta[0] as f32 * frac,
                                        o32[1] + motion_delta[1] as f32 * frac,
                                        o32[2] + motion_delta[2] as f32 * frac,
                                    ];
                                    for blk in &tri_blocks[range.clone()] {
                                        if let Some(c) = collide_sphere_triangle_block(
                                            blk,
                                            center,
                                            probe_radius as f32,
                                        ) {
                                            closest_s = frac as f64;
                                            best_hit_id = entry.id.clone();
                                            best_normal = [
                                                c.normal[0] as f64,
                                                c.normal[1] as f64,
                                                c.normal[2] as f64,
                                            ];
                                            best_point = [
                                                c.point_on_triangle[0] as f64,
                                                c.point_on_triangle[1] as f64,
                                                c.point_on_triangle[2] as f64,
                                            ];
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                let mut out = BTreeMap::new();
                if closest_s.is_finite() && closest_s <= 1.0 {
                    let s_clamped = closest_s.clamp(0.0, 1.0);
                    let safe_fraction = s_clamped;
                    let unsafe_fraction = (s_clamped + 0.001).min(1.0);

                    out.insert("hit".into(), Value::Bool(true));
                    out.insert("hit_id".into(), Value::String(best_hit_id));
                    out.insert(
                        "hit_point".into(),
                        Value::List(vec![
                            Value::F64(best_point[0]),
                            Value::F64(best_point[1]),
                            Value::F64(best_point[2]),
                        ]),
                    );
                    out.insert(
                        "hit_normal".into(),
                        Value::List(vec![
                            Value::F64(best_normal[0]),
                            Value::F64(best_normal[1]),
                            Value::F64(best_normal[2]),
                        ]),
                    );
                    out.insert("safe_fraction".into(), Value::F64(safe_fraction));
                    out.insert("unsafe_fraction".into(), Value::F64(unsafe_fraction));
                } else {
                    out.insert("hit".into(), Value::Bool(false));
                    out.insert("hit_id".into(), Value::String("".into()));
                    out.insert(
                        "hit_point".into(),
                        Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
                    );
                    out.insert(
                        "hit_normal".into(),
                        Value::List(vec![Value::F64(0.0), Value::F64(1.0), Value::F64(0.0)]),
                    );
                    out.insert("safe_fraction".into(), Value::F64(1.0));
                    out.insert("unsafe_fraction".into(), Value::F64(1.0));
                }

                out.insert("static_leaves".into(), Value::I64(static_count as i64));
                out.insert("dynamic_leaves".into(), Value::I64(dynamic_count as i64));
                Ok(Value::Record(out))
            }

            _ => Err(format!("Unknown query_mode: {query_mode}")),
        }
    }
}

#[inline]
fn encode_motor_8f(m: &PgaMotor) -> Value {
    Value::List(vec![
        Value::F64(m.r_w),
        Value::F64(m.r_x),
        Value::F64(m.r_y),
        Value::F64(m.r_z),
        Value::F64(m.d_w),
        Value::F64(m.d_x),
        Value::F64(m.d_y),
        Value::F64(m.d_z),
    ])
}

struct XpbdBody {
    id: String,
    position: [f64; 3],
    velocity: [f64; 3],
    radius: f64,
    inv_mass: f64,
}

struct AreaOverride {
    bounds_min: [f64; 3],
    bounds_max: [f64; 3],
    gravity: [f64; 3],
    linear_damping: f64,
    wind: [f64; 3],
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn step_island_xpbd_6dof_world_motor64_and_inst_trajectories() {
        let cancel = AtomicBool::new(false);
        let limits = ToolLimits::default();
        let mut host = test_host(&limits, &cancel);

        // Two separated capsules + boxes at geodetic scale (~6,378 km) falling cleanly onto floor
        let mut b1 = BTreeMap::new();
        b1.insert("id".into(), Value::String("box_a".into()));
        b1.insert("shape".into(), Value::String("box".into()));
        b1.insert(
            "position".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(1.0), Value::F64(0.0)]),
        );
        b1.insert(
            "half_extents".into(),
            Value::List(vec![Value::F64(0.4), Value::F64(0.4), Value::F64(0.4)]),
        );
        b1.insert("inv_mass".into(), Value::F64(0.5));

        let mut b2 = BTreeMap::new();
        b2.insert("id".into(), Value::String("cap_b".into()));
        b2.insert("shape".into(), Value::String("capsule".into()));
        b2.insert(
            "position".into(),
            Value::List(vec![Value::F64(8.0), Value::F64(1.5), Value::F64(0.0)]),
        );
        b2.insert("radius".into(), Value::F64(0.3));
        b2.insert("half_height".into(), Value::F64(0.4));
        b2.insert("inv_mass".into(), Value::F64(1.0));

        let mut args = BTreeMap::new();
        args.insert("bodies".into(), Value::List(vec![Value::Record(b1), Value::Record(b2)]));
        args.insert("solver".into(), Value::String("etalon_6dof".into()));
        args.insert(
            "world_origin_f64".into(),
            Value::List(vec![
                Value::F64(6_378_137.0),
                Value::F64(0.0),
                Value::F64(0.0),
            ]),
        );
        args.insert("steps".into(), Value::I64(8));
        args.insert("substeps".into(), Value::I64(4));
        args.insert("ground_y".into(), Value::F64(0.0));

        let res = host
            .step_island_xpbd(&args)
            .expect("6-DOF XPBD step with WorldMotor64");
        let rec = record(&res).unwrap();
        assert!(integer(rec.get("island_count").unwrap(), "island_count").unwrap() >= 2);
        let out_bodies = list(rec.get("bodies").unwrap()).unwrap();
        assert_eq!(out_bodies.len(), 2);

        for bv in out_bodies {
            let br = record(bv).unwrap();
            let pos = vector::<3>(br.get("position").unwrap()).unwrap();
            let wp = vector::<3>(br.get("world_position_f64").unwrap()).unwrap();
            let m8 = list(br.get("motor_8f").unwrap()).unwrap();
            let traj = list(br.get("trajectory_motors_8f").unwrap()).unwrap();
            assert_eq!(m8.len(), 8);
            assert_eq!(traj.len(), 8);
            assert!(wp[0] > 6_378_100.0);
            assert!(pos[1].is_finite() && pos[1] >= 0.0);
        }
    }

    #[test]
    fn query_direct_space_supports_capsule_and_active_edge_triangle_mesh() {
        let cancel = AtomicBool::new(false);
        let limits = ToolLimits::default();
        let mut host = test_host(&limits, &cancel);

        // Two-triangle horizontal quad at y = 0.0
        let mut mesh_col = BTreeMap::new();
        mesh_col.insert("id".into(), Value::String("terrain_quad".into()));
        mesh_col.insert("shape".into(), Value::String("triangle_mesh".into()));
        mesh_col.insert(
            "vertices".into(),
            Value::List(vec![
                Value::List(vec![Value::F64(-2.0), Value::F64(0.0), Value::F64(-2.0)]),
                Value::List(vec![Value::F64(2.0), Value::F64(0.0), Value::F64(-2.0)]),
                Value::List(vec![Value::F64(2.0), Value::F64(0.0), Value::F64(2.0)]),
                Value::List(vec![Value::F64(-2.0), Value::F64(0.0), Value::F64(2.0)]),
            ]),
        );
        mesh_col.insert(
            "triangles".into(),
            Value::List(vec![
                Value::List(vec![Value::I64(0), Value::I64(2), Value::I64(1)]),
                Value::List(vec![Value::I64(0), Value::I64(3), Value::I64(2)]),
            ]),
        );
        mesh_col.insert("is_static".into(), Value::Bool(true));

        let mut args = BTreeMap::new();
        args.insert("colliders".into(), Value::List(vec![Value::Record(mesh_col)]));
        args.insert("query_mode".into(), Value::String("cast_motion".into()));
        args.insert("probe_shape".into(), Value::String("capsule".into()));
        args.insert("probe_radius".into(), Value::F64(0.25));
        args.insert("probe_half_height".into(), Value::F64(0.5));
        args.insert(
            "ray_origin".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(2.0), Value::F64(0.0)]),
        );
        args.insert(
            "motion_delta".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(-3.0), Value::F64(0.0)]),
        );

        let res = host
            .query_direct_space(&args)
            .expect("capsule cast vs triangle_mesh");
        let r = record(&res).unwrap();
        assert_eq!(r.get("hit"), Some(&Value::Bool(true)));
        assert_eq!(r.get("hit_id"), Some(&Value::String("terrain_quad".into())));
        let n = vector::<3>(r.get("hit_normal").unwrap()).unwrap();
        assert!(n[1] > 0.9, "expected +Y triangle normal, got {n:?}");
    }
}
