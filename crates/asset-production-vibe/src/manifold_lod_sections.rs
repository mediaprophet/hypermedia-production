//! Authored mesh cluster to native SURF, anisotropic 2DGS surfel consolidation,
//! and deterministic 3D structural dead-load equilibrium auditing.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{
    artifact::{LatticeSamples, RadianceLattice},
    boolean, fields, integer, list, num, number, record, required, text, vector, Args, Artifact,
    AssetHost, Resource, TypedArtifact, Value,
};
use qualia_core_db::{
    bundle::entity_verifier::verify_entity_10d,
    container_10d::{
        self as ten,
        archetype_ref_section::{
            decode_archetype_ref_record, decode_instance_batch_into, InstanceBatchRecord,
            INSTANCE_BATCH_HEADER_SIZE, MAX_INSTANCE_SSM_COEFFS,
        },
        header::HEADER_BYTE_SIZE,
        holographic_phase_section::{
            decode_holographic_phase_section_into, EulerianWavefieldRecord, HolographicPhaseHeader,
            HOLOGRAPHIC_PHASE_HEADER_SIZE, MAX_EULERIAN_WAVEFIELDS, MAX_HOLO_SEGMENTS,
        },
        impostor_section::ImpostorAtlasMiniHeader,
        integrity::check_whole_file_crc32c,
        node_section::read_node,
        section::SECTION_DESCRIPTOR_SIZE,
        surfel_section::{
            consolidate_anisotropic_surfels, decode_octahedral_normal, decode_surfel_section,
            encode_surfel_section, generate_surfel_from_cluster, SurfelBinaryRecord,
            SurfelConsolidationConfig, SurfelSectionMiniHeader, FLAG_SURFEL_GAUSSIAN_COVARIANCE,
            FLAG_SURFEL_HIERARCHICAL, MAGIC_SURF, SURFEL_MINI_HEADER_SIZE, SURFEL_RECORD_SIZE,
            SURFEL_SECTION_VERSION,
        },
        AlignmentTier, Container10dHeader, SectionDescriptor, SectionType, SsmInstanceCoeff,
        TypedFieldRecord, TypedPayloadResolver, FIELD_KIND_ARCHETYPE_REF,
        FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, FIELD_KIND_INSTANCE_BATCH,
        FIELD_KIND_INSTANCE_OVERRIDES, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    },
    modalities::evidential_etau::{f16_to_f32, f32_to_f16},
    q42::m64_matter::M64HoloRecord,
    render::{
        assets::Mesh,
        compile_10d::{
            compile_mesh_to_10d, decode_10d_mesh, upgrade_legacy_10d_to_holographic_v2,
        },
        skeletal::Motor,
    },
    specialized_libs::engineering_analysis::{
        audit_deadload_equilibrium_3d, AssemblyPartInput, DeadLoadEquilibriumConfig,
    },
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

const MAX_CLUSTERS: usize = 4096;
const MAX_CLUSTER_TRIANGLES: usize = 64;
const RING_BYTES: usize = 128 * 1024 * 1024;
const TILE: usize = 96;
const TURN_FRAMES: usize = 8;

impl AssetHost<'_> {
    pub(crate) fn bake_gaussian_surfels_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["source_10d", "clusters", "target_surfel_count"])?;
        let source = required(args, "source_10d")?;
        let clusters = list(required(args, "clusters")?)?;
        let count = integer(required(args, "target_surfel_count")?, "target_surfel_count")?;
        if !(1..=MAX_CLUSTERS).contains(&count) || count != clusters.len() {
            return Err("Target surfel count must equal the number of bounded authored clusters".into());
        }
        let size = source_10d(self, source)?.bytes.len();
        let surfel_bytes = SURFEL_MINI_HEADER_SIZE + count * SURFEL_RECORD_SIZE;
        let output_budget = self.limits.resource_bytes.min(RING_BYTES);
        self.charge(
            size.saturating_mul(4).saturating_add(count * TURN_FRAMES * TILE * TILE),
            size.saturating_add(count * MAX_CLUSTER_TRIANGLES * 16 + 16 * 1024 * 1024),
        )?;
        let bytes = &source_10d(self, source)?.bytes;
        let source_digest = blake3::hash(bytes).to_hex().to_string();
        check_whole_file_crc32c(bytes).map_err(|error| error.to_string())?;
        let header = Container10dHeader::parse(bytes).map_err(|error| error.to_string())?;
        let table = ten::parse_section_table(bytes, &header).map_err(|error| error.to_string())?;
        if table.iter().any(|row| row.typ() == Some(SectionType::HierarchicalSurfels)) {
            return Err("Source .10d already contains a SURF section".into());
        }
        require_holographic_leaf(bytes)?;
        let mesh_section = table.iter().find(|row| row.typ() == Some(SectionType::QuantizedMesh))
            .ok_or("Surfel baking requires authored, quantized triangle geometry")?;
        let (mesh_header, _) = ten::parse_mesh_header(section(bytes, mesh_section)?)
            .map_err(|error| error.to_string())?;
        if mesh_header.triangle_count == 0
            || mesh_header.triangle_count as usize > count * MAX_CLUSTER_TRIANGLES
        {
            return Err("Source triangle count cannot be covered by the requested SURF clusters".into());
        }
        let mesh = decode_10d_mesh(bytes).map_err(|error| format!("Surfel source mesh: {error:?}"))?;
        if mesh.positions.iter().flatten().any(|coordinate| !coordinate.is_finite() || coordinate.abs() > 1e6) {
            return Err("Surfel source vertices exceed finite local-metre precision".into());
        }
        if mesh.triangles.iter().flatten().any(|&index| index as usize >= mesh.positions.len()) {
            return Err("Surfel source contains an out-of-range triangle vertex".into());
        }
        check_impostor_alignment(bytes, table)?;
        let verification = verify_entity_10d(bytes);
        if !verification.valid || !verification.crc32c_valid || verification.triangles != mesh.triangles.len() {
            return Err(format!("Source .10d failed entity verification: {:?}", verification.violations));
        }
        let surfels = bake_clusters(&mesh, clusters)?;
        let mini = surfel_header(&surfels, FLAG_SURFEL_HIERARCHICAL)?;
        let mut surf_payload = vec![0; surfel_bytes];
        let written = encode_surfel_section(&mini, &surfels, &mut surf_payload)
            .map_err(|error| error.to_string())?;
        if written != surfel_bytes {
            return Err("Native SURF codec returned an inconsistent section length".into());
        }
        let sealed = attach_surf(bytes, header, table, &surf_payload, output_budget, false)?;
        let verified = verify_entity_10d(&sealed);
        if !verified.valid || !verified.crc32c_valid || !verified.reverse_lod_valid
            || verified.surfels.as_ref().map(|summary| summary.surfel_count as usize) != Some(count)
            || verified.vertices != mesh.positions.len() || verified.triangles != mesh.triangles.len()
        {
            return Err(format!("Sealed SURF .10d failed entity verification: {:?}", verified.violations));
        }
        require_holographic_leaf(&sealed)?;
        let preview = turntable(&surfels, &mini);
        let mut asset = self.encode("10d", sealed)?;
        crate::propagate_textures(source, &mut asset);
        let preview = self.admit_artifact(TypedArtifact::RadianceLattice(Arc::new(preview)))?;
        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("turntable_preview".into(), preview),
            ("surfel_count".into(), Value::U64(count as u64)),
            ("preview_view_count".into(), Value::U64(TURN_FRAMES as u64)),
            ("preview_mode".into(), Value::String("orthographic_geometry_diagnostic".into())),
            ("source_blake3".into(), Value::String(source_digest)),
        ])))
    }

    /// Consolidate anisotropic 2DGS surfels (`SURF1`) via 2x2 tangent-plane covariance,
    /// k-NN density-protected floater pruning, planar manifold snapping, Z-buffer visibility
    /// filtering, and 3D Morton ordering, sealing `.10d` `SURF1` + `HOLO` (`0x0306`).
    pub(crate) fn consolidate_anisotropic_surfels_10d(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "source_10d",
                "mesh",
                "surfels",
                "clusters",
                "knn",
                "floater_radius_factor",
                "min_density_neighbors",
                "snap_strength",
                "visibility_grid_res",
                "enable_visibility_filter",
                "entity_iri",
            ],
        )?;

        let mut cfg = SurfelConsolidationConfig::default();
        if let Some(v) = args.get("knn") {
            cfg.knn = integer(v, "knn")?.clamp(1, 16);
        }
        if let Some(v) = args.get("floater_radius_factor") {
            cfg.floater_radius_factor = num(v)? as f32;
        }
        if let Some(v) = args.get("min_density_neighbors") {
            cfg.min_density_neighbors = integer(v, "min_density_neighbors")?.min(16);
        }
        if let Some(v) = args.get("snap_strength") {
            cfg.snap_strength = (num(v)? as f32).clamp(0.0, 1.0);
        }
        if let Some(v) = args.get("visibility_grid_res") {
            cfg.visibility_grid_res = integer(v, "visibility_grid_res")?.clamp(8, 128);
        }
        cfg.enable_visibility_filter = boolean(args, "enable_visibility_filter", true)?;
        let entity_iri = match args.get("entity_iri") {
            Some(v) => text(v)?.to_owned(),
            None => "urn:qualia:surfels:anisotropic-consolidated:v1".to_owned(),
        };

        let output_budget = self.limits.resource_bytes.min(RING_BYTES);

        // Obtain base HOLO .10d container + initial anisotropic surfels.
        let (base_bytes, mut surfels): (Vec<u8>, Vec<SurfelBinaryRecord>) =
            if let Some(src_val) = args.get("source_10d") {
                let bytes = source_10d(self, src_val)?.bytes.clone();
                check_whole_file_crc32c(&bytes).map_err(|e| e.to_string())?;
                require_holographic_leaf(&bytes)?;
                let header = Container10dHeader::parse(&bytes).map_err(|e| e.to_string())?;
                let table = ten::parse_section_table(&bytes, &header).map_err(|e| e.to_string())?;
                check_impostor_alignment(&bytes, table)?;
                let extracted = if let Some(s_desc) = table
                    .iter()
                    .find(|row| row.typ() == Some(SectionType::HierarchicalSurfels))
                {
                    let (_, recs) = decode_surfel_section(section(&bytes, s_desc)?)
                        .map_err(|e| e.to_string())?;
                    recs.to_vec()
                } else if let Some(sv) = args.get("surfels") {
                    parse_explicit_surfel_records(sv)?
                } else {
                    let mesh = decode_10d_mesh(&bytes)
                        .map_err(|e| format!("Surfel source mesh decode: {e:?}"))?;
                    if let Some(cv) = args.get("clusters") {
                        bake_clusters(&mesh, list(cv)?)?
                    } else {
                        auto_generate_surfels_from_mesh(&mesh)?
                    }
                };
                (bytes, extracted)
            } else if let Some(m_val) = args.get("mesh") {
                let mesh = extract_mesh_from_arg(self, m_val)?;
                if mesh.positions.is_empty() || mesh.triangles.is_empty() {
                    return Err("consolidate_anisotropic_surfels_10d requires non-empty mesh".into());
                }
                let mut mmin = [f32::INFINITY; 3];
                let mut mmax = [f32::NEG_INFINITY; 3];
                for p in &mesh.positions {
                    for a in 0..3 {
                        mmin[a] = mmin[a].min(p[a]);
                        mmax[a] = mmax[a].max(p[a]);
                    }
                }
                let cx = 0.5 * (mmin[0] + mmax[0]);
                let cy = 0.5 * (mmin[1] + mmax[1]);
                let cz = 0.5 * (mmin[2] + mmax[2]);
                let compiled =
                    compile_mesh_to_10d(&mesh).map_err(|e| format!("10d compile: {e}"))?;
                let holo = upgrade_legacy_10d_to_holographic_v2(
                    &compiled,
                    &entity_iri,
                    1,
                    [0.0, 3.0, 2.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
                )
                .map_err(|e| format!("HOLO upgrade: {e:?}"))?;

                let extracted = if let Some(sv) = args.get("surfels") {
                    parse_explicit_surfel_records(sv)?
                } else if let Some(cv) = args.get("clusters") {
                    bake_clusters(&mesh, list(cv)?)?
                } else {
                    auto_generate_surfels_from_mesh(&mesh)?
                };
                (holo, extracted)
            } else {
                return Err(
                    "consolidate_anisotropic_surfels_10d requires 'source_10d' or 'mesh'".into(),
                );
            };

        if surfels.is_empty() || surfels.len() > MAX_CLUSTERS {
            return Err("Surfel input count outside 1..=4096".into());
        }

        let input_count = surfels.len();
        self.charge(
            base_bytes.len().saturating_mul(2) + input_count * input_count.min(64) * 32 + 16_384,
            base_bytes.len().saturating_add(input_count * 128 + 256 * 1024),
        )?;

        let mut keep_scratch = vec![0u8; input_count];
        let mut morton_scratch = vec![0u64; input_count];
        let mut pos_scratch = vec![[0.0f32; 3]; input_count];
        let report = consolidate_anisotropic_surfels(
            &mut surfels,
            cfg,
            &mut keep_scratch,
            &mut morton_scratch,
            &mut pos_scratch,
        )
        .map_err(|e| e.to_string())?;
        if report.kept_count == 0 {
            return Err("Surfel consolidation filtered all surfels".into());
        }
        surfels.truncate(report.kept_count);

        let mini = surfel_header(
            &surfels,
            FLAG_SURFEL_HIERARCHICAL | FLAG_SURFEL_GAUSSIAN_COVARIANCE,
        )?;
        let surf_len = SURFEL_MINI_HEADER_SIZE + surfels.len() * SURFEL_RECORD_SIZE;
        let mut surf_payload = vec![0u8; surf_len];
        let written = encode_surfel_section(&mini, &surfels, &mut surf_payload)
            .map_err(|e| e.to_string())?;
        if written != surf_len {
            return Err("Consolidated SURF payload length mismatch".into());
        }

        let base_header =
            Container10dHeader::parse(&base_bytes).map_err(|e| e.to_string())?;
        let base_table = ten::parse_section_table(&base_bytes, &base_header)
            .map_err(|e| e.to_string())?;
        let sealed = attach_surf(
            &base_bytes,
            base_header,
            base_table,
            &surf_payload,
            output_budget,
            true,
        )?;
        let verified = verify_entity_10d(&sealed);
        if !verified.valid
            || !verified.crc32c_valid
            || !verified.reverse_lod_valid
            || verified
                .surfels
                .as_ref()
                .map(|s| s.surfel_count as usize)
                != Some(report.kept_count)
        {
            return Err(format!(
                "Consolidated SURF1 .10d failed entity verification: {:?}",
                verified.violations
            ));
        }
        require_holographic_leaf(&sealed)?;
        let mut asset = self.encode("10d", sealed)?;
        if let Some(src_val) = args.get("source_10d") {
            crate::propagate_textures(src_val, &mut asset);
        }

        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("input_count".into(), Value::U64(report.input_count as u64)),
            (
                "consolidated_count".into(),
                Value::U64(report.kept_count as u64),
            ),
            (
                "pruned_floater_count".into(),
                Value::U64(report.pruned_floater_count as u64),
            ),
            (
                "mean_anisotropy_ratio".into(),
                Value::F64(f64::from(report.mean_anisotropy_ratio)),
            ),
        ])))
    }

    /// Deterministic 3D dead-load structural equilibrium audit evaluating multi-part rigid /
    /// `.10d` `AREF`/`INST` or `Mesh` assemblies under gravity $\vec{g}$, ground support polygon
    /// margin, overturning tipping safety factor, floating connectivity, and cantilever ratio.
    pub(crate) fn audit_deadload_structural_equilibrium(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "source_10d",
                "parts",
                "density_kg_m3",
                "gravity_mps2",
                "ground_plane_elevation_m",
                "contact_tolerance_m",
                "min_tipping_safety_factor",
                "max_cantilever_ratio",
            ],
        )?;
        let density_kg_m3 = number(args, "density_kg_m3", 1000.0)?;
        if !density_kg_m3.is_finite() || density_kg_m3 <= 0.0 {
            return Err("density_kg_m3 must be finite and positive".into());
        }
        let mut config = DeadLoadEquilibriumConfig::default();
        if let Some(g) = args.get("gravity_mps2") {
            config.gravity_mps2 = vector::<3>(g)?;
        }
        if let Some(e) = args.get("ground_plane_elevation_m") {
            config.ground_plane_elevation_m = Some(num(e)?);
        }
        config.contact_tolerance_m = number(args, "contact_tolerance_m", config.contact_tolerance_m)?;
        config.min_tipping_safety_factor = number(
            args,
            "min_tipping_safety_factor",
            config.min_tipping_safety_factor,
        )?;
        config.max_cantilever_ratio =
            number(args, "max_cantilever_ratio", config.max_cantilever_ratio)?;

        let parts: Vec<AssemblyPartInput> = if let Some(pv) = args.get("parts") {
            let items = list(pv)?;
            if items.is_empty() || items.len() > MAX_CLUSTERS {
                return Err("Dead-load parts list requires 1..=4096 entries".into());
            }
            let mut out = Vec::with_capacity(items.len());
            for (idx, item) in items.iter().enumerate() {
                let rec = record(item)?;
                fields(
                    rec,
                    &[
                        "part_id",
                        "bounds_min_m",
                        "bounds_max_m",
                        "com_world_m",
                        "mass_kg",
                        "support_footprint_xz",
                        "flexural_capacity_n_m",
                    ],
                )?;
                let part_id = match rec.get("part_id") {
                    Some(v) => text(v)?.to_owned(),
                    None => format!("part_{idx}"),
                };
                let bmin = vector::<3>(required(rec, "bounds_min_m")?)?;
                let bmax = vector::<3>(required(rec, "bounds_max_m")?)?;
                let com = match rec.get("com_world_m") {
                    Some(v) => vector::<3>(v)?,
                    None => [
                        0.5 * (bmin[0] + bmax[0]),
                        0.5 * (bmin[1] + bmax[1]),
                        0.5 * (bmin[2] + bmax[2]),
                    ],
                };
                let vol = ((bmax[0] - bmin[0]).abs()
                    * (bmax[1] - bmin[1]).abs()
                    * (bmax[2] - bmin[2]).abs())
                .max(1e-6);
                let mass_kg = match rec.get("mass_kg") {
                    Some(v) => num(v)?,
                    None => density_kg_m3 * vol,
                };
                let support_footprint_xz = match rec.get("support_footprint_xz") {
                    Some(v) => list(v)?
                        .iter()
                        .map(vector::<2>)
                        .collect::<Result<Vec<_>, _>>()?,
                    None => Vec::new(),
                };
                let flexural_capacity_n_m =
                    rec.get("flexural_capacity_n_m").map(num).transpose()?;
                out.push(AssemblyPartInput {
                    part_id,
                    bounds_min_m: bmin,
                    bounds_max_m: bmax,
                    com_world_m: com,
                    mass_kg,
                    support_footprint_xz,
                    flexural_capacity_n_m,
                });
            }
            out
        } else if let Some(s10d) = args.get("source_10d") {
            let bytes = source_10d(self, s10d)?.bytes.clone();
            extract_parts_from_10d(&bytes, density_kg_m3, &config)?
        } else if let Some(mval) = args.get("mesh") {
            let mesh = extract_mesh_from_arg(self, mval)?;
            decompose_mesh_into_parts(&mesh, density_kg_m3, &config)?
        } else {
            return Err(
                "audit_deadload_structural_equilibrium requires 'parts', 'source_10d', or 'mesh'"
                    .into(),
            );
        };

        self.charge(
            parts.len().saturating_mul(parts.len()).saturating_mul(16) + 4096,
            parts.len().saturating_mul(512) + 65_536,
        )?;

        let audit =
            audit_deadload_equilibrium_3d(&parts, config).map_err(|e| e.to_string())?;
        let verdicts_val: Vec<Value> = audit
            .part_verdicts
            .iter()
            .map(|pv| {
                Value::Record(BTreeMap::from([
                    ("part_id".into(), Value::String(pv.part_id.clone())),
                    ("grounded".into(), Value::Bool(pv.grounded)),
                    ("floating".into(), Value::Bool(pv.floating)),
                    ("mass_kg".into(), Value::F64(pv.mass_kg)),
                    (
                        "com_world_m".into(),
                        Value::List(pv.com_world_m.into_iter().map(Value::F64).collect()),
                    ),
                    ("cantilever_arm_m".into(), Value::F64(pv.cantilever_arm_m)),
                    (
                        "bending_moment_n_m".into(),
                        Value::F64(pv.bending_moment_n_m),
                    ),
                    ("cantilever_ratio".into(), Value::F64(pv.cantilever_ratio)),
                ]))
            })
            .collect();

        Ok(Value::Record(BTreeMap::from([
            ("stable".into(), Value::Bool(audit.stable)),
            (
                "floating_part_count".into(),
                Value::U64(audit.floating_part_count as u64),
            ),
            (
                "tipping_safety_factor".into(),
                Value::F64(audit.tipping_safety_factor),
            ),
            (
                "max_cantilever_ratio".into(),
                Value::F64(audit.max_cantilever_ratio),
            ),
            (
                "com_world".into(),
                Value::List(audit.com_world.into_iter().map(Value::F64).collect()),
            ),
            (
                "support_polygon_margin_m".into(),
                Value::F64(audit.support_polygon_margin_m),
            ),
            ("part_verdicts".into(), Value::List(verdicts_val)),
        ])))
    }
}

