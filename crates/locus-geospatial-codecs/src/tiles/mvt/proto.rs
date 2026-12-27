// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust protobuf wire encoder/decoder for Mapbox Vector Tile (MVT 2.1) `.pbf` payloads.

use super::{
    DEFAULT_MVT_EXTENT, MvtFeature, MvtGeomType, MvtLayer, MvtTile, MvtValue, decode_mvt_geometry,
    decode_zigzag_i64, encode_mvt_geometry, encode_zigzag_i64,
};

fn read_pb_varint(bytes: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *pos < bytes.len() {
        let b = bytes[*pos];
        *pos += 1;
        if shift == 63 && b > 1 {
            return Err("Protobuf varint overflow".into());
        }
        result |= u64::from(b & 0x7F) << shift;
        if (b & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift > 63 {
            return Err("Protobuf varint exceeds 10 bytes".into());
        }
    }
    Err("Truncated protobuf varint".into())
}

fn write_pb_varint(mut val: u64, out: &mut Vec<u8>) {
    while val >= 0x80 {
        out.push(((val as u8) & 0x7F) | 0x80);
        val >>= 7;
    }
    out.push(val as u8);
}

#[inline]
fn write_pb_tag(field_number: u32, wire_type: u8, out: &mut Vec<u8>) {
    write_pb_varint((u64::from(field_number) << 3) | u64::from(wire_type), out);
}

fn write_pb_bytes(field_number: u32, data: &[u8], out: &mut Vec<u8>) {
    write_pb_tag(field_number, 2, out);
    write_pb_varint(data.len() as u64, out);
    out.extend_from_slice(data);
}

fn read_pb_len_delim<'a>(bytes: &'a [u8], pos: &mut usize) -> Result<&'a [u8], String> {
    let len_u64 = read_pb_varint(bytes, pos)?;
    let len = usize::try_from(len_u64).map_err(|_| "Protobuf length overflow".to_string())?;
    let end = pos
        .checked_add(len)
        .ok_or_else(|| "Protobuf slice overflow".to_string())?;
    let slice = bytes
        .get(*pos..end)
        .ok_or_else(|| format!("Truncated protobuf field ({len} bytes needed)"))?;
    *pos = end;
    Ok(slice)
}

fn skip_pb_field(bytes: &[u8], pos: &mut usize, wire_type: u64) -> Result<(), String> {
    match wire_type {
        0 => {
            let _ = read_pb_varint(bytes, pos)?;
            Ok(())
        }
        1 => {
            let end = pos.checked_add(8).ok_or("Protobuf skip overflow")?;
            if end > bytes.len() {
                return Err("Truncated 64-bit protobuf field".into());
            }
            *pos = end;
            Ok(())
        }
        2 => {
            let _ = read_pb_len_delim(bytes, pos)?;
            Ok(())
        }
        5 => {
            let end = pos.checked_add(4).ok_or("Protobuf skip overflow")?;
            if end > bytes.len() {
                return Err("Truncated 32-bit protobuf field".into());
            }
            *pos = end;
            Ok(())
        }
        other => Err(format!("Unsupported protobuf wire type {other}")),
    }
}

