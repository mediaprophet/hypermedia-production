//! Bounded procedural grooming, surface bindings, plant geometry, and authored rigs.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use qualia_core_db::{
    container_10d::skeletal_section::KinematicSolverRegime,
    etalon_render::skeletal::{
        Motor,
        exoskeletal_cuticle::{BicondylarHinge, CuticleSclerite, MAX_EXO_SCLERITES},
        valid_motor,
    },
};
use crate::{Args, AssetHost, Value, fields, integer, list, record, required, text, vector};
use super::{absolute_iri, bounded, norm, rotate_x_to};

impl AssetHost<'_> {
    /// Shell prototypes place their origin at the hinge midpoint, with local X along
    /// the hinge. Landmark coordinates are relative to the parent's rest frame.
    pub(crate) fn synthesize_invertebrate_and_ergonomic_10d(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "assembly_frame",
                "rig_frame",
                "archetypes",
                "sclerites",
                "root_origin_m",
            ],
        )?;
        let frame = required(args, "assembly_frame")?;
        let resource = crate::hmc_pack_and_diff::encoded_resource(self, frame)?;
        if resource.kind != "10d" || resource.bytes.len() > self.limits.resource_bytes {
            return Err("Cuticle assembly requires a bounded .10d frame".into());
        }
        let capacity = Self::assembly_frame_leaf_capacity(&resource.bytes)?.min(MAX_EXO_SCLERITES);
        let rig_frame = required(args, "rig_frame")?;
        let rig_bytes = self.workspace.encoded(rig_frame)?;
        if rig_bytes.kind != "10d" || rig_bytes.bytes.len() > self.limits.resource_bytes {
            return Err("Cuticle companion rig requires an admitted .10d rig frame".into());
        }
        let archetypes = required(args, "archetypes")?;
        let sclerites = list(required(args, "sclerites")?)?;
        if !(2..=capacity).contains(&sclerites.len()) {
            return Err(format!(
                "Cuticle assembly requires 2–{capacity} parent-ordered sclerites"
            ));
        }
        let origin = args
            .get("root_origin_m")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or([0.0; 3]);
        if norm(origin) > 100.0 {
            return Err("Cuticle root origin must be within 100 m".into());
        }
        self.charge(sclerites.len() * 2048, sclerites.len() * 4096)?;
        let mut instances = Vec::with_capacity(sclerites.len());
        let mut joints = Vec::with_capacity(sclerites.len());
        let mut world_motors = Vec::<Motor>::with_capacity(sclerites.len());
        let mut report_rows = Vec::with_capacity(sclerites.len());
        let mut ids = BTreeSet::new();
        for (index, item) in sclerites.iter().enumerate() {
            let row = record(item)?;
            fields(
                row,
                &[
                    "iri",
                    "leaf_key",
                    "parent",
                    "hinge",
                    "thickness_mm",
                    "sclerotization_ratio",
                    "caco3_calcification_ratio",
                    "shell_mass_kg",
                    "shell_length_m",
                    "effective_inertia_kg_m2",
                ],
            )?;
            let iri = text(required(row, "iri")?)?;
            let hash = qualia_core_db::q_hash(iri);
            if !absolute_iri(iri) || hash == 0 || !ids.insert(hash) {
                return Err(
                    "Sclerites must have distinct absolute, nonzero semantic identities".into(),
                );
            }
            let parent = row
                .get("parent")
                .map(|parent| integer(parent, "sclerite parent"))
                .transpose()?;
            let (pose, local_hinge, limits) = match (index, parent, row.get("hinge")) {
                (0, None, None) => (
                    Motor::from_translation(origin[0], origin[1], origin[2]),
                    None,
                    [0.0; 2],
                ),
                (0, _, _) => return Err("Root sclerite may not have a parent or hinge".into()),
                (_, Some(parent), Some(spec)) if parent < index => {
                    let spec = record(spec)?;
                    fields(
                        spec,
                        &[
                            "anterior_m",
                            "posterior_m",
                            "rest_rad",
                            "min_rad",
                            "max_rad",
                        ],
                    )?;
                    let anterior = vector::<3>(required(spec, "anterior_m")?)?;
                    let posterior = vector::<3>(required(spec, "posterior_m")?)?;
                    if norm(anterior) > 10.0 || norm(posterior) > 10.0 {
                        return Err(
                            "Condyle landmarks must lie within 10 m of the parent origin".into(),
                        );
                    }
                    let pi = std::f64::consts::PI;
                    let minimum = bounded(spec, "min_rad", -pi / 2.0, -pi, pi)?;
                    let maximum = bounded(spec, "max_rad", pi / 2.0, -pi, pi)?;
                    let rest = bounded(spec, "rest_rad", 0.0, -pi, pi)?;
                    if minimum >= maximum || !(minimum..=maximum).contains(&rest) {
                        return Err(
                            "Hinge requires ordered limits containing its rest twist".into()
                        );
                    }
                    let hinge = BicondylarHinge {
                        condyle_anterior_m: anterior,
                        condyle_posterior_m: posterior,
                        theta_rad: rest,
                        rest_angle_rad: rest,
                        min_angle_rad: minimum,
                        max_angle_rad: maximum,
                        ..BicondylarHinge::default()
                    };
                    let (axis, pivot, span) = hinge
                        .axis_and_pivot()
                        .map_err(|error| format!("Bicondylar landmarks: {error:?}"))?;
                    let (sin, cos) = (rest / 2.0).sin_cos();
                    let local = Motor::from_rotation_translation(rotate_x_to(axis), pivot).mul(
                        &Motor::from_rotation_translation([cos, sin, 0.0, 0.0], [0.0; 3]),
                    );
                    let placement = world_motors[parent].mul(&local);
                    let hinge_data = serde_json::json!({
                        "axis_parent":axis, "pivot_parent_m":pivot, "span_m":span,
                        "anterior_parent_m":anterior, "posterior_parent_m":posterior,
                        "rest_rad":rest, "limits_rad":[minimum,maximum],
                    });
                    (
                        placement,
                        Some(hinge_data),
                        [minimum - rest, maximum - rest],
                    )
                }
                _ => {
                    return Err(
                        "Each child sclerite needs a preceding parent and bicondylar hinge".into(),
                    );
                }
            };
            if !valid_motor(&pose) {
                return Err("Composed sclerite pose is not a rigid PGA motor".into());
            }
            if limits
                .iter()
                .any(|limit| limit.abs() > std::f64::consts::PI)
            {
                return Err("Hinge limits relative to rest must each lie within ±π".into());
            }
            world_motors.push(pose);
            let shell = CuticleSclerite {
                parent: parent.map(|index| index as u16),
                thickness_mm: bounded(row, "thickness_mm", 0.4, 0.04, 4.0)?,
                sclerotization_ratio: bounded(row, "sclerotization_ratio", 0.9, 0.05, 1.0)?,
                caco3_calcification_ratio: bounded(
                    row,
                    "caco3_calcification_ratio",
                    0.1,
                    0.0,
                    1.0,
                )?,
                shell_mass_kg: bounded(row, "shell_mass_kg", 0.002, 1e-9, 100.0)?,
                effective_inertia_kg_m2: bounded(
                    row,
                    "effective_inertia_kg_m2",
                    1.5e-5,
                    1e-12,
                    100.0,
                )?,
                pose_world: pose,
            };
            let length = bounded(row, "shell_length_m", 0.04, 1e-6, 10.0)?;
            let mut descriptor = Args::from([
                ("iri".into(), Value::String(iri.into())),
                (
                    "swing_twist_rad".into(),
                    Value::List([0.0, 0.0, limits[0], limits[1]].map(Value::F64).into()),
                ),
                (
                    "solver_regime".into(),
                    Value::U64(
                        KinematicSolverRegime::ExoskeletalCuticleShell
                            .as_u8()
                            .into(),
                    ),
                ),
                ("bone_length_m".into(), Value::F64(length)),
                ("segment_mass_kg".into(), Value::F64(shell.shell_mass_kg)),
            ]);
            if let Some(parent) = parent {
                descriptor.insert("parent".into(), Value::U64(parent as u64));
            }
            joints.push(Value::Record(descriptor));
            let pga = [
                pose.r_w, pose.r_x, pose.r_y, pose.r_z, -pose.d_x, -pose.d_y, -pose.d_z, pose.d_w,
            ];
            instances.push(Value::Record(Args::from([
                ("leaf_key".into(), required(row, "leaf_key")?.clone()),
                ("entity_iri".into(), Value::String(iri.into())),
                (
                    "local_pga_motor".into(),
                    Value::List(pga.map(Value::F64).into()),
                ),
            ])));
            report_rows.push(serde_json::json!({
                "iri":iri, "parent":parent, "hinge":local_hinge, "shell_length_m":length,
                "thickness_mm":shell.thickness_mm, "sclerotization_ratio":shell.sclerotization_ratio,
                "caco3_calcification_ratio":shell.caco3_calcification_ratio,
                "shell_mass_kg":shell.shell_mass_kg, "effective_inertia_kg_m2":shell.effective_inertia_kg_m2,
                "shell_rigidity_factor":shell.shell_rigidity_factor(), "assembly_motor":pga,
            }));
        }
        let assembly = self.compose_assembly_10d(&Args::from([
            ("assembly_frame".into(), frame.clone()),
            ("archetypes".into(), archetypes.clone()),
            ("instances".into(), Value::List(instances)),
        ]))?;
        let rig = self.compile_skl2_rig(&Args::from([
            ("source".into(), rig_frame.clone()),
            ("joints".into(), Value::List(joints)),
        ]))?;
        let report = self.encode(
            "json",
            serde_json::to_vec(&serde_json::json!({
                "schema":"qualia-authored-bicondylar-cuticle/1", "sclerites":report_rows,
            }))
            .map_err(|error| error.to_string())?,
        )?;
        let mut output = record(&assembly)?.clone();
        output.extend(record(&rig)?.clone());
        output.insert("report".into(), report);
        Ok(Value::Record(output))
    }
}
