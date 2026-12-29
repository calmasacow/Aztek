//! Meshes from flat outlines: the letters of Create > Type and the shapes of an SVG file, read as closed loops
//! of points. A loop inside another is a hole in it, and one inside that a shape again.

use aztek_geo::Mesh;
use glam::DVec2;
use manifold_rust::linalg::Vec2;
use manifold_rust::polygon::triangulate_idx;
use manifold_rust::types::{PolyVert, PolygonsIdx};

fn area(l: &[DVec2]) -> f64 {
    (0..l.len()).map(|i| l[i].perp_dot(l[(i + 1) % l.len()])).sum::<f64>() * 0.5
}

fn inside(p: DVec2, l: &[DVec2]) -> bool {
    let mut odd = false;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

/// The loops turned so that what is outside runs counterclockwise and the holes in it clockwise.
fn turn(loops: &mut [Vec<DVec2>]) {
    let n = loops.len();
    let holds = |i: usize, j: usize| -> bool { i != j && area(&loops[i]).abs() > area(&loops[j]).abs() && inside(loops[j][0], &loops[i]) };
    let hole: Vec<bool> = (0..n).map(|j| (0..n).filter(|&i| holds(i, j)).count() % 2 == 1).collect();
    for (l, hole) in loops.iter_mut().zip(hole) {
        if (area(l) > 0.0) == hole {
            l.reverse();
        }
    }
}

/// The outlines as a mesh on the XY plane facing +Z, or with a depth a solid from Z 0 to it.
pub fn outline_mesh(loops: Vec<Vec<DVec2>>, depth: f64) -> Mesh {
    let flat = flat_mesh(loops);
    if depth.abs() > 1e-12 { extrude_mesh(&flat, depth, 1) } else { flat }
}

/// The outlines filled in, on the XY plane facing +Z.
pub fn flat_mesh(mut loops: Vec<Vec<DVec2>>) -> Mesh {
    for l in &mut loops {
        l.dedup_by(|a, b| a.distance_squared(*b) < 1e-16);
        while l.len() > 1 && l[0].distance_squared(l[l.len() - 1]) < 1e-16 {
            l.pop();
        }
    }
    loops.retain(|l| l.len() > 2 && area(l).abs() > 1e-12);
    turn(&mut loops);
    let points: Vec<DVec2> = loops.iter().flatten().copied().collect();
    let (lo, hi) = points.iter().fold((DVec2::MAX, DVec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let size = (hi - lo).max_element().max(1e-12);
    let mut m = Mesh::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for p in &points {
        m.add_point(p.extend(0.0));
    }
    let mut idx = 0..;
    let rings: PolygonsIdx = loops.iter().map(|l| l.iter().map(|p| PolyVert { pos: Vec2::new(p.x, p.y), idx: idx.next().unwrap() }).collect()).collect();
    for t in triangulate_idx(&rings, -1.0, true) {
        let t = [t.x, t.y, t.z].map(|i| i as usize);
        m.add_face(&t.map(|i| i as u32));
        uvs.extend(t.map(|i| ((points[i] - lo) / size).as_vec2().to_array()));
    }
    finish(m, &uvs)
}

/// UVs in the order the corners were made. The rims and corners stay sharp, the curves around the sides smooth.
fn finish(mut m: Mesh, uvs: &[[f32; 2]]) -> Mesh {
    for (dst, src) in m.corner_attrs_mut().get_or_add::<[f32; 2]>(&aztek_geo::attribute::names::uv(0)).iter_mut().zip(uvs) {
        *dst = *src;
    }
    aztek_geo::normals::set_hard_edges_by_angle(&mut m, 30.0, &[]);
    m
}

/// A flat mesh facing +Z made a solid reaching `depth` along Z, its sides in `divisions` rows.
pub fn extrude_mesh(flat: &Mesh, depth: f64, divisions: usize) -> Mesh {
    let rows = divisions.max(1);
    let points = flat.positions();
    let n = points.len();
    let (lo, hi) = points.iter().fold((DVec2::MAX, DVec2::MIN), |(a, b), p| (a.min(p.truncate()), b.max(p.truncate())));
    let size = (hi - lo).max_element().max(1e-12);
    let mut m = Mesh::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    // Row 0 is the front, the last the back.
    let (back, front) = (depth.min(0.0), depth.max(0.0));
    for r in 0..=rows {
        for p in points {
            m.add_point(*p + glam::DVec3::Z * (front + (back - front) * r as f64 / rows as f64));
        }
    }
    let uv_name = aztek_geo::attribute::names::uv(0);
    let layer = flat.corner_attrs().get::<[f32; 2]>(&uv_name);
    let faces: Vec<Vec<usize>> = (0..flat.num_faces()).map(|f| flat.face_points(f).iter().map(|&p| p as usize).collect()).collect();
    let mut sides = std::collections::BTreeMap::new();
    for (f, ring) in faces.iter().enumerate() {
        let mut c = flat.face_corner(f as u32);
        let mut uv = Vec::new();
        for (k, &p) in ring.iter().enumerate() {
            uv.push(layer.get(c as usize).copied().unwrap_or([0.0; 2]));
            c = flat.corner_next(c);
            sides.insert((p, ring[(k + 1) % ring.len()]), ());
        }
        m.add_face(&ring.iter().map(|&i| i as u32).collect::<Vec<_>>());
        uvs.extend(&uv);
        m.add_face(&ring.iter().rev().map(|&i| (i + n * rows) as u32).collect::<Vec<_>>());
        uvs.extend(uv.iter().rev());
    }
    // An edge with a face on one side only is an outline's.
    let mut next: std::collections::BTreeMap<usize, usize> = sides.keys().filter(|(a, b)| !sides.contains_key(&(*b, *a))).copied().collect();
    while let Some((&start, _)) = next.iter().next() {
        let (mut a, mut along) = (start, 0.0);
        while let Some(b) = next.remove(&a) {
            let to = along + points[a].distance(points[b]) / size;
            for r in 0..rows {
                let v = |r: usize| -(depth.abs() / size * r as f64 / rows as f64) as f32;
                m.add_face(&[a + n * (r + 1), b + n * (r + 1), b + n * r, a + n * r].map(|i| i as u32));
                uvs.extend([[along as f32, v(r + 1)], [to as f32, v(r + 1)], [to as f32, v(r)], [along as f32, v(r)]]);
            }
            (a, along) = (b, to);
        }
    }
    finish(m, &uvs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    fn square(x: f64, y: f64, w: f64) -> Vec<DVec2> {
        vec![DVec2::new(x, y), DVec2::new(x + w, y), DVec2::new(x + w, y + w), DVec2::new(x, y + w)]
    }

    fn face_area(m: &Mesh, facing: f64) -> f64 {
        (0..m.face_capacity())
            .map(|k| {
                let p: Vec<DVec3> = m.face_corners(k).into_iter().map(|c| m.position(m.corner_point(c))).collect();
                (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0]).z * 0.5).sum::<f64>()
            })
            .filter(|a| a * facing > 0.0)
            .sum()
    }

    #[test]
    fn holes_and_islands() {
        // A frame with two holes, one of them with an island in it, given in any direction.
        let mut hole = square(1.0, 1.0, 3.0);
        hole.reverse();
        let m = outline_mesh(vec![square(0.0, 0.0, 10.0), hole, square(6.0, 6.0, 2.0), square(2.0, 2.0, 1.0)], 0.0);
        assert!((face_area(&m, 1.0) - (100.0 - 9.0 - 4.0 + 1.0)).abs() < 1e-9);
        assert_eq!(face_area(&m, -1.0), 0.0);
    }

    #[test]
    fn a_solid_is_closed() {
        let m = outline_mesh(vec![square(0.0, 0.0, 4.0), square(1.0, 1.0, 1.0)], 0.5);
        assert!((face_area(&m, 1.0) - 15.0).abs() < 1e-9 && (face_area(&m, -1.0) + 15.0).abs() < 1e-9);
        // The volume by the divergence theorem, positive when every face looks out.
        let v: f64 = (0..m.face_capacity())
            .map(|k| {
                let p: Vec<DVec3> = m.face_corners(k).into_iter().map(|c| m.position(m.corner_point(c))).collect();
                (1..p.len() - 1).map(|i| p[0].dot(p[i].cross(p[i + 1])) / 6.0).sum::<f64>()
            })
            .sum();
        assert!((v - 7.5).abs() < 1e-9, "{v}");
    }

    #[test]
    fn a_curved_letter_shape() {
        // A ring of 40 points with a ring of 40 in it, as an O.
        let ring = |r: f64| -> Vec<DVec2> { (0..40).map(|k| DVec2::from_angle(k as f64 * std::f64::consts::TAU / 40.0) * r).collect() };
        let m = outline_mesh(vec![ring(2.0), ring(1.0)], 0.0);
        let want = area(&ring(2.0)) - area(&ring(1.0));
        assert!((face_area(&m, 1.0) - want).abs() < 1e-9 && face_area(&m, -1.0) == 0.0);
    }
}
