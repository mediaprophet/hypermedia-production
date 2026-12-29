// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO/IEC 15444-1 `.j2k` codestream marker parser and multi-tile decoder
//! (`SOC`, `SIZ`, `COD`, `COC`, `QCD`, `QCC`, `SOT`, `SOD`, `COM`, `EOC`)
//! with progressive resolution-level overview decoding (`decode_max_res_level`).

use std::collections::{BTreeMap, HashMap};

use super::color::{inverse_ict, inverse_rct};
use super::dwt::{dequantize_97, dwt2d_53_inverse, dwt2d_97_inverse, ll_dimensions};
use super::ebcot_t1::{decode_codeblock, SubbandKind};
use super::ebcot_t2::{decode_packet_layer, progression_order_coords, PacketLayerState};
use super::jp2_boxes::{parse_jp2_boxes, Jp2ColorSpace, JP2_SIGNATURE};
use super::{J2kComponent, J2kDecodeOptions, J2kError, J2kImage, ProgressionOrder, WaveletTransform};

pub const MARKER_SOC: u16 = 0xFF4F;
pub const MARKER_SIZ: u16 = 0xFF51;
pub const MARKER_COD: u16 = 0xFF52;
pub const MARKER_COC: u16 = 0xFF53;
pub const MARKER_QCD: u16 = 0xFF5C;
pub const MARKER_QCC: u16 = 0xFF5D;
pub const MARKER_COM: u16 = 0xFF64;
pub const MARKER_SOT: u16 = 0xFF90;
pub const MARKER_SOD: u16 = 0xFF93;
pub const MARKER_EOC: u16 = 0xFFD9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct J2kCompSiz { pub bit_depth: u8, pub signed: bool, pub dx: u8, pub dy: u8 }

#[derive(Debug, Clone)]
pub struct J2kHeader {
    pub xsiz: u32, pub ysiz: u32, pub xosiz: u32, pub yosiz: u32,
    pub xtsiz: u32, pub ytsiz: u32, pub xtosiz: u32, pub ytosiz: u32,
    pub components: Vec<J2kCompSiz>,
    pub progression_order: ProgressionOrder,
    pub num_layers: u16,
    pub mct: bool,
    pub decomposition_levels: u8,
    pub codeblock_width: usize,
    pub codeblock_height: usize,
    pub wavelet: WaveletTransform,
    pub guard_bits: u8,
    pub quant_style: u8,
    pub quant_step_base: f64,
    pub quant_step_table: Vec<f64>,
    pub precinct_sizes: Vec<(u8, u8)>,
    pub main_header_end: usize,
}

impl J2kHeader {
    pub fn width(&self) -> u32 { self.xsiz.saturating_sub(self.xosiz) }
    pub fn height(&self) -> u32 { self.ysiz.saturating_sub(self.yosiz) }
    pub fn num_tiles_x(&self) -> u32 { self.xsiz.saturating_sub(self.xtosiz).div_ceil(self.xtsiz.max(1)) }
    pub fn num_tiles_y(&self) -> u32 { self.ysiz.saturating_sub(self.ytosiz).div_ceil(self.ytsiz.max(1)) }
}

fn decode_qcd_step(q16: u16) -> f64 {
    (1.0 + (q16 & 0x07FF) as f64 / 2048.0) * 2.0f64.powi(-((q16 >> 11) as i32))
}

#[derive(Debug, Clone)]
pub struct J2kTilePart<'a> { pub tile_index: u16, pub part_index: u8, pub payload: &'a [u8] }

fn be_u16(d: &[u8], off: usize) -> Result<u16, J2kError> {
    let s: [u8; 2] = d.get(off..off + 2).and_then(|x| x.try_into().ok()).ok_or_else(|| J2kError::Truncated("J2K u16".into()))?;
    Ok(u16::from_be_bytes(s))
}
fn be_u32(d: &[u8], off: usize) -> Result<u32, J2kError> {
    let s: [u8; 4] = d.get(off..off + 4).and_then(|x| x.try_into().ok()).ok_or_else(|| J2kError::Truncated("J2K u32".into()))?;
    Ok(u32::from_be_bytes(s))
}

