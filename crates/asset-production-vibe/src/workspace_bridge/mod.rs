//! WP-50..WP-82 Shared Binary Workspace Handle, In-Repo Engine & Holographic 10D v2 Bridge.
//!
//! Pure-Rust (`#![forbid(unsafe_code)]`) helpers on `AssetHost` so every morphism
//! across Waves 1–4 (`WP-52`–`WP-82`) ingests optional caller workspace handles
//! (`Rgba`, `Mesh`, `Profile`, `Audio`, `Encoded`) and emits real typed binary
//! artifacts alongside deterministic SHA-256 receipts, Holographic 10D v2 (`HOLO 0x0306`),
//! and W3C CBOR-LD (`0xD9 0x05 0x01`) `.q42` payloads.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

pub(crate) mod audio_media;
pub(crate) mod codecs;
pub(crate) mod imaging;
pub(crate) mod manifold;
pub(crate) mod scientific;
pub(crate) mod vector;

use crate::{graphics::Rgba, Args, Artifact, AssetHost, Resource};
use qualia_core_db::render::{
    assets::Mesh,
    compile_10d::{compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2},
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

/// Compute lowercase hex SHA-256 digest of a byte slice.
pub(crate) fn wb_sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Convert `Rgba` (`Vec<[u8; 4]>`) to flat RGBA8 byte slice for `raster-spatial-operators`.
pub(crate) fn wb_rgba_to_bytes(rgba: &Rgba) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.pixels.len() * 4);
    for px in &rgba.pixels {
        out.extend_from_slice(px);
    }
    out
}

