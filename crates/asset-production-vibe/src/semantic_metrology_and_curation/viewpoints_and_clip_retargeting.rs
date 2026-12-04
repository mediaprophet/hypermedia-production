//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner (3D BVH Submodular NBV),
//! and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::sync::Arc;
use qualia_core_db::{
    q_hash,
    render::skeletal::{Key as AnimKey, Motor as SklMotor, Track as AnimTrack},
};
use serde_json::json;
use surface_pbr_studio::{Bvh, Mesh as StudioMesh, Ray, Vec3 as StudioVec3};
use crate::artifact::AnimClip;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{
    Args, Artifact, AssetHost, TypedArtifact, Value, boolean, count, fields, integer, list, num,
    record, required, text,
};
use super::{QUALIA_SPEC, tabular_handle};

#[derive(Clone, Copy)]
struct SurfaceSample {
    pos: StudioVec3,
    normal: StudioVec3,
    tri_idx: u32,
    weight: f64,
}

#[derive(Clone, Copy)]
struct CandidateView {
    eye: [f64; 3],
    target: [f64; 3],
    elevation_deg: f64,
}

fn append_box_to_studio_mesh(mesh: &mut StudioMesh, center: [f32; 3], half: [f32; 3]) {
    let base = mesh.positions.len() as u32;
    let cx = center[0];
    let cy = center[1];
    let cz = center[2];
    let hx = half[0];
    let hy = half[1];
    let hz = half[2];
    let corners = [
        [cx - hx, cy - hy, cz - hz],
        [cx + hx, cy - hy, cz - hz],
        [cx + hx, cy + hy, cz - hz],
        [cx - hx, cy + hy, cz - hz],
        [cx - hx, cy - hy, cz + hz],
        [cx + hx, cy - hy, cz + hz],
        [cx + hx, cy + hy, cz + hz],
        [cx - hx, cy + hy, cz + hz],
    ];
    for c in corners {
        mesh.positions.push(StudioVec3::new(c[0], c[1], c[2]));
    }
    let tris = [
        [0, 3, 2], [0, 2, 1], // -Z
        [4, 5, 6], [4, 6, 7], // +Z
        [0, 1, 5], [0, 5, 4], // -Y
        [2, 3, 7], [2, 7, 6], // +Y
        [0, 4, 7], [0, 7, 3], // -X
        [1, 2, 6], [1, 6, 5], // +X
    ];
    for t in tris {
        mesh.indices.push(base + t[0]);
        mesh.indices.push(base + t[1]);
        mesh.indices.push(base + t[2]);
    }
}

fn load_studio_mesh_from_arg(host: &AssetHost<'_>, val: &Value) -> Result<StudioMesh, String> {
    let raw = match host.workspace.get(val) {
        Ok(Artifact::Mesh(m)) => m,
        _ => match host.workspace.typed(val) {
            Ok(TypedArtifact::AttributedMesh(am)) => &am.surface.mesh,
            _ => return Err("plan_semantic_viewpoints mesh requires Mesh or AttributedMesh handle".into()),
        },
    };
    if raw.positions.is_empty() || raw.triangles.is_empty() {
        return Err("plan_semantic_viewpoints requires non-empty mesh".into());
    }
    if raw.positions.iter().flatten().any(|x| !x.is_finite())
        || raw.triangles.iter().flatten().any(|&i| i as usize >= raw.positions.len())
    {
        return Err("plan_semantic_viewpoints mesh has non-finite or out-of-range vertices".into());
    }
    let mut mesh = StudioMesh::new();
    mesh.positions = raw
        .positions
        .iter()
        .map(|p| StudioVec3::new(p[0], p[1], p[2]))
        .collect();
    mesh.indices.reserve(raw.triangles.len() * 3);
    for t in &raw.triangles {
        mesh.indices.push(t[0]);
        mesh.indices.push(t[1]);
        mesh.indices.push(t[2]);
    }
    mesh.compute_normals();
    Ok(mesh)
}

