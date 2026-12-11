// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0
//! Clean-room convex half-space architectural brush composers (room, corridor,
//! stairwell, ramp, and vaulted arch) plus optional `.map` and `.usda` text
//! interchange formats.

use crate::csg::{P3, add, cross, dot, mul, sub};
use crate::parametric::{P2, generate_straight_stair};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Oriented closed half-space inequality $\mathbf{n} \cdot \mathbf{x} \le d$.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HalfSpacePlane {
    pub normal: P3,
    pub offset: f64,
    pub material: String,
}

impl HalfSpacePlane {
    pub fn new(normal: P3, offset: f64, material: impl Into<String>) -> Result<Self, String> {
        let len = dot(normal, normal).sqrt();
        if !len.is_finite() || len <= 1e-12 || !offset.is_finite() {
            return Err("Invalid half-space plane normal or offset".into());
        }
        Ok(Self {
            normal: mul(normal, 1.0 / len),
            offset: offset / len,
            material: material.into(),
        })
    }
}

/// Architectural role tag for convex half-space brush solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchBrushKind {
    RoomWall,
    RoomFloor,
    RoomCeiling,
    CorridorWall,
    StairStep,
    StairLanding,
    RampSlope,
    ArchVoussoir,
    ArchPier,
    Generic,
}

/// A single convex architectural solid defined as an intersection of closed half-spaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchBrush {
    pub id: String,
    pub kind: ArchBrushKind,
    pub material: String,
    pub planes: Vec<HalfSpacePlane>,
    pub flags: u32,
}

/// Cardinal perimeter wall identifier for `room_shell_brushes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallSide {
    North,
    South,
    West,
    East,
}

/// Rectangular doorway or gap specification carved out cleanly from a room perimeter wall.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DoorwaySpec {
    pub wall: WallSide,
    /// Distance in meters from the wall's minimum longitudinal interior edge (`X` for N/S, `Z` for W/E).
    pub offset_m: f64,
    pub width_m: f64,
    pub height_m: f64,
    pub sill_m: f64,
}

/// Builds an axis-aligned convex box brush `[min .. max]` with 6 normalized half-space planes.
pub fn box_brush(
    id: impl Into<String>,
    kind: ArchBrushKind,
    material: impl Into<String>,
    min: P3,
    max: P3,
) -> Result<ArchBrush, String> {
    for k in 0..3 {
        if !min[k].is_finite() || !max[k].is_finite() || max[k] <= min[k] + 1e-7 {
            return Err(format!(
                "Box brush axis {k} has non-positive or non-finite span"
            ));
        }
    }
    let mat = material.into();
    let planes = vec![
        HalfSpacePlane::new([1.0, 0.0, 0.0], max[0], mat.clone())?,
        HalfSpacePlane::new([-1.0, 0.0, 0.0], -min[0], mat.clone())?,
        HalfSpacePlane::new([0.0, 1.0, 0.0], max[1], mat.clone())?,
        HalfSpacePlane::new([0.0, -1.0, 0.0], -min[1], mat.clone())?,
        HalfSpacePlane::new([0.0, 0.0, 1.0], max[2], mat.clone())?,
        HalfSpacePlane::new([0.0, 0.0, -1.0], -min[2], mat.clone())?,
    ];
    Ok(ArchBrush {
        id: id.into(),
        kind,
        material: mat,
        planes,
        flags: 0,
    })
}

