// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Deterministic cook-time mesh optimization pipeline:
//! 1. Exact bit-level vertex deduplication (preserving hard normal/UV seams)
//! 2. Sander et al. Tipsify post-transform vertex-cache optimization
//! 3. ACMR-bounded cluster overdraw sorting
//! 4. First-appearance vertex-fetch linearization

use std::collections::HashMap;

const DEFAULT_ATVR_CACHE_SIZE: usize = 32;
const OVERDRAW_CLUSTER_TRIS: usize = 64;

/// Output and telemetry from [`cook_optimize_mesh`].
#[derive(Clone, Debug, PartialEq)]
pub struct CookedMeshReport {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub vertices_before: usize,
    pub vertices_after: usize,
    pub duplicates_removed: usize,
    pub acmr_before: f32,
    pub acmr_after: f32,
    pub atvr_before: f32,
    pub atvr_after: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct VertexKey {
    pos: [u32; 3],
    norm: [u32; 3],
    uv: [u32; 2],
}

#[inline]
fn canon_bits(v: f32) -> u32 {
    if v == 0.0 { 0.0f32.to_bits() } else if v.is_nan() { f32::NAN.to_bits() } else { v.to_bits() }
}

/// Deduplicates vertices with identical bit-exact `(position, normal, uv)` keys.
/// Hard normal or UV seams produce distinct keys and are never merged.
pub fn deduplicate_vertices(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>, usize) {
    let mut map: HashMap<VertexKey, u32> = HashMap::with_capacity(positions.len());
    let mut remap = Vec::with_capacity(positions.len());
    let mut out_pos = Vec::with_capacity(positions.len());
    let mut out_norm = Vec::with_capacity(normals.len().min(positions.len()));
    let mut out_uv = Vec::with_capacity(uvs.len().min(positions.len()));
    let has_n = normals.len() == positions.len();
    let has_uv = uvs.len() == positions.len();
    for (i, &p) in positions.iter().enumerate() {
        let n = if has_n { normals[i] } else { [0.0; 3] };
        let uv = if has_uv { uvs[i] } else { [0.0; 2] };
        let key = VertexKey {
            pos: [canon_bits(p[0]), canon_bits(p[1]), canon_bits(p[2])],
            norm: [canon_bits(n[0]), canon_bits(n[1]), canon_bits(n[2])],
            uv: [canon_bits(uv[0]), canon_bits(uv[1])],
        };
        let mapped = match map.get(&key) {
            Some(&id) => id,
            None => {
                let id = out_pos.len() as u32;
                map.insert(key, id);
                out_pos.push(p);
                if has_n { out_norm.push(n); }
                if has_uv { out_uv.push(uv); }
                id
            }
        };
        remap.push(mapped);
    }
    let mut out_indices = Vec::with_capacity((indices.len() / 3) * 3);
    for tri in indices.chunks_exact(3) {
        if let (Some(&a), Some(&b), Some(&c)) = (
            remap.get(tri[0] as usize),
            remap.get(tri[1] as usize),
            remap.get(tri[2] as usize),
        ) {
            out_indices.extend_from_slice(&[a, b, c]);
        }
    }
    let removed = positions.len().saturating_sub(out_pos.len());
    (out_pos, out_norm, out_uv, out_indices, removed)
}

/// Computes Average Cache Miss Ratio (misses per triangle) under a FIFO vertex cache.
pub fn compute_acmr(indices: &[u32], cache_size: usize) -> f32 {
    let tri_count = indices.len() / 3;
    if tri_count == 0 { return 0.0; }
    if cache_size == 0 { return 3.0; }
    count_fifo_misses(indices, cache_size) as f32 / tri_count as f32
}

/// Computes Average Transform to Vertex Ratio (`misses / unique_vertices`) with a 32-entry FIFO cache.
pub fn compute_atvr(vertex_count: usize, indices: &[u32]) -> f32 {
    let tri_count = indices.len() / 3;
    if tri_count == 0 { return 0.0; }
    let misses = count_fifo_misses(indices, DEFAULT_ATVR_CACHE_SIZE);
    let denom = if vertex_count > 0 {
        vertex_count
    } else {
        let mut seen = HashMap::new();
        for &idx in &indices[..tri_count * 3] { seen.insert(idx, ()); }
        seen.len().max(1)
    };
    misses as f32 / denom as f32
}

fn count_fifo_misses(indices: &[u32], cache_size: usize) -> usize {
    let usable = (indices.len() / 3) * 3;
    if cache_size <= 32 {
        let mut cache = [u32::MAX; 32];
        let slice = &mut cache[..cache_size];
        let (mut head, mut misses) = (0usize, 0usize);
        for &idx in &indices[..usable] {
            if !slice.contains(&idx) {
                slice[head] = idx;
                head = if head + 1 == cache_size { 0 } else { head + 1 };
                misses += 1;
            }
        }
        return misses;
    }
    let mut cache = vec![u32::MAX; cache_size];
    let (mut head, mut misses) = (0usize, 0usize);
    for &idx in &indices[..usable] {
        if !cache.contains(&idx) {
            cache[head] = idx;
            head = if head + 1 == cache_size { 0 } else { head + 1 };
            misses += 1;
        }
    }
    misses
}

/// Reorders triangles using Sander et al.'s Tipsify algorithm to minimize post-transform ACMR.
pub fn optimize_vertex_cache_tipsify(vertex_count: usize, indices: &[u32], cache_size: usize) -> Vec<u32> {
    let tri_count = indices.len() / 3;
    if tri_count == 0 || vertex_count == 0 || cache_size == 0 {
        return indices.to_vec();
    }
    let usable = tri_count * 3;
    let mut live = vec![0usize; vertex_count];
    for &idx in &indices[..usable] {
        if (idx as usize) >= vertex_count { return indices.to_vec(); }
        live[idx as usize] += 1;
    }
    let mut offsets = vec![0usize; vertex_count + 1];
    for v in 0..vertex_count { offsets[v + 1] = offsets[v] + live[v]; }
    let mut fill = offsets[..vertex_count].to_vec();
    let mut adj = vec![0usize; usable];
    for t in 0..tri_count {
        for c in 0..3 {
            let v = indices[t * 3 + c] as usize;
            adj[fill[v]] = t;
            fill[v] += 1;
        }
    }
    let mut ts = vec![0usize; vertex_count];
    let mut emitted = vec![false; tri_count];
    let mut dead_end = Vec::with_capacity(usable);
    let mut candidates = Vec::with_capacity(64);
    let mut out = Vec::with_capacity(usable);
    let (mut s, mut cursor) = (cache_size + 1, 0usize);
    let mut fanning = next_live_vertex(&live, &mut dead_end, &mut cursor);
    while let Some(f) = fanning {
        candidates.clear();
        for &t in &adj[offsets[f]..offsets[f + 1]] {
            if emitted[t] { continue; }
            emitted[t] = true;
            let tri = [indices[t * 3], indices[t * 3 + 1], indices[t * 3 + 2]];
            out.extend_from_slice(&tri);
            for &raw_v in &tri {
                let v = raw_v as usize;
                dead_end.push(v);
                candidates.push(v);
                live[v] = live[v].saturating_sub(1);
                if s - ts[v] > cache_size { ts[v] = s; s += 1; }
            }
        }
        let mut best: Option<usize> = None;
        let mut best_p = 0usize;
        for &v in &candidates {
            if live[v] == 0 { continue; }
            let age = s - ts[v];
            let p = if age + 2 * live[v] <= cache_size { age } else { 0 };
            if p > best_p { best_p = p; best = Some(v); }
        }
        fanning = best.or_else(|| next_live_vertex(&live, &mut dead_end, &mut cursor));
    }
    if out.len() < usable {
        for t in 0..tri_count {
            if !emitted[t] { out.extend_from_slice(&indices[t * 3..t * 3 + 3]); }
        }
    }
    out
}

fn next_live_vertex(live: &[usize], dead_end: &mut Vec<usize>, cursor: &mut usize) -> Option<usize> {
    while let Some(v) = dead_end.pop() {
        if live[v] > 0 { return Some(v); }
    }
    while *cursor < live.len() {
        let v = *cursor;
        *cursor += 1;
        if live[v] > 0 { return Some(v); }
    }
    None
}

/// Reorders triangle clusters by outward radial normal alignment, keeping the new
/// order only when its ACMR (under `DEFAULT_ATVR_CACHE_SIZE`) stays within
/// `baseline_acmr * acmr_threshold.max(1.0)`.
pub fn optimize_overdraw(positions: &[[f32; 3]], indices: &[u32], acmr_threshold: f32) -> Vec<u32> {
    optimize_overdraw_with_cache(positions, indices, acmr_threshold, DEFAULT_ATVR_CACHE_SIZE)
}

/// Reorders triangle clusters by outward radial normal alignment, keeping the new
/// order only when its ACMR under `cache_size` stays within `baseline_acmr * acmr_threshold.max(1.0)`.
pub fn optimize_overdraw_with_cache(
    positions: &[[f32; 3]],
    indices: &[u32],
    acmr_threshold: f32,
    cache_size: usize,
) -> Vec<u32> {
    let tri_count = indices.len() / 3;
    if tri_count <= OVERDRAW_CLUSTER_TRIS || positions.is_empty() {
        return indices.to_vec();
    }
    let eff_cache = cache_size.max(1);
    let baseline = compute_acmr(indices, eff_cache);
    let mut center = [0.0f32; 3];
    for p in positions { center = [center[0] + p[0], center[1] + p[1], center[2] + p[2]]; }
    let inv_v = 1.0 / positions.len() as f32;
    center = [center[0] * inv_v, center[1] * inv_v, center[2] * inv_v];

    let mut clusters = Vec::with_capacity(tri_count.div_ceil(OVERDRAW_CLUSTER_TRIS));
    for c in 0..tri_count.div_ceil(OVERDRAW_CLUSTER_TRIS) {
        let t0 = c * OVERDRAW_CLUSTER_TRIS;
        let t1 = (t0 + OVERDRAW_CLUSTER_TRIS).min(tri_count);
        let (mut cen, mut nsum, mut valid) = ([0.0f32; 3], [0.0f32; 3], 0usize);
        for t in t0..t1 {
            let (i0, i1, i2) = (indices[t * 3] as usize, indices[t * 3 + 1] as usize, indices[t * 3 + 2] as usize);
            if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() { continue; }
            let (p0, p1, p2) = (positions[i0], positions[i1], positions[i2]);
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            nsum[0] += e1[1] * e2[2] - e1[2] * e2[1];
            nsum[1] += e1[2] * e2[0] - e1[0] * e2[2];
            nsum[2] += e1[0] * e2[1] - e1[1] * e2[0];
            cen = [cen[0] + (p0[0] + p1[0] + p2[0]) / 3.0, cen[1] + (p0[1] + p1[1] + p2[1]) / 3.0, cen[2] + (p0[2] + p1[2] + p2[2]) / 3.0];
            valid += 1;
        }
        let score = if valid > 0 {
            let inv_t = 1.0 / valid as f32;
            let rel = [cen[0] * inv_t - center[0], cen[1] * inv_t - center[1], cen[2] * inv_t - center[2]];
            let nlen = (nsum[0] * nsum[0] + nsum[1] * nsum[1] + nsum[2] * nsum[2]).sqrt();
            if nlen > 1.0e-8 { (rel[0] * nsum[0] + rel[1] * nsum[1] + rel[2] * nsum[2]) / nlen } else { 0.0 }
        } else { 0.0 };
        clusters.push((t0, t1, score));
    }
    clusters.sort_unstable_by(|a, b| b.2.total_cmp(&a.2));
    let mut reordered = Vec::with_capacity(tri_count * 3);
    for (t0, t1, _) in clusters { reordered.extend_from_slice(&indices[t0 * 3..t1 * 3]); }
    let budget = baseline * acmr_threshold.max(1.0);
    if baseline == 0.0 || compute_acmr(&reordered, eff_cache) <= budget {
        reordered
    } else {
        indices.to_vec()
    }
}

/// Linearizes vertex storage in exact first-appearance order along `indices`.
pub fn optimize_vertex_fetch(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>) {
    let has_n = normals.len() == positions.len();
    let has_uv = uvs.len() == positions.len();
    let mut remap = vec![u32::MAX; positions.len()];
    let mut out_pos = Vec::with_capacity(positions.len());
    let mut out_norm = Vec::with_capacity(if has_n { positions.len() } else { 0 });
    let mut out_uv = Vec::with_capacity(if has_uv { positions.len() } else { 0 });
    let mut out_idx = Vec::with_capacity((indices.len() / 3) * 3);
    for tri in indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        for old in [i0, i1, i2] {
            if remap[old] == u32::MAX {
                remap[old] = out_pos.len() as u32;
                out_pos.push(positions[old]);
                if has_n { out_norm.push(normals[old]); }
                if has_uv { out_uv.push(uvs[old]); }
            }
            out_idx.push(remap[old]);
        }
    }
    (out_pos, out_norm, out_uv, out_idx)
}

