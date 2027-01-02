//! Deterministic, fail-closed `.10d` container upgrader (`WP-SOTA-23`).
//!
//! Upgrades legacy `.10d` containers to canonical Holographic 10D v2 (`HOLO` `0x0306` +
//! `MID2` + `PROC` + `PRV1`) and `MAT5` material section parity without altering optical
//! semantics. Preserves calibrated `MM64` sidecars or attaches an honest provisional
//! `M0`/`M1` `MM64` sidecar only when explicitly requested, records `pre_upgrade_sha256` +
//! `post_upgrade_sha256` + `prov:wasDerivedFrom`, and never mutates source bytes on failure.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use crate::asset_upgrader::{
    sha256_bytes, sha256_hex, write_atomic_distinct, write_qar_cold_archive_backup,
    AssetUpgradeError, EpistemicUpgradePolicy, UpgradeAuditReport, UpgradeTransformation,
};
use qualia_core_db::bundle::CommonsMaturityTier;
use qualia_core_db::container_10d::{
    compute_whole_file_crc32c, decode_manifold_identity_v2, decode_mat5_matter_emf_sidecar_into,
    decode_material_section_into, encode_container, encode_mat5_matter_emf_sidecar,
    encode_mat5_section, encoded_len_mat5, mat5_matter_emf_encoded_len, material_section_counts,
    parse_mesh_header, parse_section_table, seal_whole_file_crc32c, AlignmentTier,
    Container10dHeader, Mat5MatterEmfBinding, MaterialRecord, MaterialSectionError, SectionInput,
    SectionTableError, SectionType, SubmeshRange, TypedFieldRecord, WaveMatterPreset,
    FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, MAGIC_MAT5, MAGIC_MM64, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    MAT5_MATTER_EMF_HEADER_SIZE, MAX_MAT5_MATTER_EMF_BINDINGS,
};
use qualia_core_db::render::compile_10d::upgrade_legacy_10d_to_holographic_v2;
use std::fs;
use std::path::Path;

/// Configuration for deterministic `.10d` container upgrades.
#[derive(Clone, Debug)]
pub struct Upgrade10dOptions {
    /// Valid canonical IRI identifying the entity (e.g., `https://ns.civics.au/qualiadb/assets/...`).
    pub entity_uri: String,
    /// Domain selector (`1` = hyperbolic biosphere, `0` = Euclidean engineered form).
    pub domain_id: u64,
    /// 10D manifold coordinates `[q, v, w, x, y, z, t, alpha, sigma, mu]`.
    pub coordinates_10d: [f32; 10],
    /// Honest epistemic governance policy (`M0`/`M1` default; fails closed on unverified `M2`/`M3`).
    pub epistemic: EpistemicUpgradePolicy,
    /// Optional existing calibrated `MM64` sidecar bytes to validate and preserve unchanged.
    pub existing_mm64_sidecar: Option<Vec<u8>>,
    /// Explicitly request attaching an honest uncalibrated provisional `M0`/`M1` `MM64` sidecar
    /// when no calibrated sidecar is supplied. Ignored when `existing_mm64_sidecar` is `Some`.
    pub attach_uncalibrated_mm64_sidecar: bool,
    /// Optional sibling donor flora bark/foliage texture SHA-256 digests (`dist/<slug>.10d` or `-pbr.10d`)
    /// bound onto untextured LOD `.10d` containers (`lods/*.10d`, `-aboveground-lod1.10d`).
    pub donor_flora_textures: Option<crate::flora_lod_textures::FloraPbrTextureDigests>,
    /// Seal `.10d` `TXVR` (`0x0412`, `32 B/slot`) UV texel density and alpha-coverage hints when textured.
    pub seal_txvr_hints: bool,
    /// Strip spurious `SKL1`/`SKL2` (`SectionType::SkeletalAnimation`) sections from static terrain/water/celestial/corridor `.10d` meshes (`RIV-08`).
    pub strip_skeletal_animation: bool,
    /// Strip heavyweight offline authoring sections (`Topology`, `SpatialIndex`) when non-render ratio exceeds `0.15` (`REQ-ASSET-02`).
    pub strip_offline_authoring_sections: bool,
}

