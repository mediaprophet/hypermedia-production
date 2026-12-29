// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! GeoTIFF 1.1 (`OGC 19-008r4`) GeoKey directory, double/UTF-8+UTF-16 text params, tiepoints,
//! pixel scale, 4×4 `ModelTransformationTag`, `GDAL_NODATA`, and `GDAL_METADATA`.

use std::collections::BTreeMap;

use crate::tiff::ifd::TiffFieldType;
use crate::tiff::{tags, ByteOrder, ExtraTag, TiffIfd};

use super::GeoTiffError;

/// Well-known GeoKey identifiers (`OGC 19-008r4`).
pub mod key_ids {
    pub const GT_MODEL_TYPE: u16 = 1024;
    pub const GT_RASTER_TYPE: u16 = 1025;
    pub const GT_CITATION: u16 = 1026;
    pub const GEOGRAPHIC_TYPE: u16 = 2048;
    pub const GEOG_CITATION: u16 = 2049;
    pub const GEOG_LINEAR_UNITS: u16 = 2052;
    pub const GEOG_ANGULAR_UNITS: u16 = 2054;
    pub const PROJECTED_CRS_TYPE: u16 = 3072;
    pub const PCS_CITATION: u16 = 3073;
    pub const PROJ_LINEAR_UNITS: u16 = 3076;
    pub const VERTICAL_CRS_TYPE: u16 = 4096;
    pub const VERTICAL_UNITS: u16 = 4099;
}

/// Raster pixel interpretation (`GTRasterTypeGeoKey = 1025`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterType {
    /// Pixel coordinates mark the top-left corner of the pixel area (`1`).
    PixelIsArea,
    /// Pixel coordinates mark the center point of the pixel (`2`).
    PixelIsPoint,
    /// Unspecified or custom raster type.
    Other(u16),
}

impl RasterType {
    pub fn from_code(code: u16) -> Self {
        match code {
            1 => Self::PixelIsArea,
            2 => Self::PixelIsPoint,
            other => Self::Other(other),
        }
    }

    pub fn to_code(self) -> u16 {
        match self {
            Self::PixelIsArea => 1,
            Self::PixelIsPoint => 2,
            Self::Other(v) => v,
        }
    }
}

/// Typed value stored in a GeoKey entry.
#[derive(Debug, Clone, PartialEq)]
pub enum GeoKeyValue {
    Short(u16),
    Doubles(Vec<f64>),
    Text(String),
}

/// Parsed GeoTIFF 1.1 spatial metadata extracted from an IFD.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoTiffMetadata {
    /// GeoTIFF version `(key_dir_version, major_revision, minor_revision)`.
    pub version: (u16, u16, u16),
    /// `GTModelTypeGeoKey` (`1` = Projected, `2` = Geographic, `3` = Geocentric).
    pub model_type: u16,
    /// `GTRasterTypeGeoKey` (`PixelIsArea` vs `PixelIsPoint`).
    pub raster_type: RasterType,
    /// Resolved EPSG code (from `ProjectedCSTypeGeoKey` or `GeographicTypeGeoKey`).
    pub epsg_code: Option<u32>,
    /// Optional vertical CRS EPSG code (`VerticalCSTypeGeoKey = 4096`).
    pub vertical_epsg_code: Option<u32>,
    /// `ModelPixelScaleTag` (`33550`): `[scale_x, scale_y, scale_z]`.
    pub pixel_scale: Option<[f64; 3]>,
    /// `ModelTiepointTag` (`33922`): `[i, j, k, x, y, z]` (first tiepoint).
    pub tiepoints: Vec<[f64; 6]>,
    /// `ModelTransformationTag` (`34264`): row-major 4×4 affine matrix.
    pub model_transformation: Option<[f64; 16]>,
    /// Parsed `GDAL_NODATA` (`42113`) raw string and numeric value if parseable.
    pub gdal_nodata_raw: Option<String>,
    pub gdal_nodata: Option<f64>,
    /// Parsed `GDAL_METADATA` (`42112`) XML payload.
    pub gdal_metadata_xml: Option<String>,
    /// Full key map covering `GeoKeyDirectoryTag`, `GeoDoubleParamsTag`, and UTF-8/UTF-16 `GEO_TEXT_PARAMS` (`34737`).
    pub geo_keys: BTreeMap<u16, GeoKeyValue>,
}

