// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Pure-Rust TIFF strip/tile compression and decompression codecs:
//! Uncompressed (`1`), LZW (`5`, MSB-first with TIFF early-change quirk),
//! Deflate/Zlib (`8` & `32946`), PackBits (`32773`), Zstd (`50000`, feature-gated),
//! and JPEG2000-in-TIFF (`34712`, `33003`..=`33005`).

use std::io::{Read, Write};

use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression as FlateLevel};

use super::{CompressionScheme, TiffError};

/// Decompress a single strip or tile payload with strict output byte-budget enforcement.
pub fn decompress_chunk(
    scheme: CompressionScheme,
    input: &[u8],
    max_output_bytes: usize,
) -> Result<Vec<u8>, TiffError> {
    match scheme {
        CompressionScheme::None => {
            if input.len() > max_output_bytes {
                return Err(TiffError::BudgetExceeded {
                    requested: input.len(),
                    limit: max_output_bytes,
                });
            }
            Ok(input.to_vec())
        }
        CompressionScheme::Lzw => decompress_lzw(input, max_output_bytes),
        CompressionScheme::Deflate | CompressionScheme::OldDeflate => {
            decompress_deflate(input, max_output_bytes)
        }
        CompressionScheme::PackBits => decompress_packbits(input, max_output_bytes),
        CompressionScheme::Zstd => decompress_zstd(input, max_output_bytes),
        CompressionScheme::Jpeg2000 => Err(TiffError::Unsupported(
            "JPEG2000-in-TIFF must be decoded via decode::decode_strip_or_tile".into(),
        )),
        CompressionScheme::Other(code) => Err(TiffError::Unsupported(format!(
            "TIFF compression scheme {code}"
        ))),
    }
}

/// Compress a single strip or tile payload using the requested TIFF compression scheme.
pub fn compress_chunk(scheme: CompressionScheme, input: &[u8]) -> Result<Vec<u8>, TiffError> {
    match scheme {
        CompressionScheme::None => Ok(input.to_vec()),
        CompressionScheme::Lzw => Ok(compress_lzw(input)),
        CompressionScheme::Deflate | CompressionScheme::OldDeflate => compress_deflate(input),
        CompressionScheme::PackBits => Ok(compress_packbits(input)),
        CompressionScheme::Zstd => Err(TiffError::Unsupported(
            "Zstd encoding is not provided by ruzstd decoder-only dependency".into(),
        )),
        CompressionScheme::Jpeg2000 => Err(TiffError::Unsupported(
            "JPEG2000-in-TIFF encoding uses jpeg2000::encode_j2k".into(),
        )),
        CompressionScheme::Other(code) => Err(TiffError::Unsupported(format!(
            "TIFF compression scheme {code}"
        ))),
    }
}