impl Default for Upgrade10dOptions {
    fn default() -> Self {
        Self {
            entity_uri: "https://ns.civics.au/qualiadb/assets/legacy-upgrade".to_string(),
            domain_id: 0,
            coordinates_10d: [0.0; 10],
            epistemic: EpistemicUpgradePolicy::honest_m0_provisional(),
            existing_mm64_sidecar: None,
            attach_uncalibrated_mm64_sidecar: false,
            donor_flora_textures: None,
            seal_txvr_hints: false,
            strip_skeletal_animation: false,
            strip_offline_authoring_sections: false,
        }
    }
}

/// Output of a deterministic `.10d` container upgrade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upgraded10dResult {
    pub bytes: Vec<u8>,
    pub mm64_sidecar: Option<Vec<u8>>,
    pub mm64_is_provisional_uncalibrated: bool,
    pub pre_upgrade_sha256: [u8; 32],
    pub post_upgrade_sha256: [u8; 32],
    pub audit: UpgradeAuditReport,
}

struct ContainerInspection {
    has_holo_v2: bool,
    has_proc: bool,
    has_provenance: bool,
    has_materials: bool,
    materials_is_mat5: bool,
    has_skeletal_animation: bool,
    has_offline_authoring_sections: bool,
    non_render_bytes: usize,
    mesh_index_count: u32,
    material_ids: Vec<u64>,
}

pub(crate) fn try_repair_swapped_mat5_flags(mslice: &[u8]) -> Option<Vec<u8>> {
    if mslice.len() < 24 || &mslice[..4] != b"MAT5" {
        return None;
    }
    let version = u32::from_le_bytes([mslice[4], mslice[5], mslice[6], mslice[7]]);
    let mat_count = u32::from_le_bytes([mslice[8], mslice[9], mslice[10], mslice[11]]) as usize;
    let record_bytes =
        u32::from_le_bytes([mslice[16], mslice[17], mslice[18], mslice[19]]) as usize;
    if version != 5 || mat_count == 0 || record_bytes != 576 {
        return None;
    }
    let required = 24usize.checked_add(mat_count.checked_mul(record_bytes)?)?;
    if mslice.len() < required {
        return None;
    }
    let mut repaired = mslice.to_vec();
    let mut swapped = 0usize;
    for i in 0..mat_count {
        let base = 24 + i * record_bytes;
        let (b8, b9, b10, b11) = (
            repaired[base + 8],
            repaired[base + 9],
            repaired[base + 10],
            repaired[base + 11],
        );
        if (2..=0x7F).contains(&b8) && b9 == 0 && b10 <= 1 && b11 <= 2 {
            repaired[base + 8] = b10;
            repaired[base + 9] = b11;
            repaired[base + 10] = b8;
            repaired[base + 11] = b9;
            swapped += 1;
        }
    }
    (swapped > 0).then_some(repaired)
}

