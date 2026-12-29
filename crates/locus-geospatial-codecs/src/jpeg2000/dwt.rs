// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! 2D Discrete Wavelet Transforms (ISO/IEC 15444-1 Annex F):
//! - Reversible 5/3 integer lifting DWT (bit-exact lossless)
//! - Irreversible 9/7 CDF floating-point lifting DWT + deadzone scalar quantization

// ISO/IEC 15444-1 Table F.4 lifting parameters for the 9/7 irreversible filter.
const ALPHA: f64 = -1.586_134_342_059_924;
const BETA: f64 = -0.052_980_118_572_961;
const GAMMA: f64 = 0.882_911_075_530_934;
const DELTA: f64 = 0.443_506_852_043_971;
const K_GAIN: f64 = 1.230_174_104_914_001;
const K_INV: f64 = 1.0 / K_GAIN;

#[inline]
fn mirror_idx(i: isize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = (2 * (len - 1)) as isize;
    let mut m = i.rem_euclid(period);
    if m >= len as isize {
        m = period - m;
    }
    m as usize
}

/// Forward 1D 5/3 reversible integer lifting transform.
pub fn dwt1d_53_forward(line: &mut [i32]) {
    let n = line.len();
    if n <= 1 {
        return;
    }
    let half_l = n.div_ceil(2);
    let half_h = n / 2;
    let mut low = vec![0i32; half_l];
    let mut high = vec![0i32; half_h];
    for i in 0..half_l {
        low[i] = line[2 * i];
    }
    for i in 0..half_h {
        high[i] = line[2 * i + 1];
    }
    // Predict step: d[i] -= floor((s[i] + s[i+1]) / 2) using i64 intermediate to prevent overflow.
    for i in 0..half_h {
        let s0 = i64::from(low[i]);
        let s1 = i64::from(low[mirror_idx((i + 1) as isize, half_l)]);
        high[i] = high[i].wrapping_sub(((s0 + s1) >> 1) as i32);
    }
    // Update step: s[i] += floor((d[i-1] + d[i] + 2) / 4) using i64 intermediate to prevent overflow.
    for i in 0..half_l {
        let d0 = i64::from(high[mirror_idx(i as isize - 1, half_h)]);
        let d1 = i64::from(high[mirror_idx(i as isize, half_h)]);
        low[i] = low[i].wrapping_add(((d0 + d1 + 2) >> 2) as i32);
    }
    line[..half_l].copy_from_slice(&low);
    line[half_l..].copy_from_slice(&high);
}

/// Inverse 1D 5/3 reversible integer lifting transform (exact inverse of `dwt1d_53_forward`).
pub fn dwt1d_53_inverse(line: &mut [i32]) {
    let n = line.len();
    if n <= 1 {
        return;
    }
    let half_l = n.div_ceil(2);
    let half_h = n / 2;
    let mut low = line[..half_l].to_vec();
    let mut high = line[half_l..].to_vec();
    // Undo update step using i64 intermediate to prevent overflow.
    for i in 0..half_l {
        let d0 = i64::from(high[mirror_idx(i as isize - 1, half_h)]);
        let d1 = i64::from(high[mirror_idx(i as isize, half_h)]);
        low[i] = low[i].wrapping_sub(((d0 + d1 + 2) >> 2) as i32);
    }
    // Undo predict step using i64 intermediate to prevent overflow.
    for i in 0..half_h {
        let s0 = i64::from(low[i]);
        let s1 = i64::from(low[mirror_idx((i + 1) as isize, half_l)]);
        high[i] = high[i].wrapping_add(((s0 + s1) >> 1) as i32);
    }
    for i in 0..half_l {
        line[2 * i] = low[i];
    }
    for i in 0..half_h {
        line[2 * i + 1] = high[i];
    }
}

