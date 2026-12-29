// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Classic TIFF (`42`) and BigTIFF (`43`) header, IFD chain, and typed tag reader.

use std::collections::{BTreeMap, BTreeSet};
use super::{tags, CompressionScheme, Photometric, PlanarConfig, Predictor, SampleFormat, TiffError};

pub const MAX_IFD_DEPTH: usize = 64;
pub const MAX_IFD_ENTRIES: usize = 4096;
pub const MAX_TILE_OR_STRIP_COUNT: usize = 1_048_576;

/// Byte order of a TIFF / BigTIFF file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder { Little, Big }

impl ByteOrder {
    #[inline]
    pub fn read_u16(self, data: &[u8], off: usize) -> Result<u16, TiffError> {
        let s: [u8; 2] = data.get(off..off + 2).and_then(|x| x.try_into().ok()).ok_or_else(|| TiffError::Truncated(format!("u16 at {off}")))?;
        Ok(match self { Self::Little => u16::from_le_bytes(s), Self::Big => u16::from_be_bytes(s) })
    }
    #[inline]
    pub fn read_u32(self, data: &[u8], off: usize) -> Result<u32, TiffError> {
        let s: [u8; 4] = data.get(off..off + 4).and_then(|x| x.try_into().ok()).ok_or_else(|| TiffError::Truncated(format!("u32 at {off}")))?;
        Ok(match self { Self::Little => u32::from_le_bytes(s), Self::Big => u32::from_be_bytes(s) })
    }
    #[inline]
    pub fn read_u64(self, data: &[u8], off: usize) -> Result<u64, TiffError> {
        let s: [u8; 8] = data.get(off..off + 8).and_then(|x| x.try_into().ok()).ok_or_else(|| TiffError::Truncated(format!("u64 at {off}")))?;
        Ok(match self { Self::Little => u64::from_le_bytes(s), Self::Big => u64::from_be_bytes(s) })
    }
    #[inline]
    pub fn read_f64(self, data: &[u8], off: usize) -> Result<f64, TiffError> {
        let s: [u8; 8] = data.get(off..off + 8).and_then(|x| x.try_into().ok()).ok_or_else(|| TiffError::Truncated(format!("f64 at {off}")))?;
        Ok(match self { Self::Little => f64::from_le_bytes(s), Self::Big => f64::from_be_bytes(s) })
    }
    #[inline]
    pub fn write_u16(self, out: &mut Vec<u8>, v: u16) {
        out.extend_from_slice(&match self { Self::Little => v.to_le_bytes(), Self::Big => v.to_be_bytes() });
    }
    #[inline]
    pub fn write_u32(self, out: &mut Vec<u8>, v: u32) {
        out.extend_from_slice(&match self { Self::Little => v.to_le_bytes(), Self::Big => v.to_be_bytes() });
    }
    #[inline]
    pub fn write_u64(self, out: &mut Vec<u8>, v: u64) {
        out.extend_from_slice(&match self { Self::Little => v.to_le_bytes(), Self::Big => v.to_be_bytes() });
    }
    #[inline]
    pub fn write_f64(self, out: &mut Vec<u8>, v: f64) {
        out.extend_from_slice(&match self { Self::Little => v.to_le_bytes(), Self::Big => v.to_be_bytes() });
    }
}

/// TIFF / BigTIFF field type identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TiffFieldType {
    Byte = 1, Utf8Text = 2, Short = 3, Long = 4, Rational = 5, SByte = 6, Undefined = 7, SShort = 8,
    SLong = 9, SRational = 10, Float = 11, Double = 12, Ifd = 13, Long8 = 16, SLong8 = 17, Ifd8 = 18,
}