/// Runs deduplication -> Tipsify cache opt -> overdraw sort -> vertex-fetch linearization.
pub fn cook_optimize_mesh(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
    cache_size: usize,
    acmr_threshold: f32,
) -> CookedMeshReport {
    let vertices_before = positions.len();
    let eff_cache = cache_size.max(1);
    let acmr_before = compute_acmr(indices, eff_cache);
    let atvr_before = compute_atvr(vertices_before, indices);
    let (d_pos, d_norm, d_uv, d_idx, duplicates_removed) = deduplicate_vertices(positions, normals, uvs, indices);
    let c_idx = optimize_vertex_cache_tipsify(d_pos.len(), &d_idx, eff_cache);
    let o_idx = optimize_overdraw_with_cache(&d_pos, &c_idx, acmr_threshold, eff_cache);
    let (f_pos, f_norm, f_uv, f_idx) = optimize_vertex_fetch(&d_pos, &d_norm, &d_uv, &o_idx);
    let vertices_after = f_pos.len();
    let acmr_after = compute_acmr(&f_idx, eff_cache);
    let atvr_after = compute_atvr(vertices_after, &f_idx);
    CookedMeshReport {
        positions: f_pos, normals: f_norm, uvs: f_uv, indices: f_idx,
        vertices_before, vertices_after, duplicates_removed,
        acmr_before, acmr_after, atvr_before, atvr_after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical_tris(pos: &[[f32; 3]], indices: &[u32]) -> Vec<[[u32; 3]; 3]> {
        let mut tris: Vec<[[u32; 3]; 3]> = indices.chunks_exact(3).map(|t| {
            let mut v = [
                [canon_bits(pos[t[0] as usize][0]), canon_bits(pos[t[0] as usize][1]), canon_bits(pos[t[0] as usize][2])],
                [canon_bits(pos[t[1] as usize][0]), canon_bits(pos[t[1] as usize][1]), canon_bits(pos[t[1] as usize][2])],
                [canon_bits(pos[t[2] as usize][0]), canon_bits(pos[t[2] as usize][1]), canon_bits(pos[t[2] as usize][2])],
            ];
            v.sort();
            v
        }).collect();
        tris.sort();
        tris
    }

    fn grid_mesh(n: usize) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>) {
        let side = n + 1;
        let (mut pos, mut norm, mut uv) = (Vec::with_capacity(side * side), Vec::with_capacity(side * side), Vec::with_capacity(side * side));
        for y in 0..side {
            for x in 0..side {
                pos.push([x as f32, y as f32, 0.0]);
                norm.push([0.0, 0.0, 1.0]);
                uv.push([x as f32 / n as f32, y as f32 / n as f32]);
            }
        }
        let mut idx = Vec::with_capacity(n * n * 6);
        for y in 0..n {
            for x in 0..n {
                let a = (y * side + x) as u32;
                let (b, c) = (a + 1, a + side as u32);
                idx.extend_from_slice(&[a, b, c + 1, a, c + 1, c]);
            }
        }
        (pos, norm, uv, idx)
    }

    #[test]
    fn dedup_removes_exact_duplicates_and_preserves_seams() {
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let norm = vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [0.5, 0.5]];
        let idx = vec![0, 1, 2, 3, 4, 5];
        let (dp, dn, du, di, removed) = deduplicate_vertices(&pos, &norm, &uv, &idx);
        assert_eq!((removed, dp.len(), dn.len(), du.len(), di[3]), (1, 5, 5, 5, 0));
        assert_ne!(di[4], 1);
        assert_ne!(di[5], 2);
        assert_eq!(canonical_tris(&dp, &di), canonical_tris(&pos, &idx));
    }

    #[test]
    fn tipsify_and_overdraw_preserve_triangles_and_improve_acmr() {
        let (pos, _norm, _uv, idx) = grid_mesh(32);
        let before = compute_acmr(&idx, 16);
        let opt = optimize_vertex_cache_tipsify(pos.len(), &idx, 16);
        let after = compute_acmr(&opt, 16);
        assert_eq!(opt.len(), idx.len());
        assert_eq!(canonical_tris(&pos, &opt), canonical_tris(&pos, &idx));
        assert!(after <= before, "expected Tipsify ACMR {after} <= baseline {before}");
        let od = optimize_overdraw(&pos, &opt, 1.05);
        assert_eq!(canonical_tris(&pos, &od), canonical_tris(&pos, &idx));
        assert!(compute_acmr(&od, 32) <= compute_acmr(&opt, 32) * 1.05 + 1e-5);
    }

    #[test]
    fn vertex_fetch_is_strictly_monotonic_and_cook_runs_all_passes() {
        let (pos, norm, uv, idx) = grid_mesh(32);
        let report = cook_optimize_mesh(&pos, &norm, &uv, &idx, 16, 1.05);
        assert_eq!((report.vertices_before, report.vertices_after, report.duplicates_removed), (33 * 33, 33 * 33, 0));
        assert_eq!(canonical_tris(&report.positions, &report.indices), canonical_tris(&pos, &idx));
        assert!(report.acmr_after <= report.acmr_before * 1.05);
        let mut max_seen: i64 = -1;
        for &i in &report.indices {
            if i as i64 > max_seen {
                assert_eq!(i as i64, max_seen + 1, "first-use index order must be monotonic");
                max_seen = i as i64;
            }
        }
    }

    #[test]
    fn oob_index_drops_only_its_whole_triangle_without_shifting() {
        let pos = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ];
        let norm = vec![[0.0, 0.0, 1.0]; 4];
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let indices = vec![0, 1, 2, 0, 99, 2, 1, 3, 2];
        let expected_valid = vec![0, 1, 2, 1, 3, 2];

        let (dp, _dn, _du, di, _rem) = deduplicate_vertices(&pos, &norm, &uv, &indices);
        assert_eq!(di.len(), 6);
        assert_eq!(canonical_tris(&dp, &di), canonical_tris(&pos, &expected_valid));

        let (fp, _fn, _fu, fi) = optimize_vertex_fetch(&pos, &norm, &uv, &indices);
        assert_eq!(fi.len(), 6);
        assert_eq!(canonical_tris(&fp, &fi), canonical_tris(&pos, &expected_valid));

        let report = cook_optimize_mesh(&pos, &norm, &uv, &indices, 16, 1.05);
        assert_eq!(report.indices.len(), 6);
        assert_eq!(canonical_tris(&report.positions, &report.indices), canonical_tris(&pos, &expected_valid));
    }
}
