// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Retained raster and LiDAR ingestion through `locus-geospatial-codecs` and Qualia native readers.

use std::collections::BTreeMap;

use locus_geospatial_codecs::{
    geotiff::{decode_geotiff, parse_geotiff_metadata, GeoTransform},
    jpeg2000::{decode_j2k_or_jp2, J2kDecodeOptions},
    tiff::{parse_tiff, TiffDecodeOptions},
};
use qualia_core_db::domains::geospatial::gis_io::lidar_copc_m64::{
    decode_las_point_format0, parse_las_header,
};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::{lattice, receipt};
use crate::{fields, integer, required, text, Args, AssetHost, Resource, Value};

const RASTER_CELLS_MAX: usize = 1_048_576;
const POINTS_MAX: usize = 32_768;
const SOURCE_BYTES_MAX: usize = 32 * 1024 * 1024;

impl AssetHost<'_> {
    pub(crate) fn ingest_gis_corpus(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "source",
                "source_crs_epsg",
                "target_crs_epsg",
                "source_sha256",
            ],
        )?;
        let source = required(args, "source")?;
        let target = epsg(required(args, "target_crs_epsg")?)?;
        let declared = args.get("source_crs_epsg").map(epsg).transpose()?;
        let input = resource(self, source)?;
        let size = input.bytes.len();
        let kind = input.kind.clone();
        let format_limit = if kind == "zarr.zip" {
            super::zarr::MAX_ARCHIVE
        } else {
            SOURCE_BYTES_MAX
        };
        if size == 0 || size > self.limits.resource_bytes.min(format_limit) {
            return Err("Retained GIS source exceeds the input byte budget or is empty".into());
        }
        self.charge(size.saturating_mul(4), 0)?;
        let digest = format!("{:x}", Sha256::digest(&resource(self, source)?.bytes));
        if args
            .get("source_sha256")
            .map(text)
            .transpose()?
            .is_some_and(|expected| !expected.eq_ignore_ascii_case(&digest))
        {
            return Err("Retained GIS source SHA-256 mismatch".into());
        }

        let (source_epsg, mut result) = match kind.as_str() {
            "geotiff" | "tiff" | "tif" | "cog" => geotiff(self, source, declared, target)?,
            "jp2" | "geojp2" | "j2k" | "jpeg2000" => jp2(self, source, declared, target)?,
            "zarr.zip" => zarr(self, source, declared, target)?,
            "netcdf" => netcdf(self, source, declared, target)?,
            "las" => las(self, source, declared, target)?,
            _ => {
                return Err(
                    "GIS ingestion supports retained geotiff/tiff/cog, jp2/geojp2/j2k, zarr.zip, netcdf and las resources"
                        .into(),
                );
            }
        };
        let source_iri = format!("urn:sha256:{digest}");
        let dataset = format!("urn:qualia:gis:{kind}:{source_epsg}:{target}:{digest}");
        let source_crs = epsg_iri(source_epsg);
        let target_crs = epsg_iri(target);
        let receipt = receipt(
            self,
            "urn:qualia:geodesy:ingest-gis-corpus",
            &[
                (
                    &dataset,
                    "http://www.w3.org/ns/prov#wasDerivedFrom",
                    &source_iri,
                ),
                (
                    &dataset,
                    "urn:qualia:geodesy:sourceCoordinateReference",
                    &source_crs,
                ),
                (
                    &dataset,
                    "urn:qualia:geodesy:declaredCoordinateReference",
                    &target_crs,
                ),
            ],
        )?;
        result.extend([
            ("source_sha256".into(), Value::String(digest)),
            ("source_crs_epsg".into(), Value::U64(u64::from(source_epsg))),
            ("target_crs_epsg".into(), Value::U64(u64::from(target))),
            ("receipt".into(), receipt),
        ]);
        Ok(Value::Record(result))
    }
}

