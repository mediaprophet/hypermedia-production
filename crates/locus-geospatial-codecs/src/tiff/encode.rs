// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust Classic TIFF (`42`), BigTIFF (`43`), and Cloud-Optimized GeoTIFF (COG) encoder.

use super::decompress::compress_chunk;
use super::ifd::TiffFieldType;
use super::predictor::apply_predictor;
use super::{tags, ByteOrder, CompressionScheme, Photometric, Predictor, SampleFormat, TiffError};

/// Optional extra tag appended to IFD0 (used by GeoTIFF encoder for GeoKeys, scales, nodata, etc.).
#[derive(Debug, Clone)]
pub struct ExtraTag {
    pub tag: u16,
    pub field_type: TiffFieldType,
    pub count: u64,
    pub payload: Vec<u8>,
}

/// One overview image level appended to a COG IFD pyramid.
#[derive(Debug, Clone)]
pub struct TiffOverviewLevel {
    pub width: u32,
    pub height: u32,
    pub raw_samples: Vec<u8>,
}

/// Configuration for encoding Classic TIFF, BigTIFF, or tiled COG archives.
#[derive(Debug, Clone)]
pub struct TiffEncodeOptions {
    pub byte_order: ByteOrder,
    pub bigtiff: bool,
    pub width: u32,
    pub height: u32,
    pub samples_per_pixel: u16,
    pub bits_per_sample: u16,
    pub sample_format: SampleFormat,
    pub photometric: Photometric,
    pub compression: CompressionScheme,
    pub predictor: Predictor,
    /// When `Some((tw, th))`, encodes tiled layout; otherwise encodes single-strip or striped.
    pub tile_size: Option<(u32, u32)>,
    pub extra_tags: Vec<ExtraTag>,
}

impl Default for TiffEncodeOptions {
    fn default() -> Self {
        Self {
            byte_order: ByteOrder::Little,
            bigtiff: false,
            width: 0,
            height: 0,
            samples_per_pixel: 1,
            bits_per_sample: 8,
            sample_format: SampleFormat::UInt,
            photometric: Photometric::BlackIsZero,
            compression: CompressionScheme::None,
            predictor: Predictor::None,
            tile_size: None,
            extra_tags: Vec::new(),
        }
    }
}

/// Encode a single-IFD Classic TIFF (`42`) file.
pub fn encode_tiff_classic(raw_samples: &[u8], opts: &TiffEncodeOptions) -> Result<Vec<u8>, TiffError> {
    let mut o = opts.clone();
    o.bigtiff = false;
    encode_internal(raw_samples, &o, &[])
}

/// Encode a single-IFD BigTIFF (`43`) file.
pub fn encode_tiff_bigtiff(raw_samples: &[u8], opts: &TiffEncodeOptions) -> Result<Vec<u8>, TiffError> {
    let mut o = opts.clone();
    o.bigtiff = true;
    encode_internal(raw_samples, &o, &[])
}

/// Encode a Cloud-Optimized GeoTIFF (COG): tiled layout with ALL IFD tables, tag payloads,
/// and overview pyramid IFDs strictly preceding all compressed tile payloads.
pub fn encode_cog_tiff(
    base_samples: &[u8],
    overviews: &[TiffOverviewLevel],
    opts: &TiffEncodeOptions,
) -> Result<Vec<u8>, TiffError> {
    let mut o = opts.clone();
    if o.tile_size.is_none() {
        o.tile_size = Some((256, 256));
    }
    encode_internal(base_samples, &o, overviews)
}

struct BuiltLevel {
    width: u32,
    height: u32,
    new_subfile_type: u32,
    is_tiled: bool,
    chunk_w: u32,
    chunk_h: u32,
    chunks: Vec<Vec<u8>>,
    extra_tags: Vec<ExtraTag>,
}

