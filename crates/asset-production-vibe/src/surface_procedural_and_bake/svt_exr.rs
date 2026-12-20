//! Pure-Rust fail-closed encoder and decoder for lossless 16-bit half-float
//! (`HALF` / `RGBA16F`) OpenEXR 2.0 master layers.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

/// Standard OpenEXR 2.0 4-byte file magic (`0x76 0x2F 0x31 0x01`).
pub const OPENEXR_MAGIC: [u8; 4] = [0x76, 0x2F, 0x31, 0x01];

/// OpenEXR 2.0 scanline single-part version field (all feature flag bits zero).
pub const OPENEXR_VERSION_2: u32 = 2;

const OPENEXR_MAX_DIM: u32 = 16_384;

/// Decoded lossless 16-bit half-float (`RGBA16F`) OpenEXR 2.0 image.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenExrRgba16f {
    pub width: u32,
    pub height: u32,
    /// Linear RGBA f32 pixels decoded from IEEE 754 binary16 scanlines (row-major).
    pub pixels: Vec<[f32; 4]>,
}

/// Pure-Rust IEEE 754 single-precision (`f32`) to half-precision (`f16` / `u16`) conversion
/// using round-to-nearest-even. Non-finite inputs clamp cleanly to finite half range or zero.
#[inline]
pub fn f32_to_f16_bits(val: f32) -> u16 {
    if !val.is_finite() {
        return 0;
    }
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32 - 127;
    let mant = bits & 0x007F_FFFF;

    if exp > 15 {
        return sign | 0x7BFF;
    }
    if exp < -24 {
        return sign;
    }
    if exp < -14 {
        let full_mant = mant | 0x0080_0000;
        let shift = (-14 - exp) + 13;
        let half_mant = full_mant >> shift;
        let rem_mask = (1u32 << shift) - 1;
        let rem = full_mant & rem_mask;
        let halfway = 1u32 << (shift - 1);
        let rounded = if rem > halfway || (rem == halfway && (half_mant & 1) != 0) {
            half_mant + 1
        } else {
            half_mant
        };
        return sign | (rounded as u16);
    }
    let half_exp = ((exp + 15) as u32) << 10;
    let half_mant = mant >> 13;
    let rem = mant & 0x1FFF;
    let rounded = if rem > 0x1000 || (rem == 0x1000 && (half_mant & 1) != 0) {
        (half_exp | half_mant) + 1
    } else {
        half_exp | half_mant
    };
    if (rounded & 0x7C00) == 0x7C00 {
        return sign | 0x7BFF;
    }
    sign | (rounded as u16)
}

/// Pure-Rust IEEE 754 half-precision (`f16` / `u16`) to single-precision (`f32`) conversion.
#[inline]
pub fn f16_bits_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits & 0x8000) << 16;
    let exp = (bits >> 10) & 0x1F;
    let mant = u32::from(bits & 0x03FF);

    let out_bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut m = mant;
            let mut e: i32 = -14;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03FF;
            sign | (((e + 127) as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        sign | 0x7F80_0000 | (mant << 13)
    } else {
        sign | ((u32::from(exp) + 112) << 23) | (mant << 13)
    };
    f32::from_bits(out_bits)
}

fn push_exr_attr(out: &mut Vec<u8>, name: &str, typ: &str, value: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(typ.as_bytes());
    out.push(0);
    out.extend_from_slice(&(value.len() as i32).to_le_bytes());
    out.extend_from_slice(value);
}

