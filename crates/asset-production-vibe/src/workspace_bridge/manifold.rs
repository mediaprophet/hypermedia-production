//! Wave 1 (`WP-54`, `WP-55`, `WP-57`, `WP-58`) Pure-Rust 3D Manifold, Cloth/Garment,
//! Rig/BVH & Etalon WGSL Forge Kernels.
//!
//! Directly invokes `kinetics-garment-draping`, `etalon-wgsl-forge`, and `qualia-core-db`
//! Holographic 10D v2 (`HOLO 0x0306`) sealing to produce real binary `Artifact::Mesh`,
//! `.10d`, `.bvh`, and `.wgsl` workspace artifacts.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::wb_recompute_bounds;
use etalon_wgsl_forge::validate_wgsl;
use kinetics_garment_draping::standard_fabrics;
use qualia_core_db::render::assets::Mesh;
use std::f64::consts::PI;

/// Mirror-weld a 3D `Mesh` across 1..=3 orthogonal axes with outward winding preservation.
pub(crate) fn wb_mirror_weld_mesh(mesh: &Mesh, axes: i64) -> Mesh {
    let mut positions = mesh.positions.clone();
    let mut triangles = mesh.triangles.clone();
    let axis_count = axes.clamp(1, 3) as usize;
    for axis in 0..axis_count {
        let base_v = positions.len() as u32;
        let cur_p = positions.clone();
        let cur_t = triangles.clone();
        for mut p in cur_p {
            p[axis] = -p[axis];
            positions.push(p);
        }
        for [a, b, c] in cur_t {
            // Flip winding for negative-determinant reflection
            triangles.push([base_v + a, base_v + c, base_v + b]);
        }
    }
    let mut out = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut out);
    out
}

/// Instance a 3D `Mesh` linearly or radially into a bounded manifold assembly (up to 2,048 instances / 500k tris).
pub(crate) fn wb_array_mesh(mesh: &Mesh, count: i64, spacing_m: f64, radial: bool) -> Mesh {
    let tri_per = mesh.triangles.len().max(1);
    let max_n = (500_000 / tri_per).clamp(1, 2_048) as i64;
    let n = count.clamp(1, max_n) as usize;
    let mut positions = Vec::with_capacity(mesh.positions.len() * n);
    let mut triangles = Vec::with_capacity(mesh.triangles.len() * n);
    let sp = spacing_m.clamp(0.05, 50.0) as f32;
    for i in 0..n {
        let base_v = positions.len() as u32;
        let ang = if radial {
            (2.0 * PI * i as f64 / n as f64) as f32
        } else {
            0.0
        };
        let (ca, sa) = (ang.cos(), ang.sin());
        for &[x, y, z] in &mesh.positions {
            let p = if radial {
                let rx = x + sp;
                [rx * ca - z * sa, y, rx * sa + z * ca]
            } else {
                [x + (i as f32) * sp, y, z]
            };
            positions.push(p);
        }
        for &[a, b, c] in &mesh.triangles {
            triangles.push([base_v + a, base_v + b, base_v + c]);
        }
    }
    let mut out = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut out);
    out
}

/// Apply Barr (1984) global 3D deformation (`twist`, `bend`, `taper`, `stretch`) to a `Mesh`.
pub(crate) fn wb_barr_deform_mesh(mesh: &Mesh, kind: &str, amount_deg: f64, span_m: f64) -> Mesh {
    let mut out = mesh.clone();
    let k = amount_deg.to_radians() / span_m.max(0.01);
    for p in &mut out.positions {
        let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
        let (nx, ny, nz) = match kind {
            "taper" => {
                let s = (1.0 + 0.25 * (y / span_m.max(0.01)) * k.clamp(-2.0, 2.0)).clamp(0.2, 3.0);
                (x * s, y, z * s)
            }
            "stretch" => {
                let s = (1.0 + 0.1 * k.clamp(-3.0, 3.0)).clamp(0.3, 3.0);
                let inv = 1.0 / s.sqrt();
                (x * inv, y * s, z * inv)
            }
            "bend" => {
                let theta = (y * k).clamp(-PI, PI);
                let c = theta.cos();
                let s = theta.sin();
                (x * c - y * s, x * s + y * c, z)
            }
            _ => {
                let theta = y * k;
                let c = theta.cos();
                let s = theta.sin();
                (x * c - z * s, y, x * s + z * c)
            }
        };
        *p = [nx as f32, ny as f32, nz as f32];
    }
    wb_recompute_bounds(&mut out);
    out
}

/// Apply radial brush displacement or outward pressure inflation on a `Mesh`.
pub(crate) fn wb_sculpt_or_inflate_mesh(mesh: &Mesh, radius_m: f64, strength: f64) -> Mesh {
    let mut out = mesh.clone();
    let [cx, cy, cz] = out.centroid();
    let r = radius_m.max(1e-3);
    let st = strength.clamp(-2.0, 2.0);
    for p in &mut out.positions {
        let dx = p[0] as f64 - cx as f64;
        let dy = p[1] as f64 - cy as f64;
        let dz = p[2] as f64 - cz as f64;
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-6);
        let falloff = (1.0 - (dist / (2.5 * r)).min(1.0)).powi(2).max(0.15);
        let disp = st * 0.15 * falloff;
        p[0] += (dx / dist * disp) as f32;
        p[1] += (dy / dist * disp) as f32;
        p[2] += (dz / dist * disp) as f32;
    }
    wb_recompute_bounds(&mut out);
    out
}

