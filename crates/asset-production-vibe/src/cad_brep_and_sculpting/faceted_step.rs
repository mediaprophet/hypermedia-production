//! Concave multi-shell B-Rep exchange (`MANIFOLD_SOLID_BREP`, `BREP_WITH_VOIDS`, and legacy
//! `FACETED_BREP` read compatibility) using ISO 10303-21 and the AP242 schema.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    sync::Arc,
};

use manifold_bim_csg::{parse_step, step_string, StepEntity, StepFile, StepVal};
use qualia_core_db::render::assets::{ImportedMesh, Mesh};
use sha2::{Digest, Sha256};

use crate::hmc_pack_and_diff::encoded_resource;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;

use super::*;

const AP242: &str = "AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF";
const MAX_STEP_VERTICES: usize = 200_000;
const MAX_STEP_FACETS: usize = 400_000;
const MAX_STEP_BYTES: usize = 128 * 1024 * 1024;

impl AssetHost<'_> {
    pub(crate) fn export_step_ap242_brep(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["mesh", "source_10d", "part_iri", "brep_chord_tol_m"],
        )?;
        let part = text(required(args, "part_iri")?)?;
        valid_part_identity(part)?;
        let tolerance = geometry_tolerance(args)?;
        let geometry = match (args.get("mesh"), args.get("source_10d")) {
            (Some(handle), None) => read_step_handle_mesh(self, handle)?,
            (None, Some(value)) => read_authored_leaf(self, value)?,
            _ => return Err("Supply exactly one of mesh or source_10d".into()),
        };
        let points = geometry
            .positions
            .iter()
            .copied()
            .map(point)
            .collect::<Vec<_>>();
        let triangles = &geometry.triangles;
        let byte_cap = self.limits.resource_bytes.min(MAX_STEP_BYTES);
        let n = points.len().saturating_add(triangles.len()).max(2);
        let log_n = (n as f64).log2().ceil() as usize;
        self.charge(
            n.saturating_mul(log_n).saturating_mul(16).saturating_add(4096),
            byte_cap.min(triangles.len().saturating_mul(1024).saturating_add(65536)),
        )?;

        let shell_summary = validate_manifold_shells(&points, triangles, tolerance)?;
        let is_single_convex = shell_summary.outer_shells.len() == 1
            && shell_summary.void_shells.is_empty()
            && validate_convex_shell(&points, triangles, tolerance).is_ok();

        let (bytes, brep_face_count) =
            write_manifold_step(part, &points, triangles, &shell_summary, tolerance)?;
        if bytes.len() > byte_cap {
            return Err("Generated STEP AP242 B-Rep exceeds workspace byte budget".into());
        }
        let parsed = read_step(&bytes, tolerance, byte_cap)?;
        verify_step_roundtrip(&points, &shell_summary, &parsed, tolerance)?;

        let (digest, receipt) = step_receipt(
            &bytes,
            part,
            "ManifoldSolidBrepExport",
            byte_cap,
            is_single_convex,
        )?;
        let solid_count = shell_summary.outer_shells.len();
        let shell_count = shell_summary.outer_shells.len() + shell_summary.void_shells.len();
        let void_count = shell_summary.void_shells.len();
        let asset = self.encode("step", bytes)?;
        let receipt = self.encode("q42", receipt)?;
        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("receipt".into(), receipt),
            ("step_sha256".into(), Value::String(digest)),
            ("solid_volume_m3".into(), Value::F64(shell_summary.total_volume_m3)),
            ("facet_count".into(), Value::U64(triangles.len() as u64)),
            ("brep_face_count".into(), Value::U64(brep_face_count as u64)),
            ("solid_count".into(), Value::U64(solid_count as u64)),
            ("shell_count".into(), Value::U64(shell_count as u64)),
            ("void_count".into(), Value::U64(void_count as u64)),
            (
                "geometry_profile".into(),
                Value::String(if is_single_convex {
                    "single_convex_planar_faceted_shell".into()
                } else {
                    "concave_multi_shell_manifold_brep".into()
                }),
            ),
        ])))
    }

    pub(crate) fn step_cad_brep(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["source", "operation", "part_iri", "brep_chord_tol_m"],
        )?;
        let operation = args
            .get("operation")
            .map(text)
            .transpose()?
            .unwrap_or("import_faceted");
        if !matches!(operation, "import_faceted" | "import_brep" | "import_manifold") {
            return Err(
                "Admitted CAD branch is import_faceted, import_brep, or import_manifold".into(),
            );
        }
        let part = text(required(args, "part_iri")?)?;
        valid_part_identity(part)?;
        let tolerance = geometry_tolerance(args)?;
        let byte_cap = self.limits.resource_bytes.min(MAX_STEP_BYTES);
        let resource = required(args, "source")?;
        let source = encoded_resource(self, resource)?;
        let size = source.bytes.len();
        if !matches!(source.kind.as_str(), "step" | "stp") || size > byte_cap {
            return Err("CAD B-Rep import needs retained STEP bytes within workspace budget".into());
        }
        self.charge(
            size.saturating_mul(16).saturating_add(4096),
            size.saturating_mul(4).max(65536).min(byte_cap),
        )?;
        let source = encoded_resource(self, resource)?;
        let imported = read_step(&source.bytes, tolerance, byte_cap)?;
        let (digest, receipt) = step_receipt(
            &source.bytes,
            part,
            "ManifoldSolidBrepImport",
            byte_cap,
            false,
        )?;
        let shell_summary =
            validate_manifold_shells(&imported.points, &imported.triangles, tolerance)?;
        let solid_count = imported.solid_count.max(shell_summary.outer_shells.len());
        let geometry = plain_mesh(&imported.points, imported.triangles);
        let raw = &geometry.surface.mesh;
        let surface = raw.positions.iter().copied().map(point).collect::<Vec<_>>();
        let residual = imported
            .points
            .iter()
            .zip(&surface)
            .map(|(&a, &b)| length(sub(a, b)))
            .fold(0.0, f64::max);
        if residual > tolerance {
            return Err(format!(
                "STEP to mesh rounding residual {residual:e} m exceeds {tolerance:e} m"
            ));
        }
        validate_manifold_shells(&surface, &raw.triangles, tolerance)?;
        let mesh = self.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(geometry)))?;
        let graph = self.encode("q42", receipt)?;
        Ok(Value::Record(BTreeMap::from([
            ("mesh".into(), mesh),
            ("bom_port_graph".into(), graph),
            ("source_sha256".into(), Value::String(digest)),
            ("solid_volume_m3".into(), Value::F64(shell_summary.total_volume_m3)),
            ("part_count".into(), Value::U64(solid_count as u64)),
            ("port_count".into(), Value::U64(0)),
            ("brep_face_count".into(), Value::U64(imported.brep_face_count as u64)),
        ])))
    }
}

fn read_step_handle_mesh(host: &AssetHost<'_>, handle: &Value) -> Result<Mesh, String> {
    if let Ok(TypedArtifact::AttributedMesh(am)) = host.workspace.typed(handle) {
        let g = &am.surface.mesh;
        check_size(g.positions.len(), g.triangles.len())?;
        return Ok(g.clone());
    }
    if let Ok(crate::Artifact::Mesh(m)) = host.workspace.get(handle) {
        check_size(m.positions.len(), m.triangles.len())?;
        return Ok(m.clone());
    }
    Err("STEP export requires an attributed_mesh or mesh handle".into())
}

fn valid_part_identity(value: &str) -> Result<(), String> {
    if value.len() > 512 {
        return Err("Faceted part identity exceeds 512 UTF-8 bytes".into());
    }
    qualia_core_db::bundle::semantic_model::resource_identity_meta(value)
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn geometry_tolerance(args: &Args) -> Result<f64, String> {
    let tolerance = number(args, "brep_chord_tol_m", 1e-6)?;
    if !(1e-8..=1e-2).contains(&tolerance) {
        return Err("brep_chord_tol_m outside the admitted metre range".into());
    }
    Ok(tolerance)
}

fn read_authored_leaf(host: &mut AssetHost<'_>, value: &Value) -> Result<Mesh, String> {
    use qualia_core_db::container_10d::{
        self as ten, Container10dHeader, SectionType, TypedFieldRecord, TypedPayloadResolver,
        FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
        MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    };
    let source = encoded_resource(host, value)?;
    if source.kind != "10d" {
        return Err("STEP export requires an authored .10d leaf".into());
    }
    let size = source.bytes.len();
    host.charge(size.saturating_mul(5), size.saturating_mul(2))?;
    let bytes = &encoded_resource(host, value)?.bytes;
    ten::integrity::check_whole_file_crc32c(bytes).map_err(|e| e.to_string())?;
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut fields = scratch;
    let index = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut fields)
        .map_err(|e| e.to_string())?;
    if index
        .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
        .next()
        .is_some()
        || index
            .payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
            .next()
            .is_none()
    {
        return Err("STEP export requires a holographic leaf rather than an assembly".into());
    }
    let header = Container10dHeader::parse(bytes).map_err(|e| e.to_string())?;
    let table = ten::parse_section_table(bytes, &header).map_err(|e| e.to_string())?;
    let section = table
        .iter()
        .find(|row| row.typ() == Some(SectionType::QuantizedMesh))
        .ok_or("STEP export requires authored triangles rather than proxy bounds")?;
    let offset = section.byte_offset as usize;
    let end = offset
        .checked_add(section.byte_length as usize)
        .ok_or("Quantized mesh length overflow")?;
    let (mesh_header, _) = ten::parse_mesh_header(
        bytes
            .get(offset..end)
            .ok_or("Truncated authored mesh section")?,
    )
    .map_err(|e| format!("{e:?}"))?;
    check_size(
        mesh_header.vertex_count as usize,
        mesh_header.triangle_count as usize,
    )?;
    qualia_core_db::render::compile_10d::decode_10d_mesh(bytes).map_err(|e| format!("{e:?}"))
}

