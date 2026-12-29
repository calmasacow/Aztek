//! Meshes from flat outlines: the letters of Create > Type and the shapes of an SVG file, which the interface reads as closed
//! loops of points. A loop inside another is a hole in it, and one inside that a shape again.

use std::sync::Arc;

use aztek_geo::Mesh;
use aztek_ops::{fail, ArgType, Args, CmdResult, Commands};
use glam::DVec2;
use serde_json::{json, Value};

use crate::deform::{f, Cmd};
use crate::graph::SelectMode;
use crate::mesh_nodes::MeshNode;
use crate::plug::{PlugRef, PlugValue};
use crate::session::Session;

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

/// The loops as shapes: the outer one of each, counterclockwise, then its holes, clockwise. As indices into `loops`,
/// which are turned round where they need it.
fn shapes(loops: &mut [Vec<DVec2>]) -> Vec<Vec<usize>> {
    let n = loops.len();
    let holds = |i: usize, j: usize| -> bool { i != j && area(&loops[i]).abs() > area(&loops[j]).abs() && inside(loops[j][0], &loops[i]) };
    let parents: Vec<Vec<usize>> = (0..n).map(|j| (0..n).filter(|&i| holds(i, j)).collect()).collect();
    let mut out: Vec<Vec<usize>> = (0..n).filter(|&j| parents[j].len() % 2 == 0).map(|j| vec![j]).collect();
    for s in &mut out {
        let depth = parents[s[0]].len();
        let outer = s[0];
        s.extend((0..n).filter(|&j| parents[j].len() == depth + 1 && parents[j].contains(&outer)));
    }
    for (j, l) in loops.iter_mut().enumerate() {
        if (area(l) > 0.0) != (parents[j].len() % 2 == 0) {
            l.reverse();
        }
    }
    out
}

