//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Genuine Two-Tier `.10d` Constituency (`AREF` / `IOVR` / `INST` + `Tensor10DNodes` +
//! `HOLO 0x0306`) for multi-asset scenes/assemblies without flattening leaf meshes.

pub use super::compile_10d_impostor_lod::{
    attach_impostor_atlas_v2_section, package_runtime_archetype_10d, RuntimeArchetypeOptions,
    RuntimeArchetypePackage,
};
use super::compile_10d_slim_wire::{encode_sealed_sections, has_verified_holo_0x0306};
use bytemuck::Zeroable;
use qualia_core_db::container_10d::{
    decode_archetype_ref_record, decode_instance_overrides_with_physiology_into,
    encode_archetype_ref_record, encode_holographic_phase_section, encode_instance_batch,
    encode_instance_overrides, encode_instance_overrides_with_physiology,
    encode_manifold_identity_v2, holographic_phase_encoded_len, instance_batch_encoded_len,
    instance_override_v2_encoded_len, manifold_identity_v2_encoded_len, write_node_section_aos,
    AlignmentTier, ArchetypeDigestAlg, ArchetypeRefRecord, ArchetypeTargetKind, Container10dHeader,
    EulerianWavefieldRecord, HolographicPhaseHeader, InstanceBatchRecord, ManifoldIdentityV2,
    NodeMiniHeader, PhysiologicalEmfOverride8, SectionInput, SectionType, SsmInstanceCoeff,
    StableEntityId, TypedFieldRecord, TypedPayloadResolver, ARCHETYPE_REF_RECORD_SIZE,
    FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, FIELD_KIND_INSTANCE_BATCH,
    FIELD_KIND_INSTANCE_OVERRIDES, HOLOGRAPHIC_PHASE_TAG, HOLOGRAPHIC_PHASE_VERSION,
    MANIFOLD_IDENTITY_V2_MAX_FIELDS, MAX_INSTANCE_SSM_COEFFS, OVERRIDE_FLAG_BATCH_NODES,
    OVERRIDE_FLAG_COORDS_10D, OVERRIDE_FLAG_MATERIAL_VARIANT, OVERRIDE_FLAG_PHYSIOLOGICAL_EMF,
    OVERRIDE_FLAG_PROC_SEED, OVERRIDE_FLAG_SSM_WEIGHTS,
};
use qualia_core_db::q42::m64_matter::M64HoloRecord;
use qualia_core_db::q_hash;
use qualia_core_db::tensor::Tensor10D;

/// External Mode-A Archetype `.10d` leaf referenced by a two-tier Mode-B scene container.
#[derive(Debug, Clone, Copy)]
pub struct TwoTierArchetypeLeaf<'a> {
    pub leaf_key: &'a str,
    pub taxon_or_class_iri: &'a str,
    pub archetype_10d_bytes: &'a [u8],
}

/// Single instance placement referencing a Mode-A archetype by index (`AREF` + `IOVR` + `INST`).
#[derive(Debug, Clone)]
pub struct TwoTierInstancePlacement {
    pub archetype_index: usize,
    pub entity_iri: String,
    pub position_xyz: [f32; 3],
    /// Unit 3D PGA motor `[s, e23, e31, e12, e01, e02, e03, e0123]`.
    pub pga_motor: [f32; 8],
    pub uniform_scale: f32,
    pub age_days: f32,
    pub proc_seed: u64,
    pub material_variant: u16,
    pub ssm_coeffs: Vec<SsmInstanceCoeff>,
    pub physiology: Option<PhysiologicalEmfOverride8>,
}

/// Output of [`compile_two_tier_scene_10d`]: Mode-B scene container with `AREF`/`IOVR`/`INST` + `HOLO`.
#[derive(Debug, Clone)]
pub struct TwoTierScenePackage {
    pub scene_10d: Vec<u8>,
    pub leaf_count: usize,
    pub instance_count: usize,
    pub flat_monolith_equivalent_bytes: usize,
    pub two_tier_bytes: usize,
}

