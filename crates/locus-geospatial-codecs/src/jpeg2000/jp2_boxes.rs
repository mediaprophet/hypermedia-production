// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO BMFF `.jp2` container box parser & writer (`jP  `, `ftyp`, `jp2h`, `ihdr`, `bpcc`,
//! `colr`, `pclr`, `cmap`, `cdef`, `jp2c`, **`GeoJP2`** UUID box, and **`GMLJP2`** XML box).

use super::J2kError;

/// Standard 12-byte JP2 file signature box (`jP  `).
pub const JP2_SIGNATURE: [u8; 12] = [
    0x00, 0x00, 0x00, 0x0C, b'j', b'P', b' ', b' ', 0x0D, 0x0A, 0x87, 0x0A,
];

/// Standard `GeoJP2` UUID identifying an embedded GeoTIFF IFD (`b14bf8bd-083d-4b43-a5ae-8cd7d5a6ce03`).
pub const GEOJP2_UUID: [u8; 16] = [
    0xB1, 0x4B, 0xF8, 0xBD, 0x08, 0x3D, 0x4B, 0x43, 0xA5, 0xAE, 0x8C, 0xD7, 0xD5, 0xA6, 0xCE, 0x03,
];

/// Enumerated or ICC color space declared by the JP2 `colr` box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jp2ColorSpace {
    Srgb,
    Grayscale,
    SYcc,
    IccProfile,
    Unknown(u32),
}

/// Extracted `GMLJP2` georeferencing metadata (used by Sentinel-2 `.jp2` imagery).
#[derive(Debug, Clone, PartialEq)]
pub struct GmlJp2Metadata {
    pub epsg_code: Option<u32>,
    pub srs_name: Option<String>,
    pub lower_corner: Option<[f64; 2]>,
    pub upper_corner: Option<[f64; 2]>,
    pub origin: Option<[f64; 2]>,
    pub offset_vectors: Vec<[f64; 2]>,
    pub raw_xml: String,
}

/// Summary descriptor for one ISO BMFF box found inside a `.jp2` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jp2BoxInfo {
    pub box_type: [u8; 4],
    pub offset: usize,
    pub payload_offset: usize,
    pub length: usize,
}

/// Parsed `.jp2` container metadata and borrowed codestream slice.
#[derive(Debug, Clone)]
pub struct Jp2Document<'a> {
    pub boxes: Vec<Jp2BoxInfo>,
    pub width: u32,
    pub height: u32,
    pub num_components: u16,
    pub bit_depth: u8,
    pub signed: bool,
    pub color_space: Jp2ColorSpace,
    pub icc_profile: Option<Vec<u8>>,
    pub palette: Option<Vec<u8>>,
    pub component_map: Option<Vec<u8>>,
    pub channel_defs: Option<Vec<u8>>,
    pub geojp2_geotiff: Option<Vec<u8>>,
    pub gmljp2: Option<GmlJp2Metadata>,
    pub codestream: Option<&'a [u8]>,
}

fn read_be_u32(b: &[u8], off: usize) -> Result<u32, J2kError> {
    let s: [u8; 4] = b
        .get(off..off + 4)
        .and_then(|x| x.try_into().ok())
        .ok_or_else(|| J2kError::Truncated("JP2 box u32".into()))?;
    Ok(u32::from_be_bytes(s))
}

fn read_be_u16(b: &[u8], off: usize) -> Result<u16, J2kError> {
    let s: [u8; 2] = b
        .get(off..off + 2)
        .and_then(|x| x.try_into().ok())
        .ok_or_else(|| J2kError::Truncated("JP2 box u16".into()))?;
    Ok(u16::from_be_bytes(s))
}

fn read_be_u64(b: &[u8], off: usize) -> Result<u64, J2kError> {
    let s: [u8; 8] = b
        .get(off..off + 8)
        .and_then(|x| x.try_into().ok())
        .ok_or_else(|| J2kError::Truncated("JP2 box u64".into()))?;
    Ok(u64::from_be_bytes(s))
}

/// Parse an ISO BMFF `.jp2` container including `jp2h`, `colr`, `GeoJP2`, `GMLJP2`, and `jp2c`.
pub fn parse_jp2_boxes(data: &[u8]) -> Result<Jp2Document<'_>, J2kError> {
    if data.len() < 12 || data[..12] != JP2_SIGNATURE {
        return Err(J2kError::InvalidMagic);
    }
    let mut doc = Jp2Document {
        boxes: Vec::new(),
        width: 0,
        height: 0,
        num_components: 0,
        bit_depth: 8,
        signed: false,
        color_space: Jp2ColorSpace::Unknown(0),
        icc_profile: None,
        palette: None,
        component_map: None,
        channel_defs: None,
        geojp2_geotiff: None,
        gmljp2: None,
        codestream: None,
    };

    parse_box_sequence(data, 0, data.len(), &mut doc, 0)?;
    Ok(doc)
}