fn decode_value_msg(bytes: &[u8]) -> Result<Option<MvtValue>, String> {
    let mut pos = 0usize;
    let mut val: Option<MvtValue> = None;
    while pos < bytes.len() {
        let tag = read_pb_varint(bytes, &mut pos)?;
        let field = tag >> 3;
        let wire = tag & 0x07;
        match (field, wire) {
            (1, 2) => {
                let s = std::str::from_utf8(read_pb_len_delim(bytes, &mut pos)?)
                    .map_err(|_| "Invalid UTF-8 in MVT Value.string_value")?;
                val = Some(MvtValue::String(s.to_string()));
            }
            (2, 5) => {
                let end = pos.checked_add(4).ok_or("MVT float overflow")?;
                let raw: [u8; 4] = bytes
                    .get(pos..end)
                    .ok_or("Truncated MVT Value.float_value")?
                    .try_into()
                    .map_err(|_| "MVT float slice error")?;
                pos = end;
                val = Some(MvtValue::Float(f32::from_le_bytes(raw)));
            }
            (3, 1) => {
                let end = pos.checked_add(8).ok_or("MVT double overflow")?;
                let raw: [u8; 8] = bytes
                    .get(pos..end)
                    .ok_or("Truncated MVT Value.double_value")?
                    .try_into()
                    .map_err(|_| "MVT double slice error")?;
                pos = end;
                val = Some(MvtValue::Double(f64::from_le_bytes(raw)));
            }
            (4, 0) => {
                val = Some(MvtValue::Int(read_pb_varint(bytes, &mut pos)? as i64));
            }
            (5, 0) => {
                val = Some(MvtValue::Uint(read_pb_varint(bytes, &mut pos)?));
            }
            (6, 0) => {
                val = Some(MvtValue::Sint(decode_zigzag_i64(read_pb_varint(
                    bytes, &mut pos,
                )?)));
            }
            (7, 0) => {
                val = Some(MvtValue::Bool(read_pb_varint(bytes, &mut pos)? != 0));
            }
            _ => skip_pb_field(bytes, &mut pos, wire)?,
        }
    }
    Ok(val)
}

fn encode_value_msg(val: &MvtValue) -> Vec<u8> {
    let mut out = Vec::with_capacity(16);
    match val {
        MvtValue::String(s) => write_pb_bytes(1, s.as_bytes(), &mut out),
        MvtValue::Float(v) => {
            write_pb_tag(2, 5, &mut out);
            out.extend_from_slice(&v.to_le_bytes());
        }
        MvtValue::Double(v) => {
            write_pb_tag(3, 1, &mut out);
            out.extend_from_slice(&v.to_le_bytes());
        }
        MvtValue::Int(v) => {
            write_pb_tag(4, 0, &mut out);
            write_pb_varint(*v as u64, &mut out);
        }
        MvtValue::Uint(v) => {
            write_pb_tag(5, 0, &mut out);
            write_pb_varint(*v, &mut out);
        }
        MvtValue::Sint(v) => {
            write_pb_tag(6, 0, &mut out);
            write_pb_varint(encode_zigzag_i64(*v), &mut out);
        }
        MvtValue::Bool(v) => {
            write_pb_tag(7, 0, &mut out);
            write_pb_varint(u64::from(*v), &mut out);
        }
    }
    out
}

fn read_packed_u32(slice: &[u8], out: &mut Vec<u32>) -> Result<(), String> {
    let mut pos = 0usize;
    while pos < slice.len() {
        let v = read_pb_varint(slice, &mut pos)?;
        out.push(u32::try_from(v).map_err(|_| "MVT packed u32 overflow")?);
    }
    Ok(())
}

struct RawFeature {
    id: Option<u64>,
    raw_tags: Vec<u32>,
    geom_type: MvtGeomType,
    raw_geometry: Vec<u32>,
}

fn decode_feature_msg(bytes: &[u8]) -> Result<RawFeature, String> {
    let mut pos = 0usize;
    let mut id = None;
    let mut raw_tags = Vec::new();
    let mut geom_type = MvtGeomType::Unknown;
    let mut raw_geometry = Vec::new();

    while pos < bytes.len() {
        let tag = read_pb_varint(bytes, &mut pos)?;
        let field = tag >> 3;
        let wire = tag & 0x07;
        match (field, wire) {
            (1, 0) => id = Some(read_pb_varint(bytes, &mut pos)?),
            (2, 2) => read_packed_u32(read_pb_len_delim(bytes, &mut pos)?, &mut raw_tags)?,
            (2, 0) => {
                let v = read_pb_varint(bytes, &mut pos)?;
                raw_tags.push(u32::try_from(v).map_err(|_| "MVT tag index overflow")?);
            }
            (3, 0) => geom_type = MvtGeomType::from_u64(read_pb_varint(bytes, &mut pos)?),
            (4, 2) => read_packed_u32(read_pb_len_delim(bytes, &mut pos)?, &mut raw_geometry)?,
            (4, 0) => {
                let v = read_pb_varint(bytes, &mut pos)?;
                raw_geometry.push(u32::try_from(v).map_err(|_| "MVT geometry cmd overflow")?);
            }
            _ => skip_pb_field(bytes, &mut pos, wire)?,
        }
    }

    if raw_tags.len() % 2 != 0 {
        return Err("MVT feature tags array has odd length".into());
    }

    Ok(RawFeature {
        id,
        raw_tags,
        geom_type,
        raw_geometry,
    })
}