fn check_size(vertices: usize, triangles: usize) -> Result<(), String> {
    if !(4..=MAX_STEP_VERTICES).contains(&vertices) || !(4..=MAX_STEP_FACETS).contains(&triangles) {
        return Err(format!(
            "STEP B-Rep admits closed manifold shells up to {MAX_STEP_VERTICES} vertices and {MAX_STEP_FACETS} triangles"
        ));
    }
    Ok(())
}

struct StepShellSummary {
    total_volume_m3: f64,
    outer_shells: Vec<Vec<usize>>,
    void_shells: Vec<Vec<usize>>,
    /// Maps each negative-volume void shell index into an enclosing outer shell index.
    void_parent_outer: Vec<usize>,
}

/// Validates closed, consistently oriented 2-manifold triangle shells (concave, genus >= 0,
/// multi-shell, and enclosed negative-winding cavity voids supported up to 400k triangles).
fn validate_manifold_shells(
    points: &[Point],
    triangles: &[[u32; 3]],
    tolerance: f64,
) -> Result<StepShellSummary, String> {
    check_size(points.len(), triangles.len())?;
    let mut unique = BTreeSet::new();
    for &p in points {
        if p.iter().any(|x| !x.is_finite() || x.abs() > 1e6)
            || !unique.insert(p.map(|x| if x == 0.0 { 0 } else { x.to_bits() }))
        {
            return Err("STEP manifold shell needs unique finite local-metre vertices".into());
        }
    }

    let mut edges = BTreeMap::<Edge, Vec<(usize, u32)>>::new();
    let mut adjacency = vec![Vec::<usize>::with_capacity(3); triangles.len()];
    for (face, &tri) in triangles.iter().enumerate() {
        if tri.iter().any(|&i| i as usize >= points.len())
            || tri[0] == tri[1]
            || tri[1] == tri[2]
            || tri[2] == tri[0]
        {
            return Err("STEP manifold shell contains out-of-range or collapsed indices".into());
        }
        let tri_pts = tri.map(|i| points[i as usize]);
        let _ = face_normal(tri_pts)?;
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            edges.entry(sorted_edge(a, b)).or_default().push((face, a));
        }
    }

    for inc in edges.values() {
        if inc.len() != 2 || inc[0].1 == inc[1].1 {
            return Err(
                "STEP manifold shell requires closed, consistently oriented 2-manifold edges"
                    .into(),
            );
        }
        let (f0, _) = inc[0];
        let (f1, _) = inc[1];
        adjacency[f0].push(f1);
        adjacency[f1].push(f0);
    }

    let mut seen = vec![false; triangles.len()];
    let mut components: Vec<(Vec<usize>, f64)> = Vec::new();
    for start in 0..triangles.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start];
        let mut comp = Vec::new();
        while let Some(f) = stack.pop() {
            comp.push(f);
            for &nb in &adjacency[f] {
                if !seen[nb] {
                    seen[nb] = true;
                    stack.push(nb);
                }
            }
        }
        comp.sort_unstable();
        // Verify each vertex within this shell has one closed link cycle (pinch-free locally).
        let mut vert_links: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
        let origin = points[triangles[comp[0]][0] as usize];
        let mut vol = 0.0f64;
        for &f in &comp {
            let t = triangles[f];
            let [p, q, r] = t.map(|i| points[i as usize]);
            vol += dot(sub(p, origin), cross(sub(q, origin), sub(r, origin))) / 6.0;
            for k in 0..3 {
                let a = t[k];
                let b = t[(k + 1) % 3];
                let c = t[(k + 2) % 3];
                vert_links.entry(a).or_default().push((b, c));
            }
        }
        for outgoing in vert_links.into_values() {
            let start_v = outgoing[0].0;
            let order: BTreeMap<u32, u32> = outgoing.iter().copied().collect();
            if order.len() != outgoing.len() {
                return Err("STEP shell contains a nonmanifold vertex fan".into());
            }
            let mut at = start_v;
            for i in 0..outgoing.len() {
                at = *order.get(&at).ok_or("STEP shell vertex link is open")?;
                if (at == start_v) != (i + 1 == outgoing.len()) {
                    return Err("STEP shell vertex link has multiple pinched cycles".into());
                }
            }
        }
        if vol.abs() <= tolerance.powi(3) {
            return Err("STEP shell encloses near-zero signed volume".into());
        }
        components.push((comp, vol));
    }

    let mut outer_shells = Vec::new();
    let mut outer_vols = Vec::new();
    let mut neg_shells = Vec::new();
    for (comp, vol) in components {
        if vol > 0.0 {
            outer_shells.push(comp);
            outer_vols.push(vol);
        } else {
            neg_shells.push((comp, vol));
        }
    }
    if outer_shells.is_empty() {
        return Err("STEP assembly requires at least one outward positive-volume solid shell".into());
    }

    let mut total_volume_m3: f64 = outer_vols.iter().sum();
    let mut void_shells = Vec::with_capacity(neg_shells.len());
    let mut void_parent_outer = Vec::with_capacity(neg_shells.len());

    for (v_comp, v_vol) in neg_shells {
        // Test sample point inside void triangle pushed slightly outward from void cavity into material/void interior.
        let tri = triangles[v_comp[0]];
        let p0 = points[tri[0] as usize];
        let p1 = points[tri[1] as usize];
        let p2 = points[tri[2] as usize];
        let sample = [
            (p0[0] + p1[0] + p2[0]) / 3.0,
            (p0[1] + p1[1] + p2[1]) / 3.0,
            (p0[2] + p1[2] + p2[2]) / 3.0,
        ];
        let mut enclosing_outer = None;
        for (oi, o_comp) in outer_shells.iter().enumerate() {
            let wn = shell_winding_number(sample, points, triangles, o_comp);
            if wn > 0.5 {
                enclosing_outer = Some(oi);
                break;
            }
        }
        let parent_oi = enclosing_outer.ok_or_else(|| {
            "STEP shell has negative signed volume and is not enclosed within any outer solid shell"
                .to_string()
        })?;
        total_volume_m3 += v_vol;
        void_shells.push(v_comp);
        void_parent_outer.push(parent_oi);
    }

    if total_volume_m3 <= tolerance.powi(3) {
        return Err("STEP multi-shell net solid volume is non-positive".into());
    }

    Ok(StepShellSummary {
        total_volume_m3,
        outer_shells,
        void_shells,
        void_parent_outer,
    })
}

fn shell_winding_number(
    q: Point,
    points: &[Point],
    triangles: &[[u32; 3]],
    shell_faces: &[usize],
) -> f64 {
    let mut sum = 0.0f64;
    for &fi in shell_faces {
        let t = triangles[fi];
        let a = sub(points[t[0] as usize], q);
        let b = sub(points[t[1] as usize], q);
        let c = sub(points[t[2] as usize], q);
        let la = length(a);
        let lb = length(b);
        let lc = length(c);
        if la < 1e-13 || lb < 1e-13 || lc < 1e-13 {
            continue;
        }
        let det = dot(a, cross(b, c));
        let denom = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        sum += 2.0 * det.atan2(denom);
    }
    sum / (4.0 * std::f64::consts::PI)
}