pub(super) fn resource<'a>(
    host: &'a AssetHost<'_>,
    source: &Value,
) -> Result<&'a Resource, String> {
    if let Value::String(key) = source {
        host.inputs
            .iter()
            .find(|input| &input.key == key)
            .ok_or("Missing retained GIS source".into())
    } else {
        host.workspace.encoded(source)
    }
}

fn zarr(
    host: &mut AssetHost<'_>,
    source: &Value,
    declared: Option<u32>,
    target: u32,
) -> Result<(u32, Args), String> {
    let (crs_iri, mut out) = super::zarr::decode(host, source, None)?;
    let crs = if let Some(iri) = crs_iri {
        let code = [
            "http://www.opengis.net/def/crs/EPSG/0/",
            "https://www.opengis.net/def/crs/EPSG/0/",
            "urn:ogc:def:crs:EPSG::",
        ]
        .iter()
        .find_map(|prefix| iri.strip_prefix(*prefix))
        .and_then(|tail| tail.parse::<u32>().ok())
        .filter(|code| (1..32_767).contains(code))
        .ok_or(
            "GIS Zarr metadata must declare an EPSG CRS IRI to compare against target_crs_epsg",
        )?;
        out.insert("crs_iri".into(), Value::String(iri));
        out.insert("crs_origin".into(), Value::String("zarr_metadata".into()));
        code
    } else {
        out.insert(
            "crs_origin".into(),
            Value::String("authored_declaration".into()),
        );
        declared.ok_or(
            "GIS Zarr ingestion requires a declared source EPSG code when metadata has no CRS",
        )?
    };
    same_raster_crs(crs, declared, target)?;
    if let Some(receipt) = out.remove("receipt") {
        out.insert("roundtrip_receipt".into(), receipt);
    }
    Ok((crs, out))
}

fn epsg(value: &Value) -> Result<u32, String> {
    let code = integer(value, "EPSG code")?;
    if !(1..32_767).contains(&code) {
        return Err("Invalid or user-defined EPSG code".into());
    }
    Ok(code as u32)
}

fn epsg_iri(code: u32) -> String {
    format!("http://www.opengis.net/def/crs/EPSG/0/{code}")
}

fn same_raster_crs(actual: u32, declared: Option<u32>, target: u32) -> Result<(), String> {
    if declared.is_some_and(|code| code != actual) {
        return Err("Declared source CRS disagrees with the native raster CRS".into());
    }
    if actual != target {
        return Err("Raster reprojection requires an explicit resampling grid and kernel".into());
    }
    Ok(())
}