impl TiffFieldType {
    pub fn from_u16(raw: u16) -> Result<Self, TiffError> {
        match raw {
            1 => Ok(Self::Byte), 2 => Ok(Self::Utf8Text), 3 => Ok(Self::Short), 4 => Ok(Self::Long),
            5 => Ok(Self::Rational), 6 => Ok(Self::SByte), 7 => Ok(Self::Undefined), 8 => Ok(Self::SShort),
            9 => Ok(Self::SLong), 10 => Ok(Self::SRational), 11 => Ok(Self::Float), 12 => Ok(Self::Double),
            13 => Ok(Self::Ifd), 16 => Ok(Self::Long8), 17 => Ok(Self::SLong8), 18 => Ok(Self::Ifd8),
            other => Err(TiffError::InvalidIfdEntry(format!("unknown TIFF field type {other}"))),
        }
    }
    pub fn byte_size(self) -> usize {
        match self {
            Self::Byte | Self::Utf8Text | Self::SByte | Self::Undefined => 1,
            Self::Short | Self::SShort => 2,
            Self::Long | Self::SLong | Self::Float | Self::Ifd => 4,
            Self::Rational | Self::SRational | Self::Double | Self::Long8 | Self::SLong8 | Self::Ifd8 => 8,
        }
    }
}

/// Parsed TIFF / BigTIFF file header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TiffHeader {
    pub byte_order: ByteOrder,
    pub is_bigtiff: bool,
    pub first_ifd_offset: u64,
}

impl TiffHeader {
    pub fn parse(data: &[u8]) -> Result<Self, TiffError> {
        if data.len() < 8 { return Err(TiffError::Truncated("TIFF header < 8 bytes".into())); }
        let byte_order = match &data[0..2] { b"II" => ByteOrder::Little, b"MM" => ByteOrder::Big, _ => return Err(TiffError::InvalidMagic) };
        match byte_order.read_u16(data, 2)? {
            42 => Ok(Self { byte_order, is_bigtiff: false, first_ifd_offset: u64::from(byte_order.read_u32(data, 4)?) }),
            43 => {
                if data.len() < 16 { return Err(TiffError::Truncated("BigTIFF header < 16 bytes".into())); }
                if byte_order.read_u16(data, 4)? != 8 || byte_order.read_u16(data, 6)? != 0 { return Err(TiffError::InvalidMagic); }
                Ok(Self { byte_order, is_bigtiff: true, first_ifd_offset: byte_order.read_u64(data, 8)? })
            }
            _ => Err(TiffError::InvalidMagic),
        }
    }
}

/// Raw entry inside a TIFF / BigTIFF IFD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfdEntry {
    pub tag: u16,
    pub field_type: TiffFieldType,
    pub count: u64,
    pub raw_value: [u8; 8],
    pub byte_order: ByteOrder,
    pub is_bigtiff: bool,
}

impl IfdEntry {
    #[inline]
    pub fn inline_cap(&self) -> usize { if self.is_bigtiff { 8 } else { 4 } }

    pub fn raw_slice<'a>(&'a self, data: &'a [u8]) -> Result<&'a [u8], TiffError> {
        let count = usize::try_from(self.count).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {} count overflow", self.tag)))?;
        let byte_len = count.checked_mul(self.field_type.byte_size()).ok_or_else(|| TiffError::InvalidIfdEntry(format!("tag {} byte size overflow", self.tag)))?;
        if byte_len <= self.inline_cap() { return Ok(&self.raw_value[..byte_len]); }
        let offset_u64 = if self.is_bigtiff { self.byte_order.read_u64(&self.raw_value, 0)? } else { u64::from(self.byte_order.read_u32(&self.raw_value, 0)?) };
        let off = usize::try_from(offset_u64).map_err(|_| TiffError::OutOfBounds(format!("tag {} offset overflow", self.tag)))?;
        let end = off.checked_add(byte_len).ok_or_else(|| TiffError::OutOfBounds(format!("tag {} end overflow", self.tag)))?;
        data.get(off..end).ok_or_else(|| TiffError::OutOfBounds(format!("tag {} payload {off}..{end} exceeds {} bytes", self.tag, data.len())))
    }

