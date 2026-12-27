// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! DEM-driven priority-flood conditioning (`lacustrine_fill`), D8/D-infinity flow routing
//! (`drainage_pyramid`), thalweg spline tracing, bank-width detection, and Manning velocity estimation.

use terrain_erosion_solvers::{
    D8_DISTANCES, D8_OFFSETS, LakeConfig, d8_flow_directions, fill_lakes, flow_accumulation,
    priority_flood_fill,
};

use super::dem::DemRasterInput;

/// Extracted thalweg channel station derived strictly from a conditioned DEM raster.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThalwegStation {
    pub grid_x: usize,
    pub grid_z: usize,
    pub world_x_m: f64,
    pub world_z_m: f64,
    pub bed_elevation_m: f64,
    pub water_surface_m: f64,
    pub depth_m: f64,
    pub bank_half_width_left_m: f64,
    pub bank_half_width_right_m: f64,
    pub flow_dir_xz: [f64; 2],
    pub flow_speed_mps: f64,
    pub accumulation_cells: f32,
}

/// Complete hydrological analysis extracted from a real DEM via `terrain-erosion-solvers`.
#[derive(Clone, Debug, PartialEq)]
pub struct HydrologyNetwork {
    pub width: usize,
    pub height: usize,
    pub cell_size_m: f64,
    pub origin_offset_m: [f64; 2],
    pub filled_elevation_m: Vec<f32>,
    pub d8_directions: Vec<u8>,
    pub dinf_flow_dir_xz: Vec<[f32; 2]>,
    pub flow_accumulation: Vec<f32>,
    pub lake_depth_m: Vec<f32>,
    pub lake_shore_mask: Vec<f32>,
    pub water_depth_m: Vec<f32>,
    pub velocity_xz_mps: Vec<[f32; 2]>,
    pub channel_mask: Vec<bool>,
    pub thalweg: Vec<ThalwegStation>,
    pub max_accumulation_cells: f32,
    pub outlet_elevation_m: f32,
}

/// Computes continuous steepest-descent unit flow vector `(fx, fz)` from local elevation gradient
/// (D-infinity continuous azimuth projection across the 8 neighbouring facets).
fn compute_dinf_flow_vector(elev: &[f32], w: usize, h: usize, cx: usize, rz: usize) -> [f32; 2] {
    let xm = cx.saturating_sub(1);
    let xp = (cx + 1).min(w - 1);
    let zm = rz.saturating_sub(1);
    let zp = (rz + 1).min(h - 1);

    let dx_span = ((xp - xm).max(1)) as f64;
    let dz_span = ((zp - zm).max(1)) as f64;
    let dz_dx = (f64::from(elev[rz * w + xp]) - f64::from(elev[rz * w + xm])) / dx_span;
    let dz_dz = (f64::from(elev[zp * w + cx]) - f64::from(elev[zm * w + cx])) / dz_span;

    let gx = -dz_dx;
    let gz = -dz_dz;
    let mag = (gx * gx + gz * gz).sqrt();
    if mag > 1e-6 {
        [(gx / mag) as f32, (gz / mag) as f32]
    } else {
        [0.0, 0.0]
    }
}

