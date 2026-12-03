//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::sync::Arc;
use crate::{
    Args, AssetHost, TypedArtifact, Value,
    artifact::{CurveGroomBundle, CurveStrand},
    count, fields, integer, list, record, required, vector,
};
use super::{add, bounded, dot, mesh, norm, pack_position, resample_by_length, scale, sub, surface_patch};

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
            ],
        )?;
        let skin = mesh(self, required(args, "skin")?)?;
        let guides = list(required(args, "guides")?)?;
        let roots = list(required(args, "roots")?)?;
        let samples = count(args, "samples", 24, 128)?;
        if !(1..=256).contains(&guides.len()) || !(1..=4096).contains(&roots.len()) || samples < 2 {
            return Err("Groom requires 1–256 guides, 1–4096 roots and 2–128 samples".into());
        }
        let clump = bounded(args, "clump", 0.0, 0.0, 1.0)?;
        let curl_radius = bounded(args, "curl_radius_m", 0.0, 0.0, 0.1)?;
        let curl_turns = bounded(args, "curl_turns", 0.0, -12.0, 12.0)?;
        self.charge(
            guides.len() * 1024 + roots.len() * (guides.len() * 24 + samples * 100),
            (guides.len() * 256 + roots.len() * samples) * 32,
        )?;
        let mut guides_in_chart = Vec::with_capacity(guides.len());
        for item in guides {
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
            guides_in_chart.push((face, patch, local));
        }
        let mut strands = Vec::with_capacity(roots.len());
        for item in roots {
            let row = record(item)?;
            fields(row, &["face", "uv"])?;
            let face = integer(required(row, "face")?, "follicle face")?;
            let root = surface_patch(&skin, face, vector(required(row, "uv")?)?)?;
            // A face is the interpolation chart. Seams and overlapping UV islands
            // are never allowed to pull strands through an unrelated surface.
            let mut nearest = guides_in_chart
                .iter()
                .filter(|(f, _, _)| *f == face)
                .map(|(_, p, curve)| (norm(sub(root.origin, p.origin)), p, curve))
                .collect::<Vec<_>>();
            nearest.sort_by(|a, b| a.0.total_cmp(&b.0));
            nearest.truncate(4);
            if nearest.is_empty() {
                return Err(format!("Follicle face {face} has no authored guide"));
            }
            if nearest[0].0 <= 1e-9 {
                nearest.truncate(1);
            }
            let total = nearest
                .iter()
                .map(|(d, _, _)| 1.0 / d.max(1e-9))
                .sum::<f64>();
            let attract = sub(nearest[0].1.origin, root.origin);
            let mut positions = Vec::with_capacity(samples);
            for i in 0..samples {
                let t = i as f64 / (samples - 1) as f64;
                let dim = nearest.iter().fold([0.0; 3], |s, (d, _, local)| {
                    add(s, scale(local[i], 1.0 / (d.max(1e-9) * total)))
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
                positions.push(pack_position(p)?);
            }
            strands.push(CurveStrand {
                root_uv: Some(root.uv.map(|x| x as f32)),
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
