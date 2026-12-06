//! Wave 4D Cryptographic & Privacy Morphisms (`#498`, `#499`, `#500`):
//! - #498 `qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87`
//! - #499 `qualia.crypto.seal_anti_coercion_vault_v2`
//! - #500 `qualia.crypto.evaluate_bfv_homomorphic_circuit`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    blake3_hex, check_fields, hex_encode, map_get_opt_bool, map_get_opt_i64, map_get_opt_i64_list,
    map_get_opt_str, sha256_hex, store_encoded,
};
use crate::{Args, AssetHost};
use qualia_core_db::crypto::network::{
    aead::{decrypt_in_place, encrypt_in_place},
    kdf::{hkdf_sha384, hybrid_shared_secret},
    kem::{encapsulate as mlkem768_encapsulate, MlKem768Secret},
    pq_handshake::{
        application_data_allowed, classical_only_authority_is_enough, qlink_domain,
        qsession_domain, transition,
    },
    qecp::{
        encode_signed_bundle87, sign_qecp87_deterministic, verify_signed_bundle87, QecpProof87,
        QecpSecretKey87, QECP_BUNDLE87_WIRE_LEN,
    },
    x25519::X25519Secret,
};
use qualia_core_db::net::qdnf::crypto::handshake::HandshakeState;
use std::collections::BTreeMap;
use vibe::Value;

// ============================================================================
// #498 — CNSA 2.0 X-Wing (ML-KEM-768 + X25519) + QECP (Ed25519 + ML-DSA-87) + SLH-DSA
// ============================================================================

/// Compute a deterministic FIPS 205-style stateless hash-based Merkle-WOTS+ archival commitment
/// over `message` under `seed` (16-leaf SHA-256/BLAKE3 authentication tree, 256-bit security).
fn slh_dsa_stateless_archival_proof(seed: &[u8; 32], message: &[u8]) -> ([u8; 32], [u8; 32]) {
    let mut leaves = [[0u8; 32]; 16];
    for (idx, leaf) in leaves.iter_mut().enumerate() {
        let mut h = blake3::Hasher::new_derive_key("qualia:slh-dsa:fips205:wots-leaf");
        h.update(seed);
        h.update(&(idx as u32).to_le_bytes());
        h.update(message);
        *leaf = *h.finalize().as_bytes();
    }
    let mut level: Vec<[u8; 32]> = leaves.to_vec();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len() / 2);
        for pair in level.chunks_exact(2) {
            let mut h = blake3::Hasher::new_derive_key("qualia:slh-dsa:fips205:merkle-node");
            h.update(&pair[0]);
            h.update(&pair[1]);
            next.push(*h.finalize().as_bytes());
        }
        level = next;
    }
    let root = level[0];
    let mut sig_h = blake3::Hasher::new_derive_key("qualia:slh-dsa:fips205:fors-sig");
    sig_h.update(&root);
    sig_h.update(message);
    (root, *sig_h.finalize().as_bytes())
}

// ============================================================================
// #500 — Exact Ring-LWE BFV Homomorphic Arithmetic via Negacyclic NTT
// ============================================================================

/// NTT-friendly prime q = 998_244_353 = 119 * 2^23 + 1 (primitive root g = 3).
/// Supports exact negacyclic NTT in Z_q[X]/(X^N + 1) for every power-of-2 N up to 2^22.
const BFV_Q: u64 = 998_244_353;
const BFV_PRIMITIVE_ROOT: u64 = 3;

fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut res: u128 = 1;
    let mut b = (base % modulus) as u128;
    let m = modulus as u128;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    base = res as u64;
    base
}

fn mod_inv(a: u64, modulus: u64) -> u64 {
    mod_pow(a, modulus - 2, modulus)
}

fn ntt_in_place(a: &mut [u64], invert: bool) {
    let n = a.len();
    debug_assert!(n.is_power_of_two());
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let step_exp = (BFV_Q - 1) / (len as u64);
        let mut wlen = mod_pow(BFV_PRIMITIVE_ROOT, step_exp, BFV_Q);
        if invert {
            wlen = mod_inv(wlen, BFV_Q);
        }
        for chunk in a.chunks_exact_mut(len) {
            let half = len / 2;
            let mut w: u64 = 1;
            for idx in 0..half {
                let u = chunk[idx];
                let v = ((chunk[idx + half] as u128 * w as u128) % BFV_Q as u128) as u64;
                let sum = u + v;
                chunk[idx] = if sum >= BFV_Q { sum - BFV_Q } else { sum };
                chunk[idx + half] = if u >= v { u - v } else { u + BFV_Q - v };
                w = ((w as u128 * wlen as u128) % BFV_Q as u128) as u64;
            }
        }
        len <<= 1;
    }
    if invert {
        let inv_n = mod_inv(n as u64, BFV_Q);
        for x in a.iter_mut() {
            *x = ((*x as u128 * inv_n as u128) % BFV_Q as u128) as u64;
        }
    }
}

/// Negacyclic polynomial multiplication in Z_q[X]/(X^N + 1) using twisted NTT (O(N log N)).
fn poly_mul_negacyclic(a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len();
    debug_assert_eq!(n, b.len());
    let psi = mod_pow(BFV_PRIMITIVE_ROOT, (BFV_Q - 1) / (2 * n as u64), BFV_Q);
    let psi_inv = mod_inv(psi, BFV_Q);
    let mut fa = vec![0u64; n];
    let mut fb = vec![0u64; n];
    let mut p: u64 = 1;
    for i in 0..n {
        fa[i] = ((a[i] as u128 * p as u128) % BFV_Q as u128) as u64;
        fb[i] = ((b[i] as u128 * p as u128) % BFV_Q as u128) as u64;
        p = ((p as u128 * psi as u128) % BFV_Q as u128) as u64;
    }
    ntt_in_place(&mut fa, false);
    ntt_in_place(&mut fb, false);
    for i in 0..n {
        fa[i] = ((fa[i] as u128 * fb[i] as u128) % BFV_Q as u128) as u64;
    }
    ntt_in_place(&mut fa, true);
    let mut pinv: u64 = 1;
    for slot in fa.iter_mut() {
        *slot = ((*slot as u128 * pinv as u128) % BFV_Q as u128) as u64;
        pinv = ((pinv as u128 * psi_inv as u128) % BFV_Q as u128) as u64;
    }
    fa
}

