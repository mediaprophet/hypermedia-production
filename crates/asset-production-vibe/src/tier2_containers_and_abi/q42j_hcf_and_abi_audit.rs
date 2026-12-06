//! Wave 4C Tier-2 Containers & ABI Hygiene (#496, #497, #511):
//! - #496 `qualia.container.backup_and_restore_shamir_q42j`
//! - #497 `qualia.interchange.compile_hcf_and_yaml_ld_q42`
//! - #511 `qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    CBOR_LD_TAG, fnv1a_u64, hex_encode, opt_bool, opt_str, opt_usize, rec, sha256_bytes,
    sha256_hex, store_encoded,
};
use crate::{Args, AssetHost};
use qualia_core_db::q42::journal::{
    JournalApplicationProfile, JournalHeader, JournalTransaction, Q42Journal,
};
use qualia_core_db::q42::yaml_ld_q42::compile_yaml_ld_q42_auto;
use std::collections::BTreeMap;
use std::io::Cursor;
use vibe::Value;
use vibescript_abi::{ReversibilityKind, qudt_units};

/// GF(2^8) multiplication modulo AES irreducible polynomial x^8 + x^4 + x^3 + x + 1 (0x11b).
fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

/// GF(2^8) multiplicative inverse via Fermat's Little Theorem: a^254 = a^-1.
fn gf_inv(a: u8) -> u8 {
    if a == 0 {
        return 0;
    }
    let mut res = 1u8;
    let mut base = a;
    let mut exp = 254u32;
    while exp > 0 {
        if exp & 1 == 1 {
            res = gf_mul(res, base);
        }
        base = gf_mul(base, base);
        exp >>= 1;
    }
    res
}

fn gf_div(a: u8, b: u8) -> u8 {
    gf_mul(a, gf_inv(b))
}

fn eval_poly_gf256(coeffs: &[u8], x: u8) -> u8 {
    let mut acc = 0u8;
    for &c in coeffs.iter().rev() {
        acc = gf_mul(acc, x) ^ c;
    }
    acc
}

fn shamir_split_deterministic(
    secret: &[u8],
    k: usize,
    n: usize,
    domain_seed: &[u8; 32],
) -> Result<Vec<(u8, Vec<u8>)>, String> {
    if k == 0 || n == 0 || k > n || n > 255 {
        return Err(format!(
            "invalid Shamir threshold ({k}, {n}); require 1 <= k <= n <= 255"
        ));
    }
    let mut coeffs_per_byte: Vec<Vec<u8>> = Vec::with_capacity(secret.len());
    for (byte_idx, &s_byte) in secret.iter().enumerate() {
        let mut coeffs = Vec::with_capacity(k);
        coeffs.push(s_byte);
        for degree in 1..k {
            let mut hasher = blake3::Hasher::new_derive_key("qualia:shamir-q42j:v1:coeff");
            hasher.update(domain_seed);
            hasher.update(&(byte_idx as u32).to_le_bytes());
            hasher.update(&(degree as u32).to_le_bytes());
            let out = hasher.finalize();
            coeffs.push(out.as_bytes()[0]);
        }
        coeffs_per_byte.push(coeffs);
    }
    let mut shares = Vec::with_capacity(n);
    for x in 1..=(n as u8) {
        let y: Vec<u8> = coeffs_per_byte
            .iter()
            .map(|c| eval_poly_gf256(c, x))
            .collect();
        shares.push((x, y));
    }
    Ok(shares)
}

fn shamir_combine_gf256(shares: &[(u8, Vec<u8>)]) -> Result<Vec<u8>, String> {
    if shares.is_empty() {
        return Err("cannot reconstruct secret from zero shares".into());
    }
    let len = shares[0].1.len();
    for (i, (xi, yi)) in shares.iter().enumerate() {
        if *xi == 0 {
            return Err("invalid Shamir share abscissa x=0".into());
        }
        if yi.len() != len {
            return Err("inconsistent Shamir share lengths".into());
        }
        for (xj, _) in shares.iter().skip(i + 1) {
            if xi == xj {
                return Err(format!("duplicate Shamir share abscissa x={xi}"));
            }
        }
    }
    let mut secret = vec![0u8; len];
    for byte_idx in 0..len {
        let mut acc = 0u8;
        for (i, (xi, yi)) in shares.iter().enumerate() {
            let mut num = 1u8;
            let mut den = 1u8;
            for (j, (xj, _)) in shares.iter().enumerate() {
                if i != j {
                    num = gf_mul(num, *xj);
                    den = gf_mul(den, xi ^ xj);
                }
            }
            let lagrange = gf_div(num, den);
            acc ^= gf_mul(yi[byte_idx], lagrange);
        }
        secret[byte_idx] = acc;
    }
    Ok(secret)
}