/// Parse `.j2k` main header (`SOC` through first `SOT` or `EOC`).
pub fn parse_j2k_header(data: &[u8]) -> Result<J2kHeader, J2kError> {
    if data.len() < 4 || be_u16(data, 0)? != MARKER_SOC { return Err(J2kError::InvalidMagic); }
    let (mut pos, mut siz_ok, mut cod_ok, mut qcd_raw) = (2usize, false, false, None::<Vec<u8>>);
    let mut hdr = J2kHeader {
        xsiz: 0, ysiz: 0, xosiz: 0, yosiz: 0, xtsiz: 0, ytsiz: 0, xtosiz: 0, ytosiz: 0,
        components: Vec::new(), progression_order: ProgressionOrder::Lrcp, num_layers: 1, mct: false,
        decomposition_levels: 0, codeblock_width: 64, codeblock_height: 64,
        wavelet: WaveletTransform::Reversible53, guard_bits: 1, quant_style: 0,
        quant_step_base: 1.0, quant_step_table: Vec::new(), precinct_sizes: Vec::new(), main_header_end: 0,
    };

    while pos + 2 <= data.len() {
        let marker = be_u16(data, pos)?;
        if marker == MARKER_SOT || marker == MARKER_EOC { hdr.main_header_end = pos; break; }
        pos += 2;
        let seg_len = be_u16(data, pos)? as usize;
        if seg_len < 2 || pos + seg_len > data.len() { return Err(J2kError::Truncated(format!("marker 0x{marker:04X} segment"))); }
        let seg = &data[pos + 2..pos + seg_len];
        pos += seg_len;
        match marker {
            MARKER_SIZ => {
                if seg.len() < 36 { return Err(J2kError::Truncated("SIZ segment".into())); }
                hdr.xsiz = be_u32(seg, 2)?; hdr.ysiz = be_u32(seg, 6)?;
                hdr.xosiz = be_u32(seg, 10)?; hdr.yosiz = be_u32(seg, 14)?;
                hdr.xtsiz = be_u32(seg, 18)?; hdr.ytsiz = be_u32(seg, 22)?;
                hdr.xtosiz = be_u32(seg, 26)?; hdr.ytosiz = be_u32(seg, 30)?;
                let csiz = be_u16(seg, 34)? as usize;
                if csiz == 0 || csiz > 16 || seg.len() < 36 + csiz * 3 {
                    return Err(J2kError::CorruptCodestream(format!("invalid SIZ csiz={csiz}")));
                }
                hdr.components.clear();
                for c in 0..csiz {
                    let b = seg[36 + c * 3];
                    let bit_depth = (b & 0x7F).saturating_add(1);
                    if !(1..=16).contains(&bit_depth) { return Err(J2kError::Unsupported(format!("bit depth {bit_depth}"))); }
                    hdr.components.push(J2kCompSiz { bit_depth, signed: (b & 0x80) != 0, dx: seg[36 + c * 3 + 1].max(1), dy: seg[36 + c * 3 + 2].max(1) });
                }
                siz_ok = true;
            }
            MARKER_COD => {
                if seg.len() < 10 { return Err(J2kError::Truncated("COD segment".into())); }
                let scod = seg[0];
                hdr.progression_order = ProgressionOrder::from_byte(seg[1])?;
                hdr.num_layers = be_u16(seg, 2)?;
                if hdr.num_layers == 0 { return Err(J2kError::CorruptCodestream("COD num_layers == 0".into())); }
                hdr.mct = seg[4] != 0;
                hdr.decomposition_levels = seg[5].min(10);
                let cbw_exp = usize::from(seg[6] & 0x0F);
                let cbh_exp = usize::from(seg[7] & 0x0F);
                if cbw_exp > 8 || cbh_exp > 8 {
                    return Err(J2kError::CorruptCodestream("code-block exponent > 8".into()));
                }
                hdr.codeblock_width = 1usize << (cbw_exp + 2);
                hdr.codeblock_height = 1usize << (cbh_exp + 2);
                if hdr.codeblock_width * hdr.codeblock_height > 4096 {
                    return Err(J2kError::CorruptCodestream(format!(
                        "code-block area {}x{} exceeds ISO limit 4096",
                        hdr.codeblock_width, hdr.codeblock_height
                    )));
                }
                hdr.wavelet = if seg[9] == 1 { WaveletTransform::Reversible53 } else { WaveletTransform::Irreversible97 };
                hdr.precinct_sizes.clear();
                if (scod & 0x01) != 0 {
                    let needed = 10 + usize::from(hdr.decomposition_levels) + 1;
                    if seg.len() < needed { return Err(J2kError::Truncated("COD precinct sizes".into())); }
                    for i in 0..=usize::from(hdr.decomposition_levels) {
                        let b = seg[10 + i];
                        hdr.precinct_sizes.push((b & 0x0F, (b >> 4) & 0x0F));
                    }
                }
                cod_ok = true;
            }
            MARKER_QCD => {
                if seg.is_empty() { return Err(J2kError::Truncated("QCD segment".into())); }
                qcd_raw = Some(seg.to_vec());
            }
            MARKER_COC | MARKER_QCC | MARKER_COM => {}
            _ => {}
        }
    }
    let Some(qcd_seg) = qcd_raw else {
        return Err(J2kError::CorruptCodestream("missing mandatory SIZ/COD/QCD marker".into()));
    };
    if !siz_ok || !cod_ok { return Err(J2kError::CorruptCodestream("missing mandatory SIZ/COD/QCD marker".into())); }
    if hdr.xosiz >= hdr.xsiz || hdr.yosiz >= hdr.ysiz {
        return Err(J2kError::CorruptCodestream("invalid image origin >= size".into()));
    }
    if hdr.xtosiz >= hdr.xsiz || hdr.ytosiz >= hdr.ysiz || hdr.xtosiz > hdr.xosiz || hdr.ytosiz > hdr.yosiz {
        return Err(J2kError::CorruptCodestream("invalid tile origin".into()));
    }
    if hdr.xtsiz == 0 || hdr.ytsiz == 0 {
        return Err(J2kError::CorruptCodestream("zero J2K tile dimension".into()));
    }
    if hdr.xtosiz.checked_add(hdr.xtsiz).is_none_or(|v| v <= hdr.xosiz)
        || hdr.ytosiz.checked_add(hdr.ytsiz).is_none_or(|v| v <= hdr.yosiz)
    {
        return Err(J2kError::CorruptCodestream("first tile does not overlap image".into()));
    }
    hdr.quant_style = qcd_seg[0] & 0x1F;
    hdr.guard_bits = (qcd_seg[0] >> 5) & 0x07;
    let n_sb = 1 + 3 * usize::from(hdr.decomposition_levels);
    match hdr.quant_style {
        0 => hdr.quant_step_table.clear(),
        1 => {
            if qcd_seg.len() < 3 { return Err(J2kError::Truncated("QCD scalar derived".into())); }
            let q16 = be_u16(&qcd_seg, 1)?;
            let eps0 = (q16 >> 11) as i32;
            let mu0 = (q16 & 0x07FF) as f64 / 2048.0;
            hdr.quant_step_base = (1.0 + mu0) * 2.0f64.powi(-eps0);
            hdr.quant_step_table = Vec::with_capacity(n_sb);
            hdr.quant_step_table.push(hdr.quant_step_base);
            for r in 1..=hdr.decomposition_levels {
                let eps_b = eps0 - i32::from(r - 1);
                let step = (1.0 + mu0) * 2.0f64.powi(-eps_b);
                hdr.quant_step_table.extend_from_slice(&[step, step, step]);
            }
        }
        2 => {
            if qcd_seg.len() < 1 + 2 * n_sb {
                return Err(J2kError::Truncated(format!("QCD expounded needs {} bytes, got {}", 1 + 2 * n_sb, qcd_seg.len())));
            }
            hdr.quant_step_table = Vec::with_capacity(n_sb);
            for i in 0..n_sb {
                hdr.quant_step_table.push(decode_qcd_step(be_u16(&qcd_seg, 1 + i * 2)?));
            }
            hdr.quant_step_base = hdr.quant_step_table[0];
        }
        other => return Err(J2kError::Unsupported(format!("QCD quantization style {other}"))),
    }
    Ok(hdr)
}