/// Preserved convex single-shell gate for compatibility with existing callers (`voronoi.rs`).
pub(super) fn validate_convex_shell(
    points: &[Point],
    triangles: &[[u32; 3]],
    tolerance: f64,
) -> Result<f64, String> {
    check_size(points.len(), triangles.len())?;
    let mut unique = BTreeSet::new();
    for &p in points {
        if p.iter().any(|x| !x.is_finite() || x.abs() > 1e6)
            || !unique.insert(p.map(|x| if x == 0.0 { 0 } else { x.to_bits() }))
        {
            return Err("Faceted shell needs unique finite local-metre vertices".into());
        }
    }
    let mut edges = BTreeMap::<Edge, (usize, u32, bool)>::new();
    let mut links = vec![Vec::new(); points.len()];
    let mut adjacency = vec![[usize::MAX; 3]; triangles.len()];
    let mut degrees = vec![0; triangles.len()];
    let mut volume = 0.0;
    for (face, &triangle) in triangles.iter().enumerate() {
        if triangle.iter().any(|&i| i as usize >= points.len()) {
            return Err("Faceted shell index is outside its vertex set".into());
        }
        let [p, q, r] = triangle.map(|i| points[i as usize]);
        let normal = face_normal([p, q, r])?;
        let residual = points
            .iter()
            .map(|&v| dot(normal, sub(v, p)))
            .fold(0.0, f64::max);
        if residual > tolerance {
            return Err(format!(
                "Faceted shell is nonconvex, inward, or nonplanar. Face {face} half-space residual {residual:e} m exceeds {tolerance:e} m"
            ));
        }
        volume += dot(
            sub(p, points[0]),
            cross(sub(q, points[0]), sub(r, points[0])),
        ) / 6.0;
        for i in 0..3 {
            let [a, b, c] = std::array::from_fn(|offset| triangle[(i + offset) % 3]);
            links[a as usize].push((b, c));
            let edge = sorted_edge(a, b);
            if let Some((prior, prior_from, paired)) = edges.get_mut(&edge) {
                if *paired || *prior_from == a {
                    return Err("Faceted shell has a nonmanifold or misoriented edge".into());
                }
                *paired = true;
                adjacency[face][degrees[face]] = *prior;
                degrees[face] += 1;
                adjacency[*prior][degrees[*prior]] = face;
                degrees[*prior] += 1;
            } else {
                edges.insert(edge, (face, a, false));
            }
        }
    }
    if degrees.iter().any(|&n| n != 3)
        || points.len() + triangles.len() != edges.len() + 2
        || volume <= tolerance.powi(3)
    {
        return Err("Faceted shell fails its closed, outward, genus-zero topology gate".into());
    }
    let mut seen = vec![false; triangles.len()];
    let mut todo = vec![0];
    seen[0] = true;
    while let Some(face) = todo.pop() {
        for twin in adjacency[face] {
            if !seen[twin] {
                seen[twin] = true;
                todo.push(twin);
            }
        }
    }
    if seen.iter().any(|&connected| !connected) {
        return Err("Faceted shell must be connected".into());
    }
    for outgoing in links {
        let Some(&(start, _)) = outgoing.first() else {
            return Err("Faceted shell contains an unused vertex".into());
        };
        let order = outgoing.iter().copied().collect::<BTreeMap<_, _>>();
        if order.len() != outgoing.len() {
            return Err("Faceted shell contains a nonmanifold vertex".into());
        }
        let mut at = start;
        for i in 0..outgoing.len() {
            at = *order.get(&at).ok_or("Faceted vertex link is open")?;
            if (at == start) != (i + 1 == outgoing.len()) {
                return Err("Faceted vertex link is not one cycle".into());
            }
        }
    }
    Ok(volume)
}

pub(super) fn plain_mesh(points: &[Point], triangles: Vec<[u32; 3]>) -> AttributedMesh {
    let positions = points
        .iter()
        .map(|p| p.map(|x| x as f32))
        .collect::<Vec<_>>();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    AttributedMesh {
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
            materials: Vec::new(),
            texture_dependencies: Vec::new(),
            submeshes: Vec::new(),
        },
        uv1: Vec::new(),
        vertex_colors: Vec::new(),
        skin_weights: Vec::new(),
        morph_targets: Arc::from([]),
        protected_faces: Vec::new(),
    }
}

struct MergedPlanarBrepFace {
    normal: Point,
    tangent: Point,
    outer_loop: Vec<u32>,
    hole_loops: Vec<Vec<u32>>,
}

fn plane_basis(n: Point) -> (Point, Point) {
    let ref_ax = if n[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = normalized(cross(ref_ax, n)).unwrap_or([1.0, 0.0, 0.0]);
    let v = cross(n, u);
    (u, v)
}

fn signed_area_2d_on_plane(pts: &[Point], loop_verts: &[u32], origin: Point, u: Point, v: Point) -> f64 {
    let mut s = 0.0f64;
    let m = loop_verts.len();
    for i in 0..m {
        let a = sub(pts[loop_verts[i] as usize], origin);
        let b = sub(pts[loop_verts[(i + 1) % m] as usize], origin);
        let (ax, ay) = (dot(a, u), dot(a, v));
        let (bx, by) = (dot(b, u), dot(b, v));
        s += ax * by - bx * ay;
    }
    s * 0.5
}

fn point_in_loop_2d(
    q: [f64; 2],
    pts: &[Point],
    loop_verts: &[u32],
    origin: Point,
    u: Point,
    v: Point,
) -> bool {
    let m = loop_verts.len();
    let mut inside = false;
    for i in 0..m {
        let pa = sub(pts[loop_verts[i] as usize], origin);
        let pb = sub(pts[loop_verts[(i + 1) % m] as usize], origin);
        let a = [dot(pa, u), dot(pa, v)];
        let b = [dot(pb, u), dot(pb, v)];
        if ((a[1] > q[1]) != (b[1] > q[1]))
            && (q[0] < (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]) + a[0])
        {
            inside = !inside;
        }
    }
    inside
}

/// Groups adjacent coplanar triangles within one shell into N-gon `ADVANCED_FACE` patches
/// with outer (`CCW`) boundaries and interior (`CW`) hole boundaries.
fn extract_shell_planar_brep_faces(
    points: &[Point],
    triangles: &[[u32; 3]],
    shell_faces: &[usize],
    tolerance: f64,
) -> Result<Vec<MergedPlanarBrepFace>, String> {
    let mut in_shell: BTreeSet<usize> = shell_faces.iter().copied().collect();
    let mut edge_to_faces: BTreeMap<Edge, Vec<(usize, u32, u32)>> = BTreeMap::new();
    let mut normals: BTreeMap<usize, Point> = BTreeMap::new();

    for &fi in shell_faces {
        let t = triangles[fi];
        normals.insert(fi, face_normal(t.map(|i| points[i as usize]))?);
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            edge_to_faces.entry(sorted_edge(a, b)).or_default().push((fi, a, b));
        }
    }

    let mut coplanar_nbrs: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for inc in edge_to_faces.values() {
        if inc.len() == 2 {
            let (f0, a0, b0) = inc[0];
            let (f1, a1, b1) = inc[1];
            if a0 == b1 && b0 == a1 && in_shell.contains(&f0) && in_shell.contains(&f1) {
                let n0 = normals[&f0];
                let n1 = normals[&f1];
                if dot(n0, n1) >= 1.0 - 1e-6 {
                    let p0 = points[triangles[f0][0] as usize];
                    let p1 = points[triangles[f1][0] as usize];
                    if dot(n0, sub(p1, p0)).abs() <= tolerance {
                        coplanar_nbrs.entry(f0).or_default().push(f1);
                        coplanar_nbrs.entry(f1).or_default().push(f0);
                    }
                }
            }
        }
    }

    let mut out_faces = Vec::new();
    for &start in shell_faces {
        if !in_shell.remove(&start) {
            continue;
        }
        let mut comp = vec![start];
        let mut head = 0usize;
        while head < comp.len() {
            let cur = comp[head];
            head += 1;
            if let Some(nbrs) = coplanar_nbrs.get(&cur) {
                for &nb in nbrs {
                    if in_shell.remove(&nb) {
                        comp.push(nb);
                    }
                }
            }
        }

        let n = normals[&start];
        let origin = points[triangles[start][0] as usize];
        let (u, v) = plane_basis(n);

        // Extract directed boundary half-edges not canceled within `comp`.
        let mut dir_edges: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for &fi in &comp {
            let t = triangles[fi];
            for k in 0..3 {
                let a = t[k];
                let b = t[(k + 1) % 3];
                if let Some(cnt) = dir_edges.get_mut(&(b, a)) {
                    if *cnt > 0 {
                        *cnt -= 1;
                        if *cnt == 0 {
                            dir_edges.remove(&(b, a));
                        }
                        continue;
                    }
                }
                *dir_edges.entry((a, b)).or_insert(0) += 1;
            }
        }

        // Chain directed boundary loops; require out-degree == 1 for simple manifold face loops.
        let mut next_edge: BTreeMap<u32, u32> = BTreeMap::new();
        let mut simple = !dir_edges.is_empty();
        for (&(a, b), &cnt) in &dir_edges {
            if cnt != 1 || next_edge.insert(a, b).is_some() {
                simple = false;
                break;
            }
        }

        let mut raw_loops: Vec<Vec<u32>> = Vec::new();
        if simple {
            while let Some(&first) = next_edge.keys().next() {
                let mut ring = Vec::new();
                let mut cur = first;
                while let Some(nxt) = next_edge.remove(&cur) {
                    ring.push(cur);
                    cur = nxt;
                    if cur == first {
                        break;
                    }
                }
                if cur != first || ring.len() < 3 {
                    simple = false;
                    break;
                }
                raw_loops.push(ring);
            }
        }

        if !simple || raw_loops.is_empty() {
            for fi in comp {
                let t = triangles[fi];
                let p0 = points[t[0] as usize];
                let p1 = points[t[1] as usize];
                let fn_i = normals[&fi];
                let tx = normalized(sub(p1, p0)).unwrap_or(u);
                out_faces.push(MergedPlanarBrepFace {
                    normal: fn_i,
                    tangent: tx,
                    outer_loop: vec![t[0], t[1], t[2]],
                    hole_loops: Vec::new(),
                });
            }
            continue;
        }

        let mut outers = Vec::new();
        let mut holes = Vec::new();
        for ring in raw_loops {
            let area = signed_area_2d_on_plane(points, &ring, origin, u, v);
            if area > 0.0 {
                outers.push(ring);
            } else if area < 0.0 {
                holes.push(ring);
            }
        }

        if outers.len() == 1 {
            let outer_loop = outers.pop().unwrap();
            let o_origin = points[outer_loop[0] as usize];
            let tx = normalized(sub(points[outer_loop[1] as usize], o_origin)).unwrap_or(u);
            out_faces.push(MergedPlanarBrepFace {
                normal: n,
                tangent: tx,
                outer_loop,
                hole_loops: holes,
            });
        } else if outers.len() > 1 {
            let mut face_groups: Vec<MergedPlanarBrepFace> = outers
                .into_iter()
                .map(|outer_loop| {
                    let o_origin = points[outer_loop[0] as usize];
                    let tx =
                        normalized(sub(points[outer_loop[1] as usize], o_origin)).unwrap_or(u);
                    MergedPlanarBrepFace {
                        normal: n,
                        tangent: tx,
                        outer_loop,
                        hole_loops: Vec::new(),
                    }
                })
                .collect();
            for h in holes {
                let hp = sub(points[h[0] as usize], origin);
                let hq = [dot(hp, u), dot(hp, v)];
                if let Some(target) = face_groups
                    .iter_mut()
                    .find(|fg| point_in_loop_2d(hq, points, &fg.outer_loop, origin, u, v))
                {
                    target.hole_loops.push(h);
                }
            }
            out_faces.extend(face_groups);
        } else {
            for fi in comp {
                let t = triangles[fi];
                let p0 = points[t[0] as usize];
                let p1 = points[t[1] as usize];
                let tx = normalized(sub(p1, p0)).unwrap_or(u);
                out_faces.push(MergedPlanarBrepFace {
                    normal: normals[&fi],
                    tangent: tx,
                    outer_loop: vec![t[0], t[1], t[2]],
                    hole_loops: Vec::new(),
                });
            }
        }
    }

    Ok(out_faces)
}

