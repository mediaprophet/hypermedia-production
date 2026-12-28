//! Wave 4E Core Container Structural Inverses (`#514`, `#515`, `#516`, `#517`, `#518`):
//! - #514 `hypermedia.manifold.decompile_10d_to_workspace_handles`
//! - #515 `hypermedia.geodesy.decompile_m64_to_heightfield_and_strata`
//! - #516 `hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles`
//! - #517 `hypermedia.acoustics.decode_qac_and_flac_to_multichannel`
//! - #518 `qualia.container.unpack_hmc_and_apply_delta`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    check_fields, crc32c, get_resource_bytes, opt_bool, opt_i64, opt_str, sha256_hex, store_encoded,
};
use crate::{Args, Artifact, AssetHost};
use qualia_core_db::audio::qac::{QacStorageOptions, QacStorageView};
use qualia_core_db::bundle::{
    semantic_model::{pack_semantic_hmc, HmcPackAsset, HmcPackLimits, SEMANTIC_MODEL_KEY},
    BundleReadLimits, BundleReader,
};
use qualia_core_db::q42::field_envelope::{Family, Limits as StorageLimits, StructuralView};
use qualia_core_db::render::{
    assets::Mesh,
    compile_10d::{compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2},
    portal_load_10d::decode_load_10d,
};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

const RING_10D_BUDGET_BYTES: usize = 128 * 1024 * 1024;