    pub fn read_u64_vec(&self, data: &[u8], max_count: usize) -> Result<Vec<u64>, TiffError> {
        let count = usize::try_from(self.count).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {} count overflow", self.tag)))?;
        if count > max_count { return Err(TiffError::BudgetExceeded { requested: count, limit: max_count }); }
        let src = self.raw_slice(data)?;
        let elem = self.field_type.byte_size();
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let p = i * elem;
            let v = match self.field_type {
                TiffFieldType::Byte | TiffFieldType::Undefined => u64::from(src[p]),
                TiffFieldType::Short => u64::from(self.byte_order.read_u16(src, p)?),
                TiffFieldType::Long | TiffFieldType::Ifd => u64::from(self.byte_order.read_u32(src, p)?),
                TiffFieldType::Long8 | TiffFieldType::Ifd8 => self.byte_order.read_u64(src, p)?,
                _ => return Err(TiffError::InvalidIfdEntry(format!("tag {} expected unsigned int, got {:?}", self.tag, self.field_type))),
            };
            out.push(v);
        }
        Ok(out)
    }

    pub fn read_u16_vec(&self, data: &[u8], max_count: usize) -> Result<Vec<u16>, TiffError> {
        self.read_u64_vec(data, max_count)?.into_iter().map(|v| u16::try_from(v).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {} u16 overflow", self.tag)))).collect()
    }

    pub fn read_first_u64(&self, data: &[u8]) -> Result<u64, TiffError> {
        if self.count == 0 { return Err(TiffError::InvalidIfdEntry(format!("tag {} has empty count", self.tag))); }
        self.read_u64_vec(data, 1024)?.into_iter().next().ok_or_else(|| TiffError::InvalidIfdEntry(format!("tag {} empty", self.tag)))
    }

    pub fn read_f64_vec(&self, data: &[u8], max_count: usize) -> Result<Vec<f64>, TiffError> {
        let count = usize::try_from(self.count).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {} count overflow", self.tag)))?;
        if count > max_count { return Err(TiffError::BudgetExceeded { requested: count, limit: max_count }); }
        let src = self.raw_slice(data)?;
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let v = match self.field_type {
                TiffFieldType::Double => self.byte_order.read_f64(src, i * 8)?,
                TiffFieldType::Float => f64::from(f32::from_bits(self.byte_order.read_u32(src, i * 4)?)),
                TiffFieldType::Rational => {
                    let den = self.byte_order.read_u32(src, i * 8 + 4)? as f64;
                    if den == 0.0 { 0.0 } else { self.byte_order.read_u32(src, i * 8)? as f64 / den }
                }
                TiffFieldType::SRational => {
                    let den = self.byte_order.read_u32(src, i * 8 + 4)? as i32 as f64;
                    if den == 0.0 { 0.0 } else { self.byte_order.read_u32(src, i * 8)? as i32 as f64 / den }
                }
                _ => return Err(TiffError::InvalidIfdEntry(format!("tag {} expected float/double/rational, got {:?}", self.tag, self.field_type))),
            };
            out.push(v);
        }
        Ok(out)
    }

    /// Decodes a TIFF text field as UTF-8 or UTF-16 (LE/BE BOM or `Short` code units) under the No-ASCII policy.
    pub fn read_text(&self, data: &[u8]) -> Result<String, TiffError> {
        if self.field_type == TiffFieldType::Short {
            let units = self.read_u16_vec(data, 1_048_576)?;
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            return Ok(String::from_utf16_lossy(&units[..end]));
        }
        let bytes = self.raw_slice(data)?;
        if bytes.starts_with(&[0xFF, 0xFE]) {
            let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            return Ok(String::from_utf16_lossy(&units[..end]));
        }
        if bytes.starts_with(&[0xFE, 0xFF]) {
            let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            return Ok(String::from_utf16_lossy(&units[..end]));
        }
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        Ok(String::from_utf8_lossy(&bytes[..end]).into_owned())
    }
}

