// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO/IEC 15444-1 Annex C MQ arithmetic coder (47-state probability estimator,
//! `A`/`C`/`CT`/`B` registers, and `0xFF` byte-stuffing).

/// Probability state entry `(Qe, NMPS, NLPS, SWITCH)` from ISO/IEC 15444-1 Table C.2.
#[derive(Debug, Clone, Copy)]
struct MqState {
    qe: u32,
    nmps: u8,
    nlps: u8,
    switch: bool,
}

const MQ_STATES: [MqState; 47] = [
    MqState { qe: 0x5601, nmps: 1, nlps: 1, switch: true },
    MqState { qe: 0x3401, nmps: 2, nlps: 6, switch: false },
    MqState { qe: 0x1801, nmps: 3, nlps: 9, switch: false },
    MqState { qe: 0x0AC1, nmps: 4, nlps: 12, switch: false },
    MqState { qe: 0x0521, nmps: 5, nlps: 29, switch: false },
    MqState { qe: 0x0221, nmps: 38, nlps: 33, switch: false },
    MqState { qe: 0x5601, nmps: 7, nlps: 6, switch: true },
    MqState { qe: 0x5401, nmps: 8, nlps: 14, switch: false },
    MqState { qe: 0x4801, nmps: 9, nlps: 14, switch: false },
    MqState { qe: 0x3801, nmps: 10, nlps: 14, switch: false },
    MqState { qe: 0x3001, nmps: 11, nlps: 17, switch: false },
    MqState { qe: 0x2401, nmps: 12, nlps: 18, switch: false },
    MqState { qe: 0x1C01, nmps: 13, nlps: 20, switch: false },
    MqState { qe: 0x1601, nmps: 29, nlps: 21, switch: false },
    MqState { qe: 0x5601, nmps: 15, nlps: 14, switch: true },
    MqState { qe: 0x5401, nmps: 16, nlps: 14, switch: false },
    MqState { qe: 0x5101, nmps: 17, nlps: 15, switch: false },
    MqState { qe: 0x4801, nmps: 18, nlps: 16, switch: false },
    MqState { qe: 0x3801, nmps: 19, nlps: 17, switch: false },
    MqState { qe: 0x3401, nmps: 20, nlps: 18, switch: false },
    MqState { qe: 0x3001, nmps: 21, nlps: 19, switch: false },
    MqState { qe: 0x2801, nmps: 22, nlps: 19, switch: false },
    MqState { qe: 0x2401, nmps: 23, nlps: 20, switch: false },
    MqState { qe: 0x2201, nmps: 24, nlps: 21, switch: false },
    MqState { qe: 0x1C01, nmps: 25, nlps: 22, switch: false },
    MqState { qe: 0x1801, nmps: 26, nlps: 23, switch: false },
    MqState { qe: 0x1601, nmps: 27, nlps: 24, switch: false },
    MqState { qe: 0x1401, nmps: 28, nlps: 25, switch: false },
    MqState { qe: 0x1201, nmps: 29, nlps: 26, switch: false },
    MqState { qe: 0x1101, nmps: 30, nlps: 27, switch: false },
    MqState { qe: 0x0AC1, nmps: 31, nlps: 28, switch: false },
    MqState { qe: 0x09C1, nmps: 32, nlps: 29, switch: false },
    MqState { qe: 0x08A1, nmps: 33, nlps: 30, switch: false },
    MqState { qe: 0x0521, nmps: 34, nlps: 31, switch: false },
    MqState { qe: 0x0441, nmps: 35, nlps: 32, switch: false },
    MqState { qe: 0x02A1, nmps: 36, nlps: 33, switch: false },
    MqState { qe: 0x0221, nmps: 37, nlps: 34, switch: false },
    MqState { qe: 0x0141, nmps: 38, nlps: 35, switch: false },
    MqState { qe: 0x0111, nmps: 39, nlps: 36, switch: false },
    MqState { qe: 0x0085, nmps: 40, nlps: 37, switch: false },
    MqState { qe: 0x0049, nmps: 41, nlps: 38, switch: false },
    MqState { qe: 0x0025, nmps: 42, nlps: 39, switch: false },
    MqState { qe: 0x0015, nmps: 43, nlps: 40, switch: false },
    MqState { qe: 0x0009, nmps: 44, nlps: 41, switch: false },
    MqState { qe: 0x0005, nmps: 45, nlps: 42, switch: false },
    MqState { qe: 0x0001, nmps: 45, nlps: 43, switch: false },
    MqState { qe: 0x5601, nmps: 46, nlps: 46, switch: false }, // uniform context
];