fn extract_mesh_from_arg(host: &AssetHost<'_>, val: &Value) -> Result<Mesh, String> {
    match host.workspace.get(val) {
        Ok(Artifact::Mesh(m)) => Ok(m.clone()),
        _ => match host.workspace.typed(val) {
            Ok(TypedArtifact::AttributedMesh(am)) => Ok(am.surface.mesh.clone()),
            _ => Err("Expected Mesh or AttributedMesh handle".into()),
        },
    }
}

fn parse_explicit_surfel_records(val: &Value) -> Result<Vec<SurfelBinaryRecord>, String> {
    let items = list(val)?;
    if items.is_empty() || items.len() > MAX_CLUSTERS {
        return Err("surfels list requires 1..=4096 entries".into());
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let rec = record(item)?;
        fields(
            rec,
            &[
                "position",
                "normal",
                "radii",
                "spectral_coeffs",
                "roughness",
                "flags",
            ],
        )?;
        let pos = vector::<3>(required(rec, "position")?)?;
        let nrm = match rec.get("normal") {
            Some(v) => vector::<3>(v)?,
            None => [0.0, 1.0, 0.0],
        };
        let radii_f = match rec.get("radii") {
            Some(v) => vector::<2>(v)?,
            None => [0.05, 0.025],
        };
        let r_maj = f32_to_f16((radii_f[0] as f32).max(1e-4));
        let r_min = f32_to_f16((radii_f[1] as f32).max(1e-4).min(radii_f[0] as f32));
        let spec = match rec.get("spectral_coeffs") {
            Some(v) => vector::<3>(v)?,
            None => [0.6, 0.65, 0.7],
        };
        let rough = number(rec, "roughness", 0.45)? as f32;
        let flags = rec
            .get("flags")
            .map(|v| integer(v, "flags"))
            .transpose()?
            .unwrap_or(0) as u32;
        out.push(SurfelBinaryRecord {
            position: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
            normal_oct32: qualia_core_db::container_10d::surfel_section::encode_octahedral_normal(
                [nrm[0] as f32, nrm[1] as f32, nrm[2] as f32],
            ),
            radii: [r_maj, r_min],
            spectral_coeffs: [
                f32_to_f16(spec[0] as f32),
                f32_to_f16(spec[1] as f32),
                f32_to_f16(spec[2] as f32),
            ],
            roughness: f32_to_f16(rough.clamp(0.0, 1.0)),
            flags,
        });
    }
    Ok(out)
}