fn write_manifold_step(
    part: &str,
    points: &[Point],
    triangles: &[[u32; 3]],
    summary: &StepShellSummary,
    tolerance: f64,
) -> Result<(Vec<u8>, usize), String> {
    let part_s = step_string(part);
    let mut writer = StepWriter {
        text: format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Manifold solid B-Rep'),'2;1');\nFILE_NAME('solid.step','1970-01-01T00:00:00',(''),(''),'QualiaDB','Hypermedia Production','');\nFILE_SCHEMA(('{AP242} {{ 1 0 10303 442 1 1 4 }}'));\nENDSEC;\nDATA;\n"
        ),
        next: 1,
    };
    let app = writer.row(format_args!(
        "APPLICATION_CONTEXT('managed model based 3d engineering')"
    ));
    writer.row(format_args!("APPLICATION_PROTOCOL_DEFINITION('international standard','ap242_managed_model_based_3d_engineering',2014,#{app})"));
    let product_context = writer.row(format_args!("PRODUCT_CONTEXT('',#{app},'mechanical')"));
    let product = writer.row(format_args!(
        "PRODUCT({part_s},{part_s},'',(#{product_context}))"
    ));
    let formation = writer.row(format_args!(
        "PRODUCT_DEFINITION_FORMATION('','',#{product})"
    ));
    let definition_context = writer.row(format_args!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{app},'design')"
    ));
    let definition = writer.row(format_args!(
        "PRODUCT_DEFINITION('design','',#{formation},#{definition_context})"
    ));
    let shape = writer.row(format_args!(
        "PRODUCT_DEFINITION_SHAPE('','',#{definition})"
    ));
    let metric = writer.row(format_args!(
        "(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.))"
    ));
    let angle = writer.row(format_args!(
        "(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))"
    ));
    let solid_angle = writer.row(format_args!(
        "(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())"
    ));
    let uncertainty = writer.row(format_args!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({tolerance:.16E}),#{metric},'distance_accuracy_value','')"
    ));
    let context = writer.row(format_args!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{metric},#{angle},#{solid_angle})) REPRESENTATION_CONTEXT('','3D'))"
    ));

    // Shared CARTESIAN_POINT and VERTEX_POINT per mesh vertex so read_step restores vertex indices identically.
    let mut cart_ids = Vec::with_capacity(points.len());
    let mut vert_ids = Vec::with_capacity(points.len());
    for &[a, b, c] in points {
        let cp = writer.row(format_args!(
            "CARTESIAN_POINT('',({a:.16E},{b:.16E},{c:.16E}))"
        ));
        let vp = writer.row(format_args!("VERTEX_POINT('',#{cp})"));
        cart_ids.push(cp);
        vert_ids.push(vp);
    }

    // Shared EDGE_CURVE cache per undirected vertex pair (u_min, v_max).
    let mut edge_curves: BTreeMap<Edge, u64> = BTreeMap::new();
    let mut total_brep_faces = 0usize;

    let mut outer_shell_ids = Vec::with_capacity(summary.outer_shells.len());
    for os in &summary.outer_shells {
        let (sid, face_count) = emit_manifold_shell(
            &mut writer,
            &cart_ids,
            &vert_ids,
            &mut edge_curves,
            points,
            triangles,
            os,
            tolerance,
        )?;
        total_brep_faces += face_count;
        outer_shell_ids.push(sid);
    }

    let mut voids_for_outer: Vec<Vec<u64>> = vec![Vec::new(); outer_shell_ids.len()];
    for (vi, vs) in summary.void_shells.iter().enumerate() {
        let (void_closed_shell, face_count) = emit_manifold_shell(
            &mut writer,
            &cart_ids,
            &vert_ids,
            &mut edge_curves,
            points,
            triangles,
            vs,
            tolerance,
        )?;
        total_brep_faces += face_count;
        let oriented_void = writer.row(format_args!(
            "ORIENTED_CLOSED_SHELL('',*,#{void_closed_shell},.T.)"
        ));
        let parent_oi = summary.void_parent_outer[vi];
        voids_for_outer[parent_oi].push(oriented_void);
    }

    let mut solid_ids = Vec::with_capacity(outer_shell_ids.len());
    for (oi, &outer_id) in outer_shell_ids.iter().enumerate() {
        let solid_name = if outer_shell_ids.len() == 1 {
            part_s.clone()
        } else {
            step_string(&format!("{part}#solid_{oi}"))
        };
        let solid_id = if voids_for_outer[oi].is_empty() {
            writer.row(format_args!("MANIFOLD_SOLID_BREP({solid_name},#{outer_id})"))
        } else {
            let v_refs = references(&voids_for_outer[oi]);
            writer.row(format_args!(
                "BREP_WITH_VOIDS({solid_name},#{outer_id},({v_refs}))"
            ))
        };
        solid_ids.push(solid_id);
    }

    let solid_refs = references(&solid_ids);
    let rep = writer.row(format_args!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',({solid_refs}),#{context})"
    ));
    writer.row(format_args!(
        "SHAPE_DEFINITION_REPRESENTATION(#{shape},#{rep})"
    ));
    writer.text.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    Ok((writer.text.into_bytes(), total_brep_faces))
}

fn get_or_emit_edge_curve(
    writer: &mut StepWriter,
    cart_ids: &[u64],
    vert_ids: &[u64],
    edge_curves: &mut BTreeMap<Edge, u64>,
    points: &[Point],
    a: u32,
    b: u32,
) -> Result<u64, String> {
    let key = sorted_edge(a, b);
    if let Some(&ec) = edge_curves.get(&key) {
        return Ok(ec);
    }
    let pa = points[key.0 as usize];
    let pb = points[key.1 as usize];
    let delta = sub(pb, pa);
    let len = length(delta);
    let dir = normalized(delta)?;
    let dir_id = writer.row(format_args!(
        "DIRECTION('',({:.16E},{:.16E},{:.16E}))",
        dir[0], dir[1], dir[2]
    ));
    let vec_id = writer.row(format_args!("VECTOR('',#{dir_id},{len:.16E})"));
    let line_id = writer.row(format_args!("LINE('',#{},#{vec_id})", cart_ids[key.0 as usize]));
    let ec_id = writer.row(format_args!(
        "EDGE_CURVE('',#{},#{},#{line_id},.T.)",
        vert_ids[key.0 as usize], vert_ids[key.1 as usize]
    ));
    edge_curves.insert(key, ec_id);
    Ok(ec_id)
}

