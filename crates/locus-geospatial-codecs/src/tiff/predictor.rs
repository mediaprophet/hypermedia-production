// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! TIFF predictors: `1` (none), `2` (horizontal differencing), and
//! `3` (IEEE floating-point byte-shuffle per TIFF Technical Note 3).

use super::{Predictor, TiffError};

/// Reverse a TIFF predictor in-place across decoded strip/tile bytes using file byte order.
pub fn undo_predictor(
    buf: &mut [u8],
    predictor: Predictor,
    width: usize,
    samples_per_pixel: usize,
    bytes_per_sample: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    match predictor {
        Predictor::None => Ok(()),
        Predictor::HorizontalDiff => undo_horizontal_diff(
            buf,
            width,
            samples_per_pixel,
            bytes_per_sample,
            little_endian,
        ),
        Predictor::FloatingPoint => {
            undo_floating_point_endian(buf, width, samples_per_pixel, bytes_per_sample, little_endian)
        }
        Predictor::Other(code) => Err(TiffError::InvalidPredictor(format!(
            "unsupported predictor {code}"
        ))),
    }
}

/// Apply a TIFF predictor in-place before compressing strip/tile bytes using file byte order.
pub fn apply_predictor(
    buf: &mut [u8],
    predictor: Predictor,
    width: usize,
    samples_per_pixel: usize,
    bytes_per_sample: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    match predictor {
        Predictor::None => Ok(()),
        Predictor::HorizontalDiff => apply_horizontal_diff(
            buf,
            width,
            samples_per_pixel,
            bytes_per_sample,
            little_endian,
        ),
        Predictor::FloatingPoint => {
            apply_floating_point_endian(buf, width, samples_per_pixel, bytes_per_sample, little_endian)
        }
        Predictor::Other(code) => Err(TiffError::InvalidPredictor(format!(
            "unsupported predictor {code}"
        ))),
    }
}

fn validate_row_stride(
    buf_len: usize,
    width: usize,
    spp: usize,
    bps: usize,
) -> Result<usize, TiffError> {
    if width == 0 || spp == 0 || !matches!(bps, 1 | 2 | 4 | 8) {
        return Err(TiffError::InvalidPredictor(format!(
            "invalid dimensions w={width} spp={spp} bps={bps}"
        )));
    }
    let row_bytes = width
        .checked_mul(spp)
        .and_then(|v| v.checked_mul(bps))
        .ok_or_else(|| TiffError::InvalidPredictor("row stride overflow".into()))?;
    if buf_len % row_bytes != 0 {
        return Err(TiffError::InvalidPredictor(format!(
            "buffer length {buf_len} not multiple of row stride {row_bytes}"
        )));
    }
    Ok(row_bytes)
}

