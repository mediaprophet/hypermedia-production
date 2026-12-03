//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use crate::{Args, AssetHost, Value, fields, integer, list, num, record, required, text, vector};
use super::{absolute_iri, dot, mesh, norm, scale, sub, surface_patch, unit};

impl AssetHost<'_> {
    pub(crate) fn validate_topological_body(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["samples"])?;
        let list = list(required(args, "samples")?)?;
        if !(1..=8192).contains(&list.len()) {
            return Err("Require 1–8192 authored radial-layer measurements".into());
        }
        self.charge(list.len() * 128, list.len() * 512)?;
        let mut seen = BTreeSet::new();
        let mut violations = Vec::new();
        let mut cavity_checks = 0;
        for row in list {
            let row = record(row)?;
            fields(
                row,
                &[
                    "entity_iri",
                    "layer_kind",
                    "depth_range",
                    "parent_cavity_iri",
                    "suspension_iri",
                    "max_cavity_sdf_phi_m",
                    "cavity_clearance_eps_m",
                    "max_enthesis_uv_drift_m",
                    "volume_det_f",
                    "enthesis_bindings",
                    "crosses_polyaxial_joint",
                    "retinaculum_iri",
                ],
            )?;
            let id = text(required(row, "entity_iri")?)?;
            let kind = text(required(row, "layer_kind")?)?;
            let [lo, hi] = vector::<2>(required(row, "depth_range")?)?;
            if !absolute_iri(id) || !seen.insert(id) || kind.len() > 64 {
                return Err("Layer measurements require distinct absolute entity IRIs and bounded layer names".into());
            }
            let band = match kind {
                "periosteum_capsule" => Some([0.00, 0.08]),
                "ligament_deep_tendon" => Some([0.05, 0.20]),
                "musculature" => Some([0.15, 0.75]),
                "subcutis_fascia" => Some([0.75, 0.92]),
                "dermis_epidermis" => Some([0.92, 1.00]),
                "internal_organ" => None,
                _ => return Err(format!("Unsupported layer kind {kind}")),
            };
            if lo < 0.0 || hi > 1.0 || lo > hi {
                violations.push(format!(
                    "{id}: normalized depth [{lo}, {hi}] violates [0, 1] or is inverted"
                ));
            }
            if let Some([min, max]) = band {
                if lo < min || hi > max {
                    violations.push(format!(
                        "{id}: depth [{lo}, {hi}] escapes {kind} envelope [{min}, {max}]"
                    ));
                }
            }
            if kind == "internal_organ" {
                for key in ["parent_cavity_iri", "suspension_iri"] {
                    if !row
                        .get(key)
                        .map(text)
                        .transpose()?
                        .is_some_and(absolute_iri)
                    {
                        violations.push(format!("{id}: missing absolute {key}"));
                    }
                }
                for key in ["max_cavity_sdf_phi_m", "cavity_clearance_eps_m"] {
                    if !row.contains_key(key) {
                        violations.push(format!("{id}: absent cavity measurement {key}"));
                    }
                }
            }
            let phi = row.get("max_cavity_sdf_phi_m").map(num).transpose()?;
            let epsilon = row.get("cavity_clearance_eps_m").map(num).transpose()?;
            if let Some(eps) = epsilon {
                if !(0.0 < eps && eps <= 1.0) {
                    return Err("cavity_clearance_eps_m must be in (0, 1] metres".into());
                }
            }
            if let (Some(phi), Some(eps)) = (phi, epsilon) {
                cavity_checks += 1;
                if phi > -eps {
                    violations.push(format!(
                        "{id}: cavity phi {phi:.9} m exceeds -epsilon {:.9} m",
                        -eps
                    ));
                }
            }
            if let Some(drift) = row.get("max_enthesis_uv_drift_m").map(num).transpose()? {
                if !(0.0..=1e-4).contains(&drift) {
                    violations.push(format!(
                        "{id}: enthesis drift {drift:.9} m violates [0, 0.0001] m"
                    ));
                }
            } else if matches!(kind, "musculature" | "ligament_deep_tendon") {
                violations.push(format!(
                    "{id}: absent maximum enthesis UV drift measurement"
                ));
            }
            if let Some(det) = row.get("volume_det_f").map(num).transpose()? {
                if !(0.85..=1.15).contains(&det) {
                    violations.push(format!("{id}: det(F) {det:.9} violates [0.85, 1.15]"));
                }
            } else if kind == "musculature" {
                violations.push(format!("{id}: absent muscular det(F) measurement"));
            }
            if matches!(kind, "musculature" | "ligament_deep_tendon") {
                let bindings = row
                    .get("enthesis_bindings")
                    .map(crate::list)
                    .transpose()?
                    .unwrap_or(&[]);
                if bindings.len() > 64 {
                    return Err("Too many distinct enthesis bindings".into());
                }
                let mut unique = BTreeSet::new();
                for value in bindings {
                    let iri = text(value)?;
                    if !absolute_iri(iri) {
                        return Err("Invalid enthesis reference IRI".into());
                    }
                    unique.insert(iri);
                }
                if unique.len() < 2 {
                    violations.push(format!(
                        "{id}: expected at least 2 distinct enthesis bindings, received {}",
                        unique.len()
                    ));
                }
            }
            let polyaxial = match row.get("crosses_polyaxial_joint") {
                Some(Value::Bool(x)) => *x,
                None => false,
                _ => return Err("crosses_polyaxial_joint must be boolean".into()),
            };
            if polyaxial
                && !row
                    .get("retinaculum_iri")
                    .map(text)
                    .transpose()?
                    .is_some_and(absolute_iri)
            {
                violations.push(format!(
                    "{id}: polyaxial crossing lacks retinaculum reference"
                ));
            }
        }
        let valid = violations.is_empty();
        let report = self.encode(
            "json",
            serde_json::to_vec(&serde_json::json!({
                "schema":"qualia-declared-radial-layer-checks/1", "passed":valid,
                "radial_checks":list.len(), "cavity_checks":cavity_checks, "violations":violations,
            }))
            .map_err(|e| e.to_string())?,
        )?;
        Ok(Value::Record(Args::from([
            ("passed".into(), Value::Bool(valid)),
            ("report".into(), report),
        ])))
    }

    pub(crate) fn bind_enthesis_and_retinaculum(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["source", "target", "origin", "insertion", "pulley"])?;
        let source = mesh(self, required(args, "source")?)?;
        let target = mesh(self, required(args, "target")?)?;
        let mut anchors = Vec::with_capacity(2);
        let mut maximum = 0.0f64;
        let mut endpoints = [(0, [0.0; 3]); 2];
        for (slot, name) in ["origin", "insertion"].into_iter().enumerate() {
            let row = record(required(args, name)?)?;
            fields(row, &["face", "uv", "source_vertex"])?;
            let face = integer(required(row, "face")?, "anchor face")?;
            let index = integer(required(row, "source_vertex")?, "source vertex")?;
            let position = source
                .surface
                .mesh
                .positions
                .get(index)
                .copied()
                .ok_or("Unknown source attachment vertex")?
                .map(f64::from);
            let patch = surface_patch(&target, face, vector(required(row, "uv")?)?)?;
            let drift = norm(sub(position, patch.origin));
            if !drift.is_finite() || drift > 1e-4 {
                return Err(format!(
                    "{name} enthesis drift {drift:.9} m exceeds 0.000100000 m"
                ));
            }
            maximum = maximum.max(drift);
            endpoints[slot] = (index, patch.origin);
            anchors.push(serde_json::json!({
                "role": name, "face": face, "source_vertex": index, "uv": patch.uv,
                "barycentric": patch.weights, "position_m": patch.origin, "drift_m": drift,
            }));
        }
        if endpoints[0].0 == endpoints[1].0 || norm(sub(endpoints[0].1, endpoints[1].1)) <= 1e-6 {
            return Err("Origin and insertion must bind distinct attachment points".into());
        }
        let pulley = args
            .get("pulley")
            .map(|value| {
                let row = record(value)?;
                fields(
                    row,
                    &[
                        "center_m",
                        "axis",
                        "major_radius_m",
                        "tube_radius_m",
                        "guide_points_m",
                    ],
                )?;
                let center = vector::<3>(required(row, "center_m")?)?;
                let axis = unit(vector::<3>(required(row, "axis")?)?)
                    .ok_or("Pulley axis has zero length")?;
                let major = num(required(row, "major_radius_m")?)?;
                let tube = num(required(row, "tube_radius_m")?)?;
                let points = list(required(row, "guide_points_m")?)?;
                if !(0.000001..=1.0).contains(&tube)
                    || major <= tube
                    || major > 10.0
                    || !(2..=4096).contains(&points.len())
                {
                    return Err(
                        "Pulley requires a valid ring torus and 2–4096 contact samples".into(),
                    );
                }
                self.charge(points.len() * 64, 0)?;
                let mut worst = f64::NEG_INFINITY;
                for point in points {
                    let d = sub(vector::<3>(point)?, center);
                    let h = dot(d, axis);
                    let radius = norm(sub(d, scale(axis, h)));
                    let distance = (radius - major).hypot(h) - tube;
                    if !distance.is_finite() {
                        return Err("Pulley contact distance exceeds numeric range".into());
                    }
                    worst = worst.max(distance);
                }
                if !worst.is_finite() || worst > 1e-4 {
                    return Err(format!("Pulley guide exceeds the channel by {worst:.9} m"));
                }
                Ok(
                    serde_json::json!({"center_m":center,"axis":axis,"major_radius_m":major,
                "tube_radius_m":tube,"samples":points.len(),"max_signed_distance_m":worst}),
                )
            })
            .transpose()?;
        self.charge(512, 2048)?;
        let report = self.encode(
            "json",
            serde_json::to_vec(&serde_json::json!({
                "schema":"qualia-surface-enthesis-binding/1", "anchors":anchors, "pulley":pulley,
                "max_uv_drift_m":maximum,
            }))
            .map_err(|e| e.to_string())?,
        )?;
        Ok(Value::Record(Args::from([
            ("binding".into(), report),
            ("max_uv_drift_m".into(), Value::F64(maximum)),
        ])))
    }
}
