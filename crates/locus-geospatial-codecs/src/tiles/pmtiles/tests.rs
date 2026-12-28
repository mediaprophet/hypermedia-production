// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Round-trip and fail-closed unit tests for PMTiles v3 127-byte headers, columnar SoA directories,
//! Hilbert pyramid IDs, recursive leaf directories, and bounded Gzip/Brotli/Zstd decompression.

use super::*;

/// Authentic RFC 7932 Brotli (`brotli -q 9`) compression of
/// `b"PMTiles-v3-Brotli-Spec-Fixture:Cotter-River-MVT-Layer!"` repeated 12 times (648 bytes -> 61 bytes).
#[cfg(all(feature = "pmtiles-brotli", feature = "pmtiles-zstd"))]
const BROTLI_FIXTURE_648B: &[u8] = &[
    31, 135, 2, 0, 196, 39, 239, 71, 188, 243, 71, 179, 97, 82, 253, 246, 136, 172, 144, 10, 172,
    227, 114, 129, 77, 250, 169, 62, 241, 80, 240, 99, 189, 166, 30, 241, 86, 151, 208, 253, 119,
    221, 71, 205, 196, 122, 93, 245, 129, 168, 127, 132, 129, 205, 18, 152, 252, 175, 15, 50, 1,
];

/// Builds a valid RFC 8878 Zstandard single-segment frame (Raw_Block or RLE_Block).
#[cfg(all(feature = "pmtiles-brotli", feature = "pmtiles-zstd"))]
fn build_zstd_raw_frame(payload: &[u8]) -> Vec<u8> {
    assert!(payload.len() <= 131_072);
    let mut frame = Vec::with_capacity(12 + payload.len());
    // Zstandard magic 0xFD2FB528 LE
    frame.extend_from_slice(&[0x28, 0xB5, 0x2F, 0xFD]);
    // Frame_Header_Descriptor: FCS_Field_Size=4 bytes (0b10 << 6), Single_Segment=1 (1 << 5) => 0xA0
    frame.push(0xA0);
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    // Block_Header (3 bytes LE): Last_Block=1, Block_Type=0 (Raw_Block), Block_Size = payload.len()
    let bh = 1u32 | ((payload.len() as u32) << 3);
    frame.push((bh & 0xFF) as u8);
    frame.push(((bh >> 8) & 0xFF) as u8);
    frame.push(((bh >> 16) & 0xFF) as u8);
    frame.extend_from_slice(payload);
    frame
}

/// Builds a valid 13-byte RFC 8878 Zstandard RLE frame expanding to `repeat_len` copies of `byte`.
#[cfg(all(feature = "pmtiles-brotli", feature = "pmtiles-zstd"))]
fn build_zstd_rle_frame(byte: u8, repeat_len: u32) -> Vec<u8> {
    assert!(repeat_len <= 131_072);
    let mut frame = Vec::with_capacity(13);
    frame.extend_from_slice(&[0x28, 0xB5, 0x2F, 0xFD]);
    frame.push(0xA0);
    frame.extend_from_slice(&repeat_len.to_le_bytes());
    // Last_Block=1, Block_Type=1 (RLE_Block) => low 3 bits = 0b011 = 3
    let bh = 3u32 | (repeat_len << 3);
    frame.push((bh & 0xFF) as u8);
    frame.push(((bh >> 8) & 0xFF) as u8);
    frame.push(((bh >> 16) & 0xFF) as u8);
    frame.push(byte);
    frame
}

#[test]
fn pmtiles_v3_hilbert_tile_id_roundtrip() {
    assert_eq!(zxy_to_tile_id(0, 0, 0), 0);
    assert_eq!(zxy_to_tile_id(1, 0, 0), 1);
    assert_eq!(zxy_to_tile_id(1, 0, 1), 2);
    assert_eq!(zxy_to_tile_id(1, 1, 1), 3);
    assert_eq!(zxy_to_tile_id(1, 1, 0), 4);
    assert_eq!(zxy_to_tile_id(2, 0, 0), 5);

    for (z, x, y) in [(0, 0, 0), (1, 1, 0), (4, 11, 7), (12, 3742, 2471), (16, 60120, 39812)] {
        let id = zxy_to_tile_id(z, x, y);
        assert_eq!(tile_id_to_zxy(id), Some((z, x, y)));
    }
}

