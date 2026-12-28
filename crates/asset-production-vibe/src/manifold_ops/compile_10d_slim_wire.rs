//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Slim Wire `.10d` runtime packaging (`REQ-ASSET-02`, `REQ-ASSET-03`): splits offline
//! authoring sections (`Topology`, `SpatialIndex`) into companion `.10d.offline-master`
//! sidecars while enforcing `non_render_bytes / total_bytes <= 0.15` and preserving
//! mandatory `HOLO` (`0x0306`) phase-space sealing on every container.

use qualia_core_db::container_10d::{
    crc32c, encode_container, encode_manifold_identity_v2, holographic_phase_encoded_len,
    integrity::check_whole_file_crc32c, manifold_identity_v2_encoded_len, parse_section_table,
    seal_whole_file_crc32c, AlignmentTier, Container10dHeader, HolographicPhaseHeader,
    SectionDescriptor, SectionInput, SectionType, TypedFieldRecord, TypedPayloadResolver,
    FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, HOLOGRAPHIC_MAX_RAYMARCH_STEPS,
    HOLOGRAPHIC_PHASE_HEADER_SIZE, HOLOGRAPHIC_PHASE_TAG, HOLOGRAPHIC_PHASE_VERSION, MAGIC_MSHL,
    MANIFOLD_IDENTITY_V2_MAX_FIELDS, MSHL_VERSION_V2,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Maximum permitted non-render byte overhead ratio on runtime delivery `.10d` streams.
pub const MAX_RUNTIME_NON_RENDER_RATIO: f64 = 0.15;
/// Canonical companion sidecar suffix carrying stripped offline authoring tables.
pub const OFFLINE_MASTER_SIDECAR_SUFFIX: &str = ".offline-master";
/// Canonical schema identifier for open-master archive manifests linking runtime and offline parts.
pub const OPEN_MASTER_MANIFEST_SCHEMA: &str = "synth.open-master-archive/v1";

/// Returns `true` for heavyweight offline authoring sections split out of runtime wire `.10d`.
#[inline]
pub const fn is_offline_authoring_section(section: SectionType) -> bool {
    matches!(section, SectionType::Topology | SectionType::SpatialIndex)
}

/// Returns `true` for render, geometry, material, animation, LOD, and continuous-field sections.
#[inline]
pub const fn is_render_delivery_section(section: SectionType) -> bool {
    use SectionType::*;
    matches!(
        section,
        QuantizedMesh | Tensor10DNodes | FieldSidecar | CorrespondenceMap | SurfaceReading
            | Materials | TextureCoordinates | SkeletalAnimation | ProceduralSynthesis
            | ImpostorAtlas | HierarchicalSurfels | HyperspectralCube | VoxelLattice
            | ClusterDag | SignedDistanceBrick
    )
}

/// Quantitative byte breakdown and structural flags for a `.10d` container.
#[derive(Debug, Clone, PartialEq)]
pub struct SlimWireMetrics {
    pub original_bytes: usize,
    pub runtime_bytes: usize,
    pub offline_master_bytes: usize,
    pub stripped_section_bytes: usize,
    pub render_section_bytes: usize,
    pub non_render_bytes: usize,
    pub non_render_ratio: f64,
    pub wire_reduction_ratio: f64,
    pub stripped_sections: Vec<u8>,
    pub has_holo_0x0306: bool,
    pub has_mshl_v2: bool,
    pub has_impostor_atlas: bool,
}

/// Output of [`split_10d_slim_wire`]: slim runtime delivery `.10d` + intact `.10d.offline-master`.
#[derive(Debug, Clone)]
pub struct SlimWireSplitOutput {
    pub runtime_10d: Vec<u8>,
    pub offline_master_sidecar: Vec<u8>,
    pub metrics: SlimWireMetrics,
}

/// Inputs for [`emit_open_master_manifest`] binding editable open masters to slim runtime streams.
#[derive(Debug, Clone)]
pub struct OpenMasterManifestInput<'a> {
    pub asset_uri: &'a str,
    pub quality_profile: &'a str,
    pub spdx_license: &'a str,
    pub creator: &'a str,
    pub attribution_notice: &'a str,
    pub runtime_10d_filename: &'a str,
    pub offline_master_filename: &'a str,
    pub runtime_10d_bytes: &'a [u8],
    pub offline_master_bytes: &'a [u8],
    pub open_master_bytes: &'a [u8],
    pub metrics: &'a SlimWireMetrics,
}