#[allow(clippy::too_many_arguments)]
fn emit_loop_bound(
    writer: &mut StepWriter,
    cart_ids: &[u64],
    vert_ids: &[u64],
    edge_curves: &mut BTreeMap<Edge, u64>,
    points: &[Point],
    verts: &[u32],
    is_outer: bool,
) -> Result<u64, String> {
    let mut oes = Vec::with_capacity(verts.len());
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        let ec = get_or_emit_edge_curve(writer, cart_ids, vert_ids, edge_curves, points, a, b)?;
        let same_sense = if a < b { ".T." } else { ".F." };
        oes.push(writer.row(format_args!(
            "ORIENTED_EDGE('',*,*,#{ec},{same_sense})"
        )));
    }
    let oe_refs = references(&oes);
    let lp = writer.row(format_args!("EDGE_LOOP('',({oe_refs}))"));
    if is_outer {
        Ok(writer.row(format_args!("FACE_OUTER_BOUND('',#{lp},.T.)")))
    } else {
        Ok(writer.row(format_args!("FACE_BOUND('',#{lp},.T.)")))
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_manifold_shell(
    writer: &mut StepWriter,
    cart_ids: &[u64],
    vert_ids: &[u64],
    edge_curves: &mut BTreeMap<Edge, u64>,
    points: &[Point],
    triangles: &[[u32; 3]],
    shell_faces: &[usize],
    tolerance: f64,
) -> Result<(u64, usize), String> {
    let brep_faces = extract_shell_planar_brep_faces(points, triangles, shell_faces, tolerance)?;
    let face_count = brep_faces.len();
    let mut adv_face_ids = Vec::with_capacity(face_count);
    for bf in brep_faces {
        let mut bound_ids = Vec::with_capacity(1 + bf.hole_loops.len());
        bound_ids.push(emit_loop_bound(
            writer,
            cart_ids,
            vert_ids,
            edge_curves,
            points,
            &bf.outer_loop,
            true,
        )?);
        for h in &bf.hole_loops {
            bound_ids.push(emit_loop_bound(
                writer,
                cart_ids,
                vert_ids,
                edge_curves,
                points,
                h,
                false,
            )?);
        }
        let [nx, ny, nz] = bf.normal;
        let [tx, ty, tz] = bf.tangent;
        let o_idx = bf.outer_loop[0] as usize;
        let normal_id = writer.row(format_args!(
            "DIRECTION('',({nx:.16E},{ny:.16E},{nz:.16E}))"
        ));
        let ref_id = writer.row(format_args!(
            "DIRECTION('',({tx:.16E},{ty:.16E},{tz:.16E}))"
        ));
        let axis_id = writer.row(format_args!(
            "AXIS2_PLACEMENT_3D('',#{},#{normal_id},#{ref_id})",
            cart_ids[o_idx]
        ));
        let plane_id = writer.row(format_args!("PLANE('',#{axis_id})"));
        let bound_refs = references(&bound_ids);
        adv_face_ids.push(writer.row(format_args!(
            "ADVANCED_FACE('',({bound_refs}),#{plane_id},.T.)"
        )));
    }
    let face_refs = references(&adv_face_ids);
    let closed_id = writer.row(format_args!("CLOSED_SHELL('',({face_refs}))"));
    Ok((closed_id, face_count))
}

struct StepWriter {
    text: String,
    next: u64,
}

impl StepWriter {
    fn row(&mut self, row: std::fmt::Arguments<'_>) -> u64 {
        let id = self.next;
        self.next += 1;
        writeln!(&mut self.text, "#{id}={row};")
            .expect("writing a format into String is infallible");
        id
    }
}

fn references(ids: &[u64]) -> String {
    ids.iter()
        .map(|id| format!("#{id}"))
        .collect::<Vec<_>>()
        .join(",")
}

struct ParsedStepScene {
    points: Vec<Point>,
    triangles: Vec<[u32; 3]>,
    solid_count: usize,
    brep_face_count: usize,
}

fn read_step(bytes: &[u8], tolerance: f64, byte_cap: usize) -> Result<ParsedStepScene, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "STEP input must be UTF-8")?;
    let trimmed = text.trim();
    if bytes.len() > byte_cap
        || !trimmed.starts_with("ISO-10303-21;")
        || !trimmed.ends_with("END-ISO-10303-21;")
    {
        return Err("STEP document is missing its complete exchange envelope".into());
    }
    let lexical = step_entities_without_strings(text)?;
    let step = parse_step(bytes)?;
    if !step
        .schema
        .split_whitespace()
        .next()
        .is_some_and(|schema| schema == AP242)
    {
        return Err("STEP CAD import admits the AP242 schema".into());
    }

    let reps: Vec<&StepEntity> = step
        .entities
        .values()
        .filter(|e| {
            matches!(
                e.name.as_str(),
                "ADVANCED_BREP_SHAPE_REPRESENTATION" | "FACETED_BREP_SHAPE_REPRESENTATION"
            )
        })
        .collect();
    if reps.len() != 1 {
        return Err(
            "Expected one ADVANCED_BREP_SHAPE_REPRESENTATION or FACETED_BREP_SHAPE_REPRESENTATION"
                .into(),
        );
    }
    let [StepVal::Str(_), StepVal::List(items), StepVal::Ref(context)] = reps[0].args.as_slice()
    else {
        return Err("Invalid STEP B-Rep shape representation".into());
    };
    if items.is_empty() {
        return Err("STEP shape representation contains no solid items".into());
    }
    let scale = cad_length_scale(&lexical, *context)?;

    let mut shell_entries: Vec<(u64, bool)> = Vec::new();
    let mut solid_count = 0usize;
    for item in items {
        let StepVal::Ref(solid_id) = item else {
            return Err("STEP shape items must be entity references".into());
        };
        let Some(solid_ent) = step.entities.get(solid_id) else {
            return Err(format!("Missing STEP solid entity #{solid_id}"));
        };
        match solid_ent.name.as_str() {
            "MANIFOLD_SOLID_BREP" | "FACETED_BREP" => {
                let [StepVal::Str(_), StepVal::Ref(shell_id)] = solid_ent.args.as_slice() else {
                    return Err("Invalid STEP solid shell reference".into());
                };
                shell_entries.push((*shell_id, true));
                solid_count += 1;
            }
            "BREP_WITH_VOIDS" => {
                let [StepVal::Str(_), StepVal::Ref(outer_id), StepVal::List(void_refs)] =
                    solid_ent.args.as_slice()
                else {
                    return Err("Invalid BREP_WITH_VOIDS entity".into());
                };
                shell_entries.push((*outer_id, true));
                for vr in void_refs {
                    let StepVal::Ref(vid) = vr else {
                        return Err("BREP_WITH_VOIDS void entry must be a reference".into());
                    };
                    if let Some(ve) = step.entities.get(vid) {
                        if ve.name == "ORIENTED_CLOSED_SHELL" {
                            if let [StepVal::Str(_), _, StepVal::Ref(inner_shell), StepVal::Enum(sense)] =
                                ve.args.as_slice()
                            {
                                shell_entries.push((*inner_shell, sense != "F"));
                                continue;
                            }
                        } else if ve.name == "CLOSED_SHELL" {
                            shell_entries.push((*vid, true));
                            continue;
                        }
                    }
                    return Err(format!("Invalid void shell reference #{vid}"));
                }
                solid_count += 1;
            }
            other => {
                return Err(format!("Unsupported STEP shape item '{other}'"));
            }
        }
    }

    let mut used = BTreeMap::<u64, Point>::new();
    let mut tri_cp_ids: Vec<[u64; 3]> = Vec::new();
    let mut brep_face_count = 0usize;

    for (shell_id, shell_sense) in shell_entries {
        let [StepVal::Str(_), StepVal::List(faces)] = entity(&step, shell_id, "CLOSED_SHELL")?
        else {
            return Err("Invalid STEP CLOSED_SHELL entity".into());
        };
        for face_ref in faces {
            let StepVal::Ref(fid) = face_ref else {
                return Err("CLOSED_SHELL faces must be entity references".into());
            };
            let Some(face_ent) = step.entities.get(fid) else {
                return Err(format!("Missing STEP face #{fid}"));
            };
            if face_ent.name != "ADVANCED_FACE" && face_ent.name != "FACE_SURFACE" {
                return Err(format!(
                    "Expected ADVANCED_FACE or FACE_SURFACE for #{fid}, got {}",
                    face_ent.name
                ));
            }
            let [StepVal::Str(_), StepVal::List(bounds), StepVal::Ref(plane_id), StepVal::Enum(sense)] =
                face_ent.args.as_slice()
            else {
                return Err(format!("Invalid face structure on #{fid}"));
            };
            if bounds.is_empty() {
                return Err(format!("STEP face #{fid} has no boundary loops"));
            }
            let [StepVal::Str(_), StepVal::Ref(axis_id)] = entity(&step, *plane_id, "PLANE")?
            else {
                return Err(format!("Face #{fid} plane #{plane_id} is not explicit"));
            };
            let [StepVal::Str(_), StepVal::Ref(origin_id), StepVal::Ref(norm_id), StepVal::Ref(ref_id)] =
                entity(&step, *axis_id, "AXIS2_PLACEMENT_3D")?
            else {
                return Err("Expected explicit 3D face plane placement".into());
            };
            let center = xyz(&step, *origin_id, "CARTESIAN_POINT", scale)?;
            let mut n = normalized(xyz(&step, *norm_id, "DIRECTION", 1.0)?)?;
            let tangent = normalized(xyz(&step, *ref_id, "DIRECTION", 1.0)?)?;
            if length(cross(n, tangent)) <= 1e-8 {
                return Err("STEP plane axes are collinear".into());
            }
            let flip_face = (sense == "F") ^ (!shell_sense);
            if flip_face {
                n = mul(n, -1.0);
            }

            let mut outer_loop_ids: Option<Vec<u64>> = None;
            let mut hole_loops_ids: Vec<Vec<u64>> = Vec::new();
            for bound_ref in bounds {
                let StepVal::Ref(bid) = bound_ref else {
                    return Err("Face bound must be a reference".into());
                };
                let Some(bent) = step.entities.get(bid) else {
                    return Err(format!("Missing STEP bound #{bid}"));
                };
                let is_outer = match bent.name.as_str() {
                    "FACE_OUTER_BOUND" => true,
                    "FACE_BOUND" => false,
                    other => return Err(format!("Unsupported face bound '{other}'")),
                };
                let [StepVal::Str(_), StepVal::Ref(loop_id), StepVal::Enum(bound_orient)] =
                    bent.args.as_slice()
                else {
                    return Err(format!("Invalid STEP bound #{bid}"));
                };
                let mut loop_cps = extract_step_loop_cartesian_ids(&step, *loop_id)?;
                if bound_orient == "F" {
                    loop_cps.reverse();
                }
                if flip_face {
                    loop_cps.reverse();
                }
                if is_outer && outer_loop_ids.is_none() {
                    outer_loop_ids = Some(loop_cps);
                } else {
                    hole_loops_ids.push(loop_cps);
                }
            }
            let Some(outer_cps) = outer_loop_ids else {
                return Err(format!("STEP face #{fid} lacks FACE_OUTER_BOUND"));
            };
            brep_face_count += 1;

            // Load points and enforce planarity against face plane `n`.
            let load_cp_pts = |cps: &[u64]| -> Result<Vec<Point>, String> {
                let mut res = Vec::with_capacity(cps.len());
                for &cp_id in cps {
                    let pt = xyz(&step, cp_id, "CARTESIAN_POINT", scale)?;
                    if dot(n, sub(pt, center)).abs() > tolerance {
                        return Err(format!(
                            "STEP face #{fid} boundary point deviates from plane by > {tolerance:e} m"
                        ));
                    }
                    res.push(pt);
                }
                Ok(res)
            };
            let outer_pts = load_cp_pts(&outer_cps)?;
            let mut hole_pts = Vec::with_capacity(hole_loops_ids.len());
            for h_cps in &hole_loops_ids {
                hole_pts.push(load_cp_pts(h_cps)?);
            }

            let (u, v) = plane_basis(n);
            let outer_area = signed_area_2d_pts(&outer_pts, center, u, v);
            let mut outer_cps = outer_cps;
            let mut outer_pts = outer_pts;
            if outer_area < 0.0 {
                outer_cps.reverse();
                outer_pts.reverse();
            }
            for (h_cps, h_pts) in hole_loops_ids.iter_mut().zip(hole_pts.iter_mut()) {
                if signed_area_2d_pts(h_pts, center, u, v) > 0.0 {
                    h_cps.reverse();
                    h_pts.reverse();
                }
            }

            for (&id, &pt) in outer_cps.iter().zip(&outer_pts) {
                used.insert(id, pt);
            }
            for (h_cps, h_pts) in hole_loops_ids.iter().zip(&hole_pts) {
                for (&id, &pt) in h_cps.iter().zip(h_pts) {
                    used.insert(id, pt);
                }
            }

            if hole_loops_ids.is_empty() && outer_cps.len() == 3 {
                tri_cp_ids.push([outer_cps[0], outer_cps[1], outer_cps[2]]);
            } else {
                let tris = triangulate_step_face_with_holes(
                    &outer_cps,
                    &outer_pts,
                    &hole_loops_ids,
                    &hole_pts,
                    center,
                    u,
                    v,
                )?;
                tri_cp_ids.extend(tris);
            }
            if tri_cp_ids.len() > MAX_STEP_FACETS {
                return Err("STEP triangulation exceeds 400k facet budget".into());
            }
        }
    }

    let cp_to_idx: BTreeMap<u64, u32> = used
        .keys()
        .enumerate()
        .map(|(i, &id)| (id, i as u32))
        .collect();
    let points: Vec<Point> = used.into_values().collect();
    let triangles: Vec<[u32; 3]> = tri_cp_ids
        .into_iter()
        .map(|ids| ids.map(|id| cp_to_idx[&id]))
        .collect();
    check_size(points.len(), triangles.len())?;
    Ok(ParsedStepScene {
        points,
        triangles,
        solid_count,
        brep_face_count,
    })
}