#[test]
fn pmtiles_v3_columnar_soa_directory_distinguishes_from_interleaved() {
    // 3 entries with contiguous offsets (entries 1 and 2 encode offset varint 0!)
    let entries = vec![
        PmTilesEntry {
            tile_id: 5,
            offset: 0,
            length: 100,
            run_length: 1,
        },
        PmTilesEntry {
            tile_id: 8,
            offset: 100,
            length: 250,
            run_length: 2,
        },
        PmTilesEntry {
            tile_id: 21,
            offset: 350,
            length: 64,
            run_length: 1,
        },
    ];
    let encoded = encode_pmtiles_directory(&entries).expect("encode SoA directory");
    // Expected exact PMTiles v3 SoA bytes:
    // num_entries = 3 -> [3]
    // tile_id deltas: 5, 3, 13 -> [5, 3, 13]
    // run_lengths: 1, 2, 1 -> [1, 2, 1]
    // lengths: 100, 250 (0xFA, 0x01), 64 -> [100, 250, 1, 64]
    // offsets: 0+1=1, contiguous=0, contiguous=0 -> [1, 0, 0]
    assert_eq!(
        encoded,
        vec![3, 5, 3, 13, 1, 2, 1, 100, 250, 1, 64, 1, 0, 0]
    );

    let decoded = decode_pmtiles_directory_checked(&encoded).expect("decode SoA directory");
    assert_eq!(decoded, entries);

    // Reject illegal raw_offset == 0 on entry 0
    let invalid_first_offset = vec![1, 0, 1, 64, 0];
    assert!(decode_pmtiles_directory_checked(&invalid_first_offset).is_err());
}

#[test]
fn pmtiles_v3_127b_gzip_archive_with_leaf_directories_roundtrips() {
    let tiles = vec![
        (10u8, 935u32, 614u32, b"cotter-z10-mvt-payload".to_vec()),
        (12, 3742, 2457, b"cotter-z12-river-payload".to_vec()),
        (12, 3743, 2457, b"cotter-z12-river-payload".to_vec()), // identical payload -> deduplicated!
        (13, 7484, 4914, b"cotter-z13-roads-payload".to_vec()),
        (14, 14968, 9828, b"cotter-z14-buildings-payload".to_vec()),
    ];
    let opts = PmTilesWriteOptions {
        tile_type: TileType::Mvt,
        internal_compression: Compression::Gzip,
        tile_compression: Compression::Gzip,
        min_zoom: 10,
        max_zoom: 14,
        bounds_wsen: [148.93, -35.335, 148.96, -35.315],
        center_lon_lat_zoom: (148.948, -35.324, 12),
        metadata_json: br#"{"name":"cotter-bend-vector","vector_layers":[{"id":"waterway"}]}"#.to_vec(),
        max_root_entries: 2, // Force leaf directory splitting & recursive lookup!
    };

    let archive = write_pmtiles_v3_zxy(&tiles, &opts).expect("write PMTiles v3 gzip archive");
    assert!(archive.len() > 127);
    assert_eq!(&archive[0..8], b"PMTiles\x03");

    let hdr = parse_pmtiles_header(&archive).expect("parse 127 B header");
    assert_eq!(hdr.root_dir_offset, 127);
    assert_eq!(hdr.internal_compression, Compression::Gzip);
    assert_eq!(hdr.tile_compression, Compression::Gzip);
    assert_eq!(hdr.tile_type, TileType::Mvt);
    assert_eq!(hdr.addressed_tiles_count, 5);
    assert_eq!(hdr.tile_contents_count, 4, "duplicate payload deduplicated");
    assert!(hdr.leaf_dirs_len > 0, "leaf directories emitted");
    assert!((hdr.center_lon - 148.948).abs() < 1e-6);
    assert!((hdr.center_lat - (-35.324)).abs() < 1e-6);

    let meta = read_pmtiles_metadata(&archive, 65_536).expect("read gzip metadata");
    assert!(std::str::from_utf8(&meta).unwrap().contains("cotter-bend-vector"));

    for (z, x, y, expected) in &tiles {
        let fetched = read_pmtiles_tile(&archive, *z, *x, *y)
            .expect("tile lookup ok")
            .expect("tile found via leaf directory");
        assert_eq!(&fetched, expected);
    }
    assert_eq!(read_pmtiles_tile(&archive, 5, 1, 1).unwrap(), None);
}