fn auto_generate_surfels_from_mesh(mesh: &Mesh) -> Result<Vec<SurfelBinaryRecord>, String> {
    let nt = mesh.triangles.len();
    if nt == 0 {
        return Err("Cannot generate surfels from empty mesh".into());
    }
    // Group adjacent non-degenerate triangles up to 4 faces per patch so each cluster has
    // multi-vertex span for anisotropic 2x2 tangent-plane covariance.
    let stride = if nt > MAX_CLUSTERS {
        ((nt + MAX_CLUSTERS - 1) / MAX_CLUSTERS).clamp(1, MAX_CLUSTER_TRIANGLES)
    } else if nt >= 12 {
        2
    } else {
        1
    };
    let mut out = Vec::new();
    let mut indices = Vec::with_capacity(3 * stride);
    for chunk in mesh.triangles.chunks(stride) {
        indices.clear();
        for &tri in chunk {
            let [a, b, c] = tri.map(|idx| mesh.positions[idx as usize]);
            let cr = cross(subtract(b, a), subtract(c, a));
            if dot(cr, cr).sqrt() > 2e-8 {
                indices.extend(tri);
            }
        }
        if indices.len() >= 3 {
            if let Ok(surfel) =
                generate_surfel_from_cluster(&mesh.positions, &indices, [0.55, 0.62, 0.72], 0.4, 0)
            {
                out.push(surfel);
            }
        }
    }
    if out.is_empty() {
        return Err("No valid non-degenerate clusters could be extracted for surfels".into());
    }
    Ok(out)
}