/// Auto-detect `.jp2` container or raw `.j2k` codestream and decode it.
pub fn decode_j2k_or_jp2(data: &[u8], options: J2kDecodeOptions) -> Result<J2kImage, J2kError> {
    if data.len() >= 12 && data[..12] == JP2_SIGNATURE {
        let doc = parse_jp2_boxes(data)?;
        let cs = doc.codestream.ok_or_else(|| J2kError::CorruptBox("missing jp2c".into()))?;
        let mut img = decode_j2k(cs, options)?;
        img.color_space = doc.color_space; img.icc_profile = doc.icc_profile;
        img.geojp2_geotiff = doc.geojp2_geotiff; img.gmljp2 = doc.gmljp2;
        Ok(img)
    } else {
        decode_j2k(data, options)
    }
}

/// Decode a raw `.j2k` codestream including multi-tile assembly and progressive `decode_max_res_level`.
pub fn decode_j2k(data: &[u8], options: J2kDecodeOptions) -> Result<J2kImage, J2kError> {
    let hdr = parse_j2k_header(data)?;
    let total_samples = (hdr.width() as usize).checked_mul(hdr.height() as usize)
        .and_then(|v| v.checked_mul(hdr.components.len())).ok_or_else(|| J2kError::CorruptCodestream("image sample count overflow".into()))?;
    if total_samples > options.max_samples { return Err(J2kError::BudgetExceeded { requested: total_samples, limit: options.max_samples }); }
    let tile_parts = parse_tile_parts(data, hdr.main_header_end)?;
    let num_comps = hdr.components.len();
    let max_res = hdr.decomposition_levels;
    let target_res = options.decode_max_res_level.unwrap_or(max_res).min(max_res);
    let skip_levels = max_res - target_res;
    let out_w = (0..skip_levels).fold(hdr.width() as usize, |w, _| w.div_ceil(2)).max(1) as u32;
    let out_h = (0..skip_levels).fold(hdr.height() as usize, |h, _| h.div_ceil(2)).max(1) as u32;

    let mut out_comps: Vec<J2kComponent> = hdr.components.iter().map(|cs| {
        let (cw, ch) = (out_w.div_ceil(u32::from(cs.dx)), out_h.div_ceil(u32::from(cs.dy)));
        J2kComponent { width: cw, height: ch, bit_depth: cs.bit_depth, signed: cs.signed, dx: cs.dx, dy: cs.dy, samples: vec![0i32; (cw as usize) * (ch as usize)] }
    }).collect();

    let (ntx, nty) = (hdr.num_tiles_x(), hdr.num_tiles_y());
    let total_tiles = (ntx as usize).checked_mul(nty as usize)
        .ok_or_else(|| J2kError::CorruptCodestream("tile grid overflow".into()))?;
    let mut grouped: BTreeMap<u16, Vec<J2kTilePart<'_>>> = BTreeMap::new();
    for tp in tile_parts {
        if usize::from(tp.tile_index) >= total_tiles { return Err(J2kError::CorruptCodestream(format!("tile_index {} >= {total_tiles}", tp.tile_index))); }
        grouped.entry(tp.tile_index).or_default().push(tp);
    }
    for (tile_index, mut parts) in grouped {
        parts.sort_by_key(|p| p.part_index);
        if parts.windows(2).any(|w| w[0].part_index == w[1].part_index) { return Err(J2kError::CorruptCodestream(format!("duplicate tile-part for tile {tile_index}"))); }
        let mut owned_buf = Vec::new();
        let tile_payload: &[u8] = if parts.len() == 1 { parts[0].payload } else {
            let total_len: usize = parts.iter().try_fold(0usize, |acc, p| acc.checked_add(p.payload.len())).ok_or_else(|| J2kError::CorruptCodestream("tile-part len overflow".into()))?;
            owned_buf.reserve_exact(total_len);
            for p in &parts { owned_buf.extend_from_slice(p.payload); }
            &owned_buf
        };
        let (tx, ty) = (u32::from(tile_index) % ntx, u32::from(tile_index) / ntx);
        let tx0 = tx.checked_mul(hdr.xtsiz).and_then(|v| hdr.xtosiz.checked_add(v))
            .ok_or_else(|| J2kError::CorruptCodestream("tile x0 overflow".into()))?.max(hdr.xosiz);
        let ty0 = ty.checked_mul(hdr.ytsiz).and_then(|v| hdr.ytosiz.checked_add(v))
            .ok_or_else(|| J2kError::CorruptCodestream("tile y0 overflow".into()))?.max(hdr.yosiz);
        let tx1 = (tx + 1).checked_mul(hdr.xtsiz).and_then(|v| hdr.xtosiz.checked_add(v))
            .ok_or_else(|| J2kError::CorruptCodestream("tile x1 overflow".into()))?.min(hdr.xsiz);
        let ty1 = (ty + 1).checked_mul(hdr.ytsiz).and_then(|v| hdr.ytosiz.checked_add(v))
            .ok_or_else(|| J2kError::CorruptCodestream("tile y1 overflow".into()))?.min(hdr.ysiz);
        let tw = tx1.checked_sub(tx0).ok_or_else(|| J2kError::CorruptCodestream("tile width underflow".into()))? as usize;
        let th = ty1.checked_sub(ty0).ok_or_else(|| J2kError::CorruptCodestream("tile height underflow".into()))? as usize;
        let tile_samples = tw.checked_mul(th).and_then(|v| v.checked_mul(num_comps))
            .ok_or_else(|| J2kError::CorruptCodestream("tile sample count overflow".into()))?;
        if tile_samples > options.max_samples {
            return Err(J2kError::BudgetExceeded { requested: tile_samples, limit: options.max_samples });
        }
        let tile_planes = decode_tile_payload(&hdr, tile_payload, tw, th, target_res)?;
        let out_tx0 = (0..skip_levels).fold((tx0 - hdr.xosiz) as usize, |v, _| v.div_ceil(2));
        let out_ty0 = (0..skip_levels).fold((ty0 - hdr.yosiz) as usize, |v, _| v.div_ceil(2));
        for (c_idx, (plane, pw, ph)) in tile_planes.into_iter().enumerate() {
            let oc = &mut out_comps[c_idx];
            let (ocw, och) = (oc.width as usize, oc.height as usize);
            for py in 0..ph {
                let dy = out_ty0 + py; if dy >= och { break; }
                for px in 0..pw {
                    let dx = out_tx0 + px; if dx >= ocw { break; }
                    oc.samples[dy * ocw + dx] = plane[py * pw + px];
                }
            }
        }
    }

    Ok(J2kImage {
        width: out_w, height: out_h, components: out_comps, wavelet: hdr.wavelet,
        progression_order: hdr.progression_order, decomposition_levels: hdr.decomposition_levels,
        color_space: if num_comps == 1 { Jp2ColorSpace::Grayscale } else { Jp2ColorSpace::Srgb },
        icc_profile: None, geojp2_geotiff: None, gmljp2: None,
    })
}