/// Extrudes a strictly convex CCW XZ 2D quad/polygon `[p0, p1, p2, p3]` vertically `[y_min, y_max]`.
pub fn prism_from_xz_ring(
    id: impl Into<String>,
    kind: ArchBrushKind,
    material: impl Into<String>,
    ring_xz: &[P2],
    y_min: f64,
    y_max: f64,
) -> Result<ArchBrush, String> {
    if ring_xz.len() < 3 || !y_min.is_finite() || !y_max.is_finite() || y_max <= y_min + 1e-7 {
        return Err("Prism requires >= 3 XZ ring vertices and y_max > y_min".into());
    }
    let signed_area_2 = ring_xz
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let b = ring_xz[(i + 1) % ring_xz.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>();
    if signed_area_2.abs() <= 1e-10 {
        return Err("Degenerate XZ prism ring".into());
    }
    let mut ordered = ring_xz.to_vec();
    if signed_area_2 < 0.0 {
        ordered.reverse();
    }
    let mat = material.into();
    let mut planes = Vec::with_capacity(ordered.len() + 2);
    planes.push(HalfSpacePlane::new([0.0, 1.0, 0.0], y_max, mat.clone())?);
    planes.push(HalfSpacePlane::new([0.0, -1.0, 0.0], -y_min, mat.clone())?);
    for i in 0..ordered.len() {
        let a = ordered[i];
        let b = ordered[(i + 1) % ordered.len()];
        let ex = b[0] - a[0];
        let ez = b[1] - a[1];
        // For CCW ring in (X, Z) with x right & z down-page, (ez, 0, -ex) points outward:
        // edge = (ex, 0, ez); in +Y outward convention if ring CCW in (X,Z): cross(e_y, edge) = (ez, 0, -ex).
        // Verify on +X edge a=(0,0), b=(1,0): edge=(1,0,0), normal=(0,0,-1) -> points outside y/z <= 0 square!
        let n = [ez, 0.0, -ex];
        let off = n[0] * a[0] + n[2] * a[1];
        planes.push(HalfSpacePlane::new(n, off, mat.clone())?);
    }
    Ok(ArchBrush {
        id: id.into(),
        kind,
        material: mat,
        planes,
        flags: 0,
    })
}

/// Builds a convex sloped ramp wedge occupying `[min .. max]` along rise axis `0 (+X), 1 (-X), 2 (+Z), 3 (-Z)`.
pub fn wedge_ramp_brush(
    id: impl Into<String>,
    material: impl Into<String>,
    min: P3,
    max: P3,
    rise_direction: u8,
) -> Result<ArchBrush, String> {
    for k in 0..3 {
        if !min[k].is_finite() || !max[k].is_finite() || max[k] <= min[k] + 1e-7 {
            return Err(format!("Ramp axis {k} has invalid span"));
        }
    }
    let mat = material.into();
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];

    let slope_plane = match rise_direction {
        // Rises from min.y at min.x to max.y at max.x: y - min.y <= (dy/dx)*(x - min.x)
        0 => {
            let n = [-dy, dx, 0.0];
            let d = -dy * min[0] + dx * min[1];
            HalfSpacePlane::new(n, d, mat.clone())?
        }
        // Rises from min.y at max.x to max.y at min.x: y - min.y <= (dy/dx)*(max.x - x)
        1 => {
            let n = [dy, dx, 0.0];
            let d = dy * max[0] + dx * min[1];
            HalfSpacePlane::new(n, d, mat.clone())?
        }
        // Rises from min.y at min.z to max.y at max.z: y - min.y <= (dy/dz)*(z - min.z)
        2 => {
            let n = [0.0, dz, -dy];
            let d = dz * min[1] - dy * min[2];
            HalfSpacePlane::new(n, d, mat.clone())?
        }
        // Rises from min.y at max.z to max.y at min.z: y - min.y <= (dy/dz)*(max.z - z)
        3 => {
            let n = [0.0, dz, dy];
            let d = dz * min[1] + dy * max[2];
            HalfSpacePlane::new(n, d, mat.clone())?
        }
        _ => return Err("rise_direction must be 0 (+X), 1 (-X), 2 (+Z), or 3 (-Z)".into()),
    };

    let planes = vec![
        HalfSpacePlane::new([1.0, 0.0, 0.0], max[0], mat.clone())?,
        HalfSpacePlane::new([-1.0, 0.0, 0.0], -min[0], mat.clone())?,
        HalfSpacePlane::new([0.0, -1.0, 0.0], -min[1], mat.clone())?,
        HalfSpacePlane::new([0.0, 0.0, 1.0], max[2], mat.clone())?,
        HalfSpacePlane::new([0.0, 0.0, -1.0], -min[2], mat.clone())?,
        slope_plane,
    ];
    Ok(ArchBrush {
        id: id.into(),
        kind: ArchBrushKind::RampSlope,
        material: mat,
        planes,
        flags: 0,
    })
}