/// Adaptive context state holding `(state_idx, mps)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MqContext {
    pub state: u8,
    pub mps: u8,
}

impl MqContext {
    pub const fn new(state: u8, mps: u8) -> Self {
        Self { state, mps }
    }
}

/// ISO/IEC 15444-1 Annex C MQ arithmetic encoder.
pub struct MqEncoder {
    a: u32,
    c: u32,
    ct: i32,
    buf: Vec<u8>,
    b: u8,
    has_b: bool,
}

impl Default for MqEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl MqEncoder {
    pub fn new() -> Self {
        Self {
            a: 0x8000,
            c: 0,
            ct: 12,
            buf: Vec::new(),
            b: 0,
            has_b: false,
        }
    }

    #[inline]
    pub fn encode(&mut self, ctx: &mut MqContext, bit: u8) {
        let bit = bit & 1;
        if bit == ctx.mps {
            self.code_mps(ctx);
        } else {
            self.code_lps(ctx);
        }
    }

    fn code_mps(&mut self, ctx: &mut MqContext) {
        let st = MQ_STATES[usize::from(ctx.state)];
        self.a -= st.qe;
        if (self.a & 0x8000) == 0 {
            if self.a < st.qe {
                self.a = st.qe;
            } else {
                self.c += st.qe;
            }
            ctx.state = st.nmps;
            self.renorm_e();
        } else {
            self.c += st.qe;
        }
    }

    fn code_lps(&mut self, ctx: &mut MqContext) {
        let st = MQ_STATES[usize::from(ctx.state)];
        self.a -= st.qe;
        if self.a < st.qe {
            self.c += st.qe;
        } else {
            self.a = st.qe;
        }
        if st.switch {
            ctx.mps ^= 1;
        }
        ctx.state = st.nlps;
        self.renorm_e();
    }

    fn renorm_e(&mut self) {
        loop {
            self.a <<= 1;
            self.c <<= 1;
            self.ct -= 1;
            if self.ct == 0 {
                self.byte_out();
            }
            if (self.a & 0x8000) != 0 {
                break;
            }
        }
    }

    fn byte_out(&mut self) {
        if self.has_b && self.b == 0xFF {
            self.buf.push(self.b);
            self.b = (self.c >> 20) as u8;
            self.c &= 0xFFFFF;
            self.ct = 7;
        } else if (self.c & 0x0800_0000) != 0 {
            if self.has_b {
                self.b = self.b.wrapping_add(1);
                if self.b == 0xFF {
                    self.c &= 0x07FF_FFFF;
                    self.buf.push(self.b);
                    self.b = (self.c >> 20) as u8;
                    self.c &= 0xFFFFF;
                    self.ct = 7;
                    return;
                }
                self.buf.push(self.b);
            } else {
                // Propagate carry out of the very first byte_out (ISO/IEC 15444-1 Annex C.3.4).
                self.buf.push(1);
            }
            self.c &= 0x07FF_FFFF;
            self.b = (self.c >> 19) as u8;
            self.c &= 0x7FFFF;
            self.ct = 8;
        } else {
            self.emit_b();
            self.b = (self.c >> 19) as u8;
            self.c &= 0x7FFFF;
            self.ct = 8;
        }
        self.has_b = true;
    }

    #[inline]
    fn emit_b(&mut self) {
        if self.has_b {
            self.buf.push(self.b);
        }
    }

    fn set_bits(&mut self) {
        let temp_c = self.c + self.a;
        self.c |= 0xFFFF;
        if self.c >= temp_c {
            self.c -= 0x8000;
        }
    }