/// Structural check verifying whole-file CRC-32C, valid section table, `MID2` manifest,
/// and a CRC-valid `FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE` (`0x0306`) `HOLO` payload.
pub fn has_verified_holo_0x0306(bytes: &[u8]) -> Result<bool, String> {
    check_whole_file_crc32c(bytes).map_err(|e| format!("10d CRC-32C failed: {e}"))?;
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut out = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let resolver = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut out)
        .map_err(|e| format!("10d resolver failed: {e}"))?;
    if !resolver.has_manifest() {
        return Ok(false);
    }
    for res in resolver.payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE) {
        let tp = res.map_err(|e| format!("10d HOLO payload resolve failed: {e}"))?;
        if validate_holo_payload(tp.bytes) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn validate_holo_payload(payload: &[u8]) -> bool {
    if payload.len() < HOLOGRAPHIC_PHASE_HEADER_SIZE {
        return false;
    }
    let hdr: HolographicPhaseHeader =
        bytemuck::pod_read_unaligned(&payload[..HOLOGRAPHIC_PHASE_HEADER_SIZE]);
    if hdr.magic != HOLOGRAPHIC_PHASE_TAG
        || hdr.version != HOLOGRAPHIC_PHASE_VERSION
        || hdr.header_crc32c != hdr.compute_header_crc32c()
        || hdr.max_raymarch_steps == 0
        || u32::from(hdr.max_raymarch_steps) > HOLOGRAPHIC_MAX_RAYMARCH_STEPS
    {
        return false;
    }
    let Some(expected_len) = holographic_phase_encoded_len(
        usize::from(hdr.holo_segment_count),
        usize::from(hdr.wavefield_count),
    ) else {
        return false;
    };
    payload.len() == expected_len
        && crc32c(&payload[HOLOGRAPHIC_PHASE_HEADER_SIZE..expected_len]) == hdr.payload_crc32c
}

fn descriptor_slice<'a>(bytes: &'a [u8], desc: &SectionDescriptor) -> Result<&'a [u8], String> {
    let start = desc.byte_offset as usize;
    let end = start
        .checked_add(desc.byte_length as usize)
        .filter(|&e| e <= bytes.len())
        .ok_or_else(|| format!("10d section {} out of bounds", desc.section_type))?;
    Ok(&bytes[start..end])
}

fn is_mshl_v2_payload(payload: &[u8]) -> bool {
    payload.len() >= 8
        && payload[..4] == MAGIC_MSHL
        && u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]) == MSHL_VERSION_V2
}

