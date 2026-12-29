// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO/IEC 15444-1 Annex B EBCOT Tier-2 tag-trees, packet header bit-coder
//! (with `0xFF` bit-stuffing), and all 5 progression order iterators:
//! `LRCP`, `RLCP`, `RPCL`, `PCRL`, `CPRL`.

use super::{J2kError, ProgressionOrder};

/// Bit-level writer with ISO/IEC 15444-1 Annex B.10 `0xFF` byte stuffing.
pub struct PacketBitWriter {
    buf: Vec<u8>,
    cur: u8,
    bits_free: u8,
    after_ff: bool,
}

impl Default for PacketBitWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl PacketBitWriter {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            cur: 0,
            bits_free: 8,
            after_ff: false,
        }
    }

    pub fn write_bit(&mut self, bit: u8) {
        self.cur = (self.cur << 1) | (bit & 1);
        self.bits_free -= 1;
        if self.bits_free == 0 {
            self.buf.push(self.cur);
            self.after_ff = self.cur == 0xFF;
            self.cur = 0;
            self.bits_free = if self.after_ff { 7 } else { 8 };
        }
    }

    pub fn write_bits(&mut self, val: u32, count: u8) {
        for i in (0..count).rev() { self.write_bit(((val >> i) & 1) as u8); }
    }
    pub fn flush(mut self) -> Vec<u8> {
        if self.bits_free < if self.after_ff { 7 } else { 8 } { self.cur <<= self.bits_free; self.buf.push(self.cur); }
        else if self.after_ff { self.buf.push(0x00); }
        self.buf
    }
}

/// Bit-level reader matching `PacketBitWriter` (including `0xFF` bit stuffing).
pub struct PacketBitReader<'a> { data: &'a [u8], pos: usize, cur: u8, bits_left: u8, after_ff: bool }

impl<'a> PacketBitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0, cur: 0, bits_left: 0, after_ff: false } }

    pub fn read_bit(&mut self) -> Result<u8, J2kError> {
        if self.bits_left == 0 {
            let b = *self
                .data
                .get(self.pos)
                .ok_or_else(|| J2kError::Truncated("packet header bitstream".into()))?;
            if self.after_ff && (b & 0x80) != 0 { return Err(J2kError::CorruptCodestream("invalid bit-stuffing after 0xFF".into())); }
            self.pos += 1;
            self.cur = b;
            self.bits_left = if self.after_ff { 7 } else { 8 };
            self.after_ff = b == 0xFF;
        }
        self.bits_left -= 1;
        Ok((self.cur >> self.bits_left) & 1)
    }

    pub fn read_bits(&mut self, count: u8) -> Result<u32, J2kError> {
        let mut v = 0u32;
        for _ in 0..count {
            v = (v << 1) | u32::from(self.read_bit()?);
        }
        Ok(v)
    }

    pub fn bytes_consumed(&self) -> usize {
        if self.after_ff && self.bits_left == 0 && self.data.get(self.pos) == Some(&0x00) { self.pos + 1 } else { self.pos }
    }
}

/// Maximum code-blocks allowed in a single packet header grid (fail-closed cap).
pub const MAX_PACKET_BLOCKS: usize = 65_536;

/// Hierarchical tag-tree used for code-block inclusion and zero-bitplane coding.
#[derive(Debug, Clone)]
pub struct TagTree {
    levels: Vec<(usize, usize, Vec<u32>)>,
    known: Vec<Vec<bool>>,
    low: Vec<Vec<u32>>,
}

impl TagTree {
    pub fn try_new(width: usize, height: usize) -> Result<Self, J2kError> {
        let total = width
            .checked_mul(height)
            .ok_or_else(|| J2kError::CorruptCodestream("tag-tree dimensions overflow".into()))?;
        if total == 0 {
            return Err(J2kError::CorruptCodestream("zero tag-tree dimension".into()));
        }
        if total > MAX_PACKET_BLOCKS {
            return Err(J2kError::BudgetExceeded { requested: total, limit: MAX_PACKET_BLOCKS });
        }
        Ok(Self::new(width, height))
    }