/// Composes a convex half-space room shell (floor, ceiling, and 4 walls split around `openings`).
///
/// `origin` is the exterior minimum corner; `size` is total `[width_x, height_y, depth_z]`.
pub fn room_shell_brushes(
    id_prefix: &str,
    material: &str,
    origin: P3,
    size: P3,
    wall_thickness_m: f64,
    openings: &[DoorwaySpec],
) -> Result<Vec<ArchBrush>, String> {
    if !wall_thickness_m.is_finite() || wall_thickness_m <= 1e-4 {
        return Err("Wall thickness must be positive".into());
    }
    if size[0] <= 2.0 * wall_thickness_m + 1e-3
        || size[1] <= 2.0 * wall_thickness_m + 1e-3
        || size[2] <= 2.0 * wall_thickness_m + 1e-3
    {
        return Err("Room outer dimensions must exceed twice wall_thickness_m".into());
    }

    let [x0, y0, z0] = origin;
    let [sx, sy, sz] = size;
    let t = wall_thickness_m;
    let mut out = Vec::new();

    out.push(box_brush(
        format!("{id_prefix}_floor"),
        ArchBrushKind::RoomFloor,
        material,
        [x0, y0, z0],
        [x0 + sx, y0 + t, z0 + sz],
    )?);
    out.push(box_brush(
        format!("{id_prefix}_ceiling"),
        ArchBrushKind::RoomCeiling,
        material,
        [x0, y0 + sy - t, z0],
        [x0 + sx, y0 + sy, z0 + sz],
    )?);

    let y_bot = y0 + t;
    let y_top = y0 + sy - t;
    let inner_h = y_top - y_bot;
    let inner_x0 = x0 + t;
    let inner_x1 = x0 + sx - t;
    let inner_z0 = z0 + t;
    let inner_z1 = z0 + sz - t;

    for side in [
        WallSide::North,
        WallSide::South,
        WallSide::West,
        WallSide::East,
    ] {
        let (side_name, span_lo, span_hi, fixed_lo, fixed_hi, span_along_x) = match side {
            WallSide::North => ("north", x0, x0 + sx, z0, z0 + t, true),
            WallSide::South => ("south", x0, x0 + sx, z0 + sz - t, z0 + sz, true),
            WallSide::West => ("west", inner_z0, inner_z1, x0, x0 + t, false),
            WallSide::East => ("east", inner_z0, inner_z1, inner_x1, x0 + sx, false),
        };
        let wall_base_start = if span_along_x { inner_x0 } else { inner_z0 };
        let _wall_base_end = if span_along_x { inner_x1 } else { inner_z1 };
        let mut wall_cuts: Vec<(f64, f64, f64, f64)> = openings
            .iter()
            .filter(|op| op.wall == side)
            .map(|op| {
                let lo = (wall_base_start + op.offset_m).max(span_lo + 1e-4);
                let hi = (lo + op.width_m).min(span_hi - 1e-4);
                let yb = (y_bot + op.sill_m).clamp(y_bot, y_top);
                let yt = (y_bot + op.sill_m + op.height_m).clamp(yb, y_top);
                (lo, hi, yb, yt)
            })
            .filter(|(lo, hi, _, _)| *hi > *lo + 1e-4)
            .collect();
        wall_cuts.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut cursor = span_lo;
        let mut seg_idx = 0usize;
        let emit_slab = |out: &mut Vec<ArchBrush>,
                         tag: &str,
                         s0: f64,
                         s1: f64,
                         yb: f64,
                         yt: f64|
         -> Result<(), String> {
            if s1 <= s0 + 1e-4 || yt <= yb + 1e-4 {
                return Ok(());
            }
            let (bmin, bmax) = if span_along_x {
                ([s0, yb, fixed_lo], [s1, yt, fixed_hi])
            } else {
                ([fixed_lo, yb, s0], [fixed_hi, yt, s1])
            };
            out.push(box_brush(
                format!("{id_prefix}_{side_name}_{tag}"),
                ArchBrushKind::RoomWall,
                material,
                bmin,
                bmax,
            )?);
            Ok(())
        };

        for (cut_lo, cut_hi, cut_yb, cut_yt) in wall_cuts {
            if cut_lo > cursor + 1e-4 {
                emit_slab(
                    &mut out,
                    &format!("pier_{seg_idx}"),
                    cursor,
                    cut_lo,
                    y_bot,
                    y_top,
                )?;
                seg_idx += 1;
            }
            if cut_yb > y_bot + 1e-4 {
                emit_slab(
                    &mut out,
                    &format!("sill_{seg_idx}"),
                    cut_lo,
                    cut_hi,
                    y_bot,
                    cut_yb,
                )?;
            }
            if cut_yt < y_top - 1e-4 && inner_h > 1e-4 {
                emit_slab(
                    &mut out,
                    &format!("lintel_{seg_idx}"),
                    cut_lo,
                    cut_hi,
                    cut_yt,
                    y_top,
                )?;
            }
            cursor = cursor.max(cut_hi);
        }
        if cursor < span_hi - 1e-4 {
            emit_slab(
                &mut out,
                &format!("pier_{seg_idx}"),
                cursor,
                span_hi,
                y_bot,
                y_top,
            )?;
        }
    }

    Ok(out)
}