fn gravity_axes(gravity: [f64; 3]) -> Result<([f64; 3], [f64; 3], [f64; 3]), String> {
    let g_mag = (gravity[0] * gravity[0] + gravity[1] * gravity[1] + gravity[2] * gravity[2]).sqrt();
    if !g_mag.is_finite() || g_mag <= 1e-8 {
        return Err("gravity_mps2 must be finite and non-zero".into());
    }
    let up = [-gravity[0] / g_mag, -gravity[1] / g_mag, -gravity[2] / g_mag];
    if up[1] > 0.9999 {
        return Ok((up, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
    }
    let hint = if up[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let ux = hint[1] * up[2] - hint[2] * up[1];
    let uy = hint[2] * up[0] - hint[0] * up[2];
    let uz = hint[0] * up[1] - hint[1] * up[0];
    let ul = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-12);
    let u = [ux / ul, uy / ul, uz / ul];
    let w = [
        up[1] * u[2] - up[2] * u[1],
        up[2] * u[0] - up[0] * u[2],
        up[0] * u[1] - up[1] * u[0],
    ];
    Ok((up, u, w))
}

fn decompose_mesh_into_parts(
    mesh: &Mesh,
    density_kg_m3: f64,
    config: &DeadLoadEquilibriumConfig,
) -> Result<Vec<AssemblyPartInput>, String> {
    if mesh.positions.is_empty() || mesh.triangles.is_empty() {
        return Err("Dead-load mesh audit requires non-empty mesh".into());
    }
    let (up, u_axis, w_axis) = gravity_axes(config.gravity_mps2)?;
    let dot3 = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

    let nf = mesh.triangles.len();
    let nv = mesh.positions.len();
    let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); nv];
    for (fi, tri) in mesh.triangles.iter().enumerate() {
        for &vi in tri {
            let slot = vert_faces
                .get_mut(vi as usize)
                .ok_or("Dead-load mesh contains out-of-range vertex index")?;
            slot.push(fi);
        }
    }
    let mut visited = vec![false; nf];
    let mut comps = Vec::new();
    for start in 0..nf {
        if visited[start] {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        visited[start] = true;
        queue.push_back(start);
        while let Some(f) = queue.pop_front() {
            comp.push(f);
            for &vi in &mesh.triangles[f] {
                for &nb in &vert_faces[vi as usize] {
                    if !visited[nb] {
                        visited[nb] = true;
                        queue.push_back(nb);
                    }
                }
            }
        }
        comps.push(comp);
    }

    let mut global_min_elev = f64::INFINITY;
    for p in &mesh.positions {
        let pf = [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])];
        global_min_elev = global_min_elev.min(dot3(pf, up));
    }
    let ground_elev = config.ground_plane_elevation_m.unwrap_or(global_min_elev);
    let tol = config.contact_tolerance_m.max(1e-4);

    let mut parts = Vec::with_capacity(comps.len());
    for (cid, faces) in comps.iter().enumerate() {
        let mut bmin = [f64::INFINITY; 3];
        let mut bmax = [f64::NEG_INFINITY; 3];
        let mut comp_min_elev = f64::INFINITY;
        let mut signed_vol6 = 0.0_f64;
        let mut vol_moment = [0.0_f64; 3];
        let mut area_sum = 0.0_f64;
        let mut area_moment = [0.0_f64; 3];
        let mut footprint = Vec::new();

        for &fi in faces {
            let tri = mesh.triangles[fi];
            let p0 = [
                f64::from(mesh.positions[tri[0] as usize][0]),
                f64::from(mesh.positions[tri[0] as usize][1]),
                f64::from(mesh.positions[tri[0] as usize][2]),
            ];
            let p1 = [
                f64::from(mesh.positions[tri[1] as usize][0]),
                f64::from(mesh.positions[tri[1] as usize][1]),
                f64::from(mesh.positions[tri[1] as usize][2]),
            ];
            let p2 = [
                f64::from(mesh.positions[tri[2] as usize][0]),
                f64::from(mesh.positions[tri[2] as usize][1]),
                f64::from(mesh.positions[tri[2] as usize][2]),
            ];
            for &p in &[p0, p1, p2] {
                for a in 0..3 {
                    bmin[a] = bmin[a].min(p[a]);
                    bmax[a] = bmax[a].max(p[a]);
                }
                let elev = dot3(p, up);
                comp_min_elev = comp_min_elev.min(elev);
                if elev <= ground_elev + tol && footprint.len() < 128 {
                    footprint.push([dot3(p, u_axis), dot3(p, w_axis)]);
                }
            }
            let c12 = [
                p1[1] * p2[2] - p1[2] * p2[1],
                p1[2] * p2[0] - p1[0] * p2[2],
                p1[0] * p2[1] - p1[1] * p2[0],
            ];
            let tet6 = dot3(p0, c12);
            signed_vol6 += tet6;
            for a in 0..3 {
                vol_moment[a] += tet6 * 0.25 * (p0[a] + p1[a] + p2[a]);
            }

            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let cr = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let da = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt() * 0.5;
            area_sum += da;
            for a in 0..3 {
                area_moment[a] += da * (p0[a] + p1[a] + p2[a]) / 3.0;
            }
        }

        let volume = (signed_vol6 / 6.0).abs();
        let bbox_vol = ((bmax[0] - bmin[0]).max(1e-3)
            * (bmax[1] - bmin[1]).max(1e-3)
            * (bmax[2] - bmin[2]).max(1e-3))
            .max(1e-6);
        let (mass_kg, com_world_m) = if volume > 1e-8 && signed_vol6.abs() > 1e-8 {
            (
                (density_kg_m3 * volume).max(1e-4),
                [
                    vol_moment[0] / signed_vol6,
                    vol_moment[1] / signed_vol6,
                    vol_moment[2] / signed_vol6,
                ],
            )
        } else if area_sum > 1e-9 {
            (
                (density_kg_m3 * (area_sum * 0.02).min(bbox_vol)).max(1e-4),
                [
                    area_moment[0] / area_sum,
                    area_moment[1] / area_sum,
                    area_moment[2] / area_sum,
                ],
            )
        } else {
            (
                (density_kg_m3 * bbox_vol).max(1e-4),
                [
                    0.5 * (bmin[0] + bmax[0]),
                    0.5 * (bmin[1] + bmax[1]),
                    0.5 * (bmin[2] + bmax[2]),
                ],
            )
        };

        // Keep explicit footprint ONLY when component genuinely touches the ground plane.
        let grounded_footprint = if comp_min_elev <= ground_elev + tol {
            footprint
        } else {
            Vec::new()
        };

        parts.push(AssemblyPartInput {
            part_id: format!("mesh_component_{cid}"),
            bounds_min_m: bmin,
            bounds_max_m: bmax,
            com_world_m,
            mass_kg,
            support_footprint_xz: grounded_footprint,
            flexural_capacity_n_m: None,
        });
    }
    Ok(parts)
}

