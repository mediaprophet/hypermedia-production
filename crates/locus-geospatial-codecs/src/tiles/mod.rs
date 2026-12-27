// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Cloud-native and tiled map codecs (PMTiles v3 & Mapbox Vector Tiles 2.1 `.pbf`).

pub mod mvt;
pub mod pmtiles;

pub use mvt::{
    DEFAULT_MVT_EXTENT, MvtFeature, MvtGeomType, MvtLayer, MvtTile, MvtValue,
    decode_mvt_geometry, decode_mvt_geometry_scaled, decode_mvt_tile, decode_zigzag,
    encode_mvt_geometry, encode_mvt_geometry_scaled, encode_mvt_tile, encode_zigzag,
    shoelace_signed_area,
};
pub use pmtiles::{
    Compression, DEFAULT_MAX_DECOMPRESSED_BYTES, MAX_PMTILES_DIR_ENTRIES, PmTilesEntry,
    PmTilesHeader, PmTilesWriteOptions, TileType, compress_pmtiles_gzip,
    decode_pmtiles_directory, decode_pmtiles_directory_checked, decompress_pmtiles_payload,
    encode_pmtiles_directory, encode_pmtiles_header, find_pmtiles_entry, parse_pmtiles_header,
    read_pmtiles_metadata, read_pmtiles_tile, read_pmtiles_tile_by_id, tile_id_to_zxy,
    write_pmtiles_v3_archive, write_pmtiles_v3_zxy, zxy_to_tile_id,
};