    pub fn new(width: usize, height: usize) -> Self {
        let mut levels = Vec::new();
        let mut known = Vec::new();
        let mut low = Vec::new();
        let mut w = width.max(1);
        let mut h = height.max(1);
        loop {
            levels.push((w, h, vec![u32::MAX; w * h]));
            known.push(vec![false; w * h]);
            low.push(vec![0u32; w * h]);
            if w == 1 && h == 1 {
                break;
            }
            w = w.div_ceil(2);
            h = h.div_ceil(2);
        }
        Self { levels, known, low }
    }

    pub fn set_leaf_value(&mut self, x: usize, y: usize, val: u32) {
        let (mut cx, mut cy) = (x, y);
        for lvl in 0..self.levels.len() {
            let (w, _h, ref mut vals) = self.levels[lvl];
            let idx = cy * w + cx;
            if val < vals[idx] {
                vals[idx] = val;
            }
            cx /= 2;
            cy /= 2;
        }
    }

    pub fn encode(&mut self, writer: &mut PacketBitWriter, x: usize, y: usize, threshold: u32) {
        let mut path = Vec::with_capacity(self.levels.len());
        let (mut cx, mut cy) = (x, y);
        for lvl in 0..self.levels.len() {
            let w = self.levels[lvl].0;
            path.push((lvl, cy * w + cx));
            cx /= 2;
            cy /= 2;
        }
        let mut min_low = 0u32;
        for &(lvl, idx) in path.iter().rev() {
            if self.low[lvl][idx] < min_low {
                self.low[lvl][idx] = min_low;
            }
            if !self.known[lvl][idx] {
                let target = self.levels[lvl].2[idx];
                while self.low[lvl][idx] < threshold {
                    if self.low[lvl][idx] >= target {
                        writer.write_bit(1);
                        self.known[lvl][idx] = true;
                        break;
                    } else {
                        writer.write_bit(0);
                        self.low[lvl][idx] += 1;
                    }
                }
            }
            min_low = self.low[lvl][idx];
        }
    }

    pub fn decode(
        &mut self,
        reader: &mut PacketBitReader<'_>,
        x: usize,
        y: usize,
        threshold: u32,
    ) -> Result<u32, J2kError> {
        let mut path = Vec::with_capacity(self.levels.len());
        let (mut cx, mut cy) = (x, y);
        for lvl in 0..self.levels.len() {
            let w = self.levels[lvl].0;
            path.push((lvl, cy * w + cx));
            cx /= 2;
            cy /= 2;
        }
        let mut min_low = 0u32;
        for &(lvl, idx) in path.iter().rev() {
            if self.low[lvl][idx] < min_low {
                self.low[lvl][idx] = min_low;
            }
            while !self.known[lvl][idx] && self.low[lvl][idx] < threshold {
                if reader.read_bit()? == 1 {
                    self.known[lvl][idx] = true;
                } else {
                    self.low[lvl][idx] += 1;
                }
            }
            min_low = self.low[lvl][idx];
        }
        Ok(min_low)
    }
}

/// Encode number of coding passes per ISO/IEC 15444-1 Table B.4.
pub fn encode_num_passes(writer: &mut PacketBitWriter, passes: u8) {
    match passes {
        1 => writer.write_bit(0),
        2 => writer.write_bits(0b10, 2),
        3..=5 => {
            writer.write_bits(0b11, 2);
            writer.write_bits(u32::from(passes - 3), 2);
        }
        6..=36 => {
            writer.write_bits(0b1111, 4);
            writer.write_bits(u32::from(passes - 6), 5);
        }
        _ => {
            writer.write_bits(0b1111_1111_1, 9);
            writer.write_bits(u32::from(passes.saturating_sub(37).min(127)), 7);
        }
    }
}

/// Decode number of coding passes per ISO/IEC 15444-1 Table B.4.
pub fn decode_num_passes(reader: &mut PacketBitReader<'_>) -> Result<u8, J2kError> {
    if reader.read_bit()? == 0 {
        return Ok(1);
    }
    if reader.read_bit()? == 0 {
        return Ok(2);
    }
    let two = reader.read_bits(2)?;
    if two != 0b11 {
        return Ok((two + 3) as u8);
    }
    let five = reader.read_bits(5)?;
    if five != 0b11111 {
        return Ok((five + 6) as u8);
    }
    let seven = reader.read_bits(7)?;
    Ok((seven + 37).min(164) as u8)
}

