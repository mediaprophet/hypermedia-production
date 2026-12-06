//! Wave 4B adapters wiring all 17 remaining unwired domain crates and modules
//! (#476–#492): Ogg/Opus/AAC, H.264/DNxHR, MPEG-TS/Matroska, EDL/FCPXML/OTIO/CEA,
//! Fiduciary RevRec/Depreciation/Consolidation, Office FlowDoc/XLSX, XCF/ORA/Affinity,
//! ADS-B/AIS/FileGDB/MIF/MVT/PMTiles, PDF AcroForm/XFDF/PAdES, Academic TeX/Bib,
//! Presentation Deck Morph/Timeline, PDC DAW/VBAP/AIFF, RF CSI DensePose/Fall,
//! 32f Spatial Operators, Vector Gesture/ShapeBuilder/Mosaic, Vector GPU/Hybrid Profile,
//! and Capability-Gated Studio PCM/Pixel Preview.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod discourse_deck_daw_rf;
mod fiduciary_office_surface_locus;
mod media_broadcast_and_timeline;
mod raster_vector_and_preview;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use base64::Engine as _;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) fn opt_str<'a>(args: &'a Args, key: &str, default: &'a str) -> Result<&'a str, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => crate::text(v),
    }
}

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(other) => Err(format!("'{key}' must be boolean, got {other:?}")),
    }
}

pub(super) fn opt_f32(
    args: &Args,
    key: &str,
    default: f32,
    min: f32,
    max: f32,
) -> Result<f32, String> {
    let val = match args.get(key) {
        None => default,
        Some(v) => crate::num(v)? as f32,
    };
    if !val.is_finite() || val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
}

pub(super) fn opt_f64(
    args: &Args,
    key: &str,
    default: f64,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    let val = match args.get(key) {
        None => default,
        Some(v) => crate::num(v)?,
    };
    if !val.is_finite() || val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
}

pub(super) fn opt_usize(
    args: &Args,
    key: &str,
    default: usize,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let n = crate::integer(v, key)?;
            if n < min || n > max {
                return Err(format!("'{key}' ({n}) out of bounds [{min}..={max}]"));
            }
            Ok(n)
        }
    }
}

pub(super) fn opt_i64(
    args: &Args,
    key: &str,
    default: i64,
    min: i64,
    max: i64,
) -> Result<i64, String> {
    let val = match args.get(key) {
        None => default,
        Some(Value::I64(n)) => *n,
        Some(Value::F64(f)) if f.is_finite() && f.fract() == 0.0 => *f as i64,
        Some(other) => return Err(format!("'{key}' must be integer, got {other:?}")),
    };
    if val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
}

pub(super) fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.len() % 2 != 0 {
        return Err("hex string must have even length".to_string());
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    let bytes = clean.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("invalid hex byte 0x{b:02x}")),
    }
}

pub(super) fn resolve_optional_bytes(
    host: &AssetHost<'_>,
    args: &Args,
) -> Result<Option<Vec<u8>>, String> {
    if let Some(handle_val) = args.get("encoded_handle") {
        return match host.workspace.get(handle_val)? {
            Artifact::Encoded(res) => Ok(Some(res.bytes.clone())),
            _ => Err("encoded_handle does not reference an Encoded artifact".to_string()),
        };
    }
    if let Some(b64_val) = args.get("payload_base64") {
        let s = crate::text(b64_val)?;
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(s.trim())
            .map_err(|e| format!("invalid payload_base64: {e}"))?;
        return Ok(Some(decoded));
    }
    if let Some(hex_val) = args.get("payload_hex") {
        let s = crate::text(hex_val)?;
        return Ok(Some(decode_hex(s)?));
    }
    Ok(None)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub(super) fn rec(map: BTreeMap<String, Value>) -> Value {
    Value::Record(map)
}

pub(super) fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key,
            kind: kind.to_string(),
            bytes,
        }),
        host.limits,
    )
}

pub(super) fn store_audio(
    host: &mut AssetHost<'_>,
    rate: u32,
    samples: Vec<f32>,
) -> Result<Value, String> {
    host.workspace
        .insert(Artifact::Audio { rate, samples }, host.limits)
}

pub(super) fn store_rgba(
    host: &mut AssetHost<'_>,
    width: u32,
    height: u32,
    data: Vec<u8>,
) -> Result<Value, String> {
    let pixels: Vec<[u8; 4]> = data
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    host.workspace.insert(
        Artifact::Rgba(crate::graphics::Rgba {
            width,
            height,
            pixels,
        }),
        host.limits,
    )
}

pub(super) fn store_rgba16(
    host: &mut AssetHost<'_>,
    width: u32,
    height: u32,
    data: Vec<u16>,
) -> Result<Value, String> {
    let pixels: Vec<[u16; 4]> = data
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    host.workspace.insert(
        Artifact::Rgba16(crate::radiance_precision::Rgba16 {
            width,
            height,
            pixels,
            transfer: None,
        }),
        host.limits,
    )
}