    /// Flush encoder registers per ISO/IEC 15444-1 Annex C.3.5 and return encoded bytes.
    pub fn flush(mut self) -> Vec<u8> {
        self.set_bits();
        self.c <<= self.ct;
        self.byte_out();
        self.c <<= self.ct;
        self.byte_out();
        if self.has_b && self.b != 0xFF {
            self.buf.push(self.b);
        }
        // Strip trailing 0xFF marker-prefix byte if any.
        while self.buf.last() == Some(&0xFF) {
            self.buf.pop();
        }
        self.buf
    }
}

/// ISO/IEC 15444-1 Annex C MQ arithmetic decoder.
pub struct MqDecoder<'a> {
    data: &'a [u8],
    pos: usize,
    a: u32,
    c: u32,
    ct: i32,
    b: u8,
}

impl<'a> MqDecoder<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        let mut dec = Self {
            data,
            pos: 0,
            a: 0x8000,
            c: 0,
            ct: 0,
            b: 0,
        };
        if !data.is_empty() {
            dec.b = data[0];
            dec.pos = 1;
        } else {
            dec.b = 0xFF;
        }
        dec.c = u32::from(dec.b) << 16;
        dec.byte_in();
        dec.c <<= 7;
        dec.ct -= 7;
        dec
    }

    #[inline]
    pub fn decode(&mut self, ctx: &mut MqContext) -> u8 {
        let st = MQ_STATES[usize::from(ctx.state)];
        self.a -= st.qe;
        if (self.c >> 16) < st.qe {
            let d = self.lps_exchange(ctx, st);
            self.renorm_d();
            d
        } else {
            self.c -= st.qe << 16;
            if (self.a & 0x8000) == 0 {
                let d = self.mps_exchange(ctx, st);
                self.renorm_d();
                d
            } else {
                ctx.mps
            }
        }
    }

    fn mps_exchange(&mut self, ctx: &mut MqContext, st: MqState) -> u8 {
        let d;
        if self.a < st.qe {
            d = 1 - ctx.mps;
            if st.switch {
                ctx.mps ^= 1;
            }
            ctx.state = st.nlps;
        } else {
            d = ctx.mps;
            ctx.state = st.nmps;
        }
        d
    }

    fn lps_exchange(&mut self, ctx: &mut MqContext, st: MqState) -> u8 {
        let d;
        if self.a < st.qe {
            self.a = st.qe;
            d = ctx.mps;
            ctx.state = st.nmps;
        } else {
            self.a = st.qe;
            d = 1 - ctx.mps;
            if st.switch {
                ctx.mps ^= 1;
            }
            ctx.state = st.nlps;
        }
        d
    }

    fn renorm_d(&mut self) {
        loop {
            if self.ct == 0 {
                self.byte_in();
            }
            self.a <<= 1;
            self.c <<= 1;
            self.ct -= 1;
            if (self.a & 0x8000) != 0 {
                break;
            }
        }
    }

    fn byte_in(&mut self) {
        if self.b == 0xFF {
            let next = self.peek_byte();
            if next > 0x8F {
                self.c += 0xFF00;
                self.ct = 8;
            } else {
                self.b = self.next_byte();
                self.c += u32::from(self.b) << 9;
                self.ct = 7;
            }
        } else {
            self.b = self.next_byte();
            self.c += u32::from(self.b) << 8;
            self.ct = 8;
        }
    }

    #[inline]
    fn peek_byte(&self) -> u8 {
        self.data.get(self.pos).copied().unwrap_or(0xFF)
    }

    #[inline]
    fn next_byte(&mut self) -> u8 {
        if self.pos < self.data.len() {
            let v = self.data[self.pos];
            self.pos += 1;
            v
        } else {
            0xFF
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_byte_out_propagates_carry_when_c_bit27_set() {
        let mut enc = MqEncoder::new();
        enc.c = 0x0808_0000;
        enc.byte_out();
        assert_eq!(enc.buf, vec![1]);
        assert!(enc.has_b);
        assert_eq!(enc.b, 0x01);
        assert_eq!(enc.c, 0);
        assert_eq!(enc.ct, 8);
    }
}