impl GeoTiffMetadata {
    /// Convenience constructor for a standard north-up `PixelIsArea` raster.
    pub fn north_up(
        epsg_code: u32,
        is_geographic: bool,
        origin_west: f64,
        origin_north: f64,
        scale_x: f64,
        scale_y: f64,
        nodata: Option<f64>,
    ) -> Self {
        let mut geo_keys = BTreeMap::new();
        let model_type = if is_geographic { 2 } else { 1 };
        geo_keys.insert(key_ids::GT_MODEL_TYPE, GeoKeyValue::Short(model_type));
        geo_keys.insert(key_ids::GT_RASTER_TYPE, GeoKeyValue::Short(1));
        if is_geographic {
            geo_keys.insert(key_ids::GEOGRAPHIC_TYPE, GeoKeyValue::Short(epsg_code as u16));
        } else {
            geo_keys.insert(key_ids::PROJECTED_CRS_TYPE, GeoKeyValue::Short(epsg_code as u16));
        }
        Self {
            version: (1, 1, 0),
            model_type,
            raster_type: RasterType::PixelIsArea,
            epsg_code: Some(epsg_code),
            vertical_epsg_code: None,
            pixel_scale: Some([scale_x, scale_y, 0.0]),
            tiepoints: vec![[0.0, 0.0, 0.0, origin_west, origin_north, 0.0]],
            model_transformation: None,
            gdal_nodata_raw: nodata.map(|v| v.to_string()),
            gdal_nodata: nodata,
            gdal_metadata_xml: None,
            geo_keys,
        }
    }

    /// Returns the citation string from `GTCitationGeoKey`, `PCSCitationGeoKey`, or `GeogCitationGeoKey`.
    pub fn citation(&self) -> Option<&str> {
        for id in [key_ids::GT_CITATION, key_ids::PCS_CITATION, key_ids::GEOG_CITATION] {
            if let Some(GeoKeyValue::Text(s)) = self.geo_keys.get(&id) {
                return Some(s.as_str());
            }
        }
        None
    }
}