fn build_chunks(
    raw_samples: &[u8],
    width: u32,
    height: u32,
    opts: &TiffEncodeOptions,
) -> Result<(bool, u32, u32, Vec<Vec<u8>>), TiffError> {
    let w = width as usize;
    let h = height as usize;
    let spp = usize::from(opts.samples_per_pixel);
    let bps = usize::from(opts.bits_per_sample).div_ceil(8);
    let expected = w
        .checked_mul(h)
        .and_then(|v| v.checked_mul(spp))
        .and_then(|v| v.checked_mul(bps))
        .ok_or_else(|| TiffError::EncodeError("image byte size overflow".into()))?;
    if raw_samples.len() != expected {
        return Err(TiffError::EncodeError(format!(
            "raw sample buffer {} != expected {}",
            raw_samples.len(),
            expected
        )));
    }
    let (is_tiled, cw, ch) = match opts.tile_size {
        Some((tw, th)) if tw > 0 && th > 0 => (true, tw, th),
        _ => (false, width, height),
    };
    let cw_u = cw as usize;
    let ch_u = ch as usize;
    let across = width.div_ceil(cw) as usize;
    let down = height.div_ceil(ch) as usize;
    let mut chunks = Vec::with_capacity(across * down);

    for cy in 0..down {
        for cx in 0..across {
            let mut tile = vec![0u8; cw_u * ch_u * spp * bps];
            let copy_w = (w - cx * cw_u).min(cw_u);
            let copy_h = (h - cy * ch_u).min(ch_u);
            for ry in 0..copy_h {
                let sy = cy * ch_u + ry;
                let src_off = (sy * w + cx * cw_u) * spp * bps;
                let dst_off = ry * cw_u * spp * bps;
                let n = copy_w * spp * bps;
                tile[dst_off..dst_off + n].copy_from_slice(&raw_samples[src_off..src_off + n]);
            }
            if opts.predictor != Predictor::None {
                apply_predictor(
                    &mut tile,
                    opts.predictor,
                    cw_u,
                    spp,
                    bps,
                    opts.byte_order == ByteOrder::Little,
                )?;
            }
            chunks.push(compress_chunk(opts.compression, &tile)?);
        }
    }
    Ok((is_tiled, cw, ch, chunks))
}

struct PendingEntry {
    tag: u16,
    field_type: TiffFieldType,
    count: u64,
    payload: Vec<u8>,
}

fn encode_u16_vec(bo: ByteOrder, vals: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 2);
    for &v in vals {
        bo.write_u16(&mut out, v);
    }
    out
}

fn encode_u32_vec(bo: ByteOrder, vals: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 4);
    for &v in vals {
        bo.write_u32(&mut out, v);
    }
    out
}

fn encode_u64_vec(bo: ByteOrder, vals: &[u64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 8);
    for &v in vals {
        bo.write_u64(&mut out, v);
    }
    out
}