/// Convert flat RGBA8 bytes back into `Rgba`.
pub(crate) fn wb_bytes_to_rgba(width: u32, height: u32, bytes: &[u8]) -> Rgba {
    let n = (width as usize).saturating_mul(height as usize);
    let mut pixels = Vec::with_capacity(n);
    for chunk in bytes.chunks_exact(4).take(n) {
        pixels.push([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    while pixels.len() < n {
        pixels.push([0, 0, 0, 255]);
    }
    Rgba {
        width,
        height,
        pixels,
    }
}

/// Build a closed watertight axis-aligned box `Mesh` with outward CCW winding.
pub(crate) fn wb_box_mesh(hx: f32, hy: f32, hz: f32) -> Mesh {
    let hx = hx.abs().max(1e-4);
    let hy = hy.abs().max(1e-4);
    let hz = hz.abs().max(1e-4);
    let positions = vec![
        [-hx, -hy, -hz],
        [hx, -hy, -hz],
        [hx, hy, -hz],
        [-hx, hy, -hz],
        [-hx, -hy, hz],
        [hx, -hy, hz],
        [hx, hy, hz],
        [-hx, hy, hz],
    ];
    let triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [2, 3, 7],
        [2, 7, 6],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
    ];
    Mesh {
        positions,
        triangles,
        min: [-hx, -hy, -hz],
        max: [hx, hy, hz],
    }
}

/// Compute exact signed volume and surface area of a triangle `Mesh`.
pub(crate) fn wb_mesh_metrics(mesh: &Mesh) -> (f64, f64) {
    let mut vol6 = 0.0_f64;
    let mut area2 = 0.0_f64;
    for &[i0, i1, i2] in &mesh.triangles {
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            mesh.positions.get(i0 as usize),
            mesh.positions.get(i1 as usize),
            mesh.positions.get(i2 as usize),
        ) else {
            continue;
        };
        let a = [p0[0] as f64, p0[1] as f64, p0[2] as f64];
        let b = [p1[0] as f64, p1[1] as f64, p1[2] as f64];
        let c = [p2[0] as f64, p2[1] as f64, p2[2] as f64];
        let cx = b[1] * c[2] - b[2] * c[1];
        let cy = b[2] * c[0] - b[0] * c[2];
        let cz = b[0] * c[1] - b[1] * c[0];
        vol6 += a[0] * cx + a[1] * cy + a[2] * cz;
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let nx = e1[1] * e2[2] - e1[2] * e2[1];
        let ny = e1[2] * e2[0] - e1[0] * e2[2];
        let nz = e1[0] * e2[1] - e1[1] * e2[0];
        area2 += (nx * nx + ny * ny + nz * nz).sqrt();
    }
    ((vol6 / 6.0).abs(), 0.5 * area2)
}

/// Recompute tight AABB bounds for a modified `Mesh`.
pub(crate) fn wb_recompute_bounds(mesh: &mut Mesh) {
    if mesh.positions.is_empty() {
        mesh.min = [0.0; 3];
        mesh.max = [0.0; 3];
        return;
    }
    let mut mn = [f32::INFINITY; 3];
    let mut mx = [f32::NEG_INFINITY; 3];
    for p in &mesh.positions {
        for k in 0..3 {
            if p[k] < mn[k] {
                mn[k] = p[k];
            }
            if p[k] > mx[k] {
                mx[k] = p[k];
            }
        }
    }
    mesh.min = mn;
    mesh.max = mx;
}

/// Seal a `Mesh` into a Holographic 10D v2 (`HOLO 0x0306`) `.10d` container.
pub(crate) fn wb_seal_mesh_10d(
    mesh: &Mesh,
    entity_iri: &str,
    entity_count: u64,
    layer_id: f32,
) -> Result<Vec<u8>, String> {
    let base = compile_mesh_to_10d(mesh).map_err(|e| format!("10D compile failed: {e:?}"))?;
    let [cx, cy, cz] = mesh.centroid();
    upgrade_legacy_10d_to_holographic_v2(
        &base,
        entity_iri,
        entity_count.max(1),
        [0.0, layer_id, 1.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("HOLO 0x0306 upgrade failed: {e:?}"))
}

/// Encode deterministic W3C CBOR-LD (`0xD9 0x05 0x01` tag prefix + CBOR body) bytes
/// using canonical `WCTS-0002` `https://ns.civics.au/*` context.
pub(crate) fn wb_encode_cborld(
    subject_iri: &str,
    entries: &[(&str, serde_json::Value)],
) -> Result<Vec<u8>, String> {
    let (canonical_subj, rewritten) = codecs::normalize_civics_iri(subject_iri);
    let mut map = serde_json::Map::new();
    map.insert("@id".into(), serde_json::Value::String(canonical_subj));
    map.insert("@context".into(), codecs::canonical_wcts_cborld_context());
    let has_type = entries.iter().any(|(k, _)| *k == "@type");
    if !has_type {
        map.insert(
            "@type".into(),
            serde_json::Value::String("hm:MorphismTelemetryEnvelope".into()),
        );
    }
    if rewritten {
        map.insert(
            "dct:identifier".into(),
            serde_json::Value::String(subject_iri.to_string()),
        );
    }
    for (k, v) in entries {
        if *k == "owl:sameAs" || *k == "owl:Thing" {
            return Err(format!("CBOR-LD envelope rejects prohibited term '{k}'"));
        }
        map.insert((*k).to_string(), v.clone());
    }
    let mut bytes = codecs::CBORLD_PREFIX.to_vec();
    ciborium::into_writer(&serde_json::Value::Object(map), &mut bytes)
        .map_err(|e| format!("CBOR-LD encode failed: {e}"))?;
    Ok(bytes)
}

impl AssetHost<'_> {
    /// Admit a binary encoded resource and return `(handle, sha256_hex)`.
    pub(crate) fn wb_store_binary(
        &mut self,
        prefix: &str,
        ext: &str,
        kind: &str,
        bytes: Vec<u8>,
    ) -> Result<(Value, String), String> {
        let digest = wb_sha256_hex(&bytes);
        let key = format!("{prefix}_{}.{ext}", &digest[..12]);
        let handle = self.workspace.insert(
            Artifact::Encoded(Resource {
                key,
                kind: kind.to_string(),
                bytes,
            }),
            self.limits,
        )?;
        Ok((handle, digest))
    }

    /// Ingest an optional `Artifact::Rgba` (or `Image`/`Rgba16`) handle at full resolution,
    /// or synthesize a calibrated deterministic `Rgba` buffer bounded by `self.limits.resource_bytes`.
    pub(crate) fn wb_rgba_or_synth(
        &self,
        args: &Args,
        key: &str,
        default_w: u32,
        default_h: u32,
    ) -> Result<Rgba, String> {
        if let Some(val) = args.get(key) {
            return match self.workspace.get(val)? {
                Artifact::Rgba(rgba) => Ok(rgba.clone()),
                Artifact::Image(r) => {
                    let pixels = r
                        .rgb
                        .chunks_exact(3)
                        .map(|c| [c[0], c[1], c[2], 255])
                        .collect();
                    Ok(Rgba {
                        width: r.width,
                        height: r.height,
                        pixels,
                    })
                }
                Artifact::Rgba16(r16) => {
                    let pixels = r16
                        .pixels
                        .iter()
                        .map(|p| {
                            [
                                (p[0] >> 8) as u8,
                                (p[1] >> 8) as u8,
                                (p[2] >> 8) as u8,
                                (p[3] >> 8) as u8,
                            ]
                        })
                        .collect();
                    Ok(Rgba {
                        width: r16.width,
                        height: r16.height,
                        pixels,
                    })
                }
                _ => Err(format!("argument '{key}' must be an rgba/image handle")),
            };
        }
        let max_px = (self.limits.resource_bytes / 4).max(16);
        let w = default_w.clamp(2, 8_192);
        let h = default_h.clamp(2, 8_192);
        if (w as usize).saturating_mul(h as usize) > max_px {
            return Err("Requested synthetic RGBA dimensions exceed resource_bytes limit".into());
        }
        let mut pixels = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let r = ((x * 255) / (w - 1).max(1)) as u8;
                let g = ((y * 255) / (h - 1).max(1)) as u8;
                let b = (((x + y) * 127) / (w + h - 2).max(1)) as u8;
                pixels.push([r, g, b, 255]);
            }
        }
        Ok(Rgba {
            width: w,
            height: h,
            pixels,
        })
    }

    /// Store an `Rgba` pixel buffer into the workspace and return `(handle, sha256_hex)`.
    pub(crate) fn wb_commit_rgba(&mut self, rgba: Rgba) -> Result<(Value, String), String> {
        let mut raw = Vec::with_capacity(8 + rgba.pixels.len() * 4);
        raw.extend_from_slice(&rgba.width.to_le_bytes());
        raw.extend_from_slice(&rgba.height.to_le_bytes());
        for px in &rgba.pixels {
            raw.extend_from_slice(px);
        }
        let digest = wb_sha256_hex(&raw);
        let handle = self.store_rgba(rgba.width, rgba.height, rgba.pixels)?;
        Ok((handle, digest))
    }

    /// Ingest an optional `Artifact::Mesh` handle or synthesize a closed box manifold.
    pub(crate) fn wb_mesh_or_synth(
        &self,
        args: &Args,
        key: &str,
        hx: f32,
        hy: f32,
        hz: f32,
    ) -> Result<Mesh, String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Mesh(m) => return Ok(m.clone()),
                _ => return Err(format!("argument '{key}' must be a mesh handle")),
            }
        }
        Ok(wb_box_mesh(hx, hy, hz))
    }

    /// Store a `Mesh` AND its sealed Holographic 10D v2 (`HOLO 0x0306`) `.10d` container into the workspace.
    pub(crate) fn wb_commit_mesh_and_10d(
        &mut self,
        mesh: Mesh,
        entity_iri: &str,
        prefix: &str,
        layer_id: f32,
    ) -> Result<(Value, Value, String), String> {
        let bytes_10d = wb_seal_mesh_10d(&mesh, entity_iri, mesh.triangles.len() as u64, layer_id)?;
        let (handle_10d, digest) = self.wb_store_binary(prefix, "10d", "10d", bytes_10d)?;
        let handle_mesh = self.workspace.insert(Artifact::Mesh(mesh), self.limits)?;
        Ok((handle_mesh, handle_10d, digest))
    }

    /// Ingest an optional `Artifact::Profile` (`Locus2D`) handle or synthesize a closed CCW polygon.
    pub(crate) fn wb_profile_or_synth(
        &self,
        args: &Args,
        key: &str,
        rx: f64,
        ry: f64,
        sides: usize,
    ) -> Result<Vec<[f64; 2]>, String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Profile(p) => return Ok(p.clone()),
                _ => return Err(format!("argument '{key}' must be a 2D profile handle")),
            }
        }
        let n = sides.clamp(3, 128);
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let theta = 2.0 * PI * (i as f64) / (n as f64);
            pts.push([rx * theta.cos(), ry * theta.sin()]);
        }
        Ok(pts)
    }

    /// Store a 2D `Locus2D` profile into the workspace and return `(handle, sha256_hex)`.
    pub(crate) fn wb_commit_profile(&mut self, pts: Vec<[f64; 2]>) -> Result<(Value, String), String> {
        let mut raw = Vec::with_capacity(pts.len() * 16);
        for [x, y] in &pts {
            raw.extend_from_slice(&x.to_le_bytes());
            raw.extend_from_slice(&y.to_le_bytes());
        }
        let digest = wb_sha256_hex(&raw);
        let handle = self.workspace.insert(Artifact::Profile(pts), self.limits)?;
        Ok((handle, digest))
    }

    /// Ingest an optional `Artifact::Audio` handle or synthesize a deterministic mono f32 sine buffer.
    pub(crate) fn wb_audio_or_synth(
        &self,
        args: &Args,
        key: &str,
        default_rate: u32,
        default_frames: usize,
        freq_hz: f64,
    ) -> Result<(u32, Vec<f32>), String> {
        if let Some(val) = args.get(key) {
            match self.workspace.get(val)? {
                Artifact::Audio { rate, samples } => return Ok((*rate, samples.clone())),
                _ => return Err(format!("argument '{key}' must be an audio handle")),
            }
        }
        let rate = default_rate.clamp(8_000, 192_000);
        let max_frames = (self.limits.resource_bytes / 4).clamp(64, 1_920_000);
        let n = default_frames.clamp(64, max_frames);
        let mut samples = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f64 / rate as f64;
            samples.push((0.5 * (2.0 * PI * freq_hz * t).sin()) as f32);
        }
        Ok((rate, samples))
    }

    /// Store an `Artifact::Audio` buffer into the workspace and return `(handle, sha256_hex)`.
    pub(crate) fn wb_commit_audio(
        &mut self,
        rate: u32,
        samples: Vec<f32>,
    ) -> Result<(Value, String), String> {
        let mut raw = Vec::with_capacity(4 + samples.len() * 4);
        raw.extend_from_slice(&rate.to_le_bytes());
        for s in &samples {
            raw.extend_from_slice(&s.to_le_bytes());
        }
        let digest = wb_sha256_hex(&raw);
        let handle = self
            .workspace
            .insert(Artifact::Audio { rate, samples }, self.limits)?;
        Ok((handle, digest))
    }

    /// Store a W3C CBOR-LD (`0xD9 0x05 0x01`) `.q42` payload and return `(handle, sha256_hex)`.
    pub(crate) fn wb_commit_cborld_q42(
        &mut self,
        prefix: &str,
        subject_iri: &str,
        entries: &[(&str, serde_json::Value)],
    ) -> Result<(Value, String), String> {
        let bytes = wb_encode_cborld(subject_iri, entries)?;
        self.wb_store_binary(prefix, "cborld", "cborld", bytes)
    }

    /// Attach standard `result_handle` + `receipt_sha256` from a binary handle into a record.
    pub(crate) fn wb_finish_record(
        mut out: BTreeMap<String, Value>,
        primary_handle: Value,
        digest: String,
    ) -> Result<Value, String> {
        out.insert("result_handle".into(), primary_handle);
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}