/// Inspect wire size, render vs non-render overhead, `HOLO 0x0306`, `MSHL` v2, and `ImpostorAtlas`.
pub fn inspect_10d_wire_metrics(bytes: &[u8]) -> Result<SlimWireMetrics, String> {
    check_whole_file_crc32c(bytes).map_err(|e| format!("10d CRC-32C failed: {e}"))?;
    let header = Container10dHeader::parse(bytes).map_err(|e| format!("10d header: {e}"))?;
    let descs = parse_section_table(bytes, &header).map_err(|e| format!("10d table: {e}"))?;
    let has_holo = has_verified_holo_0x0306(bytes)?;
    let (mut render_bytes, mut has_mshl_v2, mut has_impostor_atlas) = (0usize, false, false);
    for desc in descs {
        let typ = desc.typ().ok_or_else(|| format!("Unknown section {}", desc.section_type))?;
        let slice = descriptor_slice(bytes, desc)?;
        if is_render_delivery_section(typ) {
            render_bytes = render_bytes.saturating_add(slice.len());
        }
        has_mshl_v2 |= typ == SectionType::ClusterDag && is_mshl_v2_payload(slice);
        has_impostor_atlas |= typ == SectionType::ImpostorAtlas && !slice.is_empty();
    }
    let total = bytes.len();
    let non_render = total.saturating_sub(render_bytes);
    let ratio = if total == 0 { 1.0 } else { non_render as f64 / total as f64 };
    Ok(SlimWireMetrics {
        original_bytes: total, runtime_bytes: total, offline_master_bytes: 0,
        stripped_section_bytes: 0, render_section_bytes: render_bytes, non_render_bytes: non_render,
        non_render_ratio: ratio, wire_reduction_ratio: 0.0, stripped_sections: Vec::new(),
        has_holo_0x0306: has_holo, has_mshl_v2, has_impostor_atlas,
    })
}