/// Composes an arbitrarily oriented enclosed corridor between `start` and `end`.
pub fn corridor_brushes(
    id_prefix: &str,
    material: &str,
    start: P3,
    end: P3,
    width_m: f64,
    height_m: f64,
    wall_thickness_m: f64,
    cap_ends: bool,
) -> Result<Vec<ArchBrush>, String> {
    if !width_m.is_finite()
        || width_m <= 1e-3
        || !height_m.is_finite()
        || height_m <= 1e-3
        || !wall_thickness_m.is_finite()
        || wall_thickness_m <= 1e-4
    {
        return Err("Corridor dimensions must be positive and finite".into());
    }
    let dx = end[0] - start[0];
    let dz = end[2] - start[2];
    let length = dx.hypot(dz);
    if length <= 1e-4 || (end[1] - start[1]).abs() > 1e-4 {
        return Err("Corridor requires non-zero horizontal span at constant base elevation".into());
    }
    let dir = [dx / length, dz / length];
    let perp = [-dir[1], dir[0]];
    let hw = 0.5 * width_m;
    let t = wall_thickness_m;
    let base_y = start[1];

    let quad = |s0: f64, s1: f64, w0: f64, w1: f64| -> [P2; 4] {
        let pt = |s: f64, w: f64| -> P2 {
            [
                start[0] + dir[0] * s + perp[0] * w,
                start[2] + dir[1] * s + perp[1] * w,
            ]
        };
        [pt(s0, w0), pt(s1, w0), pt(s1, w1), pt(s0, w1)]
    };

    let mut out = vec![
        prism_from_xz_ring(
            format!("{id_prefix}_floor"),
            ArchBrushKind::RoomFloor,
            material,
            &quad(0.0, length, -(hw + t), hw + t),
            base_y - t,
            base_y,
        )?,
        prism_from_xz_ring(
            format!("{id_prefix}_ceiling"),
            ArchBrushKind::RoomCeiling,
            material,
            &quad(0.0, length, -(hw + t), hw + t),
            base_y + height_m,
            base_y + height_m + t,
        )?,
        prism_from_xz_ring(
            format!("{id_prefix}_wall_left"),
            ArchBrushKind::CorridorWall,
            material,
            &quad(0.0, length, hw, hw + t),
            base_y,
            base_y + height_m,
        )?,
        prism_from_xz_ring(
            format!("{id_prefix}_wall_right"),
            ArchBrushKind::CorridorWall,
            material,
            &quad(0.0, length, -(hw + t), -hw),
            base_y,
            base_y + height_m,
        )?,
    ];
    if cap_ends {
        out.push(prism_from_xz_ring(
            format!("{id_prefix}_cap_start"),
            ArchBrushKind::CorridorWall,
            material,
            &quad(-t, 0.0, -(hw + t), hw + t),
            base_y - t,
            base_y + height_m + t,
        )?);
        out.push(prism_from_xz_ring(
            format!("{id_prefix}_cap_end"),
            ArchBrushKind::CorridorWall,
            material,
            &quad(length, length + t, -(hw + t), hw + t),
            base_y - t,
            base_y + height_m + t,
        )?);
    }
    Ok(out)
}

