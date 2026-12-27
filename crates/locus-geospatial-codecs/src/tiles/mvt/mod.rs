// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Mapbox Vector Tile (MVT 2.1) `.pbf` protobuf decoder, encoder, geometry command codec,
//! shoelace signed-area ring winding classifier, and layer extent scaling.

mod geom;
mod proto;
#[cfg(test)]
mod tests;

pub use geom::{
    decode_mvt_geometry, decode_mvt_geometry_scaled, encode_mvt_geometry,
    encode_mvt_geometry_scaled, shoelace_signed_area,
};
pub use proto::{decode_mvt_tile, encode_mvt_tile};

use crate::geometry::Geometry;
use serde::{Deserialize, Serialize};

/// Default MVT layer coordinate extent per MVT 2.1 specification §4.1.
pub const DEFAULT_MVT_EXTENT: u32 = 4096;

/// MVT `GeomType` enum per MVT 2.1 specification §4.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MvtGeomType {
    Unknown = 0,
    Point = 1,
    LineString = 2,
    Polygon = 3,
}

impl MvtGeomType {
    pub fn from_u64(v: u64) -> Self {
        match v {
            1 => Self::Point,
            2 => Self::LineString,
            3 => Self::Polygon,
            _ => Self::Unknown,
        }
    }
}

/// Typed MVT feature property value covering all 7 protobuf `Tile.Value` variants.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MvtValue {
    String(String),
    Float(f32),
    Double(f64),
    Int(i64),
    Uint(u64),
    Sint(i64),
    Bool(bool),
}

impl MvtValue {
    /// Converts the typed property value to a human-readable string representation.
    pub fn to_display_string(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Float(v) => format!("{v}"),
            Self::Double(v) => format!("{v}"),
            Self::Int(v) => format!("{v}"),
            Self::Uint(v) => format!("{v}"),
            Self::Sint(v) => format!("{v}"),
            Self::Bool(v) => format!("{v}"),
        }
    }
}

/// A decoded or authored Mapbox Vector Tile feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MvtFeature {
    pub id: Option<u64>,
    pub geom_type: MvtGeomType,
    pub geometry: Option<Geometry>,
    pub properties: Vec<(String, MvtValue)>,
    pub tags: Vec<(String, String)>,
}

impl MvtFeature {
    /// Constructs a new [`MvtFeature`] from a [`Geometry`] and typed properties,
    /// populating `geom_type` and stringified `tags` automatically.
    pub fn new(
        id: Option<u64>,
        geometry: Geometry,
        properties: Vec<(String, MvtValue)>,
    ) -> Self {
        let geom_type = match &geometry {
            Geometry::Point(_) | Geometry::PointZ(_) | Geometry::MultiPoint(_) => {
                MvtGeomType::Point
            }
            Geometry::LineString(_)
            | Geometry::LineStringZ(_)
            | Geometry::MultiLineString(_) => MvtGeomType::LineString,
            Geometry::Polygon(_) | Geometry::MultiPolygon(_) => MvtGeomType::Polygon,
            Geometry::GeometryCollection(_) => MvtGeomType::Unknown,
        };
        let tags = properties
            .iter()
            .map(|(k, v)| (k.clone(), v.to_display_string()))
            .collect();
        Self {
            id,
            geom_type,
            geometry: Some(geometry),
            properties,
            tags,
        }
    }
}

/// A decoded or authored Mapbox Vector Tile layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MvtLayer {
    pub version: u32,
    pub name: String,
    pub extent: u32,
    pub features: Vec<MvtFeature>,
}

impl MvtLayer {
    pub fn new(name: impl Into<String>, extent: u32, features: Vec<MvtFeature>) -> Self {
        Self {
            version: 2,
            name: name.into(),
            extent: if extent == 0 {
                DEFAULT_MVT_EXTENT
            } else {
                extent
            },
            features,
        }
    }
}

/// A complete Mapbox Vector Tile containing zero or more named layers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MvtTile {
    pub layers: Vec<MvtLayer>,
}

/// Decodes an MVT zigzag-encoded integer parameter: `(n >> 1) ^ -(n & 1)`.
#[inline]
pub fn decode_zigzag(n: u32) -> i32 {
    ((n >> 1) as i32) ^ (-((n & 1) as i32))
}

/// Encodes a signed 32-bit integer parameter using MVT zigzag encoding: `(v << 1) ^ (v >> 31)`.
#[inline]
pub fn encode_zigzag(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

#[inline]
pub(crate) fn decode_zigzag_i64(n: u64) -> i64 {
    ((n >> 1) as i64) ^ (-((n & 1) as i64))
}

#[inline]
pub(crate) fn encode_zigzag_i64(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}