fn geotiff(
    host: &mut AssetHost<'_>,
    source: &Value,
    declared: Option<u32>,
    target: u32,
) -> Result<(u32, Args), String> {
    let bytes = resource(host, source)?.bytes.clone();
    let doc = parse_tiff(&bytes).map_err(|e| format!("TIFF/BigTIFF parse: {e}"))?;
    let ifd0 = doc.ifds.first().ok_or("TIFF contains zero IFDs")?;
    let cells = (ifd0.width as usize)
        .checked_mul(ifd0.height as usize)
        .filter(|n| (1..=RASTER_CELLS_MAX).contains(n))
        .ok_or("GeoTIFF raster exceeds the bounded cell budget")?;
    let meta = parse_geotiff_metadata(ifd0, &bytes)
        .map_err(|e| format!("GeoTIFF metadata parse: {e}"))?;
    let crs = meta
        .epsg_code
        .filter(|c| (1..32_767).contains(c))
        .ok_or("GeoTIFF must identify an EPSG CRS")?;
    same_raster_crs(crs, declared, target)?;

    let decode_opts = TiffDecodeOptions {
        max_chunk_bytes: 64 * 1024 * 1024,
        max_image_bytes: RASTER_CELLS_MAX * 16 * 8,
    };
    host.charge(cells.saturating_mul(10), cells.saturating_mul(4))?;
    let raster = decode_geotiff(&bytes, 0, decode_opts)
        .map_err(|e| format!("GeoTIFF/COG decode: {e}"))?;
    let spp = usize::from(raster.samples_per_pixel).max(1);
    let all_f32 = raster.samples.to_f32_vec();
    let band0: Vec<f32> = if spp == 1 {
        all_f32
    } else {
        all_f32.iter().step_by(spp).copied().collect()
    };
    if band0.len() != cells {
        return Err("Decoded GeoTIFF disagrees with its width x height shape".into());
    }
    let nodata = raster.metadata.gdal_nodata.map(|v| v as f32);
    if nodata.is_none() && band0.iter().any(|sample| !sample.is_finite()) {
        return Err("Decoded GeoTIFF contains non-finite samples without GDAL_NODATA".into());
    }
    let bounds = raster.bounds();
    let gt = raster.transform;
    let dx = gt.b;
    let dy = gt.f;
    let field = lattice(host, vec![raster.height, raster.width], band0)?;
    let mut out = BTreeMap::from([
        ("field".into(), field),
        ("bounds".into(), values(bounds)),
        (
            "sample_origin_xy".into(),
            values([bounds[0] + dx.abs() * 0.5, bounds[3] - dy.abs() * 0.5]),
        ),
        ("sample_step_xy".into(), values([dx, dy])),
        ("row_order".into(), Value::String("north_to_south".into())),
        ("is_bigtiff".into(), Value::Bool(doc.header.is_bigtiff)),
        ("is_cog_layout".into(), Value::Bool(raster.is_cog_layout)),
        ("overview_count".into(), Value::U64(raster.overview_count as u64)),
        ("samples_per_pixel".into(), Value::U64(u64::from(raster.samples_per_pixel))),
    ]);
    if let Some(nd) = raster.metadata.gdal_nodata {
        out.insert("nodata".into(), Value::F64(nd));
    }
    Ok((crs, out))
}

fn jp2(
    host: &mut AssetHost<'_>,
    source: &Value,
    declared: Option<u32>,
    target: u32,
) -> Result<(u32, Args), String> {
    let bytes = resource(host, source)?.bytes.clone();
    let img = decode_j2k_or_jp2(
        &bytes,
        J2kDecodeOptions {
            decode_max_res_level: None,
            max_samples: RASTER_CELLS_MAX * 16,
        },
    )
    .map_err(|e| format!("JPEG 2000 decode: {e}"))?;
    let cells = (img.width as usize)
        .checked_mul(img.height as usize)
        .filter(|n| (1..=RASTER_CELLS_MAX).contains(n))
        .ok_or("JPEG 2000 raster exceeds the bounded cell budget")?;

    // Resolve CRS and bounds from GeoJP2 UUID box first, then GMLJP2 XML, else authored declaration.
    let mut bounds: Option<[f64; 4]> = None;
    let mut step_xy: Option<[f64; 2]> = None;
    let mut crs_origin = "authored_declaration";
    let mut crs_opt: Option<u32> = None;

    if let Some(geotiff_bytes) = &img.geojp2_geotiff {
        if let Ok(doc) = parse_tiff(geotiff_bytes) {
            if let Some(ifd0) = doc.ifds.first() {
                if let Ok(meta) = parse_geotiff_metadata(ifd0, geotiff_bytes) {
                    if let Some(epsg_code) = meta.epsg_code.filter(|c| (1..32_767).contains(c)) {
                        crs_opt = Some(epsg_code);
                        crs_origin = "geojp2_uuid";
                    }
                    if let Ok(gt) = GeoTransform::from_metadata(&meta) {
                        let (x0, y0) = gt.pixel_to_crs(0.0, 0.0);
                        let (x1, y1) = gt.pixel_to_crs(f64::from(img.width), f64::from(img.height));
                        bounds = Some([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]);
                        step_xy = Some([gt.b, gt.f]);
                    }
                }
            }
        }
    }
    if crs_opt.is_none() {
        if let Some(gml) = &img.gmljp2 {
            if let Some(code) = gml.epsg_code.filter(|c| (1..32_767).contains(c)) {
                crs_opt = Some(code);
                crs_origin = "gmljp2_xml";
            }
            if bounds.is_none() {
                if let (Some(lo), Some(hi)) = (gml.lower_corner, gml.upper_corner) {
                    bounds = Some([lo[0].min(hi[0]), lo[1].min(hi[1]), lo[0].max(hi[0]), lo[1].max(hi[1])]);
                }
            }
            if step_xy.is_none() && gml.offset_vectors.len() >= 2 {
                step_xy = Some([gml.offset_vectors[0][0], gml.offset_vectors[1][1]]);
            }
        }
    }

    let crs = crs_opt
        .or(declared)
        .ok_or("JPEG 2000 ingestion requires GeoJP2, GMLJP2, or declared source EPSG")?;
    same_raster_crs(crs, declared, target)?;
    host.charge(cells.saturating_mul(10), cells.saturating_mul(4))?;

    let c0 = img.components.first().ok_or("JPEG 2000 image has zero components")?;
    let band0: Vec<f32> = c0.samples.iter().map(|&v| v as f32).collect();
    if band0.len() != cells {
        return Err("JPEG 2000 component 0 dimensions mismatch".into());
    }
    let field = lattice(host, vec![img.height, img.width], band0)?;
    let mut out = BTreeMap::from([
        ("field".into(), field),
        ("crs_origin".into(), Value::String(crs_origin.into())),
        ("component_count".into(), Value::U64(img.components.len() as u64)),
        ("decomposition_levels".into(), Value::U64(u64::from(img.decomposition_levels))),
        ("row_order".into(), Value::String("north_to_south".into())),
    ]);
    if let Some(b) = bounds {
        out.insert("bounds".into(), values(b));
    }
    if let Some(s) = step_xy {
        out.insert("sample_step_xy".into(), values(s));
    }
    Ok((crs, out))
}