fn validate_container_and_inspect(bytes: &[u8]) -> Result<ContainerInspection, AssetUpgradeError> {
    if bytes.is_empty() {
        return Err(AssetUpgradeError::EmptyInput);
    }
    let header = Container10dHeader::parse(bytes)
        .map_err(|e| AssetUpgradeError::CorruptContainer(format!("10d header: {e:?}")))?;
    let actual_crc = compute_whole_file_crc32c(bytes);
    if actual_crc != header.header_crc32c {
        return Err(AssetUpgradeError::CorruptContainer(format!(
            "10d whole-file CRC-32C mismatch: expected {:#010x}, got {:#010x}",
            header.header_crc32c, actual_crc
        )));
    }
    let descriptors = parse_section_table(bytes, &header)
        .map_err(|e| AssetUpgradeError::CorruptContainer(format!("10d section table: {e:?}")))?;

    let mut has_holo_v2 = false;
    let mut has_proc = false;
    let mut has_provenance = false;
    let mut has_materials = false;
    let mut materials_is_mat5 = false;
    let mut has_skeletal_animation = false;
    let mut has_offline_authoring_sections = false;
    let mut non_render_bytes = 0usize;
    let mut mesh_index_count = 0u32;
    let mut mat_slice: Option<&[u8]> = None;

    for desc in descriptors {
        let start = desc.byte_offset as usize;
        let end = start
            .checked_add(desc.byte_length as usize)
            .filter(|&e| e <= bytes.len())
            .ok_or_else(|| AssetUpgradeError::CorruptContainer("10d section out of bounds".into()))?;
        let slice = &bytes[start..end];

        if matches!(
            desc.typ(),
            Some(
                SectionType::Topology
                    | SectionType::SpatialIndex
                    | SectionType::ProvenanceSidecar
                    | SectionType::EntityOntology
            )
        ) {
            non_render_bytes = non_render_bytes.saturating_add(slice.len());
        }
        if matches!(desc.typ(), Some(SectionType::Topology | SectionType::SpatialIndex)) {
            has_offline_authoring_sections = true;
        }

        match desc.typ() {
            Some(SectionType::QuantizedMesh) => {
                let (mh, _) = parse_mesh_header(slice).map_err(|e| {
                    AssetUpgradeError::CorruptContainer(format!("10d mesh header: {e:?}"))
                })?;
                mesh_index_count = mh.triangle_count.checked_mul(3).ok_or_else(|| {
                    AssetUpgradeError::CorruptContainer("10d triangle index overflow".into())
                })?;
            }
            Some(SectionType::Materials) => {
                has_materials = true;
                materials_is_mat5 = slice.len() >= 4 && slice[..4] == MAGIC_MAT5;
                mat_slice = Some(slice);
            }
            Some(SectionType::ProceduralSynthesis) => has_proc = true,
            Some(SectionType::ProvenanceSidecar) => has_provenance = true,
            Some(SectionType::SkeletalAnimation) => has_skeletal_animation = true,
            Some(SectionType::ManifoldIdentityV2) => {
                let mut fields = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
                let (_, count) = decode_manifold_identity_v2(slice, &[], &mut fields)
                    .map_err(|e| AssetUpgradeError::CorruptContainer(format!("10d MID2: {e:?}")))?;
                if fields[..count]
                    .iter()
                    .any(|f| f.kind == FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
                {
                    has_holo_v2 = true;
                }
            }
            _ => {}
        }
    }

    let mut material_ids = Vec::new();
    if let Some(mslice) = mat_slice {
        let (mat_count, range_count) = material_section_counts(mslice)
            .map_err(|e| AssetUpgradeError::CorruptContainer(format!("10d materials header: {e:?}")))?;
        let mut mats = vec![MaterialRecord::legacy_default(); mat_count];
        let mut ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            range_count
        ];
        let (decoded_m, _) =
            match decode_material_section_into(mslice, mesh_index_count, &mut mats, &mut ranges) {
                Ok(v) => v,
                Err(MaterialSectionError::InvalidModel(_)) => {
                    if let Some(repaired) = try_repair_swapped_mat5_flags(mslice) {
                        let v = decode_material_section_into(
                            &repaired,
                            mesh_index_count,
                            &mut mats,
                            &mut ranges,
                        )
                        .map_err(|e| {
                            AssetUpgradeError::CorruptContainer(format!(
                                "10d materials decode: {e:?}"
                            ))
                        })?;
                        materials_is_mat5 = false;
                        v
                    } else {
                        return Err(AssetUpgradeError::CorruptContainer(
                            "10d materials decode: InvalidModel".into(),
                        ));
                    }
                }
                Err(e) => {
                    return Err(AssetUpgradeError::CorruptContainer(format!(
                        "10d materials decode: {e:?}"
                    )));
                }
            };
        material_ids.extend(mats[..decoded_m].iter().map(|m| m.id));
    }

    Ok(ContainerInspection {
        has_holo_v2,
        has_proc,
        has_provenance,
        has_materials,
        materials_is_mat5,
        has_skeletal_animation,
        has_offline_authoring_sections,
        non_render_bytes,
        mesh_index_count,
        material_ids,
    })
}

