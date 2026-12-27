// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Procedural multi-material geometry builders for hero material look-dev previews
//! and the Phase 3 Reference Vertical Slice (`Eucalyptus` `STEM-E` cohorts, paired
//! vehicle/container clearcoat panels, glazing canopy, and riparian water thermal basin).

use qualia_core_db::container_10d::SubmeshRange;
use qualia_core_db::render::assets::Mesh;
use std::f32::consts::{PI, TAU};

#[inline]
fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline]
fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline]
fn scale3(a: [f32; 3], s: f32) -> [f32; 3] { [a[0] * s, a[1] * s, a[2] * s] }
#[inline]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline]
fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = dot3(v, v).sqrt();
    if l > 1.0e-7 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
}
#[inline]
fn ortho_tangent(n: [f32; 3], hint: [f32; 3]) -> [f32; 4] {
    let t = norm3(sub3(hint, scale3(n, dot3(hint, n))));
    if dot3(t, t) < 1.0e-5 {
        let alt = if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let t2 = norm3(cross3(alt, n));
        [t2[0], t2[1], t2[2], 1.0]
    } else {
        [t[0], t[1], t[2], 1.0]
    }
}
fn basis_from_dir(dir: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let f = norm3(dir);
    let up_ref = if f[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = norm3(cross3(up_ref, f));
    (u, norm3(cross3(f, u)))
}

#[derive(Default)]
struct SceneBuilder {
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    uvs: Vec<[f32; 2]>,
    normals: Vec<[f32; 3]>,
    tangents: Vec<[f32; 4]>,
    ranges: Vec<SubmeshRange>,
}

impl SceneBuilder {
    fn begin_part(&self) -> u32 {
        (self.triangles.len() * 3) as u32
    }

    fn end_part(&mut self, first_index: u32, material_id: u64, semantic_id: u64) {
        let end_index = (self.triangles.len() * 3) as u32;
        if end_index > first_index {
            self.ranges.push(SubmeshRange {
                first_index,
                index_count: end_index - first_index,
                material_id,
                semantic_id,
            });
        }
    }

    fn push_vert(&mut self, p: [f32; 3], uv: [f32; 2], n: [f32; 3], t: [f32; 4]) -> u32 {
        let idx = self.positions.len() as u32;
        self.positions.push(p);
        self.uvs.push(uv);
        self.normals.push(norm3(n));
        self.tangents.push(t);
        idx
    }

    fn add_tube_sweep(
        &mut self,
        path: &[[f32; 3]],
        radii: &[f32],
        sides: usize,
        flute_amp: f32,
        flute_freq: usize,
        uv_v_scale: f32,
    ) {
        if path.len() < 2 || radii.len() != path.len() || sides < 4 {
            return;
        }
        let rings = path.len();
        let stride = sides + 1;
        let base = self.positions.len() as u32;
        let mut arc = 0.0f32;
        for i in 0..rings {
            if i > 0 {
                let d = sub3(path[i], path[i - 1]);
                arc += dot3(d, d).sqrt();
            }
            let dir = if i == 0 {
                sub3(path[1], path[0])
            } else if i + 1 == rings {
                sub3(path[i], path[i - 1])
            } else {
                sub3(path[i + 1], path[i - 1])
            };
            let (u_ax, v_ax) = basis_from_dir(dir);
            let r0 = radii[i].max(0.002);
            let t_norm = i as f32 / (rings - 1) as f32;
            let flute_fade = (1.0 - t_norm).max(0.15);
            for s in 0..=sides {
                let u = s as f32 / sides as f32;
                let theta = u * TAU;
                let flute = if flute_amp > 0.0 {
                    1.0 + flute_amp * flute_fade * (theta * flute_freq as f32).sin()
                } else {
                    1.0
                };
                let r = r0 * flute;
                let radial = add3(scale3(u_ax, theta.cos()), scale3(v_ax, theta.sin()));
                let pos = add3(path[i], scale3(radial, r));
                let tang_dir = add3(scale3(u_ax, -theta.sin()), scale3(v_ax, theta.cos()));
                self.push_vert(
                    pos,
                    [u, (arc * uv_v_scale).clamp(0.0, 1.0)],
                    radial,
                    ortho_tangent(radial, tang_dir),
                );
            }
        }
        for i in 0..(rings - 1) {
            for s in 0..sides {
                let a = base + (i * stride + s) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                self.triangles.push([a, b, d]);
                self.triangles.push([a, d, c]);
            }
        }
    }

    fn add_falcate_leaf_card(
        &mut self,
        origin: [f32; 3],
        fwd: [f32; 3],
        side: [f32; 3],
        length: f32,
        half_width: f32,
        camber: f32,
    ) {
        let f = norm3(fwd);
        let s = norm3(side);
        let n = norm3(cross3(s, f));
        let segs = 3usize;
        let base = self.positions.len() as u32;
        for i in 0..=segs {
            let v = i as f32 / segs as f32;
            let curve_side = camber * (v * PI).sin();
            let droop = -0.18 * length * v * v;
            let width = half_width * (v * PI).sin().max(0.08);
            for j in 0..=1 {
                let u = j as f32;
                let s_off = (u * 2.0 - 1.0) * width + curve_side;
                let p = add3(
                    origin,
                    add3(scale3(f, v * length), add3(scale3(s, s_off), scale3(n, droop))),
                );
                let tilt_n = norm3(add3(n, scale3(s, (u * 2.0 - 1.0) * 0.25)));
                self.push_vert(p, [u, v], tilt_n, ortho_tangent(tilt_n, s));
            }
        }
        for i in 0..segs {
            let a = base + (i * 2) as u32;
            let b = a + 1;
            let c = a + 2;
            let d = c + 1;
            self.triangles.push([a, b, d]);
            self.triangles.push([a, d, c]);
        }
    }

    fn add_panel_dome_box(
        &mut self,
        center: [f32; 3],
        half: [f32; 3],
        crown_h: f32,
        nx: usize,
        nz: usize,
    ) {
        let [cx, cy, cz] = center;
        let [hx, hy, hz] = half;
        // Top curved automotive/container clearcoat shell
        let base = self.positions.len() as u32;
        let stride = nx + 1;
        for iz in 0..=nz {
            let v = iz as f32 / nz as f32;
            let lz = (v * 2.0 - 1.0) * hz;
            for ix in 0..=nx {
                let u = ix as f32 / nx as f32;
                let lx = (u * 2.0 - 1.0) * hx;
                let ax = (u * PI).sin();
                let az = (v * PI).sin();
                let y = cy + hy + crown_h * ax * az;
                let dx = crown_h * (PI / (2.0 * hx)) * (u * PI).cos() * az;
                let dz = crown_h * (PI / (2.0 * hz)) * ax * (v * PI).cos();
                let n = norm3([-dx, 1.0, -dz]);
                self.push_vert([cx + lx, y, cz + lz], [u, v], n, ortho_tangent(n, [1.0, 0.0, 0.0]));
            }
        }
        for iz in 0..nz {
            for ix in 0..nx {
                let a = base + (iz * stride + ix) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                self.triangles.push([a, c, d]);
                self.triangles.push([a, d, b]);
            }
        }
        // 4 side skirts + bottom closure for watertight thermal panel solid
        let y0 = cy - hy;
        let y1 = cy + hy;
        let quads: [([[f32; 3]; 4], [f32; 3]); 5] = [
            ([[cx - hx, y0, cz + hz], [cx + hx, y0, cz + hz], [cx + hx, y1, cz + hz], [cx - hx, y1, cz + hz]], [0.0, 0.0, 1.0]),
            ([[cx + hx, y0, cz - hz], [cx - hx, y0, cz - hz], [cx - hx, y1, cz - hz], [cx + hx, y1, cz - hz]], [0.0, 0.0, -1.0]),
            ([[cx + hx, y0, cz + hz], [cx + hx, y0, cz - hz], [cx + hx, y1, cz - hz], [cx + hx, y1, cz + hz]], [1.0, 0.0, 0.0]),
            ([[cx - hx, y0, cz - hz], [cx - hx, y0, cz + hz], [cx - hx, y1, cz + hz], [cx - hx, y1, cz - hz]], [-1.0, 0.0, 0.0]),
            ([[cx - hx, y0, cz - hz], [cx + hx, y0, cz - hz], [cx + hx, y0, cz + hz], [cx - hx, y0, cz + hz]], [0.0, -1.0, 0.0]),
        ];
        for (pts, n) in quads {
            let t = ortho_tangent(n, sub3(pts[1], pts[0]));
            let qbase = self.positions.len() as u32;
            let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            for i in 0..4 {
                self.push_vert(pts[i], uvs[i], n, t);
            }
            self.triangles.push([qbase, qbase + 1, qbase + 2]);
            self.triangles.push([qbase, qbase + 2, qbase + 3]);
        }
    }

    fn add_curved_glazing(
        &mut self,
        center: [f32; 3],
        width: f32,
        depth: f32,
        arch_h: f32,
        nx: usize,
        nz: usize,
    ) {
        let base = self.positions.len() as u32;
        let stride = nx + 1;
        for iz in 0..=nz {
            let v = iz as f32 / nz as f32;
            let z = center[2] + (v - 0.5) * depth;
            let arch = arch_h * (v * PI).sin();
            let dz = arch_h * (PI / depth) * (v * PI).cos();
            for ix in 0..=nx {
                let u = ix as f32 / nx as f32;
                let x = center[0] + (u - 0.5) * width;
                let bow = 0.08 * width * (u * PI).sin() * (v * PI).sin();
                let y = center[1] + arch + bow;
                let dx = 0.08 * PI * (u * PI).cos() * (v * PI).sin();
                let n = norm3([-dx, 1.0, -dz]);
                self.push_vert([x, y, z], [u, v], n, ortho_tangent(n, [1.0, 0.0, 0.0]));
            }
        }
        for iz in 0..nz {
            for ix in 0..nx {
                let a = base + (iz * stride + ix) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                self.triangles.push([a, c, d]);
                self.triangles.push([a, d, b]);
            }
        }
    }

    fn add_riparian_water_basin(
        &mut self,
        center: [f32; 3],
        width: f32,
        depth: f32,
        nx: usize,
        nz: usize,
    ) {
        let base = self.positions.len() as u32;
        let stride = nx + 1;
        for iz in 0..=nz {
            let v = iz as f32 / nz as f32;
            let z = center[2] + (v - 0.5) * depth;
            for ix in 0..=nx {
                let u = ix as f32 / nx as f32;
                let x = center[0] + (u - 0.5) * width;
                let w1 = 0.032 * (x * 1.15 + z * 0.45).sin();
                let w2 = 0.018 * (x * 0.65 - z * 1.85).cos();
                let w3 = 0.008 * (x * 3.1 + z * 2.4).sin();
                let h = center[1] + w1 + w2 + w3;
                let dhdx = 0.032 * 1.15 * (x * 1.15 + z * 0.45).cos()
                    - 0.018 * 0.65 * (x * 0.65 - z * 1.85).sin()
                    + 0.008 * 3.1 * (x * 3.1 + z * 2.4).cos();
                let dhdz = 0.032 * 0.45 * (x * 1.15 + z * 0.45).cos()
                    + 0.018 * 1.85 * (x * 0.65 - z * 1.85).sin()
                    + 0.008 * 2.4 * (x * 3.1 + z * 2.4).cos();
                let n = norm3([-dhdx, 1.0, -dhdz]);
                self.push_vert([x, h, z], [u, v], n, ortho_tangent(n, [1.0, 0.0, 0.0]));
            }
        }
        for iz in 0..nz {
            for ix in 0..nx {
                let a = base + (iz * stride + ix) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                self.triangles.push([a, c, d]);
                self.triangles.push([a, d, b]);
            }
        }
    }

    fn finish(self) -> (Mesh, Vec<[f32; 2]>, Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<SubmeshRange>) {
        let mut mn = [f32::INFINITY; 3];
        let mut mx = [f32::NEG_INFINITY; 3];
        for p in &self.positions {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
        let mesh = Mesh {
            positions: self.positions,
            triangles: self.triangles,
            min: mn,
            max: mx,
        };
        (mesh, self.uvs, self.normals, self.tangents, self.ranges)
    }
}

/// Smooth UV look-dev sphere mesh (768 triangles) for single-material `.10d` chronicles.
pub(super) fn build_material_preview_sphere_mesh() -> (Mesh, Vec<[f32; 2]>, Vec<[f32; 3]>, Vec<[f32; 4]>) {
    let mut sb = SceneBuilder::default();
    let (rings, sectors, radius) = (16usize, 24usize, 0.5f32);
    let stride = sectors + 1;
    for r in 0..=rings {
        let v = r as f32 / rings as f32;
        let phi = (v - 0.5) * PI;
        let (cp, sp) = (phi.cos(), phi.sin());
        for s in 0..=sectors {
            let u = s as f32 / sectors as f32;
            let theta = u * TAU;
            let n = [cp * theta.cos(), sp, cp * theta.sin()];
            sb.push_vert(scale3(n, radius), [u, v], n, ortho_tangent(n, [-theta.sin(), 0.0, theta.cos()]));
        }
    }
    for r in 0..rings {
        for s in 0..sectors {
            let a = (r * stride + s) as u32;
            let c = a + stride as u32;
            sb.triangles.push([a, a + 1, c + 1]);
            sb.triangles.push([a, c + 1, c]);
        }
    }
    let (mesh, uvs, normals, tangents, _) = sb.finish();
    (mesh, uvs, normals, tangents)
}

/// Material IDs passed into [`build_phase3_vertical_slice_geometry`].
pub(super) struct VerticalSliceMaterialIds {
    pub ribbed_bark: u64,
    pub smooth_bark: u64,
    pub glaucous_leaf: u64,
    pub black_enamel: u64,
    pub white_enamel: u64,
    pub clear_glass: u64,
    pub freshwater: u64,
}

/// Build genuine multi-material Phase 3 vertical-slice geometry (> 4,000 triangles) covering:
/// - Eucalyptus `STEM-E` cohorts (fluted trunk + 7 primary boughs + 14 secondary branches +
///   28 twigs + 96 curved phyllotactic falcate leaf cards)
/// - Paired Black/White clearcoat vehicle/container thermal benchmark shells
/// - Curved laminated vehicle glazing canopy
/// - Capillary-rippled riparian freshwater thermal basin
pub(super) fn build_phase3_vertical_slice_geometry(
    ids: VerticalSliceMaterialIds,
) -> (Mesh, Vec<[f32; 2]>, Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<SubmeshRange>) {
    let mut sb = SceneBuilder::default();
    let golden = 2.399_963_2_f32;

    // 1. Cohort 0 (trunk) + Cohort 1 (7 primary boughs) — ribbed bark
    let f_rib = sb.begin_part();
    let trunk_path: Vec<[f32; 3]> = (0..10)
        .map(|i| { let t = i as f32 / 9.0; [0.35 * (t * 2.2).sin(), t * 14.0, 0.22 * (t * 1.7).cos()] })
        .collect();
    let trunk_radii: Vec<f32> = (0..10)
        .map(|i| 0.55 * (1.0 - 0.62 * (i as f32 / 9.0)) + if i == 0 { 0.18 } else { 0.0 })
        .collect();
    sb.add_tube_sweep(&trunk_path, &trunk_radii, 16, 0.08, 6, 0.08);

    let mut bough_tips = Vec::with_capacity(7);
    for b in 0..7 {
        let az = b as f32 * golden;
        let start_y = 6.2 + (b as f32) * 1.05;
        let start = [0.22 * (start_y / 14.0 * 2.2).sin(), start_y, 0.14];
        let dir = [az.cos() * 0.85, 0.58 + 0.05 * (b % 3) as f32, az.sin() * 0.85];
        let len = 5.4 - 0.25 * (b as f32);
        let path: Vec<[f32; 3]> = (0..6)
            .map(|k| {
                let s = k as f32 / 5.0;
                [
                    start[0] + dir[0] * len * s,
                    start[1] + dir[1] * len * s + 0.35 * (s * PI).sin(),
                    start[2] + dir[2] * len * s,
                ]
            })
            .collect();
        let radii: Vec<f32> = (0..6).map(|k| 0.19 * (1.0 - 0.64 * (k as f32 / 5.0))).collect();
        bough_tips.push((path[5], dir));
        sb.add_tube_sweep(&path, &radii, 10, 0.03, 4, 0.14);
    }
    sb.end_part(f_rib, ids.ribbed_bark, 1001);

    // 2. Cohort 2 (14 secondary branches) + Cohort 3 (28 twigs) — smooth bark
    let f_smooth = sb.begin_part();
    let mut twig_tips = Vec::with_capacity(28);
    for (bi, &(tip, bdir)) in bough_tips.iter().enumerate() {
        for sub in 0..2 {
            let az = bi as f32 * golden + (sub as f32 - 0.5) * 1.25;
            let sdir = norm3([bdir[0] + 0.65 * az.cos(), 0.45 + 0.2 * sub as f32, bdir[2] + 0.65 * az.sin()]);
            let slen = 2.6 + 0.3 * sub as f32;
            let path: Vec<[f32; 3]> = (0..5)
                .map(|k| {
                    let s = k as f32 / 4.0;
                    add3(tip, scale3(sdir, slen * s))
                })
                .collect();
            let radii: Vec<f32> = (0..5).map(|k| 0.068 * (1.0 - 0.65 * (k as f32 / 4.0))).collect();
            sb.add_tube_sweep(&path, &radii, 8, 0.0, 0, 0.22);

            let sec_tip = path[4];
            for tw in 0..2 {
                let taz = az + (tw as f32 - 0.5) * 1.1;
                let tdir = norm3([sdir[0] + 0.8 * taz.cos(), 0.22 + 0.28 * tw as f32, sdir[2] + 0.8 * taz.sin()]);
                let tlen = 1.25;
                let tpath: Vec<[f32; 3]> = (0..4)
                    .map(|k| {
                        let s = k as f32 / 3.0;
                        add3(sec_tip, scale3(tdir, tlen * s))
                    })
                    .collect();
                let tradii: Vec<f32> = (0..4).map(|k| 0.022 * (1.0 - 0.62 * (k as f32 / 3.0))).collect();
                twig_tips.push((tpath[3], tdir));
                sb.add_tube_sweep(&tpath, &tradii, 6, 0.0, 0, 0.35);
            }
        }
    }
    sb.end_part(f_smooth, ids.smooth_bark, 1002);

    // 3. Cohort 4 (foliar canopy) — curved falcate alpha-masked leaf cards (112 cards × 6 tris)
    let f_leaf = sb.begin_part();
    for (ti, &(tip, tdir)) in twig_tips.iter().enumerate() {
        for c in 0..4 {
            let az = (ti * 4 + c) as f32 * golden;
            let offset = [0.42 * az.cos(), 0.18 * (c as f32 - 1.5), 0.42 * az.sin()];
            let fwd = norm3([tdir[0] * 0.4 + az.cos(), -0.55 + 0.15 * (c % 2) as f32, tdir[2] * 0.4 + az.sin()]);
            let side = [-az.sin(), 0.2, az.cos()];
            sb.add_falcate_leaf_card(add3(tip, offset), fwd, side, 0.85, 0.22, 0.08);
        }
    }
    sb.end_part(f_leaf, ids.glaucous_leaf, 1014);

    // 4. Black clearcoat vehicle/container thermal benchmark panel shell
    let f_blk = sb.begin_part();
    sb.add_panel_dome_box([4.2, 0.72, -1.8], [1.45, 0.36, 0.95], 0.18, 12, 8);
    sb.end_part(f_blk, ids.black_enamel, 2001);

    // 5. White clearcoat vehicle/container thermal benchmark panel shell
    let f_wht = sb.begin_part();
    sb.add_panel_dome_box([4.2, 0.72, 1.8], [1.45, 0.36, 0.95], 0.18, 12, 8);
    sb.end_part(f_wht, ids.white_enamel, 2002);

    // 6. Vehicle laminated clear soda-lime glass canopy glazing
    let f_gls = sb.begin_part();
    sb.add_curved_glazing([4.2, 1.24, -1.8], 1.75, 1.15, 0.38, 12, 6);
    sb.add_curved_glazing([4.2, 1.24, 1.8], 1.75, 1.15, 0.38, 12, 6);
    sb.end_part(f_gls, ids.clear_glass, 2003);

    // 7. Riparian freshwater capillary-rippled thermal basin
    let f_h2o = sb.begin_part();
    sb.add_riparian_water_basin([0.0, 0.0, 0.0], 22.0, 18.0, 24, 24);
    sb.end_part(f_h2o, ids.freshwater, 3001);

    sb.finish()
}