fn decode_layer_msg(bytes: &[u8]) -> Result<MvtLayer, String> {
    let mut pos = 0usize;
    let mut version = 2u32;
    let mut name = String::new();
    let mut extent = DEFAULT_MVT_EXTENT;
    let mut keys = Vec::new();
    let mut values = Vec::new();
    let mut raw_features = Vec::new();

    while pos < bytes.len() {
        let tag = read_pb_varint(bytes, &mut pos)?;
        let field = tag >> 3;
        let wire = tag & 0x07;
        match (field, wire) {
            (15, 0) => {
                version = u32::try_from(read_pb_varint(bytes, &mut pos)?)
                    .map_err(|_| "MVT layer version overflow")?;
            }
            (1, 2) => {
                let s = std::str::from_utf8(read_pb_len_delim(bytes, &mut pos)?)
                    .map_err(|_| "Invalid UTF-8 in MVT layer name")?;
                name = s.to_string();
            }
            (2, 2) => {
                raw_features.push(decode_feature_msg(read_pb_len_delim(bytes, &mut pos)?)?);
            }
            (3, 2) => {
                let k = std::str::from_utf8(read_pb_len_delim(bytes, &mut pos)?)
                    .map_err(|_| "Invalid UTF-8 in MVT key")?;
                keys.push(k.to_string());
            }
            (4, 2) => {
                values.push(decode_value_msg(read_pb_len_delim(bytes, &mut pos)?)?);
            }
            (5, 0) => {
                extent = u32::try_from(read_pb_varint(bytes, &mut pos)?)
                    .map_err(|_| "MVT layer extent overflow")?;
            }
            _ => skip_pb_field(bytes, &mut pos, wire)?,
        }
    }

    let mut features = Vec::with_capacity(raw_features.len());
    for rf in raw_features {
        let mut properties = Vec::with_capacity(rf.raw_tags.len() / 2);
        let mut tags = Vec::with_capacity(rf.raw_tags.len() / 2);
        for pair in rf.raw_tags.chunks_exact(2) {
            let k_idx = pair[0] as usize;
            let v_idx = pair[1] as usize;
            let key = keys
                .get(k_idx)
                .ok_or_else(|| format!("MVT key index {k_idx} out of bounds"))?;
            let val = values
                .get(v_idx)
                .ok_or_else(|| format!("MVT value index {v_idx} out of bounds"))?
                .as_ref()
                .ok_or_else(|| format!("MVT value at index {v_idx} is empty"))?;
            properties.push((key.clone(), val.clone()));
            tags.push((key.clone(), val.to_display_string()));
        }
        let geometry = decode_mvt_geometry(rf.geom_type, &rf.raw_geometry);
        features.push(MvtFeature {
            id: rf.id,
            geom_type: rf.geom_type,
            geometry,
            properties,
            tags,
        });
    }

    Ok(MvtLayer {
        version,
        name,
        extent: if extent == 0 {
            DEFAULT_MVT_EXTENT
        } else {
            extent
        },
        features,
    })
}

/// Decodes a complete Mapbox Vector Tile `.pbf` protobuf payload into layers and features.
pub fn decode_mvt_tile(pbf_bytes: &[u8]) -> Result<MvtTile, String> {
    let mut pos = 0usize;
    let mut layers = Vec::new();
    while pos < pbf_bytes.len() {
        let tag = read_pb_varint(pbf_bytes, &mut pos)?;
        let field = tag >> 3;
        let wire = tag & 0x07;
        if field == 3 && wire == 2 {
            let slice = read_pb_len_delim(pbf_bytes, &mut pos)?;
            layers.push(decode_layer_msg(slice)?);
        } else {
            skip_pb_field(pbf_bytes, &mut pos, wire)?;
        }
    }
    Ok(MvtTile { layers })
}