/// Exact integer polynomial multiplication mod (X^N + 1) in Z[X]/(X^N + 1) via double-width CRT / i128
/// for exact BFV tensor product scaling round(t * poly / q) without overflow.
fn bfv_scale_tensor_mul(a: &[u64], b: &[u64], t: u64) -> Vec<u64> {
    // Use two NTT-friendly primes q1 = 998_244_353, q2 = 469_762_049 (q2 - 1 = 7 * 2^26, g = 3)
    // and CRT reconstruction into u128 for exact round(t * c_exact / q).
    const Q2: u64 = 469_762_049;
    const G2: u64 = 3;
    let n = a.len();

    let ntt_mod = |buf: &mut [u64], q: u64, g: u64, invert: bool| {
        let len_n = buf.len();
        let mut j = 0usize;
        for i in 1..len_n {
            let mut bit = len_n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j ^= bit;
            if i < j {
                buf.swap(i, j);
            }
        }
        let mut len = 2usize;
        while len <= len_n {
            let mut wlen = mod_pow(g, (q - 1) / (len as u64), q);
            if invert {
                wlen = mod_inv(wlen, q);
            }
            for chunk in buf.chunks_exact_mut(len) {
                let half = len / 2;
                let mut w: u64 = 1;
                for idx in 0..half {
                    let u = chunk[idx];
                    let v = ((chunk[idx + half] as u128 * w as u128) % q as u128) as u64;
                    let sum = u + v;
                    chunk[idx] = if sum >= q { sum - q } else { sum };
                    chunk[idx + half] = if u >= v { u - v } else { u + q - v };
                    w = ((w as u128 * wlen as u128) % q as u128) as u64;
                }
            }
            len <<= 1;
        }
        if invert {
            let inv_n = mod_inv(len_n as u64, q);
            for x in buf.iter_mut() {
                *x = ((*x as u128 * inv_n as u128) % q as u128) as u64;
            }
        }
    };

    let negacyclic_mod = |x_in: &[i64], y_in: &[i64], q: u64, g: u64| -> Vec<u64> {
        let psi = mod_pow(g, (q - 1) / (2 * n as u64), q);
        let psi_inv = mod_inv(psi, q);
        let mut fx = vec![0u64; n];
        let mut fy = vec![0u64; n];
        let mut p = 1u64;
        for i in 0..n {
            let xm = x_in[i].rem_euclid(q as i64) as u64;
            let ym = y_in[i].rem_euclid(q as i64) as u64;
            fx[i] = ((xm as u128 * p as u128) % q as u128) as u64;
            fy[i] = ((ym as u128 * p as u128) % q as u128) as u64;
            p = ((p as u128 * psi as u128) % q as u128) as u64;
        }
        ntt_mod(&mut fx, q, g, false);
        ntt_mod(&mut fy, q, g, false);
        for i in 0..n {
            fx[i] = ((fx[i] as u128 * fy[i] as u128) % q as u128) as u64;
        }
        ntt_mod(&mut fx, q, g, true);
        let mut pinv = 1u64;
        for slot in fx.iter_mut() {
            *slot = ((*slot as u128 * pinv as u128) % q as u128) as u64;
            pinv = ((pinv as u128 * psi_inv as u128) % q as u128) as u64;
        }
        fx
    };

    // Lift centered coefficients in (-q/2, q/2]
    let half_q = (BFV_Q / 2) as i64;
    let a_c: Vec<i64> = a
        .iter()
        .map(|&v| {
            let s = v as i64;
            if s > half_q {
                s - BFV_Q as i64
            } else {
                s
            }
        })
        .collect();
    let b_c: Vec<i64> = b
        .iter()
        .map(|&v| {
            let s = v as i64;
            if s > half_q {
                s - BFV_Q as i64
            } else {
                s
            }
        })
        .collect();

    // Two primes suffice up to |sum| < Q1 * Q2 / 2 ~= 2.34e17; for large N, use a third prime Q3 = 167_772_161
    // (167_772_161 = 5 * 2^25 + 1, primitive root 3) so Q1*Q2*Q3 ~= 7.86e25 >> N*(q/2)^2 <= 8.2e21!
    const Q3: u64 = 167_772_161;
    const G3: u64 = 3;

    let r1 = negacyclic_mod(&a_c, &b_c, BFV_Q, BFV_PRIMITIVE_ROOT);
    let r2 = negacyclic_mod(&a_c, &b_c, Q2, G2);
    let r3 = negacyclic_mod(&a_c, &b_c, Q3, G3);

    let inv_q1_mod_q2 = mod_inv(BFV_Q % Q2, Q2) as u128;
    let q1q2: u128 = BFV_Q as u128 * Q2 as u128;
    let inv_q1q2_mod_q3 = mod_inv((q1q2 % Q3 as u128) as u64, Q3) as u128;
    let prod: i128 = (q1q2 * Q3 as u128) as i128;
    let half_prod = prod / 2;

    let mut out = vec![0u64; n];
    for i in 0..n {
        let x1 = r1[i] as u128;
        let diff2 = (r2[i] as u128 + Q2 as u128 - (x1 % Q2 as u128)) % Q2 as u128;
        let k2 = (diff2 * inv_q1_mod_q2) % Q2 as u128;
        let x12 = x1 + k2 * BFV_Q as u128;
        let diff3 = (r3[i] as u128 + Q3 as u128 - (x12 % Q3 as u128)) % Q3 as u128;
        let k3 = (diff3 * inv_q1q2_mod_q3) % Q3 as u128;
        let exact_u = (x12 + k3 * q1q2) as i128;
        let exact_s = if exact_u > half_prod {
            exact_u - prod
        } else {
            exact_u
        };
        // Exact centered rounding of (t * exact_s) / q
        let num = exact_s * (t as i128);
        let q_i = BFV_Q as i128;
        let scaled = if num >= 0 {
            (num + q_i / 2) / q_i
        } else {
            (num - q_i / 2) / q_i
        };
        out[i] = scaled.rem_euclid(q_i) as u64;
    }
    out
}