fn extract_step_loop_cartesian_ids(step: &StepFile, loop_id: u64) -> Result<Vec<u64>, String> {
    let Some(ent) = step.entities.get(&loop_id) else {
        return Err(format!("Missing STEP loop #{loop_id}"));
    };
    match ent.name.as_str() {
        "POLY_LOOP" => {
            let [StepVal::Str(_), StepVal::List(verts)] = ent.args.as_slice() else {
                return Err(format!("Invalid POLY_LOOP #{loop_id}"));
            };
            if verts.len() < 3 {
                return Err("POLY_LOOP requires at least 3 vertices".into());
            }
            verts
                .iter()
                .map(|v| match v {
                    StepVal::Ref(id) => Ok(*id),
                    _ => Err("POLY_LOOP entry must be CARTESIAN_POINT reference".into()),
                })
                .collect()
        }
        "EDGE_LOOP" => {
            let [StepVal::Str(_), StepVal::List(edges)] = ent.args.as_slice() else {
                return Err(format!("Invalid EDGE_LOOP #{loop_id}"));
            };
            if edges.len() < 3 {
                return Err("EDGE_LOOP requires at least 3 oriented edges".into());
            }
            let mut cps = Vec::with_capacity(edges.len());
            let mut prev_end: Option<u64> = None;
            for e_ref in edges {
                let StepVal::Ref(oe_id) = e_ref else {
                    return Err("EDGE_LOOP entry must be ORIENTED_EDGE reference".into());
                };
                let [StepVal::Str(_), _, _, StepVal::Ref(ec_id), StepVal::Enum(oe_sense)] =
                    entity(step, *oe_id, "ORIENTED_EDGE")?
                else {
                    return Err(format!("Invalid ORIENTED_EDGE #{oe_id}"));
                };
                let ec_args = entity(step, *ec_id, "EDGE_CURVE")?;
                let [StepVal::Str(_), StepVal::Ref(vp_start), StepVal::Ref(vp_end), _, StepVal::Enum(same_sense)] =
                    ec_args
                else {
                    return Err(format!("Invalid EDGE_CURVE #{ec_id}"));
                };
                let forward = (oe_sense != "F") ^ (same_sense == "F");
                let (v_a, v_b) = if forward {
                    (*vp_start, *vp_end)
                } else {
                    (*vp_end, *vp_start)
                };
                let [StepVal::Str(_), StepVal::Ref(cp_a)] =
                    entity(step, v_a, "VERTEX_POINT")?
                else {
                    return Err(format!("Invalid VERTEX_POINT #{v_a}"));
                };
                let [StepVal::Str(_), StepVal::Ref(cp_b)] =
                    entity(step, v_b, "VERTEX_POINT")?
                else {
                    return Err(format!("Invalid VERTEX_POINT #{v_b}"));
                };
                if let Some(pe) = prev_end {
                    if pe != *cp_a {
                        return Err(format!("Disconnected EDGE_LOOP #{loop_id}"));
                    }
                }
                cps.push(*cp_a);
                prev_end = Some(*cp_b);
            }
            if prev_end != cps.first().copied() {
                return Err(format!("EDGE_LOOP #{loop_id} is not closed"));
            }
            Ok(cps)
        }
        other => Err(format!("Unsupported STEP boundary loop '{other}'")),
    }
}