/// Forward 2D multi-level 5/3 reversible DWT in-place.
pub fn dwt2d_53_forward(data: &mut [i32], width: usize, height: usize, levels: u8) {
    let mut cw = width;
    let mut ch = height;
    let mut col_buf = vec![0i32; height];
    for _ in 0..levels {
        if cw <= 1 && ch <= 1 {
            break;
        }
        if cw > 1 {
            for y in 0..ch {
                dwt1d_53_forward(&mut data[y * width..y * width + cw]);
            }
        }
        if ch > 1 {
            for x in 0..cw {
                for y in 0..ch {
                    col_buf[y] = data[y * width + x];
                }
                dwt1d_53_forward(&mut col_buf[..ch]);
                for y in 0..ch {
                    data[y * width + x] = col_buf[y];
                }
            }
        }
        cw = cw.div_ceil(2);
        ch = ch.div_ceil(2);
    }
}

/// Inverse 2D multi-level 5/3 reversible DWT in-place (exact lossless reconstruction).
pub fn dwt2d_53_inverse(data: &mut [i32], width: usize, height: usize, levels: u8) {
    let mut dims = Vec::with_capacity(usize::from(levels) + 1);
    let mut cw = width;
    let mut ch = height;
    for _ in 0..levels {
        if cw <= 1 && ch <= 1 {
            break;
        }
        dims.push((cw, ch));
        cw = cw.div_ceil(2);
        ch = ch.div_ceil(2);
    }
    let mut col_buf = vec![0i32; height];
    for (rw, rh) in dims.into_iter().rev() {
        if rh > 1 {
            for x in 0..rw {
                for y in 0..rh {
                    col_buf[y] = data[y * width + x];
                }
                dwt1d_53_inverse(&mut col_buf[..rh]);
                for y in 0..rh {
                    data[y * width + x] = col_buf[y];
                }
            }
        }
        if rw > 1 {
            for y in 0..rh {
                dwt1d_53_inverse(&mut data[y * width..y * width + rw]);
            }
        }
    }
}

/// Forward 1D 9/7 irreversible CDF lifting transform.
pub fn dwt1d_97_forward(line: &mut [f64]) {
    let n = line.len();
    if n <= 1 {
        return;
    }
    let half_l = n.div_ceil(2);
    let half_h = n / 2;
    let mut low = vec![0.0f64; half_l];
    let mut high = vec![0.0f64; half_h];
    for i in 0..half_l { low[i] = line[2 * i]; }
    for i in 0..half_h { high[i] = line[2 * i + 1]; }

    // Step 1 (alpha)
    for i in 0..half_h {
        high[i] += ALPHA * (low[i] + low[mirror_idx((i + 1) as isize, half_l)]);
    }
    // Step 2 (beta)
    for i in 0..half_l {
        low[i] += BETA * (high[mirror_idx(i as isize - 1, half_h)] + high[mirror_idx(i as isize, half_h)]);
    }
    // Step 3 (gamma)
    for i in 0..half_h {
        high[i] += GAMMA * (low[i] + low[mirror_idx((i + 1) as isize, half_l)]);
    }
    // Step 4 (delta)
    for i in 0..half_l {
        low[i] += DELTA * (high[mirror_idx(i as isize - 1, half_h)] + high[mirror_idx(i as isize, half_h)]);
    }
    // Step 5 (forward scaling, inverse of ISO/IEC 15444-1 Annex F.3.8.2 Eq. F-6):
    // low *= 1/K (unit DC gain = 1.0), high *= K (Nyquist gain = 2.0).
    for v in &mut low { *v *= K_INV; }
    for v in &mut high { *v *= K_GAIN; }

    line[..half_l].copy_from_slice(&low);
    line[half_l..].copy_from_slice(&high);
}