fn intern_key(keys: &mut Vec<String>, key: &str) -> u32 {
    if let Some(idx) = keys.iter().position(|k| k == key) {
        idx as u32
    } else {
        let idx = keys.len() as u32;
        keys.push(key.to_string());
        idx
    }
}

fn intern_value(values: &mut Vec<MvtValue>, val: &MvtValue) -> u32 {
    if let Some(idx) = values.iter().position(|v| v == val) {
        idx as u32
    } else {
        let idx = values.len() as u32;
        values.push(val.clone());
        idx
    }
}

/// Encodes an [`MvtTile`] into a spec-compliant Mapbox Vector Tile 2.1 `.pbf` protobuf byte vector.
pub fn encode_mvt_tile(tile: &MvtTile) -> Result<Vec<u8>, String> {
    let mut tile_buf = Vec::new();

    for layer in &tile.layers {
        let mut keys: Vec<String> = Vec::new();
        let mut values: Vec<MvtValue> = Vec::new();
        let mut feature_bufs: Vec<Vec<u8>> = Vec::with_capacity(layer.features.len());

        for feat in &layer.features {
            let Some(ref geom) = feat.geometry else {
                continue;
            };
            let (geom_type, cmds) = encode_mvt_geometry(geom)?;
            let mut f_buf = Vec::with_capacity(32 + cmds.len() * 4);
            if let Some(id) = feat.id {
                write_pb_tag(1, 0, &mut f_buf);
                write_pb_varint(id, &mut f_buf);
            }

            let mut tag_bytes = Vec::new();
            if !feat.properties.is_empty() {
                for (k, v) in &feat.properties {
                    write_pb_varint(u64::from(intern_key(&mut keys, k)), &mut tag_bytes);
                    write_pb_varint(u64::from(intern_value(&mut values, v)), &mut tag_bytes);
                }
            } else {
                for (k, v) in &feat.tags {
                    let mv = MvtValue::String(v.clone());
                    write_pb_varint(u64::from(intern_key(&mut keys, k)), &mut tag_bytes);
                    write_pb_varint(u64::from(intern_value(&mut values, &mv)), &mut tag_bytes);
                }
            }
            if !tag_bytes.is_empty() {
                write_pb_bytes(2, &tag_bytes, &mut f_buf);
            }

            write_pb_tag(3, 0, &mut f_buf);
            write_pb_varint(geom_type as u64, &mut f_buf);

            let mut geom_bytes = Vec::with_capacity(cmds.len() * 2);
            for c in cmds {
                write_pb_varint(u64::from(c), &mut geom_bytes);
            }
            write_pb_bytes(4, &geom_bytes, &mut f_buf);
            feature_bufs.push(f_buf);
        }

        let mut layer_buf = Vec::new();
        write_pb_tag(15, 0, &mut layer_buf);
        write_pb_varint(u64::from(layer.version.max(2)), &mut layer_buf);
        write_pb_bytes(1, layer.name.as_bytes(), &mut layer_buf);
        for fb in &feature_bufs {
            write_pb_bytes(2, fb, &mut layer_buf);
        }
        for k in &keys {
            write_pb_bytes(3, k.as_bytes(), &mut layer_buf);
        }
        for v in &values {
            let vb = encode_value_msg(v);
            write_pb_bytes(4, &vb, &mut layer_buf);
        }
        write_pb_tag(5, 0, &mut layer_buf);
        write_pb_varint(
            u64::from(if layer.extent == 0 {
                DEFAULT_MVT_EXTENT
            } else {
                layer.extent
            }),
            &mut layer_buf,
        );

        write_pb_bytes(3, &layer_buf, &mut tile_buf);
    }

    Ok(tile_buf)
}