fn decode_pga_motor_to_f64(pga: [f32; 8]) -> Motor {
    let [s, x, y, z, dx, dy, dz, ds] = pga.map(f64::from);
    Motor {
        r_w: s,
        r_x: x,
        r_y: y,
        r_z: z,
        d_w: ds,
        d_x: -dx,
        d_y: -dy,
        d_z: -dz,
    }
}

fn extract_parts_from_10d(
    bytes: &[u8],
    density_kg_m3: f64,
    config: &DeadLoadEquilibriumConfig,
) -> Result<Vec<AssemblyPartInput>, String> {
    check_whole_file_crc32c(bytes).map_err(|e| e.to_string())?;
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut records = scratch;
    let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut records)
        .map_err(|e| e.to_string())?;

    let arefs: Vec<_> = view
        .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let inst_batches: Vec<_> = view
        .payloads_of_kind(FIELD_KIND_INSTANCE_BATCH)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    let base_mesh = decode_10d_mesh(bytes).ok();

    if !arefs.is_empty() || !inst_batches.is_empty() {
        let mut inst_records = Vec::new();
        for batch in inst_batches {
            if batch.bytes.len() >= INSTANCE_BATCH_HEADER_SIZE {
                let n =
                    u32::from_le_bytes(batch.bytes[8..12].try_into().unwrap()) as usize;
                let mut buf = vec![InstanceBatchRecord::default(); n.min(MAX_CLUSTERS)];
                let (_, decoded) = decode_instance_batch_into(batch.bytes, &mut buf)
                    .map_err(|e| format!("Invalid INST payload: {e:?}"))?;
                inst_records.extend_from_slice(&buf[..decoded]);
            }
        }
        let node_payload = view.section_payload(SectionType::Tensor10DNodes);
        let iovr_count = if view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).count() > 0 {
            view.instance_override_count().unwrap_or(0)
        } else {
            0
        };
        let mut coeff_buf = [SsmInstanceCoeff::default(); MAX_INSTANCE_SSM_COEFFS];
        let slot_count = inst_records.len().max(arefs.len());
        let (local_min, local_max) = if let Some(ref m) = base_mesh {
            (
                m.min.map(f64::from),
                m.max.map(f64::from),
            )
        } else {
            ([-0.25, -0.25, -0.25], [0.25, 0.25, 0.25])
        };

        let mut parts = Vec::with_capacity(slot_count);
        for slot in 0..slot_count {
            let mut entity_tag = format!("assembly_slot_{slot}");
            if let Some(ar) = arefs.get(slot) {
                let rec = decode_archetype_ref_record(ar.bytes)
                    .map_err(|e| format!("Invalid AREF at slot {slot}: {e:?}"))?;
                entity_tag = format!("slot_{slot}_{:#x}", rec.taxon_or_class_iri_hash);
            } else if let Some(ir) = inst_records.get(slot) {
                entity_tag = format!("slot_{slot}_{:#x}", ir.entity_id_hash);
            }

            let node_t = node_payload
                .and_then(|np| read_node(np, slot).ok())
                .map(|t| [f64::from(t.x), f64::from(t.y), f64::from(t.z)])
                .unwrap_or([0.0; 3]);

            let (rot_wxyz, local_t, scale) = if slot < iovr_count {
                if let Some(bound) = view
                    .instance_override_into(slot, &mut coeff_buf)
                    .map_err(|e| e.to_string())?
                {
                    let motor = decode_pga_motor_to_f64(bound.header.local_pga_motor);
                    let (rw, tr) = motor.to_rotation_translation();
                    (rw, tr, f64::from(bound.header.uniform_scale))
                } else {
                    ([1.0, 0.0, 0.0, 0.0], [0.0; 3], 1.0)
                }
            } else if let Some(ir) = inst_records.get(slot) {
                (
                    ir.pga_rotor.map(f64::from),
                    [0.0; 3],
                    f64::from(ir.uniform_scale),
                )
            } else {
                ([1.0, 0.0, 0.0, 0.0], [0.0; 3], 1.0)
            };

            let qlen = (rot_wxyz[0] * rot_wxyz[0]
                + rot_wxyz[1] * rot_wxyz[1]
                + rot_wxyz[2] * rot_wxyz[2]
                + rot_wxyz[3] * rot_wxyz[3])
                .sqrt()
                .max(1e-12);
            let q = [
                rot_wxyz[0] / qlen,
                rot_wxyz[1] / qlen,
                rot_wxyz[2] / qlen,
                rot_wxyz[3] / qlen,
            ];
            let tx = node_t[0] + local_t[0];
            let ty = node_t[1] + local_t[1];
            let tz = node_t[2] + local_t[2];

            let rotate_pt = |p: [f64; 3]| -> [f64; 3] {
                let sx = p[0] * scale;
                let sy = p[1] * scale;
                let sz = p[2] * scale;
                let [w, x, y, z] = q;
                let ix = w * sx + y * sz - z * sy;
                let iy = w * sy + z * sx - x * sz;
                let iz = w * sz + x * sy - y * sx;
                let iw = -x * sx - y * sy - z * sz;
                [
                    ix * w + iw * -x + iy * -z - iz * -y + tx,
                    iy * w + iw * -y + iz * -x - ix * -z + ty,
                    iz * w + iw * -z + ix * -y - iy * -x + tz,
                ]
            };

            let mut bmin = [f64::INFINITY; 3];
            let mut bmax = [f64::NEG_INFINITY; 3];
            for cx in 0..2 {
                for cy in 0..2 {
                    for cz in 0..2 {
                        let c = rotate_pt([
                            if cx == 0 { local_min[0] } else { local_max[0] },
                            if cy == 0 { local_min[1] } else { local_max[1] },
                            if cz == 0 { local_min[2] } else { local_max[2] },
                        ]);
                        for a in 0..3 {
                            bmin[a] = bmin[a].min(c[a]);
                            bmax[a] = bmax[a].max(c[a]);
                        }
                    }
                }
            }
            let com = rotate_pt([
                0.5 * (local_min[0] + local_max[0]),
                0.5 * (local_min[1] + local_max[1]),
                0.5 * (local_min[2] + local_max[2]),
            ]);
            let vol = ((bmax[0] - bmin[0]).abs()
                * (bmax[1] - bmin[1]).abs()
                * (bmax[2] - bmin[2]).abs())
            .max(1e-6);
            parts.push(AssemblyPartInput {
                part_id: entity_tag,
                bounds_min_m: bmin,
                bounds_max_m: bmax,
                com_world_m: com,
                mass_kg: density_kg_m3 * vol,
                support_footprint_xz: Vec::new(),
                flexural_capacity_n_m: None,
            });
        }
        return Ok(parts);
    }

    if let Some(mesh) = base_mesh {
        return decompose_mesh_into_parts(&mesh, density_kg_m3, config);
    }
    Err("source_10d contains neither AREF/INST assembly records nor QuantizedMesh geometry".into())
}