/// Composes a straight stairwell flight (`StairStep` + top/bottom `StairLanding`) using `generate_straight_stair`.
pub fn stairwell_brushes(
    id_prefix: &str,
    material: &str,
    start: P2,
    direction_deg: f64,
    width_m: f64,
    tread_depth_m: f64,
    total_risers: u32,
    riser_height_m: f64,
    base_elevation_m: f64,
    landing_length_m: f64,
) -> Result<Vec<ArchBrush>, String> {
    if !width_m.is_finite()
        || width_m <= 1e-3
        || !tread_depth_m.is_finite()
        || tread_depth_m <= 1e-3
        || !riser_height_m.is_finite()
        || riser_height_m <= 1e-3
        || total_risers == 0
    {
        return Err("Stairwell parameters must be positive and non-empty".into());
    }
    let layout = generate_straight_stair(
        start,
        direction_deg,
        width_m,
        tread_depth_m,
        total_risers,
        riser_height_m,
        base_elevation_m,
    );
    let run = &layout.runs[0];
    let dir = run.direction;
    let perp = [-dir[1], dir[0]];
    let hw = 0.5 * layout.width;
    let slab_thick = (riser_height_m * 1.5).max(0.15);

    let quad = |s0: f64, s1: f64| -> [P2; 4] {
        let pt = |s: f64, w: f64| -> P2 {
            [
                start[0] + dir[0] * s + perp[0] * w,
                start[1] + dir[1] * s + perp[1] * w,
            ]
        };
        [pt(s0, -hw), pt(s1, -hw), pt(s1, hw), pt(s0, hw)]
    };

    let mut out = Vec::new();
    if landing_length_m > 1e-3 {
        out.push(prism_from_xz_ring(
            format!("{id_prefix}_landing_bottom"),
            ArchBrushKind::StairLanding,
            material,
            &quad(-landing_length_m, 0.0),
            base_elevation_m - slab_thick,
            base_elevation_m,
        )?);
    }

    for i in 0..total_risers {
        let s0 = i as f64 * tread_depth_m;
        let s1 = (i + 1) as f64 * tread_depth_m;
        let top_y = base_elevation_m + (i + 1) as f64 * riser_height_m;
        let bot_y = (top_y - riser_height_m * 2.0).max(base_elevation_m - slab_thick);
        out.push(prism_from_xz_ring(
            format!("{id_prefix}_step_{i}"),
            ArchBrushKind::StairStep,
            material,
            &quad(s0, s1),
            bot_y,
            top_y,
        )?);
    }

    if landing_length_m > 1e-3 {
        let s_end = total_risers as f64 * tread_depth_m;
        out.push(prism_from_xz_ring(
            format!("{id_prefix}_landing_top"),
            ArchBrushKind::StairLanding,
            material,
            &quad(s_end, s_end + landing_length_m),
            run.elevation_end - slab_thick,
            run.elevation_end,
        )?);
    }

    Ok(out)
}