fn parse_tile_parts<'a>(data: &'a [u8], start: usize) -> Result<Vec<J2kTilePart<'a>>, J2kError> {
    let (mut parts, mut pos) = (Vec::new(), start);
    while pos + 2 <= data.len() {
        let marker = be_u16(data, pos)?;
        if marker == MARKER_EOC { break; }
        if marker != MARKER_SOT { return Err(J2kError::CorruptCodestream(format!("expected SOT (0xFF90) at {pos}, got 0x{marker:04X}"))); }
        if be_u16(data, pos + 2)? != 10 || pos + 12 > data.len() { return Err(J2kError::Truncated("SOT segment".into())); }
        let tile_index = be_u16(data, pos + 4)?;
        let psot = be_u32(data, pos + 6)? as usize;
        let part_index = data[pos + 10];
        let tile_end = if psot == 0 {
            let eoc_pos = data.len().saturating_sub(2);
            if eoc_pos >= pos + 12 && be_u16(data, eoc_pos).ok() == Some(MARKER_EOC) { eoc_pos } else { data.len() }
        } else { pos.checked_add(psot).ok_or_else(|| J2kError::CorruptCodestream("SOT psot overflow".into()))? };
        if tile_end > data.len() || tile_end < pos + 14 { return Err(J2kError::Truncated("tile-part body".into())); }
        if be_u16(data, pos + 12)? != MARKER_SOD { return Err(J2kError::CorruptCodestream("expected SOD (0xFF93)".into())); }
        parts.push(J2kTilePart { tile_index, part_index, payload: &data[pos + 14..tile_end] });
        pos = tile_end;
    }
    Ok(parts)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SubbandRect { pub x: usize, pub y: usize, pub w: usize, pub h: usize, pub kind: SubbandKind, pub res_level: u8 }