fn source_10d<'a>(host: &'a AssetHost<'_>, value: &Value) -> Result<&'a Resource, String> {
    let item = match value {
        Value::String(key) => host.inputs.iter().find(|row| &row.key == key)
            .ok_or("Unknown retained .10d source")?,
        _ => host.workspace.encoded(value)?,
    };
    if item.kind != "10d" || item.bytes.len() > host.limits.resource_bytes.min(RING_BYTES) {
        return Err("Expected a bounded retained or encoded .10d source".into());
    }
    Ok(item)
}

fn require_holographic_leaf(bytes: &[u8]) -> Result<(), String> {
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut fields = scratch;
    let resolver = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut fields)
        .map_err(|error| error.to_string())?;
    if resolver.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).next().is_some() {
        return Err("Surfel clustering requires an authored leaf rather than assembly proxy geometry".into());
    }
    let mut holo = resolver.payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE);
    let payload = holo.next().ok_or("Surfel source requires a HOLO section")?
        .map_err(|error| error.to_string())?.bytes;
    if holo.next().is_some() || payload.len() < HOLOGRAPHIC_PHASE_HEADER_SIZE {
        return Err("Surfel source requires exactly one complete HOLO payload".into());
    }
    let header: HolographicPhaseHeader = bytemuck::pod_read_unaligned(&payload[..HOLOGRAPHIC_PHASE_HEADER_SIZE]);
    let segment_count = usize::from(header.holo_segment_count);
    let wave_count = usize::from(header.wavefield_count);
    if segment_count == 0 || segment_count > MAX_HOLO_SEGMENTS || wave_count > MAX_EULERIAN_WAVEFIELDS {
        return Err("Surfel source HOLO segment counts exceed the admitted leaf profile".into());
    }
    let mut segments = vec![M64HoloRecord::default(); segment_count];
    let mut wavefields = vec![<EulerianWavefieldRecord as bytemuck::Zeroable>::zeroed(); wave_count];
    decode_holographic_phase_section_into(payload, &mut segments, &mut wavefields)
        .map_err(|error| format!("Surfel source HOLO decode: {error:?}"))?;
    Ok(())
}

fn bake_clusters(mesh: &Mesh, clusters: &[Value]) -> Result<Vec<SurfelBinaryRecord>, String> {
    let mut covered = vec![false; mesh.triangles.len()];
    let mut output = Vec::with_capacity(clusters.len());
    let mut indices = Vec::with_capacity(3 * MAX_CLUSTER_TRIANGLES);
    for (cluster_index, cluster) in clusters.iter().enumerate() {
        let cluster = record(cluster)?;
        fields(cluster, &["triangle_indices", "spectral_coeffs", "roughness", "flags"])?;
        let members = list(required(cluster, "triangle_indices")?)?;
        if !(1..=MAX_CLUSTER_TRIANGLES).contains(&members.len()) {
            return Err(format!("Surfel cluster {cluster_index} requires 1–64 source triangles"));
        }
        let spectral = vector::<3>(required(cluster, "spectral_coeffs")?)?;
        let roughness = num(required(cluster, "roughness")?)?;
        if spectral.iter().any(|coeff| coeff.abs() > 65_504.0) || !(0.0..=1.0).contains(&roughness) {
            return Err(format!("Surfel cluster {cluster_index} has out-of-range material parameters"));
        }
        let flags = cluster.get("flags").map(|value| integer(value, "flags")).transpose()?.unwrap_or(0);
        let flags = u32::try_from(flags).map_err(|_| "Surfel flags exceed u32")?;
        indices.clear();
        let mut normal_sum = [0.0; 3];
        let mut double_area = 0.0;
        for member in members {
            let triangle_index = integer(member, "triangle index")?;
            let used = covered.get_mut(triangle_index).ok_or("Surfel triangle index is out of range")?;
            if std::mem::replace(used, true) {
                return Err("Source triangle belongs to more than one surfel cluster".into());
            }
            let vertices = mesh.triangles[triangle_index];
            let [a, b, c] = vertices.map(|index| mesh.positions[index as usize]);
            let normal = cross(subtract(b, a), subtract(c, a));
            let area = dot(normal, normal).sqrt();
            if !area.is_finite() || area <= 2e-8 {
                return Err(format!("Surfel source triangle {triangle_index} is degenerate at stored precision"));
            }
            double_area += area;
            for axis in 0..3 {
                normal_sum[axis] += normal[axis];
            }
            indices.extend(vertices);
        }
        let normal_length = dot(normal_sum, normal_sum).sqrt();
        if normal_length <= 1e-6 || normal_length < double_area * 0.05 {
            return Err(format!("Surfel cluster {cluster_index} has no stable aggregate orientation"));
        }
        let surfel = generate_surfel_from_cluster(&mesh.positions, &indices, spectral.map(|v| v as f32),
            roughness as f32, flags).map_err(|error| format!("Surfel cluster {cluster_index}: {error}"))?;
        let [major, minor] = surfel.radii.map(f16_to_f32);
        if !major.is_finite() || !minor.is_finite() || minor <= 0.0 || major < minor
            || surfel.position.iter().any(|value| !value.is_finite())
        {
            return Err(format!("Surfel cluster {cluster_index} exceeds its finite encoded position or radius"));
        }
        output.push(surfel);
    }
    if covered.iter().any(|used| !used) {
        return Err("Authored surfel clusters must cover every source triangle exactly once".into());
    }
    Ok(output)
}

fn surfel_header(surfels: &[SurfelBinaryRecord], flags: u16) -> Result<SurfelSectionMiniHeader, String> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for surfel in surfels {
        let major = f16_to_f32(surfel.radii[0]);
        for axis in 0..3 {
            min[axis] = min[axis].min(surfel.position[axis] - major);
            max[axis] = max[axis].max(surfel.position[axis] + major);
        }
    }
    let center = std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5);
    let extent = subtract(max, center);
    let radius = dot(extent, extent).sqrt();
    if !radius.is_finite() || radius <= 0.0 {
        return Err("SURF bounds violate the finite nonempty section invariant".into());
    }
    Ok(SurfelSectionMiniHeader {
        magic: MAGIC_SURF,
        version: SURFEL_SECTION_VERSION,
        flags,
        surfel_count: surfels.len() as u32,
        stride: SURFEL_RECORD_SIZE as u32,
        sphere_center: center,
        sphere_radius: radius,
        aabb_min: min,
        aabb_max: max,
        reserved: [0; 8],
    })
}

fn section<'a>(bytes: &'a [u8], descriptor: &SectionDescriptor) -> Result<&'a [u8], String> {
    let start = descriptor.byte_offset as usize;
    let end = start.checked_add(descriptor.byte_length as usize).ok_or("10D section extent overflow")?;
    bytes.get(start..end).ok_or_else(|| "10D section exceeds file extent".into())
}