/// Composes a semicircular vaulted masonry arch (2 piers + `segments` convex voussoir wedges).
pub fn arch_brushes(
    id_prefix: &str,
    material: &str,
    center: P3,
    arch_radius_m: f64,
    ring_thickness_m: f64,
    depth_z_m: f64,
    pier_height_m: f64,
    segments: u32,
) -> Result<Vec<ArchBrush>, String> {
    if !arch_radius_m.is_finite()
        || arch_radius_m <= 1e-3
        || !ring_thickness_m.is_finite()
        || ring_thickness_m <= 1e-3
        || !depth_z_m.is_finite()
        || depth_z_m <= 1e-3
        || segments < 3
    {
        return Err("Arch dimensions must be positive with at least 3 voussoir segments".into());
    }

    let r_in = arch_radius_m;
    let r_out = arch_radius_m + ring_thickness_m;
    let hz = 0.5 * depth_z_m;
    let z0 = center[2] - hz;
    let z1 = center[2] + hz;
    let spring_y = center[1];
    let dtheta = std::f64::consts::PI / f64::from(segments);
    let r_in_chord = r_in * (0.5 * dtheta).cos();
    let pier_outer_x = r_out / (0.5 * dtheta).cos();

    let mut out = Vec::with_capacity(segments as usize + 2);
    if pier_height_m > 1e-4 {
        out.push(box_brush(
            format!("{id_prefix}_pier_right"),
            ArchBrushKind::ArchPier,
            material,
            [center[0] + r_in, spring_y - pier_height_m, z0],
            [center[0] + pier_outer_x, spring_y, z1],
        )?);
        out.push(box_brush(
            format!("{id_prefix}_pier_left"),
            ArchBrushKind::ArchPier,
            material,
            [center[0] - pier_outer_x, spring_y - pier_height_m, z0],
            [center[0] - r_in, spring_y, z1],
        )?);
    }

    for i in 0..segments {
        let t0 = f64::from(i) * dtheta;
        let t1 = f64::from(i + 1) * dtheta;
        let tm = 0.5 * (t0 + t1);
        let (s0, c0) = t0.sin_cos();
        let (s1, c1) = t1.sin_cos();
        let (sm, cm) = tm.sin_cos();

        let n_rad0 = [s0, -c0, 0.0];
        let d_rad0 = dot(n_rad0, center);
        let n_rad1 = [-s1, c1, 0.0];
        let d_rad1 = dot(n_rad1, center);
        let n_out = [cm, sm, 0.0];
        let d_out = dot(n_out, center) + r_out;
        let n_in = [-cm, -sm, 0.0];
        let d_in = dot(n_in, center) - r_in_chord;

        let planes = vec![
            HalfSpacePlane::new([0.0, 0.0, 1.0], z1, material)?,
            HalfSpacePlane::new([0.0, 0.0, -1.0], -z0, material)?,
            HalfSpacePlane::new(n_rad0, d_rad0, material)?,
            HalfSpacePlane::new(n_rad1, d_rad1, material)?,
            HalfSpacePlane::new(n_out, d_out, material)?,
            HalfSpacePlane::new(n_in, d_in, material)?,
        ];
        out.push(ArchBrush {
            id: format!("{id_prefix}_voussoir_{i}"),
            kind: ArchBrushKind::ArchVoussoir,
            material: material.into(),
            planes,
            flags: 0,
        });
    }

    Ok(out)
}

/// Serializes convex half-space brushes to a Quake/TrenchBroom-style `.map` worldspawn entity.
pub fn brushes_to_map_text(brushes: &[ArchBrush]) -> String {
    let mut out = String::from(
        "// Generated by manifold-bim-csg halfspace interchange\n{\n\"classname\" \"worldspawn\"\n",
    );
    for brush in brushes {
        let _ = writeln!(out, "// brush: {}", brush.id);
        out.push_str("{\n");
        for p in &brush.planes {
            let p0 = mul(p.normal, p.offset);
            let (u, v) = orthonormal_plane_basis(p.normal);
            let p1 = add(p0, u);
            let p2 = add(p0, v);
            let _ = writeln!(
                out,
                "( {:.6} {:.6} {:.6} ) ( {:.6} {:.6} {:.6} ) ( {:.6} {:.6} {:.6} ) {} 0 0 0 1 1",
                p0[0], p0[1], p0[2], p1[0], p1[1], p1[2], p2[0], p2[1], p2[2], p.material
            );
        }
        out.push_str("}\n");
    }
    out.push_str("}\n");
    out
}