/// Descriptor for a single packet coordinate `(layer, resolution, component, precinct)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketCoord {
    pub layer: u16,
    pub res: u8,
    pub comp: u16,
    pub precinct: u32,
}

/// Enumerate packets in exact ISO/IEC 15444-1 progression order (`LRCP`, `RLCP`, `RPCL`, `PCRL`, `CPRL`).
pub fn progression_order_coords(
    order: ProgressionOrder,
    num_layers: u16,
    num_res: u8,
    num_comps: u16,
    num_precincts: u32,
) -> Vec<PacketCoord> {
    let cap = usize::from(num_layers) * usize::from(num_res) * usize::from(num_comps) * (num_precincts as usize);
    let mut out = Vec::with_capacity(cap.min(65_536));
    match order {
        ProgressionOrder::Lrcp => {
            for l in 0..num_layers {
                for r in 0..num_res {
                    for c in 0..num_comps {
                        for p in 0..num_precincts {
                            out.push(PacketCoord { layer: l, res: r, comp: c, precinct: p });
                        }
                    }
                }
            }
        }
        ProgressionOrder::Rlcp => {
            for r in 0..num_res {
                for l in 0..num_layers {
                    for c in 0..num_comps {
                        for p in 0..num_precincts {
                            out.push(PacketCoord { layer: l, res: r, comp: c, precinct: p });
                        }
                    }
                }
            }
        }
        ProgressionOrder::Rpcl => {
            for r in 0..num_res {
                for p in 0..num_precincts {
                    for c in 0..num_comps {
                        for l in 0..num_layers {
                            out.push(PacketCoord { layer: l, res: r, comp: c, precinct: p });
                        }
                    }
                }
            }
        }
        ProgressionOrder::Pcrl => {
            for p in 0..num_precincts {
                for c in 0..num_comps {
                    for r in 0..num_res {
                        for l in 0..num_layers {
                            out.push(PacketCoord { layer: l, res: r, comp: c, precinct: p });
                        }
                    }
                }
            }
        }
        ProgressionOrder::Cprl => {
            for c in 0..num_comps {
                for p in 0..num_precincts {
                    for r in 0..num_res {
                        for l in 0..num_layers {
                            out.push(PacketCoord { layer: l, res: r, comp: c, precinct: p });
                        }
                    }
                }
            }
        }
    }
    out
}

/// One encoded code-block packet entry inside a tile-part body.
#[derive(Debug, Clone)]
pub struct PacketBlockEntry {
    pub num_passes: u8,
    pub zero_bitplanes: u8,
    pub data: Vec<u8>,
}

/// Encode a code-block byte length using ISO/IEC 15444-1 Annex B.10.7 `Lblock` unary coding.
pub fn encode_lblock_len(writer: &mut PacketBitWriter, lblock: &mut u32, num_passes: u8, len: usize) {
    let pass_bits = (u32::BITS - u32::from(num_passes.max(1)).leading_zeros()) - 1;
    let needed = if len == 0 { 0 } else { usize::BITS - len.leading_zeros() };
    let inc = needed.saturating_sub(*lblock + pass_bits);
    for _ in 0..inc {
        writer.write_bit(1);
    }
    writer.write_bit(0);
    *lblock += inc;
    let len_bits = (*lblock + pass_bits).min(30);
    writer.write_bits(len as u32, len_bits as u8);
}