fn check_impostor_alignment(bytes: &[u8], table: &[SectionDescriptor]) -> Result<(), String> {
    if let Some(descriptor) = table.iter().find(|row| row.typ() == Some(SectionType::ImpostorAtlas)) {
        let payload = section(bytes, descriptor)?;
        if (payload.as_ptr() as usize) % std::mem::align_of::<ImpostorAtlasMiniHeader>() != 0 {
            return Err("Source IMPO payload is not aligned for native verification".into());
        }
    }
    Ok(())
}

fn attach_surf(
    source: &[u8],
    mut header: Container10dHeader,
    table: &[SectionDescriptor],
    surf: &[u8],
    budget: usize,
    replace_existing: bool,
) -> Result<Vec<u8>, String> {
    // Section discovery keeps the usual type-sorted descriptor table. Payloads
    // start with SURF, then keep the physical order of all untouched sections.
    let mut entries = Vec::with_capacity(table.len() + 1);
    entries.push((SectionDescriptor {
        section_type: SectionType::HierarchicalSurfels as u8,
        alignment_tier: AlignmentTier::CacheLine as u8,
        reserved16: 0,
        byte_offset: 0,
        byte_length: u32::try_from(surf.len()).map_err(|_| "SURF section byte length overflow")?,
        stride: 0,
        element_count: 0,
        crc32c: ten::crc32c(surf),
    }, surf));
    let mut physical = table.to_vec();
    physical.sort_by_key(|descriptor| (descriptor.byte_offset, descriptor.byte_length));
    for descriptor in physical {
        if replace_existing && descriptor.typ() == Some(SectionType::HierarchicalSurfels) {
            continue;
        }
        entries.push((descriptor, section(source, &descriptor)?));
    }
    let table_end = HEADER_BYTE_SIZE + entries.len() * SECTION_DESCRIPTOR_SIZE;
    let mut cursor = table_end;
    for (descriptor, payload) in &mut entries {
        let align = AlignmentTier::from_u8(descriptor.alignment_tier).ok_or("Invalid 10D payload alignment")?.to_bytes();
        cursor = (cursor + align - 1) & !(align - 1);
        descriptor.byte_offset = u32::try_from(cursor).map_err(|_| "SURF section byte offset overflow")?;
        cursor = cursor.checked_add(payload.len()).ok_or("SURF aggregate container length overflow")?;
        if cursor > budget {
            return Err("SURF output exceeds the production .10d ring budget".into());
        }
    }
    let mut output = vec![0; cursor];
    header.section_table_offset = HEADER_BYTE_SIZE as u32;
    header.section_count = entries.len() as u32;
    header.header_crc32c = 0;
    let mut header_bytes = [0; HEADER_BYTE_SIZE];
    header.encode(&mut header_bytes);
    output[..HEADER_BYTE_SIZE].copy_from_slice(&header_bytes);
    entries.sort_by_key(|(descriptor, _)| descriptor.section_type);
    for (index, (descriptor, payload)) in entries.iter().enumerate() {
        let start = HEADER_BYTE_SIZE + index * SECTION_DESCRIPTOR_SIZE;
        output[start..start + SECTION_DESCRIPTOR_SIZE].copy_from_slice(bytemuck::bytes_of(descriptor));
        let offset = descriptor.byte_offset as usize;
        output[offset..offset + payload.len()].copy_from_slice(payload);
    }
    ten::seal_whole_file_crc32c(&mut output);
    check_whole_file_crc32c(&output).map_err(|error| error.to_string())?;
    let result_header = Container10dHeader::parse(&output).map_err(|error| error.to_string())?;
    let result_table = ten::parse_section_table(&output, &result_header).map_err(|error| error.to_string())?;
    check_impostor_alignment(&output, result_table)?;
    for (expected, payload) in entries {
        let actual = result_table.iter().find(|row| row.section_type == expected.section_type)
            .ok_or("Repacked 10D lost a source section")?;
        if actual != &expected || section(&output, actual)? != payload {
            return Err("Repacked 10D changed an admitted section or descriptor".into());
        }
    }
    let surf_descriptor = result_table.iter().find(|row| row.typ() == Some(SectionType::HierarchicalSurfels))
        .ok_or("Repacked 10D has no SURF section")?;
    let payload = section(&output, surf_descriptor)?;
    if (payload.as_ptr() as usize) % std::mem::align_of::<SurfelSectionMiniHeader>() != 0 {
        return Err("Repacked SURF payload is not aligned for native verification".into());
    }
    decode_surfel_section(payload).map_err(|error| error.to_string())?;
    Ok(output)
}

fn subtract(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn turntable(surfels: &[SurfelBinaryRecord], header: &SurfelSectionMiniHeader) -> RadianceLattice {
    let (width, height) = (TILE * 4, TILE * 2);
    let mut pixels = vec![0; width * height * 4];
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[19, 25, 34, 255]);
    }
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    let directions = [[0.0, 1.0], [diagonal, diagonal], [1.0, 0.0], [diagonal, -diagonal],
        [0.0, -1.0], [-diagonal, -diagonal], [-1.0, 0.0], [-diagonal, diagonal]];
    let scale = (TILE as f32 * 0.45) / header.sphere_radius;
    let mut order = (0..surfels.len()).collect::<Vec<_>>();
    for (view, [sin, cos]) in directions.into_iter().enumerate() {
        let eye = [sin * 0.970_142_5, 0.242_535_64, cos * 0.970_142_5];
        let right = [cos, 0.0, -sin];
        let up = cross(eye, right);
        order.sort_unstable_by(|&a, &b| {
            dot(subtract(surfels[a].position, header.sphere_center), eye)
                .total_cmp(&dot(subtract(surfels[b].position, header.sphere_center), eye))
                .then(a.cmp(&b))
        });
        let offset = [(view % 4) * TILE, (view / 4) * TILE];
        for &index in &order {
            let surfel = surfels[index];
            let normal = decode_octahedral_normal(surfel.normal_oct32);
            let [x, y, z] = normal;
            let sign = if z >= 0.0 { 1.0 } else { -1.0 };
            let a = -1.0 / (sign + z);
            let b = x * y * a;
            let tangent = [1.0 + sign * x * x * a, sign * b, -sign * x];
            let bitangent = [b, sign + y * y * a, -y];
            let center = subtract(surfel.position, header.sphere_center);
            let [major, minor] = surfel.radii.map(f16_to_f32);
            let pivot = [TILE as f32 * 0.5 + dot(center, right) * scale,
                TILE as f32 * 0.5 - dot(center, up) * scale];
            let t = [dot(tangent, right) * major * scale, -dot(tangent, up) * major * scale];
            let b = [dot(bitangent, right) * minor * scale, -dot(bitangent, up) * minor * scale];
            let shade = 0.45 + 0.55 * dot(normal, eye).abs();
            paint_splat(&mut pixels, width, offset, pivot, t, b, shade);
        }
    }
    RadianceLattice {
        width: width as u32,
        height: height as u32,
        channels: 4,
        primaries_iri: "http://www.w3.org/ns/ttml/parameter/rec709".into(),
        transfer_iri: "http://www.w3.org/ns/ttml/parameter/sRGB".into(),
        samples: LatticeSamples::U8(pixels),
    }
}

