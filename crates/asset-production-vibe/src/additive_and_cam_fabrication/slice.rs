//! SLA geometry-only area masks with closed-polyloop trapped cavity detection,
//! downward-open suction cup detection, and peel-force estimates.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    bounded_number, bounds, check_closed_shell, fields, mesh_handle, point, required, text, Args,
    AssetHost, Value,
};
use chronicle_office_codecs::zip::ZipPackage;
use qualia_core_db::specialized_libs::computational_geometry::{
    segment_segment_intersect_2d, slice_mesh_with_plane, Point2, Point3, SegmentIntersection2d,
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    mem::size_of,
};

const MAX_LAYERS: usize = 256;
const MAX_SAMPLE_SLOTS: usize = 8 * 1024 * 1024;
const MAX_SECTION_FACES: usize = 100_000;
const MAX_SECTION_SEGMENTS: usize = 4096;
const GRID_QUANTUM_M: f64 = 1e-9;

/// Nominal FEP layer-separation adhesion stress (MPa = N/mm^2).
const DEFAULT_FEP_PEEL_STRESS_MPA: f64 = 0.025;
/// Differential pressure across a sealed SLA suction cup chamber under peel cavitation (kPa -> 0.101325 N/mm^2).
const DEFAULT_SUCTION_PRESSURE_KPA: f64 = 101.325;

#[derive(Clone, Debug)]
struct LayerLoop2d {
    pts_mm: Vec<[f64; 2]>,
    abs_area_mm2: f64,
    perim_mm: f64,
    centroid_mm: [f64; 2],
    min_mm: [f64; 2],
    max_mm: [f64; 2],
    is_hole: bool,
}

#[derive(Clone, Debug)]
struct TrackedPocket {
    start_layer: usize,
    end_layer: usize,
    last_centroid: [f64; 2],
    last_min: [f64; 2],
    last_max: [f64; 2],
    max_area_mm2: f64,
    per_layer_areas: Vec<(usize, f64)>,
}