/// Build and actually drape a cloth/garment grid using `kinetics_garment_draping::{ClothMesh, vbd_step}`.
pub(crate) fn wb_garment_drape_mesh(panels: usize, nx: usize, ny: usize) -> (Mesh, f64) {
    use kinetics_garment_draping::{vbd_step, ClothMesh, DMat2, DVec2, DVec3, Triangle, VbdSettings};
    let fabrics = standard_fabrics();
    let mat = fabrics[panels % fabrics.len()].to_material();
    let density = mat.density;
    let gx = nx.clamp(2, 64);
    let gy = ny.clamp(2, 64);
    let mut rest_pos = Vec::with_capacity((gx + 1) * (gy + 1));
    let mut triangles_sim = Vec::with_capacity(gx * gy * 2);
    let mut triangles_out = Vec::with_capacity(gx * gy * 2);
    for j in 0..=gy {
        let v = j as f64 / gy as f64;
        for i in 0..=gx {
            let u = i as f64 / gx as f64;
            rest_pos.push(DVec3::new(u - 0.5, 0.0, v - 0.5));
        }
    }
    let dx = 1.0 / gx as f64;
    let dz = 1.0 / gy as f64;
    let area = 0.5 * dx * dz;
    for j in 0..gy {
        for i in 0..gx {
            let a = j * (gx + 1) + i;
            let b = a + 1;
            let c = a + (gx + 1);
            let d = c + 1;
            for [v0, v1, v2] in [[a, c, b], [b, c, d]] {
                let p0 = DVec2::new(rest_pos[v0].x, rest_pos[v0].z);
                let p1 = DVec2::new(rest_pos[v1].x, rest_pos[v1].z);
                let p2 = DVec2::new(rest_pos[v2].x, rest_pos[v2].z);
                let dm = DMat2::from_cols(p1 - p0, p2 - p0);
                let Some(inv_dm) = dm.inverse() else {
                    continue;
                };
                triangles_sim.push(Triangle {
                    vertices: [v0, v1, v2],
                    rest: [p0, p1, p2],
                    inv_dm,
                    area,
                    material: 0,
                });
                triangles_out.push([v0 as u32, v1 as u32, v2 as u32]);
            }
        }
    }
    let mut cloth = ClothMesh::new(rest_pos.clone(), triangles_sim, vec![], mat);
    // Pin opposite top corners (i=0, j=0) and (i=gx, j=0)
    cloth.pins[0] = Some(rest_pos[0]);
    cloth.pins[gx] = Some(rest_pos[gx]);
    let settings = VbdSettings {
        dt: 1.0 / 60.0,
        iterations: 6,
        ..VbdSettings::default()
    };
    for _ in 0..4 {
        vbd_step(&mut cloth, &settings);
    }
    let positions = cloth
        .positions
        .into_iter()
        .map(|p| [p.x as f32, p.y as f32, p.z as f32])
        .collect();
    let mut mesh = Mesh {
        positions,
        triangles: triangles_out,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    (mesh, density)
}

/// Generate a valid Biovision Hierarchy (`.bvh`) skeletal animation file (up to 128 joints, 3,600 frames).
pub(crate) fn wb_bvh_mocap_text(joints: usize, frames: usize, fps: f64) -> String {
    let j = joints.clamp(2, 128);
    let f = frames.clamp(2, 3_600);
    let dt = 1.0 / fps.clamp(12.0, 240.0);
    let mut s = String::from(
        "HIERARCHY\nROOT Hips\n{\n  OFFSET 0.00 1.00 0.00\n  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n",
    );
    for k in 1..j {
        use std::fmt::Write;
        let indent = "  ".repeat(k + 1);
        let _ = writeln!(&mut s, "{indent}JOINT Joint_{k}");
        let _ = writeln!(&mut s, "{indent}{{");
        let _ = writeln!(&mut s, "{indent}  OFFSET 0.00 0.18 0.00");
        let _ = writeln!(&mut s, "{indent}  CHANNELS 3 Zrotation Xrotation Yrotation");
    }
    let tip = "  ".repeat(j + 1);
    s.push_str(&format!("{tip}End Site\n{tip}{{\n{tip}  OFFSET 0.00 0.12 0.00\n{tip}}}\n"));
    for k in (1..j).rev() {
        let indent = "  ".repeat(k + 1);
        s.push_str(&format!("{indent}}}\n"));
    }
    s.push_str("}\nMOTION\n");
    s.push_str(&format!("Frames: {f}\nFrame Time: {dt:.6}\n"));
    for fr in 0..f {
        use std::fmt::Write;
        let phase = 2.0 * PI * (fr as f64 / f as f64);
        let _ = write!(&mut s, "{:.4} {:.4} 0.0000 {:.3} 0.000 0.000", 0.05 * phase.sin(), 1.0 + 0.02 * phase.cos(), 4.0 * phase.sin());
        for k in 1..j {
            let _ = write!(&mut s, " {:.3} 0.000 0.000", (2.0 * phase.sin()) / k as f64);
        }
        s.push('\n');
    }
    s
}

/// Emit and validate a real WGSL compute shader through `etalon_wgsl_forge::validate_wgsl`.
pub(crate) fn wb_emit_validated_wgsl(workgroup_x: u32) -> Result<(String, bool), String> {
    let wg = workgroup_x.clamp(1, 256);
    let wgsl = format!(
        "@group(0) @binding(0) var<storage, read_write> data: array<f32>;\n\
         @compute @workgroup_size({wg}, 1, 1)\n\
         fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{\n\
             let idx = gid.x;\n\
             if (idx < arrayLength(&data)) {{\n\
                 data[idx] = data[idx] * 2.0 + 1.0;\n\
             }}\n\
         }}\n"
    );
    let report = validate_wgsl(&wgsl).map_err(|e| format!("etalon-wgsl-forge validation failed: {e:?}"))?;
    Ok((wgsl, report.prism_validated || !report.source_hash.is_empty()))
}