fn signed_area_2d_pts(pts: &[Point], origin: Point, u: Point, v: Point) -> f64 {
    let mut s = 0.0f64;
    let m = pts.len();
    for i in 0..m {
        let a = sub(pts[i], origin);
        let b = sub(pts[(i + 1) % m], origin);
        s += dot(a, u) * dot(b, v) - dot(b, u) * dot(a, v);
    }
    s * 0.5
}

fn triangulate_step_face_with_holes(
    outer_ids: &[u64],
    outer_pts: &[Point],
    hole_ids: &[Vec<u64>],
    hole_pts: &[Vec<Point>],
    origin: Point,
    u: Point,
    v: Point,
) -> Result<Vec<[u64; 3]>, String> {
    let proj = |p: Point| -> [f64; 2] {
        let d = sub(p, origin);
        [dot(d, u), dot(d, v)]
    };

    let mut ring_ids = outer_ids.to_vec();
    let mut ring_2d: Vec<[f64; 2]> = outer_pts.iter().copied().map(proj).collect();

    // Bridge each hole into the outer loop sorted by rightmost hole vertex (bridge-cut algorithm).
    let mut holes: Vec<(&[u64], Vec<[f64; 2]>)> = hole_ids
        .iter()
        .zip(hole_pts)
        .filter(|(ids, _)| ids.len() >= 3)
        .map(|(ids, pts)| (ids.as_slice(), pts.iter().copied().map(proj).collect()))
        .collect();
    holes.sort_by(|a, b| {
        let max_ax = a.1.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let max_bx = b.1.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        max_bx.total_cmp(&max_ax)
    });

    for (h_ids, h_2d) in holes {
        let (h_best_idx, _) = h_2d
            .iter()
            .enumerate()
            .max_by(|a, b| a.1[0].total_cmp(&b.1[0]))
            .unwrap();
        let hp = h_2d[h_best_idx];

        let mut best_outer = 0usize;
        let mut best_d2 = f64::INFINITY;
        for (oi, &op) in ring_2d.iter().enumerate() {
            let d2 = (op[0] - hp[0]).powi(2) + (op[1] - hp[1]).powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best_outer = oi;
            }
        }
        let m = h_ids.len();
        let mut new_ids = Vec::with_capacity(ring_ids.len() + m + 2);
        let mut new_2d = Vec::with_capacity(ring_2d.len() + m + 2);
        new_ids.extend_from_slice(&ring_ids[..=best_outer]);
        new_2d.extend_from_slice(&ring_2d[..=best_outer]);
        for k in 0..=m {
            let idx = (h_best_idx + k) % m;
            new_ids.push(h_ids[idx]);
            new_2d.push(h_2d[idx]);
        }
        new_ids.push(ring_ids[best_outer]);
        new_2d.push(ring_2d[best_outer]);
        new_ids.extend_from_slice(&ring_ids[best_outer + 1..]);
        new_2d.extend_from_slice(&ring_2d[best_outer + 1..]);
        ring_ids = new_ids;
        ring_2d = new_2d;
    }

    // Ear clip the merged single simple polygon loop.
    let n = ring_ids.len();
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> f64 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut active: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n.saturating_sub(2));
    let mut guard = 0usize;
    let max_iter = n * n + n;
    while active.len() > 3 && guard < max_iter {
        guard += 1;
        let m = active.len();
        let mut clipped = false;
        for i in 0..m {
            let ip = active[(i + m - 1) % m];
            let ic = active[i];
            let inx = active[(i + 1) % m];
            if ring_ids[ip] == ring_ids[ic]
                || ring_ids[ic] == ring_ids[inx]
                || ring_ids[inx] == ring_ids[ip]
            {
                active.remove(i);
                clipped = true;
                break;
            }
            let (a, b, c) = (ring_2d[ip], ring_2d[ic], ring_2d[inx]);
            if orient(a, b, c) <= 1e-14 {
                continue;
            }
            let mut inside = false;
            for &k in &active {
                if k == ip || k == ic || k == inx || ring_ids[k] == ring_ids[ip]
                    || ring_ids[k] == ring_ids[ic]
                    || ring_ids[k] == ring_ids[inx]
                {
                    continue;
                }
                let p = ring_2d[k];
                if orient(a, b, p) >= -1e-12
                    && orient(b, c, p) >= -1e-12
                    && orient(c, a, p) >= -1e-12
                {
                    inside = true;
                    break;
                }
            }
            if !inside {
                tris.push([ring_ids[ip], ring_ids[ic], ring_ids[inx]]);
                active.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if active.len() >= 3 {
        for i in 1..active.len() - 1 {
            let tri = [ring_ids[active[0]], ring_ids[active[i]], ring_ids[active[i + 1]]];
            if tri[0] != tri[1] && tri[1] != tri[2] && tri[2] != tri[0] {
                tris.push(tri);
            }
        }
    }
    Ok(tris)
}

fn verify_step_roundtrip(
    orig_points: &[Point],
    orig_summary: &StepShellSummary,
    parsed: &ParsedStepScene,
    tolerance: f64,
) -> Result<(), String> {
    if parsed.points.len() != orig_points.len() {
        return Err(format!(
            "STEP round-trip vertex count mismatch: {} != {}",
            parsed.points.len(),
            orig_points.len()
        ));
    }
    let max_drift = orig_points
        .iter()
        .zip(&parsed.points)
        .map(|(&a, &b)| length(sub(a, b)))
        .fold(0.0, f64::max);
    if max_drift > tolerance {
        return Err(format!(
            "STEP round-trip vertex drift {max_drift:e} m exceeds {tolerance:e} m"
        ));
    }
    let rt_summary = validate_manifold_shells(&parsed.points, &parsed.triangles, tolerance)?;
    if rt_summary.outer_shells.len() != orig_summary.outer_shells.len()
        || rt_summary.void_shells.len() != orig_summary.void_shells.len()
    {
        return Err("STEP round-trip altered shell/void topology count".into());
    }
    let vol_diff = (rt_summary.total_volume_m3 - orig_summary.total_volume_m3).abs();
    let vol_tol = (orig_summary.total_volume_m3 * 1e-6).max(tolerance * 1e-3);
    if vol_diff > vol_tol {
        return Err(format!(
            "STEP round-trip solid volume mismatch: {vol_diff:e} m^3 exceeds {vol_tol:e}"
        ));
    }
    Ok(())
}

fn entity<'a>(step: &'a StepFile, id: u64, expected: &str) -> Result<&'a [StepVal], String> {
    let Some(StepEntity { name, args }) = step.entities.get(&id) else {
        return Err(format!("Missing STEP entity #{id}"));
    };
    if name != expected {
        return Err(format!("STEP entity #{id} must be {expected}"));
    }
    Ok(args)
}

fn xyz(step: &StepFile, id: u64, kind: &str, scale: f64) -> Result<Point, String> {
    let [StepVal::Str(_), StepVal::List(values)] = entity(step, id, kind)? else {
        return Err(format!("Invalid STEP {kind} coordinates"));
    };
    let [x, y, z] = values.as_slice() else {
        return Err(format!("STEP {kind} needs 3 coordinates"));
    };
    let number = |value: &StepVal| -> Result<f64, String> {
        let n = match value {
            StepVal::Real(v) => *v,
            StepVal::Int(v) => *v as f64,
            _ => return Err("Expected a STEP real coordinate".into()),
        } * scale;
        if !n.is_finite() || n.abs() > 1e6 {
            return Err("STEP coordinate lies outside finite local bounds".into());
        }
        Ok(n)
    };
    Ok([number(x)?, number(y)?, number(z)?])
}

fn step_entities_without_strings(text: &str) -> Result<String, String> {
    let mut clean = String::with_capacity(text.len());
    let mut source = text.chars().peekable();
    let mut quoted = false;
    let mut comment = false;
    while let Some(ch) = source.next() {
        if comment {
            if ch == '*' && source.next_if_eq(&'/').is_some() {
                comment = false;
            }
        } else if quoted {
            if ch == '\'' && source.next_if_eq(&'\'').is_none() {
                quoted = false;
            }
        } else if ch == '/' && source.next_if_eq(&'*').is_some() {
            comment = true;
        } else if ch == '\'' {
            quoted = true;
            clean.push('?');
        } else if !ch.is_whitespace() {
            clean.push(ch.to_ascii_uppercase());
        }
    }
    if quoted || comment {
        return Err("Unclosed STEP string or comment".into());
    }
    if clean.split(';').filter(|row| row.starts_with('#')).count() > MAX_STEP_FACETS * 20 + 256 {
        return Err("STEP entity count exceeds the B-Rep exchange budget".into());
    }
    Ok(clean)
}