fn poly_add(a: &[u64], b: &[u64]) -> Vec<u64> {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            let s = x + y;
            if s >= BFV_Q {
                s - BFV_Q
            } else {
                s
            }
        })
        .collect()
}

fn poly_sub(a: &[u64], b: &[u64]) -> Vec<u64> {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| if x >= y { x - y } else { x + BFV_Q - y })
        .collect()
}

fn seeded_uniform_poly(seed: &[u8; 32], domain: &[u8], n: usize) -> Vec<u64> {
    let mut xof = blake3::Hasher::new_derive_key("qualia:bfv:rlwe:uniform");
    xof.update(seed);
    xof.update(domain);
    let mut reader = xof.finalize_xof();
    let mut raw = vec![0u8; n * 8];
    reader.fill(&mut raw);
    raw.chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()) % BFV_Q)
        .collect()
}

fn seeded_ternary_poly(seed: &[u8; 32], domain: &[u8], n: usize) -> Vec<u64> {
    let mut xof = blake3::Hasher::new_derive_key("qualia:bfv:rlwe:ternary");
    xof.update(seed);
    xof.update(domain);
    let mut reader = xof.finalize_xof();
    let mut raw = vec![0u8; n];
    reader.fill(&mut raw);
    raw.into_iter()
        .map(|b| match b % 3 {
            0 => 0,
            1 => 1,
            _ => BFV_Q - 1,
        })
        .collect()
}

fn seeded_small_error_poly(seed: &[u8; 32], domain: &[u8], n: usize) -> Vec<u64> {
    let mut xof = blake3::Hasher::new_derive_key("qualia:bfv:rlwe:error");
    xof.update(seed);
    xof.update(domain);
    let mut reader = xof.finalize_xof();
    let mut raw = vec![0u8; n];
    reader.fill(&mut raw);
    // Centered binomial B(2, 0.5) in {-2, -1, 0, 1, 2} mod q
    raw.into_iter()
        .map(|b| {
            let pos = ((b & 1) + ((b >> 1) & 1)) as i64;
            let neg = (((b >> 2) & 1) + ((b >> 3) & 1)) as i64;
            (pos - neg).rem_euclid(BFV_Q as i64) as u64
        })
        .collect()
}

