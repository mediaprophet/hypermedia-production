//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod fspm_vascular_and_phyllotaxis;
mod hair_and_pelage_grooming;
mod invertebrate_and_ergonomic_10d;
mod sigml_sign_language_avatar;
mod topological_body_validation;

use std::{collections::BTreeMap, sync::Arc};
use qualia_core_db::{
    etalon_render::vegetation::{
        MAX_METAMERS, Metamer, MetamerOrgan, MetamerPlantGraph, NO_PARENT_METAMER, ThermalPhenology,
    },
    render::assets::{ImportedMesh, Mesh},
    specialized_libs::computational_geometry::{Point3, isosurface::marching_cubes},
};
use crate::{
    Args, AssetHost, TypedArtifact, Value,
    artifact::{AttributedMesh, BranchGraph10d},
    count, fields, integer, list, number, record, required, text,
};

pub(super) type Vec3 = [f64; 3];

pub(super) struct Tree {
    pub(super) children: Vec<Vec<usize>>,
    pub(super) parents: Vec<Option<usize>>,
    pub(super) ordered: Vec<usize>,
}

#[cfg(any())]
struct UnusedTree {
    children: Vec<Vec<usize>>,
    parents: Vec<Option<usize>>,
    ordered: Vec<usize>,
}

impl Tree {
    pub(super) fn read(graph: &BranchGraph10d) -> Result<Self, String> {
        let len = graph.nodes.len();
        if !(2..=8192).contains(&len) || graph.edges.is_empty() || graph.edges.len() >= len {
            return Err("Expected a bounded branching forest".into());
        }
        for &point in &graph.nodes {
            pack_position(point)?;
        }
        let mut children = vec![Vec::new(); len];
        let mut parents = vec![None; len];
        for edge in &graph.edges {
            let [a, b] = edge.nodes.map(|index| index as usize);
            if a >= len
                || b >= len
                || parents[b].is_some()
                || norm(sub(graph.nodes[a], graph.nodes[b])) <= 1e-8
            {
                return Err("Branch edge has invalid endpoints or a duplicate parent".into());
            }
            parents[b] = Some(a);
            children[a].push(b);
        }
        let mut ordered = Vec::with_capacity(len);
        let mut queue = parents
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.is_none().then_some(i))
            .collect::<Vec<_>>();
        if queue.iter().any(|&root| children[root].is_empty()) {
            return Err("Branch forest contains an isolated node".into());
        }
        while let Some(node) = queue.pop() {
            ordered.push(node);
            queue.extend(children[node].iter().rev().copied());
        }
        if ordered.len() != len {
            return Err("Branch graph contains a cycle".into());
        }
        Ok(Self {
            parents,
            children,
            ordered,
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct SurfacePatch {
    pub(super) weights: Vec3,
    pub(super) uv: [f64; 2],
    pub(super) origin: Vec3,
    pub(super) frame: [Vec3; 3],
}

#[cfg(any())]
struct UnusedPatch {
    weights: Vec3,
    uv: [f64; 2],
    origin: Vec3,
    frame: [Vec3; 3],
}


pub(super) fn absolute_iri(value: &str) -> bool {
    value.len() <= 512
        && value.split_once(':').is_some_and(|(scheme, rest)| {
            !scheme.is_empty()
                && !rest.is_empty()
                && scheme.starts_with(|ch: char| ch.is_ascii_alphabetic())
                && scheme
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
                && !rest.chars().any(|ch| ch.is_whitespace() || ch.is_control())
        })
}

pub(super) fn read_plant(args: &Args) -> Result<MetamerPlantGraph, String> {
    fields(
        args,
        &[
            "metamers",
            "accumulated_gdd",
            "carbon_pool_kg",
            "chilling_hours",
        ],
    )?;
    let rows = list(required(args, "metamers")?)?;
    if !(1..=MAX_METAMERS).contains(&rows.len()) {
        return Err("Invalid metamer count".into());
    }
    let mut plant = MetamerPlantGraph::new(ThermalPhenology {
        accumulated_gdd: bounded(args, "accumulated_gdd", 0.0, 0.0, 1e7)? as f32,
        chilling_hours: bounded(args, "chilling_hours", 600.0, 0.0, 1e7)? as f32,
        ..ThermalPhenology::default()
    });
    plant.count = rows.len();
    plant.carbon_pool_q_kg = bounded(args, "carbon_pool_kg", 0.05, 0.0, 1e5)? as f32;
    for (i, row) in rows.iter().enumerate() {
        let row = record(row)?;
        fields(
            row,
            &[
                "parent",
                "organ",
                "length_m",
                "mass_kg",
                "pitch_rad",
                "yaw_rad",
                "age_gdd",
                "retired_pipes",
            ],
        )?;
        let parent_idx = match row.get("parent") {
            Some(v) => {
                let parent = integer(v, "metamer parent")?;
                if parent >= i {
                    return Err("Metamer parent must precede its child".into());
                }
                parent as u16
            }
            None if i == 0 => NO_PARENT_METAMER,
            None => return Err("Only the first metamer may be the root".into()),
        };
        let organ = match text(required(row, "organ")?)? {
            "internode" => MetamerOrgan::InternodeOnly,
            "bud" => MetamerOrgan::VegetativeBud,
            "leaf" => MetamerOrgan::Leaf,
            "flower" => MetamerOrgan::Flower,
            "fruit" => MetamerOrgan::Fruit,
            "root_tip" => MetamerOrgan::RootTip,
            _ => return Err("Unknown metamer organ".into()),
        };
        plant.metamers[i] = Metamer {
            parent_idx,
            organ,
            length_m: bounded(row, "length_m", 0.1, 0.001, 20.0)? as f32,
            organ_mass_kg: bounded(row, "mass_kg", 0.01, 0.0, 1e6)? as f32,
            pitch_rad: bounded(row, "pitch_rad", 0.0, -1e3, 1e3)? as f32,
            yaw_rad: bounded(row, "yaw_rad", 0.0, -1e3, 1e3)? as f32,
            age_gdd: bounded(row, "age_gdd", 0.0, 0.0, 1e7)? as f32,
            retired_pipes: count(row, "retired_pipes", 0, 1_000_000)? as u32,
            ..Metamer::default()
        };
    }
    Ok(plant)
}

pub(super) fn plant_state(plant: &MetamerPlantGraph) -> Value {
    let metamers = plant.metamers[..plant.count]
        .iter()
        .map(|m| {
            let organ = match m.organ {
                MetamerOrgan::InternodeOnly => "internode",
                MetamerOrgan::VegetativeBud => "bud",
                MetamerOrgan::Leaf => "leaf",
                MetamerOrgan::Flower => "flower",
                MetamerOrgan::Fruit => "fruit",
                MetamerOrgan::RootTip => "root_tip",
            };
            let mut row = Args::from([
                ("organ".into(), Value::String(organ.into())),
                ("length_m".into(), Value::F64(m.length_m.into())),
                ("mass_kg".into(), Value::F64(m.organ_mass_kg.into())),
                ("pitch_rad".into(), Value::F64(m.pitch_rad.into())),
                ("yaw_rad".into(), Value::F64(m.yaw_rad.into())),
                ("age_gdd".into(), Value::F64(m.age_gdd.into())),
                ("retired_pipes".into(), Value::U64(m.retired_pipes.into())),
            ]);
            if m.parent_idx != NO_PARENT_METAMER {
                row.insert("parent".into(), Value::U64(m.parent_idx.into()));
            }
            Value::Record(row)
        })
        .collect();
    Value::Record(Args::from([
        ("metamers".into(), Value::List(metamers)),
        (
            "accumulated_gdd".into(),
            Value::F64(plant.phenology.accumulated_gdd.into()),
        ),
        (
            "chilling_hours".into(),
            Value::F64(plant.phenology.chilling_hours.into()),
        ),
        (
            "carbon_pool_kg".into(),
            Value::F64(plant.carbon_pool_q_kg.into()),
        ),
    ]))
}

pub(super) fn append_tube(
    positions: &mut Vec<[f32; 3]>,
    triangles: &mut Vec<[u32; 3]>,
    start: Vec3,
    end: Vec3,
    start_radius: f64,
    end_radius: f64,
    sides: u32,
) -> Result<(), String> {
    let axis = unit(sub(end, start)).ok_or("Degenerate procedural tube")?;
    let (u, v) = polar_frame(axis)?;
    let base = positions.len() as u32;
    for (p, radius) in [(start, start_radius), (end, end_radius)] {
        for index in 0..sides {
            let (s, c) = (std::f64::consts::TAU * f64::from(index) / f64::from(sides)).sin_cos();
            positions.push(pack_position(add(
                p,
                add(scale(u, c * radius), scale(v, s * radius)),
            ))?);
        }
    }
    let a_cap = positions.len() as u32;
    positions.push(pack_position(start)?);
    positions.push(pack_position(end)?);
    for index in 0..sides {
        let a = base + index;
        let b = base + (index + 1) % sides;
        triangles.extend([
            [a, b, a + sides],
            [b, b + sides, a + sides],
            [a_cap, b, a],
            [a_cap + 1, a + sides, b + sides],
        ]);
    }
    Ok(())
}

pub(super) fn branches(host: &AssetHost<'_>, value: &Value) -> Result<Arc<BranchGraph10d>, String> {
    match host.workspace.typed(value)? {
        TypedArtifact::BranchGraph10d(graph) => Ok(Arc::clone(graph)),
        _ => Err("Expected a branch_graph_10d handle".into()),
    }
}

pub(super) fn polar_frame(axis: Vec3) -> Result<(Vec3, Vec3), String> {
    let helper = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(helper, axis)).ok_or("Cannot construct branch frame")?;
    Ok((u, cross(axis, u)))
}

pub(super) fn rotate_x_to([x, y, z]: Vec3) -> [f64; 4] {
    if x >= 0.0 {
        let cos = (0.5 * (1.0 + x)).sqrt();
        return [cos, 0.0, -z / (2.0 * cos), y / (2.0 * cos)];
    }
    let perpendicular = y.hypot(z);
    if perpendicular == 0.0 {
        return [0.0, 0.0, 1.0, 0.0];
    }
    let sin = (0.5 * (1.0 - x)).sqrt();
    [
        perpendicular / (2.0 * sin),
        0.0,
        -sin * z / perpendicular,
        sin * y / perpendicular,
    ]
}

pub(super) fn tapered_capsule(p: Vec3, a: Vec3, b: Vec3, axis: Vec3, len: f64, r_a: f64, r_b: f64) -> f64 {
    let delta = sub(p, a);
    let axial = dot(delta, axis);
    let radial = norm(sub(delta, scale(axis, axial)));
    let slope = (r_a - r_b) / len;
    let lateral = (1.0 - slope * slope).sqrt();
    let where_on_hull = -slope * radial + lateral * axial;
    if where_on_hull < 0.0 {
        norm(delta) - r_a
    } else if where_on_hull > lateral * len {
        norm(sub(p, b)) - r_b
    } else {
        lateral * radial + slope * axial - r_a
    }
}

pub(super) fn point_bounds(points: &[Vec3]) -> Result<(Vec3, Vec3), String> {
    let first = *points.first().ok_or("Cannot bound an empty point set")?;
    let (mut lo, mut hi) = (first, first);
    for p in points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    Ok((lo, hi))
}

pub(super) fn extract_closed(
    grid: &[f64],
    resolution: usize,
    min: Vec3,
    step: Vec3,
) -> Result<AttributedMesh, String> {
    let cells = (resolution - 1).pow(3);
    let mut vertices = vec![Point3::new(0.0, 0.0, 0.0); cells * 30];
    let mut triangles = vec![[0; 3]; cells * 10];
    let (v, f) = marching_cubes(
        grid,
        resolution,
        resolution,
        resolution,
        step[0],
        step[1],
        step[2],
        min[0],
        min[1],
        min[2],
        0.0,
        &mut vertices,
        &mut triangles,
    )
    .map_err(|e| format!("Allometric isosurface: {e:?}"))?;
    if v == 0 || v > 200_000 || f == 0 || f > 400_000 {
        return Err("Allometric field did not yield a bounded nonempty mesh".into());
    }
    let mut remap = Vec::with_capacity(v);
    let mut positions = Vec::new();
    let mut keys = BTreeMap::new();
    for point in &vertices[..v] {
        // Native marching cubes emits a vertex for each triangle corner. Use
        // the lattice edge as its identity so neighbouring cells share vertices
        // even when reverse interpolation gives slightly different floats.
        let coordinate = sub([point.x, point.y, point.z], min);
        let mut edge_axis = None;
        let mut anchor = [0; 3];
        for i in 0..3 {
            let value = coordinate[i] / step[i];
            let nearest = value.round();
            let integral = (value - nearest).abs() <= 1e-7;
            if !integral && edge_axis.replace(i).is_some() {
                return Err("Marching-cubes vertex is not on a lattice edge".into());
            }
            let anchor_i = if integral { nearest } else { value.floor() };
            if !(0.0..resolution as f64).contains(&anchor_i)
                || (!integral && anchor_i + 1.0 >= resolution as f64)
            {
                return Err("Marching-cubes vertex is outside its lattice".into());
            }
            anchor[i] = anchor_i as usize;
        }
        let key = (anchor, edge_axis);
        let index = match keys.entry(key) {
            std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let mut xyz = add(min, std::array::from_fn(|i| anchor[i] as f64 * step[i]));
                if let Some(axis) = edge_axis {
                    let base = anchor[0] + anchor[1] * resolution + anchor[2] * resolution.pow(2);
                    let d0 = grid[base];
                    let d1 = grid[base + resolution.pow(axis as u32)];
                    let t = if (d1 - d0).abs() >= 1e-20 {
                        -d0 / (d1 - d0)
                    } else {
                        0.5
                    };
                    xyz[axis] += t.clamp(0.0, 1.0) * step[axis];
                }
                positions.push(pack_position(xyz)?);
                *entry.insert((positions.len() - 1) as u32)
            }
        };
        remap.push(index);
    }
    drop(vertices);
    drop(keys);
    triangles.truncate(f);
    let mut edges = BTreeMap::<[u32; 2], (usize, i32)>::new();
    for triangle in &mut triangles {
        *triangle = triangle.map(|i| remap[i as usize]);
        // The native lookup winds toward negative samples. These meshes use
        // counterclockwise faces when viewed from outside the filled field.
        triangle.swap(1, 2);
        let [a, b, c] = *triangle;
        let p = positions[a as usize].map(f64::from);
        let q = positions[b as usize].map(f64::from);
        let r = positions[c as usize].map(f64::from);
        if norm(cross(sub(q, p), sub(r, p))) == 0.0 {
            return Err("Isosurface contains a collapsed triangle".into());
        }
        for [i, j] in [[a, b], [b, c], [c, a]] {
            let entry = edges.entry([i.min(j), i.max(j)]).or_default();
            entry.0 += 1;
            entry.1 += if i < j { 1 } else { -1 };
        }
    }
    if edges
        .values()
        .any(|&(count, direction)| count != 2 || direction != 0)
    {
        return Err("Sampled allometric surface failed the oriented closed-edge check".into());
    }
    make_mesh(positions, triangles)
}

pub(super) fn make_mesh(positions: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>) -> Result<AttributedMesh, String> {
    let mut min = *positions.first().ok_or("No positions in procedural mesh")?;
    let mut max = min;
    for p in &positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    Ok(AttributedMesh {
        surface: ImportedMesh {
            mesh: Mesh {
                positions,
                triangles,
                min,
                max,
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
    })
}

pub(super) fn mesh(host: &AssetHost<'_>, value: &Value) -> Result<Arc<AttributedMesh>, String> {
    match host.workspace.typed(value)? {
        TypedArtifact::AttributedMesh(mesh) => Ok(Arc::clone(mesh)),
        _ => Err("Expected an attributed mesh handle".into()),
    }
}

pub(super) fn surface_patch(mesh: &AttributedMesh, face: usize, uv: [f64; 2]) -> Result<SurfacePatch, String> {
    let surface = &mesh.surface;
    let triangle = *surface.mesh.triangles.get(face).ok_or("Unknown UV face")?;
    let chart = surface
        .texture_coordinates_0
        .as_ref()
        .ok_or("Mesh has no UV chart")?;
    let mut coords = [[0.0; 2]; 3];
    let mut positions = [[0.0; 3]; 3];
    for (slot, vertex) in triangle.into_iter().enumerate() {
        coords[slot] = chart
            .get(vertex as usize)
            .ok_or("UV chart does not cover face vertex")?
            .map(f64::from);
        positions[slot] = surface
            .mesh
            .positions
            .get(vertex as usize)
            .ok_or("Face vertex out of bounds")?
            .map(f64::from);
    }
    let [a, b, c] = coords;
    let d = [b[0] - a[0], b[1] - a[1]];
    let e = [c[0] - a[0], c[1] - a[1]];
    let determinant: f64 = d[0] * e[1] - d[1] * e[0];
    if !determinant.is_finite() || determinant.abs() <= 1e-14 {
        return Err("UV chart triangle is degenerate".into());
    }
    let x = [uv[0] - a[0], uv[1] - a[1]];
    let b_weight = (x[0] * e[1] - x[1] * e[0]) / determinant;
    let c_weight = (d[0] * x[1] - d[1] * x[0]) / determinant;
    let w = [1.0 - b_weight - c_weight, b_weight, c_weight];
    if w.iter().any(|x| !(-1e-6..=1.0 + 1e-6).contains(x)) {
        return Err("Bound UV point lies outside its authored triangle".into());
    }
    let w = w.map(|x| x.max(0.0));
    let weights = scale(w, 1.0 / w.into_iter().sum::<f64>());
    let side = sub(positions[1], positions[0]);
    let other = sub(positions[2], positions[0]);
    let normal = unit(cross(side, other)).ok_or("Degenerate spatial face")?;
    let tangent = unit(scale(
        sub(scale(side, e[1]), scale(other, d[1])),
        1.0 / determinant,
    ))
    .ok_or("Degenerate UV tangent")?;
    let origin = positions
        .into_iter()
        .zip(weights)
        .fold([0.0; 3], |sum, (p, w)| add(sum, scale(p, w)));
    let uv = std::array::from_fn(|axis| {
        coords
            .into_iter()
            .zip(weights)
            .map(|(p, w)| p[axis] * w)
            .sum()
    });
    Ok(SurfacePatch {
        weights,
        uv,
        origin,
        frame: [tangent, cross(normal, tangent), normal],
    })
}

pub(super) fn resample_by_length(points: &[Vec3], samples: usize) -> Result<Vec<Vec3>, String> {
    let mut lengths = vec![0.0f64];
    for pair in points.windows(2) {
        let length = norm(sub(pair[1], pair[0]));
        if !(1e-9..=10.0).contains(&length) {
            return Err("Guide segment length outside admitted range".into());
        }
        lengths.push(lengths[lengths.len() - 1] + length);
    }
    let total = lengths[lengths.len() - 1];
    let mut output = Vec::with_capacity(samples);
    let mut edge = 0;
    for i in 0..samples {
        let distance = total * i as f64 / (samples - 1) as f64;
        while edge + 2 < lengths.len() && lengths[edge + 1] < distance {
            edge += 1;
        }
        let t = ((distance - lengths[edge]) / (lengths[edge + 1] - lengths[edge])).clamp(0.0, 1.0);
        output.push(add(
            points[edge],
            scale(sub(points[edge + 1], points[edge]), t),
        ));
    }
    Ok(output)
}

pub(super) fn bounded(args: &Args, key: &str, default: f64, lo: f64, hi: f64) -> Result<f64, String> {
    let x = number(args, key, default)?;
    if (lo..=hi).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{key} outside [{lo}, {hi}]"))
    }
}

pub(super) fn pack_position(p: Vec3) -> Result<[f32; 3], String> {
    if p.iter().all(|x| x.is_finite() && x.abs() <= 1e6) {
        Ok(p.map(|x| x as f32))
    } else {
        Err("Procedural position exceeds the coordinate envelope".into())
    }
}

pub(super) fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}
pub(super) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub(super) fn scale(a: Vec3, k: f64) -> Vec3 {
    a.map(|x| x * k)
}
pub(super) fn dot(a: Vec3, b: Vec3) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
pub(super) fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}
pub(super) fn unit(a: Vec3) -> Option<Vec3> {
    let len = norm(a);
    (len.is_finite() && len > 1e-12).then(|| scale(a, 1.0 / len))
}
pub(super) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
