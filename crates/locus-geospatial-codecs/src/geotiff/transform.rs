// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! GeoTIFF 1.1 pixel ↔ CRS affine transform and exact geodetic/projected CRS math:
//! `WGS84` (`4326`), `GDA2020` (`7844`), `WebMercator` (`3857`),
//! `GDA2020 / MGA Zones 49–56` (`7849–7856`), and generic `UTM` (`32601–32660`, `32701–32760`)
//! using 6th-order Krüger Transverse Mercator series expansion (sub-millimeter accuracy).

use super::geokeys::{GeoTiffMetadata, RasterType};
use super::GeoTiffError;

const GRS80_A: f64 = 6_378_137.0;
const GRS80_F: f64 = 1.0 / 298.257_222_101;
const WGS84_F: f64 = 1.0 / 298.257_223_563;
const TM_K0: f64 = 0.9996;
const WEB_MERCATOR_MAX_LAT: f64 = 85.051_128_779_806_6;

/// 2D affine geotransform mapping pixel `(col, row)` ↔ CRS `(x, y)`.
///
/// Follows the standard GDAL convention:
/// `x = a + b * col + c * row`
/// `y = d + e * col + f * row`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoTransform {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
    pub raster_type: RasterType,
}

impl GeoTransform {
    /// Build a `GeoTransform` from `ModelTransformationTag` or `ModelPixelScaleTag` + `ModelTiepointTag`.
    pub fn from_metadata(meta: &GeoTiffMetadata) -> Result<Self, GeoTiffError> {
        let gt = if let Some(m) = meta.model_transformation {
            Self {
                a: m[3],
                b: m[0],
                c: m[1],
                d: m[7],
                e: m[4],
                f: m[5],
                raster_type: meta.raster_type,
            }
        } else if let (Some(scale), Some(tp)) = (meta.pixel_scale, meta.tiepoints.first()) {
            let b = scale[0];
            let f = -scale[1];
            let a = tp[3] - tp[0] * b;
            let d = tp[4] - tp[1] * f;
            Self {
                a,
                b,
                c: 0.0,
                d,
                e: 0.0,
                f,
                raster_type: meta.raster_type,
            }
        } else {
            return Err(GeoTiffError::MissingGeoreferencing);
        };
        let det = gt.b * gt.f - gt.c * gt.e;
        if !det.is_finite() || det.abs() < 1e-24 {
            return Err(GeoTiffError::SingularTransform);
        }
        Ok(gt)
    }

    /// Forward pixel coordinate `(col, row)` → CRS `(x, y)`.
    ///
    /// Per OGC GeoTIFF 1.1 (19-008r4) Section 2.5.2.2, `ModelTiepointTag` directly maps `(i, j)`
    /// to `(x, y)` for both `PixelIsArea` (corner) and `PixelIsPoint` (center), so
    /// `pixel_to_crs(0.0, 0.0)` returns exact tiepoint `(a, d)`.
    #[inline]
    pub fn pixel_to_crs(&self, col: f64, row: f64) -> (f64, f64) {
        (
            self.a + self.b * col + self.c * row,
            self.d + self.e * col + self.f * row,
        )
    }

    /// Inverse CRS `(x, y)` → pixel `(col, row)`.
    #[inline]
    pub fn crs_to_pixel(&self, x: f64, y: f64) -> Result<(f64, f64), GeoTiffError> {
        let det = self.b * self.f - self.c * self.e;
        if !det.is_finite() || det.abs() < 1e-24 {
            return Err(GeoTiffError::SingularTransform);
        }
        let dx = x - self.a;
        let dy = y - self.d;
        let col = (self.f * dx - self.c * dy) / det;
        let row = (-self.e * dx + self.b * dy) / det;
        Ok((col, row))
    }

    /// Scale pixel step vectors for an overview level downsampled by `(sx, sy)`.
    pub fn scaled(&self, sx: f64, sy: f64) -> Self {
        Self {
            a: self.a,
            b: self.b * sx,
            c: self.c * sy,
            d: self.d,
            e: self.e * sx,
            f: self.f * sy,
            raster_type: self.raster_type,
        }
    }
}