pub(super) fn encode_sealed_sections(
    header: &Container10dHeader,
    inputs: &[SectionInput<'_>],
) -> Result<Vec<u8>, String> {
    let mut clean = *header;
    clean.header_crc32c = 0;
    clean.section_table_offset = 0;
    clean.section_count = 0;
    let payload_sum: usize = inputs.iter().map(|s| s.payload.len().saturating_add(64)).sum();
    let mut out = vec![0u8; 64 + inputs.len() * 24 + payload_sum + 128];
    let written = encode_container(&clean, inputs, &mut out)
        .map_err(|e| format!("10d container encode failed: {e}"))?;
    out.truncate(written);
    seal_whole_file_crc32c(&mut out);
    Ok(out)
}

/// Split offline authoring sections (`Topology`, `SpatialIndex`) out of `master_10d` into a
/// CRC-sealed `.10d.offline-master` sidecar while producing a slim runtime delivery `.10d`.
///
/// Always preserves mandatory `HOLO 0x0306` on both outputs. When `enforce_non_render_cap` is
/// `true`, fails closed if `non_render_bytes / total_bytes > 0.15`.
pub fn split_10d_slim_wire(
    master_10d: &[u8],
    enforce_non_render_cap: bool,
) -> Result<SlimWireSplitOutput, String> {
    check_whole_file_crc32c(master_10d).map_err(|e| format!("Master 10d CRC-32C failed: {e}"))?;
    let header = Container10dHeader::parse(master_10d).map_err(|e| format!("Master header: {e}"))?;
    let descs = parse_section_table(master_10d, &header).map_err(|e| format!("Master table: {e}"))?;

    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut field_buf = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let resolver = TypedPayloadResolver::new(master_10d, &[], &mut scratch, &mut field_buf)
        .map_err(|e| format!("Master MID2 resolver failed: {e}"))?;
    let identity = *resolver
        .identity()
        .ok_or("Slim-wire split requires Holographic 10D v2 MID2 manifest")?;
    let holo_payload = resolver
        .payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
        .find_map(|res| res.ok().filter(|tp| validate_holo_payload(tp.bytes)))
        .ok_or("Slim-wire split requires mandatory HOLO 0x0306 phase-space payload")?;
    let holo_bytes = holo_payload.bytes.to_vec();
    let holo_field_template = holo_payload.record;

    let mut runtime_inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descs.len());
    let mut offline_inputs: Vec<SectionInput<'_>> = Vec::with_capacity(4);
    let mut stripped_sections = Vec::new();
    let mut stripped_section_bytes = 0usize;

    for desc in descs {
        let typ = desc.typ().ok_or_else(|| format!("Unknown section {}", desc.section_type))?;
        let tier = desc.tier().ok_or_else(|| format!("Unknown tier {}", desc.alignment_tier))?;
        if typ == SectionType::ManifoldIdentityV2 {
            continue;
        }
        let payload = descriptor_slice(master_10d, desc)?;
        let input = SectionInput {
            section_type: typ,
            alignment_tier: tier,
            stride: desc.stride,
            element_count: desc.element_count,
            payload,
        };
        if is_offline_authoring_section(typ) {
            stripped_sections.push(typ as u8);
            stripped_section_bytes = stripped_section_bytes.saturating_add(payload.len());
            offline_inputs.push(input);
        } else {
            runtime_inputs.push(input);
        }
    }

    let runtime_fields: Vec<TypedFieldRecord> = resolver
        .fields()
        .iter()
        .copied()
        .filter(|f| {
            f.payload_section_id == 0
                || runtime_inputs.iter().any(|s| s.section_type as u32 == f.payload_section_id)
        })
        .collect();
    let rt_cap = manifold_identity_v2_encoded_len(runtime_fields.len())
        .map_err(|e| format!("Runtime MID2 size failed: {e:?}"))?;
    let mut runtime_mid2 = vec![0u8; rt_cap];
    let rt_len = encode_manifold_identity_v2(&identity, &runtime_fields, &mut runtime_mid2)
        .map_err(|e| format!("Runtime MID2 encode failed: {e:?}"))?;
    runtime_mid2.truncate(rt_len);
    runtime_inputs.push(SectionInput {
        section_type: SectionType::ManifoldIdentityV2,
        alignment_tier: AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &runtime_mid2,
    });
    let runtime_10d = encode_sealed_sections(&header, &runtime_inputs)?;

    let sidecar_holo_field = TypedFieldRecord {
        field_id: holo_field_template.field_id,
        kind: FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
        flags: 0,
        unit_id: holo_field_template.unit_id,
        payload_section_id: SectionType::FieldSidecar as u32,
        payload_offset: 0,
        payload_length: holo_bytes.len() as u64,
    };
    let mut sidecar_fields = vec![sidecar_holo_field];
    for &f in resolver.fields() {
        let is_offline_ref = f.payload_section_id == SectionType::Topology as u32
            || f.payload_section_id == SectionType::SpatialIndex as u32;
        if is_offline_ref && f.field_id != sidecar_holo_field.field_id {
            sidecar_fields.push(f);
        }
    }
    sidecar_fields.sort_by_key(|f| f.field_id);
    let sc_cap = manifold_identity_v2_encoded_len(sidecar_fields.len())
        .map_err(|e| format!("Offline sidecar MID2 size failed: {e:?}"))?;
    let mut sidecar_mid2 = vec![0u8; sc_cap];
    let sc_len = encode_manifold_identity_v2(&identity, &sidecar_fields, &mut sidecar_mid2)
        .map_err(|e| format!("Offline sidecar MID2 encode failed: {e:?}"))?;
    sidecar_mid2.truncate(sc_len);
    offline_inputs.push(SectionInput {
        section_type: SectionType::FieldSidecar,
        alignment_tier: AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &holo_bytes,
    });
    offline_inputs.push(SectionInput {
        section_type: SectionType::ManifoldIdentityV2,
        alignment_tier: AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &sidecar_mid2,
    });
    let offline_master_sidecar = encode_sealed_sections(&header, &offline_inputs)?;

    if !has_verified_holo_0x0306(&runtime_10d)? || !has_verified_holo_0x0306(&offline_master_sidecar)? {
        return Err("Slim-wire split lost mandatory HOLO 0x0306 sealing".into());
    }

    let mut metrics = inspect_10d_wire_metrics(&runtime_10d)?;
    metrics.original_bytes = master_10d.len();
    metrics.runtime_bytes = runtime_10d.len();
    metrics.offline_master_bytes = offline_master_sidecar.len();
    metrics.stripped_section_bytes = stripped_section_bytes;
    metrics.stripped_sections = stripped_sections;
    metrics.wire_reduction_ratio = if master_10d.is_empty() {
        0.0
    } else {
        1.0 - (runtime_10d.len() as f64 / master_10d.len() as f64)
    };

    if enforce_non_render_cap && metrics.non_render_ratio > MAX_RUNTIME_NON_RENDER_RATIO {
        return Err(format!(
            "Runtime .10d non-render ratio {:.4} exceeds cap {:.2} ({}B / {}B)",
            metrics.non_render_ratio,
            MAX_RUNTIME_NON_RENDER_RATIO,
            metrics.non_render_bytes,
            metrics.runtime_bytes
        ));
    }

    Ok(SlimWireSplitOutput {
        runtime_10d,
        offline_master_sidecar,
        metrics,
    })
}

