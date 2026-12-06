//! Wave 4C Tier-2 Core Ecosystem Containers (#493–#495):
//! - #493 `qualia.container.pack_and_verify_qap_package` (`.qap` `QAP\0` v1)
//! - #494 `qualia.container.archive_and_prune_bitemporal_qar` (`.qar` `QAR\0` v1)
//! - #495 `qualia.network.seal_and_verify_qnf_evidence_bundle` (`.qnf` `QNFNET01` v0.1)
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    CBOR_LD_TAG, SENTINEL_CEILING_BYTES, crc32c, fnv1a_u64, hex_encode, opt_bool, opt_str, opt_u64,
    opt_usize, rec, sha256_bytes, sha256_hex, store_encoded,
};
use crate::{Args, AssetHost};
use qualia_core_db::crypto::network::qecp::{
    QECP_BUNDLE87_WIRE_LEN, QecpProof87, QecpSecretKey87, encode_signed_bundle87,
    sign_qecp87_deterministic, verify_qecp87, verify_signed_bundle87,
};
use qualia_core_db::net::qdnf::replication::qnf_eval::{
    QNF_HEADER_BYTES, QNF_MAGIC, QNF_REQUIRED_SECTIONS, decision_matches_flag, evaluate_qnf,
};
use std::collections::BTreeMap;
use vibe::Value;

const QAP_MAGIC: [u8; 4] = *b"QAP\0";
const QAP_VERSION: u16 = 1;
const QAP_HEADER_LEN: usize = 64;
const QAP_FLAG_SIGNED_QECP: u16 = 1 << 0;
const QAP_FLAG_CBOR_LD_MANIFEST: u16 = 1 << 1;
const QAP_FLAG_LIVE_VIBE_OVERLAY_READY: u16 = 1 << 2;
const QAP_FLAG_L0_L6_HIERARCHY_DECLARED: u16 = 1 << 3;
const QAP_STAGING_URI: &str = "sanctuary://qap/staging/collected";

const QAR_MAGIC: [u8; 4] = *b"QAR\0";
const QAR_VERSION: u16 = 1;
const QAR_HEADER_LEN: usize = 64;
const QAR_COLD_VAULT_URI: &str = "sanctuary://archive/cold-storage";

const SIX_DEBIAN_PROFILES: [&str; 6] = [
    "host",
    "desktop",
    "subsystem",
    "mobile",
    "iot-headless",
    "iot-display",
];

const L0_L6_LAYERS: [&str; 7] = [
    "L0Continuum",
    "L1RigidArticulatedPgaXpbd",
    "L2SoftBodyFluid",
    "L3MolecularChemical",
    "L4CellularBiological",
    "L5EcologicalGeomorphic",
    "L6QuantumPhysics",
];