/// Decompress zlib/deflate stream with fail-closed decompression-bomb cap.
pub fn decompress_deflate(input: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, TiffError> {
    let decoder = ZlibDecoder::new(input);
    let mut limited = decoder.take((max_output_bytes as u64).saturating_add(1));
    let mut out = Vec::new();
    limited
        .read_to_end(&mut out)
        .map_err(|e| TiffError::CorruptStream(format!("deflate decode failed: {e}")))?;
    if out.len() > max_output_bytes {
        return Err(TiffError::BudgetExceeded {
            requested: out.len(),
            limit: max_output_bytes,
        });
    }
    Ok(out)
}

/// Compress bytes with zlib/deflate (`Compression` tag 8).
pub fn compress_deflate(input: &[u8]) -> Result<Vec<u8>, TiffError> {
    let mut encoder = ZlibEncoder::new(Vec::new(), FlateLevel::default());
    encoder
        .write_all(input)
        .map_err(|e| TiffError::EncodeError(format!("deflate encode failed: {e}")))?;
    encoder
        .finish()
        .map_err(|e| TiffError::EncodeError(format!("deflate finish failed: {e}")))
}

/// Decompress Zstd-compressed TIFF chunk (`Compression` tag 50000).
pub fn decompress_zstd(input: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, TiffError> {
    #[cfg(feature = "pmtiles-zstd")]
    {
        use ruzstd::StreamingDecoder;
        let decoder = StreamingDecoder::new(input)
            .map_err(|e| TiffError::CorruptStream(format!("zstd header failed: {e}")))?;
        let mut limited = decoder.take((max_output_bytes as u64).saturating_add(1));
        let mut out = Vec::new();
        limited
            .read_to_end(&mut out)
            .map_err(|e| TiffError::CorruptStream(format!("zstd decode failed: {e}")))?;
        if out.len() > max_output_bytes {
            return Err(TiffError::BudgetExceeded {
                requested: out.len(),
                limit: max_output_bytes,
            });
        }
        Ok(out)
    }
    #[cfg(not(feature = "pmtiles-zstd"))]
    {
        let _ = (input, max_output_bytes);
        Err(TiffError::Unsupported(
            "Zstd TIFF compression requires feature `pmtiles-zstd`".into(),
        ))
    }
}

/// Decompress PackBits (Apple/TIFF RLE, tag 32773) with strict output cap.
pub fn decompress_packbits(input: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, TiffError> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < input.len() {
        let header = input[i] as i8;
        i += 1;
        if header >= 0 {
            let count = (header as usize) + 1;
            let end = i
                .checked_add(count)
                .ok_or_else(|| TiffError::CorruptStream("packbits literal overflow".into()))?;
            let slice = input
                .get(i..end)
                .ok_or_else(|| TiffError::CorruptStream("packbits truncated literal run".into()))?;
            if out.len().saturating_add(count) > max_output_bytes {
                return Err(TiffError::BudgetExceeded {
                    requested: out.len().saturating_add(count),
                    limit: max_output_bytes,
                });
            }
            out.extend_from_slice(slice);
            i = end;
        } else if header > -128 {
            let count = (1i32 - i32::from(header)) as usize;
            let byte = *input
                .get(i)
                .ok_or_else(|| TiffError::CorruptStream("packbits truncated repeat run".into()))?;
            i += 1;
            if out.len().saturating_add(count) > max_output_bytes {
                return Err(TiffError::BudgetExceeded {
                    requested: out.len().saturating_add(count),
                    limit: max_output_bytes,
                });
            }
            out.resize(out.len() + count, byte);
        }
        // header == -128 is a no-op per TIFF 6.0 spec.
    }
    Ok(out)
}

/// Compress bytes using TIFF PackBits RLE (`Compression` tag 32773).
pub fn compress_packbits(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() + input.len() / 64 + 4);
    let mut i = 0usize;
    while i < input.len() {
        let mut run = 1usize;
        while i + run < input.len() && run < 128 && input[i + run] == input[i] {
            run += 1;
        }
        if run >= 3 {
            out.push((257 - run) as u8);
            out.push(input[i]);
            i += run;
        } else {
            let start = i;
            let mut lit = 0usize;
            while i < input.len() && lit < 128 {
                let mut rep = 1usize;
                while i + rep < input.len() && rep < 3 && input[i + rep] == input[i] {
                    rep += 1;
                }
                if rep >= 3 && lit > 0 {
                    break;
                }
                i += 1;
                lit += 1;
            }
            out.push((lit - 1) as u8);
            out.extend_from_slice(&input[start..start + lit]);
        }
    }
    out
}

const LZW_CLEAR: u16 = 256;
const LZW_EOI: u16 = 257;
const LZW_MAX_CODES: usize = 4096;

/// Decompress TIFF LZW (`Compression` tag 5): MSB-first bit packing with early code-width change.
pub fn decompress_lzw(input: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, TiffError> {
    let mut bit_buf: u64 = 0;
    let mut bits_in_buf: u32 = 0;
    let mut byte_pos = 0usize;

    let read_code = |bit_width: u32,
                     bit_buf: &mut u64,
                     bits_in_buf: &mut u32,
                     byte_pos: &mut usize|
     -> Option<u16> {
        while *bits_in_buf < bit_width {
            if *byte_pos >= input.len() {
                return None;
            }
            *bit_buf = (*bit_buf << 8) | u64::from(input[*byte_pos]);
            *bits_in_buf += 8;
            *byte_pos += 1;
        }
        let shift = *bits_in_buf - bit_width;
        let code = ((*bit_buf >> shift) & ((1u64 << bit_width) - 1)) as u16;
        *bits_in_buf -= bit_width;
        *bit_buf &= (1u64 << *bits_in_buf) - 1;
        Some(code)
    };

    // Prefix-link dictionary avoids O(n^2) string copying.
    let mut prefix: Vec<u16> = vec![u16::MAX; LZW_MAX_CODES];
    let mut suffix: Vec<u8> = vec![0u8; LZW_MAX_CODES];
    let mut lengths: Vec<u32> = vec![0u32; LZW_MAX_CODES];
    let mut first_byte: Vec<u8> = vec![0u8; LZW_MAX_CODES];
    for c in 0..256u16 {
        let i = c as usize;
        suffix[i] = c as u8;
        lengths[i] = 1;
        first_byte[i] = c as u8;
    }

    let mut code_size = 9u32;
    let mut next_code = 258usize;
    let mut prev_code: Option<u16> = None;
    let mut scratch = Vec::with_capacity(64);
    let mut out = Vec::new();

    let emit_code = |code: usize,
                     prefix: &[u16],
                     suffix: &[u8],
                     lengths: &[u32],
                     scratch: &mut Vec<u8>,
                     out: &mut Vec<u8>|
     -> Result<(), TiffError> {
        let len = lengths[code] as usize;
        if out.len().saturating_add(len) > max_output_bytes {
            return Err(TiffError::BudgetExceeded {
                requested: out.len().saturating_add(len),
                limit: max_output_bytes,
            });
        }
        scratch.clear();
        let mut cur = code;
        while cur != u16::MAX as usize {
            scratch.push(suffix[cur]);
            cur = prefix[cur] as usize;
        }
        out.extend(scratch.iter().rev().copied());
        Ok(())
    };

    while let Some(code) = read_code(code_size, &mut bit_buf, &mut bits_in_buf, &mut byte_pos) {
        if code == LZW_EOI {
            break;
        }
        if code == LZW_CLEAR {
            code_size = 9;
            next_code = 258;
            prev_code = None;
            continue;
        }
        let code_idx = usize::from(code);
        let Some(prev) = prev_code else {
            if code_idx >= 256 {
                return Err(TiffError::CorruptStream(format!(
                    "LZW initial code {code} >= 256"
                )));
            }
            emit_code(code_idx, &prefix, &suffix, &lengths, &mut scratch, &mut out)?;
            prev_code = Some(code);
            continue;
        };
        let prev_idx = usize::from(prev);
        let fb = if code_idx < next_code {
            emit_code(code_idx, &prefix, &suffix, &lengths, &mut scratch, &mut out)?;
            first_byte[code_idx]
        } else if code_idx == next_code && next_code < LZW_MAX_CODES {
            let fb = first_byte[prev_idx];
            emit_code(prev_idx, &prefix, &suffix, &lengths, &mut scratch, &mut out)?;
            if out.len().saturating_add(1) > max_output_bytes {
                return Err(TiffError::BudgetExceeded {
                    requested: out.len().saturating_add(1),
                    limit: max_output_bytes,
                });
            }
            out.push(fb);
            fb
        } else {
            return Err(TiffError::CorruptStream(format!(
                "LZW invalid code {code} (next={next_code})"
            )));
        };

        if next_code < LZW_MAX_CODES {
            prefix[next_code] = prev;
            suffix[next_code] = fb;
            lengths[next_code] = lengths[prev_idx] + 1;
            first_byte[next_code] = first_byte[prev_idx];
            next_code += 1;
            // TIFF 6.0 early-change: bump code width one slot early (511, 1023, 2047).
            if (next_code == 511 || next_code == 1023 || next_code == 2047) && code_size < 12 {
                code_size += 1;
            }
        }
        prev_code = Some(code);
    }

    Ok(out)
}

/// Compress bytes using TIFF LZW (`Compression` tag 5): MSB-first with early code-width change.
pub fn compress_lzw(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() / 2 + 16);
    let mut bit_buf: u64 = 0;
    let mut bits_in_buf: u32 = 0;
    let mut code_size = 9u32;

    let write_code = |code: u16,
                      width: u32,
                      bit_buf: &mut u64,
                      bits_in_buf: &mut u32,
                      out: &mut Vec<u8>| {
        *bit_buf = (*bit_buf << width) | u64::from(code);
        *bits_in_buf += width;
        while *bits_in_buf >= 8 {
            *bits_in_buf -= 8;
            out.push((*bit_buf >> *bits_in_buf) as u8);
            *bit_buf &= (1u64 << *bits_in_buf) - 1;
        }
    };

    // Open-addressed hash table keyed by (prefix << 8) | byte for fast encoding.
    const HT_SIZE: usize = 8192;
    let mut keys = vec![u32::MAX; HT_SIZE];
    let mut vals = vec![0u16; HT_SIZE];
    let mut next_code = 258usize;

    write_code(LZW_CLEAR, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
    if input.is_empty() {
        write_code(LZW_EOI, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
        if bits_in_buf > 0 {
            out.push((bit_buf << (8 - bits_in_buf)) as u8);
        }
        return out;
    }

    let mut cur = u16::from(input[0]);
    for &b in &input[1..] {
        let key = (u32::from(cur) << 8) | u32::from(b);
        let mut h = ((key.wrapping_mul(2654435761)) >> 19) as usize & (HT_SIZE - 1);
        let mut found = None;
        while keys[h] != u32::MAX {
            if keys[h] == key {
                found = Some(vals[h]);
                break;
            }
            h = (h + 1) & (HT_SIZE - 1);
        }
        if let Some(code) = found {
            cur = code;
        } else {
            write_code(cur, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
            if next_code < LZW_MAX_CODES - 1 {
                keys[h] = key;
                vals[h] = next_code as u16;
                next_code += 1;
                // TIFF 6.0 early-change: encoder runs 1 slot ahead of decoder, so after
                // inserting 511/1023/2047 (next_code == 512/1024/2048) bump code width
                // to match decoder bumping at next_code == 511/1023/2047.
                if (next_code == 512 || next_code == 1024 || next_code == 2048) && code_size < 12 {
                    code_size += 1;
                }
            } else {
                write_code(LZW_CLEAR, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
                keys.fill(u32::MAX);
                next_code = 258;
                code_size = 9;
            }
            cur = u16::from(b);
        }
    }
    write_code(cur, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
    write_code(LZW_EOI, code_size, &mut bit_buf, &mut bits_in_buf, &mut out);
    if bits_in_buf > 0 {
        out.push((bit_buf << (8 - bits_in_buf)) as u8);
    }
    out
}