fn tm_params(epsg: u32) -> Option<(f64, f64, f64, f64)> {
    // Returns (central_meridian_deg, false_northing, ellipsoid_f, ellipsoid_a).
    match epsg {
        // GDA2020 / MGA Zone 49..=56 (7849..=7856) -> Zone 49 central meridian 111°E
        7849..=7856 => {
            let zone = (epsg - 7800) as f64;
            Some(((zone * 6.0 - 183.0), 10_000_000.0, GRS80_F, GRS80_A))
        }
        // WGS84 / UTM North 1..=60
        32601..=32660 => {
            let zone = (epsg - 32600) as f64;
            Some(((zone * 6.0 - 183.0), 0.0, WGS84_F, GRS80_A))
        }
        // WGS84 / UTM South 1..=60
        32701..=32760 => {
            let zone = (epsg - 32700) as f64;
            Some(((zone * 6.0 - 183.0), 10_000_000.0, WGS84_F, GRS80_A))
        }
        _ => None,
    }
}

/// Forward Transverse Mercator (Krüger 6th-order conformal series): `(lon, lat) deg -> (E, N) m`.
fn tm_forward(lon_deg: f64, lat_deg: f64, lon0_deg: f64, fn_: f64, f: f64, a: f64) -> (f64, f64) {
    let n = f / (2.0 - f);
    let n2 = n * n;
    let n3 = n2 * n;
    let n4 = n2 * n2;
    let a_rect = (a / (1.0 + n)) * (1.0 + n2 / 4.0 + n4 / 64.0);
    let alpha1 = n / 2.0 - 2.0 / 3.0 * n2 + 5.0 / 16.0 * n3 + 41.0 / 180.0 * n4;
    let alpha2 = 13.0 / 48.0 * n2 - 3.0 / 5.0 * n3 + 557.0 / 1440.0 * n4;
    let alpha3 = 61.0 / 240.0 * n3 - 103.0 / 140.0 * n4;
    let alpha4 = 49561.0 / 161280.0 * n4;

    let phi = lat_deg.to_radians();
    let lam = (lon_deg - lon0_deg).to_radians();
    let e_sq = f * (2.0 - f);
    let e = e_sq.sqrt();
    let sin_phi = phi.sin();
    let t = (phi.tan().asinh() - e * (e * sin_phi).atanh()).sinh();
    let xi_p = t.atan2(lam.cos());
    let eta_p = (lam.sin() / (1.0 + t * t).sqrt()).atanh();

    let xi = xi_p
        + alpha1 * (2.0 * xi_p).sin() * (2.0 * eta_p).cosh()
        + alpha2 * (4.0 * xi_p).sin() * (4.0 * eta_p).cosh()
        + alpha3 * (6.0 * xi_p).sin() * (6.0 * eta_p).cosh()
        + alpha4 * (8.0 * xi_p).sin() * (8.0 * eta_p).cosh();
    let eta = eta_p
        + alpha1 * (2.0 * xi_p).cos() * (2.0 * eta_p).sinh()
        + alpha2 * (4.0 * xi_p).cos() * (4.0 * eta_p).sinh()
        + alpha3 * (6.0 * xi_p).cos() * (6.0 * eta_p).sinh()
        + alpha4 * (8.0 * xi_p).cos() * (8.0 * eta_p).sinh();

    (500_000.0 + TM_K0 * a_rect * eta, fn_ + TM_K0 * a_rect * xi)
}

/// Inverse Transverse Mercator (Krüger 6th-order conformal series): `(E, N) m -> (lon, lat) deg`.
fn tm_inverse(easting: f64, northing: f64, lon0_deg: f64, fn_: f64, f: f64, a: f64) -> (f64, f64) {
    let n = f / (2.0 - f);
    let n2 = n * n;
    let n3 = n2 * n;
    let n4 = n2 * n2;
    let a_rect = (a / (1.0 + n)) * (1.0 + n2 / 4.0 + n4 / 64.0);
    let beta1 = n / 2.0 - 2.0 / 3.0 * n2 + 37.0 / 96.0 * n3 - n4 / 360.0;
    let beta2 = n2 / 48.0 + n3 / 15.0 - 437.0 / 1440.0 * n4;
    let beta3 = 17.0 / 480.0 * n3 - 37.0 / 840.0 * n4;
    let beta4 = 4397.0 / 161280.0 * n4;

    let xi = (northing - fn_) / (TM_K0 * a_rect);
    let eta = (easting - 500_000.0) / (TM_K0 * a_rect);
    let xi_p = xi
        - beta1 * (2.0 * xi).sin() * (2.0 * eta).cosh()
        - beta2 * (4.0 * xi).sin() * (4.0 * eta).cosh()
        - beta3 * (6.0 * xi).sin() * (6.0 * eta).cosh()
        - beta4 * (8.0 * xi).sin() * (8.0 * eta).cosh();
    let eta_p = eta
        - beta1 * (2.0 * xi).cos() * (2.0 * eta).sinh()
        - beta2 * (4.0 * xi).cos() * (4.0 * eta).sinh()
        - beta3 * (6.0 * xi).cos() * (6.0 * eta).sinh()
        - beta4 * (8.0 * xi).cos() * (8.0 * eta).sinh();

    let chi = (xi_p.sin() / eta_p.cosh()).asin();
    let lam = eta_p.sinh().atan2(xi_p.cos());

    let d1 = 2.0 * n - 2.0 / 3.0 * n2 - 2.0 * n3 + 116.0 / 45.0 * n4;
    let d2 = 7.0 / 3.0 * n2 - 8.0 / 5.0 * n3 - 227.0 / 45.0 * n4;
    let d3 = 56.0 / 15.0 * n3 - 136.0 / 35.0 * n4;
    let d4 = 4279.0 / 630.0 * n4;
    let phi = chi
        + d1 * (2.0 * chi).sin()
        + d2 * (4.0 * chi).sin()
        + d3 * (6.0 * chi).sin()
        + d4 * (8.0 * chi).sin();

    (lon0_deg + lam.to_degrees(), phi.to_degrees())
}