/// Parses `.map` brush face triple-points back into normalized `ArchBrush` records.
pub fn parse_map_text(input: &str) -> Result<Vec<ArchBrush>, String> {
    let mut brushes = Vec::new();
    let mut depth = 0usize;
    let mut in_brush = false;
    let mut planes: Vec<HalfSpacePlane> = Vec::new();
    let mut brush_idx = 0usize;

    for raw_line in input.lines() {
        let line = raw_line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line == "{" {
            depth += 1;
            if depth == 2 {
                in_brush = true;
                planes.clear();
            }
            continue;
        }
        if line == "}" {
            if depth == 2 && in_brush {
                if planes.len() < 4 {
                    return Err(format!("Brush {brush_idx} in .map has fewer than 4 planes"));
                }
                let material = planes[0].material.clone();
                brushes.push(ArchBrush {
                    id: format!("map_brush_{brush_idx}"),
                    kind: ArchBrushKind::Generic,
                    material,
                    planes: std::mem::take(&mut planes),
                    flags: 0,
                });
                brush_idx += 1;
                in_brush = false;
            }
            depth = depth.saturating_sub(1);
            continue;
        }
        if !in_brush {
            continue;
        }
        if let Some((pts, mat)) = parse_map_face_line(line) {
            let n = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]));
            let d = {
                let len = dot(n, n).sqrt();
                if len <= 1e-12 {
                    return Err("Collinear .map face triple".into());
                }
                dot(mul(n, 1.0 / len), pts[0])
            };
            planes.push(HalfSpacePlane::new(n, d, mat)?);
        }
    }

    if brushes.is_empty() {
        return Err("No valid convex brushes found in .map text".into());
    }
    Ok(brushes)
}

fn parse_map_face_line(line: &str) -> Option<([P3; 3], String)> {
    let mut pts = [[0.0f64; 3]; 3];
    let mut rest = line;
    for slot in &mut pts {
        let open = rest.find('(')?;
        let close = rest[open + 1..].find(')')? + open + 1;
        let coords: Vec<f64> = rest[open + 1..close]
            .split_whitespace()
            .filter_map(|t| t.parse::<f64>().ok())
            .collect();
        if coords.len() != 3 {
            return None;
        }
        *slot = [coords[0], coords[1], coords[2]];
        rest = &rest[close + 1..];
    }
    let material = rest
        .split_whitespace()
        .next()
        .unwrap_or("default")
        .to_string();
    Some((pts, material))
}

/// Polygon mesh slice descriptor passed to [`brushes_to_usda_text`].
pub struct UsdaMeshPart<'a> {
    pub name: &'a str,
    pub material: &'a str,
    pub positions: &'a [[f64; 3]],
    pub face_vertex_counts: &'a [u32],
    pub face_vertex_indices: &'a [u32],
    pub normals: &'a [[f64; 3]],
    pub uvs: &'a [[f64; 2]],
}

/// Emits a valid UTF-8 `.usda` ASCII USD scene graph for the compiled architectural brushes.
pub fn brushes_to_usda_text(root_name: &str, parts: &[UsdaMeshPart<'_>]) -> String {
    let sanitize = |s: &str| -> String {
        let mut out: String = s
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if out.is_empty() || out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            out.insert(0, '_');
        }
        out
    };

    let root = sanitize(root_name);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "#usda 1.0\n(\n    defaultPrim = \"{root}\"\n    metersPerUnit = 1.0\n    upAxis = \"Y\"\n)\n\ndef Xform \"{root}\" {{"
    );

    for part in parts {
        let prim = sanitize(part.name);
        let _ = writeln!(out, "    def Mesh \"{prim}\" {{");
        let _ = write!(out, "        int[] faceVertexCounts = [");
        for (i, &c) in part.face_vertex_counts.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "{c}");
        }
        out.push_str("]\n");

        let _ = write!(out, "        int[] faceVertexIndices = [");
        for (i, &idx) in part.face_vertex_indices.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "{idx}");
        }
        out.push_str("]\n");

        let _ = write!(out, "        point3f[] points = [");
        for (i, p) in part.positions.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "({:.6}, {:.6}, {:.6})", p[0], p[1], p[2]);
        }
        out.push_str("]\n");

        if part.normals.len() == part.positions.len() {
            let _ = write!(out, "        normal3f[] normals = [");
            for (i, n) in part.normals.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "({:.6}, {:.6}, {:.6})", n[0], n[1], n[2]);
            }
            out.push_str("] (\n            interpolation = \"vertex\"\n        )\n");
        }

        if part.uvs.len() == part.positions.len() {
            let _ = write!(out, "        texCoord2f[] primvars:st = [");
            for (i, uv) in part.uvs.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "({:.6}, {:.6})", uv[0], uv[1]);
            }
            out.push_str("] (\n            interpolation = \"vertex\"\n        )\n");
        }

        let _ = writeln!(
            out,
            "        custom string qualiaMaterial = \"{}\"",
            part.material
        );
        out.push_str("    }\n");
    }
    out.push_str("}\n");
    out
}