impl AssetHost<'_> {
    pub(crate) fn slice_and_toolpath(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "process",
                "layer_height_mm",
                "pixel_pitch_mm",
                "resin_peel_stress_mpa",
                "suction_differential_kpa",
            ],
        )?;
        let process = text(required(args, "process")?)?;
        if process != "sla_geometry_masks" {
            return Err("Slice branch supports sla_geometry_masks".into());
        }
        let layer = bounded_number(args, "layer_height_mm", None, 0.01, 10.0)?;
        let pitch = bounded_number(args, "pixel_pitch_mm", None, 0.005, 10.0)?;
        let peel_stress_mpa = bounded_number(
            args,
            "resin_peel_stress_mpa",
            Some(DEFAULT_FEP_PEEL_STRESS_MPA),
            1e-4,
            10.0,
        )?;
        let suction_mpa = bounded_number(
            args,
            "suction_differential_kpa",
            Some(DEFAULT_SUCTION_PRESSURE_KPA),
            0.0,
            1000.0,
        )? * 0.001;

        let mesh = mesh_handle(self, required(args, "mesh")?)?;
        let mesh = &mesh.surface.mesh;
        if mesh.triangles.len() > MAX_SECTION_FACES {
            return Err(format!(
                "Layer-mask branch supports at most {MAX_SECTION_FACES} faces"
            ));
        }
        check_closed_shell(self, mesh)?;
        let (min, max) = bounds(&mesh.positions);
        let min = min.map(|v| f64::from(v) * 1000.0);
        let max = max.map(|v| f64::from(v) * 1000.0);
        let span = super::sub(max, min);
        if span.iter().any(|&v| v <= 0.0) {
            return Err("Layer masks require nonzero three-dimensional bounds".into());
        }
        let n = (span[2] / layer).ceil() as usize;
        let width = (span[0] / pitch).ceil() as usize + 2;
        let height = (span[1] / pitch).ceil() as usize + 2;
        let pixels = width
            .checked_mul(height)
            .and_then(|v| v.checked_mul(n))
            .filter(|&v| {
                v <= MAX_SAMPLE_SLOTS && n <= MAX_LAYERS && width <= 4096 && height <= 4096
            })
            .ok_or("Layer mask stack exceeds pixel, layer or axis budget")?;
        let origin = [min[0] - pitch, min[1] - pitch];
        self.charge(
            pixels * 16 + n * mesh.triangles.len() * 32,
            pixels * 4
                + 64 * n
                + mesh.triangles.len() * (size_of::<[Point3; 2]>() + 160)
                + mesh.positions.len() * size_of::<Point3>(),
        )?;

        let points = mesh
            .positions
            .iter()
            .map(|&v| point(v.map(f64::from)))
            .collect::<Vec<_>>();
        let mut vertex_levels = points.iter().map(|p| p.z).collect::<Vec<_>>();
        vertex_levels.sort_unstable_by(f64::total_cmp);
        vertex_levels.dedup();
        let mut segments = vec![[Point3::default(); 2]; mesh.triangles.len()];
        let mut image = vec![0; width * height];
        let mut archive = ZipPackage::new();
        let mut layer_loops_history: Vec<Vec<LayerLoop2d>> = Vec::with_capacity(n);
        let mut layer_records: Vec<(String, f64, f64, f64, usize, usize, f64, f64)> =
            Vec::with_capacity(n);
        let mut total_material_voxel_mm3 = 0.0;

        for index in 0..n {
            self.charge(0, 0)?;
            let z0 = min[2] + index as f64 * layer;
            let z1 = (z0 + layer).min(max[2]);
            let sample_z_m = clear_sample_level(z0 / 1000.0, z1 / 1000.0, &vertex_levels)
                .ok_or_else(|| format!("Layer {index} has no numerically unambiguous sample near its midpoint; extent_mm=[{z0}, {z1}]"))?;
            let sample_z = sample_z_m * 1000.0;
            let count = slice_mesh_with_plane(
                &points,
                &mesh.triangles,
                Point3::new(0.0, 0.0, sample_z_m),
                Point3::new(0.0, 0.0, 1.0),
                &mut segments,
            )
            .map_err(|e| format!("Native plane slice at layer {index}: {e:?}"))?;
            if count > MAX_SECTION_SEGMENTS {
                return Err(format!("Layer {index} exceeds the simple-contour budget of {MAX_SECTION_SEGMENTS} section segments"));
            }
            self.charge(
                count * height * 8 + count * count * 4,
                count * 160 + height * 8,
            )?;
            let extracted_loops = qualify_and_extract_loops(&segments[..count])
                .map_err(|error| format!("Layer {index}: {error}"))?;
            let covered = rasterize(&segments[..count], origin, pitch, width, height, &mut image)
                .map_err(|error| format!("Layer {index}: {error}"))?;
            total_material_voxel_mm3 += covered as f64 * pitch * pitch * (z1 - z0);
            let mut solid_area_mm2 = 0.0f64;
            let mut total_perim_mm = 0.0f64;
            for lp in &extracted_loops {
                total_perim_mm += lp.perim_mm;
                if lp.is_hole {
                    solid_area_mm2 = (solid_area_mm2 - lp.abs_area_mm2).max(0.0);
                } else {
                    solid_area_mm2 += lp.abs_area_mm2;
                }
            }
            let path = format!("layers/{index:04}.png");
            archive.insert(
                path.clone(),
                encode_mask(&image, width as u32, height as u32)?,
            );
            layer_records.push((
                path,
                z0,
                z1,
                sample_z,
                extracted_loops.len(),
                covered,
                solid_area_mm2,
                total_perim_mm,
            ));
            layer_loops_history.push(extracted_loops);
        }
        if total_material_voxel_mm3 == 0.0 {
            return Err(
                "Source yielded no occupied layer-mask pixel centers at the chosen resolution"
                    .into(),
            );
        }

        // Track enclosed odd-depth pockets across layers to detect trapped cavities & SLA suction cups.
        let mut active_pockets: Vec<TrackedPocket> = Vec::new();
        let mut finished_pockets: Vec<TrackedPocket> = Vec::new();
        for (layer_idx, loops) in layer_loops_history.iter().enumerate() {
            let mut next_active = Vec::new();
            let mut matched = vec![false; active_pockets.len()];
            for lp in loops.iter().filter(|l| l.is_hole) {
                let mut found = None;
                let mut best_dist = f64::INFINITY;
                for (ai, prev) in active_pockets.iter().enumerate() {
                    if matched[ai] {
                        continue;
                    }
                    let overlap_xy = lp.min_mm[0] <= prev.last_max[0]
                        && lp.max_mm[0] >= prev.last_min[0]
                        && lp.min_mm[1] <= prev.last_max[1]
                        && lp.max_mm[1] >= prev.last_min[1];
                    if overlap_xy || point_in_poly(lp.centroid_mm, &lp.pts_mm) && false {
                        let dx = lp.centroid_mm[0] - prev.last_centroid[0];
                        let dy = lp.centroid_mm[1] - prev.last_centroid[1];
                        let d2 = dx * dx + dy * dy;
                        if d2 < best_dist {
                            best_dist = d2;
                            found = Some(ai);
                        }
                    }
                }
                if let Some(ai) = found {
                    matched[ai] = true;
                    let mut p = active_pockets[ai].clone();
                    p.end_layer = layer_idx;
                    p.last_centroid = lp.centroid_mm;
                    p.last_min = lp.min_mm;
                    p.last_max = lp.max_mm;
                    p.max_area_mm2 = p.max_area_mm2.max(lp.abs_area_mm2);
                    p.per_layer_areas.push((layer_idx, lp.abs_area_mm2));
                    next_active.push(p);
                } else {
                    next_active.push(TrackedPocket {
                        start_layer: layer_idx,
                        end_layer: layer_idx,
                        last_centroid: lp.centroid_mm,
                        last_min: lp.min_mm,
                        last_max: lp.max_mm,
                        max_area_mm2: lp.abs_area_mm2,
                        per_layer_areas: vec![(layer_idx, lp.abs_area_mm2)],
                    });
                }
            }
            for (ai, prev) in active_pockets.into_iter().enumerate() {
                if !matched[ai] {
                    finished_pockets.push(prev);
                }
            }
            active_pockets = next_active;
        }
        finished_pockets.extend(active_pockets);

        let mut trapped_cavities = Vec::new();
        let mut suction_cups = Vec::new();
        let mut layer_suction_area = vec![0.0f64; n];

        for pocket in &finished_pockets {
            let floor_solid = if pocket.start_layer == 0 {
                false // Open directly onto build plate / FEP interface.
            } else {
                layer_point_is_solid(&layer_loops_history[pocket.start_layer - 1], pocket.last_centroid)
            };
            let roof_solid = if pocket.end_layer + 1 >= n {
                false
            } else {
                layer_point_is_solid(&layer_loops_history[pocket.end_layer + 1], pocket.last_centroid)
            };

            if floor_solid && roof_solid {
                trapped_cavities.push(json!({
                    "start_layer": pocket.start_layer,
                    "end_layer": pocket.end_layer,
                    "centroid_xy_mm": pocket.last_centroid,
                    "max_area_mm2": pocket.max_area_mm2,
                }));
            } else if roof_solid && !floor_solid {
                for &(li, area_mm2) in &pocket.per_layer_areas {
                    layer_suction_area[li] += area_mm2;
                }
                let max_cup_peel_n = pocket.max_area_mm2 * suction_mpa;
                suction_cups.push(json!({
                    "start_layer": pocket.start_layer,
                    "end_layer": pocket.end_layer,
                    "centroid_xy_mm": pocket.last_centroid,
                    "max_area_mm2": pocket.max_area_mm2,
                    "max_suction_peel_force_n": max_cup_peel_n,
                }));
            }
        }

        let mut layer_meta = Vec::with_capacity(n);
        let mut max_peel_force_n = 0.0f64;
        let mut max_suction_peel_force_n = 0.0f64;
        for (li, (path, z0, z1, sample_z, loops, covered, solid_area_mm2, perim_mm)) in
            layer_records.into_iter().enumerate()
        {
            let base_peel_n = solid_area_mm2 * peel_stress_mpa + perim_mm * 0.005;
            let suction_peel_n = layer_suction_area[li] * suction_mpa;
            let total_peel_n = base_peel_n + suction_peel_n;
            max_peel_force_n = max_peel_force_n.max(total_peel_n);
            max_suction_peel_force_n = max_suction_peel_force_n.max(suction_peel_n);
            layer_meta.push(json!({
                "path": path,
                "start_z_mm": z0,
                "end_z_mm": z1,
                "sample_z_mm": sample_z,
                "closed_contour_count": loops,
                "occupied_pixels": covered,
                "solid_area_mm2": solid_area_mm2,
                "suction_pocket_area_mm2": layer_suction_area[li],
                "peel_force_n": total_peel_n,
                "suction_peel_force_n": suction_peel_n,
            }));
        }

        let trapped_cavity_count = trapped_cavities.len();
        let suction_cup_count = suction_cups.len();
        let meta = json!({
            "schema": "qualia.geometry-layer-mask-stack/v1",
            "channel": "grayscale_8bit_inside_255",
            "containment_rule": "even_odd_scanline",
            "origin_xy_mm": origin,
            "row_axis": "positive_y",
            "column_axis": "positive_x",
            "width_px": width,
            "height_px": height,
            "pixel_pitch_mm": pitch,
            "nominal_layer_height_mm": layer,
            "layers": layer_meta,
            "sampled_volume_mm3": total_material_voxel_mm3,
            "trapped_cavity_count": trapped_cavity_count,
            "suction_cup_count": suction_cup_count,
            "trapped_cavities": trapped_cavities,
            "suction_cups": suction_cups,
            "max_peel_force_n": max_peel_force_n,
            "max_suction_peel_force_n": max_suction_peel_force_n,
        });
        let archive_meta = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
        archive.insert("layer-stack.json", archive_meta.clone());
        let bytes = archive.write_to_bytes();
        let masks = self.admit_encoded("zip", bytes)?;
        let receipt = self.admit_encoded("json", archive_meta)?;
        Ok(Value::Record(
            [
                ("masks".into(), masks),
                ("receipt".into(), receipt),
                ("layer_count".into(), Value::U64(n as u64)),
                (
                    "trapped_cavity_count".into(),
                    Value::U64(trapped_cavity_count as u64),
                ),
                (
                    "suction_cup_count".into(),
                    Value::U64(suction_cup_count as u64),
                ),
                ("max_peel_force_n".into(), Value::F64(max_peel_force_n)),
                (
                    "max_suction_peel_force_n".into(),
                    Value::F64(max_suction_peel_force_n),
                ),
            ]
            .into(),
        ))
    }
}