/// Parsed Image File Directory (IFD) describing one image or overview level.
#[derive(Debug, Clone)]
pub struct TiffIfd {
    pub index: usize,
    pub offset: u64,
    pub ifd_end_offset: u64,
    pub next_ifd_offset: u64,
    pub byte_order: ByteOrder,
    pub is_bigtiff: bool,
    pub width: u32,
    pub height: u32,
    pub samples_per_pixel: u16,
    pub bits_per_sample: Vec<u16>,
    pub sample_formats: Vec<SampleFormat>,
    pub compression: CompressionScheme,
    pub photometric: Photometric,
    pub planar_config: PlanarConfig,
    pub predictor: Predictor,
    pub is_tiled: bool,
    pub chunk_width: u32,
    pub chunk_height: u32,
    pub rows_per_strip: u32,
    pub data_offsets: Vec<u64>,
    pub data_byte_counts: Vec<u64>,
    pub color_map: Option<Vec<u16>>,
    pub extra_samples: Vec<u16>,
    pub new_subfile_type: u32,
    pub orientation: u16,
    pub ycbcr_subsampling: [u16; 2],
    pub ycbcr_coefficients: [f64; 3],
    pub entries: BTreeMap<u16, IfdEntry>,
}

impl TiffIfd {
    pub fn entry(&self, tag: u16) -> Option<&IfdEntry> { self.entries.get(&tag) }
    pub fn chunks_across(&self) -> u32 { self.width.div_ceil(self.chunk_width.max(1)) }
    pub fn chunks_down(&self) -> u32 { self.height.div_ceil(self.chunk_height.max(1)) }
    pub fn bytes_per_sample(&self, i: usize) -> usize { usize::from(self.bits_per_sample.get(i).copied().unwrap_or(8)).div_ceil(8) }
    pub fn sample_format(&self, i: usize) -> SampleFormat { self.sample_formats.get(i).copied().unwrap_or(SampleFormat::UInt) }
}

pub(crate) fn parse_ifd_chain(data: &[u8], header: &TiffHeader) -> Result<Vec<TiffIfd>, TiffError> {
    if header.first_ifd_offset == 0 { return Err(TiffError::Truncated("TIFF has zero IFDs".into())); }
    let (mut visited, mut ifds, mut cur) = (BTreeSet::new(), Vec::new(), header.first_ifd_offset);
    while cur != 0 {
        if ifds.len() >= MAX_IFD_DEPTH { return Err(TiffError::IfdDepthExceeded(MAX_IFD_DEPTH)); }
        if !visited.insert(cur) { return Err(TiffError::IfdCycle(cur)); }
        let parsed = parse_single_ifd(data, header, ifds.len(), cur)?;
        cur = parsed.next_ifd_offset;
        ifds.push(parsed);
    }
    Ok(ifds)
}