/// Losslessly rehydrate a full open-master `.10d` from a slim runtime `.10d` and its
/// `.10d.offline-master` companion sidecar (fail-closed on entity mismatch or CRC failure).
pub fn rehydrate_master_10d_from_slim_and_sidecar(
    runtime_10d: &[u8],
    offline_master_sidecar: &[u8],
) -> Result<Vec<u8>, String> {
    if !has_verified_holo_0x0306(runtime_10d)? || !has_verified_holo_0x0306(offline_master_sidecar)? {
        return Err("Rehydration requires verified HOLO 0x0306 on both runtime and sidecar".into());
    }
    let mut s1 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut f1 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let r1 = TypedPayloadResolver::new(runtime_10d, &[], &mut s1, &mut f1)
        .map_err(|e| format!("Runtime MID2 decode failed: {e}"))?;
    let mut s2 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut f2 = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let r2 = TypedPayloadResolver::new(offline_master_sidecar, &[], &mut s2, &mut f2)
        .map_err(|e| format!("Sidecar MID2 decode failed: {e}"))?;
    let id1 = *r1.identity().ok_or("Runtime missing MID2")?;
    let id2 = *r2.identity().ok_or("Sidecar missing MID2")?;
    if id1.entity_id != id2.entity_id {
        return Err("Runtime .10d and offline-master sidecar entity_id mismatch".into());
    }

    let hdr1 = Container10dHeader::parse(runtime_10d).map_err(|e| format!("Runtime header: {e}"))?;
    let descs1 = parse_section_table(runtime_10d, &hdr1).map_err(|e| format!("Runtime table: {e}"))?;
    let hdr2 = Container10dHeader::parse(offline_master_sidecar)
        .map_err(|e| format!("Sidecar header: {e}"))?;
    let descs2 = parse_section_table(offline_master_sidecar, &hdr2)
        .map_err(|e| format!("Sidecar table: {e}"))?;

    // Restore any MID2 typed-field declarations targeting Topology / SpatialIndex from sidecar.
    let mut merged_fields: Vec<TypedFieldRecord> = r1.fields().to_vec();
    let mut restored_any_field = false;
    for &f in r2.fields() {
        let is_offline_ref = f.payload_section_id == SectionType::Topology as u32
            || f.payload_section_id == SectionType::SpatialIndex as u32;
        if is_offline_ref && !merged_fields.iter().any(|existing| existing.field_id == f.field_id) {
            merged_fields.push(f);
            restored_any_field = true;
        }
    }
    let rehydrated_mid2 = if restored_any_field {
        merged_fields.sort_by_key(|f| f.field_id);
        let cap = manifold_identity_v2_encoded_len(merged_fields.len())
            .map_err(|e| format!("Rehydrated MID2 size failed: {e:?}"))?;
        let mut buf = vec![0u8; cap];
        let len = encode_manifold_identity_v2(&id1, &merged_fields, &mut buf)
            .map_err(|e| format!("Rehydrated MID2 encode failed: {e:?}"))?;
        buf.truncate(len);
        Some(buf)
    } else {
        None
    };

    let mut merged: Vec<SectionInput<'_>> = Vec::with_capacity(descs1.len() + 2);
    for desc in descs1 {
        let typ = desc.typ().ok_or("Invalid runtime section type")?;
        let payload = if typ == SectionType::ManifoldIdentityV2 {
            rehydrated_mid2
                .as_deref()
                .unwrap_or(descriptor_slice(runtime_10d, desc)?)
        } else {
            descriptor_slice(runtime_10d, desc)?
        };
        merged.push(SectionInput {
            section_type: typ,
            alignment_tier: desc.tier().ok_or("Invalid runtime alignment tier")?,
            stride: desc.stride,
            element_count: desc.element_count,
            payload,
        });
    }
    for desc in descs2 {
        let typ = desc.typ().ok_or("Invalid sidecar section type")?;
        if is_offline_authoring_section(typ) && !merged.iter().any(|s| s.section_type == typ) {
            merged.push(SectionInput {
                section_type: typ,
                alignment_tier: desc.tier().ok_or("Invalid sidecar alignment tier")?,
                stride: desc.stride,
                element_count: desc.element_count,
                payload: descriptor_slice(offline_master_sidecar, desc)?,
            });
        }
    }
    encode_sealed_sections(&hdr1, &merged)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Emit a canonical `synth.open-master-archive/v1` JSON manifest preserving full editable
/// open-master lineage alongside slim runtime delivery `.10d` telemetry.
pub fn emit_open_master_manifest(input: &OpenMasterManifestInput<'_>) -> Result<Value, String> {
    if !has_verified_holo_0x0306(input.runtime_10d_bytes)?
        || !has_verified_holo_0x0306(input.offline_master_bytes)?
    {
        return Err("Cannot emit open-master manifest without verified HOLO 0x0306".into());
    }
    let stripped: Vec<&str> = input.metrics.stripped_sections.iter().map(|&raw| match SectionType::from_u8(raw) {
        Some(SectionType::Topology) => "Topology",
        Some(SectionType::SpatialIndex) => "SpatialIndex",
        _ => "OfflineAuthoring",
    }).collect();
    Ok(json!({
        "schema": OPEN_MASTER_MANIFEST_SCHEMA,
        "archive_pattern": "3-part-open-master-and-sealed-qualia",
        "asset_uri": input.asset_uri,
        "quality_profile": input.quality_profile,
        "part_1_editable_open_masters": {
            "offline_master_sidecar": input.offline_master_filename,
            "offline_master_sidecar_sha256": sha256_hex(input.offline_master_bytes),
            "offline_master_sidecar_bytes": input.offline_master_bytes.len(),
            "open_master_sha256": sha256_hex(input.open_master_bytes),
            "open_master_bytes": input.open_master_bytes.len(),
            "stripped_authoring_sections": stripped,
        },
        "part_2_semantic_provenance_and_governance": {
            "spdx_license": input.spdx_license, "creator": input.creator,
            "attribution_notice": input.attribution_notice,
        },
        "part_3_sealed_qualia_embodiment": {
            "runtime_10d": input.runtime_10d_filename,
            "runtime_10d_sha256": sha256_hex(input.runtime_10d_bytes),
            "runtime_10d_bytes": input.runtime_10d_bytes.len(),
            "holo_0x0306_present": input.metrics.has_holo_0x0306,
            "mshl_v2_present": input.metrics.has_mshl_v2,
            "impostor_atlas_present": input.metrics.has_impostor_atlas,
            "wire_reduction_ratio": input.metrics.wire_reduction_ratio,
            "non_render_bytes": input.metrics.non_render_bytes,
            "non_render_ratio": input.metrics.non_render_ratio,
            "max_runtime_non_render_ratio": MAX_RUNTIME_NON_RENDER_RATIO,
            "non_render_budget_ok": input.metrics.non_render_ratio <= MAX_RUNTIME_NON_RENDER_RATIO,
        },
    }))
}