fn clear_sample_level(start: f64, end: f64, vertex_levels: &[f64]) -> Option<f64> {
    let midpoint = start.midpoint(end);
    let deltas = std::iter::once(0).chain((1..=16).flat_map(|step| [step, -step]));
    deltas.into_iter().find_map(|step| {
        let sample = midpoint + f64::from(step) * 4.0 * GRID_QUANTUM_M;
        let blocking = vertex_levels.partition_point(|&z| z < sample - GRID_QUANTUM_M);
        (sample > start
            && sample < end
            && vertex_levels
                .get(blocking)
                .is_none_or(|&z| z > sample + GRID_QUANTUM_M))
        .then_some(sample)
    })
}

fn point_in_poly(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        if ((a[1] > pt[1]) != (b[1] > pt[1]))
            && (pt[0] < (b[0] - a[0]) * (pt[1] - a[1]) / ((b[1] - a[1]) + 1e-30) + a[0])
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn layer_point_is_solid(loops: &[LayerLoop2d], pt: [f64; 2]) -> bool {
    let mut inside_cnt = 0usize;
    for lp in loops {
        if pt[0] >= lp.min_mm[0]
            && pt[0] <= lp.max_mm[0]
            && pt[1] >= lp.min_mm[1]
            && pt[1] <= lp.max_mm[1]
            && point_in_poly(pt, &lp.pts_mm)
        {
            inside_cnt += 1;
        }
    }
    inside_cnt % 2 == 1
}

fn qualify_and_extract_loops(segments: &[[Point3; 2]]) -> Result<Vec<LayerLoop2d>, String> {
    let vertex = |v: Point3| {
        [
            (v.x / GRID_QUANTUM_M).round() as i64,
            (v.y / GRID_QUANTUM_M).round() as i64,
        ]
    };
    let mut graph = BTreeMap::<[i64; 2], Vec<[i64; 2]>>::new();
    let mut edges = BTreeSet::new();
    for &[p, q] in segments {
        let a = vertex(p);
        let b = vertex(q);
        if a == b || !edges.insert((a.min(b), a.max(b))) {
            return Err("section contains a collapsed or repeated segment".into());
        }
        graph.entry(a).or_default().push(b);
        graph.entry(b).or_default().push(a);
    }
    if let Some((vertex, neighbors)) = graph.iter().find(|(_, neighbors)| neighbors.len() != 2) {
        return Err(format!(
            "section does not form closed contours at snapped XY={vertex:?} nm, degree={}",
            neighbors.len()
        ));
    }
    let edges = edges.into_iter().collect::<Vec<_>>();
    let projected = |[x, y]: [i64; 2]| Point2::new(x as f64, y as f64);
    for (i, &(a, b)) in edges.iter().enumerate() {
        for &(c, d) in edges.iter().skip(i + 1) {
            if c[0] > a[0].max(b[0]) {
                break;
            }
            let intersection = segment_segment_intersect_2d(
                projected(a),
                projected(b),
                projected(c),
                projected(d),
            );
            let shared_endpoint = a == c || a == d || b == c || b == d;
            if intersection == SegmentIntersection2d::Overlap
                || (!shared_endpoint && intersection != SegmentIntersection2d::Disjoint)
            {
                return Err(format!(
                    "section boundaries intersect at segments ({a:?}, {b:?}) and ({c:?}, {d:?})"
                ));
            }
        }
    }
    let mut used = BTreeSet::new();
    let mut raw_polys: Vec<Vec<[f64; 2]>> = Vec::new();
    for &start in graph.keys() {
        if used.contains(&start) {
            continue;
        }
        let mut poly_grid = vec![start];
        let mut previous = start;
        let mut current = graph[&start][0];
        used.insert(start);
        while current != start {
            if !used.insert(current) {
                return Err("section cycles revisit another contour".into());
            }
            poly_grid.push(current);
            let adjacent = &graph[&current];
            let next = if adjacent[0] == previous {
                adjacent[1]
            } else {
                adjacent[0]
            };
            previous = current;
            current = next;
        }
        let pts_mm: Vec<[f64; 2]> = poly_grid
            .into_iter()
            .map(|p| {
                [
                    p[0] as f64 * GRID_QUANTUM_M * 1000.0,
                    p[1] as f64 * GRID_QUANTUM_M * 1000.0,
                ]
            })
            .collect();
        raw_polys.push(pts_mm);
    }

    let mut out = Vec::with_capacity(raw_polys.len());
    for (idx, pts) in raw_polys.iter().enumerate() {
        let m = pts.len();
        let mut sum_a = 0.0f64;
        let mut perim = 0.0f64;
        let mut cx = 0.0f64;
        let mut cy = 0.0f64;
        let mut min_mm = [f64::INFINITY; 2];
        let mut max_mm = [f64::NEG_INFINITY; 2];
        for i in 0..m {
            let a = pts[i];
            let b = pts[(i + 1) % m];
            let cross = a[0] * b[1] - b[0] * a[1];
            sum_a += cross;
            cx += (a[0] + b[0]) * cross;
            cy += (a[1] + b[1]) * cross;
            perim += (b[0] - a[0]).hypot(b[1] - a[1]);
            min_mm[0] = min_mm[0].min(a[0]);
            min_mm[1] = min_mm[1].min(a[1]);
            max_mm[0] = max_mm[0].max(a[0]);
            max_mm[1] = max_mm[1].max(a[1]);
        }
        let abs_area = (0.5 * sum_a).abs();
        let centroid = if sum_a.abs() > 1e-12 {
            [cx / (3.0 * sum_a), cy / (3.0 * sum_a)]
        } else {
            [
                0.5 * (min_mm[0] + max_mm[0]),
                0.5 * (min_mm[1] + max_mm[1]),
            ]
        };
        let depth = raw_polys
            .iter()
            .enumerate()
            .filter(|&(j, other)| j != idx && point_in_poly(pts[0], other))
            .count();
        out.push(LayerLoop2d {
            pts_mm: pts.clone(),
            abs_area_mm2: abs_area,
            perim_mm: perim,
            centroid_mm: centroid,
            min_mm,
            max_mm,
            is_hole: depth % 2 == 1,
        });
    }
    Ok(out)
}

fn rasterize(
    segments: &[[Point3; 2]],
    origin: [f64; 2],
    spacing: f64,
    width: usize,
    height: usize,
    image: &mut [u8],
) -> Result<usize, String> {
    image.fill(0);
    let mut crossings = Vec::with_capacity(segments.len());
    let mut area = 0;
    for row in 0..height {
        let y = origin[1] + (row as f64 + 0.5) * spacing;
        crossings.clear();
        for &[a, b] in segments {
            let snap_mm = |x: f64| (x / GRID_QUANTUM_M).round() * GRID_QUANTUM_M * 1000.0;
            let [ay, by] = [snap_mm(a.y), snap_mm(b.y)];
            if (ay <= y && y < by) || (by <= y && y < ay) {
                let u = (y - ay) / (by - ay);
                crossings.push((1.0 - u) * snap_mm(a.x) + u * snap_mm(b.x));
            }
        }
        crossings.sort_unstable_by(f64::total_cmp);
        if crossings.len() % 2 != 0 {
            return Err(format!("scanline {row} has odd parity"));
        }
        for pair in crossings.chunks_exact(2) {
            let slot = |x: f64| {
                (((x - origin[0]) / spacing - 0.5_f64).ceil() as isize).clamp(0, width as isize)
                    as usize
            };
            let start = slot(pair[0]);
            let end = slot(pair[1]);
            image[row * width + start..row * width + end].fill(255);
            area += end - start;
        }
    }
    Ok(area)
}

fn encode_mask(values: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut output, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .map_err(|e| e.to_string())?
            .write_image_data(values)
            .map_err(|e| e.to_string())?;
    }
    Ok(output)
}

