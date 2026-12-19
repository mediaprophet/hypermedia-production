//! Explicit admission for edits whose geometry kernels do not transport surface attributes,
//! plus deterministic composable geometric face/edge selector algebra (`normal_dir`, `top_rim`,
//! `bottom_rim`, `vertical_edges`, `convex_crease`, `concave_fillet`, `bbox_band`, `& | !`).
use super::*;
use std::collections::BTreeSet;

pub(crate) fn edits_geometry(id: &str) -> bool {
    matches!(
        id,
        "hypermedia.manifold.boolean_3d"
            | "hypermedia.manifold.simplify"
            | "hypermedia.manifold.radial_euler"
            | "hypermedia.manifold.bevel"
            | "hypermedia.manifold.inset"
            | "hypermedia.manifold.solidify"
            | "hypermedia.manifold.bisect_plane"
            | "hypermedia.manifold.subdivide_catmull_clark"
            | "hypermedia.manifold.evaluate_field"
            | "hypermedia.manifold.realize_instances"
            | "hypermedia.manifold.mesh_to_sdf_brick"
            | "hypermedia.manifold.sweep_assembly_profile"
            | "hypermedia.surface.unwrap_slim"
    )
}

impl AssetHost<'_> {
    pub(crate) fn prepare_geometry_edit(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Result<Option<Args>, String> {
        if !edits_geometry(id) {
            return Ok(None);
        }
        let policy = args
            .get("attribute_policy")
            .map(text)
            .transpose()?
            .unwrap_or("preserve");
        if !matches!(policy, "preserve" | "discard") {
            return Err("attribute_policy must be preserve or discard".into());
        }
        let mut stack: Vec<&Value> = args.values().collect();
        let mut visited = 0usize;
        let mut attributed = false;
        while let Some(value) = stack.pop() {
            visited += 1;
            if visited > 100_000 {
                return Err("Geometry edit argument traversal exceeds budget".into());
            }
            match value {
                Value::Record(rec) => {
                    if rec.get("type").and_then(|v| text(v).ok()) == Some("mesh")
                        && rec.contains_key("handle")
                    {
                        self.workspace.get(value)?;
                        let index = integer(required(rec, "handle")?, "handle")?;
                        if let Some(Some(source)) = self.workspace.imported.get(index) {
                            // Untextured atlas remapping and per-part material-preserving simplify
                            // transport material/submesh assignments cleanly.
                            let unwrap_preserves = id == "hypermedia.surface.unwrap_slim"
                                && source.texture_dependencies.is_empty();
                            let simplify_preserves = id == "hypermedia.manifold.simplify"
                                && source.texture_dependencies.is_empty()
                                && source.texture_coordinates_0.is_none();
                            if !unwrap_preserves && !simplify_preserves {
                                attributed = true;
                            }
                        }
                    } else {
                        stack.extend(rec.values());
                    }
                }
                Value::List(values) => stack.extend(values),
                _ => {}
            }
        }
        if attributed && policy == "preserve" {
            return Err(format!("{id} cannot preserve this mesh's surface attributes with its current geometry-only kernel. Keep the imported asset for compilation, or explicitly set attribute_policy=discard on a new geometry revision and rebind/bake its surface afterwards. The source handle is unchanged."));
        }
        if !args.contains_key("attribute_policy") {
            return Ok(None);
        }
        let mut prepared = Args::new();
        for (key, value) in args {
            if key == "attribute_policy" {
                continue;
            }
            prepared.insert(
                key.clone(),
                if policy == "discard" {
                    self.geometry_only_copy(value, 0)?
                } else {
                    value.clone()
                },
            );
        }
        Ok(Some(prepared))
    }

    fn geometry_only_copy(&mut self, value: &Value, depth: usize) -> Result<Value, String> {
        if depth > 32 {
            return Err("Geometry edit nesting exceeds 32 levels".into());
        }
        match value {
            Value::Record(rec) => {
                if rec.get("type").and_then(|v| text(v).ok()) == Some("mesh")
                    && rec.contains_key("handle")
                {
                    let index = integer(required(rec, "handle")?, "handle")?;
                    if self.workspace.imported.get(index).is_some_and(Option::is_some) {
                        let Artifact::Mesh(mesh) = self.workspace.get(value)? else {
                            return Err("Expected mesh".into());
                        };
                        return self.workspace.insert(Artifact::Mesh(mesh.clone()), self.limits);
                    }
                    return Ok(value.clone());
                }
                let mut copy = BTreeMap::new();
                for (key, item) in rec {
                    copy.insert(key.clone(), self.geometry_only_copy(item, depth + 1)?);
                }
                Ok(Value::Record(copy))
            }
            Value::List(values) => values
                .iter()
                .map(|v| self.geometry_only_copy(v, depth + 1))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::List),
            _ => Ok(value.clone()),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Composable Geometric Face / Edge Selector Algebra
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GeomSelector {
    All,
    NormalDir {
        dir: [f32; 3],
        min_dot: f32,
    },
    TopRim {
        tol: Option<f32>,
    },
    BottomRim {
        tol: Option<f32>,
    },
    VerticalEdges {
        axis: [f32; 3],
        min_abs_dot: f32,
    },
    ConvexCrease {
        min_angle_rad: f32,
    },
    ConcaveFillet {
        min_angle_rad: f32,
    },
    BboxBand {
        axis: usize,
        min_t: f32,
        max_t: f32,
        world: bool,
    },
    And(Box<GeomSelector>, Box<GeomSelector>),
    Or(Box<GeomSelector>, Box<GeomSelector>),
    Not(Box<GeomSelector>),
}

#[derive(Clone, Debug)]
pub(crate) struct SelectorEdge {
    pub v0: usize,
    pub v1: usize,
    /// `(face_idx, forward_v0_to_v1)` where `forward_v0_to_v1 == true` means face half-edge is `v0 -> v1`.
    pub faces: Vec<(usize, bool)>,
}

pub(crate) struct SelectorMesh<'a> {
    pub positions: &'a [[f32; 3]],
    pub face_normals: &'a [[f32; 3]],
    pub face_centroids: &'a [[f32; 3]],
    pub edges: &'a [SelectorEdge],
    pub bbox_min: [f32; 3],
    pub bbox_max: [f32; 3],
}

#[inline]
fn s_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn s_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn s_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn s_normalize(v: [f32; 3]) -> Option<[f32; 3]> {
    let l2 = s_dot(v, v);
    if l2 > 1e-16 && l2.is_finite() {
        let inv = 1.0 / l2.sqrt();
        Some([v[0] * inv, v[1] * inv, v[2] * inv])
    } else {
        None
    }
}

/// Signed dihedral angle in `[-PI, PI]`: positive = convex outward fold, negative = concave groove.
/// Returns `None` for non-2-manifold edges or degenerate zero-length edges.
pub(crate) fn edge_signed_dihedral_rad(
    positions: &[[f32; 3]],
    face_normals: &[[f32; 3]],
    edge: &SelectorEdge,
) -> Option<f32> {
    if edge.faces.len() != 2 {
        return None;
    }
    let (f0, fwd0) = edge.faces[0];
    let (f1, fwd1) = edge.faces[1];
    if f0 == f1 || fwd0 == fwd1 {
        return None;
    }
    let n0 = *face_normals.get(f0)?;
    let n1 = *face_normals.get(f1)?;
    let e_dir = if fwd0 {
        s_sub(positions[edge.v1], positions[edge.v0])
    } else {
        s_sub(positions[edge.v0], positions[edge.v1])
    };
    let e_unit = s_normalize(e_dir)?;
    let sin_term = s_dot(s_cross(n0, n1), e_unit);
    let cos_term = s_dot(n0, n1).clamp(-1.0, 1.0);
    Some(sin_term.atan2(cos_term))
}

fn edge_is_non_coplanar_feature(
    positions: &[[f32; 3]],
    face_normals: &[[f32; 3]],
    edge: &SelectorEdge,
) -> bool {
    if edge.faces.len() == 1 {
        return true;
    }
    if edge.faces.len() > 2 {
        return true;
    }
    let f0 = edge.faces[0].0;
    let f1 = edge.faces[1].0;
    s_dot(face_normals[f0], face_normals[f1]) < 0.999 && positions.len() > edge.v1
}

impl GeomSelector {
    pub(crate) fn eval_edges(&self, m: &SelectorMesh<'_>) -> Vec<bool> {
        let ne = m.edges.len();
        let mut out = vec![false; ne];
        match self {
            GeomSelector::All => out.fill(true),
            GeomSelector::NormalDir { dir, min_dot } => {
                for (i, e) in m.edges.iter().enumerate() {
                    out[i] = e
                        .faces
                        .iter()
                        .any(|&(fi, _)| s_dot(m.face_normals[fi], *dir) >= *min_dot);
                }
            }
            GeomSelector::TopRim { tol } => {
                let extent = (m.bbox_max[2] - m.bbox_min[2]).abs().max(1e-3);
                let t = tol.unwrap_or((0.02 * extent).max(1e-4));
                for (i, e) in m.edges.iter().enumerate() {
                    if !edge_is_non_coplanar_feature(m.positions, m.face_normals, e) {
                        continue;
                    }
                    let p0 = m.positions[e.v0];
                    let p1 = m.positions[e.v1];
                    if (m.bbox_max[2] - p0[2]).abs() <= t && (m.bbox_max[2] - p1[2]).abs() <= t {
                        out[i] = true;
                    }
                }
            }
            GeomSelector::BottomRim { tol } => {
                let extent = (m.bbox_max[2] - m.bbox_min[2]).abs().max(1e-3);
                let t = tol.unwrap_or((0.02 * extent).max(1e-4));
                for (i, e) in m.edges.iter().enumerate() {
                    if !edge_is_non_coplanar_feature(m.positions, m.face_normals, e) {
                        continue;
                    }
                    let p0 = m.positions[e.v0];
                    let p1 = m.positions[e.v1];
                    if (p0[2] - m.bbox_min[2]).abs() <= t && (p1[2] - m.bbox_min[2]).abs() <= t {
                        out[i] = true;
                    }
                }
            }
            GeomSelector::VerticalEdges { axis, min_abs_dot } => {
                for (i, e) in m.edges.iter().enumerate() {
                    if let Some(dir) = s_normalize(s_sub(m.positions[e.v1], m.positions[e.v0])) {
                        if s_dot(dir, *axis).abs() >= *min_abs_dot {
                            out[i] = true;
                        }
                    }
                }
            }
            GeomSelector::ConvexCrease { min_angle_rad } => {
                for (i, e) in m.edges.iter().enumerate() {
                    if let Some(ang) = edge_signed_dihedral_rad(m.positions, m.face_normals, e) {
                        if ang >= *min_angle_rad {
                            out[i] = true;
                        }
                    }
                }
            }
            GeomSelector::ConcaveFillet { min_angle_rad } => {
                for (i, e) in m.edges.iter().enumerate() {
                    if let Some(ang) = edge_signed_dihedral_rad(m.positions, m.face_normals, e) {
                        if ang <= -*min_angle_rad {
                            out[i] = true;
                        }
                    }
                }
            }
            GeomSelector::BboxBand {
                axis,
                min_t,
                max_t,
                world,
            } => {
                let ax = (*axis).min(2);
                let lo = m.bbox_min[ax];
                let span = (m.bbox_max[ax] - lo).abs().max(1e-6);
                for (i, e) in m.edges.iter().enumerate() {
                    let mid = 0.5 * (m.positions[e.v0][ax] + m.positions[e.v1][ax]);
                    let val = if *world { mid } else { (mid - lo) / span };
                    if val >= *min_t - 1e-5 && val <= *max_t + 1e-5 {
                        out[i] = true;
                    }
                }
            }
            GeomSelector::And(lhs, rhs) => {
                let a = lhs.eval_edges(m);
                let b = rhs.eval_edges(m);
                for i in 0..ne {
                    out[i] = a[i] && b[i];
                }
            }
            GeomSelector::Or(lhs, rhs) => {
                let a = lhs.eval_edges(m);
                let b = rhs.eval_edges(m);
                for i in 0..ne {
                    out[i] = a[i] || b[i];
                }
            }
            GeomSelector::Not(inner) => {
                let a = inner.eval_edges(m);
                for i in 0..ne {
                    out[i] = !a[i];
                }
            }
        }
        out
    }

    pub(crate) fn eval_faces(&self, m: &SelectorMesh<'_>) -> Vec<bool> {
        let nf = m.face_normals.len();
        let mut out = vec![false; nf];
        match self {
            GeomSelector::All => out.fill(true),
            GeomSelector::NormalDir { dir, min_dot } => {
                for i in 0..nf {
                    out[i] = s_dot(m.face_normals[i], *dir) >= *min_dot;
                }
            }
            GeomSelector::TopRim { .. } => {
                let edge_mask = self.eval_edges(m);
                let mut touched: BTreeSet<usize> = BTreeSet::new();
                for (ei, e) in m.edges.iter().enumerate() {
                    if edge_mask[ei] {
                        for &(fi, _) in &e.faces {
                            touched.insert(fi);
                        }
                    }
                }
                let extent = (m.bbox_max[2] - m.bbox_min[2]).abs().max(1e-3);
                for fi in 0..nf {
                    if (m.face_normals[fi][2] > 0.7
                        && (m.bbox_max[2] - m.face_centroids[fi][2]).abs() <= 0.02 * extent + 1e-4)
                        || (touched.contains(&fi) && m.face_normals[fi][2] > 0.7)
                    {
                        out[fi] = true;
                    }
                }
                if out.iter().all(|&b| !b) {
                    for fi in touched {
                        out[fi] = true;
                    }
                }
            }
            GeomSelector::BottomRim { .. } => {
                let edge_mask = self.eval_edges(m);
                let mut touched: BTreeSet<usize> = BTreeSet::new();
                for (ei, e) in m.edges.iter().enumerate() {
                    if edge_mask[ei] {
                        for &(fi, _) in &e.faces {
                            touched.insert(fi);
                        }
                    }
                }
                let extent = (m.bbox_max[2] - m.bbox_min[2]).abs().max(1e-3);
                for fi in 0..nf {
                    if (m.face_normals[fi][2] < -0.7
                        && (m.face_centroids[fi][2] - m.bbox_min[2]).abs() <= 0.02 * extent + 1e-4)
                        || (touched.contains(&fi) && m.face_normals[fi][2] < -0.7)
                    {
                        out[fi] = true;
                    }
                }
                if out.iter().all(|&b| !b) {
                    for fi in touched {
                        out[fi] = true;
                    }
                }
            }
            GeomSelector::VerticalEdges { axis, min_abs_dot } => {
                // Faces parallel to vertical axis (horizontal normal component).
                let horiz_min = (1.0 - min_abs_dot * min_abs_dot).max(0.0).sqrt().max(0.25);
                for fi in 0..nf {
                    if s_dot(m.face_normals[fi], *axis).abs() <= horiz_min {
                        out[fi] = true;
                    }
                }
            }
            GeomSelector::ConvexCrease { .. } | GeomSelector::ConcaveFillet { .. } => {
                let edge_mask = self.eval_edges(m);
                for (ei, e) in m.edges.iter().enumerate() {
                    if edge_mask[ei] {
                        for &(fi, _) in &e.faces {
                            if fi < nf {
                                out[fi] = true;
                            }
                        }
                    }
                }
            }
            GeomSelector::BboxBand {
                axis,
                min_t,
                max_t,
                world,
            } => {
                let ax = (*axis).min(2);
                let lo = m.bbox_min[ax];
                let span = (m.bbox_max[ax] - lo).abs().max(1e-6);
                for fi in 0..nf {
                    let c = m.face_centroids[fi][ax];
                    let val = if *world { c } else { (c - lo) / span };
                    if val >= *min_t - 1e-5 && val <= *max_t + 1e-5 {
                        out[fi] = true;
                    }
                }
            }
            GeomSelector::And(lhs, rhs) => {
                let a = lhs.eval_faces(m);
                let b = rhs.eval_faces(m);
                for i in 0..nf {
                    out[i] = a[i] && b[i];
                }
            }
            GeomSelector::Or(lhs, rhs) => {
                let a = lhs.eval_faces(m);
                let b = rhs.eval_faces(m);
                for i in 0..nf {
                    out[i] = a[i] || b[i];
                }
            }
            GeomSelector::Not(inner) => {
                let a = inner.eval_faces(m);
                for i in 0..nf {
                    out[i] = !a[i];
                }
            }
        }
        out
    }
}

pub(crate) fn parse_geom_selector(val: &Value) -> Result<GeomSelector, String> {
    parse_geom_selector_depth(val, 0)
}

fn parse_geom_selector_depth(val: &Value, depth: usize) -> Result<GeomSelector, String> {
    if depth > 32 {
        return Err("Selector nesting exceeds 32 levels".into());
    }
    match val {
        Value::String(s) => parse_selector_expr(s),
        Value::Record(rec) => {
            let kind = text(required(rec, "kind")?)?;
            match kind {
                "all" => Ok(GeomSelector::All),
                "normal_dir" => {
                    let dir = vector::<3>(required(rec, "dir")?)?;
                    let dir_n = s_normalize([dir[0] as f32, dir[1] as f32, dir[2] as f32])
                        .ok_or_else(|| "normal_dir dir must be non-zero".to_string())?;
                    let min_dot = if let Some(ang) = rec.get("angle_deg") {
                        let deg = number(&BTreeMap::from([("v".into(), ang.clone())]), "v", 45.0)?;
                        (deg.to_radians().cos()) as f32
                    } else {
                        let md = rec
                            .get("min_dot")
                            .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 0.7071))
                            .transpose()?
                            .unwrap_or(0.7071);
                        md.clamp(-1.0, 1.0) as f32
                    };
                    Ok(GeomSelector::NormalDir {
                        dir: dir_n,
                        min_dot,
                    })
                }
                "top_rim" => {
                    let tol = rec
                        .get("tol")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 0.01))
                        .transpose()?
                        .map(|t| (t as f32).max(1e-5));
                    Ok(GeomSelector::TopRim { tol })
                }
                "bottom_rim" => {
                    let tol = rec
                        .get("tol")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 0.01))
                        .transpose()?
                        .map(|t| (t as f32).max(1e-5));
                    Ok(GeomSelector::BottomRim { tol })
                }
                "vertical_edges" => {
                    let axis = if let Some(av) = rec.get("axis") {
                        let v = vector::<3>(av)?;
                        s_normalize([v[0] as f32, v[1] as f32, v[2] as f32])
                            .ok_or_else(|| "vertical_edges axis must be non-zero".to_string())?
                    } else {
                        [0.0, 0.0, 1.0]
                    };
                    let min_abs_dot = rec
                        .get("min_abs_dot")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 0.9))
                        .transpose()?
                        .unwrap_or(0.9)
                        .clamp(0.0, 1.0) as f32;
                    Ok(GeomSelector::VerticalEdges { axis, min_abs_dot })
                }
                "convex_crease" => {
                    let deg = rec
                        .get("min_angle_deg")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 5.0))
                        .transpose()?
                        .unwrap_or(5.0);
                    Ok(GeomSelector::ConvexCrease {
                        min_angle_rad: (deg.clamp(0.1, 179.0) as f32).to_radians(),
                    })
                }
                "concave_fillet" => {
                    let deg = rec
                        .get("min_angle_deg")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 5.0))
                        .transpose()?
                        .unwrap_or(5.0);
                    Ok(GeomSelector::ConcaveFillet {
                        min_angle_rad: (deg.clamp(0.1, 179.0) as f32).to_radians(),
                    })
                }
                "bbox_band" => {
                    let axis = match rec.get("axis").and_then(|v| text(v).ok()) {
                        Some("x") | Some("X") => 0,
                        Some("y") | Some("Y") => 1,
                        Some("z") | Some("Z") | None => 2,
                        Some(other) => return Err(format!("Unknown bbox_band axis: {other}")),
                    };
                    let min_t = rec
                        .get("min")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 0.0))
                        .transpose()?
                        .unwrap_or(0.0) as f32;
                    let max_t = rec
                        .get("max")
                        .map(|v| number(&BTreeMap::from([("v".into(), v.clone())]), "v", 1.0))
                        .transpose()?
                        .unwrap_or(1.0) as f32;
                    let world = boolean(rec, "world", false)?;
                    Ok(GeomSelector::BboxBand {
                        axis,
                        min_t: min_t.min(max_t),
                        max_t: min_t.max(max_t),
                        world,
                    })
                }
                "and" => {
                    let lhs = parse_geom_selector_depth(required(rec, "lhs")?, depth + 1)?;
                    let rhs = parse_geom_selector_depth(required(rec, "rhs")?, depth + 1)?;
                    Ok(GeomSelector::And(Box::new(lhs), Box::new(rhs)))
                }
                "or" => {
                    let lhs = parse_geom_selector_depth(required(rec, "lhs")?, depth + 1)?;
                    let rhs = parse_geom_selector_depth(required(rec, "rhs")?, depth + 1)?;
                    Ok(GeomSelector::Or(Box::new(lhs), Box::new(rhs)))
                }
                "not" => {
                    let inner = parse_geom_selector_depth(required(rec, "inner")?, depth + 1)?;
                    Ok(GeomSelector::Not(Box::new(inner)))
                }
                _ => Err(format!("Unknown selector kind: {kind}")),
            }
        }
        _ => Err("selector must be a selector expression string or selector record".into()),
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    And,
    Or,
    Not,
    LParen,
    RParen,
    Comma,
    Eq,
}

