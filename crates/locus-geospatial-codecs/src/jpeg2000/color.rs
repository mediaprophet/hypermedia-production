// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! ISO/IEC 15444-1 Annex G multi-component color transforms:
//! - Reversible Color Transform (RCT) for lossless 5/3 wavelet coding
//! - Irreversible Color Transform (ICT) for lossy 9/7 wavelet coding

/// Forward Reversible Color Transform (RCT): `(R, G, B) -> (Y, U, V)` in integer arithmetic.
pub fn apply_rct(r: &mut [i32], g: &mut [i32], b: &mut [i32]) {
    let len = r.len().min(g.len()).min(b.len());
    for i in 0..len {
        let rv = r[i];
        let gv = g[i];
        let bv = b[i];
        let y = (rv + 2 * gv + bv) >> 2;
        let u = bv - gv;
        let v = rv - gv;
        r[i] = y;
        g[i] = u;
        b[i] = v;
    }
}

/// Inverse Reversible Color Transform (RCT): `(Y, U, V) -> (R, G, B)` bit-exact.
pub fn inverse_rct(y: &mut [i32], u: &mut [i32], v: &mut [i32]) {
    let len = y.len().min(u.len()).min(v.len());
    for i in 0..len {
        let yv = y[i];
        let uv = u[i];
        let vv = v[i];
        let g = yv - ((uv + vv) >> 2);
        let r = vv + g;
        let b = uv + g;
        y[i] = r;
        u[i] = g;
        v[i] = b;
    }
}

/// Forward Irreversible Color Transform (ICT): `(R, G, B) -> (Y, Cb, Cr)`.
pub fn apply_ict(r: &mut [f64], g: &mut [f64], b: &mut [f64]) {
    let len = r.len().min(g.len()).min(b.len());
    for i in 0..len {
        let rv = r[i];
        let gv = g[i];
        let bv = b[i];
        r[i] = 0.299 * rv + 0.587 * gv + 0.114 * bv;
        g[i] = -0.168_75 * rv - 0.331_26 * gv + 0.5 * bv;
        b[i] = 0.5 * rv - 0.418_69 * gv - 0.081_31 * bv;
    }
}

/// Inverse Irreversible Color Transform (ICT): `(Y, Cb, Cr) -> (R, G, B)`.
pub fn inverse_ict(y: &mut [f64], cb: &mut [f64], cr: &mut [f64]) {
    let len = y.len().min(cb.len()).min(cr.len());
    for i in 0..len {
        let yv = y[i];
        let cbv = cb[i];
        let crv = cr[i];
        y[i] = yv + 1.402 * crv;
        cb[i] = yv - 0.344_13 * cbv - 0.714_14 * crv;
        cr[i] = yv + 1.772 * cbv;
    }
}