fn parse_box_sequence<'a>(
    data: &'a [u8],
    start: usize,
    limit: usize,
    doc: &mut Jp2Document<'a>,
    depth: usize,
) -> Result<(), J2kError> {
    if depth > 8 {
        return Err(J2kError::CorruptBox("JP2 nested box depth exceeded".into()));
    }
    let mut pos = start;
    while pos < limit {
        if pos + 8 > limit {
            return Err(J2kError::Truncated("JP2 box header".into()));
        }
        let lbox = read_be_u32(data, pos)?;
        let box_type: [u8; 4] = data[pos + 4..pos + 8].try_into().unwrap();
        let (hdr_len, box_len) = if lbox == 1 {
            if pos + 16 > limit {
                return Err(J2kError::Truncated("JP2 XLBox length".into()));
            }
            let xl = usize::try_from(read_be_u64(data, pos + 8)?)
                .map_err(|_| J2kError::CorruptBox("XLBox overflow".into()))?;
            (16usize, xl)
        } else if lbox == 0 {
            (8usize, limit - pos)
        } else {
            (8usize, lbox as usize)
        };
        if box_len < hdr_len {
            return Err(J2kError::CorruptBox("JP2 box length < header".into()));
        }
        let end = pos
            .checked_add(box_len)
            .ok_or_else(|| J2kError::CorruptBox("JP2 box end overflow".into()))?;
        if end > limit {
            return Err(J2kError::Truncated("JP2 box extends past EOF".into()));
        }
        let payload_off = pos + hdr_len;
        let payload = &data[payload_off..end];
        doc.boxes.push(Jp2BoxInfo {
            box_type,
            offset: pos,
            payload_offset: payload_off,
            length: box_len,
        });

        match &box_type {
            b"jp2h" | b"asoc" => {
                parse_box_sequence(data, payload_off, end, doc, depth + 1)?;
            }
            b"ihdr" => {
                if payload.len() < 14 {
                    return Err(J2kError::Truncated("JP2 ihdr < 14 bytes".into()));
                }
                doc.height = read_be_u32(payload, 0)?;
                doc.width = read_be_u32(payload, 4)?;
                doc.num_components = read_be_u16(payload, 8)?;
                let bpc = payload[10];
                doc.signed = (bpc & 0x80) != 0;
                doc.bit_depth = (bpc & 0x7F).saturating_add(1);
            }
            b"colr" => {
                if payload.len() >= 3 {
                    match payload[0] {
                        1 if payload.len() >= 7 => {
                            let enum_cs = read_be_u32(payload, 3)?;
                            doc.color_space = match enum_cs {
                                16 => Jp2ColorSpace::Srgb,
                                17 => Jp2ColorSpace::Grayscale,
                                18 => Jp2ColorSpace::SYcc,
                                other => Jp2ColorSpace::Unknown(other),
                            };
                        }
                        2 => {
                            doc.color_space = Jp2ColorSpace::IccProfile;
                            doc.icc_profile = Some(payload[3..].to_vec());
                        }
                        _ => {}
                    }
                }
            }
            b"pclr" => doc.palette = Some(payload.to_vec()),
            b"cmap" => doc.component_map = Some(payload.to_vec()),
            b"cdef" => doc.channel_defs = Some(payload.to_vec()),
            b"jp2c" => doc.codestream = Some(payload),
            b"uuid" => {
                if payload.len() >= 16 && payload[..16] == GEOJP2_UUID {
                    doc.geojp2_geotiff = Some(payload[16..].to_vec());
                }
            }
            b"xml " => {
                if let Ok(xml) = std::str::from_utf8(payload) {
                    if xml.contains("gml:") || xml.contains("RectifiedGrid") || xml.contains("srsName") {
                        doc.gmljp2 = Some(parse_gmljp2_xml(xml));
                    }
                }
            }
            _ => {}
        }

        pos = end;
    }
    Ok(())
}

/// Extract EPSG CRS, `gml:Envelope` corners, and `RectifiedGrid` origin/offsetVectors from `GMLJP2` XML.
pub fn parse_gmljp2_xml(xml: &str) -> GmlJp2Metadata {
    let srs_name = extract_attr(xml, "srsName");
    let epsg_code = srs_name.as_deref().and_then(extract_epsg_from_srs);
    let lower_corner = extract_tag_text(xml, "lowerCorner").and_then(parse_pair_f64);
    let upper_corner = extract_tag_text(xml, "upperCorner").and_then(parse_pair_f64);
    let origin = extract_tag_text(xml, "pos").and_then(parse_pair_f64);
    let mut offset_vectors = Vec::new();
    let mut search = xml;
    while let Some(idx) = search.find("offsetVector") {
        let after = &search[idx + "offsetVector".len()..];
        let Some(gt) = after.find('>') else { break };
        let body = &after[gt + 1..];
        let Some(lt) = body.find('<') else { break };
        if let Some(pair) = parse_pair_f64(&body[..lt]) {
            offset_vectors.push(pair);
        }
        search = &body[lt..];
    }
    GmlJp2Metadata {
        epsg_code,
        srs_name,
        lower_corner,
        upper_corner,
        origin,
        offset_vectors,
        raw_xml: xml.to_string(),
    }
}