fn tokenize_selector(input: &str) -> Result<Vec<Tok>, String> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut toks = Vec::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '&' => {
                toks.push(Tok::And);
                i += if i + 1 < bytes.len() && bytes[i + 1] == b'&' { 2 } else { 1 };
            }
            '|' => {
                toks.push(Tok::Or);
                i += if i + 1 < bytes.len() && bytes[i + 1] == b'|' { 2 } else { 1 };
            }
            '!' => {
                toks.push(Tok::Not);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                toks.push(Tok::Comma);
                i += 1;
            }
            '=' => {
                toks.push(Tok::Eq);
                i += 1;
            }
            '+' | '-' | '0'..='9' => {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_digit() || matches!(ch, '.' | 'e' | 'E' | '+' | '-') {
                        if matches!(ch, '+' | '-')
                            && !matches!(bytes[i - 1], b'e' | b'E')
                        {
                            break;
                        }
                        i += 1;
                    } else {
                        break;
                    }
                }
                let n: f64 = input[start..i]
                    .parse()
                    .map_err(|_| format!("Invalid number in selector: {}", &input[start..i]))?;
                toks.push(Tok::Num(n));
            }
            'a'..='z' | 'A'..='Z' | '_' | '*' => {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '+' | '-') {
                        i += 1;
                    } else {
                        break;
                    }
                }
                let id = input[start..i].to_ascii_lowercase();
                toks.push(match id.as_str() {
                    "and" => Tok::And,
                    "or" => Tok::Or,
                    "not" => Tok::Not,
                    _ => Tok::Ident(id),
                });
            }
            other => return Err(format!("Unexpected character '{other}' in selector expression")),
        }
    }
    Ok(toks)
}