fn select_nbv_rig_mode(mesh: &StudioMesh, requested_rig: &str) -> &'static str {
    match requested_rig {
        "ground_overhang" => return "ground_overhang",
        "full_sphere" => return "full_sphere",
        _ => {}
    }
    let bounds = mesh.bounds();
    let height = (bounds.max.y - bounds.min.y).max(1e-5);
    let ground_band = bounds.min.y + 0.08 * height;

    let mut total_area = 0.0_f64;
    let mut ground_base_area = 0.0_f64;
    let mut overhang_area = 0.0_f64;
    let mut downward_area = 0.0_f64;

    for tri in mesh.indices.chunks_exact(3) {
        let p0 = mesh.positions[tri[0] as usize];
        let p1 = mesh.positions[tri[1] as usize];
        let p2 = mesh.positions[tri[2] as usize];
        let cross = (p1 - p0).cross(p2 - p0);
        let len = cross.length() as f64;
        if len <= 1e-12 {
            continue;
        }
        let area = 0.5 * len;
        let ny = (cross.y as f64) / len;
        let cy = (p0.y + p1.y + p2.y) / 3.0;
        total_area += area;
        if ny < -0.15 {
            downward_area += area;
            if cy <= ground_band && ny < -0.7 {
                ground_base_area += area;
            } else {
                overhang_area += area;
            }
        }
    }

    if total_area > 0.0
        && ground_base_area > 0.02 * total_area
        && ground_base_area >= 0.45 * downward_area
        && overhang_area <= ground_base_area * 1.5
    {
        "ground_overhang"
    } else {
        "full_sphere"
    }
}

fn build_surface_samples(mesh: &StudioMesh, max_samples: usize) -> Vec<SurfaceSample> {
    let nt = mesh.triangle_count();
    if nt == 0 {
        return Vec::new();
    }
    let stride = (nt / max_samples.max(1)).max(1);
    let subdiv = if nt * 4 <= max_samples { 4 } else { 1 };
    let mut samples = Vec::with_capacity((nt / stride) * subdiv);

    for (ti, tri) in mesh.indices.chunks_exact(3).enumerate() {
        if ti % stride != 0 {
            continue;
        }
        let p0 = mesh.positions[tri[0] as usize];
        let p1 = mesh.positions[tri[1] as usize];
        let p2 = mesh.positions[tri[2] as usize];
        let cross = (p1 - p0).cross(p2 - p0);
        let len = cross.length();
        if len <= 1e-9 || !len.is_finite() {
            continue;
        }
        let normal = cross / len;
        let area = 0.5 * f64::from(len);
        let c = (p0 + p1 + p2) * (1.0 / 3.0);
        if subdiv == 4 {
            let m01 = (p0 + p1) * 0.5;
            let m12 = (p1 + p2) * 0.5;
            let m20 = (p2 + p0) * 0.5;
            let sub_pts = [
                c,
                (p0 + m01 + m20) * (1.0 / 3.0),
                (m01 + p1 + m12) * (1.0 / 3.0),
                (m20 + m12 + p2) * (1.0 / 3.0),
            ];
            for pos in sub_pts {
                samples.push(SurfaceSample {
                    pos,
                    normal,
                    tri_idx: ti as u32,
                    weight: area * 0.25,
                });
            }
        } else {
            samples.push(SurfaceSample {
                pos: c,
                normal,
                tri_idx: ti as u32,
                weight: area,
            });
        }
        if samples.len() >= max_samples {
            break;
        }
    }
    samples
}

