//! Holographic 10D v2 (`.10d`) & M64 v3 (`GRM3`) Checked Container Inspection & Editing.
//! Parses the 64-byte `.10d` header, 24-byte section descriptor table, and `MID2` (`SectionType = 15`)
//! `TypedFieldRecord` array directly from validated section payloads without whole-file substring
//! scans, alongside the millimetre-exact M64 v3 terrain brush guard (`0.0005 m`).

use serde::{Deserialize, Serialize};

pub const CONTAINER_10D_MAGIC: [u8; 4] = *b"10d\0";
pub const CONTAINER_10D_HEADER_BYTES: usize = 64;
pub const SECTION_DESCRIPTOR_BYTES: usize = 24;
pub const SECTION_TYPE_FIELD_SIDECAR: u32 = 8;
pub const SECTION_TYPE_MANIFOLD_IDENTITY_V2: u32 = 15;
pub const SECTION_TYPE_SKELETAL_ANIMATION: u32 = 16;
pub const SECTION_TYPE_SIGNED_DISTANCE_BRICK: u32 = 24;
pub const FIELD_KIND_ARCHETYPE_REF: u16 = 0x0301;
pub const FIELD_KIND_INSTANCE_BATCH: u16 = 0x0303;
pub const FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE: u16 = 0x0306;
pub const FIELD_KIND_SIGNED_DISTANCE_BRICK: u16 = 0x0307;

const MID2_MAGIC: [u8; 4] = *b"MID2";
const MID2_VERSION: u16 = 2;
const MID2_HEADER_BYTES: usize = 112;
const MID2_FIELD_RECORD_BYTES: usize = 48;
const MID2_MAX_FIELDS: usize = 256;

/// Budget for checked `.10d` v2 inspection and in-place `MAT4` editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holographic10dEditLimits {
    pub max_file_bytes: usize,
    pub max_sections: usize,
    pub max_vertices: usize,
    pub max_materials: usize,
    pub max_ranges: usize,
}

impl Default for Holographic10dEditLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 128 * 1024 * 1024, // Matches production16 128 MiB per .10d ring
            max_sections: 32,
            max_vertices: 2_000_000,
            max_materials: 256,
            max_ranges: 1024,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionSpan10d {
    pub section_type: u32,
    pub byte_offset: u64,
    pub byte_length: u64,
    pub crc32c: u32,
}

/// Summary of an inspected `.10d` v2 container, including `HOLO 0x0306` presence and section layout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Holographic10dInspection {
    pub version: u16,
    pub flags: u16,
    pub section_count: u32,
    pub has_holo_0x0306: bool,
    pub has_sdfb_0x0302: bool,
    pub has_skl2_0x0304: bool,
    pub has_aref_inst: bool,
    pub sections: Vec<SectionSpan10d>,
}

#[inline]
fn read_u16_le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
fn read_u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
#[inline]
fn read_u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7]])
}

fn scan_mid2_fields(
    bytes: &[u8],
    payload: &[u8],
    sections: &[SectionSpan10d],
    has_holo: &mut bool,
    has_sdfb: &mut bool,
    has_aref_inst: &mut bool,
) -> Result<(), String> {
    if payload.len() < MID2_HEADER_BYTES || payload[0..4] != MID2_MAGIC {
        return Err("Invalid MID2 section header or magic".into());
    }
    if read_u16_le(payload, 4) != MID2_VERSION || read_u16_le(payload, 6) as usize != MID2_HEADER_BYTES {
        return Err("Unsupported MID2 version or header size".into());
    }
    let declared_len = read_u32_le(payload, 8) as usize;
    let field_count = read_u16_le(payload, 12) as usize;
    if field_count > MID2_MAX_FIELDS {
        return Err("MID2 field count exceeds maximum".into());
    }
    let expected_len = field_count
        .checked_mul(MID2_FIELD_RECORD_BYTES)
        .and_then(|n| n.checked_add(MID2_HEADER_BYTES))
        .ok_or("MID2 encoded length overflow")?;
    if declared_len != payload.len() || expected_len != payload.len() {
        return Err("MID2 total length does not match field table".into());
    }
    for i in 0..field_count {
        let off = MID2_HEADER_BYTES + i * MID2_FIELD_RECORD_BYTES;
        let kind = read_u16_le(payload, off + 8);
        let target_sec = read_u32_le(payload, off + 20);
        let target_off = read_u64_le(payload, off + 28);
        let target_len = read_u64_le(payload, off + 36);
        if target_sec == 0 {
            if target_off != 0 || target_len != 0 {
                return Err("MID2 empty payload reference has non-zero range".into());
            }
            continue;
        }
        let target = sections
            .iter()
            .find(|s| s.section_type == target_sec)
            .ok_or("MID2 typed field references missing section")?;
        let rel_end = target_off.checked_add(target_len).ok_or("MID2 typed field range overflow")?;
        if rel_end > target.byte_length {
            return Err("MID2 typed field byte range exceeds target section".into());
        }
        let fb = &bytes[(target.byte_offset + target_off) as usize..(target.byte_offset + rel_end) as usize];
        match kind {
            FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE if fb.starts_with(b"HOLO") => *has_holo = true,
            FIELD_KIND_SIGNED_DISTANCE_BRICK if fb.starts_with(b"SDFB") => *has_sdfb = true,
            FIELD_KIND_ARCHETYPE_REF if fb.starts_with(b"AREF") => *has_aref_inst = true,
            FIELD_KIND_INSTANCE_BATCH if fb.starts_with(b"INST") => *has_aref_inst = true,
            _ => {}
        }
    }
    Ok(())
}