fn undo_horizontal_diff(
    buf: &mut [u8],
    width: usize,
    spp: usize,
    bps: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    let row_bytes = validate_row_stride(buf.len(), width, spp, bps)?;
    for row in buf.chunks_exact_mut(row_bytes) {
        match bps {
            1 => {
                for i in spp..row_bytes {
                    row[i] = row[i].wrapping_add(row[i - spp]);
                }
            }
            2 => {
                for px in 1..width {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 2;
                        let prv = ((px - 1) * spp + s) * 2;
                        let (a, b) = if little_endian {
                            (
                                u16::from_le_bytes([row[cur], row[cur + 1]]),
                                u16::from_le_bytes([row[prv], row[prv + 1]]),
                            )
                        } else {
                            (
                                u16::from_be_bytes([row[cur], row[cur + 1]]),
                                u16::from_be_bytes([row[prv], row[prv + 1]]),
                            )
                        };
                        let sum = a.wrapping_add(b);
                        let bytes = if little_endian { sum.to_le_bytes() } else { sum.to_be_bytes() };
                        row[cur..cur + 2].copy_from_slice(&bytes);
                    }
                }
            }
            4 => {
                for px in 1..width {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 4;
                        let prv = ((px - 1) * spp + s) * 4;
                        let ca: [u8; 4] = row[cur..cur + 4].try_into().unwrap();
                        let pb: [u8; 4] = row[prv..prv + 4].try_into().unwrap();
                        let (a, b) = if little_endian {
                            (u32::from_le_bytes(ca), u32::from_le_bytes(pb))
                        } else {
                            (u32::from_be_bytes(ca), u32::from_be_bytes(pb))
                        };
                        let sum = a.wrapping_add(b);
                        let bytes = if little_endian { sum.to_le_bytes() } else { sum.to_be_bytes() };
                        row[cur..cur + 4].copy_from_slice(&bytes);
                    }
                }
            }
            8 => {
                for px in 1..width {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 8;
                        let prv = ((px - 1) * spp + s) * 8;
                        let ca: [u8; 8] = row[cur..cur + 8].try_into().unwrap();
                        let pb: [u8; 8] = row[prv..prv + 8].try_into().unwrap();
                        let (a, b) = if little_endian {
                            (u64::from_le_bytes(ca), u64::from_le_bytes(pb))
                        } else {
                            (u64::from_be_bytes(ca), u64::from_be_bytes(pb))
                        };
                        let sum = a.wrapping_add(b);
                        let bytes = if little_endian { sum.to_le_bytes() } else { sum.to_be_bytes() };
                        row[cur..cur + 8].copy_from_slice(&bytes);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    Ok(())
}

fn apply_horizontal_diff(
    buf: &mut [u8],
    width: usize,
    spp: usize,
    bps: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    let row_bytes = validate_row_stride(buf.len(), width, spp, bps)?;
    for row in buf.chunks_exact_mut(row_bytes) {
        match bps {
            1 => {
                for i in (spp..row_bytes).rev() {
                    row[i] = row[i].wrapping_sub(row[i - spp]);
                }
            }
            2 => {
                for px in (1..width).rev() {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 2;
                        let prv = ((px - 1) * spp + s) * 2;
                        let (a, b) = if little_endian {
                            (
                                u16::from_le_bytes([row[cur], row[cur + 1]]),
                                u16::from_le_bytes([row[prv], row[prv + 1]]),
                            )
                        } else {
                            (
                                u16::from_be_bytes([row[cur], row[cur + 1]]),
                                u16::from_be_bytes([row[prv], row[prv + 1]]),
                            )
                        };
                        let diff = a.wrapping_sub(b);
                        let bytes = if little_endian { diff.to_le_bytes() } else { diff.to_be_bytes() };
                        row[cur..cur + 2].copy_from_slice(&bytes);
                    }
                }
            }
            4 => {
                for px in (1..width).rev() {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 4;
                        let prv = ((px - 1) * spp + s) * 4;
                        let ca: [u8; 4] = row[cur..cur + 4].try_into().unwrap();
                        let pb: [u8; 4] = row[prv..prv + 4].try_into().unwrap();
                        let (a, b) = if little_endian {
                            (u32::from_le_bytes(ca), u32::from_le_bytes(pb))
                        } else {
                            (u32::from_be_bytes(ca), u32::from_be_bytes(pb))
                        };
                        let diff = a.wrapping_sub(b);
                        let bytes = if little_endian { diff.to_le_bytes() } else { diff.to_be_bytes() };
                        row[cur..cur + 4].copy_from_slice(&bytes);
                    }
                }
            }
            8 => {
                for px in (1..width).rev() {
                    for s in 0..spp {
                        let cur = (px * spp + s) * 8;
                        let prv = ((px - 1) * spp + s) * 8;
                        let ca: [u8; 8] = row[cur..cur + 8].try_into().unwrap();
                        let pb: [u8; 8] = row[prv..prv + 8].try_into().unwrap();
                        let (a, b) = if little_endian {
                            (u64::from_le_bytes(ca), u64::from_le_bytes(pb))
                        } else {
                            (u64::from_be_bytes(ca), u64::from_be_bytes(pb))
                        };
                        let diff = a.wrapping_sub(b);
                        let bytes = if little_endian { diff.to_le_bytes() } else { diff.to_be_bytes() };
                        row[cur..cur + 8].copy_from_slice(&bytes);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    Ok(())
}

/// Undo TIFF Technical Note 3 floating-point byte-shuffle predictor with explicit file byte order.
pub fn undo_floating_point_endian(
    buf: &mut [u8],
    width: usize,
    spp: usize,
    bps: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    if !matches!(bps, 2 | 4 | 8) {
        return Err(TiffError::InvalidPredictor(format!(
            "floating-point predictor requires 16/32/64-bit samples, got {} bytes",
            bps
        )));
    }
    let row_bytes = validate_row_stride(buf.len(), width, spp, bps)?;
    let sample_count = width * spp;
    let mut tmp = vec![0u8; row_bytes];
    for row in buf.chunks_exact_mut(row_bytes) {
        for i in spp..row_bytes {
            row[i] = row[i].wrapping_add(row[i - spp]);
        }
        for s in 0..sample_count {
            for b in 0..bps {
                let dst_b = if little_endian { bps - 1 - b } else { b };
                tmp[s * bps + dst_b] = row[b * sample_count + s];
            }
        }
        row.copy_from_slice(&tmp);
    }
    Ok(())
}

/// Apply TIFF Technical Note 3 floating-point byte-shuffle predictor with explicit file byte order.
pub fn apply_floating_point_endian(
    buf: &mut [u8],
    width: usize,
    spp: usize,
    bps: usize,
    little_endian: bool,
) -> Result<(), TiffError> {
    if !matches!(bps, 2 | 4 | 8) {
        return Err(TiffError::InvalidPredictor(format!(
            "floating-point predictor requires 16/32/64-bit samples, got {} bytes",
            bps
        )));
    }
    let row_bytes = validate_row_stride(buf.len(), width, spp, bps)?;
    let sample_count = width * spp;
    let mut tmp = vec![0u8; row_bytes];
    for row in buf.chunks_exact_mut(row_bytes) {
        // 1. Shuffle samples into big-endian byte planes.
        for s in 0..sample_count {
            for b in 0..bps {
                let src_b = if little_endian { bps - 1 - b } else { b };
                tmp[b * sample_count + s] = row[s * bps + src_b];
            }
        }
        // 2. Horizontal byte difference across stride `spp`.
        for i in (spp..row_bytes).rev() {
            tmp[i] = tmp[i].wrapping_sub(tmp[i - spp]);
        }
        row.copy_from_slice(&tmp);
    }
    Ok(())
}