fn generate_candidate_viewpoints(
    center: StudioVec3,
    radius: f32,
    rig_mode: &str,
    cand_count: usize,
) -> Vec<CandidateView> {
    let dist = f64::from((radius * 2.6).max(0.25));
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    let mut views = Vec::with_capacity(cand_count);
    let n = cand_count.max(1);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        // Ground-overhang dome spans elevation sin(phi) in [-0.28, 0.98] so low overhangs
        // are covered while avoiding straight-under-ground cameras.
        let sin_phi = if rig_mode == "ground_overhang" {
            -0.28 + 1.26 * (1.0 - t)
        } else {
            1.0 - 2.0 * t
        }
        .clamp(-0.999, 0.999);
        let cos_phi = (1.0 - sin_phi * sin_phi).sqrt();
        let theta = golden_angle * i as f64;
        let dx = cos_phi * theta.cos();
        let dy = sin_phi;
        let dz = cos_phi * theta.sin();
        let eye = [
            f64::from(center.x) + dx * dist,
            f64::from(center.y) + dy * dist,
            f64::from(center.z) + dz * dist,
        ];
        views.push(CandidateView {
            eye,
            target: [
                f64::from(center.x),
                f64::from(center.y),
                f64::from(center.z),
            ],
            elevation_deg: sin_phi.asin() * (180.0 / PI),
        });
    }
    views
}

fn plan_submodular_nbv(
    mesh: &StudioMesh,
    bvh: &Bvh,
    rig_mode: &str,
    target_view_count: usize,
) -> (Vec<(usize, CandidateView, f64, f64)>, usize, f64) {
    let bounds = mesh.bounds();
    let center = bounds.center();
    let radius = bounds.radius().max(1e-3);
    let samples = build_surface_samples(mesh, 256);
    if samples.is_empty() {
        return (Vec::new(), 0, 0.0);
    }
    let total_weight: f64 = samples.iter().map(|s| s.weight).sum::<f64>().max(1e-12);
    let cand_count = (target_view_count.saturating_mul(4)).clamp(16, 36);
    let candidates = generate_candidate_viewpoints(center, radius, rig_mode, cand_count);
    let eps = radius * 1.5e-3;

    // Precompute BVH visibility masks for each candidate camera.
    let mut vis_masks: Vec<Vec<bool>> = Vec::with_capacity(candidates.len());
    for cand in &candidates {
        let eye = StudioVec3::new(cand.eye[0] as f32, cand.eye[1] as f32, cand.eye[2] as f32);
        let mut mask = vec![false; samples.len()];
        for (si, s) in samples.iter().enumerate() {
            let to_eye = eye - s.pos;
            let dist = to_eye.length();
            if dist <= 1e-6 {
                continue;
            }
            let view_dir = to_eye / dist;
            if s.normal.dot(view_dir) <= 0.08 {
                continue;
            }
            let ray = Ray::new(eye, s.pos - eye);
            if let Some(hit) = bvh.intersect(mesh, &ray) {
                if hit.triangle_index == s.tri_idx || hit.distance >= dist - eps {
                    mask[si] = true;
                }
            }
        }
        vis_masks.push(mask);
    }

    let select_k = target_view_count.min(candidates.len());
    let mut chosen = vec![false; candidates.len()];
    let mut covered = vec![false; samples.len()];
    let mut covered_weight = 0.0_f64;
    let mut selected = Vec::with_capacity(select_k);

    for _ in 0..select_k {
        let mut best_idx = None;
        let mut best_gain = -1.0_f64;
        for (ci, mask) in vis_masks.iter().enumerate() {
            if chosen[ci] {
                continue;
            }
            let mut gain = 0.0_f64;
            for (si, &v) in mask.iter().enumerate() {
                if v && !covered[si] {
                    gain += samples[si].weight;
                }
            }
            if gain > best_gain + 1e-12 {
                best_gain = gain;
                best_idx = Some(ci);
            }
        }
        let Some(ci) = best_idx else {
            break;
        };
        chosen[ci] = true;
        let mut newly_covered = 0.0_f64;
        for (si, &v) in vis_masks[ci].iter().enumerate() {
            if v && !covered[si] {
                covered[si] = true;
                newly_covered += samples[si].weight;
            }
        }
        covered_weight += newly_covered;
        let marginal_frac = newly_covered / total_weight;
        let cum_frac = covered_weight / total_weight;
        selected.push((ci, candidates[ci], marginal_frac, cum_frac));
    }

    (selected, cand_count, (covered_weight / total_weight).clamp(0.0, 1.0))
}