fn strip_selected_sections(
    container: &[u8],
    drop_fn: impl Fn(SectionType) -> bool,
) -> Result<(Vec<u8>, usize), AssetUpgradeError> {
    let header = Container10dHeader::parse(container)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("header: {e:?}")))?;
    let descriptors = parse_section_table(container, &header)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("section table: {e:?}")))?;
    let mut inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descriptors.len());
    let mut dropped = 0usize;
    for desc in descriptors {
        let st = desc
            .typ()
            .ok_or_else(|| AssetUpgradeError::CorruptContainer("undefined section type".into()))?;
        if drop_fn(st) {
            dropped += 1;
            continue;
        }
        let tier = desc
            .tier()
            .ok_or_else(|| AssetUpgradeError::CorruptContainer("undefined alignment tier".into()))?;
        let s = desc.byte_offset as usize;
        let e = s + desc.byte_length as usize;
        inputs.push(SectionInput {
            section_type: st,
            alignment_tier: tier,
            stride: desc.stride,
            element_count: desc.element_count,
            payload: &container[s..e],
        });
    }
    let needed = match encode_container(&header, &inputs, &mut []) {
        Err(SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
        Ok(size) => size,
        Err(e) => return Err(AssetUpgradeError::Container10dError(format!("size probe: {e:?}"))),
    };
    let mut out = vec![0u8; needed];
    let total = encode_container(&header, &inputs, &mut out)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("encode container: {e:?}")))?;
    out.truncate(total);
    seal_whole_file_crc32c(&mut out);
    Ok((out, dropped))
}

fn strip_skeletal_animation_section(container: &[u8]) -> Result<Vec<u8>, AssetUpgradeError> {
    Ok(strip_selected_sections(container, |st| st == SectionType::SkeletalAnimation)?.0)
}

/// Upgrade a legacy `MAT1`–`MAT4` section inside a validated `.10d` to canonical `MAT5`
/// preserving every optical field bit-for-bit without inventing uncalibrated parameters.
fn upgrade_materials_section_to_mat5(
    container: &[u8],
    mesh_index_count: u32,
) -> Result<(Vec<u8>, usize), AssetUpgradeError> {
    let header = Container10dHeader::parse(container)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("header: {e:?}")))?;
    let descriptors = parse_section_table(container, &header)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("section table: {e:?}")))?;

    let mat_desc = descriptors
        .iter()
        .find(|d| d.typ() == Some(SectionType::Materials))
        .ok_or_else(|| AssetUpgradeError::Container10dError("Materials section missing".into()))?;
    let m_start = mat_desc.byte_offset as usize;
    let m_end = m_start
        .checked_add(mat_desc.byte_length as usize)
        .filter(|&e| e <= container.len())
        .ok_or_else(|| AssetUpgradeError::CorruptContainer("Materials bounds invalid".into()))?;
    let m_slice = &container[m_start..m_end];

    let (mat_count, range_count) = material_section_counts(m_slice)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("material counts: {e:?}")))?;
    let mut mats = vec![MaterialRecord::legacy_default(); mat_count];
    let mut ranges = vec![
        SubmeshRange {
            first_index: 0,
            index_count: 0,
            material_id: 0,
            semantic_id: 0,
        };
        range_count
    ];
    let (m_n, r_n) =
        match decode_material_section_into(m_slice, mesh_index_count, &mut mats, &mut ranges) {
            Ok(v) => v,
            Err(MaterialSectionError::InvalidModel(_)) => {
                if let Some(repaired) = try_repair_swapped_mat5_flags(m_slice) {
                    decode_material_section_into(
                        &repaired,
                        mesh_index_count,
                        &mut mats,
                        &mut ranges,
                    )
                    .map_err(|e| {
                        AssetUpgradeError::Container10dError(format!("material decode: {e:?}"))
                    })?
                } else {
                    return Err(AssetUpgradeError::Container10dError(
                        "material decode: InvalidModel".into(),
                    ));
                }
            }
            Err(e) => {
                return Err(AssetUpgradeError::Container10dError(format!(
                    "material decode: {e:?}"
                )));
            }
        };

    let mat5_len = encoded_len_mat5(m_n, r_n)
        .ok_or_else(|| AssetUpgradeError::Container10dError("MAT5 length overflow".into()))?;
    let mut mat5_bytes = vec![0u8; mat5_len];
    let written = encode_mat5_section(&mats[..m_n], &ranges[..r_n], mesh_index_count, &mut mat5_bytes)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("MAT5 encode: {e:?}")))?;
    mat5_bytes.truncate(written);

    let mut inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descriptors.len());
    for desc in descriptors {
        let st = desc
            .typ()
            .ok_or_else(|| AssetUpgradeError::CorruptContainer("undefined section type".into()))?;
        let tier = desc
            .tier()
            .ok_or_else(|| AssetUpgradeError::CorruptContainer("undefined alignment tier".into()))?;
        if st == SectionType::Materials {
            inputs.push(SectionInput {
                section_type: SectionType::Materials,
                alignment_tier: AlignmentTier::CacheLine,
                stride: 0,
                element_count: 0,
                payload: &mat5_bytes,
            });
        } else {
            let s = desc.byte_offset as usize;
            let e = s + desc.byte_length as usize;
            inputs.push(SectionInput {
                section_type: st,
                alignment_tier: tier,
                stride: desc.stride,
                element_count: desc.element_count,
                payload: &container[s..e],
            });
        }
    }

    let needed = match encode_container(&header, &inputs, &mut []) {
        Err(SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
        Ok(size) => size,
        Err(e) => return Err(AssetUpgradeError::Container10dError(format!("size probe: {e:?}"))),
    };
    let mut out = vec![0u8; needed];
    let total = encode_container(&header, &inputs, &mut out)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("encode container: {e:?}")))?;
    out.truncate(total);
    seal_whole_file_crc32c(&mut out);
    Ok((out, m_n))
}