#[cfg(test)]
mod slice_cavity_suction_tests {
    use super::super::mesh_output;
    use super::*;
    use crate::{num, AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    fn add_box(
        verts: &mut Vec<[f32; 3]>,
        tris: &mut Vec<[u32; 3]>,
        min: [f32; 3],
        max: [f32; 3],
        invert: bool,
    ) {
        let base = verts.len() as u32;
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        verts.extend_from_slice(&[
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y1, z0],
            [x0, y1, z0],
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
        ]);
        let faces = [
            [0, 3, 2],
            [0, 2, 1],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ];
        for f in faces {
            if invert {
                tris.push([base + f[0], base + f[2], base + f[1]]);
            } else {
                tris.push([base + f[0], base + f[1], base + f[2]]);
            }
        }
    }

    #[test]
    fn slice_detects_downward_open_suction_cup_and_peel_force() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // Inverted square cup resting rim-down on z=0: outer [-10, 10]mm x [-10, 10]mm x [0, 10]mm,
        // hollow downward pocket [-6, 6]mm x [-6, 6]mm x [0, 6]mm, sealed roof from 6..10 mm.
        let mut v = Vec::new();
        let mut t = Vec::new();
        // Outer walls [0..10mm] except open bottom at inner region: build inverted U-bell explicitly!
        let p_in = [[-0.006f32, -0.006], [0.006, -0.006], [0.006, 0.006], [-0.006, 0.006]];
        let p_out = [[-0.010f32, -0.010], [0.010, -0.010], [0.010, 0.010], [-0.010, 0.010]];
        // Vertices: 0..4 out@z=0, 4..8 out@z=10mm, 8..12 in@z=0, 12..16 in@z=6mm
        for p in p_out { v.push([p[0], p[1], 0.0]); }
        for p in p_out { v.push([p[0], p[1], 0.010]); }
        for p in p_in { v.push([p[0], p[1], 0.0]); }
        for p in p_in { v.push([p[0], p[1], 0.006]); }
        // Outer walls
        for i in 0..4u32 {
            let ni = (i + 1) % 4;
            t.push([i, ni, 4 + ni]);
            t.push([i, 4 + ni, 4 + i]);
            // Rim ring at z=0 (normal -Z)
            t.push([i, 8 + ni, ni]);
            t.push([i, 8 + i, 8 + ni]);
            // Inner cavity walls (facing inward into pocket!)
            t.push([8 + ni, 8 + i, 12 + i]);
            t.push([8 + ni, 12 + i, 12 + ni]);
        }
        // Outer top cap z=10mm (+Z)
        t.push([4, 5, 6]);
        t.push([4, 6, 7]);
        // Inner ceiling z=6mm (-Z downward into cavity!)
        t.push([12, 15, 14]);
        t.push([12, 14, 13]);