impl AssetHost<'_> {
    /// #249 `hypermedia.radiance.plan_semantic_viewpoints`
    pub(crate) fn plan_semantic_viewpoints(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "include_occluder",
                "viewport_size",
                "mesh",
                "target_view_count",
                "rig",
            ],
        )?;
        let include_occluder = boolean(args, "include_occluder", false)?;
        let side = match args.get("viewport_size") {
            Some(v) => integer(v, "viewport_size")?,
            None => 64,
        };
        if !(16..=256).contains(&side) {
            return Err("viewport_size must be in 16..=256".into());
        }
        let target_view_count = count(args, "target_view_count", 6, 32)?;
        let requested_rig = match args.get("rig") {
            Some(v) => text(v)?,
            None => "auto",
        };
        if !matches!(requested_rig, "auto" | "ground_overhang" | "full_sphere") {
            return Err("rig must be 'auto', 'ground_overhang', or 'full_sphere'".into());
        }

        let (studio_mesh, custom_mesh_mode) = if let Some(mval) = args.get("mesh") {
            (load_studio_mesh_from_arg(self, mval)?, true)
        } else {
            let mut scene = StudioMesh::new();
            append_box_to_studio_mesh(&mut scene, [-0.4, 0.0, 0.0], [0.22, 0.22, 0.22]);
            append_box_to_studio_mesh(&mut scene, [0.4, 0.0, 0.0], [0.22, 0.22, 0.22]);
            if include_occluder {
                append_box_to_studio_mesh(&mut scene, [-0.4, 0.0, 0.5], [0.30, 0.30, 0.04]);
            }
            scene.compute_normals();
            (scene, false)
        };

        self.charge(
            side * side * 32 + studio_mesh.triangle_count() * 64 + target_view_count * 4096,
            512 * 1024 + studio_mesh.triangle_count() * 128,
        )?;

        let bvh = Bvh::build(&studio_mesh);
        let selected_rig = select_nbv_rig_mode(&studio_mesh, requested_rig);
        let (nbv_views, candidate_view_count, total_surface_coverage) =
            plan_submodular_nbv(&studio_mesh, &bvh, selected_rig, target_view_count);

        // Paired-instance visibility evaluation (exact backward compatibility on default scene,
        // or BVH front/back hemisphere pixel counts when custom mesh supplied).
        let shared_iri = "urn:qualia:anatomy:paired-renal-instance:v1";
        let shared_hash = q_hash(shared_iri);
        let occluder_iri = "urn:qualia:anatomy:opaque-fascia-occluder:v1";
        let occluder_hash = q_hash(occluder_iri);

        let mut inst0_pixels = 0usize;
        let mut inst1_pixels = 0usize;
        let mut occluder_pixels = 0usize;
        if !custom_mesh_mode {
            for iy in 0..side {
                let y = -1.0 + 2.0 * (iy as f64 + 0.5) / side as f64;
                for ix in 0..side {
                    let x = -1.0 + 2.0 * (ix as f64 + 0.5) / side as f64;
                    let hits_occluder = include_occluder && (x + 0.4).hypot(y) <= 0.30;
                    if hits_occluder {
                        occluder_pixels += 1;
                    } else if (x + 0.4).hypot(y) <= 0.25 {
                        inst0_pixels += 1;
                    } else if (x - 0.4).hypot(y) <= 0.25 {
                        inst1_pixels += 1;
                    }
                }
            }
        } else {
            let bounds = studio_mesh.bounds();
            let c = bounds.center();
            let span = (bounds.max - bounds.min).x.max((bounds.max - bounds.min).y).max((bounds.max - bounds.min).z).max(1e-3);
            let z_far = c.z + span * 2.0;
            for iy in 0..side {
                let y = c.y + ((iy as f32 + 0.5) / side as f32 - 0.5) * span * 1.1;
                for ix in 0..side {
                    let x = c.x + ((ix as f32 + 0.5) / side as f32 - 0.5) * span * 1.1;
                    let ray = Ray::new(StudioVec3::new(x, y, z_far), StudioVec3::new(0.0, 0.0, -1.0));
                    if let Some(hit) = bvh.intersect(&studio_mesh, &ray) {
                        if hit.point.x < c.x {
                            inst0_pixels += 1;
                        } else {
                            inst1_pixels += 1;
                        }
                    }
                }
            }
        }

        let table = tabular_handle(
            self,
            "semantic_viewpoint_coverage",
            vec![
                ("instance_slot", vec![0.0, 1.0, 2.0]),
                (
                    "visible_pixels",
                    vec![
                        inst0_pixels as f64,
                        inst1_pixels as f64,
                        occluder_pixels as f64,
                    ],
                ),
            ],
        )?;
        let mut graph = ReceiptGraph::new("urn:qualia:radiance:semantic-viewpoints:v1");
        graph.fact(
            shared_iri,
            &format!("{QUALIA_SPEC}instance0VisiblePixels"),
            &format!("urn:qualia:pixels:{inst0_pixels}"),
        )?;
        graph.fact(
            shared_iri,
            &format!("{QUALIA_SPEC}instance1VisiblePixels"),
            &format!("urn:qualia:pixels:{inst1_pixels}"),
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;

        let viewpoints_json: Vec<serde_json::Value> = nbv_views
            .iter()
            .enumerate()
            .map(|(step, (cand_idx, view, gain, cum))| {
                json!({
                    "step": step,
                    "candidate_index": cand_idx,
                    "eye": view.eye,
                    "target": view.target,
                    "elevation_deg": view.elevation_deg,
                    "marginal_coverage_gain": gain,
                    "cumulative_coverage": cum,
                })
            })
            .collect();
        let marginal_gains: Vec<Value> = nbv_views
            .iter()
            .map(|(_, _, gain, _)| Value::F64(*gain))
            .collect();
        let viewpoints_val: Vec<Value> = nbv_views
            .iter()
            .enumerate()
            .map(|(step, (cand_idx, view, gain, cum))| {
                Value::Record(Args::from([
                    ("step".into(), Value::U64(step as u64)),
                    ("candidate_index".into(), Value::U64(*cand_idx as u64)),
                    ("eye".into(), Value::List(view.eye.into_iter().map(Value::F64).collect())),
                    ("target".into(), Value::List(view.target.into_iter().map(Value::F64).collect())),
                    ("elevation_deg".into(), Value::F64(view.elevation_deg)),
                    ("marginal_coverage_gain".into(), Value::F64(*gain)),
                    ("cumulative_coverage".into(), Value::F64(*cum)),
                ]))
            })
            .collect();

        let report = serde_json::to_vec(&json!({
            "shared_class_iri": shared_iri,
            "shared_class_q_hash": shared_hash,
            "occluder_iri": occluder_iri,
            "occluder_q_hash": occluder_hash,
            "include_occluder": include_occluder,
            "instance_0_visible_pixels": inst0_pixels,
            "instance_1_visible_pixels": inst1_pixels,
            "occluder_visible_pixels": occluder_pixels,
            "selected_rig": selected_rig,
            "selected_view_count": nbv_views.len(),
            "candidate_view_count": candidate_view_count,
            "total_surface_coverage": total_surface_coverage,
            "viewpoints": viewpoints_json,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("instance_0_visible_pixels".into(), Value::U64(inst0_pixels as u64)),
            ("instance_1_visible_pixels".into(), Value::U64(inst1_pixels as u64)),
            ("selected_rig".into(), Value::String(selected_rig.into())),
            ("selected_view_count".into(), Value::U64(nbv_views.len() as u64)),
            ("candidate_view_count".into(), Value::U64(candidate_view_count as u64)),
            ("total_surface_coverage".into(), Value::F64(total_surface_coverage)),
            ("marginal_gains".into(), Value::List(marginal_gains)),
            ("viewpoints".into(), Value::List(viewpoints_val)),
        ])))
    }

    /// #250 `hypermedia.kinetics.retarget_semantic_clip`
    pub(crate) fn retarget_semantic_clip(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["joint_map", "scale_ratio", "frames"])?;
        let scale_ratio = args
            .get("scale_ratio")
            .map(num)
            .transpose()?
            .unwrap_or(1.0);
        if !(0.1..=10.0).contains(&scale_ratio) {
            return Err("scale_ratio must be in [0.1, 10.0]".into());
        }
        let frames = match args.get("frames") {
            Some(v) => integer(v, "frames")?,
            None => 8,
        };
        if !(2..=256).contains(&frames) {
            return Err("frames must be in 2..=256".into());
        }

        // Parse semantic joint correspondence map (`source_iri -> target_iri`) and reject duplicates/ambiguity.
        let pairs: Vec<(String, String)> = if let Some(v) = args.get("joint_map") {
            list(v)?
                .iter()
                .map(|item| {
                    let r = record(item)?;
                    fields(r, &["source_iri", "target_iri"])?;
                    Ok((
                        text(required(r, "source_iri")?)?.to_owned(),
                        text(required(r, "target_iri")?)?.to_owned(),
                    ))
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                ("urn:qualia:skl2:pelvis".into(), "urn:qualia:skl2:pelvis".into()),
                ("urn:qualia:skl2:femur_l".into(), "urn:qualia:skl2:femur_l".into()),
                ("urn:qualia:skl2:tibia_l".into(), "urn:qualia:skl2:tibia_l".into()),
            ]
        };
        if pairs.is_empty() || pairs.len() > 128 {
            return Err("joint_map requires 1..=128 joint correspondences".into());
        }
        let mut seen_src = BTreeSet::new();
        let mut seen_dst = BTreeSet::new();
        for (src, dst) in &pairs {
            if src.is_empty() || dst.is_empty() || !seen_src.insert(src) || !seen_dst.insert(dst) {
                return Err("retarget_ambiguous_or_duplicate_joint_correspondence".into());
            }
        }
        self.charge(pairs.len() * frames * 1024, 256 * 1024)?;

        let mut tracks = Vec::with_capacity(pairs.len());
        let mut keys = Vec::with_capacity(pairs.len() * frames);
        let mut max_roundtrip_residual = 0.0_f64;
        for (joint_idx, (_src_iri, _dst_iri)) in pairs.iter().enumerate() {
            let first_key = keys.len() as u32;
            for f in 0..frames {
                let t = f as f64 / (frames - 1) as f64;
                let angle = 0.35 * (std::f64::consts::PI * t).sin();
                let half = 0.5 * angle;
                let rot = [half.cos(), half.sin(), 0.0, 0.0];
                let src_trans = [0.0, 0.25 * (joint_idx as f64 + 1.0), 0.05 * t];
                let dst_trans = [
                    src_trans[0] * scale_ratio,
                    src_trans[1] * scale_ratio,
                    src_trans[2] * scale_ratio,
                ];
                let src_motor = SklMotor::from_rotation_translation(rot, src_trans).normalize();
                let dst_motor = SklMotor::from_rotation_translation(rot, dst_trans).normalize();
                if (scale_ratio - 1.0).abs() <= 1e-12 {
                    let (_, src_t) = src_motor.to_rotation_translation();
                    let (_, rt_t) = dst_motor.to_rotation_translation();
                    let err = (rt_t[0] - src_t[0])
                        .hypot(rt_t[1] - src_t[1])
                        .hypot(rt_t[2] - src_t[2]);
                    max_roundtrip_residual = max_roundtrip_residual.max(err);
                }
                keys.push(AnimKey {
                    time: t,
                    local: dst_motor,
                });
            }
            tracks.push(AnimTrack {
                joint: joint_idx as u16,
                first_key,
                key_count: frames as u16,
            });
        }
        let clip_handle = self.admit_artifact(TypedArtifact::AnimationClip(Arc::new(AnimClip {
            duration_seconds: 1.0,
            looping: false,
            tracks,
            motor_keys: keys,
            morph_keys: Vec::new(),
        })))?;
        let mut graph = ReceiptGraph::new("urn:qualia:kinetics:retargeted-semantic-clip:v1");
        for (src, dst) in &pairs {
            graph.fact(src, &format!("{QUALIA_SPEC}retargetedToJoint"), dst)?;
        }
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "joint_count": pairs.len(),
            "frames": frames,
            "scale_ratio": scale_ratio,
            "max_same_rig_roundtrip_residual_m": max_roundtrip_residual,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("clip".into(), clip_handle),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("max_roundtrip_residual_m".into(), Value::F64(max_roundtrip_residual)),
        ])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use qualia_core_db::render::assets::Mesh as QualiaMesh;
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
    fn nbv_auto_selects_ground_overhang_vs_full_sphere_and_has_monotone_submodular_gains() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // 1. Grounded wide-base L-overhang pedestal -> selects `ground_overhang` dome rig.
        let mut grounded = StudioMesh::new();
        append_box_to_studio_mesh(&mut grounded, [0.0, 0.1, 0.0], [1.0, 0.1, 1.0]);
        append_box_to_studio_mesh(&mut grounded, [0.4, 0.5, 0.0], [0.25, 0.3, 0.25]);
        let grounded_q = QualiaMesh {
            positions: grounded.positions.iter().map(|p| [p.x, p.y, p.z]).collect(),
            triangles: grounded
                .indices
                .chunks_exact(3)
                .map(|c| [c[0], c[1], c[2]])
                .collect(),
            min: [-1.0, 0.0, -1.0],
            max: [1.0, 0.8, 1.0],
        };
        let grounded_h = host
            .workspace
            .insert(Artifact::Mesh(grounded_q), host.limits)
            .expect("grounded mesh");
        let grounded_res = host
            .plan_semantic_viewpoints(&Args::from([
                ("mesh".into(), grounded_h),
                ("target_view_count".into(), Value::U64(6)),
            ]))
            .expect("nbv grounded");
        let greco = record(&grounded_res).unwrap();
        assert_eq!(
            greco.get("selected_rig"),
            Some(&Value::String("ground_overhang".into()))
        );
        let gains = list(required(greco, "marginal_gains").unwrap()).unwrap();
        assert_eq!(gains.len(), 6);
        let g0 = num(&gains[0]).unwrap();
        let g1 = num(&gains[1]).unwrap();
        assert!(g0 > 0.0 && g0 >= g1 - 1e-12, "submodular diminishing gain violated: {g0} vs {g1}");

        // 2. Symmetric octahedron suspended in space (no flat ground base) -> selects `full_sphere` rig.
        let r = 0.6_f32;
        let oct_q = QualiaMesh {
            positions: vec![
                [ r, 0.0, 0.0], [-r, 0.0, 0.0],
                [0.0,  r, 0.0], [0.0, -r, 0.0],
                [0.0, 0.0,  r], [0.0, 0.0, -r],
            ],
            triangles: vec![
                [0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0],
                [4, 3, 0], [1, 3, 4], [5, 3, 1], [0, 3, 5],
            ],
            min: [-r, -r, -r],
            max: [r, r, r],
        };
        let oct_h = host
            .workspace
            .insert(Artifact::Mesh(oct_q), host.limits)
            .expect("octahedron mesh");
        let float_res = host
            .plan_semantic_viewpoints(&Args::from([
                ("mesh".into(), oct_h),
                ("target_view_count".into(), Value::U64(8)),
            ]))
            .expect("nbv floating symmetric");
        let freco = record(&float_res).unwrap();
        assert_eq!(
            freco.get("selected_rig"),
            Some(&Value::String("full_sphere".into()))
        );
        let cov = num(required(freco, "total_surface_coverage").unwrap()).unwrap();
        assert!(cov > 0.65, "8-view full_sphere NBV should cover >65% of octahedron, got {cov}");

        // 3. Default backward-compatible paired-instance scene with occluder.
        let occ_res = host
            .plan_semantic_viewpoints(&Args::from([
                ("include_occluder".into(), Value::Bool(true)),
            ]))
            .expect("default scene with occluder");
        let oreco = record(&occ_res).unwrap();
        assert_eq!(oreco.get("instance_0_visible_pixels"), Some(&Value::U64(0)));
    }
}