/// Inverse 1D 9/7 irreversible CDF lifting transform.
pub fn dwt1d_97_inverse(line: &mut [f64]) {
    let n = line.len();
    if n <= 1 {
        return;
    }
    let half_l = n.div_ceil(2);
    let half_h = n / 2;
    let mut low = line[..half_l].to_vec();
    let mut high = line[half_l..].to_vec();

    // ISO/IEC 15444-1 Annex F.3.8.2 Eq. F-6: even/low-pass *= K, odd/high-pass *= 1/K.
    for v in &mut low { *v *= K_GAIN; }
    for v in &mut high { *v *= K_INV; }

    for i in 0..half_l {
        low[i] -= DELTA * (high[mirror_idx(i as isize - 1, half_h)] + high[mirror_idx(i as isize, half_h)]);
    }
    for i in 0..half_h {
        high[i] -= GAMMA * (low[i] + low[mirror_idx((i + 1) as isize, half_l)]);
    }
    for i in 0..half_l {
        low[i] -= BETA * (high[mirror_idx(i as isize - 1, half_h)] + high[mirror_idx(i as isize, half_h)]);
    }
    for i in 0..half_h {
        high[i] -= ALPHA * (low[i] + low[mirror_idx((i + 1) as isize, half_l)]);
    }
    for i in 0..half_l { line[2 * i] = low[i]; }
    for i in 0..half_h { line[2 * i + 1] = high[i]; }
}

/// Forward 2D multi-level 9/7 irreversible DWT in-place.
pub fn dwt2d_97_forward(data: &mut [f64], width: usize, height: usize, levels: u8) {
    let mut cw = width;
    let mut ch = height;
    let mut col_buf = vec![0.0f64; height];
    for _ in 0..levels {
        if cw <= 1 && ch <= 1 {
            break;
        }
        if cw > 1 {
            for y in 0..ch {
                dwt1d_97_forward(&mut data[y * width..y * width + cw]);
            }
        }
        if ch > 1 {
            for x in 0..cw {
                for y in 0..ch { col_buf[y] = data[y * width + x]; }
                dwt1d_97_forward(&mut col_buf[..ch]);
                for y in 0..ch { data[y * width + x] = col_buf[y]; }
            }
        }
        cw = cw.div_ceil(2);
        ch = ch.div_ceil(2);
    }
}

/// Inverse 2D multi-level 9/7 irreversible DWT in-place.
pub fn dwt2d_97_inverse(data: &mut [f64], width: usize, height: usize, levels: u8) {
    let mut dims = Vec::with_capacity(usize::from(levels) + 1);
    let mut cw = width;
    let mut ch = height;
    for _ in 0..levels {
        if cw <= 1 && ch <= 1 {
            break;
        }
        dims.push((cw, ch));
        cw = cw.div_ceil(2);
        ch = ch.div_ceil(2);
    }
    let mut col_buf = vec![0.0f64; height];
    for (rw, rh) in dims.into_iter().rev() {
        if rh > 1 {
            for x in 0..rw {
                for y in 0..rh { col_buf[y] = data[y * width + x]; }
                dwt1d_97_inverse(&mut col_buf[..rh]);
                for y in 0..rh { data[y * width + x] = col_buf[y]; }
            }
        }
        if rw > 1 {
            for y in 0..rh {
                dwt1d_97_inverse(&mut data[y * width..y * width + rw]);
            }
        }
    }
}

/// Uniform deadzone scalar quantizer for 9/7 wavelet coefficients.
pub fn quantize_97(coeffs: &[f64], step: f64) -> Vec<i32> {
    let s = step.max(1e-6);
    coeffs.iter().map(|&v| (v / s).trunc() as i32).collect()
}

/// Midpoint deadzone scalar dequantizer for 9/7 wavelet coefficients.
pub fn dequantize_97(q: &[i32], step: f64) -> Vec<f64> {
    let s = step.max(1e-6);
    q.iter()
        .map(|&v| {
            if v == 0 {
                0.0
            } else {
                (f64::from(v) + if v > 0 { 0.5 } else { -0.5 }) * s
            }
        })
        .collect()
}

/// Compute exact subband bounding rectangle `(x0, y0, w, h)` for a decomposition level.
pub fn ll_dimensions(width: usize, height: usize, levels: u8) -> (usize, usize) {
    let mut cw = width;
    let mut ch = height;
    for _ in 0..levels {
        if cw <= 1 && ch <= 1 {
            break;
        }
        cw = cw.div_ceil(2);
        ch = ch.div_ceil(2);
    }
    (cw, ch)
}