/// Inspects a `.10d` v2 container strictly through validated section descriptors and `MID2` records.
pub fn inspect_holographic_10d_v2(
    bytes: &[u8],
    limits: Holographic10dEditLimits,
) -> Result<Holographic10dInspection, String> {
    if bytes.len() < CONTAINER_10D_HEADER_BYTES || bytes.len() > limits.max_file_bytes {
        return Err("Invalid .10d container byte length".into());
    }
    if bytes[..4] != CONTAINER_10D_MAGIC {
        return Err("Invalid .10d magic (expected '10d\\0')".into());
    }
    let (version, flags) = (read_u16_le(bytes, 4), read_u16_le(bytes, 6));
    let section_table_offset = read_u32_le(bytes, 56) as usize;
    let section_count = read_u32_le(bytes, 60);
    if (section_count as usize) > limits.max_sections {
        return Err("Section count exceeds Holographic10dEditLimits".into());
    }
    if section_count > 0 && section_table_offset < CONTAINER_10D_HEADER_BYTES {
        return Err("Invalid .10d section table offset".into());
    }
    if section_count == 0 && section_table_offset != 0 {
        return Err("Inconsistent .10d section table pointer".into());
    }
    let table_end = section_table_offset
        .checked_add((section_count as usize).saturating_mul(SECTION_DESCRIPTOR_BYTES))
        .ok_or("Section table offset overflow")?;
    if section_count > 0 && bytes.len() < table_end {
        return Err("Truncated .10d section descriptor table".into());
    }

    let mut sections = Vec::with_capacity(section_count as usize);
    for i in 0..(section_count as usize) {
        let base = section_table_offset + i * SECTION_DESCRIPTOR_BYTES;
        let section_type = bytes[base] as u32;
        let byte_offset = read_u32_le(bytes, base + 4) as u64;
        let byte_length = read_u32_le(bytes, base + 8) as u64;
        let crc32c = read_u32_le(bytes, base + 20);
        let end = byte_offset.checked_add(byte_length).ok_or("Section byte span overflow")?;
        if (end as usize) > bytes.len() {
            return Err("Section byte span exceeds .10d file length".into());
        }
        sections.push(SectionSpan10d { section_type, byte_offset, byte_length, crc32c });
    }

    let (mut has_holo_0x0306, mut has_sdfb_0x0302, mut has_skl2_0x0304, mut has_aref_inst) =
        (false, false, false, false);
    for sec in &sections {
        let payload = &bytes[sec.byte_offset as usize..(sec.byte_offset + sec.byte_length) as usize];
        match sec.section_type {
            SECTION_TYPE_MANIFOLD_IDENTITY_V2 => scan_mid2_fields(
                bytes, payload, &sections, &mut has_holo_0x0306, &mut has_sdfb_0x0302, &mut has_aref_inst,
            )?,
            SECTION_TYPE_FIELD_SIDECAR => {
                has_holo_0x0306 |= payload.starts_with(b"HOLO");
                has_sdfb_0x0302 |= payload.starts_with(b"SDFB");
                has_aref_inst |= payload.starts_with(b"AREF") || payload.starts_with(b"INST");
            }
            SECTION_TYPE_SKELETAL_ANIMATION => {
                has_skl2_0x0304 |= payload.starts_with(b"SKL2") || payload.starts_with(b"SKL1");
            }
            SECTION_TYPE_SIGNED_DISTANCE_BRICK => has_sdfb_0x0302 |= payload.starts_with(b"SDFB"),
            _ => {}
        }
    }
    Ok(Holographic10dInspection {
        version, flags, section_count, has_holo_0x0306, has_sdfb_0x0302, has_skl2_0x0304, has_aref_inst, sections,
    })
}