fn netcdf(
    host: &mut AssetHost<'_>,
    source: &Value,
    declared: Option<u32>,
    target: u32,
) -> Result<(u32, Args), String> {
    let crs =
        declared.ok_or("Classic NetCDF slab ingestion requires an authored source EPSG code")?;
    same_raster_crs(crs, declared, target)?;
    let result = host.evaluate_gis_gp_terrain_and_datacubes(&BTreeMap::from([
        ("op".into(), Value::String("decode_netcdf_f32".into())),
        (
            "parameters".into(),
            Value::Record(BTreeMap::from([("source".into(), source.clone())])),
        ),
    ]))?;
    let Value::Record(mut result) = result else {
        return Err("Classic NetCDF decoder did not return a field record".into());
    };
    result.insert(
        "crs_origin".into(),
        Value::String("authored_declaration".into()),
    );
    Ok((crs, result))
}

fn las(
    host: &mut AssetHost<'_>,
    source: &Value,
    declared: Option<u32>,
    target: u32,
) -> Result<(u32, Args), String> {
    let crs = declared.ok_or("LAS ingestion requires an authored source EPSG code")?;
    let bytes = &resource(host, source)?.bytes;
    let header =
        parse_las_header(bytes).map_err(|error| format!("Native LAS header: {error:?}"))?;
    let legacy_count = u64::from(u32::from_le_bytes(
        bytes[107..111]
            .try_into()
            .map_err(|_| "LAS legacy point count is truncated")?,
    ));
    let point_count = if header.version_minor == 4 {
        let extended_count = u64::from_le_bytes(
            bytes
                .get(247..255)
                .ok_or("LAS 1.4 point count is truncated")?
                .try_into()
                .map_err(|_| "LAS 1.4 point count is truncated")?,
        );
        if legacy_count != 0 && extended_count != 0 && legacy_count != extended_count {
            return Err("LAS point count fields disagree".into());
        }
        extended_count.max(legacy_count)
    } else {
        legacy_count
    };
    let count = usize::try_from(point_count)
        .ok()
        .filter(|n| (1..=POINTS_MAX).contains(n))
        .ok_or("LAS exceeds the bounded point count or is empty")?;
    let offset = header.offset_to_point_data as usize;
    let record_bytes = header.point_data_record_length as usize;
    let header_bytes = u16::from_le_bytes([bytes[94], bytes[95]]) as usize;
    let expected_header = match header.version_minor {
        2 => 227,
        3 => 235,
        _ => 375,
    };
    if header.point_data_format != 0
        || record_bytes < 20
        || header_bytes < expected_header
        || offset < header_bytes
        || (0..3).any(|axis| {
            !header.scale[axis].is_finite()
                || header.scale[axis] <= 0.0
                || !header.offset[axis].is_finite()
                || !header.min_bounds[axis].is_finite()
                || !header.max_bounds[axis].is_finite()
                || header.max_bounds[axis] < header.min_bounds[axis]
        })
        || count
            .checked_mul(record_bytes)
            .and_then(|len| offset.checked_add(len))
            .is_none_or(|end| end > bytes.len())
    {
        return Err("LAS requires a complete uncompressed format-0 point extent".into());
    }
    host.charge(count.saturating_mul(96), count.saturating_mul(256))?;
    let bytes = &resource(host, source)?.bytes;
    let mut coordinates = Vec::with_capacity(count);
    let mut classifications = Vec::with_capacity(count);
    let mut intensities = Vec::with_capacity(count);
    for raw in bytes[offset..offset + count * record_bytes].chunks_exact(record_bytes) {
        let p = decode_las_point_format0(raw, &header).map_err(|e| format!("LAS point: {e:?}"))?;
        let [x, y] = project([p.x, p.y], crs, target)?;
        if !p.z.is_finite() {
            return Err("Non-finite LAS point elevation".into());
        }
        coordinates.push([x, y, p.z]);
        classifications.push(p.classification & 31);
        intensities.push(p.intensity);
    }
    let layer = json!({"crs_epsg": target, "geometry_type": "Point", "coordinates": coordinates,
        "classification": classifications, "intensity": intensities});
    let bytes = serde_json::to_vec(&layer).map_err(|e| e.to_string())?;
    let layer = host.encode("json", bytes)?;
    Ok((
        crs,
        BTreeMap::from([
            ("vector_layers".into(), layer),
            ("point_count".into(), Value::U64(count as u64)),
            (
                "crs_origin".into(),
                Value::String("authored_declaration".into()),
            ),
            (
                "z_reference".into(),
                Value::String("retained_source_vertical_axis".into()),
            ),
        ]),
    ))
}

fn project([x, y]: [f64; 2], source: u32, target: u32) -> Result<[f64; 2], String> {
    const A: f64 = 6_378_137.0;
    const LIMIT: f64 = A * std::f64::consts::PI;
    if !x.is_finite() || !y.is_finite() {
        return Err("Non-finite vector coordinates".into());
    }
    match (source, target) {
        (4326, 3857) if x.abs() <= 180.0 && y.abs() <= 85.051_128_779_806_6 => Ok([
            A * x.to_radians(),
            A * (std::f64::consts::FRAC_PI_4 + 0.5 * y.to_radians())
                .tan()
                .ln(),
        ]),
        (3857, 4326) if x.abs() <= LIMIT && y.abs() <= LIMIT => Ok([
            (x / A).to_degrees(),
            (2.0 * (y / A).exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees(),
        ]),
        (4326, 4326) if x.abs() <= 180.0 && y.abs() <= 90.0 => Ok([x, y]),
        (a, b) if a == b && a != 4326 => Ok([x, y]),
        _ => {
            Err("Unsupported EPSG transformation or coordinate outside its supported domain".into())
        }
    }
}

fn values(v: impl IntoIterator<Item = f64>) -> Value {
    Value::List(v.into_iter().map(Value::F64).collect())
}