fn validate_existing_mm64_sidecar(bytes: &[u8]) -> Result<usize, AssetUpgradeError> {
    if bytes.len() < MAT5_MATTER_EMF_HEADER_SIZE || bytes[..4] != MAGIC_MM64 {
        return Err(AssetUpgradeError::CorruptContainer("invalid MM64 magic or header".into()));
    }
    let count = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
    if count == 0 || count > MAX_MAT5_MATTER_EMF_BINDINGS {
        return Err(AssetUpgradeError::CorruptContainer("invalid MM64 binding count".into()));
    }
    let sample = Mat5MatterEmfBinding::from_preset(0, &WaveMatterPreset::granite_rock());
    let mut buf = vec![sample; count];
    let decoded = decode_mat5_matter_emf_sidecar_into(bytes, &mut buf)
        .map_err(|e| AssetUpgradeError::CorruptContainer(format!("MM64 decode failed: {e:?}")))?;
    Ok(decoded)
}

fn build_provisional_uncalibrated_mm64(material_ids: &[u64]) -> Result<Vec<u8>, AssetUpgradeError> {
    let ids: Vec<u64> = if material_ids.is_empty() {
        vec![1]
    } else {
        material_ids.to_vec()
    };
    let preset = WaveMatterPreset::granite_rock();
    let bindings: Vec<Mat5MatterEmfBinding> = ids
        .iter()
        .map(|&id| Mat5MatterEmfBinding::from_preset(id, &preset))
        .collect();
    let len = mat5_matter_emf_encoded_len(bindings.len())
        .ok_or_else(|| AssetUpgradeError::Container10dError("MM64 length overflow".into()))?;
    let mut out = vec![0u8; len];
    encode_mat5_matter_emf_sidecar(&bindings, &mut out)
        .map_err(|e| AssetUpgradeError::Container10dError(format!("MM64 encode failed: {e:?}")))?;
    Ok(out)
}