fn cad_length_scale(clean: &str, context: u64) -> Result<f64, String> {
    let mut needed = BTreeMap::new();
    let mut context_ids = None;
    for row in clean.split(';') {
        if let Some((id, value)) = row.strip_prefix('#').and_then(|r| r.split_once('=')) {
            let id = id
                .parse::<u64>()
                .map_err(|_| "Invalid STEP entity identifier")?;
            if needed.insert(id, value).is_some() {
                return Err("Duplicate STEP entity identifier".into());
            }
            if id == context {
                let tail = value
                    .strip_prefix("(GEOMETRIC_REPRESENTATION_CONTEXT(3)")
                    .ok_or("Expected a 3D STEP representation context")?;
                let units = tail
                    .split_once("GLOBAL_UNIT_ASSIGNED_CONTEXT((")
                    .and_then(|(_, t)| t.split_once("))"))
                    .map(|(u, _)| u)
                    .ok_or("STEP context lacks explicit units")?;
                context_ids = Some(
                    units
                        .split(',')
                        .map(|u| {
                            u.strip_prefix('#')
                                .and_then(|u| u.parse::<u64>().ok())
                                .ok_or("Invalid STEP unit reference")
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
        }
    }
    let mut scale = None;
    for id in context_ids.ok_or("Missing STEP shape representation context")? {
        let value = *needed.get(&id).ok_or("Missing referenced STEP unit")?;
        let declared = match value {
            "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.))" => Some(1.0),
            "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))" => Some(0.001),
            "(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))" => None,
            "(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())" => None,
            _ => {
                return Err(
                    "STEP context uses a unit outside the admitted metre/millimetre SI profile"
                        .into(),
                )
            }
        };
        if let Some(declared) = declared {
            if scale.replace(declared).is_some() {
                return Err("STEP context declares more than one length unit".into());
            }
        }
    }
    scale.ok_or_else(|| "STEP context has no length unit".into())
}

fn step_receipt(
    bytes: &[u8],
    part: &str,
    operation: &str,
    limit: usize,
    is_convex: bool,
) -> Result<(String, Vec<u8>), String> {
    let hash = format!("{:x}", Sha256::digest(bytes));
    let asset = format!("urn:sha256:{hash}");
    let mut graph = ReceiptGraph::new(&format!("urn:qualia:step:{operation}:v1"));
    graph.fact(
        &asset,
        "https://qualiadb.org/ontology/cad#representsPart",
        part,
    )?;
    graph.fact(
        &asset,
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
        "https://qualiadb.org/ontology/cad#ManifoldBrepAp242Exchange",
    )?;
    graph.fact(
        part,
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
        if is_convex {
            "https://qualiadb.org/ontology/cad#ConvexFacetedSolid"
        } else {
            "https://qualiadb.org/ontology/cad#ManifoldSolidBrep"
        },
    )?;
    Ok((hash, graph.seal(limit)?))
}

#[cfg(test)]
mod manifold_step_tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    fn append_box(
        verts: &mut Vec<[f32; 3]>,
        tris: &mut Vec<[u32; 3]>,
        min: [f32; 3],
        max: [f32; 3],
        invert: bool,
    ) {
        let base = verts.len() as u32;
        let pts = [
            [min[0], min[1], min[2]],
            [max[0], min[1], min[2]],
            [max[0], max[1], min[2]],
            [min[0], max[1], min[2]],
            [min[0], min[1], max[2]],
            [max[0], min[1], max[2]],
            [max[0], max[1], max[2]],
            [min[0], max[1], max[2]],
        ];
        verts.extend_from_slice(&pts);
        let box_tris = [
            [0u32, 3, 2],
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
        for t in box_tris {
            if invert {
                tris.push([base + t[0], base + t[2], base + t[1]]);
            } else {
                tris.push([base + t[0], base + t[1], base + t[2]]);
            }
        }
    }

    fn build_concave_l_bracket() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        // Concave L-shaped polygon in XY extruded along Z in [0, 1]:
        // Vertices 0..6 bottom (z=0), 6..12 top (z=1)
        let poly = [
            [0.0f32, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 2.0],
            [0.0, 2.0],
        ];
        let mut verts = Vec::with_capacity(12);
        for &[x, y] in &poly {
            verts.push([x, y, 0.0]);
        }
        for &[x, y] in &poly {
            verts.push([x, y, 1.0]);
        }
        // Bottom cap at z=0 (clockwise looking from +Z -> downward -Z normal):
        // Splits at [0, 1, 3], [1, 2, 3], [0, 3, 4], [0, 4, 5] reversed!
        let mut tris = vec![
            [0u32, 3, 1],
            [1, 3, 2],
            [0, 4, 3],
            [0, 5, 4],
            // Top cap at z=1 (+Z normal):
            [6, 7, 9],
            [7, 8, 9],
            [6, 9, 10],
            [6, 10, 11],
        ];
        // 6 side quads
        for i in 0..6u32 {
            let j = (i + 1) % 6;
            tris.push([i, j, j + 6]);
            tris.push([i, j + 6, i + 6]);
        }
        (verts, tris)
    }

    #[test]
    fn export_and_import_concave_and_voided_multishell_manifold_solid_brep() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // 1. Concave L-bracket (expected volume = 3.0 m^3, 8 planar B-Rep N-gon faces).
        let (l_pos, l_tris) = build_concave_l_bracket();
        let l_handle = host
            .admit_artifact(TypedArtifact::AttributedMesh(Arc::new(plain_mesh(
                &l_pos.iter().map(|p| point(*p)).collect::<Vec<_>>(),
                l_tris,
            ))))
            .unwrap();

        let mut args = Args::new();
        args.insert("mesh".into(), l_handle);
        args.insert("part_iri".into(), Value::String("urn:qualia:part:l-bracket".into()));
        let res = host.export_step_ap242_brep(&args).unwrap();
        let r = record(&res).unwrap();
        let vol = match r.get("solid_volume_m3") {
            Some(Value::F64(v)) => *v,
            _ => panic!("expected solid_volume_m3"),
        };
        assert!((vol - 3.0).abs() < 1e-5, "expected L-bracket volume 3.0, got {vol}");
        assert_eq!(r.get("brep_face_count"), Some(&Value::U64(8)));
        assert_eq!(
            r.get("geometry_profile"),
            Some(&Value::String("concave_multi_shell_manifold_brep".into()))
        );
        let step_bytes = &host.workspace.encoded(r.get("asset").unwrap()).unwrap().bytes;
        let step_text = std::str::from_utf8(step_bytes).unwrap();
        assert!(step_text.contains("MANIFOLD_SOLID_BREP"));
        assert!(step_text.contains("ADVANCED_FACE"));

        // Import back via step_cad_brep.
        let mut imp_args = Args::new();
        imp_args.insert("source".into(), r.get("asset").unwrap().clone());
        imp_args.insert("part_iri".into(), Value::String("urn:qualia:part:l-bracket-reimport".into()));
        let imp = host.step_cad_brep(&imp_args).unwrap();
        let ir = record(&imp).unwrap();
        let imp_vol = match ir.get("solid_volume_m3") {
            Some(Value::F64(v)) => *v,
            _ => panic!("expected reimported volume"),
        };
        assert!((imp_vol - 3.0).abs() < 1e-5);

        // 2. Multi-shell assembly with enclosed cavity void (`BREP_WITH_VOIDS`) + second solid.
        let mut multi_v = Vec::new();
        let mut multi_t = Vec::new();
        // Outer shell 1: [0..2]^3 (vol = 8.0) with inner void [0.5..1.5]^3 (vol = -1.0) -> net 7.0
        append_box(&mut multi_v, &mut multi_t, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0], false);
        append_box(&mut multi_v, &mut multi_t, [0.5, 0.5, 0.5], [1.5, 1.5, 1.5], true);
        // Second disjoint outer solid [10..11]^3 (vol = 1.0) -> net total = 8.0 m^3!
        append_box(&mut multi_v, &mut multi_t, [10.0, 0.0, 0.0], [11.0, 1.0, 1.0], false);

        let multi_h = host
            .admit_artifact(TypedArtifact::AttributedMesh(Arc::new(plain_mesh(
                &multi_v.iter().map(|p| point(*p)).collect::<Vec<_>>(),
                multi_t,
            ))))
            .unwrap();
        let mut m_args = Args::new();
        m_args.insert("mesh".into(), multi_h);
        m_args.insert("part_iri".into(), Value::String("urn:qualia:part:voided-assembly".into()));
        let m_res = host.export_step_ap242_brep(&m_args).unwrap();
        let mr = record(&m_res).unwrap();
        assert_eq!(mr.get("solid_count"), Some(&Value::U64(2)));
        assert_eq!(mr.get("void_count"), Some(&Value::U64(1)));
        let m_vol = match mr.get("solid_volume_m3") {
            Some(Value::F64(v)) => *v,
            _ => panic!("expected net multi-shell volume"),
        };
        assert!((m_vol - 8.0).abs() < 1e-5, "expected 8.0 m^3, got {m_vol}");
        let m_text =
            std::str::from_utf8(&host.workspace.encoded(mr.get("asset").unwrap()).unwrap().bytes)
                .unwrap();
        assert!(m_text.contains("BREP_WITH_VOIDS"));
        assert!(m_text.contains("MANIFOLD_SOLID_BREP"));
    }
}