fn parse_single_ifd(data: &[u8], header: &TiffHeader, index: usize, offset: u64) -> Result<TiffIfd, TiffError> {
    let (bo, big) = (header.byte_order, header.is_bigtiff);
    let off = usize::try_from(offset).map_err(|_| TiffError::OutOfBounds(format!("IFD offset {offset} overflow")))?;
    let (count, entries_start, entry_size, next_len) = if big {
        let cnt = usize::try_from(bo.read_u64(data, off)?).map_err(|_| TiffError::InvalidIfdEntry("BigTIFF IFD count overflow".into()))?;
        (cnt, off.checked_add(8).ok_or_else(|| TiffError::OutOfBounds("IFD overflow".into()))?, 20usize, 8usize)
    } else {
        (usize::from(bo.read_u16(data, off)?), off.checked_add(2).ok_or_else(|| TiffError::OutOfBounds("IFD overflow".into()))?, 12usize, 4usize)
    };
    if count == 0 || count > MAX_IFD_ENTRIES { return Err(TiffError::InvalidIfdEntry(format!("IFD entry count {count} out of bounds"))); }
    let next_ptr_off = entries_start.checked_add(count.checked_mul(entry_size).ok_or_else(|| TiffError::OutOfBounds("IFD table overflow".into()))?).ok_or_else(|| TiffError::OutOfBounds("IFD table overflow".into()))?;
    let ifd_end = next_ptr_off.checked_add(next_len).ok_or_else(|| TiffError::OutOfBounds("IFD next ptr overflow".into()))?;
    if ifd_end > data.len() { return Err(TiffError::Truncated(format!("IFD {index} extends past EOF"))); }

    let mut entries = BTreeMap::new();
    for i in 0..count {
        let ep = entries_start + i * entry_size;
        let tag = bo.read_u16(data, ep)?;
        let field_type = TiffFieldType::from_u16(bo.read_u16(data, ep + 2)?)?;
        let mut raw_value = [0u8; 8];
        let val_count = if big { raw_value.copy_from_slice(&data[ep + 12..ep + 20]); bo.read_u64(data, ep + 4)? }
        else { raw_value[..4].copy_from_slice(&data[ep + 8..ep + 12]); u64::from(bo.read_u32(data, ep + 4)?) };
        entries.insert(tag, IfdEntry { tag, field_type, count: val_count, raw_value, byte_order: bo, is_bigtiff: big });
    }
    let next_ifd_offset = if big { bo.read_u64(data, next_ptr_off)? } else { u64::from(bo.read_u32(data, next_ptr_off)?) };
    let req_u32 = |t: u16| -> Result<u32, TiffError> { u32::try_from(entries.get(&t).ok_or(TiffError::MissingTag(t))?.read_first_u64(data)?).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {t} exceeds u32"))) };
    let opt_u32 = |t: u16, def: u32| -> Result<u32, TiffError> {
        match entries.get(&t) { Some(e) => u32::try_from(e.read_first_u64(data)?).map_err(|_| TiffError::InvalidIfdEntry(format!("tag {t} exceeds u32"))), None => Ok(def) }
    };

    let (width, height) = (req_u32(tags::IMAGE_WIDTH)?, req_u32(tags::IMAGE_LENGTH)?);
    if width == 0 || height == 0 { return Err(TiffError::InvalidIfdEntry("zero image dimension".into())); }
    let samples_per_pixel = u16::try_from(opt_u32(tags::SAMPLES_PER_PIXEL, 1)?).map_err(|_| TiffError::InvalidIfdEntry("SamplesPerPixel overflow".into()))?;
    if samples_per_pixel == 0 { return Err(TiffError::InvalidIfdEntry("SamplesPerPixel == 0".into())); }

    let mut bits_per_sample = match entries.get(&tags::BITS_PER_SAMPLE) { Some(e) => e.read_u16_vec(data, 256)?, None => vec![1; usize::from(samples_per_pixel)] };
    if bits_per_sample.len() == 1 && samples_per_pixel > 1 { bits_per_sample.resize(usize::from(samples_per_pixel), bits_per_sample[0]); }
    if bits_per_sample.len() < usize::from(samples_per_pixel) { return Err(TiffError::InvalidIfdEntry("BitsPerSample shorter than SamplesPerPixel".into())); }

    let mut sample_formats = match entries.get(&tags::SAMPLE_FORMAT) { Some(e) => e.read_u16_vec(data, 256)?.into_iter().map(SampleFormat::from_tag).collect(), None => vec![SampleFormat::UInt; usize::from(samples_per_pixel)] };
    if sample_formats.len() == 1 && samples_per_pixel > 1 { sample_formats.resize(usize::from(samples_per_pixel), sample_formats[0]); }

    let (is_tiled, chunk_width, chunk_height, rows_per_strip, data_offsets, data_byte_counts) =
        if entries.contains_key(&tags::TILE_OFFSETS) || entries.contains_key(&tags::TILE_WIDTH) {
            let (tw, th) = (req_u32(tags::TILE_WIDTH)?, req_u32(tags::TILE_LENGTH)?);
            if tw == 0 || th == 0 { return Err(TiffError::InvalidIfdEntry("zero tile dimension".into())); }
            let offs = entries.get(&tags::TILE_OFFSETS).ok_or(TiffError::MissingTag(tags::TILE_OFFSETS))?.read_u64_vec(data, MAX_TILE_OR_STRIP_COUNT)?;
            let cnts = entries.get(&tags::TILE_BYTE_COUNTS).ok_or(TiffError::MissingTag(tags::TILE_BYTE_COUNTS))?.read_u64_vec(data, MAX_TILE_OR_STRIP_COUNT)?;
            if offs.len() != cnts.len() { return Err(TiffError::InvalidIfdEntry("TileOffsets/TileByteCounts length mismatch".into())); }
            (true, tw, th, height, offs, cnts)
        } else {
            let rps = opt_u32(tags::ROWS_PER_STRIP, height)?.max(1).min(height);
            let offs = entries.get(&tags::STRIP_OFFSETS).ok_or(TiffError::MissingTag(tags::STRIP_OFFSETS))?.read_u64_vec(data, MAX_TILE_OR_STRIP_COUNT)?;
            let cnts = entries.get(&tags::STRIP_BYTE_COUNTS).ok_or(TiffError::MissingTag(tags::STRIP_BYTE_COUNTS))?.read_u64_vec(data, MAX_TILE_OR_STRIP_COUNT)?;
            if offs.len() != cnts.len() { return Err(TiffError::InvalidIfdEntry("StripOffsets/StripByteCounts length mismatch".into())); }
            (false, width, rps, rps, offs, cnts)
        };

    let ycbcr_subsampling = match entries.get(&tags::YCBCR_SUBSAMPLING) {
        Some(e) => { let v = e.read_u16_vec(data, 4)?; [v.first().copied().unwrap_or(2).max(1), v.get(1).copied().unwrap_or(2).max(1)] }
        None => [2, 2],
    };
    let ycbcr_coefficients = match entries.get(&tags::YCBCR_COEFFICIENTS) {
        Some(e) => { let v = e.read_f64_vec(data, 3)?; [v.first().copied().unwrap_or(0.299), v.get(1).copied().unwrap_or(0.587), v.get(2).copied().unwrap_or(0.114)] }
        None => [0.299, 0.587, 0.114],
    };

    Ok(TiffIfd {
        index, offset, ifd_end_offset: ifd_end as u64, next_ifd_offset, byte_order: bo, is_bigtiff: big,
        width, height, samples_per_pixel, bits_per_sample, sample_formats,
        compression: CompressionScheme::from_tag(opt_u32(tags::COMPRESSION, 1)? as u16),
        photometric: Photometric::from_tag(opt_u32(tags::PHOTOMETRIC_INTERPRETATION, 1)? as u16),
        planar_config: PlanarConfig::from_tag(opt_u32(tags::PLANAR_CONFIGURATION, 1)? as u16)?,
        predictor: Predictor::from_tag(opt_u32(tags::PREDICTOR, 1)? as u16),
        is_tiled, chunk_width, chunk_height, rows_per_strip, data_offsets, data_byte_counts,
        color_map: entries.get(&tags::COLOR_MAP).map(|e| e.read_u16_vec(data, 196_608)).transpose()?,
        extra_samples: entries.get(&tags::EXTRA_SAMPLES).map(|e| e.read_u16_vec(data, 256)).transpose()?.unwrap_or_default(),
        new_subfile_type: opt_u32(tags::NEW_SUBFILE_TYPE, 0)?,
        orientation: opt_u32(tags::ORIENTATION, 1)? as u16,
        ycbcr_subsampling, ycbcr_coefficients, entries,
    })
}