/// Decode a code-block byte length using ISO/IEC 15444-1 Annex B.10.7 `Lblock` unary coding.
pub fn decode_lblock_len(reader: &mut PacketBitReader<'_>, lblock: &mut u32, num_passes: u8) -> Result<usize, J2kError> {
    let mut inc = 0u32;
    while reader.read_bit()? == 1 {
        inc += 1;
        if inc > 32 {
            return Err(J2kError::CorruptCodestream("Lblock increment > 32".into()));
        }
    }
    *lblock = lblock.checked_add(inc).ok_or_else(|| J2kError::CorruptCodestream("Lblock overflow".into()))?;
    let pass_bits = (u32::BITS - u32::from(num_passes.max(1)).leading_zeros()) - 1;
    let len_bits = (*lblock).checked_add(pass_bits).ok_or_else(|| J2kError::CorruptCodestream("len_bits overflow".into()))?;
    if len_bits > 30 {
        return Err(J2kError::CorruptCodestream(format!("packet block len_bits {len_bits} > 30")));
    }
    Ok(reader.read_bits(len_bits as u8)? as usize)
}

/// Per-precinct, per-subband persistent Tier-2 packet state across quality layers.
/// Preserves tag-trees, inclusion flags, zero-bitplanes, and ISO B.10.7 `Lblock` (init 3).
#[derive(Debug, Clone)]
pub struct PacketLayerState {
    grid_w: usize,
    incl_tree: TagTree,
    zbp_tree: TagTree,
    included: Vec<bool>,
    zbp: Vec<u8>,
    lblocks: Vec<u32>,
}

impl PacketLayerState {
    pub fn try_new(grid_w: usize, grid_h: usize, block_count: usize) -> Result<Self, J2kError> {
        let total = grid_w.checked_mul(grid_h).ok_or_else(|| J2kError::CorruptCodestream("packet grid overflow".into()))?;
        if total == 0 { return Err(J2kError::CorruptCodestream("zero packet grid dimension".into())); }
        if total > MAX_PACKET_BLOCKS { return Err(J2kError::BudgetExceeded { requested: total, limit: MAX_PACKET_BLOCKS }); }
        if block_count > total { return Err(J2kError::CorruptCodestream(format!("block_count {block_count} > grid {grid_w}x{grid_h}"))); }
        Ok(Self {
            grid_w,
            incl_tree: TagTree::try_new(grid_w, grid_h)?,
            zbp_tree: TagTree::try_new(grid_w, grid_h)?,
            included: vec![false; block_count],
            zbp: vec![0; block_count],
            lblocks: vec![3u32; block_count],
        })
    }

    pub fn lblock(&self, idx: usize) -> u32 { self.lblocks[idx] }
}

/// Encode one quality-layer packet while persisting `incl_tree`, `zbp_tree`, and `Lblock` state.
pub fn encode_packet_layer(blocks: &[PacketBlockEntry], layer: u16, state: &mut PacketLayerState) -> Vec<u8> {
    let mut writer = PacketBitWriter::new();
    let any_nonempty = blocks.iter().any(|b| b.num_passes > 0 && !b.data.is_empty());
    if !any_nonempty || state.grid_w == 0 || blocks.len() != state.included.len() { writer.write_bit(0); return writer.flush(); }
    writer.write_bit(1);
    let gw = state.grid_w;
    for (i, b) in blocks.iter().enumerate() {
        if !state.included[i] && b.num_passes > 0 && !b.data.is_empty() {
            let (x, y) = (i % gw, i / gw);
            state.incl_tree.set_leaf_value(x, y, u32::from(layer));
            state.zbp_tree.set_leaf_value(x, y, u32::from(b.zero_bitplanes));
        }
    }
    let mut body = Vec::new();
    let thr = u32::from(layer) + 1;
    for (i, b) in blocks.iter().enumerate() {
        let (x, y) = (i % gw, i / gw);
        let has_data = b.num_passes > 0 && !b.data.is_empty();
        let active = if !state.included[i] {
            state.incl_tree.encode(&mut writer, x, y, thr);
            if has_data { state.included[i] = true; state.zbp[i] = b.zero_bitplanes; state.zbp_tree.encode(&mut writer, x, y, 64); true } else { false }
        } else { writer.write_bit(u8::from(has_data)); has_data };
        if active {
            encode_num_passes(&mut writer, b.num_passes);
            encode_lblock_len(&mut writer, &mut state.lblocks[i], b.num_passes, b.data.len());
            body.extend_from_slice(&b.data);
        }
    }
    let mut out = writer.flush();
    out.extend_from_slice(&body);
    out
}