fn encode_internal(
    base_samples: &[u8],
    opts: &TiffEncodeOptions,
    overviews: &[TiffOverviewLevel],
) -> Result<Vec<u8>, TiffError> {
    if opts.width == 0 || opts.height == 0 || opts.samples_per_pixel == 0 {
        return Err(TiffError::EncodeError("invalid zero image dimensions".into()));
    }
    let bo = opts.byte_order;
    let big = opts.bigtiff;
    let inline_cap = if big { 8usize } else { 4usize };
    let header_len = if big { 16usize } else { 8usize };
    let count_len = if big { 8usize } else { 2usize };
    let entry_len = if big { 20usize } else { 12usize };
    let next_len = if big { 8usize } else { 4usize };

    let mut levels = Vec::with_capacity(1 + overviews.len());
    let (is_tiled, cw, ch, chunks) = build_chunks(base_samples, opts.width, opts.height, opts)?;
    levels.push(BuiltLevel {
        width: opts.width,
        height: opts.height,
        new_subfile_type: 0,
        is_tiled,
        chunk_w: cw,
        chunk_h: ch,
        chunks,
        extra_tags: opts.extra_tags.clone(),
    });
    for ov in overviews {
        let (it, ocw, och, ochunks) = build_chunks(&ov.raw_samples, ov.width, ov.height, opts)?;
        levels.push(BuiltLevel {
            width: ov.width,
            height: ov.height,
            new_subfile_type: 1,
            is_tiled: it,
            chunk_w: ocw,
            chunk_h: och,
            chunks: ochunks,
            extra_tags: Vec::new(),
        });
    }

    // Build sorted tag lists per IFD; use placeholder offsets first to compute exact COG layout.
    let mut ifd_entries: Vec<Vec<PendingEntry>> = Vec::with_capacity(levels.len());
    for lvl in &levels {
        let spp = usize::from(opts.samples_per_pixel);
        let bps_vec = vec![opts.bits_per_sample; spp];
        let fmt_vec = vec![opts.sample_format.to_tag(); spp];
        let cnt_vec: Vec<u64> = lvl.chunks.iter().map(|c| c.len() as u64).collect();
        let off_zeros = vec![0u64; lvl.chunks.len()];
        let (off_tag, cnt_tag) = if lvl.is_tiled {
            (tags::TILE_OFFSETS, tags::TILE_BYTE_COUNTS)
        } else {
            (tags::STRIP_OFFSETS, tags::STRIP_BYTE_COUNTS)
        };
        let off_type = if big { TiffFieldType::Long8 } else { TiffFieldType::Long };
        let cnt_type = if big { TiffFieldType::Long8 } else { TiffFieldType::Long };

        let mut list = vec![
            PendingEntry { tag: tags::NEW_SUBFILE_TYPE, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.new_subfile_type]) },
            PendingEntry { tag: tags::IMAGE_WIDTH, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.width]) },
            PendingEntry { tag: tags::IMAGE_LENGTH, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.height]) },
            PendingEntry { tag: tags::BITS_PER_SAMPLE, field_type: TiffFieldType::Short, count: spp as u64, payload: encode_u16_vec(bo, &bps_vec) },
            PendingEntry { tag: tags::COMPRESSION, field_type: TiffFieldType::Short, count: 1, payload: encode_u16_vec(bo, &[opts.compression.to_tag()]) },
            PendingEntry { tag: tags::PHOTOMETRIC_INTERPRETATION, field_type: TiffFieldType::Short, count: 1, payload: encode_u16_vec(bo, &[opts.photometric.to_tag()]) },
            PendingEntry { tag: tags::SAMPLES_PER_PIXEL, field_type: TiffFieldType::Short, count: 1, payload: encode_u16_vec(bo, &[opts.samples_per_pixel]) },
            PendingEntry { tag: tags::PLANAR_CONFIGURATION, field_type: TiffFieldType::Short, count: 1, payload: encode_u16_vec(bo, &[1]) },
            PendingEntry { tag: tags::PREDICTOR, field_type: TiffFieldType::Short, count: 1, payload: encode_u16_vec(bo, &[opts.predictor.to_tag()]) },
            PendingEntry { tag: tags::SAMPLE_FORMAT, field_type: TiffFieldType::Short, count: spp as u64, payload: encode_u16_vec(bo, &fmt_vec) },
        ];
        if lvl.is_tiled {
            list.push(PendingEntry { tag: tags::TILE_WIDTH, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.chunk_w]) });
            list.push(PendingEntry { tag: tags::TILE_LENGTH, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.chunk_h]) });
        } else {
            list.push(PendingEntry { tag: tags::ROWS_PER_STRIP, field_type: TiffFieldType::Long, count: 1, payload: encode_u32_vec(bo, &[lvl.chunk_h]) });
        }
        list.push(PendingEntry {
            tag: off_tag,
            field_type: off_type,
            count: off_zeros.len() as u64,
            payload: if big { encode_u64_vec(bo, &off_zeros) } else { encode_u32_vec(bo, &vec![0u32; off_zeros.len()]) },
        });
        list.push(PendingEntry {
            tag: cnt_tag,
            field_type: cnt_type,
            count: cnt_vec.len() as u64,
            payload: if big { encode_u64_vec(bo, &cnt_vec) } else {
                let u32c: Result<Vec<u32>, _> = cnt_vec.iter().map(|&v| u32::try_from(v)).collect();
                encode_u32_vec(bo, &u32c.map_err(|_| TiffError::EncodeError("chunk > 4 GiB requires BigTIFF".into()))?)
            },
        });
        for ex in &lvl.extra_tags {
            list.push(PendingEntry {
                tag: ex.tag,
                field_type: ex.field_type,
                count: ex.count,
                payload: ex.payload.clone(),
            });
        }
        list.sort_by_key(|e| e.tag);
        ifd_entries.push(list);
    }

    // Pass 1: compute IFD offsets, out-of-line tag payload offsets, and tile data start.
    let mut cursor = header_len as u64;
    let mut ifd_offsets = Vec::with_capacity(levels.len());
    for entries in &ifd_entries {
        ifd_offsets.push(cursor);
        cursor += (count_len + entries.len() * entry_len + next_len) as u64;
    }
    let mut ext_offsets: Vec<Vec<u64>> = Vec::with_capacity(levels.len());
    for entries in &ifd_entries {
        let mut per_entry = Vec::with_capacity(entries.len());
        for e in entries {
            if e.payload.len() > inline_cap {
                if cursor % 2 == 1 { cursor += 1; }
                per_entry.push(cursor);
                cursor += e.payload.len() as u64;
            } else {
                per_entry.push(0);
            }
        }
        ext_offsets.push(per_entry);
    }
    // Align tile payload region to 8 bytes.
    if cursor % 8 != 0 { cursor += 8 - (cursor % 8); }
    let mut chunk_offsets: Vec<Vec<u64>> = Vec::with_capacity(levels.len());
    for lvl in &levels {
        let mut offs = Vec::with_capacity(lvl.chunks.len());
        for c in &lvl.chunks {
            offs.push(cursor);
            cursor += c.len() as u64;
        }
        chunk_offsets.push(offs);
    }

    // Patch final chunk offset arrays into `ifd_entries`.
    for (lvl_i, lvl) in levels.iter().enumerate() {
        let off_tag = if lvl.is_tiled { tags::TILE_OFFSETS } else { tags::STRIP_OFFSETS };
        if let Some(entry) = ifd_entries[lvl_i].iter_mut().find(|e| e.tag == off_tag) {
            entry.payload = if big {
                encode_u64_vec(bo, &chunk_offsets[lvl_i])
            } else {
                let u32s: Result<Vec<u32>, _> = chunk_offsets[lvl_i].iter().map(|&v| u32::try_from(v)).collect();
                encode_u32_vec(bo, &u32s.map_err(|_| TiffError::EncodeError("file > 4 GiB requires BigTIFF".into()))?)
            };
        }
    }

    // Pass 2: emit header, IFDs, out-of-line tag payloads, and tile data.
    let mut out = Vec::with_capacity(cursor as usize);
    out.extend_from_slice(if bo == ByteOrder::Little { b"II" } else { b"MM" });
    if big {
        bo.write_u16(&mut out, 43);
        bo.write_u16(&mut out, 8);
        bo.write_u16(&mut out, 0);
        bo.write_u64(&mut out, ifd_offsets[0]);
    } else {
        bo.write_u16(&mut out, 42);
        bo.write_u32(&mut out, u32::try_from(ifd_offsets[0]).map_err(|_| TiffError::EncodeError("IFD0 > 4 GiB".into()))?);
    }

    for (lvl_i, entries) in ifd_entries.iter().enumerate() {
        if big { bo.write_u64(&mut out, entries.len() as u64); } else { bo.write_u16(&mut out, entries.len() as u16); }
        for (ei, e) in entries.iter().enumerate() {
            bo.write_u16(&mut out, e.tag);
            bo.write_u16(&mut out, e.field_type as u16);
            if big { bo.write_u64(&mut out, e.count); } else { bo.write_u32(&mut out, e.count as u32); }
            let mut val_field = [0u8; 8];
            if e.payload.len() <= inline_cap {
                val_field[..e.payload.len()].copy_from_slice(&e.payload);
            } else if big {
                val_field = match bo { ByteOrder::Little => ext_offsets[lvl_i][ei].to_le_bytes(), ByteOrder::Big => ext_offsets[lvl_i][ei].to_be_bytes() };
            } else {
                let off32 = u32::try_from(ext_offsets[lvl_i][ei]).map_err(|_| TiffError::EncodeError("tag offset > 4 GiB".into()))?;
                val_field[..4].copy_from_slice(&match bo { ByteOrder::Little => off32.to_le_bytes(), ByteOrder::Big => off32.to_be_bytes() });
            }
            out.extend_from_slice(&val_field[..inline_cap]);
        }
        let next = ifd_offsets.get(lvl_i + 1).copied().unwrap_or(0);
        if big { bo.write_u64(&mut out, next); } else { bo.write_u32(&mut out, next as u32); }
    }

    for (lvl_i, entries) in ifd_entries.iter().enumerate() {
        for (ei, e) in entries.iter().enumerate() {
            if e.payload.len() > inline_cap {
                if out.len() % 2 == 1 { out.push(0); }
                debug_assert_eq!(out.len() as u64, ext_offsets[lvl_i][ei]);
                out.extend_from_slice(&e.payload);
            }
        }
    }
    while out.len() % 8 != 0 { out.push(0); }
    for lvl in &levels {
        for c in &lvl.chunks {
            out.extend_from_slice(c);
        }
    }

    Ok(out)
}