/// Upgrade legacy `.10d` bytes deterministically and fail-closed.
pub fn upgrade_10d_bytes(
    input: &[u8],
    opts: &Upgrade10dOptions,
) -> Result<Upgraded10dResult, AssetUpgradeError> {
    opts.epistemic.validate()?;
    if opts.entity_uri.trim().is_empty() || opts.entity_uri.chars().any(char::is_control) {
        return Err(AssetUpgradeError::InvalidOption("entity_uri must be a clean IRI".into()));
    }
    if !opts.coordinates_10d.iter().all(|c| c.is_finite()) {
        return Err(AssetUpgradeError::InvalidOption("coordinates_10d must be finite".into()));
    }

    let pre_sha = sha256_bytes(input);
    let pre_hex = sha256_hex(input);
    let info = validate_container_and_inspect(input)?;

    let mut working = input.to_vec();
    let mut transforms = Vec::new();
    let mut upgraded_any = false;

    let info = if opts.strip_skeletal_animation && info.has_skeletal_animation {
        working = strip_skeletal_animation_section(&working)?;
        upgraded_any = true;
        transforms.push(UpgradeTransformation {
            rule_id: "10D-STATIC-WATER-STRIP-SKELETON".into(),
            description: "Removed spurious SKL1/SKL2 skeletal animation section from static water/terrain container".into(),
            count: 1,
        });
        validate_container_and_inspect(&working)?
    } else {
        info
    };

    let needs_holo = !(info.has_holo_v2 && info.has_proc && info.has_provenance);
    if needs_holo {
        working = upgrade_legacy_10d_to_holographic_v2(
            &working,
            &opts.entity_uri,
            opts.domain_id,
            opts.coordinates_10d,
        )
        .map_err(|e| AssetUpgradeError::Container10dError(format!("HOLO v2 upgrade: {e}")))?;
        upgraded_any = true;
        transforms.push(UpgradeTransformation {
            rule_id: "10D-HOLO-V2-SEAL".into(),
            description: "Sealed Holographic 10D v2 (HOLO 0x0306, MID2, PROC, PRV1) over legacy container".into(),
            count: 1,
        });
    }

    let post_holo = if needs_holo {
        validate_container_and_inspect(&working)?
    } else {
        info
    };
    if post_holo.has_materials && !post_holo.materials_is_mat5 {
        let (mat5_container, count) =
            upgrade_materials_section_to_mat5(&working, post_holo.mesh_index_count)?;
        working = mat5_container;
        upgraded_any = true;
        transforms.push(UpgradeTransformation {
            rule_id: "10D-MAT5-PARITY".into(),
            description: "Upgraded legacy MAT1-MAT4 material section to canonical MAT5 preserving optical semantics".into(),
            count,
        });
    }

    if let Some(ref donor_digests) = opts.donor_flora_textures {
        if donor_digests.has_any()
            && crate::flora_lod_textures::container_10d_missing_material_textures(&working)
        {
            working = crate::flora_lod_textures::preserve_flora_lod_textures_10d(
                &working,
                &opts.entity_uri,
                donor_digests,
            )
            .map_err(AssetUpgradeError::Container10dError)?;
            upgraded_any = true;
            transforms.push(UpgradeTransformation {
                rule_id: "10D-FLORA-LOD-TEXTURE-REBIND".into(),
                description: "Rebound sibling donor bark & foliage MAT5 texture digests onto untextured flora LOD".into(),
                count: 2,
            });
        }
    }

    if opts.seal_txvr_hints {
        let (txvr_sealed, txvr_count) =
            crate::hmc_toc_metadata::seal_10d_txvr_hints(&working, 2048)
                .map_err(AssetUpgradeError::Container10dError)?;
        if txvr_count > 0 {
            working = txvr_sealed;
            upgraded_any = true;
            transforms.push(UpgradeTransformation {
                rule_id: "10D-TXVR-0x0412-SEAL".into(),
                description: "Sealed .10d TXVR (0x0412) 32 B/slot UV texel density and alpha-coverage hints".into(),
                count: txvr_count,
            });
        }
    }

    if opts.strip_offline_authoring_sections && post_holo.has_offline_authoring_sections {
        let ratio = post_holo.non_render_bytes as f64 / working.len().max(1) as f64;
        if ratio > crate::manifold_ops::compile_10d_slim_wire::MAX_RUNTIME_NON_RENDER_RATIO {
            let (slimmed, dropped) = strip_selected_sections(&working, |st| {
                matches!(st, SectionType::Topology | SectionType::SpatialIndex)
            })?;
            if dropped > 0 {
                working = slimmed;
                upgraded_any = true;
                transforms.push(UpgradeTransformation {
                    rule_id: "10D-SLIM-WIRE-STRIP-OFFLINE".into(),
                    description: "Stripped heavyweight offline Topology/SpatialIndex sections exceeding 0.15 non-render ratio".into(),
                    count: dropped,
                });
            }
        }
    }

    // Re-validate final container integrity fail-closed before returning.
    let final_info = validate_container_and_inspect(&working)?;
    if !final_info.has_holo_v2 || (final_info.has_materials && !final_info.materials_is_mat5) {
        return Err(AssetUpgradeError::Container10dError(
            "post-upgrade verification failed to confirm HOLO v2 + MAT5 parity".into(),
        ));
    }

    let (mm64_sidecar, mm64_is_provisional_uncalibrated) =
        if let Some(ref existing) = opts.existing_mm64_sidecar {
            let count = validate_existing_mm64_sidecar(existing)?;
            transforms.push(UpgradeTransformation {
                rule_id: "10D-MM64-PRESERVE".into(),
                description: "Validated and preserved existing calibrated MM64 constitutive sidecar".into(),
                count,
            });
            (Some(existing.clone()), false)
        } else if opts.attach_uncalibrated_mm64_sidecar {
            if opts.epistemic.requested_maturity >= CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled
            {
                return Err(AssetUpgradeError::UnverifiedMaturityFabrication {
                    requested: opts.epistemic.requested_maturity.as_canonical_tag().into(),
                });
            }
            let sidecar = build_provisional_uncalibrated_mm64(&final_info.material_ids)?;
            transforms.push(UpgradeTransformation {
                rule_id: "10D-MM64-PROVISIONAL-M0M1".into(),
                description: "Attached explicitly requested uncalibrated provisional M0/M1 MM64 sidecar".into(),
                count: final_info.material_ids.len().max(1),
            });
            (Some(sidecar), true)
        } else {
            (None, false)
        };

    let post_sha = sha256_bytes(&working);
    let post_hex = sha256_hex(&working);
    let audit = UpgradeAuditReport {
        asset_kind: "10d".into(),
        pre_upgrade_sha256_hex: pre_hex.clone(),
        post_upgrade_sha256_hex: post_hex,
        was_already_canonical: !upgraded_any,
        assigned_maturity_tier: opts.epistemic.requested_maturity.as_canonical_tag().into(),
        prov_was_derived_from: format!("urn:sha256:{pre_hex}"),
        archive_backup_path: None,
        transformations: transforms,
    };

    Ok(Upgraded10dResult {
        bytes: working,
        mm64_sidecar,
        mm64_is_provisional_uncalibrated,
        pre_upgrade_sha256: pre_sha,
        post_upgrade_sha256: post_sha,
        audit,
    })
}

/// Upgrade a `.10d` file on disk atomically with optional `.qar`-compatible cold-archive backup.
/// Never mutates `source_path` on validation or upgrade failure.
pub fn upgrade_10d_file(
    source_path: &Path,
    dest_path: &Path,
    archive_backup_path: Option<&Path>,
    opts: &Upgrade10dOptions,
) -> Result<Upgraded10dResult, AssetUpgradeError> {
    let original = fs::read(source_path).map_err(|e| {
        AssetUpgradeError::IoError(format!("read '{}': {e}", source_path.display()))
    })?;
    let mut upgraded = upgrade_10d_bytes(&original, opts)?;

    if let Some(backup) = archive_backup_path {
        write_qar_cold_archive_backup(backup, &[source_path, dest_path], &original)?;
        upgraded.audit.archive_backup_path = Some(backup.to_path_buf());
    }
    let protected: Vec<&Path> = archive_backup_path.into_iter().collect();
    write_atomic_distinct(dest_path, &protected, &upgraded.bytes)?;
    Ok(upgraded)
}