/// Decode one quality-layer packet while persisting `incl_tree`, `zbp_tree`, and `Lblock` state.
pub fn decode_packet_layer(raw: &[u8], layer: u16, block_count: usize, state: &mut PacketLayerState) -> Result<(Vec<PacketBlockEntry>, usize), J2kError> {
    if block_count != state.included.len() { return Err(J2kError::CorruptCodestream(format!("block_count {block_count} != state {}", state.included.len()))); }
    let mut reader = PacketBitReader::new(raw);
    if reader.read_bit()? == 0 {
        return Ok(((0..block_count).map(|i| PacketBlockEntry { num_passes: 0, zero_bitplanes: state.zbp[i], data: Vec::new() }).collect(), reader.bytes_consumed()));
    }
    let (gw, thr) = (state.grid_w, u32::from(layer) + 1);
    let mut metas = Vec::with_capacity(block_count);
    for i in 0..block_count {
        let (x, y) = (i % gw, i / gw);
        let active = if !state.included[i] {
            if state.incl_tree.decode(&mut reader, x, y, thr)? <= u32::from(layer) {
                state.included[i] = true;
                state.zbp[i] = state.zbp_tree.decode(&mut reader, x, y, 64)? as u8;
                true
            } else { false }
        } else { reader.read_bit()? == 1 };
        if active {
            let passes = decode_num_passes(&mut reader)?;
            let data_len = decode_lblock_len(&mut reader, &mut state.lblocks[i], passes)?;
            if data_len > raw.len() { return Err(J2kError::Truncated("packet block length exceeds buffer".into())); }
            metas.push((passes, state.zbp[i], data_len));
        } else { metas.push((0, state.zbp[i], 0)); }
    }
    if reader.after_ff && reader.bits_left == 0 && raw.get(reader.pos) != Some(&0x00) { return Err(J2kError::CorruptCodestream("missing 0x00 stuff byte after 0xFF".into())); }
    let mut body_off = reader.bytes_consumed();
    let mut out = Vec::with_capacity(block_count);
    for (passes, zbp, len) in metas {
        if len == 0 { out.push(PacketBlockEntry { num_passes: 0, zero_bitplanes: zbp, data: Vec::new() }); }
        else {
            let end = body_off.checked_add(len).ok_or_else(|| J2kError::CorruptCodestream("packet block len overflow".into()))?;
            let slice = raw.get(body_off..end).ok_or_else(|| J2kError::Truncated("packet block payload".into()))?;
            out.push(PacketBlockEntry { num_passes: passes, zero_bitplanes: zbp, data: slice.to_vec() });
            body_off = end;
        }
    }
    Ok((out, body_off))
}

/// Fallible single-layer packet encoder rejecting invalid grids or mismatched block counts.
pub fn try_encode_packet(blocks: &[PacketBlockEntry], grid_w: usize, grid_h: usize) -> Result<Vec<u8>, J2kError> {
    let mut state = PacketLayerState::try_new(grid_w, grid_h, blocks.len())?;
    Ok(encode_packet_layer(blocks, 0, &mut state))
}

/// Encode a single-layer packet using tag-trees, Table B.4, and B.10.7 `Lblock`.
/// Callers requiring fail-closed error reporting should use `try_encode_packet`.
pub fn encode_packet(blocks: &[PacketBlockEntry], grid_w: usize, grid_h: usize) -> Vec<u8> {
    try_encode_packet(blocks, grid_w, grid_h).unwrap_or_else(|_| { let mut w = PacketBitWriter::new(); w.write_bit(0); w.flush() })
}

/// Decode a single-layer packet produced by `encode_packet`, returning `(blocks, total_bytes_consumed)`.
pub fn decode_packet(raw: &[u8], grid_w: usize, grid_h: usize, block_count: usize) -> Result<(Vec<PacketBlockEntry>, usize), J2kError> {
    let mut state = PacketLayerState::try_new(grid_w, grid_h, block_count)?;
    decode_packet_layer(raw, 0, block_count, &mut state)
}
