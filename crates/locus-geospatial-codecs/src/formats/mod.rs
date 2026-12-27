// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Geospatial container and exchange file format codecs.

pub mod filegdb;
pub mod kml;
pub mod landxml;
pub mod lidar;
pub mod mapinfo;

pub use filegdb::{FileGdbShapeType, parse_filegdb_geometry};
pub use kml::{KmlPlacemark, parse_kml, serialize_kml};
pub use landxml::{AlignmentElement, CivilAlignment, TinSurface, parse_landxml};
pub use lidar::{
    LASZIP_RECORD_ID, LASZIP_USER_ID, LasHeader, LasPoint, LasVlr, decode_laz_points_checked,
    encode_las14_points, encode_laz_points, parse_las_crs_wkt, parse_las_header,
    parse_las_or_laz_points_checked, parse_las_points, parse_las_vlrs, parse_laszip_vlr,
};
pub use mapinfo::{MapInfoDataset, MifColumn, parse_mif_mid};