/// Replaces a section's payload of identical length while preserving every other section byte-for-byte.
pub fn replace_10d_section_preserving_holo_v2(
    bytes: &[u8],
    section_type: u32,
    new_section_payload: &[u8],
    limits: Holographic10dEditLimits,
) -> Result<Vec<u8>, String> {
    let info = inspect_holographic_10d_v2(bytes, limits)?;
    let span = info
        .sections
        .iter()
        .find(|s| s.section_type == section_type)
        .ok_or_else(|| format!("Section type {section_type} not present in .10d"))?;
    if (span.byte_length as usize) != new_section_payload.len() {
        return Err("Replacement section payload length must match existing section span".into());
    }
    let mut out = bytes.to_vec();
    let start = span.byte_offset as usize;
    out[start..start + new_section_payload.len()].copy_from_slice(new_section_payload);
    Ok(out)
}

// ── Millimetre-Exact M64 v3 Terrain Brush Projection ────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TerrainOperation { Raise, Lower, Flatten, Smooth, Terrace }

impl TerrainOperation {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "raise" => Ok(Self::Raise),
            "lower" => Ok(Self::Lower),
            "flatten" => Ok(Self::Flatten),
            "smooth" => Ok(Self::Smooth),
            "terrace" => Ok(Self::Terrace),
            _ => Err("Unknown terrain brush operation".into()),
        }
    }
    pub const fn code(self) -> u8 {
        match self { Self::Raise => 0, Self::Lower => 1, Self::Flatten => 2, Self::Smooth => 3, Self::Terrace => 4 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TerrainFalloff { SmoothStep, Gaussian, Linear, Plateau }

impl TerrainFalloff {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "smooth_step" => Ok(Self::SmoothStep),
            "gaussian" => Ok(Self::Gaussian),
            "linear" => Ok(Self::Linear),
            "plateau" => Ok(Self::Plateau),
            _ => Err("Unknown terrain falloff".into()),
        }
    }
    pub const fn code(self) -> u8 {
        match self { Self::SmoothStep => 0, Self::Gaussian => 1, Self::Linear => 2, Self::Plateau => 3 }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainStrokeDraft {
    pub operation: TerrainOperation,
    pub falloff: TerrainFalloff,
    pub center_m: [f64; 2],
    pub radius_m: f64,
    pub strength: f64,
    #[serde(default)]
    pub target_height_m: Option<f64>,
    #[serde(default)]
    pub step_m: Option<f64>,
}

const MAX_METRE_NARROWING_ERROR_M: f64 = 0.0005;
const MAX_WEIGHT_NARROWING_ERROR: f64 = 1.0e-6;

fn finite_f32(value: f64) -> Result<f32, String> {
    let out = value as f32;
    if !value.is_finite() || !out.is_finite() {
        return Err("Terrain parameters require finite native f32 values".into());
    }
    Ok(out)
}

pub fn project_metres_f32_checked(value: f64, field: &str) -> Result<f32, String> {
    let out = finite_f32(value)?;
    let narrowed = f64::from(out);
    let error = (value - narrowed).abs();
    let (source_mm, narrowed_mm) = ((value * 1000.0).round(), (narrowed * 1000.0).round());
    if !error.is_finite() || error > MAX_METRE_NARROWING_ERROR_M
        || !source_mm.is_finite() || !narrowed_mm.is_finite() || source_mm != narrowed_mm
    {
        return Err(format!("Terrain {field} loses more than half a millimetre or changes the nearest-millimetre projection"));
    }
    Ok(out)
}

fn project_weight_f32(value: f64) -> Result<f32, String> {
    let out = finite_f32(value)?;
    if (value - f64::from(out)).abs() > MAX_WEIGHT_NARROWING_ERROR {
        return Err("Terrain dimensionless strength exceeds the admitted f32 precision tolerance".into());
    }
    Ok(out)
}

impl TerrainStrokeDraft {
    pub fn validate(&self) -> Result<(), String> {
        let radius = project_metres_f32_checked(self.radius_m, "radius")?;
        let is_delta = matches!(self.operation, TerrainOperation::Raise | TerrainOperation::Lower);
        let strength = if is_delta {
            project_metres_f32_checked(self.strength, "raise/lower strength")?
        } else {
            project_weight_f32(self.strength)?
        };
        let cx = project_metres_f32_checked(self.center_m[0], "centre X")?;
        let cy = project_metres_f32_checked(self.center_m[1], "centre Y")?;
        if radius <= 0.0 || !(radius * radius).is_finite() || strength < 0.0
            || ![cx - radius, cx + radius, cy - radius, cy + radius].iter().all(|v| v.is_finite())
        {
            return Err("Terrain radius must be positive and strength nonnegative within native bounds".into());
        }
        if !is_delta && strength > 1.0 {
            return Err("Flatten, smooth and terrace strength must be in 0..=1".into());
        }
        match (self.operation, self.target_height_m) {
            (TerrainOperation::Flatten, Some(v)) => { project_metres_f32_checked(v, "flatten target height")?; }
            (TerrainOperation::Flatten, None) => return Err("Flatten requires an explicit absolute target height in metres".into()),
            (_, None) => {}
            (_, Some(_)) => return Err("Target height applies only to flatten".into()),
        }
        match (self.operation, self.step_m) {
            (TerrainOperation::Terrace, Some(v)) if v > 0.0 => {
                if project_metres_f32_checked(v, "terrace step")? <= 0.0 {
                    return Err("Terrace step is below the native metre range".into());
                }
            }
            (TerrainOperation::Terrace, _) => return Err("Terrace requires an explicit positive step in metres".into()),
            (_, None) => {}
            (_, Some(_)) => return Err("Step applies only to terrace".into()),
        }
        Ok(())
    }

    /// Evaluates the brush stroke directly onto an integer-millimetre elevation grid (`elevations_mm`).
    pub fn apply_to_millimetre_grid_zero_heap(
        &self,
        width: usize,
        height: usize,
        cell_size_mm: u32,
        elevations_mm: &mut [i32],
    ) -> Result<usize, String> {
        self.validate()?;
        if cell_size_mm == 0 || elevations_mm.len() < width.saturating_mul(height) {
            return Err("Invalid raster grid dimensions or buffer size".into());
        }
        let cell_m = (cell_size_mm as f64) * 0.001;
        let mut modified = 0usize;
        for y in 0..height {
            let dy = (y as f64) * cell_m - self.center_m[1];
            for x in 0..width {
                let dx = (x as f64) * cell_m - self.center_m[0];
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > self.radius_m { continue; }
                let t = (dist / self.radius_m).clamp(0.0, 1.0);
                let w = match self.falloff {
                    TerrainFalloff::Linear => 1.0 - t,
                    TerrainFalloff::SmoothStep => { let u = 1.0 - t; u * u * (3.0 - 2.0 * u) }
                    TerrainFalloff::Gaussian => (-4.5 * t * t).exp(),
                    TerrainFalloff::Plateau => if t < 0.5 { 1.0 } else { 1.0 - ((t - 0.5) * 2.0) },
                };
                let idx = y * width + x;
                let cur_mm = elevations_mm[idx] as f64;
                let next_mm = match self.operation {
                    TerrainOperation::Raise => cur_mm + (self.strength * 1000.0) * w,
                    TerrainOperation::Lower => cur_mm - (self.strength * 1000.0) * w,
                    TerrainOperation::Flatten => cur_mm + (self.target_height_m.unwrap_or(0.0) * 1000.0 - cur_mm) * (self.strength * w),
                    TerrainOperation::Terrace => {
                        let step_mm = (self.step_m.unwrap_or(1.0) * 1000.0).max(1.0);
                        cur_mm + ((cur_mm / step_mm).round() * step_mm - cur_mm) * (self.strength * w)
                    }
                    TerrainOperation::Smooth => cur_mm,
                };
                let rounded = next_mm.round() as i32;
                if rounded != elevations_mm[idx] { elevations_mm[idx] = rounded; modified += 1; }
            }
        }
        Ok(modified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_desc(buf: &mut [u8], idx: usize, sec_type: u8, off: u32, len: u32) {
        let base = 64 + idx * 24;
        buf[base] = sec_type;
        buf[base + 4..base + 8].copy_from_slice(&off.to_le_bytes());
        buf[base + 8..base + 12].copy_from_slice(&len.to_le_bytes());
    }

    #[test]
    fn terrain_stroke_enforces_half_mm_narrowing_and_modifies_mm_grid() {
        assert!(project_metres_f32_checked(0.1, "test").is_ok());
        assert!(project_metres_f32_checked(1.00050001, "test").is_err());
        let stroke = TerrainStrokeDraft {
            operation: TerrainOperation::Raise, falloff: TerrainFalloff::SmoothStep,
            center_m: [2.0, 2.0], radius_m: 1.5, strength: 0.25, target_height_m: None, step_m: None,
        };
        let mut grid = [1000i32; 25];
        assert!(stroke.apply_to_millimetre_grid_zero_heap(5, 5, 1000, &mut grid).unwrap() > 0);
        assert_eq!(grid[2 * 5 + 2], 1250);
    }

    #[test]
    fn holographic_10d_v2_inspector_decodes_mid2_and_rejects_raw_false_positives() {
        let mid2_len = MID2_HEADER_BYTES + MID2_FIELD_RECORD_BYTES;
        let (sec0_off, sec1_off) = ((64 + 24 * 3) as u32, (64 + 24 * 3 + 16) as u32);
        let sec2_off = sec1_off + mid2_len as u32;
        let mut container = vec![0u8; sec2_off as usize + 8];
        container[..4].copy_from_slice(b"10d\0");
        container[4..6].copy_from_slice(&2u16.to_le_bytes());
        container[56..60].copy_from_slice(&64u32.to_le_bytes());
        container[60..64].copy_from_slice(&3u32.to_le_bytes());
        put_desc(&mut container, 0, SECTION_TYPE_FIELD_SIDECAR as u8, sec0_off, 16);
        put_desc(&mut container, 1, SECTION_TYPE_MANIFOLD_IDENTITY_V2 as u8, sec1_off, mid2_len as u32);
        put_desc(&mut container, 2, 13, sec2_off, 8);
        container[sec0_off as usize + 8..sec0_off as usize + 12].copy_from_slice(b"HOLO");
        let m = sec1_off as usize;
        container[m..m + 4].copy_from_slice(&MID2_MAGIC);
        container[m + 4..m + 6].copy_from_slice(&MID2_VERSION.to_le_bytes());
        container[m + 6..m + 8].copy_from_slice(&(MID2_HEADER_BYTES as u16).to_le_bytes());
        container[m + 8..m + 12].copy_from_slice(&(mid2_len as u32).to_le_bytes());
        container[m + 12..m + 14].copy_from_slice(&1u16.to_le_bytes());
        let f = m + MID2_HEADER_BYTES;
        container[f..f + 8].copy_from_slice(&1u64.to_le_bytes());
        container[f + 8..f + 10].copy_from_slice(&FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE.to_le_bytes());
        container[f + 20..f + 24].copy_from_slice(&SECTION_TYPE_FIELD_SIDECAR.to_le_bytes());
        container[f + 28..f + 36].copy_from_slice(&8u64.to_le_bytes());
        container[f + 36..f + 44].copy_from_slice(&8u64.to_le_bytes());
        container[sec2_off as usize..sec2_off as usize + 4].copy_from_slice(b"MAT4");

        let info = inspect_holographic_10d_v2(&container, Holographic10dEditLimits::default()).unwrap();
        assert_eq!(info.version, 2);
        assert!(info.has_holo_0x0306);
        let updated = replace_10d_section_preserving_holo_v2(
            &container, 13, b"MAT4\x01\x02\x03\x04", Holographic10dEditLimits::default(),
        ).unwrap();
        assert_eq!(&updated[sec0_off as usize + 8..sec0_off as usize + 12], b"HOLO");
        assert_eq!(&updated[sec2_off as usize + 4..sec2_off as usize + 8], &[1, 2, 3, 4]);

        // Negative: raw 0x0306 / "HOLO" inside QuantizedMesh (type 1) must NOT trigger has_holo_0x0306
        let mut fake = vec![0u8; 64 + 24 + 8];
        fake[..4].copy_from_slice(b"10d\0");
        fake[4..6].copy_from_slice(&2u16.to_le_bytes());
        fake[56..60].copy_from_slice(&64u32.to_le_bytes());
        fake[60..64].copy_from_slice(&1u32.to_le_bytes());
        put_desc(&mut fake, 0, 1, 88, 8);
        fake[88..92].copy_from_slice(b"HOLO");
        fake[92..94].copy_from_slice(&0x0306u16.to_le_bytes());
        assert!(!inspect_holographic_10d_v2(&fake, Holographic10dEditLimits::default()).unwrap().has_holo_0x0306);
    }
}