/// Estimates local wet-bank lateral width along the perpendicular to `(tx, tz)`.
fn measure_bank_half_width(
    dem: &DemRasterInput,
    wx: f64,
    wz: f64,
    water_y_m: f64,
    tx: f64,
    tz: f64,
    side: f64,
) -> f64 {
    let nx = -tz * side;
    let nz = tx * side;
    let step = (dem.cell_size_m * 0.5).max(0.5);
    let max_scan = (dem.cell_size_m * 16.0).max(24.0);
    let mut d_wet = step;
    let mut d_dry = max_scan;
    let mut found_bank = false;

    let mut d = step;
    while d <= max_scan {
        let sx = wx + nx * d;
        let sz = wz + nz * d;
        let elev = dem.sample_bilinear_m(sx, sz);
        if elev >= water_y_m {
            d_dry = d;
            found_bank = true;
            break;
        }
        d_wet = d;
        d += step;
    }

    if !found_bank {
        return (dem.cell_size_m * 1.5).max(4.0);
    }

    let mut lo = d_wet;
    let mut hi = d_dry;
    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        if dem.sample_bilinear_m(wx + nx * mid, wz + nz * mid) >= water_y_m {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (0.5 * (lo + hi)).max(0.5)
}

/// Runs `terrain-erosion-solvers` priority-flood sink filling, `lacustrine_fill`, D8 + D∞ flow
/// accumulation, thalweg spline tracing, bank-width detection, and Manning velocity estimation
/// directly over a real DEM raster.
pub fn extract_dem_hydrology(
    dem: &DemRasterInput,
    min_accum_cells: f32,
    water_floor_override_m: Option<f32>,
) -> Result<HydrologyNetwork, String> {
    let w = dem.width;
    let h = dem.height;
    let total = w * h;

    let (min_elev_m, max_elev_m) = dem.elevation_bounds_m();
    if (max_elev_m - min_elev_m) <= 1e-4 {
        return Err("DEM is completely flat (zero elevation relief); cannot extract drainage network".into());
    }

    // 1. Priority-flood sink filling (`drainage_pyramid`)
    let mut filled = dem.elevations_m.clone();
    priority_flood_fill(&mut filled, w, h);

    // 2. D8 steepest descent directions + flow accumulation
    let d8_dirs = d8_flow_directions(&filled, w, h);
    let accum = flow_accumulation(&filled, &d8_dirs, w, h);

    // 3. Hydrostatic depression / lake pool filling (`lacustrine_fill`)
    let max_accum = accum.iter().copied().fold(1.0f32, f32::max);
    let mut outlet_idx = 0usize;
    let mut best_acc = -1.0f32;
    for (idx, &a) in accum.iter().enumerate() {
        if a > best_acc || ((a - best_acc).abs() <= 1e-5 && filled[idx] < filled[outlet_idx]) {
            best_acc = a;
            outlet_idx = idx;
        }
    }
    let outlet_elev_m = filled[outlet_idx];
    let water_floor_m = water_floor_override_m.unwrap_or(min_elev_m + 0.15 * (outlet_elev_m - min_elev_m).max(0.5));
    let lake_cfg = LakeConfig {
        water_floor: water_floor_m,
        precipitation: 0.05,
        shore_size: 2.5,
        iterations: 16,
    };
    let lake_out = fill_lakes(&dem.elevations_m, w, h, &lake_cfg);

    // 4. D-infinity continuous downhill vectors & channel cell mask
    let threshold = min_accum_cells.max(2.0).min(max_accum * 0.9);
    let mut dinf_vecs = vec![[0.0f32; 2]; total];
    let mut channel_mask = vec![false; total];
    let mut water_depth_m = vec![0.0f32; total];
    let mut velocity_xz_mps = vec![[0.0f32; 2]; total];

    let manning_n = 0.038f64; // cobble/boulder montane channel roughness
    for rz in 0..h {
        for cx in 0..w {
            let idx = rz * w + cx;
            let mut fv = compute_dinf_flow_vector(&filled, w, h, cx, rz);
            let dir = d8_dirs[idx];
            let mut slope = 0.0015f64;
            if dir < 8 {
                let (dx, dz) = D8_OFFSETS[dir as usize];
                let nx = cx as i32 + dx;
                let nz = rz as i32 + dz;
                if nx >= 0 && nx < w as i32 && nz >= 0 && nz < h as i32 {
                    let n_idx = (nz as usize) * w + (nx as usize);
                    let drop = (filled[idx] - filled[n_idx]).max(0.0) as f64;
                    let dist = (D8_DISTANCES[dir as usize] as f64) * dem.cell_size_m;
                    slope = (drop / dist).max(0.0005);
                    if fv[0] == 0.0 && fv[1] == 0.0 {
                        let inv_d = 1.0 / (D8_DISTANCES[dir as usize] as f64);
                        fv = [(dx as f64 * inv_d) as f32, (dz as f64 * inv_d) as f32];
                    }
                }
            }
            dinf_vecs[idx] = fv;

            let is_channel = accum[idx] >= threshold || lake_out.depth[idx] > 0.05;
            if is_channel {
                channel_mask[idx] = true;
                let sink_fill_depth = (filled[idx] - dem.elevations_m[idx]).max(0.0);
                let hydraulic_depth = (0.28 + 0.14 * (accum[idx] / threshold).max(1.0).ln())
                    .max(sink_fill_depth)
                    .max(lake_out.depth[idx]);
                water_depth_m[idx] = hydraulic_depth;
                let speed = ((1.0 / manning_n)
                    * f64::from(hydraulic_depth).powf(2.0 / 3.0)
                    * slope.sqrt())
                .clamp(0.18, 2.8) as f32;
                velocity_xz_mps[idx] = [fv[0] * speed, fv[1] * speed];
            }
        }
    }

    // 5. Trace primary upstream-to-downstream thalweg spline feeding the outlet
    let mut best_head_idx = outlet_idx;
    let mut best_head_elev = filled[outlet_idx];
    for idx in 0..total {
        if accum[idx] >= (threshold * 0.5).max(1.5) && filled[idx] >= best_head_elev {
            // Confirm this candidate actually drains into outlet_idx
            let mut cur = idx;
            for _ in 0..total {
                if cur == outlet_idx {
                    best_head_idx = idx;
                    best_head_elev = filled[idx];
                    break;
                }
                let d = d8_dirs[cur];
                if d >= 8 {
                    break;
                }
                let cx = (cur % w) as i32 + D8_OFFSETS[d as usize].0;
                let rz = (cur / w) as i32 + D8_OFFSETS[d as usize].1;
                if cx < 0 || cx >= w as i32 || rz < 0 || rz >= h as i32 {
                    break;
                }
                cur = (rz as usize) * w + (cx as usize);
            }
        }
    }

    let mut path_indices = Vec::new();
    let mut cur = best_head_idx;
    let mut visited = vec![false; total];
    for _ in 0..total {
        if visited[cur] {
            break;
        }
        visited[cur] = true;
        path_indices.push(cur);
        if cur == outlet_idx {
            break;
        }
        let d = d8_dirs[cur];
        if d >= 8 {
            break;
        }
        let nx = (cur % w) as i32 + D8_OFFSETS[d as usize].0;
        let nz = (cur / w) as i32 + D8_OFFSETS[d as usize].1;
        if nx < 0 || nx >= w as i32 || nz < 0 || nz >= h as i32 {
            break;
        }
        cur = (nz as usize) * w + (nx as usize);
    }

    if path_indices.len() < 2 {
        // Fallback: pick steepest two-point path terminating at outlet_idx
        if let Some(prev) = (0..total).find(|&idx| {
            let d = d8_dirs[idx];
            if d >= 8 || idx == outlet_idx {
                return false;
            }
            let nx = (idx % w) as i32 + D8_OFFSETS[d as usize].0;
            let nz = (idx / w) as i32 + D8_OFFSETS[d as usize].1;
            nx >= 0
                && nx < w as i32
                && nz >= 0
                && nz < h as i32
                && (nz as usize) * w + (nx as usize) == outlet_idx
        }) {
            path_indices = vec![prev, outlet_idx];
        } else {
            return Err("Failed to trace a connected downstream thalweg path from DEM".into());
        }
    }

    let mut thalweg = Vec::with_capacity(path_indices.len());
    let mut prev_water_y = f64::INFINITY;
    for (k, &idx) in path_indices.iter().enumerate() {
        let gx = idx % w;
        let gz = idx / w;
        let [wx, wz] = dem.cell_center_xz(gx, gz);
        let raw_bed = f64::from(dem.elevations_m[idx]);
        let cond_bed = f64::from(filled[idx]);

        let (tx, tz) = if k + 1 < path_indices.len() {
            let next_idx = path_indices[k + 1];
            let [nx, nz] = dem.cell_center_xz(next_idx % w, next_idx / w);
            let dx = nx - wx;
            let dz = nz - wz;
            let len = (dx * dx + dz * dz).sqrt().max(1e-6);
            (dx / len, dz / len)
        } else if let Some(prev) = thalweg.last() {
            let s: &ThalwegStation = prev;
            (s.flow_dir_xz[0], s.flow_dir_xz[1])
        } else {
            (0.0, 1.0)
        };

        let raw_depth = f64::from(water_depth_m[idx].max(0.28));
        // Enforce monotonically non-increasing downstream water surface elevation
        let water_y = (cond_bed + raw_depth).min(prev_water_y);
        let effective_water_y = water_y.max(raw_bed + 0.12);
        prev_water_y = water_y;

        let depth_m = (effective_water_y - raw_bed).max(0.12);
        let hw_left = measure_bank_half_width(dem, wx, wz, effective_water_y, tx, tz, -1.0);
        let hw_right = measure_bank_half_width(dem, wx, wz, effective_water_y, tx, tz, 1.0);
        let v = velocity_xz_mps[idx];
        let speed = (f64::from(v[0]).powi(2) + f64::from(v[1]).powi(2))
            .sqrt()
            .max(0.22);

        thalweg.push(ThalwegStation {
            grid_x: gx,
            grid_z: gz,
            world_x_m: wx,
            world_z_m: wz,
            bed_elevation_m: raw_bed,
            water_surface_m: effective_water_y,
            depth_m,
            bank_half_width_left_m: hw_left,
            bank_half_width_right_m: hw_right,
            flow_dir_xz: [tx, tz],
            flow_speed_mps: speed,
            accumulation_cells: accum[idx],
        });
    }

    Ok(HydrologyNetwork {
        width: w,
        height: h,
        cell_size_m: dem.cell_size_m,
        origin_offset_m: dem.origin_offset_m,
        filled_elevation_m: filled,
        d8_directions: d8_dirs,
        dinf_flow_dir_xz: dinf_vecs,
        flow_accumulation: accum,
        lake_depth_m: lake_out.depth,
        lake_shore_mask: lake_out.shore,
        water_depth_m,
        velocity_xz_mps,
        channel_mask,
        thalweg,
        max_accumulation_cells: max_accum,
        outlet_elevation_m: outlet_elev_m,
    })
}