fn paint_splat(pixels: &mut [u8], width: usize, offset: [usize; 2], pivot: [f32; 2],
    tangent: [f32; 2], bitangent: [f32; 2], shade: f32) {
    let [t0, t1] = tangent;
    let [b0, b1] = bitangent;
    let determinant = t0 * b1 - t1 * b0;
    if determinant.abs() < 1e-5 {
        return;
    }
    let span = [(t0 * t0 + b0 * b0).sqrt(), (t1 * t1 + b1 * b1).sqrt()];
    let min: [usize; 2] = std::array::from_fn(|axis|
        (pivot[axis] - span[axis]).floor().clamp(0.0, TILE as f32) as usize);
    let max: [usize; 2] = std::array::from_fn(|axis|
        (pivot[axis] + span[axis]).ceil().clamp(0.0, TILE as f32) as usize);
    let color = [174.0, 198.0, 228.0].map(|channel| channel * shade);
    for y in min[1]..max[1] {
        for x in min[0]..max[0] {
            let dx = (x as f32 + 0.5) - pivot[0];
            let dy = (y as f32 + 0.5) - pivot[1];
            let u = (b1 * dx - b0 * dy) / determinant;
            let v = (t0 * dy - t1 * dx) / determinant;
            let d2 = u * u + v * v;
            if d2 <= 1.0 {
                let alpha = (-2.0 * d2).exp();
                let index = ((y + offset[1]) * width + x + offset[0]) * 4;
                for (channel, target) in pixels[index..index + 3].iter_mut().zip(color) {
                    *channel = (f32::from(*channel) * (1.0 - alpha) + target * alpha).round() as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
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
    fn consolidate_anisotropic_surfels_prunes_floater_and_seals_surf1_holo() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // Simple quad mesh with 2 triangles to back the HOLO leaf container.
        let quad = Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            min: [0.0, 0.0, 0.0],
            max: [1.0, 1.0, 0.0],
        };
        let mesh_h = host.workspace.insert(Artifact::Mesh(quad), host.limits).unwrap();

        // Construct anisotropic sheet surfels (3:1 aspect) plus 1 isolated outlier floater.
        let mut surfel_vals = Vec::new();
        for j in 0..4 {
            for i in 0..4 {
                surfel_vals.push(Value::Record(BTreeMap::from([
                    (
                        "position".into(),
                        Value::List(vec![
                            Value::F64(0.1 + 0.25 * i as f64),
                            Value::F64(0.1 + 0.25 * j as f64),
                            Value::F64(0.02 * ((i + j) % 2) as f64),
                        ]),
                    ),
                    (
                        "normal".into(),
                        Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
                    ),
                    (
                        "radii".into(),
                        Value::List(vec![Value::F64(0.12), Value::F64(0.04)]),
                    ),
                ])));
            }
        }
        // Outlier floater far away at z = 9.5 m
        surfel_vals.push(Value::Record(BTreeMap::from([
            (
                "position".into(),
                Value::List(vec![Value::F64(9.5), Value::F64(9.5), Value::F64(9.5)]),
            ),
            (
                "normal".into(),
                Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
            ),
            (
                "radii".into(),
                Value::List(vec![Value::F64(0.05), Value::F64(0.05)]),
            ),
        ])));

        let args = BTreeMap::from([
            ("mesh".into(), mesh_h),
            ("surfels".into(), Value::List(surfel_vals)),
            ("knn".into(), Value::U64(4)),
            ("min_density_neighbors".into(), Value::U64(2)),
            ("floater_radius_factor".into(), Value::F64(4.0)),
            ("enable_visibility_filter".into(), Value::Bool(false)),
        ]);
        let res = host
            .consolidate_anisotropic_surfels_10d(&args)
            .expect("consolidate_anisotropic_surfels_10d succeeds");
        let rec = record(&res).unwrap();
        assert_eq!(rec.get("input_count"), Some(&Value::U64(17)));
        assert_eq!(rec.get("consolidated_count"), Some(&Value::U64(16)));
        assert_eq!(rec.get("pruned_floater_count"), Some(&Value::U64(1)));
        let ratio = num(required(rec, "mean_anisotropy_ratio").unwrap()).unwrap();
        assert!(ratio > 2.5, "anisotropy ratio should preserve 3:1 elongation, got {ratio}");

        let asset_bytes = &host.workspace.encoded(required(rec, "asset").unwrap()).unwrap().bytes;
        let v = verify_entity_10d(asset_bytes);
        assert!(v.valid && v.crc32c_valid && v.reverse_lod_valid);
        assert_eq!(v.surfels.as_ref().map(|s| s.surfel_count), Some(16));
    }

    #[test]
    fn deadload_equilibrium_accepts_stable_table_and_flags_tipping_or_floating_parts() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // 1. Balanced 2-part T-table resting cleanly on ground y = 0.0 -> stable == true.
        let stable_parts = Value::List(vec![
            Value::Record(BTreeMap::from([
                ("part_id".into(), Value::String("pedestal".into())),
                ("bounds_min_m".into(), Value::List(vec![Value::F64(-0.4), Value::F64(0.0), Value::F64(-0.4)])),
                ("bounds_max_m".into(), Value::List(vec![Value::F64(0.4), Value::F64(0.8), Value::F64(0.4)])),
                ("mass_kg".into(), Value::F64(40.0)),
            ])),
            Value::Record(BTreeMap::from([
                ("part_id".into(), Value::String("tabletop".into())),
                ("bounds_min_m".into(), Value::List(vec![Value::F64(-0.6), Value::F64(0.8), Value::F64(-0.6)])),
                ("bounds_max_m".into(), Value::List(vec![Value::F64(0.6), Value::F64(0.9), Value::F64(0.6)])),
                ("mass_kg".into(), Value::F64(20.0)),
            ])),
        ]);
        let stable_res = host
            .audit_deadload_structural_equilibrium(&BTreeMap::from([("parts".into(), stable_parts)]))
            .expect("stable deadload audit");
        let srec = record(&stable_res).unwrap();
        assert_eq!(srec.get("stable"), Some(&Value::Bool(true)));
        assert_eq!(srec.get("floating_part_count"), Some(&Value::U64(0)));
        assert!(num(required(srec, "tipping_safety_factor").unwrap()).unwrap() >= 1.5);
        assert!(num(required(srec, "support_polygon_margin_m").unwrap()).unwrap() > 0.2);

        // 2. Unbalanced overhanging wing + disconnected floating block -> stable == false.
        let unstable_parts = Value::List(vec![
            Value::Record(BTreeMap::from([
                ("part_id".into(), Value::String("base_foot".into())),
                ("bounds_min_m".into(), Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)])),
                ("bounds_max_m".into(), Value::List(vec![Value::F64(0.2), Value::F64(0.8), Value::F64(0.2)])),
                ("mass_kg".into(), Value::F64(10.0)),
            ])),
            Value::Record(BTreeMap::from([
                ("part_id".into(), Value::String("overhang".into())),
                ("bounds_min_m".into(), Value::List(vec![Value::F64(0.2), Value::F64(0.7), Value::F64(0.0)])),
                ("bounds_max_m".into(), Value::List(vec![Value::F64(1.8), Value::F64(0.85), Value::F64(0.2)])),
                ("mass_kg".into(), Value::F64(45.0)),
            ])),
            Value::Record(BTreeMap::from([
                ("part_id".into(), Value::String("floater".into())),
                ("bounds_min_m".into(), Value::List(vec![Value::F64(0.0), Value::F64(1.5), Value::F64(0.0)])),
                ("bounds_max_m".into(), Value::List(vec![Value::F64(0.2), Value::F64(1.7), Value::F64(0.2)])),
                ("mass_kg".into(), Value::F64(5.0)),
            ])),
        ]);
        let unstable_res = host
            .audit_deadload_structural_equilibrium(&BTreeMap::from([("parts".into(), unstable_parts)]))
            .expect("unstable deadload audit");
        let urec = record(&unstable_res).unwrap();
        assert_eq!(urec.get("stable"), Some(&Value::Bool(false)));
        assert_eq!(urec.get("floating_part_count"), Some(&Value::U64(1)));
        assert!(num(required(urec, "support_polygon_margin_m").unwrap()).unwrap() < 0.0);
    }
}