struct VerifiedLeaf {
    digest: [u8; 32],
    entity_id: [u8; 16],
    taxon_hash: u64,
    subresource_hash: u64,
    byte_len: usize,
}

fn verify_archetype_leaves(leaves: &[TwoTierArchetypeLeaf<'_>]) -> Result<Vec<VerifiedLeaf>, String> {
    let mut out = Vec::with_capacity(leaves.len());
    for leaf in leaves {
        if !has_verified_holo_0x0306(leaf.archetype_10d_bytes)? {
            return Err(format!("Archetype leaf '{}' lacks verified HOLO 0x0306", leaf.leaf_key));
        }
        let mut s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut f = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let view = TypedPayloadResolver::new(leaf.archetype_10d_bytes, &[], &mut s, &mut f)
            .map_err(|e| format!("Archetype leaf '{}' MID2 invalid: {e}", leaf.leaf_key))?;
        let entity_id = view
            .identity()
            .ok_or_else(|| format!("Archetype leaf '{}' missing MID2", leaf.leaf_key))?
            .entity_id
            .0;
        if entity_id == [0u8; 16] {
            return Err(format!("Archetype leaf '{}' has zero entity_id", leaf.leaf_key));
        }
        out.push(VerifiedLeaf {
            digest: *blake3::hash(leaf.archetype_10d_bytes).as_bytes(),
            entity_id,
            taxon_hash: q_hash(leaf.taxon_or_class_iri).max(1),
            subresource_hash: q_hash(leaf.leaf_key).max(1),
            byte_len: leaf.archetype_10d_bytes.len(),
        });
    }
    Ok(out)
}

/// Compile a genuine two-tier Mode-B scene `.10d` container (`AREF` + `IOVR` + `INST` +
/// `Tensor10DNodes` + `HOLO 0x0306`) referencing external Mode-A Archetype `.10d` leaves
/// without flattening leaf meshes into a monolithic triangle soup.
pub fn compile_two_tier_scene_10d(
    scene_iri: &str,
    domain_id: u64,
    leaves: &[TwoTierArchetypeLeaf<'_>],
    placements: &[TwoTierInstancePlacement],
) -> Result<TwoTierScenePackage, String> {
    if leaves.is_empty() || placements.is_empty() {
        return Err("Two-tier scene requires at least one archetype leaf and one placement".into());
    }
    let max_placements = (MANIFOLD_IDENTITY_V2_MAX_FIELDS - 2) / 2;
    if placements.len() > max_placements {
        return Err(format!(
            "Two-tier scene placement count {} exceeds MID2 capacity ({max_placements})",
            placements.len()
        ));
    }

    let verified_leaves = verify_archetype_leaves(leaves)?;
    let mut sidecar = Vec::new();
    let mut fields = Vec::with_capacity(placements.len() * 2 + 2);
    let mut batch_records = Vec::with_capacity(placements.len());
    let mut nodes = Vec::with_capacity(placements.len());
    let mut flat_monolith_equivalent_bytes = 0usize;
    let mut aabb_min = [f32::INFINITY; 3];
    let mut aabb_max = [f32::NEG_INFINITY; 3];
    let mut next_field_id = 1u64;
    let mut any_v2_physiology = false;

    for (idx, p) in placements.iter().enumerate() {
        let leaf = verified_leaves
            .get(p.archetype_index)
            .ok_or_else(|| format!("Placement {idx} archetype_index {} out of bounds", p.archetype_index))?;
        flat_monolith_equivalent_bytes = flat_monolith_equivalent_bytes.saturating_add(leaf.byte_len);

        let mut flags = OVERRIDE_FLAG_COORDS_10D | OVERRIDE_FLAG_PROC_SEED | OVERRIDE_FLAG_BATCH_NODES;
        if !p.ssm_coeffs.is_empty() {
            flags |= OVERRIDE_FLAG_SSM_WEIGHTS;
        }
        if p.material_variant != 0 {
            flags |= OVERRIDE_FLAG_MATERIAL_VARIANT;
        }
        if p.physiology.is_some() {
            flags |= OVERRIDE_FLAG_PHYSIOLOGICAL_EMF;
            any_v2_physiology = true;
        }

        let aref = ArchetypeRefRecord::new(
            ArchetypeDigestAlg::Blake3_256,
            ArchetypeTargetKind::Archetype10D,
            flags,
            leaf.digest,
            leaf.entity_id,
            leaf.taxon_hash,
            leaf.subresource_hash,
        );
        let aref_off = sidecar.len() as u64;
        let mut aref_buf = [0u8; ARCHETYPE_REF_RECORD_SIZE];
        let aref_len = encode_archetype_ref_record(&aref, &mut aref_buf)
            .map_err(|e| format!("AREF encode failed: {e}"))?;
        sidecar.extend_from_slice(&aref_buf[..aref_len]);
        fields.push(TypedFieldRecord {
            field_id: next_field_id,
            kind: FIELD_KIND_ARCHETYPE_REF,
            flags: 0,
            unit_id: 0,
            payload_section_id: SectionType::FieldSidecar as u32,
            payload_offset: aref_off,
            payload_length: aref_len as u64,
        });
        next_field_id += 1;

        let iovr_off = sidecar.len() as u64;
        let iovr_cap = instance_override_v2_encoded_len(p.ssm_coeffs.len(), p.physiology.is_some())
            .ok_or("IOVR coefficient count exceeds limit")?;
        let mut iovr_buf = vec![0u8; iovr_cap];
        let iovr_len = if p.physiology.is_some() {
            encode_instance_overrides_with_physiology(
                p.age_days,
                p.uniform_scale,
                p.pga_motor,
                p.physiology,
                &p.ssm_coeffs,
                &mut iovr_buf,
            )
            .map_err(|e| format!("IOVR v2 encode failed: {e}"))?
        } else {
            encode_instance_overrides(
                p.age_days,
                p.uniform_scale,
                p.pga_motor,
                &p.ssm_coeffs,
                &mut iovr_buf,
            )
            .map_err(|e| format!("IOVR encode failed: {e}"))?
        };
        sidecar.extend_from_slice(&iovr_buf[..iovr_len]);
        fields.push(TypedFieldRecord {
            field_id: next_field_id,
            kind: FIELD_KIND_INSTANCE_OVERRIDES,
            flags: 0,
            unit_id: 0,
            payload_section_id: SectionType::FieldSidecar as u32,
            payload_offset: iovr_off,
            payload_length: iovr_len as u64,
        });
        next_field_id += 1;

        let mut ssm_q11 = [0i16; 4];
        for (slot, c) in p.ssm_coeffs.iter().take(4).enumerate() {
            ssm_q11[slot] = (c.sigma_weight * 2048.0).round().clamp(-32768.0, 32767.0) as i16;
        }
        let mut inst = InstanceBatchRecord {
            entity_id_hash: q_hash(&p.entity_iri).max(1),
            proc_seed: p.proc_seed,
            age_days: p.age_days,
            uniform_scale: p.uniform_scale,
            stage: 2,
            epistemic_flags: 1,
            material_variant: p.material_variant,
            energy_permill: 1000,
            damage_permill: 0,
            hydration_permill: 1000,
            wear_permill: 0,
            ssm_weights_q11: ssm_q11,
            pga_rotor: [p.pga_motor[0], p.pga_motor[1], p.pga_motor[2], p.pga_motor[3]],
            record_crc32c: 0,
        };
        inst.seal_crc32c();
        batch_records.push(inst);

        for axis in 0..3 {
            let pad = p.uniform_scale.max(0.5);
            aabb_min[axis] = aabb_min[axis].min(p.position_xyz[axis] - pad);
            aabb_max[axis] = aabb_max[axis].max(p.position_xyz[axis] + pad);
        }
        nodes.push(Tensor10D {
            q: 0.0,
            v: if domain_id == 1 { 2.0 } else { 0.0 },
            w: 3.0,
            x: p.position_xyz[0],
            y: p.position_xyz[1],
            z: p.position_xyz[2],
            t: p.age_days,
            alpha: 1.0,
            mu: 1.0,
            sigma: 0.5,
        });
    }

    let inst_off = sidecar.len() as u64;
    let inst_cap = instance_batch_encoded_len(batch_records.len()).ok_or("INST batch overflow")?;
    let mut inst_buf = vec![0u8; inst_cap];
    let inst_len = encode_instance_batch(&batch_records, &mut inst_buf)
        .map_err(|e| format!("INST encode failed: {e}"))?;
    sidecar.extend_from_slice(&inst_buf[..inst_len]);
    fields.push(TypedFieldRecord {
        field_id: next_field_id,
        kind: FIELD_KIND_INSTANCE_BATCH,
        flags: 0,
        unit_id: 0,
        payload_section_id: SectionType::FieldSidecar as u32,
        payload_offset: inst_off,
        payload_length: inst_len as u64,
    });
    next_field_id += 1;

    let holo_off = sidecar.len() as u64;
    let holo_seg = M64HoloRecord::default();
    let mut wavefield = EulerianWavefieldRecord::zeroed();
    wavefield.fluid_density_kg_m3 = 1.225;
    wavefield.drag_coefficient_cd = 0.47;
    wavefield.seal_crc32c();
    let holo_cap = holographic_phase_encoded_len(1, 1).ok_or("HOLO size overflow")?;
    let mut holo_buf = vec![0u8; holo_cap];
    let holo_hdr = HolographicPhaseHeader {
        magic: HOLOGRAPHIC_PHASE_TAG,
        version: HOLOGRAPHIC_PHASE_VERSION,
        flags: 0,
        holo_segment_count: 1,
        wavefield_count: 1,
        max_harmonic_order: 4,
        max_raymarch_steps: 24,
        primary_constituent_lut_idx: 0,
        proxy_lens_kind: 0,
        proxy_aabb_min: aabb_min,
        proxy_aabb_max: aabb_max,
        sdf_smooth_union_radius: 0.05,
        reference_sigma: 0.5,
        nquin_subject_hash: q_hash(scene_iri).max(1),
        payload_crc32c: 0,
        header_crc32c: 0,
    };
    let holo_len = encode_holographic_phase_section(holo_hdr, &[holo_seg], &[wavefield], &mut holo_buf)
        .map_err(|e| format!("Scene HOLO encode failed: {e}"))?;
    sidecar.extend_from_slice(&holo_buf[..holo_len]);
    fields.push(TypedFieldRecord {
        field_id: next_field_id,
        kind: FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
        flags: 0,
        unit_id: 0,
        payload_section_id: SectionType::FieldSidecar as u32,
        payload_offset: holo_off,
        payload_length: holo_len as u64,
    });

    let mut node_buf = vec![0u8; NodeMiniHeader::payload_bytes(nodes.len())];
    let node_len = write_node_section_aos(&nodes, &mut node_buf)
        .map_err(|e| format!("Tensor10DNodes encode failed: {e}"))?;
    node_buf.truncate(node_len);

    let scene_hash = blake3::hash(scene_iri.as_bytes());
    let mut scene_id = [0u8; 16];
    scene_id.copy_from_slice(&scene_hash.as_bytes()[..16]);
    if scene_id == [0u8; 16] {
        scene_id[0] = 1;
    }
    let identity = ManifoldIdentityV2 {
        entity_id: StableEntityId(scene_id),
        profile_id: 2,
        domain_id,
        coordinate_convention_id: 1,
        coordinates: [
            0.0,
            if domain_id == 1 { 2.0 } else { 0.0 },
            3.0,
            0.5 * (aabb_min[0] + aabb_max[0]),
            0.5 * (aabb_min[1] + aabb_max[1]),
            0.5 * (aabb_min[2] + aabb_max[2]),
            0.0,
            1.0,
            1.0,
            0.5,
        ],
        external_digest: None,
    };
    let mid2_cap = manifold_identity_v2_encoded_len(fields.len())
        .map_err(|e| format!("Scene MID2 size failed: {e:?}"))?;
    let mut mid2_buf = vec![0u8; mid2_cap];
    let mid2_len = encode_manifold_identity_v2(&identity, &fields, &mut mid2_buf)
        .map_err(|e| format!("Scene MID2 encode failed: {e:?}"))?;
    mid2_buf.truncate(mid2_len);

    let header = Container10dHeader::proposed();
    let inputs = [
        SectionInput {
            section_type: SectionType::Tensor10DNodes,
            alignment_tier: AlignmentTier::CacheLine,
            stride: 0,
            element_count: 0,
            payload: &node_buf,
        },
        SectionInput {
            section_type: SectionType::FieldSidecar,
            alignment_tier: AlignmentTier::Page,
            stride: 0,
            element_count: 0,
            payload: &sidecar,
        },
        SectionInput {
            section_type: SectionType::ManifoldIdentityV2,
            alignment_tier: AlignmentTier::Page,
            stride: 0,
            element_count: 0,
            payload: &mid2_buf,
        },
    ];
    let scene_10d = encode_sealed_sections(&header, &inputs)?;
    if !has_verified_holo_0x0306(&scene_10d)? {
        return Err("Compiled two-tier scene lost HOLO 0x0306".into());
    }
    let mut s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut f = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let check = TypedPayloadResolver::new(&scene_10d, &[], &mut s, &mut f)
        .map_err(|e| format!("Two-tier scene resolve failed: {e}"))?;
    if !any_v2_physiology {
        check
            .validate_instance_overrides()
            .map_err(|e| format!("Two-tier scene AREF/IOVR validation failed: {e}"))?;
    } else {
        let pair_count = check
            .instance_override_count()
            .map_err(|e| format!("Two-tier scene AREF/IOVR cardinality failed: {e}"))?;
        if pair_count != placements.len() {
            return Err(format!(
                "Two-tier scene AREF/IOVR count {pair_count} != placements {}",
                placements.len()
            ));
        }
        let mut coeffs = [SsmInstanceCoeff::default(); MAX_INSTANCE_SSM_COEFFS];
        for (slot, placement) in placements.iter().enumerate() {
            if placement.physiology.is_none() {
                check
                    .instance_override_into(slot, &mut coeffs)
                    .map_err(|e| format!("Standard override slot {slot} validation failed: {e}"))?;
            } else {
                let aref_tp = check
                    .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
                    .nth(slot)
                    .ok_or_else(|| format!("Missing AREF at slot {slot}"))?
                    .map_err(|e| format!("AREF resolve slot {slot} failed: {e}"))?;
                let rec = decode_archetype_ref_record(aref_tp.bytes)
                    .map_err(|e| format!("AREF decode slot {slot} failed: {e}"))?;
                if rec.taxon_or_class_iri_hash == 0 || rec.subresource_key_hash == 0 {
                    return Err(format!("AREF semantic binding missing at slot {slot}"));
                }
                let iovr_tp = check
                    .payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES)
                    .nth(slot)
                    .ok_or_else(|| format!("Missing IOVR v2 at slot {slot}"))?
                    .map_err(|e| format!("IOVR v2 resolve slot {slot} failed: {e}"))?;
                decode_instance_overrides_with_physiology_into(iovr_tp.bytes, &mut coeffs)
                    .map_err(|e| format!("IOVR v2 decode slot {slot} failed: {e}"))?;
            }
        }
    }

    let two_tier_bytes = scene_10d.len();
    Ok(TwoTierScenePackage {
        scene_10d,
        leaf_count: leaves.len(),
        instance_count: placements.len(),
        flat_monolith_equivalent_bytes,
        two_tier_bytes,
    })
}