fn orthonormal_plane_basis(n: P3) -> (P3, P3) {
    let ref_axis = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let raw_u = cross(ref_axis, n);
    let len = dot(raw_u, raw_u).sqrt();
    let u = mul(raw_u, 1.0 / len);
    let v = cross(n, u);
    (u, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn architectural_room_corridor_stair_ramp_and_arch_compose_cleanly() {
        let sealed_room = room_shell_brushes(
            "room",
            "concrete",
            [0.0, 0.0, 0.0],
            [4.0, 3.0, 4.0],
            0.2,
            &[],
        )
        .unwrap();
        assert_eq!(sealed_room.len(), 6);

        let gapped_room = room_shell_brushes(
            "leak",
            "brick",
            [0.0, 0.0, 0.0],
            [4.0, 3.0, 4.0],
            0.2,
            &[DoorwaySpec {
                wall: WallSide::East,
                offset_m: 1.6,
                width_m: 0.25,
                height_m: 2.6,
                sill_m: 0.0,
            }],
        )
        .unwrap();
        assert!(gapped_room.len() >= 7);

        let corridor = corridor_brushes(
            "hall",
            "plaster",
            [0.0, 0.0, 0.0],
            [5.0, 0.0, 3.0],
            1.6,
            2.6,
            0.2,
            false,
        )
        .unwrap();
        assert_eq!(corridor.len(), 4);

        let stairs = stairwell_brushes(
            "stair",
            "stone",
            [0.0, 0.0],
            0.0,
            1.2,
            0.28,
            10,
            0.18,
            0.0,
            1.0,
        )
        .unwrap();
        assert_eq!(stairs.len(), 12);

        let ramp =
            wedge_ramp_brush("ramp", "asphalt", [0.0, 0.0, 0.0], [4.0, 1.0, 2.0], 0).unwrap();
        assert_eq!(ramp.planes.len(), 6);

        let arch = arch_brushes(
            "portal",
            "limestone",
            [0.0, 2.0, 0.0],
            1.2,
            0.35,
            0.6,
            2.0,
            7,
        )
        .unwrap();
        assert_eq!(arch.len(), 9);
    }

    #[test]
    fn map_and_usda_text_interchange_roundtrips() {
        let ramp =
            wedge_ramp_brush("test_ramp", "concrete", [0.0, 0.0, 0.0], [3.0, 1.5, 2.0], 0).unwrap();
        let text = brushes_to_map_text(&[ramp]);
        let parsed = parse_map_text(&text).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].planes.len(), 6);
        assert_eq!(parsed[0].material, "concrete");

        let usda = brushes_to_usda_text(
            "ArchRoot",
            &[UsdaMeshPart {
                name: "floor_1",
                material: "stone",
                positions: &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]],
                face_vertex_counts: &[3],
                face_vertex_indices: &[0, 1, 2],
                normals: &[[0.0, 1.0, 0.0]; 3],
                uvs: &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
            }],
        );
        assert!(usda.contains("#usda 1.0"));
        assert!(usda.contains("def Mesh \"floor_1\""));
    }
}