fn extract_attr(xml: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')?;
    Some(xml[start..start + end].to_string())
}

fn extract_tag_text<'a>(xml: &'a str, local_name: &str) -> Option<&'a str> {
    let needle = format!("{local_name}");
    let mut pos = 0usize;
    while let Some(rel) = xml[pos..].find(&needle) {
        let idx = pos + rel;
        let prev = idx.checked_sub(1).and_then(|p| xml.as_bytes().get(p)).copied();
        if matches!(prev, Some(b'<') | Some(b':')) {
            let after = &xml[idx + needle.len()..];
            if let Some(gt) = after.find('>') {
                let body = &after[gt + 1..];
                if let Some(lt) = body.find('<') {
                    return Some(body[..lt].trim());
                }
            }
        }
        pos = idx + needle.len();
    }
    None
}

fn parse_pair_f64(text: &str) -> Option<[f64; 2]> {
    let mut it = text.split_whitespace().filter_map(|t| t.parse::<f64>().ok());
    let a = it.next()?;
    let b = it.next()?;
    if a.is_finite() && b.is_finite() { Some([a, b]) } else { None }
}

fn extract_epsg_from_srs(srs: &str) -> Option<u32> {
    let upper = srs.to_ascii_uppercase();
    for prefix in [
        "EPSG::",
        "EPSG:",
        "EPSG/0/",
    ] {
        if let Some(idx) = upper.rfind(prefix) {
            let digits: String = upper[idx + prefix.len()..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(code) = digits.parse::<u32>() {
                return Some(code);
            }
        }
    }
    None
}

fn write_box(out: &mut Vec<u8>, box_type: &[u8; 4], payload: &[u8]) {
    let len = (8 + payload.len()) as u32;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(box_type);
    out.extend_from_slice(payload);
}

/// Assemble a valid ISO BMFF `.jp2` container wrapping a `.j2k` codestream with optional
/// `GeoJP2` UUID box (embedded GeoTIFF) and `GMLJP2` XML box.
pub fn build_jp2_container(
    codestream: &[u8],
    width: u32,
    height: u32,
    num_components: u16,
    bit_depth: u8,
    signed: bool,
    color_space: Jp2ColorSpace,
    geojp2_geotiff: Option<&[u8]>,
    gmljp2_xml: Option<&str>,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(codestream.len() + 256);
    out.extend_from_slice(&JP2_SIGNATURE);

    // ftyp box
    let ftyp = b"jp2 \x00\x00\x00\x00jp2 ";
    write_box(&mut out, b"ftyp", ftyp);

    // jp2h superbox (ihdr + colr)
    let mut ihdr = Vec::with_capacity(14);
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&num_components.to_be_bytes());
    let bpc = (bit_depth.saturating_sub(1) & 0x7F) | if signed { 0x80 } else { 0 };
    ihdr.push(bpc);
    ihdr.push(7); // compression type = 7 (JPEG 2000)
    ihdr.push(0); // UnkC
    ihdr.push(0); // IPR

    let enum_cs: u32 = match color_space {
        Jp2ColorSpace::Grayscale => 17,
        Jp2ColorSpace::SYcc => 18,
        Jp2ColorSpace::Srgb | Jp2ColorSpace::IccProfile => 16,
        Jp2ColorSpace::Unknown(v) => v,
    };
    let mut colr = vec![1u8, 0, 0];
    colr.extend_from_slice(&enum_cs.to_be_bytes());

    let mut jp2h = Vec::with_capacity(48);
    write_box(&mut jp2h, b"ihdr", &ihdr);
    write_box(&mut jp2h, b"colr", &colr);
    write_box(&mut out, b"jp2h", &jp2h);

    if let Some(geotiff) = geojp2_geotiff {
        let mut uuid_payload = Vec::with_capacity(16 + geotiff.len());
        uuid_payload.extend_from_slice(&GEOJP2_UUID);
        uuid_payload.extend_from_slice(geotiff);
        write_box(&mut out, b"uuid", &uuid_payload);
    }

    if let Some(xml) = gmljp2_xml {
        let mut asoc = Vec::with_capacity(xml.len() + 32);
        write_box(&mut asoc, b"lbl ", b"gml.data");
        write_box(&mut asoc, b"xml ", xml.as_bytes());
        write_box(&mut out, b"asoc", &asoc);
    }

    write_box(&mut out, b"jp2c", codestream);
    out
}