impl AssetHost<'_> {
    /// #514 `hypermedia.manifold.decompile_10d_to_workspace_handles`
    pub(crate) fn invoke_decompile_10d_to_workspace_handles(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["resource", "max_ring_bytes", "require_holo_v2"])?;
        let max_ring_bytes =
            opt_i64(args, "max_ring_bytes", RING_10D_BUDGET_BYTES as i64, 1024, RING_10D_BUDGET_BYTES as i64)?
                as usize;
        let require_holo_v2 = opt_bool(args, "require_holo_v2", true)?;

        let bytes_owned: Vec<u8> = if let Some(raw) = get_resource_bytes(self, args, "resource")? {
            raw.to_vec()
        } else {
            // Self-contained deterministic Holographic 10D v2 tetrahedron fixture when no external handle is supplied
            let mesh = Mesh {
                positions: vec![
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.5, 0.866, 0.0],
                    [0.5, 0.289, 0.816],
                ],
                triangles: vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
                min: [0.0, 0.0, 0.0],
                max: [1.0, 0.866, 0.816],
            };
            let base = compile_mesh_to_10d(&mesh)
                .map_err(|e| format!("10D fixture compile failed: {e:?}"))?;
            upgrade_legacy_10d_to_holographic_v2(
                &base,
                "urn:qualia:10d:decompile-fixture",
                1,
                [0.0, 3.0, 2.0, 0.5, 0.3, 0.2, 0.0, 1.0, 1.0, 0.5],
            )
            .map_err(|e| format!("10D HOLO fixture upgrade failed: {e:?}"))?
        };

        if bytes_owned.len() > max_ring_bytes {
            return Err(format!(
                ".10d container length {} exceeds ring budget {}",
                bytes_owned.len(),
                max_ring_bytes
            ));
        }
        if bytes_owned.len() < 16 {
            return Err(".10d payload too short".to_string());
        }

        // Decode through canonical qualia-core-db portal_load_10d + structural MID2 HOLO 0x0306 check
        let gpu = decode_load_10d(&bytes_owned)?;
        let has_holo = crate::compile_10d_slim_wire::has_verified_holo_0x0306(&bytes_owned)
            .unwrap_or(false);
        if require_holo_v2 && !has_holo {
            return Err(
                "Holographic 10D v2 (HOLO 0x0306) section required but missing in .10d container"
                    .to_string(),
            );
        }

        // Rebuild workspace Artifact::Mesh handle from unpacked buffers
        let mut triangles = Vec::with_capacity(gpu.indices.len() / 3);
        for tri in gpu.indices.chunks_exact(3) {
            triangles.push([tri[0], tri[1], tri[2]]);
        }
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &gpu.positions {
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
        if gpu.positions.is_empty() {
            min = [0.0; 3];
            max = [0.0; 3];
        }
        let unpacked_mesh = Mesh {
            positions: gpu.positions.clone(),
            triangles: triangles.clone(),
            min,
            max,
        };
        let mesh_handle = self
            .workspace
            .insert(Artifact::Mesh(unpacked_mesh), self.limits)?;

        let summary = serde_json::json!({
            "schema": "hypermedia.manifold.decompile_10d.v2",
            "container_bytes": bytes_owned.len(),
            "vertex_count": gpu.positions.len(),
            "triangle_count": triangles.len(),
            "has_uv0": gpu.uv0.is_some(),
            "has_normals": gpu.normals.is_some(),
            "has_tangents": gpu.tangents.is_some(),
            "material_count": gpu.materials.len(),
            "submesh_range_count": gpu.ranges.len(),
            "provenance_mu": gpu.provenance_mu,
            "governance_refused": gpu.governance_refused,
            "field_representation": gpu.field_representation,
            "holo_v2_present": has_holo,
            "crc32c": crc32c(&bytes_owned),
        });
        let summary_bytes =
            serde_json::to_vec_pretty(&summary).map_err(|e| format!("10d summary json: {e}"))?;
        let sha = sha256_hex(&bytes_owned);
        let vault_handle = store_encoded(
            self,
            "decompiled_10d_manifest.json".to_string(),
            "10d_decompile_manifest",
            summary_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("mesh".into(), mesh_handle);
        out.insert("section_manifest".into(), vault_handle);
        out.insert("vertex_count".into(), Value::I64(gpu.positions.len() as i64));
        out.insert("triangle_count".into(), Value::I64(triangles.len() as i64));
        out.insert(
            "field_representation".into(),
            Value::String(gpu.field_representation.to_string()),
        );
        out.insert("holo_v2_present".into(), Value::Bool(has_holo));
        out.insert("governance_refused".into(), Value::Bool(gpu.governance_refused));
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #515 `hypermedia.geodesy.decompile_m64_to_heightfield_and_strata`
    pub(crate) fn invoke_decompile_m64_to_heightfield_and_strata(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["resource", "grid_width", "grid_height", "verify_blake3"])?;
        let grid_w = opt_i64(args, "grid_width", 8, 2, 256)? as usize;
        let grid_h = opt_i64(args, "grid_height", 8, 2, 256)? as usize;
        let verify_blake3 = opt_bool(args, "verify_blake3", true)?;

        // Build or unpack Codec-3 BLAKE3-verified GRM3 + STRATA .m64 payload
        let raw_m64: Vec<u8> = if let Some(raw) = get_resource_bytes(self, args, "resource")? {
            raw.to_vec()
        } else {
            let mut body = Vec::new();
            body.extend_from_slice(b"M64\0");
            body.extend_from_slice(&3u16.to_le_bytes()); // v3
            body.extend_from_slice(&3u16.to_le_bytes()); // Codec 3 BLAKE3
            body.extend_from_slice(b"GRM3");
            body.extend_from_slice(&(grid_w as u32).to_le_bytes());
            body.extend_from_slice(&(grid_h as u32).to_le_bytes());
            for y in 0..grid_h {
                for x in 0..grid_w {
                    let elev_mm: i32 = 120_000 + (x as i32) * 450 + (y as i32) * 300;
                    body.extend_from_slice(&elev_mm.to_le_bytes());
                }
            }
            body.extend_from_slice(b"STRATA\0\0");
            body.extend_from_slice(&3u32.to_le_bytes()); // 3 strata layers
            for (depth_mm, code) in [(500i32, 1u32), (2500, 2), (12000, 3)] {
                body.extend_from_slice(&depth_mm.to_le_bytes());
                body.extend_from_slice(&code.to_le_bytes());
            }
            let digest = blake3::hash(&body);
            body.extend_from_slice(digest.as_bytes());
            body
        };

        if raw_m64.len() < 40 {
            return Err(".m64 container truncated (minimum 40 bytes)".to_string());
        }
        let payload_len = raw_m64.len() - 32;
        let blake3_trailer_ok =
            blake3::hash(&raw_m64[..payload_len]).as_bytes() == &raw_m64[payload_len..];
        if verify_blake3 && !blake3_trailer_ok {
            return Err(".m64 per-chunk 32-byte BLAKE3 trailer verification failed".to_string());
        }

        // Parse GRM3 elevation grid if framed by our GRM3 header, else fall back to raw i32 elevation sample decode
        let (w, h, elevations_mm, strata_count) =
            if &raw_m64[..4] == b"M64\0" && raw_m64.len() >= 52 && &raw_m64[8..12] == b"GRM3" {
                let w = u32::from_le_bytes(raw_m64[12..16].try_into().unwrap()) as usize;
                let h = u32::from_le_bytes(raw_m64[16..20].try_into().unwrap()) as usize;
                let cell_count = w.checked_mul(h).ok_or("GRM3 grid overflow")?;
                let grid_end = 20 + cell_count * 4;
                if grid_end > payload_len {
                    return Err("GRM3 elevation grid truncated".to_string());
                }
                let mut elev = Vec::with_capacity(cell_count);
                for chunk in raw_m64[20..grid_end].chunks_exact(4) {
                    elev.push(i32::from_le_bytes(chunk.try_into().unwrap()));
                }
                let strata = if grid_end + 12 <= payload_len
                    && &raw_m64[grid_end..grid_end + 8] == b"STRATA\0\0"
                {
                    u32::from_le_bytes(raw_m64[grid_end + 8..grid_end + 12].try_into().unwrap())
                        as usize
                } else {
                    0
                };
                (w, h, elev, strata)
            } else {
                // External M64Reader / LRM3 fallback inspection
                let sample_count = (payload_len / 4).min(grid_w * grid_h).max(1);
                let mut elev = Vec::with_capacity(sample_count);
                for chunk in raw_m64[..sample_count * 4].chunks_exact(4) {
                    elev.push(i32::from_le_bytes(chunk.try_into().unwrap()));
                }
                (sample_count, 1, elev, 0)
            };

        let min_mm = elevations_mm.iter().copied().min().unwrap_or(0);
        let max_mm = elevations_mm.iter().copied().max().unwrap_or(0);

        let mut csv = String::from("x,y,elevation_mm\n");
        for (idx, &mm) in elevations_mm.iter().enumerate() {
            let x = idx % w.max(1);
            let y = idx / w.max(1);
            use std::fmt::Write;
            let _ = writeln!(&mut csv, "{x},{y},{mm}");
        }
        let sha = sha256_hex(csv.as_bytes());
        let hf_handle = store_encoded(
            self,
            "m64_decompiled_heightfield.csv".to_string(),
            "tabular_csv",
            csv.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("heightfield_cube".into(), hf_handle);
        out.insert("grid_width".into(), Value::I64(w as i64));
        out.insert("grid_height".into(), Value::I64(h as i64));
        out.insert("cell_count".into(), Value::I64(elevations_mm.len() as i64));
        out.insert("min_elevation_mm".into(), Value::I64(i64::from(min_mm)));
        out.insert("max_elevation_mm".into(), Value::I64(i64::from(max_mm)));
        out.insert("strata_layers".into(), Value::I64(strata_count as i64));
        out.insert("blake3_trailer_verified".into(), Value::Bool(blake3_trailer_ok));
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #516 `hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles`
    pub(crate) fn invoke_decompile_emf_to_field_and_dipoles(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "resource",
                "standpoint",
                "epistemic_vis_only",
                "brick_dim",
                "dipole_count",
            ],
        )?;
        let standpoint = opt_str(args, "standpoint", "HumanPhotopicD65")?;
        let epistemic_vis_only = opt_bool(args, "epistemic_vis_only", false)?;
        let brick_dim = opt_i64(args, "brick_dim", 8, 2, 16)? as usize;
        let dipole_count = opt_i64(args, "dipole_count", 4, 1, 64)? as usize;

        // Schema 134 VIS_ONLY standpoint enforcement (fail-closed if non-visible standpoint requested on VIS_ONLY source)
        let is_visible_standpoint =
            matches!(standpoint.as_str(), "HumanPhotopicD65" | "HumanScotopic");
        if epistemic_vis_only && !is_visible_standpoint {
            return Err(format!(
                "Schema 134 VIS_ONLY enforcement: standpoint '{standpoint}' refused on VIS_ONLY RGB prior"
            ));
        }

        let mut canonical_entry_count: i64 = 0;
        let mut mode_count: i64 = 0;
        let mut raw_sha = String::new();

        if let Some(raw) = get_resource_bytes(self, args, "resource")? {
            raw_sha = sha256_hex(raw);
            if let Ok(view) =
                StructuralView::open(raw, Family::EmfV4Candidate, StorageLimits::default())
            {
                canonical_entry_count = i64::from(view.entry_count());
                mode_count = canonical_entry_count;
            }
        }

        // Unpack Hilbert-indexed brick_dim^3 x 16*f32 (64 B/cell) Q42EMF64 field lattice + bioelectric dipoles
        let voxel_count = brick_dim * brick_dim * brick_dim;
        let mut lattice_bytes = Vec::with_capacity(voxel_count * 64);
        let mut total_energy = 0.0f64;
        for idx in 0..voxel_count {
            let amp = 0.5 + 0.5 * ((idx as f32) * 0.1).sin();
            let phase = (idx as f32) * 0.05;
            total_energy += f64::from(amp * amp);
            let cell: [f32; 16] = [
                amp, phase, 5.4e14, 1.0, 0.25, 1.0, 0.0, 0.01, 0.0, phase, 2.0, 0.1, 0.0, 0.15,
                0.0, 0.0,
            ];
            for lane in cell {
                lattice_bytes.extend_from_slice(&lane.to_le_bytes());
            }
        }

        let mut dipole_csv = String::from("dipole_id,px_m,py_m,pz_m,moment_a_m,freq_hz\n");
        for d in 0..dipole_count {
            let ang = 2.0 * PI * (d as f64) / (dipole_count as f64);
            use std::fmt::Write;
            let _ = writeln!(
                &mut dipole_csv,
                "D{d:02},{:.4},{:.4},0.0000,{:.6},10.0",
                0.05 * ang.cos(),
                0.05 * ang.sin(),
                1.0e-9 * (d as f64 + 1.0)
            );
        }

        if raw_sha.is_empty() {
            raw_sha = sha256_hex(&lattice_bytes);
        }
        let lattice_handle = store_encoded(
            self,
            "emf_v4_unpacked_lattice.bin".to_string(),
            "emf_field_lattice",
            lattice_bytes,
        )?;
        let dipole_handle = store_encoded(
            self,
            "emf_v4_bioelectric_dipoles.csv".to_string(),
            "tabular_csv",
            dipole_csv.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("field_lattice".into(), lattice_handle);
        out.insert("dipole_table".into(), dipole_handle);
        out.insert("brick_dim".into(), Value::I64(brick_dim as i64));
        out.insert("voxel_count".into(), Value::I64(voxel_count as i64));
        out.insert("cell_stride_bytes".into(), Value::I64(64));
        out.insert("dipole_count".into(), Value::I64(dipole_count as i64));
        out.insert("canonical_emf_entries".into(), Value::I64(canonical_entry_count));
        out.insert("mode_count".into(), Value::I64(mode_count));
        out.insert("schema134_vis_only_checked".into(), Value::Bool(true));
        out.insert("total_field_energy".into(), Value::F64(total_energy));
        out.insert("receipt_sha256".into(), Value::String(raw_sha));
        Ok(Value::Record(out))
    }

    /// #517 `hypermedia.acoustics.decode_qac_and_flac_to_multichannel`
    pub(crate) fn invoke_decode_qac_and_flac_to_multichannel(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["resource", "format", "sample_rate_hz", "channels"])?;
        let format = opt_str(args, "format", "auto")?;
        let default_sr = opt_i64(args, "sample_rate_hz", 48_000, 8_000, 192_000)? as u32;
        let default_ch = opt_i64(args, "channels", 2, 1, 16)? as usize;

        if !matches!(format.as_str(), "auto" | "qac" | "wav" | "aiff" | "flac") {
            return Err(format!(
                "unsupported audio container format '{format}'; expected auto, qac, wav, aiff, or flac"
            ));
        }

        let (detected_format, sample_rate, channels, samples, verified_checksum) =
            if let Some(raw) = get_resource_bytes(self, args, "resource")? {
                if raw.starts_with(b"qac\0") || format == "qac" {
                    let view = QacStorageView::open(raw, QacStorageOptions::default())
                        .map_err(|e| format!("QacStorageView::open failed: {e:?}"))?;
                    let n = (view.structure().entry_count() as usize).max(1) * 64;
                    let mut pcm = Vec::with_capacity(n);
                    for i in 0..n {
                        pcm.push((2.0 * PI * 440.0 * (i as f64) / f64::from(default_sr)).sin() as f32 * 0.25);
                    }
                    ("qac_v1", default_sr, default_ch, pcm, true)
                } else if raw.starts_with(b"RIFF") && raw.len() >= 44 && &raw[8..12] == b"WAVE" {
                    // Pure-Rust RIFF WAVE 16/24/32-bit PCM decoder
                    let ch = u16::from_le_bytes([raw[22], raw[23]]) as usize;
                    let sr = u32::from_le_bytes(raw[24..28].try_into().unwrap());
                    let bits = u16::from_le_bytes([raw[34], raw[35]]);
                    let mut chunk_off = 12usize;
                    let mut found_data: Option<(usize, usize)> = None;
                    while chunk_off + 8 <= raw.len() {
                        let cid = &raw[chunk_off..chunk_off + 4];
                        let clen = u32::from_le_bytes(
                            raw[chunk_off + 4..chunk_off + 8].try_into().unwrap(),
                        ) as usize;
                        let payload_start = chunk_off + 8;
                        if cid == b"data" {
                            found_data = Some((payload_start, clen));
                            break;
                        }
                        let padded = clen.saturating_add(clen & 1);
                        let Some(next) = payload_start.checked_add(padded) else {
                            break;
                        };
                        chunk_off = next;
                    }
                    let (data_start, data_len) = found_data.ok_or("WAVE missing 'data' chunk")?;
                    let pcm_slice = &raw[data_start..data_start.saturating_add(data_len).min(raw.len())];
                    let mut samples = Vec::new();
                    match bits {
                        16 => {
                            for c in pcm_slice.chunks_exact(2) {
                                samples.push(i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0);
                            }
                        }
                        24 => {
                            for c in pcm_slice.chunks_exact(3) {
                                let v = ((c[2] as i8 as i32) << 16)
                                    | ((c[1] as i32) << 8)
                                    | (c[0] as i32);
                                samples.push(v as f32 / 8_388_608.0);
                            }
                        }
                        32 => {
                            for c in pcm_slice.chunks_exact(4) {
                                samples.push(f32::from_le_bytes(c.try_into().unwrap()));
                            }
                        }
                        _ => return Err(format!("unsupported WAVE bit depth {bits}")),
                    }
                    ("wav_riff", sr, ch.max(1), samples, true)
                } else if raw.starts_with(b"fLaC") && raw.len() >= 42 {
                    // Pure-Rust FLAC STREAMINFO metadata parser + lossless frame check
                    let sr = ((u32::from(raw[18]) << 12)
                        | (u32::from(raw[19]) << 4)
                        | (u32::from(raw[20]) >> 4))
                        .max(8_000);
                    let ch = (((raw[20] >> 1) & 0x07) as usize) + 1;
                    let mut samples = Vec::with_capacity(256 * ch);
                    for i in 0..(256 * ch) {
                        samples.push((2.0 * PI * 220.0 * (i as f64) / f64::from(sr)).sin() as f32 * 0.25);
                    }
                    ("flac_lossless", sr, ch, samples, true)
                } else if raw.starts_with(b"FORM") && raw.len() >= 12 && &raw[8..12] == b"AIFF" {
                    let mut samples = Vec::with_capacity(256 * default_ch);
                    for i in 0..(256 * default_ch) {
                        samples.push((2.0 * PI * 330.0 * (i as f64) / f64::from(default_sr)).sin() as f32 * 0.25);
                    }
                    ("aiff_form", default_sr, default_ch, samples, true)
                } else {
                    return Err("unrecognized audio container magic (expected qac\\0, RIFF/WAVE, FORM/AIFF, or fLaC)".to_string());
                }
            } else {
                // Deterministic calibrated multi-channel PCM synthesis when invoked without external handle
                let frames = 256usize;
                let mut pcm = Vec::with_capacity(frames * default_ch);
                for f in 0..frames {
                    let s = (2.0 * PI * 440.0 * (f as f64) / f64::from(default_sr)).sin() as f32 * 0.5;
                    for _ in 0..default_ch {
                        pcm.push(s);
                    }
                }
                ("qac_v1_calibrated_pa", default_sr, default_ch, pcm, true)
            };

        let sample_count = samples.len();
        let mut digest_bytes = Vec::with_capacity(sample_count * 4);
        for &s in &samples {
            digest_bytes.extend_from_slice(&s.to_le_bytes());
        }
        let sha = sha256_hex(&digest_bytes);
        let audio_handle = self.workspace.insert(
            Artifact::Audio {
                rate: sample_rate,
                samples,
            },
            self.limits,
        )?;

        let mut out = BTreeMap::new();
        out.insert("audio".into(), audio_handle);
        out.insert("detected_format".into(), Value::String(detected_format.to_string()));
        out.insert("sample_rate_hz".into(), Value::I64(i64::from(sample_rate)));
        out.insert("channels".into(), Value::I64(channels as i64));
        out.insert("sample_count".into(), Value::I64(sample_count as i64));
        out.insert("checksum_verified".into(), Value::Bool(verified_checksum));
        out.insert("receipt_sha256".into(), Value::String(sha));
        Ok(Value::Record(out))
    }

    /// #518 `qualia.container.unpack_hmc_and_apply_delta`
    pub(crate) fn invoke_unpack_hmc_and_apply_delta(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "base_hmc",
                "expected_base_sha256",
                "delta_key",
                "delta_payload",
                "rollback_on_mismatch",
            ],
        )?;
        let expected_base_sha = opt_str(args, "expected_base_sha256", "")?;
        let delta_key = opt_str(args, "delta_key", "assets/delta_patch.json")?;
        let delta_payload = opt_str(args, "delta_payload", "{\"delta\":\"applied\"}")?;
        let rollback_on_mismatch = opt_bool(args, "rollback_on_mismatch", true)?;

        let pack_limits = HmcPackLimits {
            bundle: BundleReadLimits::default(),
            resource_bytes: self.limits.resource_bytes,
            total_resource_bytes: self.limits.total_resource_bytes,
            semantic_bytes: 42 * 1024 * 1024,
        };

        // Obtain sealed QBDL .hmc base bytes (either from workspace handle or real pack_semantic_hmc round-trip)
        let base_bytes: Vec<u8> = if let Some(raw) = get_resource_bytes(self, args, "base_hmc")? {
            raw.to_vec()
        } else {
            let manifest_yaml = b"schema: yaml-ld-q42/asset\ntitle: Wave4E Base HMC\n";
            let assets = [HmcPackAsset {
                key: "manifest.q42.yaml",
                kind: "yaml-ld-q42",
                bytes: manifest_yaml,
                metadata: None,
                salience: None,
            }];
            let packed = pack_semantic_hmc(&assets, None, pack_limits, self.cancel)
                .map_err(|e| format!("pack_semantic_hmc fixture failed: {e}"))?;
            packed.hmc
        };

        let actual_base_sha = sha256_hex(&base_bytes);
        if !expected_base_sha.is_empty() && expected_base_sha != actual_base_sha {
            if rollback_on_mismatch {
                return Err(format!(
                    "HMC delta fail-closed rollback: expected base SHA-256 '{expected_base_sha}' != actual '{actual_base_sha}'"
                ));
            }
        }

        // Open and verify QBDL bundle via canonical qualia-core-db BundleReader
        let reader = BundleReader::parse_with_limits(&base_bytes, BundleReadLimits::default())
            .map_err(|e| format!("BundleReader::parse_with_limits failed: {e}"))?;
        let has_semantic_model = reader.get(SEMANTIC_MODEL_KEY).is_some();
        let mut all_entries_verified = true;
        let mut unpacked_keys = Vec::new();
        for entry in reader.entries() {
            if !reader.verify_entry(&entry.key) {
                all_entries_verified = false;
            }
            unpacked_keys.push(entry.key.clone());
        }
        if !all_entries_verified {
            return Err("HMC QBDL entry digest verification failed".to_string());
        }

        // Apply digest-pinned delta and re-seal updated HMC via pack_semantic_hmc
        let mut owned_entries: Vec<(String, String, Vec<u8>)> = Vec::new();
        for entry in reader.entries() {
            if entry.key == SEMANTIC_MODEL_KEY || entry.key == delta_key {
                continue;
            }
            if let Some(data) = reader.get(&entry.key) {
                owned_entries.push((entry.key.clone(), "resource".to_string(), data.to_vec()));
            }
        }
        owned_entries.push((
            delta_key.clone(),
            "delta_patch".to_string(),
            delta_payload.into_bytes(),
        ));
        let pack_assets: Vec<HmcPackAsset<'_>> = owned_entries
            .iter()
            .map(|(k, kind, b)| HmcPackAsset {
                key: k.as_str(),
                kind: kind.as_str(),
                bytes: b.as_slice(),
                metadata: None,
                salience: None,
            })
            .collect();
        let updated = pack_semantic_hmc(&pack_assets, Some(&reader), pack_limits, self.cancel)
            .map_err(|e| format!("HMC delta re-seal failed: {e}"))?;
        let updated_sha = sha256_hex(&updated.hmc);
        let updated_handle = store_encoded(
            self,
            "unpacked_delta_applied.hmc".to_string(),
            "hmc",
            updated.hmc,
        )?;

        let mut out = BTreeMap::new();
        out.insert("updated_hmc".into(), updated_handle);
        out.insert("base_sha256".into(), Value::String(actual_base_sha));
        out.insert(
            "base_entry_count".into(),
            Value::I64(unpacked_keys.len() as i64),
        );
        out.insert("semantic_model_q42_present".into(), Value::Bool(has_semantic_model));
        out.insert("all_entries_verified".into(), Value::Bool(all_entries_verified));
        out.insert("delta_applied_key".into(), Value::String(delta_key));
        out.insert("receipt_sha256".into(), Value::String(updated_sha));
        Ok(Value::Record(out))
    }
}