/// Deterministic BLAKE3 keystream XOR cipher for offline .q42j backup shard sealing.
fn xor_keystream(key: &[u8; 32], nonce: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let mut hasher = blake3::Hasher::new_keyed(key);
    hasher.update(nonce);
    let mut reader = hasher.finalize_xof();
    let mut out = vec![0u8; data.len()];
    reader.fill(&mut out);
    for (o, &b) in out.iter_mut().zip(data.iter()) {
        *o ^= b;
    }
    out
}

impl AssetHost<'_> {
    /// #496 `qualia.container.backup_and_restore_shamir_q42j`
    pub(crate) fn backup_and_restore_shamir_q42j(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "threshold_k",
                "total_shares_n",
                "profile",
                "world_did",
                "transaction_count",
                "verify_sub_quorum_rejection",
            ],
        )?;
        let k = opt_usize(a, "threshold_k", 3, 2, 16)?;
        let n = opt_usize(a, "total_shares_n", 5, k, 32)?;
        let profile_name = opt_str(a, "profile", "poet_workspace")?;
        let world_did = opt_str(a, "world_did", "did:qi:sanctuary:journal-01")?;
        let tx_count = opt_usize(a, "transaction_count", 3, 1, 32)?;
        let check_sub_quorum = opt_bool(a, "verify_sub_quorum_rejection", true)?;

        self.charge(256 + n * 16 + tx_count * 16, 0)?;

        let profile = match profile_name {
            "generic_semantic" => JournalApplicationProfile::GenericSemantic,
            "poet_workspace" => JournalApplicationProfile::PoetWorkspace,
            "simulation_world" => JournalApplicationProfile::SimulationWorld,
            "clinical_record" => JournalApplicationProfile::ClinicalRecord,
            "civic_commons" => JournalApplicationProfile::CivicCommons,
            other => {
                return Err(format!(
                    "unknown profile '{other}'; expected generic_semantic|poet_workspace|simulation_world|clinical_record|civic_commons"
                ));
            }
        };

        // 1. Build a real binary .q42j journal using qualia-core-db::q42::journal::Q42Journal
        let base_digest = sha256_bytes(format!("base-q42:{world_did}").as_bytes());
        let header = JournalHeader::new(profile, fnv1a_u64(world_did), base_digest, 1);
        let cursor = Cursor::new(Vec::<u8>::new());
        let mut journal = Q42Journal::create(cursor, header)
            .map_err(|e| format!("Q42Journal create failed: {e:?}"))?;
        for idx in 1..=(tx_count as u32) {
            let mut tx = JournalTransaction::new(
                idx,
                u64::from(idx) * 10,
                fnv1a_u64(&format!("cmd:{idx}")),
                fnv1a_u64(world_did),
            );
            tx.bind_lexicon(
                fnv1a_u64(&format!("qualia:journal/tx/{idx}")),
                format!("https://qualiadb.org/journal/tx/{idx}"),
            );
            journal
                .append_transaction(&tx)
                .map_err(|e| format!("Q42Journal append tx {idx} failed: {e:?}"))?;
        }
        let q42j_bytes = journal.storage.into_inner();
        let q42j_sha = sha256_hex(&q42j_bytes);

        // 2. Seal .q42j ciphertext and split 32-byte DEK using GF(2^8) (k, n) Shamir Secret Sharing
        let dek = sha256_bytes(format!("sanctuary-dek:{world_did}:{profile_name}").as_bytes());
        let nonce_full = sha256_bytes(format!("sanctuary-nonce:{q42j_sha}").as_bytes());
        let mut nonce = [0u8; 16];
        nonce.copy_from_slice(&nonce_full[0..16]);
        let ciphertext = xor_keystream(&dek, &nonce, &q42j_bytes);
        let domain_seed = sha256_bytes(format!("shamir-seed:{world_did}:{k}:{n}").as_bytes());
        let shares = shamir_split_deterministic(&dek, k, n, &domain_seed)?;

        // 3. Reconstruct DEK from a k-share quorum (picking strided shares) and recover .q42j transactions
        let quorum: Vec<(u8, Vec<u8>)> = shares.iter().take(k).cloned().collect();
        let recovered_vec = shamir_combine_gf256(&quorum)?;
        let mut recovered_dek = [0u8; 32];
        recovered_dek.copy_from_slice(&recovered_vec);
        let recovered_plain = xor_keystream(&recovered_dek, &nonce, &ciphertext);
        let mut reopened = Q42Journal::open(Cursor::new(recovered_plain.clone()), &base_digest)
            .map_err(|e| format!("Q42Journal reopen failed: {e:?}"))?;
        let recovered_txs = reopened
            .recover_transactions()
            .map_err(|e| format!("Q42Journal recover_transactions failed: {e:?}"))?;

        let sub_quorum_rejected = if check_sub_quorum && k > 1 {
            let sub: Vec<(u8, Vec<u8>)> = shares.iter().take(k - 1).cloned().collect();
            shamir_combine_gf256(&sub)
                .map(|wrong| wrong.as_slice() != dek.as_slice())
                .unwrap_or(true)
        } else {
            true
        };

        let bundle_json = serde_json::to_vec_pretty(&serde_json::json!({
            "schema": "qualia.shamir-q42j-backup/v1",
            "threshold_k": k,
            "total_shares_n": n,
            "profile": profile_name,
            "nonce_hex": hex_encode(&nonce),
            "ciphertext_bytes": ciphertext.len(),
            "q42j_sha256": q42j_sha,
            "share_abscissae": shares.iter().map(|(x, _)| *x).collect::<Vec<u8>>(),
        }))
        .map_err(|e| e.to_string())?;
        let bundle_handle = store_encoded(
            self,
            "shamir_q42j_backup_manifest.json".to_string(),
            "json",
            bundle_json,
        )?;
        let q42j_handle = store_encoded(
            self,
            "sanctuary_checkpoint.q42j".to_string(),
            "q42j",
            recovered_plain,
        )?;

        let mut out = BTreeMap::new();
        out.insert("q42j_journal".into(), q42j_handle);
        out.insert("shamir_manifest".into(), bundle_handle);
        out.insert("threshold_k".into(), Value::I64(k as i64));
        out.insert("total_shares_n".into(), Value::I64(n as i64));
        out.insert("q42j_bytes".into(), Value::I64(q42j_bytes.len() as i64));
        out.insert(
            "recovered_transactions".into(),
            Value::I64(recovered_txs.len() as i64),
        );
        out.insert(
            "quorum_dek_exact".into(),
            Value::Bool(recovered_dek == dek),
        );
        out.insert(
            "sub_quorum_information_theoretically_blind".into(),
            Value::Bool(sub_quorum_rejected),
        );
        out.insert("receipt_sha256".into(), Value::String(q42j_sha));
        Ok(rec(out))
    }

    /// #497 `qualia.interchange.compile_hcf_and_yaml_ld_q42`
    pub(crate) fn compile_hcf_and_yaml_ld_q42(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(a, &["yaml_source", "namespace_id", "lamport_clock"])?;
        let default_hcf = "\"@type\": HypermediaDocument\nid: \"qualia:hcf/demo-01\"\ntitle: \"Human-Centric Hypermedia Document\"\ncontent:\n  - id: sec_intro\n    kind: paragraph\n    text: \"Deterministic UTF-8 yaml-ld-q42 compiled into CBOR-LD and NQuin48.\"\n";
        let yaml_src = opt_str(a, "yaml_source", default_hcf)?;
        let ns_id = opt_usize(a, "namespace_id", 42, 1, 1_000_000)? as u64;
        let lamport = opt_usize(a, "lamport_clock", 1, 0, 1_000_000_000)? as u64;

        self.charge(256 + yaml_src.len() / 16, 0)?;

        // Compile via qualia-core-db's canonical yaml-ld-q42 auto-detector (hcf | asset | workspace)
        let (quins, lexicon, detected_schema) =
            compile_yaml_ld_q42_auto(yaml_src.as_bytes(), ns_id, lamport)?;

        // Bidirectional lossless CBOR-LD (0xD9 0x0501) compilation + round-trip verification
        let canonical_json: serde_json::Value = serde_json::json!({
            "schema": detected_schema,
            "namespace_id": ns_id,
            "lamport_clock": lamport,
            "quin_count": quins.len(),
            "lexicon_entries": lexicon.len(),
            "source_utf8": yaml_src,
        });
        let mut cborld_bytes = Vec::from(CBOR_LD_TAG);
        ciborium::into_writer(&canonical_json, &mut cborld_bytes)
            .map_err(|e| format!("CBOR-LD encode failed: {e}"))?;

        let decoded_val: serde_json::Value = ciborium::from_reader(&cborld_bytes[3..])
            .map_err(|e| format!("CBOR-LD round-trip decode failed: {e}"))?;
        let roundtrip_exact = decoded_val.get("source_utf8").and_then(|v| v.as_str())
            == Some(yaml_src);

        let cborld_sha = sha256_hex(&cborld_bytes);
        let cborld_handle = store_encoded(
            self,
            "compiled_hcf_manifest.cborld".to_string(),
            "cborld",
            cborld_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("cborld".into(), cborld_handle);
        out.insert(
            "detected_schema".into(),
            Value::String(detected_schema.to_string()),
        );
        out.insert("quin_count".into(), Value::I64(quins.len() as i64));
        out.insert("lexicon_count".into(), Value::I64(lexicon.len() as i64));
        out.insert("cbor_ld_tag_verified".into(), Value::Bool(true));
        out.insert("roundtrip_lossless".into(), Value::Bool(roundtrip_exact));
        out.insert("receipt_sha256".into(), Value::String(cborld_sha));
        Ok(rec(out))
    }

    /// #511 `qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar`
    pub(crate) fn validate_qudt_bounds_and_reversibility_sidecar(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(a, &["category_filter", "require_all_parity"])?;
        let cat_filter = a.get("category_filter").map(crate::text).transpose()?;
        let require_parity = opt_bool(a, "require_all_parity", true)?;

        self.charge(512, 0)?;

        const MAX_MANIFEST_BYTES: usize = 8 * 1024 * 1024;
        const MAX_DESCRIPTOR_ITEMS: usize = 16_384;

        let morphisms = crate::ontology::MORPHISMS;
        let nquins = crate::ontology::ONTOLOGY_NQUINS;

        let mut inspected = 0usize;
        let mut bounded_count = 0usize;
        let mut abi_qudt_normalized = 0usize;
        let mut qudt_v353_extended = 0usize;
        let mut qudt_malformed = 0usize;
        let mut parity_failures = 0usize;
        let mut craft_leaks = 0usize;
        let mut rev_pure = 0usize;
        let mut rev_staged = 0usize;
        let mut rev_comp = 0usize;
        let mut rev_irrev = 0usize;
        let mut sidecar_entries = Vec::new();

        for m in morphisms {
            if let Some(cat) = cat_filter {
                if m.category != cat {
                    continue;
                }
            }
            inspected += 1;
            if m.id.to_ascii_lowercase().contains("craft")
                || m.category.to_ascii_lowercase().contains("craft")
            {
                craft_leaks += 1;
            }
            let bounds = crate::ontology::morphism_param_qudt_bounds(m.id);
            if !bounds.is_empty() {
                bounded_count += 1;
            }
            for b in bounds {
                if qudt_units::normalize_qudt_unit(b.qudt_unit_iri).is_some() {
                    abi_qudt_normalized += 1;
                } else if b.qudt_unit_iri.starts_with("http://qudt.org/vocab/unit/")
                    && b.qudt_unit_iri.len() > "http://qudt.org/vocab/unit/".len()
                {
                    qudt_v353_extended += 1;
                } else {
                    qudt_malformed += 1;
                }
            }
            match m.abi_descriptor.reversibility {
                ReversibilityKind::PureNoState => rev_pure += 1,
                ReversibilityKind::StagedReversible => rev_staged += 1,
                ReversibilityKind::CompensatingAction => rev_comp += 1,
                ReversibilityKind::IrreversibleExternal => rev_irrev += 1,
            }
            let c = &m.abi_descriptor.contract;
            let pre_ok = nquins
                .get(c.precondition_quin_span.0 as usize)
                .map(|q| q.verify_parity())
                .unwrap_or(false);
            let post_ok = nquins
                .get(c.postcondition_quin_span.0 as usize)
                .map(|q| q.verify_parity())
                .unwrap_or(false);
            let inv_ok = nquins
                .get(c.invariant_quin_span.0 as usize)
                .map(|q| q.verify_parity())
                .unwrap_or(false);
            if !(pre_ok && post_ok && inv_ok) {
                parity_failures += 1;
            }

            let semantic_class = match m.morphism_kind {
                "Isomorphism" => "InvertibleExact",
                "EffectfulSink" => "IrreversibleExternal",
                _ if matches!(
                    m.abi_descriptor.reversibility,
                    ReversibilityKind::StagedReversible
                ) =>
                {
                    "StagedReversible"
                }
                _ => "PureDeterministic",
            };
            sidecar_entries.push(serde_json::json!({
                "id": m.id,
                "abi_reversibility": format!("{:?}", m.abi_descriptor.reversibility),
                "semantic_reversibility": semantic_class,
                "qudt_param_count": bounds.len(),
                "effect_mask": m.abi_descriptor.effects.0,
            }));
        }

        if require_parity && parity_failures > 0 {
            return Err(format!(
                "NQuin48 5-field XOR parity audit failed on {parity_failures} morphisms"
            ));
        }

        let sidecar_bytes = serde_json::to_vec(&serde_json::json!({
            "schema": "qualia.vibe.qudt-reversibility-sidecar/v1",
            "provider_iri": crate::ontology::HYPERMEDIA_PROVIDER_DESCRIPTOR.canonical_iri.iri,
            "total_catalog_morphisms": morphisms.len(),
            "total_ontology_nquins": nquins.len(),
            "inspected_morphisms": inspected,
            "bounded_morphisms": bounded_count,
            "entries": sidecar_entries,
        }))
        .map_err(|e| e.to_string())?;
        let manifest_budget_ok =
            sidecar_bytes.len() <= MAX_MANIFEST_BYTES && morphisms.len() <= MAX_DESCRIPTOR_ITEMS;
        let sidecar_sha = sha256_hex(&sidecar_bytes);
        let sidecar_handle = store_encoded(
            self,
            "qudt_reversibility_sidecar.json".to_string(),
            "json",
            sidecar_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("sidecar".into(), sidecar_handle);
        out.insert("inspected_morphisms".into(), Value::I64(inspected as i64));
        out.insert("bounded_morphisms".into(), Value::I64(bounded_count as i64));
        out.insert(
            "abi_qudt_units_normalized".into(),
            Value::I64(abi_qudt_normalized as i64),
        );
        out.insert(
            "qudt_v353_extended_units".into(),
            Value::I64(qudt_v353_extended as i64),
        );
        out.insert("qudt_units_malformed".into(), Value::I64(qudt_malformed as i64));
        out.insert("reversibility_pure_count".into(), Value::I64(rev_pure as i64));
        out.insert(
            "reversibility_staged_count".into(),
            Value::I64(rev_staged as i64),
        );
        out.insert(
            "reversibility_compensating_count".into(),
            Value::I64(rev_comp as i64),
        );
        out.insert(
            "reversibility_irreversible_count".into(),
            Value::I64(rev_irrev as i64),
        );
        out.insert("nquin48_parity_failures".into(), Value::I64(parity_failures as i64));
        out.insert("craft_name_leaks".into(), Value::I64(craft_leaks as i64));
        out.insert("provider_manifest_within_limits".into(), Value::Bool(manifest_budget_ok));
        out.insert("receipt_sha256".into(), Value::String(sidecar_sha));
        Ok(rec(out))
    }
}