/// Encode a lossless 16-bit half-float (`HALF` / `RGBA16F`) scanline OpenEXR 2.0 image.
pub fn encode_openexr2_rgba16f(
    width: u32,
    height: u32,
    pixels: &[[f32; 4]],
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || width > OPENEXR_MAX_DIM || height > OPENEXR_MAX_DIM {
        return Err("OpenEXR 2.0 dimensions must be within 1..=16384".into());
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .ok_or("OpenEXR pixel count overflow")?;
    if pixels.len() != expected {
        return Err(format!(
            "OpenEXR pixel count mismatch: expected {expected}, got {}",
            pixels.len()
        ));
    }

    let mut out = Vec::with_capacity(256 + expected * 8 + (height as usize) * 16);
    out.extend_from_slice(&OPENEXR_MAGIC);
    out.extend_from_slice(&OPENEXR_VERSION_2.to_le_bytes());

    let mut chlist = Vec::new();
    for ch_name in ["A", "B", "G", "R"] {
        chlist.extend_from_slice(ch_name.as_bytes());
        chlist.push(0);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.push(0u8);
        chlist.extend_from_slice(&[0u8; 3]);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.extend_from_slice(&1i32.to_le_bytes());
    }
    chlist.push(0);
    push_exr_attr(&mut out, "channels", "chlist", &chlist);
    push_exr_attr(&mut out, "compression", "compression", &[0u8]);

    let mut box2i = [0u8; 16];
    box2i[0..4].copy_from_slice(&0i32.to_le_bytes());
    box2i[4..8].copy_from_slice(&0i32.to_le_bytes());
    box2i[8..12].copy_from_slice(&((width - 1) as i32).to_le_bytes());
    box2i[12..16].copy_from_slice(&((height - 1) as i32).to_le_bytes());
    push_exr_attr(&mut out, "dataWindow", "box2i", &box2i);
    push_exr_attr(&mut out, "displayWindow", "box2i", &box2i);
    push_exr_attr(&mut out, "lineOrder", "lineOrder", &[0u8]);
    push_exr_attr(&mut out, "pixelAspectRatio", "float", &1.0f32.to_le_bytes());
    let mut v2f = [0u8; 8];
    v2f[0..4].copy_from_slice(&0.0f32.to_le_bytes());
    v2f[4..8].copy_from_slice(&0.0f32.to_le_bytes());
    push_exr_attr(&mut out, "screenWindowCenter", "v2f", &v2f);
    push_exr_attr(&mut out, "screenWindowWidth", "float", &1.0f32.to_le_bytes());
    out.push(0);

    let scanline_payload_bytes = (width as usize) * 4 * 2;
    let scanline_block_bytes = 8 + scanline_payload_bytes;
    let table_start = out.len();
    let data_start = table_start + (height as usize) * 8;
    for y in 0..height as usize {
        let off = (data_start + y * scanline_block_bytes) as u64;
        out.extend_from_slice(&off.to_le_bytes());
    }

    let ch_indices = [3usize, 2, 1, 0];
    for y in 0..height as usize {
        out.extend_from_slice(&(y as i32).to_le_bytes());
        out.extend_from_slice(&(scanline_payload_bytes as i32).to_le_bytes());
        let row = &pixels[y * (width as usize)..(y + 1) * (width as usize)];
        for &ci in &ch_indices {
            for px in row {
                out.extend_from_slice(&f32_to_f16_bits(px[ci]).to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// Fail-closed decoder and validator for lossless 16-bit half-float (`RGBA16F`) scanline OpenEXR 2.0.
pub fn decode_openexr2_rgba16f(bytes: &[u8]) -> Result<OpenExrRgba16f, String> {
    if bytes.len() < 16 || bytes[..4] != OPENEXR_MAGIC {
        return Err("Invalid OpenEXR 2.0 magic header".into());
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if version != OPENEXR_VERSION_2 {
        return Err(format!(
            "Unsupported OpenEXR version/flags 0x{version:08x} (scanline single-part v2 required)"
        ));
    }

    let mut pos = 8usize;
    let mut found_header_end = false;
    let mut channels: Option<Vec<usize>> = None;
    let mut compression: Option<u8> = None;
    let mut data_window: Option<(i32, i32, i32, i32)> = None;

    while pos < bytes.len() {
        if bytes[pos] == 0 {
            pos += 1;
            found_header_end = true;
            break;
        }
        let name_end = bytes[pos..]
            .iter()
            .position(|&b| b == 0)
            .and_then(|off| pos.checked_add(off))
            .ok_or("Unterminated OpenEXR attribute name")?;
        let name = std::str::from_utf8(&bytes[pos..name_end])
            .map_err(|_| "Invalid UTF-8 in OpenEXR attribute name")?;
        pos = name_end.checked_add(1).ok_or("OpenEXR cursor overflow")?;
        if pos >= bytes.len() {
            return Err("Truncated OpenEXR attribute type".into());
        }
        let typ_end = bytes[pos..]
            .iter()
            .position(|&b| b == 0)
            .and_then(|off| pos.checked_add(off))
            .ok_or("Unterminated OpenEXR attribute type")?;
        let _typ = std::str::from_utf8(&bytes[pos..typ_end])
            .map_err(|_| "Invalid UTF-8 in OpenEXR attribute type")?;
        pos = typ_end.checked_add(1).ok_or("OpenEXR cursor overflow")?;
        let len_end = pos
            .checked_add(4)
            .filter(|&e| e <= bytes.len())
            .ok_or("Truncated OpenEXR attribute length")?;
        let attr_len_i32 = i32::from_le_bytes(bytes[pos..len_end].try_into().unwrap());
        let attr_len = usize::try_from(attr_len_i32)
            .map_err(|_| "Negative OpenEXR attribute length")?;
        pos = len_end;
        let val_end = pos
            .checked_add(attr_len)
            .filter(|&e| e <= bytes.len())
            .ok_or("OpenEXR attribute payload out of bounds")?;
        let val = &bytes[pos..val_end];
        pos = val_end;

        match name {
            "channels" => {
                if channels.is_some() {
                    return Err("Duplicate OpenEXR 'channels' attribute".into());
                }
                let mut ch_order = Vec::new();
                let mut seen_mask = 0u8;
                let mut cpos = 0usize;
                let mut ch_terminated = false;
                while cpos < val.len() {
                    if val[cpos] == 0 {
                        ch_terminated = true;
                        break;
                    }
                    let cend = val[cpos..]
                        .iter()
                        .position(|&b| b == 0)
                        .and_then(|off| cpos.checked_add(off))
                        .ok_or("Unterminated OpenEXR channel name")?;
                    let cname = std::str::from_utf8(&val[cpos..cend])
                        .map_err(|_| "Invalid OpenEXR channel name")?;
                    cpos = cend.checked_add(1).ok_or("OpenEXR channel cursor overflow")?;
                    let desc_end = cpos
                        .checked_add(16)
                        .filter(|&e| e <= val.len())
                        .ok_or("Truncated OpenEXR channel descriptor")?;
                    let ptype = i32::from_le_bytes(val[cpos..cpos + 4].try_into().unwrap());
                    let x_sampling = i32::from_le_bytes(val[cpos + 8..cpos + 12].try_into().unwrap());
                    let y_sampling = i32::from_le_bytes(val[cpos + 12..cpos + 16].try_into().unwrap());
                    if ptype != 1 || x_sampling != 1 || y_sampling != 1 {
                        return Err("OpenEXR channels must be HALF with 1x1 sampling".into());
                    }
                    let dst_ch = match cname {
                        "R" => 0usize,
                        "G" => 1,
                        "B" => 2,
                        "A" => 3,
                        other => return Err(format!("Unexpected OpenEXR channel '{other}'")),
                    };
                    let bit = 1u8 << dst_ch;
                    if (seen_mask & bit) != 0 {
                        return Err(format!("Duplicate OpenEXR channel '{cname}'"));
                    }
                    seen_mask |= bit;
                    ch_order.push(dst_ch);
                    cpos = desc_end;
                }
                if !ch_terminated || seen_mask != 0b1111 || ch_order.len() != 4 {
                    return Err("OpenEXR requires distinct R, G, B, A HALF channels".into());
                }
                channels = Some(ch_order);
            }
            "compression" => {
                if compression.is_some() || val.len() != 1 {
                    return Err("Duplicate or malformed OpenEXR 'compression' attribute".into());
                }
                compression = Some(val[0]);
            }
            "dataWindow" => {
                if data_window.is_some() || val.len() != 16 {
                    return Err("Duplicate or malformed OpenEXR 'dataWindow' attribute".into());
                }
                let x0 = i32::from_le_bytes(val[0..4].try_into().unwrap());
                let y0 = i32::from_le_bytes(val[4..8].try_into().unwrap());
                let x1 = i32::from_le_bytes(val[8..12].try_into().unwrap());
                let y1 = i32::from_le_bytes(val[12..16].try_into().unwrap());
                data_window = Some((x0, y0, x1, y1));
            }
            _ => {}
        }
    }

    if !found_header_end {
        return Err("Unterminated OpenEXR header (missing 0x00 terminator)".into());
    }
    if compression != Some(0) {
        return Err("OpenEXR decoder requires uncompressed lossless scanlines (compression=0)".into());
    }
    let ch_order = channels.ok_or("OpenEXR missing 'channels' attribute")?;
    let (x0, y0, x1, y1) = data_window.ok_or("OpenEXR missing 'dataWindow' attribute")?;
    let width_i64 = i64::from(x1) - i64::from(x0) + 1;
    let height_i64 = i64::from(y1) - i64::from(y0) + 1;
    if width_i64 <= 0
        || height_i64 <= 0
        || width_i64 > i64::from(OPENEXR_MAX_DIM)
        || height_i64 > i64::from(OPENEXR_MAX_DIM)
    {
        return Err("Invalid OpenEXR dataWindow dimensions (must be within 1..=16384)".into());
    }
    let width = width_i64 as u32;
    let height = height_i64 as u32;

    let table_bytes = (height as usize)
        .checked_mul(8)
        .ok_or("OpenEXR scanline offset table size overflow")?;
    let table_end = pos
        .checked_add(table_bytes)
        .filter(|&e| e <= bytes.len())
        .ok_or("OpenEXR scanline offset table out of bounds")?;

    let expected_payload = (width as usize)
        .checked_mul(8)
        .ok_or("OpenEXR scanline payload size overflow")?;
    let row_chunk_bytes = expected_payload
        .checked_add(8)
        .ok_or("OpenEXR scanline chunk size overflow")?;
    let min_scanline_bytes = (height as usize)
        .checked_mul(row_chunk_bytes)
        .ok_or("OpenEXR total scanline bytes overflow")?;
    let min_file_bytes = table_end
        .checked_add(min_scanline_bytes)
        .ok_or("OpenEXR minimum file length overflow")?;
    if min_file_bytes > bytes.len() {
        return Err("OpenEXR file truncated relative to declared dataWindow".into());
    }

    let mut offsets = Vec::with_capacity(height as usize);
    for y in 0..height as usize {
        let slot = pos + y * 8;
        let off_u64 = u64::from_le_bytes(bytes[slot..slot + 8].try_into().unwrap());
        let off = usize::try_from(off_u64).map_err(|_| "OpenEXR scanline offset overflow")?;
        if off < table_end {
            return Err(format!("OpenEXR scanline {y} offset precedes offset table end"));
        }
        let chunk_end = off
            .checked_add(row_chunk_bytes)
            .filter(|&e| e <= bytes.len())
            .ok_or_else(|| format!("OpenEXR scanline {y} chunk out of bounds"))?;
        let _ = chunk_end;
        offsets.push(off);
    }

    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or("OpenEXR pixel allocation overflow")?;
    let mut pixels = vec![[0.0f32; 4]; pixel_count];
    let mut seen_rows = vec![false; height as usize];

    for (chunk_idx, &off) in offsets.iter().enumerate() {
        let y_coord = i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        if y_coord < y0 || y_coord > y1 {
            return Err(format!(
                "OpenEXR scanline {chunk_idx} y={y_coord} outside dataWindow [{y0}..={y1}]"
            ));
        }
        let row_idx = (i64::from(y_coord) - i64::from(y0)) as usize;
        if seen_rows[row_idx] {
            return Err(format!("Duplicate OpenEXR scanline y={y_coord}"));
        }
        seen_rows[row_idx] = true;

        let data_size_i32 = i32::from_le_bytes(bytes[off + 4..off + 8].try_into().unwrap());
        let data_size = usize::try_from(data_size_i32)
            .map_err(|_| format!("Negative OpenEXR scanline {chunk_idx} size"))?;
        if data_size != expected_payload {
            return Err(format!("OpenEXR scanline {chunk_idx} size mismatch"));
        }
        let mut cursor = off + 8;
        for &dst_ch in &ch_order {
            for x in 0..width as usize {
                let bits = u16::from_le_bytes(bytes[cursor..cursor + 2].try_into().unwrap());
                cursor += 2;
                pixels[row_idx * (width as usize) + x][dst_ch] = f16_bits_to_f32(bits);
            }
        }
    }

    Ok(OpenExrRgba16f {
        width,
        height,
        pixels,
    })
}
