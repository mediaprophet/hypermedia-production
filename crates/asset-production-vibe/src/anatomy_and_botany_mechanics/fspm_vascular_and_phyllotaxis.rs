//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::sync::Arc;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use qualia_core_db::etalon_render::{
    skeletal::Motor,
    vegetation::{
        LeafEconomicsProfile, LeafVascularSkeleton, MAX_METAMERS, MetamerOrgan,
        MetamerPlantGraph, NO_PARENT_METAMER, ThermalPhenology,
    },
};
use sha2::{Digest, Sha256};
use crate::{Args, AssetHost, TypedArtifact, Value, artifact::FieldLattice, count, fields, record, required, text};
use super::{
    Tree, add, append_tube, bounded, branches, cross, extract_closed, make_mesh, norm,
    pack_position, plant_state, point_bounds, read_plant, scale, sub, tapered_capsule, unit,
};

impl AssetHost<'_> {
    pub(crate) fn step_fspm_vascular_and_leaf(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "state",
                "profile",
                "temperature_min_c",
                "temperature_max_c",
                "days",
                "light",
                "moisture",
                "wind_m_s",
            ],
        )?;
        let mut plant = match args.get("state") {
            Some(value) => read_plant(record(value)?)?,
            None => MetamerPlantGraph::new(ThermalPhenology::default()),
        };
        let profile = match args
            .get("profile")
            .map(text)
            .transpose()?
            .unwrap_or("broadleaf")
        {
            "broadleaf" => LeafEconomicsProfile::herbaceous_broadleaf(),
            "grass" => LeafEconomicsProfile::monocot_grass(),
            "sclerophyll" => LeafEconomicsProfile::eucalyptus_sclerophyll(),
            _ => return Err("Unknown supported leaf economics profile".into()),
        };
        let t_min = bounded(args, "temperature_min_c", 12.0, -25.0, 55.0)? as f32;
        let t_max = bounded(args, "temperature_max_c", 22.0, -25.0, 55.0)? as f32;
        if t_min > t_max {
            return Err("Minimum temperature exceeds maximum temperature".into());
        }
        let days = count(args, "days", 1, 30)?;
        if days == 0 {
            return Err("FSPM requires positive integral days".into());
        }
        let light = bounded(args, "light", 1.0, 0.0, 1.5)? as f32;
        let moisture = bounded(args, "moisture", 0.8, 0.0, 1.0)? as f32;
        let wind = bounded(args, "wind_m_s", 0.0, 0.0, 30.0)? as f32;
        self.charge(
            days * MAX_METAMERS * 256 + MAX_METAMERS * 65536,
            MAX_METAMERS * 32768,
        )?;
        for _ in 0..days {
            plant.update_thermal_time(t_max, t_min, 1.0);
            plant.solve_growth_cycle(light, moisture);
        }
        let state = plant_state(&plant);
        read_plant(record(&state)?).map_err(|error| format!("Next FSPM state: {error}"))?;
        let mut veins = LeafVascularSkeleton::new(profile, moisture * 1.5);
        veins.generate_venation();
        veins.propagate_murray_law();
        veins.evaluate_hydraulics(0.001);
        let droop = f64::from(veins.evaluate_droop_angle(wind));
        if !droop.is_finite() {
            return Err("Native leaf deformation is not finite".into());
        }
        let mut positions = Vec::new();
        let mut triangles = Vec::new();
        let mut tips = vec![[0.0; 3]; plant.count];
        let mut foliage = 0usize;
        for (i, node) in plant.metamers[..plant.count].iter().enumerate() {
            let root = node.parent_idx == NO_PARENT_METAMER;
            let start = if root {
                [0.0; 3]
            } else {
                tips[node.parent_idx as usize]
            };
            let (s, c) = f64::from(node.pitch_rad).sin_cos();
            let (sy, cy) = f64::from(node.yaw_rad).sin_cos();
            let axis = [s * cy, s * sy, c];
            let end = add(start, scale(axis, f64::from(node.length_m)));
            tips[i] = end;
            let radius = f64::from(plant.radius_m(i));
            append_tube(
                &mut positions,
                &mut triangles,
                start,
                end,
                if root { radius * 1.65 } else { radius },
                radius,
                8,
            )?;
            if node.organ != MetamerOrgan::Leaf {
                continue;
            }
            foliage += 1;
            let long = [cy * droop.cos(), sy * droop.cos(), -droop.sin()];
            let across = [-sy, cy, 0.0];
            let normal = cross(long, across);
            let length = f64::from(profile.leaf_length_m);
            let width = f64::from(profile.leaf_width_m);
            let blade = |u: f64, t: f64| {
                add(
                    end,
                    add(
                        scale(long, length * t),
                        add(scale(across, u), scale(normal, -0.08 * length * t * t)),
                    ),
                )
            };
            let blade_base = positions.len() as u32;
            positions.push(pack_position(blade(0.0, 0.0))?);
            for station in 1..8 {
                let t = f64::from(station) / 8.0;
                let half_width = width * 0.5 * (std::f64::consts::PI * t).sin();
                positions.push(pack_position(blade(-half_width, t))?);
                positions.push(pack_position(blade(0.0, t))?);
                positions.push(pack_position(blade(half_width, t))?);
            }
            let tip = positions.len() as u32;
            positions.push(pack_position(blade(0.0, 1.0))?);
            triangles.extend([
                [blade_base, blade_base + 1, blade_base + 2],
                [blade_base, blade_base + 2, blade_base + 3],
            ]);
            for row in 0..6 {
                let a = blade_base + 1 + 3 * row;
                for j in 0..2 {
                    let index = a + j;
                    triangles.extend([
                        [index, index + 3, index + 1],
                        [index + 1, index + 3, index + 4],
                    ]);
                }
            }
            triangles.extend([[tip - 3, tip, tip - 2], [tip - 2, tip, tip - 1]]);
            for edge in &veins.edges[..veins.edge_count] {
                let endpoint = |pos: [f32; 2]| {
                    let t = f64::from(pos[1]).clamp(0.0, 1.0);
                    let max_width = width * 0.48 * (std::f64::consts::PI * t).sin();
                    let u = (f64::from(pos[0]) * length).clamp(-max_width, max_width);
                    add(blade(u, t), scale(normal, width * 0.01))
                };
                let (a, b) = (endpoint(edge.start), endpoint(edge.end));
                let r = (f64::from(edge.radius_mm) * 0.001)
                    .min(width * 0.03)
                    .max(1e-5);
                if norm(sub(b, a)) > 1e-7 {
                    append_tube(&mut positions, &mut triangles, a, b, r, r * 0.8, 6)?;
                }
            }
        }
        let mesh = self.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(make_mesh(
            positions, triangles,
        )?)))?;
        let report_bytes = serde_json::to_vec(&serde_json::json!({
            "schema":"qualia-fspm-vascular-leaf/1", "modeled_days":days, "leaf_count":foliage,
            "venation_edges_per_leaf":veins.edge_count, "leaf_droop_rad":droop,
            "leaf_elastic_modulus_mpa":veins.effective_elastic_modulus_mpa(),
            "carbon_pool_kg":plant.carbon_pool_q_kg, "accumulated_gdd":plant.phenology.accumulated_gdd,
        })).map_err(|e| e.to_string())?;
        let mut digest = Sha256::new();
        digest.update(&report_bytes);
        for node in &plant.metamers[..plant.count] {
            digest.update(node.parent_idx.to_le_bytes());
            digest.update([node.organ as u8]);
            for value in [
                node.length_m,
                node.organ_mass_kg,
                node.pitch_rad,
                node.yaw_rad,
                node.age_gdd,
            ] {
                digest.update(value.to_le_bytes());
            }
            digest.update(node.active_pipes.to_le_bytes());
            digest.update(node.retired_pipes.to_le_bytes());
        }
        let context = format!("urn:qualia:fspm:{:x}", digest.finalize());
        let mut graph = ReceiptGraph::new(&context);
        let root = format!("{context}:plant");
        for (index, node) in plant.metamers[..plant.count].iter().enumerate() {
            let id = format!("{context}:metamer:{index}");
            graph.fact(&root, "urn:qualia:botany:has-metamer", &id)?;
            let kind = format!("urn:qualia:botany:organ:{}", node.organ as u8);
            graph.fact(&id, "urn:qualia:botany:organ-kind", &kind)?;
            if node.parent_idx != NO_PARENT_METAMER {
                let parent = format!("{context}:metamer:{}", node.parent_idx);
                graph.fact(&id, "urn:qualia:botany:parent-metamer", &parent)?;
            }
        }
        let evidence =
            self.admit_encoded("q42", graph.seal(self.limits.resource_bytes.min(2 << 20))?)?;
        let report = self.encode("json", report_bytes)?;
        Ok(Value::Record(Args::from([
            ("mesh".into(), mesh),
            ("state".into(), state),
            ("report".into(), report),
            ("evidence".into(), evidence),
        ])))
    }

    pub(crate) fn amplify_terminal_phyllotaxis(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "graph",
                "assembly_frame",
                "prototype",
                "pattern",
                "per_tip",
                "max_instances",
                "angle_deg",
                "radius_m",
                "internode_m",
                "acrotony",
                "uniform_scale",
            ],
        )?;
        let graph = branches(self, required(args, "graph")?)?;
        let tree = Tree::read(&graph)?;
        let per_tip = count(args, "per_tip", 8, 64)?;
        let frame = required(args, "assembly_frame")?;
        let (frame_id, capacity) = {
            let r = crate::hmc_pack_and_diff::encoded_resource(self, frame)?;
            if r.kind != "10d" || r.bytes.len() > self.limits.resource_bytes {
                return Err("Phyllotaxis requires a bounded sealed .10d assembly frame".into());
            }
            (
                format!("{:x}", Sha256::digest(&r.bytes)),
                Self::assembly_frame_leaf_capacity(&r.bytes)?,
            )
        };
        let budget = count(args, "max_instances", capacity, capacity)?;
        let pattern = args
            .get("pattern")
            .map(text)
            .transpose()?
            .unwrap_or("shoot");
        if !matches!(pattern, "shoot" | "capitulum") {
            return Err("Phyllotaxis pattern must be shoot or capitulum".into());
        }
        let angle = bounded(args, "angle_deg", 137.507764, -360.0, 360.0)?.to_radians();
        let radius = bounded(args, "radius_m", 0.035, 1e-5, 10.0)?;
        let internode = bounded(args, "internode_m", 0.02, 1e-5, 10.0)?;
        let acrotony = bounded(args, "acrotony", 0.0, 0.0, 1.0)?;
        let uniform_scale = bounded(args, "uniform_scale", 1.0, 0.01, 100.0)?;
        let prototype = required(args, "prototype")?;
        let prototype_row = record(prototype)?;
        fields(
            prototype_row,
            &["leaf_key", "resource", "taxon_or_class_iri"],
        )?;
        let key = text(required(prototype_row, "leaf_key")?)?;
        let tips = tree
            .children
            .iter()
            .enumerate()
            .filter_map(|(i, children)| children.is_empty().then_some(i))
            .collect::<Vec<_>>();
        let requested = per_tip * tips.len();
        if per_tip == 0 || requested > budget {
            return Err(format!(
                "Phyllotaxis requires {requested} placements within capacity {budget}; partition tips or reduce per_tip"
            ));
        }
        self.charge(
            requested * 512 + graph.nodes.len() * 64,
            requested * 768 + graph.nodes.len() * 48,
        )?;
        let mut instances = Vec::with_capacity(requested);
        for tip in tips {
            let parent = tree.parents[tip].ok_or("Terminal branch has no parent")?;
            let direction = unit(sub(graph.nodes[tip], graph.nodes[parent]))
                .ok_or("Degenerate terminal branch")?;
            let tilt = if direction[2] < -1.0 + 1e-12 {
                [0.0, 1.0, 0.0, 0.0]
            } else {
                let w = (0.5 * (1.0 + direction[2])).sqrt();
                [w, -direction[1] / (2.0 * w), direction[0] / (2.0 * w), 0.0]
            };
            let rotation = Motor::from_rotation_translation(tilt, [0.0; 3]);
            let u = rotation.transform_point([1.0, 0.0, 0.0]);
            let v = rotation.transform_point([0.0, 1.0, 0.0]);
            let mut axial = 0.0;
            for k in 0..per_tip {
                let t = (k as f64 + 0.5) / per_tip as f64;
                let theta = k as f64 * angle;
                let (sin, cos) = theta.sin_cos();
                let spread = if pattern == "capitulum" {
                    radius * t.sqrt()
                } else {
                    radius
                };
                if pattern == "shoot" {
                    axial += internode * (1.0 - acrotony * t);
                }
                let position = add(
                    graph.nodes[tip],
                    add(
                        scale(direction, axial),
                        scale(add(scale(u, cos), scale(v, sin)), spread),
                    ),
                );
                let _ = pack_position(position)?;
                let (h_sin, h_cos) = (0.5 * theta).sin_cos();
                let twist = Motor::from_rotation_translation([h_cos, 0.0, 0.0, h_sin], [0.0; 3]);
                let motor = Motor::from_translation(position[0], position[1], position[2])
                    .mul(&rotation)
                    .mul(&twist);
                let pga = [
                    motor.r_w, motor.r_x, motor.r_y, motor.r_z, -motor.d_x, -motor.d_y, -motor.d_z,
                    motor.d_w,
                ];
                let mut identity = Sha256::new();
                identity.update((key.len() as u64).to_le_bytes());
                identity.update(key.as_bytes());
                for value in pga.into_iter().chain([uniform_scale]) {
                    identity.update(value.to_le_bytes());
                }
                let fingerprint = identity.finalize();
                instances.push(Value::Record(Args::from([
                    ("leaf_key".into(), Value::String(key.into())),
                    (
                        "entity_iri".into(),
                        Value::String(format!(
                            "urn:qualia:phyllotaxis:{frame_id}:{tip}:{k}:{fingerprint:x}"
                        )),
                    ),
                    (
                        "local_pga_motor".into(),
                        Value::List(pga.map(Value::F64).into()),
                    ),
                    ("uniform_scale".into(), Value::F64(uniform_scale)),
                ])));
            }
        }
        let output = self.compose_assembly_10d(&Args::from([
            ("assembly_frame".into(), frame.clone()),
            ("archetypes".into(), Value::List(vec![prototype.clone()])),
            ("instances".into(), Value::List(instances)),
        ]))?;
        let Value::Record(mut output) = output else {
            return Err("Expected typed scene assembly".into());
        };
        output.insert("instance_count".into(), Value::U64(requested as u64));
        Ok(Value::Record(output))
    }

    pub(crate) fn populate_allometric_vascular_c1(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "graph",
                "tip_radius_m",
                "alpha",
                "blend_radius_m",
                "resolution",
            ],
        )?;
        let graph = branches(self, required(args, "graph")?)?;
        let tree = Tree::read(&graph)?;
        let tip = bounded(args, "tip_radius_m", 0.03, 1e-5, 2.0)?;
        let alpha = bounded(args, "alpha", 3.0, 2.0, 3.0)?;
        let blend = bounded(args, "blend_radius_m", tip * 0.5, 1e-6, 1.0)?;
        let resolution = count(args, "resolution", 32, 40)?;
        if resolution < 16 || graph.edges.len() > 384 {
            return Err(
                "Allometric extraction requires 16–40 grid samples per axis and at most 384 edges"
                    .into(),
            );
        }
        let mut radii = vec![0.0f64; graph.nodes.len()];
        for &node in tree.ordered.iter().rev() {
            radii[node] = if tree.children[node].is_empty() {
                tip
            } else {
                tree.children[node]
                    .iter()
                    .map(|&child| radii[child].powf(alpha))
                    .sum::<f64>()
                    .powf(1.0 / alpha)
            };
        }
        let mut segments = Vec::with_capacity(graph.edges.len());
        for edge in &graph.edges {
            let [a, b] = edge.nodes.map(|v| v as usize);
            let start = graph.nodes[a];
            let end = graph.nodes[b];
            let axis = sub(end, start);
            let length = norm(axis);
            if length <= (radii[a] - radii[b]).abs() {
                return Err("Branch segment is too short for its allometric taper".into());
            }
            segments.push((
                start,
                end,
                scale(axis, 1.0 / length),
                length,
                radii[a],
                radii[b],
            ));
        }
        let (mut lower, mut upper) = point_bounds(&graph.nodes)?;
        let padding = 2.0 * radii.iter().copied().fold(0.0, f64::max) + 2.0 * blend;
        for axis in 0..3 {
            lower[axis] -= padding;
            upper[axis] += padding;
        }
        let spacing = scale(sub(upper, lower), 1.0 / (resolution - 1) as f64);
        let samples = resolution.pow(3);
        let cells = (resolution - 1).pow(3);
        self.charge(
            samples * segments.len() * 30 + cells * 48,
            cells * 920 + samples * 16,
        )?;
        let mut grid = Vec::with_capacity(samples);
        let mut field = Vec::with_capacity(samples);
        for z in 0..resolution {
            for y in 0..resolution {
                for x in 0..resolution {
                    let p = add(
                        lower,
                        [
                            spacing[0] * x as f64,
                            spacing[1] * y as f64,
                            spacing[2] * z as f64,
                        ],
                    );
                    let d = segments.iter().fold(
                        f64::INFINITY,
                        |current, &(a, b, axis, len, r_a, r_b)| {
                            let dist = tapered_capsule(p, a, b, axis, len, r_a, r_b);
                            if !current.is_finite() {
                                return dist;
                            }
                            let excess = (blend - (dist - current).abs()).max(0.0);
                            current.min(dist) - excess * excess / (4.0 * blend)
                        },
                    );
                    let d = f64::from(d as f32);
                    if !d.is_finite()
                        || (d <= 0.0
                            && [x, y, z].into_iter().any(|n| n == 0 || n + 1 == resolution))
                    {
                        return Err(
                            "Allometric field is non-finite or reaches its padded boundary".into(),
                        );
                    }
                    field.push(d as f32);
                    grid.push(d);
                }
            }
        }
        let surface = extract_closed(&grid, resolution, lower, spacing)?;
        let mesh = self.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(surface)))?;
        let field = self.admit_artifact(TypedArtifact::FieldLattice(Arc::new(
            FieldLattice::DenseF32 {
                axes: vec![resolution as u32; 3],
                samples: field,
            },
        )))?;
        let report = self.encode(
            "json",
            serde_json::to_vec(&serde_json::json!({
                "schema":"qualia-allometric-branch-field/1", "origin_m":lower,"spacing_m":spacing,
                "axis_order":"zyx", "node_radius_m":radii, "alpha":alpha,"blend_radius_m":blend,
            }))
            .map_err(|e| e.to_string())?,
        )?;
        Ok(Value::Record(Args::from([
            ("mesh".into(), mesh),
            ("field".into(), field),
            ("report".into(), report),
        ])))
    }
}