struct SelParser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl SelParser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<&Tok> {
        let t = self.toks.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn parse_or(&mut self, depth: usize) -> Result<GeomSelector, String> {
        if depth > 64 {
            return Err("Selector expression exceeds nesting depth".into());
        }
        let mut lhs = self.parse_and(depth + 1)?;
        while matches!(self.peek(), Some(Tok::Or)) {
            self.next();
            let rhs = self.parse_and(depth + 1)?;
            lhs = GeomSelector::Or(Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_and(&mut self, depth: usize) -> Result<GeomSelector, String> {
        let mut lhs = self.parse_unary(depth + 1)?;
        while matches!(self.peek(), Some(Tok::And)) {
            self.next();
            let rhs = self.parse_unary(depth + 1)?;
            lhs = GeomSelector::And(Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_unary(&mut self, depth: usize) -> Result<GeomSelector, String> {
        if depth > 64 {
            return Err("Selector expression exceeds nesting depth".into());
        }
        if matches!(self.peek(), Some(Tok::Not)) {
            self.next();
            let inner = self.parse_unary(depth + 1)?;
            return Ok(GeomSelector::Not(Box::new(inner)));
        }
        if matches!(self.peek(), Some(Tok::LParen)) {
            self.next();
            let inner = self.parse_or(depth + 1)?;
            if !matches!(self.next(), Some(Tok::RParen)) {
                return Err("Expected ')' in selector expression".into());
            }
            return Ok(inner);
        }
        self.parse_atom()
    }
    fn parse_call_args(&mut self) -> Result<Vec<(Option<String>, Tok)>, String> {
        if !matches!(self.peek(), Some(Tok::LParen)) {
            return Ok(Vec::new());
        }
        self.next();
        let mut args = Vec::new();
        if matches!(self.peek(), Some(Tok::RParen)) {
            self.next();
            return Ok(args);
        }
        loop {
            if let (Some(Tok::Ident(name)), Some(Tok::Eq)) =
                (self.toks.get(self.pos), self.toks.get(self.pos + 1))
            {
                let key = name.clone();
                self.pos += 2;
                let val = self
                    .next()
                    .ok_or_else(|| "Expected value after '=' in selector".to_string())?
                    .clone();
                args.push((Some(key), val));
            } else {
                let val = self
                    .next()
                    .ok_or_else(|| "Unexpected end of selector arguments".to_string())?
                    .clone();
                args.push((None, val));
            }
            match self.peek() {
                Some(Tok::Comma) => {
                    self.next();
                }
                Some(Tok::RParen) => {
                    self.next();
                    break;
                }
                _ => return Err("Expected ',' or ')' in selector call".into()),
            }
        }
        Ok(args)
    }
    fn parse_atom(&mut self) -> Result<GeomSelector, String> {
        let name = match self.next().cloned() {
            Some(Tok::Ident(s)) => s,
            other => return Err(format!("Expected selector predicate, got {other:?}")),
        };
        let args = self.parse_call_args()?;
        let as_f64 = |tok: &Tok| -> Result<f64, String> {
            match tok {
                Tok::Num(n) => Ok(*n),
                _ => Err("Expected numeric argument in selector".into()),
            }
        };
        match name.as_str() {
            "all" | "*" => Ok(GeomSelector::All),
            "top_rim" => {
                let tol = args.first().map(|(_, t)| as_f64(t)).transpose()?.map(|v| (v as f32).max(1e-5));
                Ok(GeomSelector::TopRim { tol })
            }
            "bottom_rim" => {
                let tol = args.first().map(|(_, t)| as_f64(t)).transpose()?.map(|v| (v as f32).max(1e-5));
                Ok(GeomSelector::BottomRim { tol })
            }
            "vertical_edges" | "vertical" => {
                let min_abs_dot = args
                    .first()
                    .map(|(_, t)| as_f64(t))
                    .transpose()?
                    .unwrap_or(0.9)
                    .clamp(0.0, 1.0) as f32;
                Ok(GeomSelector::VerticalEdges {
                    axis: [0.0, 0.0, 1.0],
                    min_abs_dot,
                })
            }
            "convex_crease" => {
                let deg = args
                    .first()
                    .map(|(_, t)| as_f64(t))
                    .transpose()?
                    .unwrap_or(5.0);
                Ok(GeomSelector::ConvexCrease {
                    min_angle_rad: (deg.clamp(0.1, 179.0) as f32).to_radians(),
                })
            }
            "concave_fillet" => {
                let deg = args
                    .first()
                    .map(|(_, t)| as_f64(t))
                    .transpose()?
                    .unwrap_or(5.0);
                Ok(GeomSelector::ConcaveFillet {
                    min_angle_rad: (deg.clamp(0.1, 179.0) as f32).to_radians(),
                })
            }
            "normal_dir" => {
                // Support shorthand normal_dir(+z) / normal_dir(x,y,z[, threshold])
                if args.len() == 1 {
                    if let Tok::Ident(ax) = &args[0].1 {
                        let dir = match ax.as_str() {
                            "+x" | "x" => [1.0, 0.0, 0.0],
                            "-x" => [-1.0, 0.0, 0.0],
                            "+y" | "y" => [0.0, 1.0, 0.0],
                            "-y" => [0.0, -1.0, 0.0],
                            "+z" | "z" => [0.0, 0.0, 1.0],
                            "-z" => [0.0, 0.0, -1.0],
                            _ => return Err(format!("Unknown normal_dir axis '{ax}'")),
                        };
                        return Ok(GeomSelector::NormalDir {
                            dir,
                            min_dot: 0.7071,
                        });
                    }
                }
                if args.len() < 3 {
                    return Err("normal_dir requires (nx, ny, nz [, min_dot_or_angle_deg])".into());
                }
                let nx = as_f64(&args[0].1)? as f32;
                let ny = as_f64(&args[1].1)? as f32;
                let nz = as_f64(&args[2].1)? as f32;
                let dir = s_normalize([nx, ny, nz])
                    .ok_or_else(|| "normal_dir vector must be non-zero".to_string())?;
                let min_dot = if let Some((k, t)) = args.get(3) {
                    let v = as_f64(t)?;
                    match k.as_deref() {
                        Some("angle_deg") => (v.to_radians().cos()) as f32,
                        Some("min_dot") => v.clamp(-1.0, 1.0) as f32,
                        _ if v.abs() <= 1.0 => v.clamp(-1.0, 1.0) as f32,
                        _ => (v.to_radians().cos()) as f32,
                    }
                } else {
                    0.7071
                };
                Ok(GeomSelector::NormalDir { dir, min_dot })
            }
            "bbox_band" => {
                // Accepts bbox_band(min, max) [default Z], bbox_band(z, min, max), or bbox_band(z, min, max, world=1)
                let (axis, min_t, max_t) = match args.first() {
                    Some((_, Tok::Ident(ax))) => {
                        let ax_i = match ax.as_str() {
                            "x" => 0,
                            "y" => 1,
                            "z" => 2,
                            _ => return Err(format!("Unknown bbox_band axis '{ax}'")),
                        };
                        if args.len() < 3 {
                            return Err("bbox_band(axis, min, max) requires 3 arguments".into());
                        }
                        (ax_i, as_f64(&args[1].1)? as f32, as_f64(&args[2].1)? as f32)
                    }
                    Some(_) if args.len() >= 2 => {
                        (2, as_f64(&args[0].1)? as f32, as_f64(&args[1].1)? as f32)
                    }
                    _ => return Err("bbox_band requires (min, max) or (axis, min, max)".into()),
                };
                let world = args.iter().any(|(k, v)| {
                    matches!(k.as_deref(), Some("world"))
                        && matches!(v, Tok::Num(n) if *n != 0.0)
                });
                Ok(GeomSelector::BboxBand {
                    axis,
                    min_t: min_t.min(max_t),
                    max_t: min_t.max(max_t),
                    world,
                })
            }
            other => Err(format!("Unknown geometric selector '{other}'")),
        }
    }
}

pub(crate) fn parse_selector_expr(expr: &str) -> Result<GeomSelector, String> {
    let toks = tokenize_selector(expr)?;
    if toks.is_empty() {
        return Ok(GeomSelector::All);
    }
    let mut parser = SelParser { toks: &toks, pos: 0 };
    let ast = parser.parse_or(0)?;
    if parser.pos != toks.len() {
        return Err(format!(
            "Unexpected trailing token in selector expression: {:?}",
            &toks[parser.pos..]
        ));
    }
    Ok(ast)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attributed_edit_requires_explicit_new_geometry_revision() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let mesh = Mesh {
            positions: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            triangles: vec![[0, 1, 2]],
            min: [0.; 3],
            max: [1., 1., 0.],
        };
        let handle = host
            .workspace
            .insert(Artifact::Mesh(mesh.clone()), &limits)
            .unwrap();
        host.workspace.imported[0] = Some(Arc::new(
            qualia_core_db::render::assets::ImportedMesh {
                mesh,
                normals: Some(vec![[0., 0., 1.]; 3]),
                tangents: None,
                texture_coordinates_0: Some(vec![[0., 0.], [1., 0.], [0., 1.]]),
                materials: vec![],
                texture_dependencies: vec![],
                submeshes: vec![],
            },
        ));
        let mut args = Args::from([("mesh".into(), handle)]);
        assert!(host
            .prepare_geometry_edit("hypermedia.manifold.bevel", &args)
            .unwrap_err()
            .contains("attribute_policy=discard"));
        args.insert(
            "attribute_policy".into(),
            Value::String("discard".into()),
        );
        let copied = host
            .prepare_geometry_edit("hypermedia.manifold.bevel", &args)
            .unwrap()
            .unwrap();
        let index = integer(
            required(record(copied.get("mesh").unwrap()).unwrap(), "handle").unwrap(),
            "handle",
        )
        .unwrap();
        assert_ne!(index, 0);
        assert!(host.workspace.imported[index].is_none());
        assert!(host.workspace.imported[0].is_some());
        assert!(!copied.contains_key("attribute_policy"));
    }

    #[test]
    fn geometric_selector_algebra_evaluates_rims_verticals_and_dihedral_signs() {
        // L-shaped stepped block: has convex outer corners, 1 concave interior corner along y=0.5, z=0.5,
        // top rim at z=1.0, bottom rim at z=0.0, and vertical corner edges.
        // Build simple open 2-face crease pair + cube-like vertical edges to test every predicate deterministically.
        // Face 0 (bottom horizontal step z=0.5, y in [0.5,1]): [0,1,2,3], n=(0,0,1)
        // Face 1 (vertical wall y=0.5, z in [0.5,1]): [0,4,5,1], n=(0,1,0) -> inward pocket corner edge (0,1)!
        // Face 2 (outer front wall y=1, z in [0,0.5]): [3,2,7,6], n=(0,1,0) -> convex corner with Face 0 along (2,3)!
        let positions = vec![
            [0.0, 0.5, 0.5], // 0
            [1.0, 0.5, 0.5], // 1
            [1.0, 1.0, 0.5], // 2
            [0.0, 1.0, 0.5], // 3
            [0.0, 0.5, 1.0], // 4
            [1.0, 0.5, 1.0], // 5
            [0.0, 1.0, 0.0], // 6
            [1.0, 1.0, 0.0], // 7
        ];
        // f0: [0,3,2,1] -> cross((0,0.5,0),(1,0.5,0)) -> WAIT check CCW normal +Z:
        // (0,0.5,0.5)->(1,0.5,0.5) is +X (idx 0->1), (1,0.5,0.5)->(1,1,0.5) is +Y (idx 1->2): +X x +Y = +Z!
        // So f0 = [0, 1, 2, 3] has outward normal +Z = (0,0,1).
        // Along edge (0,1), f0 goes 0->1 (+X), so f1 must go 1->0 (-X) to share oriented edge:
        // f1 = [1, 0, 4, 5]: (0-1) x (4-0) = (-1,0,0) x (0,0,0.5) = (0, +0.5, 0) -> n1 = (0, 1, 0) pointing into pocket!
        // Along edge (2,3), f0 goes 2->3 (-X), so f2 goes 3->2 (+X):
        // f2 = [3, 2, 7, 6]: (2-3) x (7-2) = (+1,0,0) x (0,0,-0.5) = (0, +0.5, 0) -> n2 = (0, 1, 0) outward front wall!
        let face_normals = vec![[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let face_centroids = vec![[0.5, 0.75, 0.5], [0.5, 0.5, 0.75], [0.5, 1.0, 0.25]];
        let edges = vec![
            // e0: concave crease between f0 (+Z) and f1 (+Y), shared 0->1 on f0
            SelectorEdge {
                v0: 0,
                v1: 1,
                faces: vec![(0, true), (1, false)],
            },
            // e1: convex crease between f0 (+Z) and f2 (+Y), shared 2->3 on f0
            SelectorEdge {
                v0: 2,
                v1: 3,
                faces: vec![(0, true), (2, false)],
            },
            // e2: top rim boundary edge on f1 at z=1.0
            SelectorEdge {
                v0: 4,
                v1: 5,
                faces: vec![(1, true)],
            },
            // e3: bottom rim boundary edge on f2 at z=0.0
            SelectorEdge {
                v0: 6,
                v1: 7,
                faces: vec![(2, true)],
            },
            // e4: vertical edge (0,4)
            SelectorEdge {
                v0: 0,
                v1: 4,
                faces: vec![(1, false)],
            },
        ];
        let sm = SelectorMesh {
            positions: &positions,
            face_normals: &face_normals,
            face_centroids: &face_centroids,
            edges: &edges,
            bbox_min: [0.0, 0.5, 0.0],
            bbox_max: [1.0, 1.0, 1.0],
        };

        assert_eq!(
            parse_selector_expr("concave_fillet").unwrap().eval_edges(&sm),
            vec![true, false, false, false, false]
        );
        assert_eq!(
            parse_selector_expr("convex_crease").unwrap().eval_edges(&sm),
            vec![false, true, false, false, false]
        );
        assert_eq!(
            parse_selector_expr("top_rim").unwrap().eval_edges(&sm),
            vec![false, false, true, false, false]
        );
        assert_eq!(
            parse_selector_expr("bottom_rim").unwrap().eval_edges(&sm),
            vec![false, false, false, true, false]
        );
        assert_eq!(
            parse_selector_expr("vertical_edges").unwrap().eval_edges(&sm),
            vec![false, false, false, false, true]
        );
        // Boolean composition: (normal_dir(0,0,1) | bottom_rim) & !concave_fillet -> keeps e1 and e3!
        let combo = parse_selector_expr("(normal_dir(0,0,1) | bottom_rim) & !concave_fillet").unwrap();
        assert_eq!(combo.eval_edges(&sm), vec![false, true, false, true, false]);
        // Bbox band in [0.4, 0.6] picks midpoint z=0.5 edges (e0, e1) and face f0!
        let band = parse_selector_expr("bbox_band(z, 0.45, 0.55)").unwrap();
        assert_eq!(band.eval_edges(&sm), vec![true, true, false, false, false]);
        assert_eq!(band.eval_faces(&sm), vec![true, false, false]);
    }
}
