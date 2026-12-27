// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Mapbox Vector Tile (MVT 2.1) geometry command encoding/decoding, shoelace winding-order
//! exterior/interior ring classification, and layer extent scaling.

use crate::geometry::{Geometry, Point2D, Polygon2D};

use super::{DEFAULT_MVT_EXTENT, MvtGeomType, decode_zigzag, encode_zigzag};

/// Computes the signed shoelace area of a 2D polygon ring.
///
/// Under MVT 2.1 screen coordinates (Y-down), positive signed area indicates an exterior ring
/// (clockwise) and negative signed area indicates an interior hole ring (counter-clockwise).
pub fn shoelace_signed_area(ring: &[Point2D]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let closed = ring.first() == ring.last();
    let count = if closed { ring.len() - 1 } else { ring.len() };
    for i in 0..count {
        let a = ring[i];
        let b = ring[(i + 1) % count];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum
}

#[inline]
fn command_integer(id: u32, count: usize) -> Result<u32, String> {
    let c = u32::try_from(count).map_err(|_| "MVT command count exceeds u32".to_string())?;
    if c == 0 || c > 0x1FFF_FFFF {
        return Err(format!("Invalid MVT command count {c}"));
    }
    Ok((id & 0x07) | (c << 3))
}

fn close_ring(ring: &mut Vec<Point2D>) {
    if let Some(&first) = ring.first() {
        if ring.last() != Some(&first) {
            ring.push(first);
        }
    }
}

fn classify_polygon_rings(rings: Vec<Vec<Point2D>>) -> Option<Geometry> {
    let mut polygons: Vec<Polygon2D> = Vec::new();
    for ring in rings {
        if ring.len() < 4 {
            continue;
        }
        let area = shoelace_signed_area(&ring);
        if area > 0.0 || polygons.is_empty() {
            polygons.push(Polygon2D::new(ring, Vec::new()));
        } else if let Some(last) = polygons.last_mut() {
            last.interiors.push(ring);
        }
    }
    match polygons.len() {
        0 => None,
        1 => Some(Geometry::Polygon(polygons.remove(0))),
        _ => Some(Geometry::MultiPolygon(polygons)),
    }
}

fn decode_mvt_geometry_internal(
    geom_type: MvtGeomType,
    commands: &[u32],
    inv_extent: f64,
) -> Option<Geometry> {
    let mut cursor_x = 0i32;
    let mut cursor_y = 0i32;
    let mut idx = 0usize;

    match geom_type {
        MvtGeomType::Point => {
            let mut points = Vec::new();
            while idx < commands.len() {
                let cmd_int = commands[idx];
                idx += 1;
                let cmd = cmd_int & 0x07;
                let count = (cmd_int >> 3) as usize;
                if cmd == 1 {
                    for _ in 0..count {
                        if idx + 1 >= commands.len() {
                            break;
                        }
                        cursor_x = cursor_x.saturating_add(decode_zigzag(commands[idx]));
                        cursor_y = cursor_y.saturating_add(decode_zigzag(commands[idx + 1]));
                        idx += 2;
                        points.push(Point2D::new(
                            cursor_x as f64 * inv_extent,
                            cursor_y as f64 * inv_extent,
                        ));
                    }
                }
            }
            match points.len() {
                0 => None,
                1 => Some(Geometry::Point(points[0])),
                _ => Some(Geometry::MultiPoint(points)),
            }
        }
        MvtGeomType::LineString => {
            let mut lines = Vec::new();
            let mut current = Vec::new();
            while idx < commands.len() {
                let cmd_int = commands[idx];
                idx += 1;
                let cmd = cmd_int & 0x07;
                let count = (cmd_int >> 3) as usize;
                match cmd {
                    1 => {
                        if current.len() >= 2 {
                            lines.push(std::mem::take(&mut current));
                        } else {
                            current.clear();
                        }
                        for _ in 0..count {
                            if idx + 1 >= commands.len() {
                                break;
                            }
                            cursor_x = cursor_x.saturating_add(decode_zigzag(commands[idx]));
                            cursor_y = cursor_y.saturating_add(decode_zigzag(commands[idx + 1]));
                            idx += 2;
                            current.push(Point2D::new(
                                cursor_x as f64 * inv_extent,
                                cursor_y as f64 * inv_extent,
                            ));
                        }
                    }
                    2 => {
                        for _ in 0..count {
                            if idx + 1 >= commands.len() {
                                break;
                            }
                            cursor_x = cursor_x.saturating_add(decode_zigzag(commands[idx]));
                            cursor_y = cursor_y.saturating_add(decode_zigzag(commands[idx + 1]));
                            idx += 2;
                            current.push(Point2D::new(
                                cursor_x as f64 * inv_extent,
                                cursor_y as f64 * inv_extent,
                            ));
                        }
                    }
                    _ => {}
                }
            }
            if current.len() >= 2 {
                lines.push(current);
            }
            match lines.len() {
                0 => None,
                1 => Some(Geometry::LineString(lines.remove(0))),
                _ => Some(Geometry::MultiLineString(lines)),
            }
        }
        MvtGeomType::Polygon => {
            let mut rings = Vec::new();
            let mut current = Vec::new();
            while idx < commands.len() {
                let cmd_int = commands[idx];
                idx += 1;
                let cmd = cmd_int & 0x07;
                let count = (cmd_int >> 3) as usize;
                match cmd {
                    1 => {
                        if current.len() >= 3 {
                            close_ring(&mut current);
                            rings.push(std::mem::take(&mut current));
                        } else {
                            current.clear();
                        }
                        for _ in 0..count {
                            if idx + 1 >= commands.len() {
                                break;
                            }
                            cursor_x = cursor_x.saturating_add(decode_zigzag(commands[idx]));
                            cursor_y = cursor_y.saturating_add(decode_zigzag(commands[idx + 1]));
                            idx += 2;
                            current.push(Point2D::new(
                                cursor_x as f64 * inv_extent,
                                cursor_y as f64 * inv_extent,
                            ));
                        }
                    }
                    2 => {
                        for _ in 0..count {
                            if idx + 1 >= commands.len() {
                                break;
                            }
                            cursor_x = cursor_x.saturating_add(decode_zigzag(commands[idx]));
                            cursor_y = cursor_y.saturating_add(decode_zigzag(commands[idx + 1]));
                            idx += 2;
                            current.push(Point2D::new(
                                cursor_x as f64 * inv_extent,
                                cursor_y as f64 * inv_extent,
                            ));
                        }
                    }
                    7 => {
                        if !current.is_empty() {
                            close_ring(&mut current);
                            if current.len() >= 4 {
                                rings.push(std::mem::take(&mut current));
                            } else {
                                current.clear();
                            }
                        }
                    }
                    _ => {}
                }
            }
            if current.len() >= 3 {
                close_ring(&mut current);
                rings.push(current);
            }
            classify_polygon_rings(rings)
        }
        MvtGeomType::Unknown => None,
    }
}

/// Decodes an MVT command integer sequence into raw integer tile-grid [`Geometry`].
pub fn decode_mvt_geometry(geom_type: MvtGeomType, commands: &[u32]) -> Option<Geometry> {
    decode_mvt_geometry_internal(geom_type, commands, 1.0)
}

/// Decodes an MVT command integer sequence and normalizes coordinates by `1.0 / extent`.
pub fn decode_mvt_geometry_scaled(
    geom_type: MvtGeomType,
    commands: &[u32],
    extent: u32,
) -> Option<Geometry> {
    let eff = if extent == 0 {
        DEFAULT_MVT_EXTENT
    } else {
        extent
    };
    decode_mvt_geometry_internal(geom_type, commands, 1.0 / f64::from(eff))
}

fn encode_point_delta(pt: Point2D, scale: f64, cx: &mut i32, cy: &mut i32, out: &mut Vec<u32>) {
    let x = (pt.x * scale).round() as i32;
    let y = (pt.y * scale).round() as i32;
    let dx = x - *cx;
    let dy = y - *cy;
    *cx = x;
    *cy = y;
    out.push(encode_zigzag(dx));
    out.push(encode_zigzag(dy));
}

fn encode_ring_oriented(
    ring: &[Point2D],
    want_positive_area: bool,
    scale: f64,
    cx: &mut i32,
    cy: &mut i32,
    out: &mut Vec<u32>,
) -> Result<(), String> {
    if ring.len() < 3 {
        return Err("MVT polygon ring requires at least 3 vertices".into());
    }
    let mut pts = ring.to_vec();
    if pts.len() >= 2 && pts.first() == pts.last() {
        pts.pop();
    }
    if pts.len() < 3 {
        return Err("MVT polygon ring requires at least 3 distinct vertices".into());
    }
    let area = shoelace_signed_area(&pts);
    if (want_positive_area && area < 0.0) || (!want_positive_area && area > 0.0) {
        pts.reverse();
    }
    out.push(command_integer(1, 1)?);
    encode_point_delta(pts[0], scale, cx, cy, out);
    out.push(command_integer(2, pts.len() - 1)?);
    for &pt in &pts[1..] {
        encode_point_delta(pt, scale, cx, cy, out);
    }
    out.push(command_integer(7, 1)?);
    Ok(())
}

fn encode_mvt_geometry_internal(geom: &Geometry, scale: f64) -> Result<(MvtGeomType, Vec<u32>), String> {
    let mut cx = 0i32;
    let mut cy = 0i32;
    let mut out = Vec::new();

    match geom {
        Geometry::Point(p) => {
            out.push(command_integer(1, 1)?);
            encode_point_delta(*p, scale, &mut cx, &mut cy, &mut out);
            Ok((MvtGeomType::Point, out))
        }
        Geometry::PointZ(p) => {
            out.push(command_integer(1, 1)?);
            encode_point_delta(p.to_2d(), scale, &mut cx, &mut cy, &mut out);
            Ok((MvtGeomType::Point, out))
        }
        Geometry::MultiPoint(pts) => {
            if pts.is_empty() {
                return Err("Cannot encode empty MultiPoint in MVT".into());
            }
            out.push(command_integer(1, pts.len())?);
            for &p in pts {
                encode_point_delta(p, scale, &mut cx, &mut cy, &mut out);
            }
            Ok((MvtGeomType::Point, out))
        }
        Geometry::LineString(line) => {
            if line.len() < 2 {
                return Err("MVT LineString requires at least 2 vertices".into());
            }
            out.push(command_integer(1, 1)?);
            encode_point_delta(line[0], scale, &mut cx, &mut cy, &mut out);
            out.push(command_integer(2, line.len() - 1)?);
            for &p in &line[1..] {
                encode_point_delta(p, scale, &mut cx, &mut cy, &mut out);
            }
            Ok((MvtGeomType::LineString, out))
        }
        Geometry::LineStringZ(line) => {
            if line.len() < 2 {
                return Err("MVT LineStringZ requires at least 2 vertices".into());
            }
            out.push(command_integer(1, 1)?);
            encode_point_delta(line[0].to_2d(), scale, &mut cx, &mut cy, &mut out);
            out.push(command_integer(2, line.len() - 1)?);
            for &p in &line[1..] {
                encode_point_delta(p.to_2d(), scale, &mut cx, &mut cy, &mut out);
            }
            Ok((MvtGeomType::LineString, out))
        }
        Geometry::MultiLineString(lines) => {
            if lines.is_empty() {
                return Err("Cannot encode empty MultiLineString in MVT".into());
            }
            for line in lines {
                if line.len() < 2 {
                    return Err("MVT MultiLineString part requires at least 2 vertices".into());
                }
                out.push(command_integer(1, 1)?);
                encode_point_delta(line[0], scale, &mut cx, &mut cy, &mut out);
                out.push(command_integer(2, line.len() - 1)?);
                for &p in &line[1..] {
                    encode_point_delta(p, scale, &mut cx, &mut cy, &mut out);
                }
            }
            Ok((MvtGeomType::LineString, out))
        }
        Geometry::Polygon(poly) => {
            encode_ring_oriented(&poly.exterior, true, scale, &mut cx, &mut cy, &mut out)?;
            for hole in &poly.interiors {
                encode_ring_oriented(hole, false, scale, &mut cx, &mut cy, &mut out)?;
            }
            Ok((MvtGeomType::Polygon, out))
        }
        Geometry::MultiPolygon(polys) => {
            if polys.is_empty() {
                return Err("Cannot encode empty MultiPolygon in MVT".into());
            }
            for poly in polys {
                encode_ring_oriented(&poly.exterior, true, scale, &mut cx, &mut cy, &mut out)?;
                for hole in &poly.interiors {
                    encode_ring_oriented(hole, false, scale, &mut cx, &mut cy, &mut out)?;
                }
            }
            Ok((MvtGeomType::Polygon, out))
        }
        Geometry::GeometryCollection(_) => {
            Err("MVT does not support nested GeometryCollection".into())
        }
    }
}

/// Encodes a tile-grid [`Geometry`] directly into MVT command integers (`scale = 1.0`).
pub fn encode_mvt_geometry(geom: &Geometry) -> Result<(MvtGeomType, Vec<u32>), String> {
    encode_mvt_geometry_internal(geom, 1.0)
}

/// Encodes a normalized `[0.0, 1.0]` [`Geometry`] into MVT command integers scaled by `extent`.
pub fn encode_mvt_geometry_scaled(
    geom: &Geometry,
    extent: u32,
) -> Result<(MvtGeomType, Vec<u32>), String> {
    let eff = if extent == 0 {
        DEFAULT_MVT_EXTENT
    } else {
        extent
    };
    encode_mvt_geometry_internal(geom, f64::from(eff))
}