/// Parse GeoTIFF 1.1 metadata tags from a parsed TIFF IFD.
pub fn parse_geotiff_metadata(ifd: &TiffIfd, data: &[u8]) -> Result<GeoTiffMetadata, GeoTiffError> {
    let double_params = ifd
        .entry(tags::GEO_DOUBLE_PARAMS)
        .map(|e| e.read_f64_vec(data, 4096))
        .transpose()?
        .unwrap_or_default();
    let text_params: &[u8] = ifd
        .entry(tags::GEO_TEXT_PARAMS)
        .map(|e| e.raw_slice(data))
        .transpose()?
        .unwrap_or(&[]);

    let mut version = (1u16, 1u16, 0u16);
    let mut geo_keys = BTreeMap::new();
    if let Some(dir_entry) = ifd.entry(tags::GEO_KEY_DIRECTORY) {
        let words = dir_entry.read_u16_vec(data, 16_384)?;
        if words.len() < 4 {
            return Err(GeoTiffError::InvalidGeoKeys("GeoKeyDirectory < 4 words".into()));
        }
        version = (words[0], words[1], words[2]);
        let num_keys = usize::from(words[3]);
        if words.len() < 4 + num_keys * 4 {
            return Err(GeoTiffError::InvalidGeoKeys("GeoKeyDirectory truncated".into()));
        }
        for k in 0..num_keys {
            let base = 4 + k * 4;
            let key_id = words[base];
            let tiff_tag_loc = words[base + 1];
            let count = usize::from(words[base + 2]);
            let val_off = words[base + 3];
            let value = match tiff_tag_loc {
                0 => GeoKeyValue::Short(val_off),
                tags::GEO_DOUBLE_PARAMS => {
                    let s = usize::from(val_off);
                    let e = s.checked_add(count).ok_or_else(|| GeoTiffError::InvalidGeoKeys("double param overflow".into()))?;
                    let slice = double_params.get(s..e).ok_or_else(|| GeoTiffError::InvalidGeoKeys(format!("double param {s}..{e} out of bounds")))?;
                    GeoKeyValue::Doubles(slice.to_vec())
                }
                tags::GEO_TEXT_PARAMS => {
                    let s = usize::from(val_off);
                    let e = s.checked_add(count).ok_or_else(|| {
                        GeoTiffError::InvalidGeoKeys("text param overflow".into())
                    })?;
                    let raw = text_params.get(s..e).ok_or_else(|| {
                        GeoTiffError::InvalidGeoKeys(format!(
                            "text param {s}..{e} out of bounds (len {})",
                            text_params.len()
                        ))
                    })?;
                    let decoded = if raw.starts_with(&[0xFF, 0xFE]) {
                        let u: Vec<u16> = raw[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                        String::from_utf16_lossy(&u)
                    } else if raw.starts_with(&[0xFE, 0xFF]) {
                        let u: Vec<u16> = raw[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                        String::from_utf16_lossy(&u)
                    } else {
                        String::from_utf8_lossy(raw).into_owned()
                    };
                    GeoKeyValue::Text(decoded.trim_end_matches(['|', '\0']).to_string())
                }
                _ => GeoKeyValue::Short(val_off),
            };
            geo_keys.insert(key_id, value);
        }
    }

    let get_short = |id: u16| -> Option<u16> {
        match geo_keys.get(&id) {
            Some(GeoKeyValue::Short(v)) => Some(*v),
            _ => None,
        }
    };

    let model_type = get_short(key_ids::GT_MODEL_TYPE).unwrap_or(0);
    let raster_type = RasterType::from_code(get_short(key_ids::GT_RASTER_TYPE).unwrap_or(1));
    let epsg_code = match model_type {
        1 => get_short(key_ids::PROJECTED_CRS_TYPE),
        2 => get_short(key_ids::GEOGRAPHIC_TYPE),
        _ => get_short(key_ids::PROJECTED_CRS_TYPE).or_else(|| get_short(key_ids::GEOGRAPHIC_TYPE)),
    }
    .filter(|&c| c > 0 && c != 32767)
    .map(u32::from);
    let vertical_epsg_code = get_short(key_ids::VERTICAL_CRS_TYPE)
        .filter(|&c| c > 0 && c != 32767)
        .map(u32::from);

    let pixel_scale = if let Some(e) = ifd.entry(tags::MODEL_PIXEL_SCALE) {
        let v = e.read_f64_vec(data, 16)?;
        if v.len() >= 3 {
            Some([v[0], v[1], v[2]])
        } else if v.len() >= 2 {
            Some([v[0], v[1], 0.0])
        } else {
            None
        }
    } else {
        None
    };

    let mut tiepoints = Vec::new();
    if let Some(e) = ifd.entry(tags::MODEL_TIEPOINT) {
        let v = e.read_f64_vec(data, 6000)?;
        for chunk in v.chunks_exact(6) {
            tiepoints.push([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5]]);
        }
    }

    let model_transformation = if let Some(e) = ifd.entry(tags::MODEL_TRANSFORMATION) {
        let v = e.read_f64_vec(data, 16)?;
        if v.len() == 16 {
            let mut m = [0.0; 16];
            m.copy_from_slice(&v);
            Some(m)
        } else {
            None
        }
    } else {
        None
    };

    let gdal_nodata_raw = ifd.entry(tags::GDAL_NODATA).map(|e| e.read_text(data)).transpose()?;
    let gdal_nodata = gdal_nodata_raw.as_deref().and_then(|s| s.trim().parse::<f64>().ok());
    let gdal_metadata_xml = ifd.entry(tags::GDAL_METADATA).map(|e| e.read_text(data)).transpose()?;

    Ok(GeoTiffMetadata {
        version,
        model_type,
        raster_type,
        epsg_code,
        vertical_epsg_code,
        pixel_scale,
        tiepoints,
        model_transformation,
        gdal_nodata_raw,
        gdal_nodata,
        gdal_metadata_xml,
        geo_keys,
    })
}

/// Serialize `GeoTiffMetadata` into sorted TIFF `ExtraTag` entries for encoding.
pub fn build_geotiff_extra_tags(meta: &GeoTiffMetadata, bo: ByteOrder) -> Vec<ExtraTag> {
    let mut out = Vec::new();
    let mut doubles = Vec::new();
    let mut utf8_text = String::new();
    let mut words = vec![meta.version.0, meta.version.1, meta.version.2, 0u16];

    let mut key_count = 0u16;
    for (&id, val) in &meta.geo_keys {
        match val {
            GeoKeyValue::Short(v) => {
                words.extend_from_slice(&[id, 0, 1, *v]);
            }
            GeoKeyValue::Doubles(vs) => {
                let off = doubles.len() as u16;
                doubles.extend_from_slice(vs);
                words.extend_from_slice(&[id, tags::GEO_DOUBLE_PARAMS, vs.len() as u16, off]);
            }
            GeoKeyValue::Text(s) => {
                let off = utf8_text.len() as u16;
                utf8_text.push_str(s);
                utf8_text.push('|');
                let len = (s.len() + 1) as u16;
                words.extend_from_slice(&[id, tags::GEO_TEXT_PARAMS, len, off]);
            }
        }
        key_count += 1;
    }
    words[3] = key_count;

    if key_count > 0 {
        let mut p = Vec::with_capacity(words.len() * 2);
        for w in &words { bo.write_u16(&mut p, *w); }
        out.push(ExtraTag { tag: tags::GEO_KEY_DIRECTORY, field_type: TiffFieldType::Short, count: words.len() as u64, payload: p });
    }
    if !doubles.is_empty() {
        let mut p = Vec::with_capacity(doubles.len() * 8);
        for d in &doubles { bo.write_f64(&mut p, *d); }
        out.push(ExtraTag { tag: tags::GEO_DOUBLE_PARAMS, field_type: TiffFieldType::Double, count: doubles.len() as u64, payload: p });
    }
    if !utf8_text.is_empty() {
        let mut p = utf8_text.into_bytes();
        p.push(0);
        out.push(ExtraTag { tag: tags::GEO_TEXT_PARAMS, field_type: TiffFieldType::Utf8Text, count: p.len() as u64, payload: p });
    }
    if let Some(scale) = meta.pixel_scale {
        let mut p = Vec::with_capacity(24);
        for v in scale { bo.write_f64(&mut p, v); }
        out.push(ExtraTag { tag: tags::MODEL_PIXEL_SCALE, field_type: TiffFieldType::Double, count: 3, payload: p });
    }
    if !meta.tiepoints.is_empty() {
        let mut p = Vec::with_capacity(meta.tiepoints.len() * 48);
        for tp in &meta.tiepoints {
            for v in tp { bo.write_f64(&mut p, *v); }
        }
        out.push(ExtraTag { tag: tags::MODEL_TIEPOINT, field_type: TiffFieldType::Double, count: (meta.tiepoints.len() * 6) as u64, payload: p });
    }
    if let Some(m) = meta.model_transformation {
        let mut p = Vec::with_capacity(128);
        for v in m { bo.write_f64(&mut p, v); }
        out.push(ExtraTag { tag: tags::MODEL_TRANSFORMATION, field_type: TiffFieldType::Double, count: 16, payload: p });
    }
    if let Some(raw) = &meta.gdal_nodata_raw {
        let mut p = raw.as_bytes().to_vec();
        p.push(0);
        out.push(ExtraTag { tag: tags::GDAL_NODATA, field_type: TiffFieldType::Utf8Text, count: p.len() as u64, payload: p });
    }
    out
}