/// Convert geographic `(lon_deg, lat_deg)` into the target EPSG CRS coordinates.
pub fn lonlat_to_epsg(lon_deg: f64, lat_deg: f64, epsg: u32) -> Result<(f64, f64), GeoTiffError> {
    if !lon_deg.is_finite() || !lat_deg.is_finite() {
        return Err(GeoTiffError::InvalidGrid("non-finite lon/lat".into()));
    }
    match epsg {
        4326 | 7844 => Ok((lon_deg, lat_deg)),
        3857 => {
            let lat = lat_deg.clamp(-WEB_MERCATOR_MAX_LAT, WEB_MERCATOR_MAX_LAT);
            let x = GRS80_A * lon_deg.to_radians();
            let y = GRS80_A * (std::f64::consts::FRAC_PI_4 + 0.5 * lat.to_radians()).tan().ln();
            Ok((x, y))
        }
        other => {
            if let Some((lon0, fn_, f, a)) = tm_params(other) {
                Ok(tm_forward(lon_deg, lat_deg, lon0, fn_, f, a))
            } else {
                Err(GeoTiffError::UnsupportedCrs(other))
            }
        }
    }
}

/// Convert projected or geographic EPSG coordinates back to `(lon_deg, lat_deg)`.
pub fn epsg_to_lonlat(x: f64, y: f64, epsg: u32) -> Result<(f64, f64), GeoTiffError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(GeoTiffError::InvalidGrid("non-finite CRS coordinate".into()));
    }
    match epsg {
        4326 | 7844 => Ok((x, y)),
        3857 => {
            let lon = (x / GRS80_A).to_degrees();
            let lat = (2.0 * (y / GRS80_A).exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees();
            Ok((lon, lat))
        }
        other => {
            if let Some((lon0, fn_, f, a)) = tm_params(other) {
                Ok(tm_inverse(x, y, lon0, fn_, f, a))
            } else {
                Err(GeoTiffError::UnsupportedCrs(other))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Datum {
    Wgs84,
    Gda2020,
}

fn epsg_datum(epsg: u32) -> Result<Datum, GeoTiffError> {
    match epsg {
        4326 | 3857 | 32601..=32660 | 32701..=32760 => Ok(Datum::Wgs84),
        7844 | 7849..=7856 => Ok(Datum::Gda2020),
        other => Err(GeoTiffError::UnsupportedCrs(other)),
    }
}

/// Transform a coordinate `(x, y)` from `src_epsg` to `dst_epsg` within the same datum.
///
/// Cross-datum transforms (e.g. `EPSG:4326` WGS84 ensemble ↔ `EPSG:7844` GDA2020/ITRF2014@2020.0)
/// require an explicit epoch/time-dependent 14-parameter realization and are rejected fail-closed
/// with `GeoTiffError::UnsupportedDatumTransform` rather than silently aliasing datums.
pub fn crs_to_epsg_transform(
    x: f64,
    y: f64,
    src_epsg: u32,
    dst_epsg: u32,
) -> Result<(f64, f64), GeoTiffError> {
    if src_epsg == dst_epsg {
        return Ok((x, y));
    }
    if epsg_datum(src_epsg)? != epsg_datum(dst_epsg)? {
        return Err(GeoTiffError::UnsupportedDatumTransform { src_epsg, dst_epsg });
    }
    let (lon, lat) = epsg_to_lonlat(x, y, src_epsg)?;
    lonlat_to_epsg(lon, lat, dst_epsg)
}