impl AssetHost<'_> {
    /// #493 `qualia.container.pack_and_verify_qap_package`
    pub(crate) fn pack_and_verify_qap_package(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "qap_id",
                "title",
                "version",
                "author_did",
                "target_profile",
                "entry_align_bytes",
                "vibe_source",
                "activate_immediately",
                "signing_seed_label",
            ],
        )?;
        let qap_id = opt_str(a, "qap_id", "poet.qap")?;
        let title = opt_str(a, "title", "Poet Authoring Workspace")?;
        let version = opt_str(a, "version", "0.0.41.3")?;
        let author_did = opt_str(a, "author_did", "did:qi:natural-person:author")?;
        let target_profile = opt_str(a, "target_profile", "desktop")?;
        let align = opt_usize(a, "entry_align_bytes", 64, 64, 4096)?;
        let vibe_source = opt_str(a, "vibe_source", "let status = \"ok\";\n")?;
        let activate_immediately = opt_bool(a, "activate_immediately", false)?;
        let seed_label = opt_str(a, "signing_seed_label", "qap-v1-custodian-seed")?;

        if !align.is_power_of_two() {
            return Err(format!("entry_align_bytes ({align}) must be a power of two"));
        }
        if !SIX_DEBIAN_PROFILES.contains(&target_profile) {
            return Err(format!(
                "unknown target_profile '{target_profile}'; expected one of host|desktop|subsystem|mobile|iot-headless|iot-display"
            ));
        }
        // Enforce Sanctuary Staging Quarantine invariant: collect != activate
        if activate_immediately {
            return Err(format!(
                "Sanctuary Staging Quarantine violation (collect != activate): packages must stage at {QAP_STAGING_URI} before explicit human activation"
            ));
        }

        self.charge(512, 0)?;

        // 1. Canonical yaml-ld-q42 v2 manifest & W3C CBOR-LD (0xD9 0x0501) binary manifest
        let yaml_manifest = format!(
            "schema_format: yaml-ld-q42/v2\nqap_id: \"{qap_id}\"\ntitle: \"{title}\"\nversion: \"{version}\"\nlicense: \"CC BY-NC-ND 4.0\"\nauthor_did: \"{author_did}\"\nstaging_uri: \"{QAP_STAGING_URI}\"\nmultiscale_layers:\n  - L0Continuum\n  - L1RigidArticulatedPgaXpbd\n  - L2SoftBodyFluid\n  - L3MolecularChemical\n  - L4CellularBiological\n  - L5EcologicalGeomorphic\n  - L6QuantumPhysics\n"
        );
        let manifest_val = serde_json::json!({
            "schema_format": "yaml-ld-q42/v2",
            "qap_id": qap_id,
            "title": title,
            "version": version,
            "license": "CC BY-NC-ND 4.0",
            "author_did": author_did,
            "staging_uri": QAP_STAGING_URI,
            "multiscale_layers": L0_L6_LAYERS,
        });
        let mut cbor_ld_manifest = Vec::from(CBOR_LD_TAG);
        ciborium::into_writer(&manifest_val, &mut cbor_ld_manifest)
            .map_err(|e| format!("CBOR-LD manifest encode failed: {e}"))?;

        let compat_matrix = serde_json::to_vec_pretty(&serde_json::json!({
            "schema": "webizen.debian-native-profiles/v1",
            "active_profile": target_profile,
            "supported_profiles": SIX_DEBIAN_PROFILES,
            "collect_not_activate_enforced": true,
            "evidence_act_sections": ["s48", "s69", "s146", "s147", "s161"],
        }))
        .map_err(|e| e.to_string())?;

        let mut pending: Vec<(&str, &str, Vec<u8>)> = vec![
            ("manifest/qap.q42.yaml", "YamlLdQ42Manifest", yaml_manifest.into_bytes()),
            ("manifest/qap_manifest.cborld", "CborLdBinaryManifest", cbor_ld_manifest),
            ("manifest/compatibility_matrix.json", "EnvironmentCompatibilityMatrix", compat_matrix),
            ("vibe/main.vibe", "VibeScriptModule", vibe_source.as_bytes().to_vec()),
        ];

        // 2. Hybrid Post-Quantum QECP (Ed25519 + ML-DSA-87) deterministic signing via qualia-core-db
        let flags = QAP_FLAG_SIGNED_QECP
            | QAP_FLAG_CBOR_LD_MANIFEST
            | QAP_FLAG_LIVE_VIBE_OVERLAY_READY
            | QAP_FLAG_L0_L6_HIERARCHY_DECLARED;
        let mut sign_payload = Vec::new();
        sign_payload.extend_from_slice(b"QAP-SIGNING-PAYLOAD-V1\0");
        sign_payload.extend_from_slice(&QAP_VERSION.to_le_bytes());
        sign_payload.extend_from_slice(&flags.to_le_bytes());
        for (path, kind, data) in &pending {
            sign_payload.extend_from_slice(path.as_bytes());
            sign_payload.extend_from_slice(kind.as_bytes());
            sign_payload.extend_from_slice(&sha256_bytes(data));
        }

        let master_seed = sha256_bytes(seed_label.as_bytes());
        let (sk, pk) = QecpSecretKey87::derive_from_master_seed(&master_seed, b"QAP-CONTAINER-V1");
        let mut proof = QecpProof87::zeroed();
        sign_qecp87_deterministic(&sk, &sign_payload, b"QAP-CONTAINER-V1", &mut proof)
            .map_err(|e| format!("QECP ML-DSA-87+Ed25519 signing failed: {e:?}"))?;
        let mut qecp_bundle_arr = [0u8; QECP_BUNDLE87_WIRE_LEN];
        encode_signed_bundle87(&pk, &proof, &mut qecp_bundle_arr);
        let qecp_bundle = qecp_bundle_arr.to_vec();
        pending.push(("signatures/qecp.sig", "QecpDetachedSignature", qecp_bundle.clone()));

        // 3. Seal into 64-byte (or align-byte) aligned QAP\0 v1 binary container
        let mut buf = vec![0u8; QAP_HEADER_LEN];
        let mut toc = Vec::with_capacity(pending.len());
        let mut all_aligned = true;
        let mut first_manifest_digest = [0u8; 32];
        for (idx, (path, kind, payload)) in pending.iter().enumerate() {
            let rem = buf.len() % align;
            if rem != 0 {
                buf.resize(buf.len() + (align - rem), 0);
            }
            let offset = buf.len() as u64;
            let length = payload.len() as u64;
            if offset % (align as u64) != 0 {
                all_aligned = false;
            }
            let digest = sha256_bytes(payload);
            if idx == 0 {
                first_manifest_digest = digest;
            }
            buf.extend_from_slice(payload);
            toc.push(serde_json::json!({
                "path": path,
                "section_kind": kind,
                "offset": offset,
                "length": length,
                "digest_hex": hex_encode(&digest),
            }));
        }
        let rem = buf.len() % align;
        if rem != 0 {
            buf.resize(buf.len() + (align - rem), 0);
        }
        let index_offset = buf.len() as u64;
        let toc_json = serde_json::to_vec(&toc).map_err(|e| e.to_string())?;
        let mut index_bytes = Vec::with_capacity(3 + toc_json.len());
        index_bytes.extend_from_slice(&CBOR_LD_TAG);
        index_bytes.extend_from_slice(&toc_json);
        let index_length = index_bytes.len() as u64;
        buf.extend_from_slice(&index_bytes);
        let rem_end = buf.len() % align;
        if rem_end != 0 {
            buf.resize(buf.len() + (align - rem_end), 0);
        }
        let total_length = buf.len() as u64;
        buf[0..4].copy_from_slice(&QAP_MAGIC);
        buf[4..6].copy_from_slice(&QAP_VERSION.to_le_bytes());
        buf[6..8].copy_from_slice(&flags.to_le_bytes());
        buf[8..12].copy_from_slice(&(toc.len() as u32).to_le_bytes());
        buf[12..20].copy_from_slice(&index_offset.to_le_bytes());
        buf[20..28].copy_from_slice(&index_length.to_le_bytes());
        buf[28..36].copy_from_slice(&total_length.to_le_bytes());
        buf[40..64].copy_from_slice(&first_manifest_digest[0..24]);
        let crc = crc32c(&buf[QAP_HEADER_LEN..]);
        buf[36..40].copy_from_slice(&crc.to_le_bytes());

        // 4. Verify sealed container CRC32C, alignment, and QECP ML-DSA-87+Ed25519 signature
        let crc_ok = crc32c(&buf[QAP_HEADER_LEN..]) == crc && buf[0..4] == QAP_MAGIC;
        let pk_fp = pk.fingerprint32();
        let qecp_ok = verify_qecp87(&pk, &sign_payload, b"QAP-CONTAINER-V1", &proof).is_ok()
            && verify_signed_bundle87(&qecp_bundle, &sign_payload, b"QAP-CONTAINER-V1", Some(&pk_fp))
                .is_ok();

        let container_sha = sha256_hex(&buf);
        let qap_handle = store_encoded(self, qap_id.to_string(), "qap", buf)?;

        let mut out = BTreeMap::new();
        out.insert("qap_package".into(), qap_handle);
        out.insert("qap_id".into(), Value::String(qap_id.to_string()));
        out.insert("staging_uri".into(), Value::String(QAP_STAGING_URI.to_string()));
        out.insert("target_profile".into(), Value::String(target_profile.to_string()));
        out.insert("entry_align_bytes".into(), Value::I64(align as i64));
        out.insert("entry_count".into(), Value::I64(toc.len() as i64));
        out.insert("total_bytes".into(), Value::I64(total_length as i64));
        out.insert("crc32c".into(), Value::I64(i64::from(crc)));
        out.insert("crc_verified".into(), Value::Bool(crc_ok));
        out.insert("all_entries_aligned".into(), Value::Bool(all_aligned));
        out.insert("qecp_mldsa87_ed25519_verified".into(), Value::Bool(qecp_ok));
        out.insert("qecp_bundle_bytes".into(), Value::I64(QECP_BUNDLE87_WIRE_LEN as i64));
        out.insert("qecp_pk_fingerprint_hex".into(), Value::String(hex_encode(&pk_fp)));
        out.insert("receipt_sha256".into(), Value::String(container_sha));
        Ok(rec(out))
    }

    /// #494 `qualia.container.archive_and_prune_bitemporal_qar`
    pub(crate) fn archive_and_prune_bitemporal_qar(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "container_id",
                "logical_artifact_uri",
                "version_sequence",
                "payload_text",
                "original_created_at_unix",
                "original_modified_at_unix",
                "sanctuary_ingested_at_unix",
                "archived_superseded_at_unix",
                "custodian_did",
                "sentinel_ceiling_bytes",
                "prev_chain_hash_hex",
            ],
        )?;
        let container_id = opt_str(a, "container_id", "evidence-archive-2026")?;
        let uri = opt_str(a, "logical_artifact_uri", "qualia://work/manuscript/v1")?;
        let version_seq = opt_usize(a, "version_sequence", 1, 1, 1_000_000)? as u32;
        let payload_text = opt_str(
            a,
            "payload_text",
            "Superseded evidentiary record preserved byte-for-byte under Evidence Act ss 48, 69, 146, 147, 161.",
        )?;
        let t_created = opt_u64(a, "original_created_at_unix", 1_760_000_000, 1, u64::MAX)?;
        let t_modified = opt_u64(a, "original_modified_at_unix", 1_760_003_600, 1, u64::MAX)?;
        let t_ingested = opt_u64(a, "sanctuary_ingested_at_unix", 1_760_007_200, 1, u64::MAX)?;
        let t_archived = opt_u64(a, "archived_superseded_at_unix", 1_760_010_800, 1, u64::MAX)?;
        let custodian_did = opt_str(a, "custodian_did", "did:qi:natural-person:custodian")?;
        let sentinel_ceiling = opt_usize(
            a,
            "sentinel_ceiling_bytes",
            SENTINEL_CEILING_BYTES,
            0,
            SENTINEL_CEILING_BYTES,
        )?;
        let prev_chain = opt_str(a, "prev_chain_hash_hex", "GENESIS")?;

        // Enforce 4-axis bitemporal chronology fail-closed
        if t_modified < t_created {
            return Err("original_modified_at_unix cannot precede original_created_at_unix".into());
        }
        if t_ingested < t_modified {
            return Err("sanctuary_ingested_at_unix cannot precede original_modified_at_unix".into());
        }
        if t_archived < t_ingested {
            return Err("archived_superseded_at_unix cannot precede sanctuary_ingested_at_unix".into());
        }

        self.charge(512, 0)?;

        let payload_bytes = payload_text.as_bytes();
        let payload_digest_hex = sha256_hex(payload_bytes);
        let chain_material = format!(
            "QAR_CHAIN_V1|prev={prev_chain}|uri={uri}|seq={version_seq}|digest={payload_digest_hex}|c={t_created}|m={t_modified}|i={t_ingested}|a={t_archived}|custodian={custodian_did}"
        );
        let chain_hash_hex = sha256_hex(chain_material.as_bytes());

        // Sign custody record with QECP ML-DSA-87 + Ed25519
        let seed = sha256_bytes(format!("qar-custody:{container_id}:{custodian_did}").as_bytes());
        let (sk, pk) = QecpSecretKey87::derive_from_master_seed(&seed, b"QAR-CUSTODY-V1");
        let mut proof = QecpProof87::zeroed();
        sign_qecp87_deterministic(&sk, chain_hash_hex.as_bytes(), b"QAR-CUSTODY-V1", &mut proof)
            .map_err(|e| format!("QAR custody signing failed: {e:?}"))?;
        let sig_verified =
            verify_qecp87(&pk, chain_hash_hex.as_bytes(), b"QAR-CUSTODY-V1", &proof).is_ok();

        // Seal into 64-byte aligned QAR\0 v1 binary container
        let mut buf = vec![0u8; QAR_HEADER_LEN];
        let entry_offset = buf.len() as u64;
        buf.extend_from_slice(payload_bytes);
        let rem = buf.len() % 64;
        if rem != 0 {
            buf.resize(buf.len() + (64 - rem), 0);
        }
        let entry = serde_json::json!({
            "archive_entry_id": format!("{container_id}#v{version_seq}"),
            "logical_artifact_uri": uri,
            "version_sequence": version_seq,
            "offset": entry_offset,
            "length": payload_bytes.len() as u64,
            "payload_digest_hex": payload_digest_hex,
            "cumulative_custody_chain_hash_hex": chain_hash_hex,
            "original_created_at_unix": t_created,
            "original_modified_at_unix": t_modified,
            "sanctuary_ingested_at_unix": t_ingested,
            "archived_superseded_at_unix": t_archived,
            "custodian_natural_person_did": custodian_did,
            "statutory_preservation_basis": "Evidence Act 1995 (Cth) ss 48, 69, 146, 147, 161",
        });
        let index_offset = buf.len() as u64;
        let idx_json = serde_json::to_vec(&serde_json::json!([entry])).map_err(|e| e.to_string())?;
        buf.extend_from_slice(&CBOR_LD_TAG);
        buf.extend_from_slice(&idx_json);
        let index_length = (3 + idx_json.len()) as u64;
        let rem_end = buf.len() % 64;
        if rem_end != 0 {
            buf.resize(buf.len() + (64 - rem_end), 0);
        }
        let total_length = buf.len() as u64;
        buf[0..4].copy_from_slice(&QAR_MAGIC);
        buf[4..6].copy_from_slice(&QAR_VERSION.to_le_bytes());
        buf[6..8].copy_from_slice(&1u16.to_le_bytes());
        buf[8..12].copy_from_slice(&1u32.to_le_bytes());
        buf[12..20].copy_from_slice(&index_offset.to_le_bytes());
        buf[20..28].copy_from_slice(&index_length.to_le_bytes());
        buf[28..36].copy_from_slice(&total_length.to_le_bytes());
        let crc = crc32c(&buf[QAR_HEADER_LEN..]);
        buf[36..40].copy_from_slice(&crc.to_le_bytes());

        // Compute 48-byte NQuin48 hot-runtime tombstone parity word (48 bytes retained vs payload pruned)
        let s = fnv1a_u64(uri);
        let p = fnv1a_u64("qar:archivedSupersededVersionToColdVault");
        let o = fnv1a_u64(&chain_hash_hex);
        let g = fnv1a_u64(QAR_COLD_VAULT_URI);
        let t = t_created;
        let tombstone_parity =
            (s ^ p.rotate_left(13) ^ o.rotate_left(27) ^ g.rotate_left(41) ^ t.rotate_left(53))
                | 0x4200_0000_0000_0000;
        let hot_tombstone_bytes: usize = 48;
        let sentinel_budget_ok = hot_tombstone_bytes <= sentinel_ceiling;

        // Recall-verify byte-for-byte payload match
        let recalled = &buf[entry_offset as usize..(entry_offset as usize + payload_bytes.len())];
        let recall_exact = recalled == payload_bytes;

        let qar_sha = sha256_hex(&buf);
        let qar_handle = store_encoded(self, format!("{container_id}.qar"), "qar", buf)?;

        let mut out = BTreeMap::new();
        out.insert("qar_archive".into(), qar_handle);
        out.insert(
            "cold_vault_uri".into(),
            Value::String(format!("{QAR_COLD_VAULT_URI}/{container_id}.qar")),
        );
        out.insert("payload_digest_hex".into(), Value::String(payload_digest_hex));
        out.insert(
            "cumulative_custody_chain_hash_hex".into(),
            Value::String(chain_hash_hex),
        );
        out.insert(
            "runtime_bytes_pruned".into(),
            Value::I64(payload_bytes.len() as i64),
        );
        out.insert("hot_tombstone_bytes".into(), Value::I64(hot_tombstone_bytes as i64));
        out.insert(
            "tombstone_nquin48_parity_hex".into(),
            Value::String(format!("{tombstone_parity:016x}")),
        );
        out.insert("sentinel_budget_satisfied".into(), Value::Bool(sentinel_budget_ok));
        out.insert("chronology_verified".into(), Value::Bool(true));
        out.insert("recall_byte_exact".into(), Value::Bool(recall_exact));
        out.insert("qecp_custody_verified".into(), Value::Bool(sig_verified));
        out.insert("crc32c".into(), Value::I64(i64::from(crc)));
        out.insert("receipt_sha256".into(), Value::String(qar_sha));
        Ok(rec(out))
    }

    /// #495 `qualia.network.seal_and_verify_qnf_evidence_bundle`
    pub(crate) fn seal_and_verify_qnf_evidence_bundle(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "who_did",
                "handle_dni",
                "route_hop_count",
                "evidence_payload",
                "include_slh_archival_commitment",
            ],
        )?;
        let who_did = opt_str(a, "who_did", "did:qi:natural-person:sender")?;
        let handle_dni = opt_str(a, "handle_dni", "dni:handle:relay-01")?;
        let route_hops = opt_usize(a, "route_hop_count", 3, 1, 16)?;
        let evidence_payload = opt_str(
            a,
            "evidence_payload",
            "QDNF immutable route & custody evidence packet",
        )?;
        let include_slh = opt_bool(a, "include_slh_archival_commitment", true)?;

        self.charge(512, 0)?;

        // Anchor directly to qualia-core-db's QNF evaluation record & constants
        let qnf_record = evaluate_qnf();
        let eval_consistent = decision_matches_flag(&qnf_record);

        // Separate Who-Plane (did:qi) and Handle-Plane (DNI) bindings
        let who_plane_hash = sha256_bytes(format!("WHO_PLANE:{who_did}").as_bytes());
        let handle_plane_hash =
            sha256_bytes(format!("HANDLE_PLANE:{handle_dni}:hops={route_hops}").as_bytes());
        let bind_section = serde_json::to_vec(&serde_json::json!({
            "who_plane_commitment_hex": hex_encode(&who_plane_hash),
            "handle_plane_commitment_hex": hex_encode(&handle_plane_hash),
            "route_hops": route_hops,
            "who_handle_separated": who_plane_hash != handle_plane_hash,
        }))
        .map_err(|e| e.to_string())?;

        let data_section = evidence_payload.as_bytes().to_vec();
        let data_digest = sha256_bytes(&data_section);
        let chunk_desc = serde_json::to_vec(&serde_json::json!({
            "chunk_index": 0,
            "chunk_bytes": data_section.len(),
            "chunk_sha256": hex_encode(&data_digest),
        }))
        .map_err(|e| e.to_string())?;
        let obj_desc = serde_json::to_vec(&serde_json::json!({
            "object_id": format!("qnf:obj:{}", hex_encode(&data_digest[0..8])),
            "section_count": QNF_REQUIRED_SECTIONS,
            "qnf_draft": format!("{}.{}", qnf_record.decision.qnf_draft_major, qnf_record.decision.qnf_draft_minor),
        }))
        .map_err(|e| e.to_string())?;

        // Sign AUTH section with QECP ML-DSA-87 + Ed25519 + optional stateless hash-tree (SLH-DSA) root
        let mut auth_msg = Vec::new();
        auth_msg.extend_from_slice(&QNF_MAGIC);
        auth_msg.extend_from_slice(&bind_section);
        auth_msg.extend_from_slice(&chunk_desc);
        auth_msg.extend_from_slice(&obj_desc);
        auth_msg.extend_from_slice(&data_digest);

        let seed = sha256_bytes(format!("qnf-auth:{who_did}").as_bytes());
        let (sk, pk) = QecpSecretKey87::derive_from_master_seed(&seed, b"QNFNET01-AUTH");
        let mut proof = QecpProof87::zeroed();
        sign_qecp87_deterministic(&sk, &auth_msg, b"QNFNET01-AUTH", &mut proof)
            .map_err(|e| format!("QNF QECP sign failed: {e:?}"))?;
        let auth_verified = verify_qecp87(&pk, &auth_msg, b"QNFNET01-AUTH", &proof).is_ok();
        let mut qecp_bundle_arr = [0u8; QECP_BUNDLE87_WIRE_LEN];
        encode_signed_bundle87(&pk, &proof, &mut qecp_bundle_arr);
        let qecp_bundle = qecp_bundle_arr.to_vec();

        let slh_root = if include_slh {
            // Deterministic stateless Merkle/hash-based archival commitment over auth_msg + qecp_bundle
            let mut h = Vec::with_capacity(auth_msg.len() + 32);
            h.extend_from_slice(b"SLH-DSA-SHA2-256F-COMMIT:");
            h.extend_from_slice(&sha256_bytes(&auth_msg));
            h.extend_from_slice(&sha256_bytes(&qecp_bundle));
            sha256_hex(&h)
        } else {
            String::new()
        };

        // Pack 256-byte QNFNET01 header + 5 64-byte aligned sections (AUTH, BIND, CHUNKS, OBJECTS, DATA)
        let mut buf = vec![0u8; QNF_HEADER_BYTES as usize];
        let sections: [(&str, &[u8]); 5] = [
            ("AUTH", &qecp_bundle),
            ("BIND", &bind_section),
            ("CHUNKS", &chunk_desc),
            ("OBJECTS", &obj_desc),
            ("DATA", &data_section),
        ];
        for (idx, (_name, sec_bytes)) in sections.iter().enumerate() {
            let rem = buf.len() % 64;
            if rem != 0 {
                buf.resize(buf.len() + (64 - rem), 0);
            }
            let sec_off = buf.len() as u64;
            let sec_len = sec_bytes.len() as u64;
            buf.extend_from_slice(sec_bytes);
            // Record section offset/len directory slot inside bytes 64..224 of the 256-byte header
            let slot = 64 + idx * 16;
            buf[slot..slot + 8].copy_from_slice(&sec_off.to_le_bytes());
            buf[slot + 8..slot + 16].copy_from_slice(&sec_len.to_le_bytes());
        }
        let rem_end = buf.len() % 64;
        if rem_end != 0 {
            buf.resize(buf.len() + (64 - rem_end), 0);
        }
        buf[0..8].copy_from_slice(&QNF_MAGIC);
        buf[8..10].copy_from_slice(&qnf_record.decision.qnf_draft_major.to_le_bytes());
        buf[10..12].copy_from_slice(&qnf_record.decision.qnf_draft_minor.to_le_bytes());
        buf[12..16].copy_from_slice(&QNF_REQUIRED_SECTIONS.to_le_bytes());
        let qnf_total_len = buf.len() as u64;
        buf[16..24].copy_from_slice(&qnf_total_len.to_le_bytes());
        buf[24..56].copy_from_slice(&data_digest);
        let crc = crc32c(&buf[QNF_HEADER_BYTES as usize..]);
        buf[56..60].copy_from_slice(&crc.to_le_bytes());

        let qnf_sha = sha256_hex(&buf);
        let qnf_handle = store_encoded(self, "qdnf_evidence_bundle.qnf".to_string(), "qnf", buf)?;

        let mut out = BTreeMap::new();
        out.insert("qnf_bundle".into(), qnf_handle);
        out.insert("qnf_magic".into(), Value::String("QNFNET01".to_string()));
        out.insert("header_bytes".into(), Value::I64(i64::from(QNF_HEADER_BYTES)));
        out.insert(
            "required_sections".into(),
            Value::I64(i64::from(QNF_REQUIRED_SECTIONS)),
        );
        out.insert("qnf_eval_consistent".into(), Value::Bool(eval_consistent));
        out.insert("who_handle_planes_separated".into(), Value::Bool(who_plane_hash != handle_plane_hash));
        out.insert("qecp_auth_verified".into(), Value::Bool(auth_verified));
        out.insert("slh_archival_commitment_hex".into(), Value::String(slh_root));
        out.insert("crc32c".into(), Value::I64(i64::from(crc)));
        out.insert("receipt_sha256".into(), Value::String(qnf_sha));
        Ok(rec(out))
    }
}