#[cfg(all(feature = "pmtiles-brotli", feature = "pmtiles-zstd"))]
#[test]
fn pmtiles_v3_brotli_and_zstd_decompression_and_bomb_caps() {
    // 1. Authentic RFC 7932 Brotli decompression & bomb cap
    let expected_brotli = b"PMTiles-v3-Brotli-Spec-Fixture:Cotter-River-MVT-Layer!".repeat(12);
    let dec_br = decompress_pmtiles_payload(BROTLI_FIXTURE_648B, Compression::Brotli, 2048)
        .expect("brotli decompress");
    assert_eq!(dec_br, expected_brotli);
    assert!(
        decompress_pmtiles_payload(BROTLI_FIXTURE_648B, Compression::Brotli, 256).is_err(),
        "Brotli payload exceeding cap must fail closed"
    );

    // 2. Zstd archive (zstd-compressed SoA directory + zstd-compressed tile payload)
    let tile_payload = b"zstd-mvt-tile-payload-cotter-bend";
    let tile_zstd = build_zstd_raw_frame(tile_payload);
    let tile_id = zxy_to_tile_id(11, 1871, 1228);
    let raw_dir = encode_pmtiles_directory(&[PmTilesEntry {
        tile_id,
        offset: 0,
        length: tile_zstd.len() as u32,
        run_length: 1,
    }])
    .unwrap();
    let dir_zstd = build_zstd_raw_frame(&raw_dir);

    let hdr = PmTilesHeader {
        root_dir_offset: 127,
        root_dir_len: dir_zstd.len() as u64,
        metadata_offset: 127 + dir_zstd.len() as u64,
        metadata_len: 0,
        leaf_dirs_offset: 127 + dir_zstd.len() as u64,
        leaf_dirs_len: 0,
        tile_data_offset: 127 + dir_zstd.len() as u64,
        tile_data_len: tile_zstd.len() as u64,
        addressed_tiles_count: 1,
        tile_entries_count: 1,
        tile_contents_count: 1,
        internal_compression: Compression::Zstd,
        tile_compression: Compression::Zstd,
        tile_type: TileType::Mvt,
        min_zoom: 11,
        max_zoom: 11,
        ..PmTilesHeader::default()
    };
    let mut zstd_archive = encode_pmtiles_header(&hdr).to_vec();
    zstd_archive.extend_from_slice(&dir_zstd);
    zstd_archive.extend_from_slice(&tile_zstd);

    let fetched = read_pmtiles_tile(&zstd_archive, 11, 1871, 1228)
        .expect("zstd archive read")
        .expect("zstd tile present");
    assert_eq!(fetched, tile_payload);

    // 3. Zstd & Gzip decompression bomb protection
    let zstd_bomb = build_zstd_rle_frame(b'Z', 65_536);
    assert_eq!(
        decompress_pmtiles_payload(&zstd_bomb, Compression::Zstd, 100_000)
            .unwrap()
            .len(),
        65_536
    );
    assert!(
        decompress_pmtiles_payload(&zstd_bomb, Compression::Zstd, 4096).is_err(),
        "Zstd RLE bomb must fail closed at 4096-byte cap"
    );

    let gzip_bomb = compress_pmtiles_gzip(&vec![0u8; 65_536]).unwrap();
    assert!(
        decompress_pmtiles_payload(&gzip_bomb, Compression::Gzip, 4096).is_err(),
        "Gzip bomb must fail closed at 4096-byte cap"
    );
}