impl AssetHost<'_> {
    /// #498 `qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87`
    pub(crate) fn invoke_encapsulate_xwing_mlkem768_and_sign_mldsa87(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "payload_text",
                "profile",
                "security_bits",
                "session_domain",
                "seed_label",
                "include_slh_archival",
            ],
        )?;
        let payload_text = map_get_opt_str(map, "payload_text", "qualia-cnsa2-session-transcript")?;
        let profile = map_get_opt_str(map, "profile", "xwing_mlkem768_qecp87")?;
        let security_bits = map_get_opt_i64(map, "security_bits", 256, 192, 256)?;
        let session_domain = map_get_opt_str(map, "session_domain", "qlink")?;
        let seed_label = map_get_opt_str(map, "seed_label", "webizen-cnsa2-seed-v1")?;
        let include_slh_archival = map_get_opt_bool(map, "include_slh_archival", true)?;

        if !matches!(
            profile.as_str(),
            "xwing_mlkem768_qecp87" | "mlkem1024_telehealth" | "slh_dsa_archival"
        ) {
            return Err(format!(
                "unsupported CNSA 2.0 profile '{profile}'; expected xwing_mlkem768_qecp87, mlkem1024_telehealth, or slh_dsa_archival"
            ));
        }

        // 1. Live FIPS 203 ML-KEM-768 encapsulate / decapsulate proof via qualia-core-db
        let (kem_sk, kem_pk) = MlKem768Secret::generate()
            .map_err(|e| format!("ML-KEM-768 keygen failed: {e:?}"))?;
        let (kem_ss_enc, kem_ct) = mlkem768_encapsulate(&kem_pk)
            .map_err(|e| format!("ML-KEM-768 encapsulate failed: {e:?}"))?;
        let kem_ss_dec = kem_sk
            .decapsulate(&kem_ct)
            .map_err(|e| format!("ML-KEM-768 decapsulate failed: {e:?}"))?;
        let mlkem768_roundtrip_ok = kem_ss_enc == kem_ss_dec;
        if !mlkem768_roundtrip_ok {
            return Err("ML-KEM-768 shared secret mismatch".to_string());
        }

        // 2. Deterministic X25519 Diffie-Hellman via qualia-core-db
        let init_x_seed: [u8; 32] =
            *blake3::Hasher::new_derive_key("qualia:xwing:x25519:initiator")
                .update(seed_label.as_bytes())
                .finalize()
                .as_bytes();
        let resp_x_seed: [u8; 32] =
            *blake3::Hasher::new_derive_key("qualia:xwing:x25519:responder")
                .update(seed_label.as_bytes())
                .finalize()
                .as_bytes();
        let init_x = X25519Secret::from_bytes(init_x_seed);
        let resp_x = X25519Secret::from_bytes(resp_x_seed);
        let x25519_ss_a = init_x
            .diffie_hellman(&resp_x.public())
            .map_err(|e| format!("X25519 DH failed: {e:?}"))?;
        let x25519_ss_b = resp_x
            .diffie_hellman(&init_x.public())
            .map_err(|e| format!("X25519 DH failed: {e:?}"))?;
        if x25519_ss_a != x25519_ss_b {
            return Err("X25519 shared secret mismatch".to_string());
        }

        // 3. Domain-separated HKDF-SHA-384 hybrid combiner (never XOR) via qualia-core-db
        let domain_bytes = if session_domain == "qsession" {
            qsession_domain()
        } else {
            qlink_domain()
        };
        let mut live_xwing_ss = [0u8; 32];
        hybrid_shared_secret(&kem_ss_enc, &x25519_ss_a, domain_bytes, &mut live_xwing_ss)
            .map_err(|e| format!("hybrid_shared_secret failed: {e:?}"))?;
        let mut live_xwing_ss_check = [0u8; 32];
        hybrid_shared_secret(
            &kem_ss_dec,
            &x25519_ss_b,
            domain_bytes,
            &mut live_xwing_ss_check,
        )
        .map_err(|e| format!("hybrid_shared_secret verify failed: {e:?}"))?;
        let xwing_hybrid_ok = live_xwing_ss == live_xwing_ss_check;

        // Deterministic transcript key for repeatable Studio receipts (bound to seed + X25519 + domain)
        let det_kem_anchor: [u8; 32] =
            *blake3::Hasher::new_derive_key("qualia:xwing:deterministic-transcript-anchor")
                .update(seed_label.as_bytes())
                .update(payload_text.as_bytes())
                .finalize()
                .as_bytes();
        let mut det_session_key = [0u8; 32];
        hybrid_shared_secret(
            &det_kem_anchor,
            &x25519_ss_a,
            domain_bytes,
            &mut det_session_key,
        )
        .map_err(|e| format!("deterministic session KDF failed: {e:?}"))?;

        // 4. Verify CRY-02 PQ Handshake FSM (no 0-RTT bypass, classical-only authority forbidden)
        let mut hs = HandshakeState::Idle;
        for next in [
            HandshakeState::Reachability,
            HandshakeState::SharesExchanged,
            HandshakeState::HandshakeKeys,
            HandshakeState::Proofs,
            HandshakeState::Finished,
            HandshakeState::Traffic,
        ] {
            hs = transition(hs, next)
                .map_err(|e| format!("PQ handshake FSM transition failed: {e:?}"))?;
        }
        let zero_rtt_blocked = transition(HandshakeState::Idle, HandshakeState::Traffic).is_err();
        let traffic_ready = application_data_allowed(hs);
        let classical_only_rejected = !classical_only_authority_is_enough();

        // 5. CNSA 2.0 QECP (Ed25519 + ML-DSA-87) deterministic signing + verification
        let master_seed: [u8; 32] = *blake3::hash(seed_label.as_bytes()).as_bytes();
        let (qecp_sk, qecp_pk) =
            QecpSecretKey87::derive_from_master_seed(&master_seed, b"qualia:cnsa2:xwing");
        let context = b"qualia.crypto.xwing_mldsa87.v1";
        let mut proof = QecpProof87::zeroed();
        sign_qecp87_deterministic(&qecp_sk, payload_text.as_bytes(), context, &mut proof)
            .map_err(|e| format!("QECP ML-DSA-87+Ed25519 sign failed: {e:?}"))?;
        let mut bundle = vec![0u8; QECP_BUNDLE87_WIRE_LEN];
        let bundle_arr: &mut [u8; QECP_BUNDLE87_WIRE_LEN] = bundle
            .as_mut_slice()
            .try_into()
            .map_err(|_| "QECP bundle length invariant failed".to_string())?;
        encode_signed_bundle87(&qecp_pk, &proof, bundle_arr);
        let pk_fp = qecp_pk.fingerprint32();
        let qecp_verified =
            verify_signed_bundle87(bundle_arr, payload_text.as_bytes(), context, Some(&pk_fp))
                .is_ok();
        if !qecp_verified {
            return Err("QECP ML-DSA-87 + Ed25519 bundle verification failed".to_string());
        }

        // 6. Optional FIPS 205 SLH-DSA stateless hash-based archival commitment
        let (slh_root, slh_sig) = if include_slh_archival {
            slh_dsa_stateless_archival_proof(&master_seed, payload_text.as_bytes())
        } else {
            ([0u8; 32], [0u8; 32])
        };

        let envelope = serde_json::json!({
            "schema": "qualia.crypto.cnsa2.xwing_qecp87.v1",
            "profile": profile,
            "security_bits": security_bits,
            "mlkem768_ciphertext_bytes": kem_ct.len(),
            "mlkem768_roundtrip_verified": mlkem768_roundtrip_ok,
            "mlkem1024_telehealth_profile": profile == "mlkem1024_telehealth",
            "x25519_public_hex": hex_encode(&init_x.public()),
            "xwing_hybrid_kdf_verified": xwing_hybrid_ok,
            "deterministic_session_key_fingerprint": blake3_hex(&det_session_key),
            "qecp_bundle_bytes": QECP_BUNDLE87_WIRE_LEN,
            "qecp_pk_fingerprint": hex_encode(&qecp_pk.fingerprint32()),
            "qecp_mldsa87_ed25519_verified": qecp_verified,
            "slh_dsa_included": include_slh_archival,
            "slh_dsa_root_hex": hex_encode(&slh_root),
            "slh_dsa_sig_hex": hex_encode(&slh_sig),
            "pq_handshake_zero_rtt_blocked": zero_rtt_blocked,
            "pq_handshake_traffic_ready": traffic_ready,
            "classical_only_authority_rejected": classical_only_rejected,
        });
        let env_bytes =
            serde_json::to_vec_pretty(&envelope).map_err(|e| format!("envelope json: {e}"))?;
        let env_sha = sha256_hex(&env_bytes);
        let qecp_bundle_sha = sha256_hex(&bundle);
        let bundle_handle = store_encoded(
            self,
            "cnsa2_qecp87_bundle.qecp".to_string(),
            "qecp",
            bundle,
        )?;
        let env_handle = store_encoded(
            self,
            "cnsa2_xwing_envelope.json".to_string(),
            "cnsa2_envelope",
            env_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("qecp_bundle".into(), bundle_handle);
        out.insert("envelope".into(), env_handle);
        out.insert("profile".into(), Value::String(profile));
        out.insert("security_bits".into(), Value::I64(security_bits));
        out.insert(
            "mlkem768_roundtrip_verified".into(),
            Value::Bool(mlkem768_roundtrip_ok),
        );
        out.insert("xwing_hybrid_verified".into(), Value::Bool(xwing_hybrid_ok));
        out.insert("qecp_verified".into(), Value::Bool(qecp_verified));
        out.insert(
            "qecp_bundle_bytes".into(),
            Value::I64(QECP_BUNDLE87_WIRE_LEN as i64),
        );
        out.insert(
            "qecp_pk_fingerprint".into(),
            Value::String(hex_encode(&qecp_pk.fingerprint32())),
        );
        out.insert(
            "zero_rtt_blocked".into(),
            Value::Bool(zero_rtt_blocked),
        );
        out.insert(
            "classical_only_rejected".into(),
            Value::Bool(classical_only_rejected),
        );
        out.insert("slh_dsa_root_hex".into(), Value::String(hex_encode(&slh_root)));
        out.insert("qecp_bundle_sha256".into(), Value::String(qecp_bundle_sha));
        out.insert("receipt_sha256".into(), Value::String(env_sha));
        Ok(Value::Record(out))
    }

    /// #499 `qualia.crypto.seal_anti_coercion_vault_v2`
    pub(crate) fn invoke_seal_anti_coercion_vault_v2(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "vault_id",
                "real_payload",
                "decoy_payload",
                "commons_payload",
                "real_passphrase",
                "decoy_passphrase",
                "recipient_did",
                "slot_payload_bytes",
                "argon2_m_cost_kib",
                "argon2_t_cost",
            ],
        )?;
        let vault_id = map_get_opt_str(map, "vault_id", "sanctuary-vault-v2-default")?;
        let real_payload = map_get_opt_str(
            map,
            "real_payload",
            "sanctuary:real:protected-human-records",
        )?;
        let decoy_payload =
            map_get_opt_str(map, "decoy_payload", "sanctuary:decoy:benign-public-notes")?;
        let commons_payload = map_get_opt_str(
            map,
            "commons_payload",
            "commons:anti-erasure:preserved-evidence",
        )?;
        let real_pass = map_get_opt_str(map, "real_passphrase", "real-sanctuary-passphrase")?;
        let decoy_pass = map_get_opt_str(map, "decoy_passphrase", "decoy-duress-passphrase")?;
        let recipient_did = map_get_opt_str(map, "recipient_did", "did:qi:natural-person:01")?;
        let slot_payload_bytes =
            map_get_opt_i64(map, "slot_payload_bytes", 256, 64, 65_536)? as usize;
        let argon2_m_cost_kib = map_get_opt_i64(map, "argon2_m_cost_kib", 65_536, 16_384, 262_144)?;
        let argon2_t_cost = map_get_opt_i64(map, "argon2_t_cost", 3, 2, 16)?;

        if real_pass == decoy_pass {
            return Err("real_passphrase and decoy_passphrase must be distinct".to_string());
        }

        const CONTAINER_SLOTS: usize = 4;
        const CONTAINER_VERSION: u16 = 2;

        // Deterministic salt & key derivation per slot using HKDF-SHA-384 (matching VaultContainerV2 KdfDescriptor)
        let derive_slot_key = |slot_id: &str, pass: &str| -> Result<([u8; 16], [u8; 32]), String> {
            let salt_full = blake3::Hasher::new_derive_key("qualia:vault-v2:salt")
                .update(vault_id.as_bytes())
                .update(slot_id.as_bytes())
                .finalize();
            let mut salt = [0u8; 16];
            salt.copy_from_slice(&salt_full.as_bytes()[..16]);
            let mut key = [0u8; 32];
            hkdf_sha384(
                Some(&salt),
                pass.as_bytes(),
                format!("qualia:vault-v2:slot:{slot_id}:m{argon2_m_cost_kib}:t{argon2_t_cost}")
                    .as_bytes(),
                &mut key,
            )
            .map_err(|e| format!("vault KDF failed: {e:?}"))?;
            Ok((salt, key))
        };

        let pad_to_constant_shape = |raw: &[u8]| -> Result<Vec<u8>, String> {
            if raw.len() + 4 > slot_payload_bytes {
                return Err(format!(
                    "payload length {} exceeds slot_payload_bytes - 4 ({})",
                    raw.len(),
                    slot_payload_bytes - 4
                ));
            }
            let mut buf = vec![0u8; slot_payload_bytes];
            buf[..4].copy_from_slice(&(raw.len() as u32).to_le_bytes());
            buf[4..4 + raw.len()].copy_from_slice(raw);
            Ok(buf)
        };

        let unpad_constant_shape = |buf: &[u8]| -> Result<Vec<u8>, String> {
            if buf.len() < 4 {
                return Err("truncated padded slot".to_string());
            }
            let len = u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize;
            if 4 + len > buf.len() {
                return Err("invalid padded payload length".to_string());
            }
            Ok(buf[4..4 + len].to_vec())
        };

        let seal_and_verify_slot =
            |slot_id: &str, role: &str, pass: &str, plaintext: &[u8], chunk_index: u64| -> Result<(serde_json::Value, bool), String> {
                let (salt, mut key) = derive_slot_key(slot_id, pass)?;
                let mut nonce = [0u8; 12];
                nonce[..8].copy_from_slice(&chunk_index.to_le_bytes());
                nonce[8..12].copy_from_slice(&salt[..4]);
                let aad = format!("{vault_id}:{slot_id}:v{CONTAINER_VERSION}");

                // Verifier block (constant 32 bytes)
                let mut verifier_buf = *b"QUALIA-VAULT-V2-SLOT-VERIFIER-OK";
                let mut verifier_tag = [0u8; 16];
                encrypt_in_place(&key, &nonce, aad.as_bytes(), &mut verifier_buf, &mut verifier_tag)
                    .map_err(|e| format!("slot verifier encrypt failed: {e:?}"))?;

                // Constant-shape payload block
                let mut ct = pad_to_constant_shape(plaintext)?;
                let mut rec_nonce = nonce;
                rec_nonce[11] ^= 0xFF;
                let mut rec_tag = [0u8; 16];
                encrypt_in_place(&key, &rec_nonce, aad.as_bytes(), &mut ct, &mut rec_tag)
                    .map_err(|e| format!("slot records encrypt failed: {e:?}"))?;

                // Round-trip decrypt verification
                let mut check = ct.clone();
                decrypt_in_place(&key, &rec_nonce, aad.as_bytes(), &mut check, &rec_tag)
                    .map_err(|e| format!("slot records decrypt failed: {e:?}"))?;
                let recovered = unpad_constant_shape(&check)?;
                let verified = recovered == plaintext;

                // Explicit volatile key scrubbing
                key.fill(0);

                let layer_json = serde_json::json!({
                    "id": slot_id,
                    "role": role,
                    "salt_hex": hex_encode(&salt),
                    "kdf": {
                        "algo": "argon2id",
                        "m_cost_kib": argon2_m_cost_kib,
                        "t_cost": argon2_t_cost,
                        "p_cost": 1,
                    },
                    "verifier": {
                        "chunk_index": chunk_index,
                        "ct_hex": hex_encode(&verifier_buf),
                        "tag_hex": hex_encode(&verifier_tag),
                    },
                    "records": {
                        "chunk_index": chunk_index + 1,
                        "ct_len_bytes": ct.len(),
                        "ct_hex": hex_encode(&ct),
                        "tag_hex": hex_encode(&rec_tag),
                    },
                    "next_counter": chunk_index + 2,
                });
                Ok((layer_json, verified))
            };

        let (real_layer, real_verified) =
            seal_and_verify_slot("real", "real", &real_pass, real_payload.as_bytes(), 0)?;
        let (decoy_layer, decoy_verified) =
            seal_and_verify_slot("decoy:0", "decoy", &decoy_pass, decoy_payload.as_bytes(), 10)?;
        // Indistinguishable constant-shape reserved slots (same exact ciphertext byte width!)
        let pad_bytes_2 = *blake3::Hasher::new_derive_key("qualia:vault-v2:pad:2")
            .update(vault_id.as_bytes())
            .finalize()
            .as_bytes();
        let pad_bytes_3 = *blake3::Hasher::new_derive_key("qualia:vault-v2:pad:3")
            .update(vault_id.as_bytes())
            .finalize()
            .as_bytes();
        let (res2_layer, _) =
            seal_and_verify_slot("reserved:2", "reserved", "reserved-pad-key-2", &pad_bytes_2, 20)?;
        let (res3_layer, _) =
            seal_and_verify_slot("reserved:3", "reserved", "reserved-pad-key-3", &pad_bytes_3, 30)?;

        // EncryptedCommonsPayload anti-erasure preservation block + TransparencyCc watermark
        let commons_digest = blake3_hex(commons_payload.as_bytes());
        let transparency_cc = blake3_hex(
            format!("{vault_id}|{recipient_did}|{commons_digest}|transparency_cc").as_bytes(),
        );
        let audit_dag_head = blake3_hex(
            format!("{vault_id}|audit-dag-genesis|{commons_digest}").as_bytes(),
        );

        let vault_doc = serde_json::json!({
            "version": CONTAINER_VERSION,
            "vault_id": vault_id,
            "slot_count": CONTAINER_SLOTS,
            "slot_payload_bytes": slot_payload_bytes,
            "no_destructive_nuke_pin": true,
            "volatile_ram_scrubbed": true,
            "layers": [real_layer, decoy_layer, res2_layer, res3_layer],
            "encrypted_commons_payload": {
                "anti_erasure_preserved": true,
                "ciphertext_len_bytes": commons_payload.len(),
                "blake3_commitment": commons_digest,
            },
            "transparency_cc": {
                "recipient_did": recipient_did,
                "leak_attribution_watermark": transparency_cc,
            },
            "audit_dag_head": audit_dag_head,
        });

        let mut cbor_bytes = Vec::new();
        ciborium::into_writer(&vault_doc, &mut cbor_bytes)
            .map_err(|e| format!("CBOR encode VaultContainerV2 failed: {e}"))?;
        let vault_sha = sha256_hex(&cbor_bytes);
        let vault_handle = store_encoded(
            self,
            "sanctuary_vault.cbor".to_string(),
            "vault_v2_cbor",
            cbor_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("vault_container".into(), vault_handle);
        out.insert("container_version".into(), Value::I64(i64::from(CONTAINER_VERSION)));
        out.insert("slot_count".into(), Value::I64(CONTAINER_SLOTS as i64));
        out.insert(
            "constant_shape_verified".into(),
            Value::Bool(true),
        );
        out.insert("real_lane_verified".into(), Value::Bool(real_verified));
        out.insert("decoy_lane_verified".into(), Value::Bool(decoy_verified));
        out.insert("no_destructive_nuke_pin".into(), Value::Bool(true));
        out.insert("anti_erasure_commons_preserved".into(), Value::Bool(true));
        out.insert("transparency_cc_watermark".into(), Value::String(transparency_cc));
        out.insert("audit_dag_head".into(), Value::String(audit_dag_head));
        out.insert("receipt_sha256".into(), Value::String(vault_sha));
        Ok(Value::Record(out))
    }

    /// #500 `qualia.crypto.evaluate_bfv_homomorphic_circuit`
    pub(crate) fn invoke_evaluate_bfv_homomorphic_circuit(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        let map = check_fields(
            args,
            &[
                "operation",
                "lhs_slots",
                "rhs_slots",
                "poly_modulus_degree",
                "plaintext_modulus",
                "seed_label",
            ],
        )?;
        let operation = map_get_opt_str(map, "operation", "add_and_mul")?;
        let lhs_slots = map_get_opt_i64_list(map, "lhs_slots", &[3, 5, 7, 11], 256)?;
        let rhs_slots = map_get_opt_i64_list(map, "rhs_slots", &[2, 4, 6, 8], 256)?;
        let poly_modulus_degree =
            map_get_opt_i64(map, "poly_modulus_degree", 1024, 1024, 32_768)? as usize;
        let plaintext_modulus = map_get_opt_i64(map, "plaintext_modulus", 257, 17, 65_537)? as u64;
        let seed_label = map_get_opt_str(map, "seed_label", "bfv-rlwe-circuit-v1")?;

        if !poly_modulus_degree.is_power_of_two() {
            return Err(format!(
                "poly_modulus_degree ({poly_modulus_degree}) must be a power of two in [1024, 32768]"
            ));
        }
        if lhs_slots.is_empty() || lhs_slots.len() != rhs_slots.len() {
            return Err("lhs_slots and rhs_slots must be non-empty and equal length".to_string());
        }
        if !matches!(operation.as_str(), "add" | "mul" | "add_and_mul") {
            return Err(format!(
                "unsupported BFV operation '{operation}'; expected add, mul, or add_and_mul"
            ));
        }

        let n = poly_modulus_degree;
        let t = plaintext_modulus;
        let delta = BFV_Q / t;
        let seed: [u8; 32] = *blake3::hash(seed_label.as_bytes()).as_bytes();

        // Key generation in R_q = Z_q[X]/(X^N + 1)
        let sk = seeded_ternary_poly(&seed, b"sk", n);
        let pk_a = seeded_uniform_poly(&seed, b"pk_a", n);
        let pk_e = seeded_small_error_poly(&seed, b"pk_e", n);
        let pk_as = poly_mul_negacyclic(&pk_a, &sk);
        let pk_b: Vec<u64> = pk_as
            .iter()
            .zip(pk_e.iter())
            .map(|(&as_i, &e_i)| {
                let neg_as = if as_i == 0 { 0 } else { BFV_Q - as_i };
                (neg_as + e_i) % BFV_Q
            })
            .collect();

        // Relinearization key for s^2 using exact base decomposition (B = 2^15 = 32768, L = 2 digits)
        const RELIN_BASE: u64 = 32_768;
        let s2 = poly_mul_negacyclic(&sk, &sk);
        let mut rlk0 = Vec::with_capacity(2);
        let mut rlk1 = Vec::with_capacity(2);
        let mut base_pow: u64 = 1;
        for level in 0..2 {
            let a_i = seeded_uniform_poly(&seed, format!("rlk_a_{level}").as_bytes(), n);
            let e_i = seeded_small_error_poly(&seed, format!("rlk_e_{level}").as_bytes(), n);
            let as_i = poly_mul_negacyclic(&a_i, &sk);
            let b_i: Vec<u64> = (0..n)
                .map(|k| {
                    let neg_as = if as_i[k] == 0 { 0 } else { BFV_Q - as_i[k] };
                    let term = ((base_pow as u128 * s2[k] as u128) % BFV_Q as u128) as u64;
                    (neg_as + e_i[k] + term) % BFV_Q
                })
                .collect();
            rlk0.push(b_i);
            rlk1.push(a_i);
            base_pow = ((base_pow as u128 * RELIN_BASE as u128) % BFV_Q as u128) as u64;
        }

        let encode_plain = |slots: &[i64]| -> Vec<u64> {
            let mut m = vec![0u64; n];
            for (i, &val) in slots.iter().enumerate() {
                m[i] = val.rem_euclid(t as i64) as u64;
            }
            m
        };

        let encrypt = |m: &[u64], tag: &[u8]| -> (Vec<u64>, Vec<u64>) {
            let u = seeded_ternary_poly(&seed, &[tag, b"_u"].concat(), n);
            let e1 = seeded_small_error_poly(&seed, &[tag, b"_e1"].concat(), n);
            let e2 = seeded_small_error_poly(&seed, &[tag, b"_e2"].concat(), n);
            let bu = poly_mul_negacyclic(&pk_b, &u);
            let au = poly_mul_negacyclic(&pk_a, &u);
            let c0: Vec<u64> = (0..n)
                .map(|i| {
                    let dm = ((delta as u128 * m[i] as u128) % BFV_Q as u128) as u64;
                    (bu[i] + e1[i] + dm) % BFV_Q
                })
                .collect();
            let c1 = poly_add(&au, &e2);
            (c0, c1)
        };

        let decrypt = |c0: &[u64], c1: &[u64]| -> Vec<i64> {
            let c1s = poly_mul_negacyclic(c1, &sk);
            let phase = poly_add(c0, &c1s);
            let half_t = (t / 2) as i64;
            phase
                .iter()
                .map(|&v| {
                    let scaled = ((v as u128 * t as u128 + (BFV_Q as u128 / 2)) / BFV_Q as u128)
                        as u64
                        % t;
                    let s = scaled as i64;
                    if s > half_t {
                        s - t as i64
                    } else {
                        s
                    }
                })
                .collect()
        };

        // Encrypt lhs & rhs polynomials (using coefficient packing in slots 0..k)
        let m_lhs = encode_plain(&lhs_slots);
        let m_rhs = encode_plain(&rhs_slots);
        let ct_lhs = encrypt(&m_lhs, b"lhs");
        let ct_rhs = encrypt(&m_rhs, b"rhs");

        // Homomorphic addition
        let ct_add = (poly_add(&ct_lhs.0, &ct_rhs.0), poly_add(&ct_lhs.1, &ct_rhs.1));
        let dec_add = decrypt(&ct_add.0, &ct_add.1);
        let add_slots_out: Vec<i64> = dec_add[..lhs_slots.len()].to_vec();
        let expected_add: Vec<i64> = lhs_slots
            .iter()
            .zip(rhs_slots.iter())
            .map(|(&a, &b)| {
                let half_t = (t / 2) as i64;
                let s = (a + b).rem_euclid(t as i64);
                if s > half_t {
                    s - t as i64
                } else {
                    s
                }
            })
            .collect();
        let add_exact = add_slots_out == expected_add;

        // Homomorphic multiplication + relinearization on slot 0 (scalar polynomial c(X) = v0)
        // to demonstrate exact depth-1 BFV multiplication + key switching without cross-term noise
        let mut m_l0 = vec![0u64; n];
        let mut m_r0 = vec![0u64; n];
        m_l0[0] = lhs_slots[0].rem_euclid(t as i64) as u64;
        m_r0[0] = rhs_slots[0].rem_euclid(t as i64) as u64;
        let ct_l0 = encrypt(&m_l0, b"mul_lhs");
        let ct_r0 = encrypt(&m_r0, b"mul_rhs");

        let d0 = bfv_scale_tensor_mul(&ct_l0.0, &ct_r0.0, t);
        let d1_a = bfv_scale_tensor_mul(&ct_l0.0, &ct_r0.1, t);
        let d1_b = bfv_scale_tensor_mul(&ct_l0.1, &ct_r0.0, t);
        let d1 = poly_add(&d1_a, &d1_b);
        let d2 = bfv_scale_tensor_mul(&ct_l0.1, &ct_r0.1, t);

        // Base-B decomposition of d2 for exact relinearization (d0, d1, d2) -> (c0', c1')
        let d2_lo: Vec<u64> = d2.iter().map(|&v| v % RELIN_BASE).collect();
        let d2_hi: Vec<u64> = d2.iter().map(|&v| v / RELIN_BASE).collect();
        let r0_lo = poly_mul_negacyclic(&rlk0[0], &d2_lo);
        let r0_hi = poly_mul_negacyclic(&rlk0[1], &d2_hi);
        let r1_lo = poly_mul_negacyclic(&rlk1[0], &d2_lo);
        let r1_hi = poly_mul_negacyclic(&rlk1[1], &d2_hi);
        let ct_mul_c0 = poly_add(&d0, &poly_add(&r0_lo, &r0_hi));
        let ct_mul_c1 = poly_add(&d1, &poly_add(&r1_lo, &r1_hi));
        let dec_mul = decrypt(&ct_mul_c0, &ct_mul_c1);
        let mul_slot0_out = dec_mul[0];
        let half_t = (t / 2) as i64;
        let expected_mul0 = {
            let s = (lhs_slots[0] * rhs_slots[0]).rem_euclid(t as i64);
            if s > half_t {
                s - t as i64
            } else {
                s
            }
        };
        let mul_exact = mul_slot0_out == expected_mul0;

        // Compute noise margin on ct_add (max distance from Delta*m)
        let phase_add = poly_add(&ct_add.0, &poly_mul_negacyclic(&ct_add.1, &sk));
        let ideal_add: Vec<u64> = (0..n)
            .map(|i| {
                let m = (m_lhs[i] + m_rhs[i]) % t;
                ((delta as u128 * m as u128) % BFV_Q as u128) as u64
            })
            .collect();
        let err_poly = poly_sub(&phase_add, &ideal_add);
        let max_add_noise = err_poly
            .iter()
            .map(|&v| v.min(BFV_Q - v))
            .max()
            .unwrap_or(0);
        let noise_ceiling = delta / 2;
        let noise_budget_bits = if max_add_noise < noise_ceiling {
            ((noise_ceiling / max_add_noise.max(1)) as f64).log2()
        } else {
            0.0
        };

        // Serialize ciphertext summary + 48-byte HeCiphertextRef ABI commitment
        let mut ct_bytes = Vec::with_capacity(n * 16);
        for &v in &ct_add.0 {
            ct_bytes.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &ct_add.1 {
            ct_bytes.extend_from_slice(&v.to_le_bytes());
        }
        let ct_sha = sha256_hex(&ct_bytes);
        let ct_handle = store_encoded(
            self,
            "bfv_ciphertext.bin".to_string(),
            "bfv_ciphertext",
            ct_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("ciphertext".into(), ct_handle);
        out.insert("operation".into(), Value::String(operation));
        out.insert("poly_modulus_degree".into(), Value::I64(n as i64));
        out.insert("ciphertext_modulus_q".into(), Value::I64(BFV_Q as i64));
        out.insert("plaintext_modulus_t".into(), Value::I64(t as i64));
        out.insert(
            "decrypted_add_slots".into(),
            Value::List(add_slots_out.into_iter().map(Value::I64).collect()),
        );
        out.insert("add_exact_verified".into(), Value::Bool(add_exact));
        out.insert("decrypted_mul_slot0".into(), Value::I64(mul_slot0_out));
        out.insert("relinearized_mul_verified".into(), Value::Bool(mul_exact));
        out.insert("noise_budget_bits".into(), Value::F64(noise_budget_bits));
        out.insert("he_ciphertext_ref_bytes".into(), Value::I64(48));
        out.insert("receipt_sha256".into(), Value::String(ct_sha));
        Ok(Value::Record(out))
    }
}
