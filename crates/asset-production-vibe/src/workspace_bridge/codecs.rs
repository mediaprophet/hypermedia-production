//! Spec-compliant pure-Rust binary codecs for `workspace_bridge`:
//! - OpenEXR 2.0 (`HALF` / `RGBA16F` scanline) delegating to `svt_exr`
//! - Khronos KTX2 v2.0 with mandatory 92-byte Basic Data Format Descriptor (DFD v2)
//! - Baseline Little-Endian TIFF 6.0 uncompressed RGBA8 (`II*\0`)
//! - W3C CBOR-LD (`0xD9 0x05 0x01`) with canonical `WCTS-0002` `https://ns.civics.au/*` `@context`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::graphics::Rgba;
use crate::surface_procedural_and_bake::svt_exr::{
    decode_openexr2_rgba16f, encode_openexr2_rgba16f,
};

/// Khronos KTX2 12-byte magic identifier.
pub(crate) const KTX2_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Vulkan format IDs for KTX2 RGBA8 payloads.
pub(crate) const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;
pub(crate) const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

/// W3C CBOR-LD tag prefix (`0xD9 0x05 0x01`).
pub(crate) const CBORLD_PREFIX: [u8; 3] = [0xD9, 0x05, 0x01];

#[inline]
fn srgb_u8_to_linear_f32(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_f32_to_srgb_u8(v: f32) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Encode an `Rgba` buffer into a spec-valid OpenEXR 2.0 `HALF` (`RGBA16F`) scanline container.
pub(crate) fn wb_encode_openexr2(rgba: &Rgba, srgb_to_linear: bool) -> Result<Vec<u8>, String> {
    let pixels: Vec<[f32; 4]> = rgba
        .pixels
        .iter()
        .map(|&[r, g, b, a]| {
            if srgb_to_linear {
                [
                    srgb_u8_to_linear_f32(r),
                    srgb_u8_to_linear_f32(g),
                    srgb_u8_to_linear_f32(b),
                    a as f32 / 255.0,
                ]
            } else {
                [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
            }
        })
        .collect();
    encode_openexr2_rgba16f(rgba.width, rgba.height, &pixels)
}

/// Decode a spec-valid OpenEXR 2.0 `HALF` (`RGBA16F`) scanline container back into `Rgba`.
pub(crate) fn wb_decode_openexr2(bytes: &[u8], linear_to_srgb: bool) -> Result<Rgba, String> {
    let img = decode_openexr2_rgba16f(bytes)?;
    let pixels = img
        .pixels
        .iter()
        .map(|&[r, g, b, a]| {
            if linear_to_srgb {
                [
                    linear_f32_to_srgb_u8(r),
                    linear_f32_to_srgb_u8(g),
                    linear_f32_to_srgb_u8(b),
                    (a.clamp(0.0, 1.0) * 255.0).round() as u8,
                ]
            } else {
                [
                    (r.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (g.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (b.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (a.clamp(0.0, 1.0) * 255.0).round() as u8,
                ]
            }
        })
        .collect();
    Ok(Rgba {
        width: img.width,
        height: img.height,
        pixels,
    })
}

/// Build a Khronos Basic Data Format Descriptor (v2, 92 bytes) for RGBA8 UNORM or sRGB.
fn build_ktx2_rgba8_dfd(srgb: bool) -> Vec<u8> {
    let mut dfd = Vec::with_capacity(92);
    dfd.extend_from_slice(&92u32.to_le_bytes()); // dfdTotalSize
    dfd.extend_from_slice(&0u16.to_le_bytes()); // vendorId
    dfd.extend_from_slice(&0u16.to_le_bytes()); // descriptorType (BASICFORMAT)
    dfd.extend_from_slice(&2u16.to_le_bytes()); // versionNumber = 2
    dfd.extend_from_slice(&88u16.to_le_bytes()); // descriptorBlockSize
    let transfer = if srgb { 2u8 } else { 1u8 }; // SRGB=2, LINEAR=1
    dfd.extend_from_slice(&[1, 1, transfer, 0]); // colorModel=RGBSDA, primaries=BT709
    dfd.extend_from_slice(&[0, 0, 0, 0]); // texelBlockDimension (1x1x1x1 stored - 1)
    dfd.extend_from_slice(&[4, 0, 0, 0, 0, 0, 0, 0]); // bytesPlane[0]=4
    for ch in 0u8..4 {
        let bit_offset = u16::from(ch) * 8;
        let channel_id = if ch == 3 { 15u8 } else { ch }; // R=0, G=1, B=2, A=15
        dfd.extend_from_slice(&bit_offset.to_le_bytes());
        dfd.push(7); // bitLength - 1 (8 bits)
        dfd.push(channel_id);
        dfd.extend_from_slice(&[0, 0, 0, 0]); // samplePosition
        dfd.extend_from_slice(&0u32.to_le_bytes()); // sampleLower
        dfd.extend_from_slice(&255u32.to_le_bytes()); // sampleUpper
    }
    debug_assert_eq!(dfd.len(), 92);
    dfd
}

/// Encode an `Rgba` buffer into a spec-compliant Khronos KTX2 v2.0 container with valid 92B DFD.
pub(crate) fn wb_encode_ktx2_spec(rgba: &Rgba, srgb: bool) -> Vec<u8> {
    let flat = super::wb_rgba_to_bytes(rgba);
    let dfd = build_ktx2_rgba8_dfd(srgb);
    let header_and_index = 80usize + 24usize;
    let dfd_offset = header_and_index as u32;
    let dfd_len = dfd.len() as u32;
    let data_offset = ((header_and_index + dfd.len()) + 15) & !15;
    let vk_format = if srgb {
        VK_FORMAT_R8G8B8A8_SRGB
    } else {
        VK_FORMAT_R8G8B8A8_UNORM
    };

    let mut out = Vec::with_capacity(data_offset + flat.len());
    out.extend_from_slice(&KTX2_MAGIC);
    out.extend_from_slice(&vk_format.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes()); // typeSize
    out.extend_from_slice(&rgba.width.to_le_bytes());
    out.extend_from_slice(&rgba.height.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // pixelDepth
    out.extend_from_slice(&0u32.to_le_bytes()); // layerCount
    out.extend_from_slice(&1u32.to_le_bytes()); // faceCount
    out.extend_from_slice(&1u32.to_le_bytes()); // levelCount
    out.extend_from_slice(&0u32.to_le_bytes()); // supercompressionScheme
    out.extend_from_slice(&dfd_offset.to_le_bytes());
    out.extend_from_slice(&dfd_len.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // kvdByteOffset
    out.extend_from_slice(&0u32.to_le_bytes()); // kvdByteLength
    out.extend_from_slice(&0u64.to_le_bytes()); // sgdByteOffset
    out.extend_from_slice(&0u64.to_le_bytes()); // sgdByteLength
    debug_assert_eq!(out.len(), 80);
    // Level 0 index
    out.extend_from_slice(&(data_offset as u64).to_le_bytes());
    out.extend_from_slice(&(flat.len() as u64).to_le_bytes());
    out.extend_from_slice(&(flat.len() as u64).to_le_bytes());
    out.extend_from_slice(&dfd);
    while out.len() < data_offset {
        out.push(0);
    }
    out.extend_from_slice(&flat);
    out
}

/// Fail-closed decoder for uncompressed RGBA8 Khronos KTX2 v2.0 containers (validates DFD).
pub(crate) fn wb_decode_ktx2_rgba(bytes: &[u8]) -> Result<Rgba, String> {
    if bytes.len() < 104 || bytes[..12] != KTX2_MAGIC {
        return Err("Invalid KTX2 v2.0 magic header".into());
    }
    let u32_at = |off: usize| -> u32 { u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) };
    let u64_at = |off: usize| -> u64 { u64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()) };
    let vk_format = u32_at(12);
    if !matches!(vk_format, VK_FORMAT_R8G8B8A8_UNORM | VK_FORMAT_R8G8B8A8_SRGB) {
        return Err(format!("Unsupported KTX2 vkFormat {vk_format} (expected RGBA8 UNORM/sRGB)"));
    }
    let width = u32_at(20);
    let height = u32_at(24);
    let level_count = u32_at(40);
    let supercomp = u32_at(44);
    let dfd_off = u32_at(48) as usize;
    let dfd_len = u32_at(52) as usize;
    if width == 0 || height == 0 || level_count == 0 || supercomp != 0 {
        return Err("KTX2 must have positive dimensions, >=1 level, and no supercompression".into());
    }
    if dfd_len < 44 || dfd_off.checked_add(dfd_len).is_none_or(|e| e > bytes.len()) {
        return Err("KTX2 missing or truncated Basic Data Format Descriptor (DFD)".into());
    }
    let lvl_off = u64_at(80) as usize;
    let lvl_len = u64_at(88) as usize;
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or("KTX2 pixel extent overflow")?;
    if lvl_len != expected || lvl_off.checked_add(lvl_len).is_none_or(|e| e > bytes.len()) {
        return Err("KTX2 level 0 payload bounds mismatch".into());
    }
    Ok(super::wb_bytes_to_rgba(width, height, &bytes[lvl_off..lvl_off + lvl_len]))
}

fn push_tiff_entry(out: &mut Vec<u8>, tag: u16, field_type: u16, count: u32, val_or_off: u32) {
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&field_type.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&val_or_off.to_le_bytes());
}

/// Encode an `Rgba` buffer into a baseline little-endian uncompressed TIFF 6.0 RGBA8 file (`II*\0`).
pub(crate) fn wb_encode_tiff_rgba(rgba: &Rgba) -> Vec<u8> {
    let flat = super::wb_rgba_to_bytes(rgba);
    // Layout: 8-byte header | IFD (2 + 11*12 + 4 = 138B) | BitsPerSample (8B) | pixels
    let ifd_offset = 8u32;
    let tag_count = 11u16;
    let bps_offset = ifd_offset + 2 + u32::from(tag_count) * 12 + 4;
    let strip_offset = bps_offset + 8;
    let strip_bytes = flat.len() as u32;

    let mut out = Vec::with_capacity(strip_offset as usize + flat.len());
    out.extend_from_slice(b"II");
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&ifd_offset.to_le_bytes());
    out.extend_from_slice(&tag_count.to_le_bytes());
    // Tags strictly ascending per TIFF 6.0 §2
    push_tiff_entry(&mut out, 256, 4, 1, rgba.width); // ImageWidth (LONG)
    push_tiff_entry(&mut out, 257, 4, 1, rgba.height); // ImageLength (LONG)
    push_tiff_entry(&mut out, 258, 3, 4, bps_offset); // BitsPerSample (4x SHORT)
    push_tiff_entry(&mut out, 259, 3, 1, 1); // Compression = None
    push_tiff_entry(&mut out, 262, 3, 1, 2); // PhotometricInterpretation = RGB
    push_tiff_entry(&mut out, 273, 4, 1, strip_offset); // StripOffsets
    push_tiff_entry(&mut out, 277, 3, 1, 4); // SamplesPerPixel = 4
    push_tiff_entry(&mut out, 278, 4, 1, rgba.height); // RowsPerStrip
    push_tiff_entry(&mut out, 279, 4, 1, strip_bytes); // StripByteCounts
    push_tiff_entry(&mut out, 284, 3, 1, 1); // PlanarConfiguration = Chunky
    push_tiff_entry(&mut out, 338, 3, 1, 2); // ExtraSamples = Unassociated alpha
    out.extend_from_slice(&0u32.to_le_bytes()); // next IFD = 0
    for _ in 0..4 {
        out.extend_from_slice(&8u16.to_le_bytes());
    }
    out.extend_from_slice(&flat);
    out
}

/// Decode a baseline little-endian uncompressed RGBA8 TIFF 6.0 image.
pub(crate) fn wb_decode_tiff_rgba(bytes: &[u8]) -> Result<Rgba, String> {
    if bytes.len() < 16 || &bytes[0..2] != b"II" {
        return Err("TIFF decoder expects little-endian 'II' magic".into());
    }
    let u16_at = |off: usize| -> Result<u16, String> {
        bytes
            .get(off..off + 2)
            .map(|s| u16::from_le_bytes([s[0], s[1]]))
            .ok_or_else(|| "Truncated TIFF u16".into())
    };
    let u32_at = |off: usize| -> Result<u32, String> {
        bytes
            .get(off..off + 4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
            .ok_or_else(|| "Truncated TIFF u32".into())
    };
    if u16_at(2)? != 42 {
        return Err("Invalid TIFF magic version (expected 42)".into());
    }
    let ifd = u32_at(4)? as usize;
    let count = usize::from(u16_at(ifd)?);
    let mut width = 0u32;
    let mut height = 0u32;
    let mut compression = 0u32;
    let mut samples = 0u32;
    let mut strip_off = 0usize;
    let mut strip_len = 0usize;
    for i in 0..count {
        let base = ifd + 2 + i * 12;
        let tag = u16_at(base)?;
        let ftype = u16_at(base + 2)?;
        let val = if ftype == 3 {
            u32::from(u16_at(base + 8)?)
        } else {
            u32_at(base + 8)?
        };
        match tag {
            256 => width = val,
            257 => height = val,
            259 => compression = val,
            273 => strip_off = val as usize,
            277 => samples = val,
            279 => strip_len = val as usize,
            _ => {}
        }
    }
    if width == 0 || height == 0 || compression != 1 || samples != 4 {
        return Err("TIFF must be uncompressed RGBA8 (compression=1, samples=4)".into());
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or("TIFF extent overflow")?;
    if strip_len != expected || strip_off.checked_add(strip_len).is_none_or(|e| e > bytes.len()) {
        return Err("TIFF strip bounds mismatch".into());
    }
    Ok(super::wb_bytes_to_rgba(width, height, &bytes[strip_off..strip_off + strip_len]))
}

/// Canonical `WCTS-0002` `https://ns.civics.au/*` `@context` JSON object for CBOR-LD envelopes.
pub(crate) fn canonical_wcts_cborld_context() -> serde_json::Value {
    serde_json::json!({
        "q42": "https://ns.civics.au/qualiadb/core#",
        "qrel": "https://ns.civics.au/qualiadb/relations#",
        "qprov": "https://ns.civics.au/qualiadb/provenance#",
        "hm": "https://ns.civics.au/hypermedia/v1#",
        "dct": "http://purl.org/dc/terms/",
        "prov": "http://www.w3.org/ns/prov#"
    })
}

/// Normalize legacy `https://qualiadb.org/*` subject IRIs to canonical `WCTS-0002` `https://ns.civics.au/*`.
pub(crate) fn normalize_civics_iri(iri: &str) -> (String, bool) {
    if let Some(rest) = iri.strip_prefix("https://qualiadb.org/entity/vol2/") {
        (format!("https://ns.civics.au/hypermedia/entity/{rest}"), true)
    } else if let Some(rest) = iri.strip_prefix("https://qualiadb.org/ontology/hypermedia/") {
        (format!("https://ns.civics.au/hypermedia/ontology/{rest}"), true)
    } else if let Some(rest) = iri.strip_prefix("https://qualiadb.org/") {
        (format!("https://ns.civics.au/qualiadb/{rest}"), true)
    } else {
        (iri.to_string(), false)
    }
}

/// Decode and validate a W3C CBOR-LD (`0xD9 0x05 0x01`) binary payload.
pub(crate) fn wb_decode_cborld(bytes: &[u8]) -> Result<serde_json::Value, String> {
    if bytes.len() < 4 || bytes[..3] != CBORLD_PREFIX {
        return Err("Invalid W3C CBOR-LD tag prefix (expected 0xD9 0x05 0x01)".into());
    }
    let val: serde_json::Value = ciborium::from_reader(&bytes[3..])
        .map_err(|e| format!("CBOR-LD decode failed: {e}"))?;
    let Some(obj) = val.as_object() else {
        return Err("CBOR-LD root value must be a map/object".into());
    };
    if !obj.contains_key("@context") || !obj.contains_key("@id") {
        return Err("CBOR-LD envelope missing required @context or @id".into());
    }
    Ok(val)
}