fn crosses(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> bool {
    let side = |p: DVec2, q: DVec2, r: DVec2| (q - p).perp_dot(r - p);
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// One outline with its holes joined into it by cuts: indices into the points, some of them twice.
fn joined(shape: &[usize], loops: &[Vec<DVec2>], starts: &[usize], points: &[DVec2]) -> Vec<usize> {
    let ring = |l: usize| -> Vec<usize> { (0..loops[l].len()).map(|k| starts[l] + k).collect() };
    let mut out = ring(shape[0]);
    let mut holes: Vec<Vec<usize>> = shape[1..].iter().map(|&h| ring(h)).collect();
    // From the right, so each cut can't meet a hole not joined yet on its way.
    let right = |h: &Vec<usize>| h.iter().map(|&i| points[i].x).fold(f64::MIN, f64::max);
    holes.sort_by(|a, b| right(b).total_cmp(&right(a)));
    for (at, hole) in holes.iter().enumerate() {
        let from = (0..hole.len()).max_by(|&a, &b| points[hole[a]].x.total_cmp(&points[hole[b]].x)).unwrap();
        let p = points[hole[from]];
        let clear = |to: usize| -> bool {
            let q = points[out[to]];
            let free = |r: &[usize]| (0..r.len()).all(|i| !crosses(p, q, points[r[i]], points[r[(i + 1) % r.len()]]));
            if !free(&out) || !holes[at..].iter().all(|h| free(h)) {
                return false;
            }
            // The cut leaves the outline's corner on its inner side: a point already on a cut has two.
            let (a, b) = (points[out[(to + out.len() - 1) % out.len()]], points[out[(to + 1) % out.len()]]);
            let (into, away, cut) = (q - a, b - q, p - q);
            if into.perp_dot(away) >= 0.0 {
                into.perp_dot(cut) >= 0.0 && away.perp_dot(cut) >= 0.0
            } else {
                into.perp_dot(cut) > 0.0 || away.perp_dot(cut) > 0.0
            }
        };
        let mut near: Vec<usize> = (0..out.len()).collect();
        near.sort_by(|&a, &b| points[out[a]].distance_squared(p).total_cmp(&points[out[b]].distance_squared(p)));
        let to = near.iter().copied().find(|&i| clear(i)).unwrap_or(near[0]);
        let mut cut: Vec<usize> = out[..=to].to_vec();
        cut.extend((0..=hole.len()).map(|k| hole[(from + k) % hole.len()]));
        cut.extend_from_slice(&out[to..]);
        out = cut;
    }
    out
}

/// The triangles of a counterclockwise outline, by cutting off its corners.
fn triangles(mut ring: Vec<usize>, points: &[DVec2]) -> Vec<[usize; 3]> {
    let mut out = Vec::with_capacity(ring.len());
    while ring.len() > 3 {
        let n = ring.len();
        let corner = |i: usize| [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
        let turn = |t: [usize; 3]| (points[t[1]] - points[t[0]]).perp_dot(points[t[2]] - points[t[1]]);
        let is_ear = |i: usize| -> bool {
            let t = corner(i);
            if turn(t) <= 1e-14 {
                return false;
            }
            let [a, b, c] = t.map(|k| points[k]);
            !ring.iter().any(|&k| {
                let p = points[k];
                p != a && p != b && p != c && (b - a).perp_dot(p - a) >= 0.0 && (c - b).perp_dot(p - b) >= 0.0 && (a - c).perp_dot(p - c) >= 0.0
            })
        };
        // The ear with the shortest cut, for even triangles; a flat corner goes with no triangle.
        if let Some(i) = (0..n).find(|&i| turn(corner(i)).abs() <= 1e-14) {
            ring.remove(i);
            continue;
        }
        let cut = |i: usize| { let t = corner(i); points[t[0]].distance_squared(points[t[2]]) };
        let Some(i) = (0..n).filter(|&i| is_ear(i)).min_by(|&a, &b| cut(a).total_cmp(&cut(b))) else { break };
        out.push(corner(i));
        ring.remove(i);
    }
    if ring.len() == 3 {
        out.push([ring[0], ring[1], ring[2]]);
    }
    out
}

/// The outlines as a mesh on the XY plane facing +Z, or with a depth a solid from Z 0 to it.
pub fn outline_mesh(mut loops: Vec<Vec<DVec2>>, depth: f64) -> Mesh {
    for l in &mut loops {
        l.dedup_by(|a, b| a.distance_squared(*b) < 1e-16);
        while l.len() > 1 && l[0].distance_squared(l[l.len() - 1]) < 1e-16 {
            l.pop();
        }
    }
    loops.retain(|l| l.len() > 2 && area(l).abs() > 1e-12);
    let shapes = shapes(&mut loops);
    let points: Vec<DVec2> = loops.iter().flatten().copied().collect();
    let starts: Vec<usize> = loops.iter().scan(0, |at, l| { let s = *at; *at += l.len(); Some(s) }).collect();
    let (lo, hi) = points.iter().fold((DVec2::MAX, DVec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let size = (hi - lo).max_element().max(1e-12);
    let uv = |p: DVec2| -> [f32; 2] { ((p - lo) / size).as_vec2().to_array() };
    let mut m = Mesh::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let solid = depth.abs() > 1e-12;
    let (back, front) = (depth.min(0.0), depth.max(0.0));
    for p in &points {
        m.add_point(p.extend(front));
    }
    if solid {
        for p in &points {
            m.add_point(p.extend(back));
        }
    }
    let n = points.len();
    for s in &shapes {
        for t in triangles(joined(s, &loops, &starts, &points), &points) {
            m.add_face(&t.map(|i| i as u32));
            uvs.extend(t.map(|i| uv(points[i])));
            if solid {
                let r = [t[2], t[1], t[0]];
                m.add_face(&r.map(|i| (i + n) as u32));
                uvs.extend(r.map(|i| uv(points[i])));
            }
        }
    }
    if solid {
        for (l, &s) in loops.iter().zip(&starts) {
            let mut along = 0.0;
            for k in 0..l.len() {
                let (a, b) = (s + k, s + (k + 1) % l.len());
                let next = along + points[a].distance(points[b]) / size;
                m.add_face(&[(a + n) as u32, (b + n) as u32, b as u32, a as u32]);
                let v = (depth.abs() / size) as f32;
                uvs.extend([[along as f32, -v], [next as f32, -v], [next as f32, 0.0], [along as f32, 0.0]]);
                along = next;
            }
        }
    }
    for (dst, src) in m.corner_attrs_mut().get_or_add::<[f32; 2]>(&aztek_geo::attribute::names::uv(0)).iter_mut().zip(&uvs) {
        *dst = *src;
    }
    // The rims and corners stay sharp, the curves around the sides smooth.
    aztek_geo::normals::set_hard_edges_by_angle(&mut m, 30.0, &[]);
    m
}

fn create(s: &mut Session, a: &Args) -> CmdResult {
    let mut loops: Vec<Vec<DVec2>> = Vec::new();
    for l in a.get("loops").and_then(Value::as_array).into_iter().flatten() {
        let nums: Vec<f64> = l.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
        loops.push(nums.chunks_exact(2).map(|c| DVec2::new(c[0], c[1])).collect());
    }
    let mesh = outline_mesh(loops, a.float("depth", 0.0));
    if mesh.face_capacity() == 0 {
        fail!("polyOutline: give -loops with at least three points that enclose something");
    }
    let g = &mut s.graph;
    g.open_chunk("Create Outline Mesh");
    let r = (|| -> CmdResult {
        let (xf, n) = crate::mesh_nodes::create_mesh_node(g, &a.string("name", "outline1"))?;
        g.set_value(PlugRef::new(n, MeshNode::IN_MESH as i32), PlugValue::Mesh(Some(Arc::new(mesh))))?;
        g.select(&[xf], SelectMode::Replace);
        Ok(json!([g.path(xf), g.path(n)]))
    })();
    g.close_chunk();
    r
}

pub fn register(c: &mut Commands<Session>) {
    c.register(
        Cmd::new("polyOutline", "A mesh from closed outlines on the XY plane, a loop inside another being a hole in it: how Create > Type and Create > SVG make theirs. Returns [transform, shape].", create)
            .flag(f("loops", "lp", ArgType::List, "The outlines: a list of x, y, x, y... for each."))
            .flag(f("depth", "d", ArgType::Float, "How deep to extrude them along Z; 0 for a flat mesh."))
            .flag(f("name", "n", ArgType::String, "The mesh's name.")),
    );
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