pub(crate) fn compute_subbands(width: usize, height: usize, levels: u8) -> Vec<SubbandRect> {
    let mut out = Vec::with_capacity(1 + usize::from(levels) * 3);
    let (llw, llh) = ll_dimensions(width, height, levels);
    out.push(SubbandRect { x: 0, y: 0, w: llw, h: llh, kind: SubbandKind::Ll, res_level: 0 });
    for r in 1..=levels {
        let prev = levels - r;
        let ((pw, ph), (cw, ch)) = (ll_dimensions(width, height, prev), ll_dimensions(width, height, prev + 1));
        if pw > cw { out.push(SubbandRect { x: cw, y: 0, w: pw - cw, h: ch, kind: SubbandKind::Hl, res_level: r }); }
        if ph > ch { out.push(SubbandRect { x: 0, y: ch, w: cw, h: ph - ch, kind: SubbandKind::Lh, res_level: r }); }
        if pw > cw && ph > ch { out.push(SubbandRect { x: cw, y: ch, w: pw - cw, h: ph - ch, kind: SubbandKind::Hh, res_level: r }); }
    }
    out
}

fn subband_qcd_index(sb: &SubbandRect) -> usize {
    match sb.kind {
        SubbandKind::Ll => 0,
        SubbandKind::Hl => 1 + (usize::from(sb.res_level) - 1) * 3,
        SubbandKind::Lh => 2 + (usize::from(sb.res_level) - 1) * 3,
        SubbandKind::Hh => 3 + (usize::from(sb.res_level) - 1) * 3,
    }
}