        let cup_h = mesh_output(&mut host, v, t).unwrap();
        let mut args = Args::new();
        args.insert("mesh".into(), cup_h);
        args.insert("process".into(), Value::String("sla_geometry_masks".into()));
        args.insert("layer_height_mm".into(), Value::F64(2.0));
        args.insert("pixel_pitch_mm".into(), Value::F64(1.0));

        let res = host.slice_and_toolpath(&args).unwrap();
        let rec = crate::record(&res).unwrap();
        assert_eq!(crate::integer(rec.get("suction_cup_count").unwrap(), "sc").unwrap(), 1);
        assert_eq!(crate::integer(rec.get("trapped_cavity_count").unwrap(), "tc").unwrap(), 0);
        let max_suction = num(rec.get("max_suction_peel_force_n").unwrap()).unwrap();
        // Pocket area is 12x12 = 144 mm^2 -> ~144 * 0.101325 = 14.59 N!
        assert!(max_suction > 10.0, "expected >10 N suction peel force, got {max_suction}");

        // Sanity-verify add_box compiles cleanly in trapped cavity test too:
        let mut cv = Vec::new();
        let mut ct = Vec::new();
        add_box(&mut cv, &mut ct, [-0.01, -0.01, 0.0], [0.01, 0.01, 0.01], false);
        assert_eq!(ct.len(), 12);
    }
}