fn decode_tile_payload(hdr: &J2kHeader, payload: &[u8], tw: usize, th: usize, target_res: u8) -> Result<Vec<(Vec<i32>, usize, usize)>, J2kError> {
    let num_comps = hdr.components.len();
    let max_res = hdr.decomposition_levels;
    let subbands = compute_subbands(tw, th, max_res);
    let tile_px = tw.checked_mul(th).ok_or_else(|| J2kError::CorruptCodestream("tile pixel overflow".into()))?;
    let mut dwt_bufs = vec![vec![0i32; tile_px]; num_comps];
    let (mut off, cbw, cbh) = (0usize, hdr.codeblock_width.max(4), hdr.codeblock_height.max(4));
    let mut res_precincts = Vec::with_capacity(usize::from(max_res) + 1);
    for r in 0..=max_res {
        let (rw, rh) = ll_dimensions(tw, th, max_res - r);
        let (px_exp, py_exp) = hdr.precinct_sizes.get(usize::from(r)).copied().unwrap_or((15, 15));
        let (pw, ph) = (1usize << px_exp.min(15), 1usize << py_exp.min(15));
        let npx = rw.div_ceil(pw).max(1);
        let npy = rh.div_ceil(ph).max(1);
        let np = npx.checked_mul(npy).ok_or_else(|| J2kError::CorruptCodestream("precinct count overflow".into()))?;
        res_precincts.push((npx, pw, ph, np));
    }
    let max_precincts = res_precincts.iter().map(|t| t.3).max().unwrap_or(1).max(1);
    let total_coords = usize::from(hdr.num_layers)
        .checked_mul(usize::from(max_res) + 1)
        .and_then(|v| v.checked_mul(num_comps))
        .and_then(|v| v.checked_mul(max_precincts))
        .ok_or_else(|| J2kError::CorruptCodestream("packet count overflow".into()))?;
    if total_coords > 262_144 {
        return Err(J2kError::BudgetExceeded { requested: total_coords, limit: 262_144 });
    }

    struct CbAccum {
        comp: usize, dst_x: usize, dst_y: usize, bw: usize, bh: usize,
        kind: SubbandKind, max_bp: u8, zero_bitplanes: u8, total_passes: u8,
        data: Vec<u8>, has_zbp: bool,
    }
    let mut pkt_states: HashMap<(usize, usize, usize), PacketLayerState> = HashMap::new();
    let mut cb_accum: HashMap<(usize, usize, usize, usize), CbAccum> = HashMap::new();

    for coord in progression_order_coords(hdr.progression_order, hdr.num_layers, max_res + 1, num_comps as u16, max_precincts as u32) {
        let (npx, pw, ph, np) = res_precincts[usize::from(coord.res)];
        let p_idx = coord.precinct as usize;
        if p_idx >= np { continue; }
        let (px0, py0) = ((p_idx % npx) * pw, (p_idx / npx) * ph);
        let c = usize::from(coord.comp);
        let max_bp = hdr.components[c].bit_depth.saturating_add(hdr.guard_bits).saturating_add(4).min(30);
        for (sb_idx, sb) in subbands.iter().enumerate().filter(|(_, sb)| sb.res_level == coord.res) {
            if off > payload.len() { return Err(J2kError::Truncated("tile-part packet offset".into())); }
            let sx = if np == 1 { 0 } else { px0.min(sb.w) };
            let sy = if np == 1 { 0 } else { py0.min(sb.h) };
            let sw = if np == 1 { sb.w } else { (sb.w - sx).min(pw) };
            let sh = if np == 1 { sb.h } else { (sb.h - sy).min(ph) };
            if sw == 0 || sh == 0 { continue; }
            let (nx, ny) = (sw.div_ceil(cbw), sh.div_ceil(cbh));
            let nblocks = nx.checked_mul(ny).ok_or_else(|| J2kError::CorruptCodestream("code-block grid overflow".into()))?;
            let state = match pkt_states.entry((c, sb_idx, p_idx)) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(PacketLayerState::try_new(nx, ny, nblocks)?),
            };
            let (entries, consumed) = decode_packet_layer(&payload[off..], coord.layer, nblocks, state)?;
            off = off.checked_add(consumed).ok_or_else(|| J2kError::CorruptCodestream("packet offset overflow".into()))?;
            if off > payload.len() { return Err(J2kError::Truncated("packet consumed past tile-part".into())); }
            if coord.res <= target_res {
                for (bi, entry) in entries.into_iter().enumerate() {
                    if entry.num_passes == 0 || entry.data.is_empty() { continue; }
                    let (bx, by) = ((bi % nx) * cbw, (bi / nx) * cbh);
                    let (bw, bh) = ((sw - bx).min(cbw), (sh - by).min(cbh));
                    let acc = cb_accum.entry((c, sb_idx, p_idx, bi)).or_insert_with(|| CbAccum {
                        comp: c, dst_x: sb.x + sx + bx, dst_y: sb.y + sy + by, bw, bh,
                        kind: sb.kind, max_bp, zero_bitplanes: entry.zero_bitplanes,
                        total_passes: 0, data: Vec::new(), has_zbp: false,
                    });
                    if !acc.has_zbp { acc.zero_bitplanes = entry.zero_bitplanes; acc.has_zbp = true; }
                    acc.total_passes = acc.total_passes.checked_add(entry.num_passes).filter(|&p| p <= 164)
                        .ok_or_else(|| J2kError::CorruptCodestream("code-block total_passes > 164".into()))?;
                    acc.data.extend_from_slice(&entry.data);
                }
            }
        }
    }
    for acc in cb_accum.into_values() {
        let decoded = decode_codeblock(&acc.data, acc.bw, acc.bh, acc.kind, acc.max_bp, acc.zero_bitplanes, acc.total_passes)?;
        for ry in 0..acc.bh {
            for rx in 0..acc.bw {
                dwt_bufs[acc.comp][(acc.dst_y + ry) * tw + (acc.dst_x + rx)] = decoded[ry * acc.bw + rx];
            }
        }
    }

    let (rw, rh) = ll_dimensions(tw, th, max_res - target_res);
    let (mut float_planes, mut int_planes) = (Vec::with_capacity(num_comps), Vec::with_capacity(num_comps));
    for c in 0..num_comps {
        let mut sub_i = vec![0i32; rw * rh];
        for y in 0..rh { sub_i[y * rw..(y + 1) * rw].copy_from_slice(&dwt_bufs[c][y * tw..y * tw + rw]); }
        match hdr.wavelet {
            WaveletTransform::Reversible53 => { dwt2d_53_inverse(&mut sub_i, rw, rh, target_res); int_planes.push(sub_i); }
            WaveletTransform::Irreversible97 => {
                let mut f = vec![0.0f64; rw * rh];
                for sb in subbands.iter().filter(|sb| sb.res_level <= target_res) {
                    let step = hdr.quant_step_table.get(subband_qcd_index(sb)).copied().unwrap_or(hdr.quant_step_base);
                    let s = step.max(1e-6);
                    for ry in 0..sb.h {
                        for rx in 0..sb.w {
                            let idx = (sb.y + ry) * rw + (sb.x + rx);
                            let v = sub_i[idx];
                            if v != 0 { f[idx] = (f64::from(v) + if v > 0 { 0.5 } else { -0.5 }) * s; }
                        }
                    }
                }
                if hdr.quant_step_table.is_empty() { f = dequantize_97(&sub_i, hdr.quant_step_base); }
                dwt2d_97_inverse(&mut f, rw, rh, target_res);
                float_planes.push(f);
            }
        }
    }

    match hdr.wavelet {
        WaveletTransform::Reversible53 => {
            if hdr.mct && num_comps >= 3 {
                let (h, r) = int_planes.split_at_mut(1);
                let (m, t) = r.split_at_mut(1);
                inverse_rct(&mut h[0], &mut m[0], &mut t[0]);
            }
            for (c, plane) in int_planes.iter_mut().enumerate() {
                if !hdr.components[c].signed {
                    let shift = 1i32 << (hdr.components[c].bit_depth - 1);
                    let max_v = (1i32 << hdr.components[c].bit_depth) - 1;
                    for v in plane.iter_mut() { *v = (*v + shift).clamp(0, max_v); }
                }
            }
            Ok(int_planes.into_iter().map(|p| (p, rw, rh)).collect())
        }
        WaveletTransform::Irreversible97 => {
            if hdr.mct && num_comps >= 3 {
                let (h, r) = float_planes.split_at_mut(1);
                let (m, t) = r.split_at_mut(1);
                inverse_ict(&mut h[0], &mut m[0], &mut t[0]);
            }
            Ok(float_planes.into_iter().enumerate().map(|(c, fp)| {
                let (signed, bd) = (hdr.components[c].signed, hdr.components[c].bit_depth);
                let shift = if signed { 0.0 } else { (1i32 << (bd - 1)) as f64 };
                let (lo, hi) = if signed { (-(1i32 << (bd - 1)), (1i32 << (bd - 1)) - 1) } else { (0, (1i32 << bd) - 1) };
                (fp.into_iter().map(|v| (v + shift).round().clamp(lo as f64, hi as f64) as i32).collect(), rw, rh)
            }).collect())
        }
    }
}
