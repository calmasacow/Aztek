//! Makes the base meshes in examples/base_meshes: quad meshes to start sculpting from, each worked out here from rounded
//! limbs and ellipsoids blended together. A picture of each goes beside it, for the Content Browser.
//!
//!     cargo run --release -p aztek_scene --example base_meshes -- examples/base_meshes [name]

use std::collections::HashMap;

use aztek_geo::mesh::Mesh;
use aztek_scene::Session;
use glam::{DMat3, DVec3};
use rayon::prelude::*;
use serde_json::{json, Value};

fn v(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}

enum Form {
    /// A limb between two balls.
    Limb(DVec3, DVec3, f64, f64),
    /// A tube through points, curving from one to the next.
    Tube(Vec<(DVec3, f64)>),
    /// An ellipsoid: its middle, its half sizes, its axes.
    Ball(DVec3, DVec3, DMat3),
}

struct Part {
    form: Form,
    /// How softly it runs into what came before.
    blend: f64,
    /// Taken away rather than added.
    cut: bool,
    /// Only where it is made, not on the other side too.
    once: bool,
}

struct Shape {
    name: &'static str,
    parts: Vec<Part>,
    cell: f64,
    /// The way it is looked at in its picture, about Y.
    turn: f64,
}

impl Shape {
    fn new(name: &'static str, cell: f64, turn: f64) -> Shape {
        Shape { name, parts: Vec::new(), cell, turn }
    }
    fn limb(&mut self, a: DVec3, b: DVec3, ra: f64, rb: f64, blend: f64) -> &mut Self {
        self.parts.push(Part { form: Form::Limb(a, b, ra, rb), blend, cut: false, once: false });
        self
    }
    /// A tube through points, each with its radius.
    fn run(&mut self, p: &[(DVec3, f64)], blend: f64) -> &mut Self {
        let mut fine = Vec::new();
        for i in 0..p.len() - 1 {
            let (b, c) = (p[i], p[i + 1]);
            let (a, d) = (p[i.saturating_sub(1)], p[(i + 2).min(p.len() - 1)]);
            for k in 0..24 {
                let t = k as f64 / 24.0;
                let w = [-0.5 * t + t * t - 0.5 * t * t * t, 1.0 - 2.5 * t * t + 1.5 * t * t * t, 0.5 * t + 2.0 * t * t - 1.5 * t * t * t, -0.5 * t * t + 0.5 * t * t * t];
                fine.push((a.0 * w[0] + b.0 * w[1] + c.0 * w[2] + d.0 * w[3], a.1 * w[0] + b.1 * w[1] + c.1 * w[2] + d.1 * w[3]));
            }
        }
        fine.push(*p.last().unwrap());
        self.parts.push(Part { form: Form::Tube(fine), blend, cut: false, once: false });
        self
    }
    fn ball(&mut self, at: DVec3, r: DVec3, blend: f64) -> &mut Self {
        self.turned(at, r, DVec3::ZERO, blend)
    }
    fn turned(&mut self, at: DVec3, r: DVec3, degrees: DVec3, blend: f64) -> &mut Self {
        let d = degrees * std::f64::consts::PI / 180.0;
        let m = DMat3::from_rotation_z(d.z) * DMat3::from_rotation_y(d.y) * DMat3::from_rotation_x(d.x);
        self.parts.push(Part { form: Form::Ball(at, r, m), blend, cut: false, once: false });
        self
    }
    /// The last part takes away.
    fn cut(&mut self) -> &mut Self {
        self.parts.last_mut().unwrap().cut = true;
        self
    }

    fn part(f: &Form, p: DVec3) -> f64 {
        match f {
            Form::Limb(a, b, ra, rb) => limb(p, *a, *b, *ra, *rb),
            Form::Tube(q) => q.windows(2).map(|w| limb(p, w[0].0, w[1].0, w[0].1, w[1].1)).fold(f64::MAX, f64::min),
            Form::Ball(c, r, m) => {
                let q = m.transpose() * (p - *c);
                let (k0, k1) = ((q / *r).length(), (q / (*r * *r)).length());
                if k1 < 1e-12 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
            }
        }
    }

    fn at(&self, p: DVec3) -> f64 {
        let m = v(p.x.abs(), p.y, p.z);
        let mut d = f64::MAX;
        for x in &self.parts {
            let mut e = Self::part(&x.form, if x.once { p } else { m });
            if !x.once && !x.cut {
                // Across the middle, so the two sides blend there as well.
                let other = Self::part(&x.form, v(-m.x, m.y, m.z));
                e = soft_min(e, other, x.blend * 0.5);
            }
            d = if x.cut { -soft_min(-d, e, x.blend) } else if d == f64::MAX { e } else { soft_min(d, e, x.blend) };
        }
        d
    }

    fn slope(&self, p: DVec3) -> DVec3 {
        let e = 1e-3;
        v(self.at(p + DVec3::X * e) - self.at(p - DVec3::X * e), self.at(p + DVec3::Y * e) - self.at(p - DVec3::Y * e), self.at(p + DVec3::Z * e) - self.at(p - DVec3::Z * e)) / (2.0 * e)
    }

    fn onto(&self, mut p: DVec3) -> DVec3 {
        for _ in 0..4 {
            let g = self.slope(p);
            let l = g.length_squared();
            if l < 1e-9 {
                break;
            }
            p -= (g * (self.at(p) / l)).clamp_length_max(self.cell * 0.25);
        }
        p
    }

    /// The surface as quads: a point in each cell it runs through, joined across each edge it cuts.
    fn mesh(&self, shift: f64) -> (Vec<DVec3>, Vec<[u32; 4]>) {
        let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
        for p in self.parts.iter().filter(|p| !p.cut) {
            let (a, b) = match &p.form {
                Form::Limb(a, b, ra, rb) => (a.min(*b) - DVec3::splat(ra.max(*rb)), a.max(*b) + DVec3::splat(ra.max(*rb))),
                Form::Tube(q) => q.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(a, b), (p, r)| (a.min(*p - DVec3::splat(*r)), b.max(*p + DVec3::splat(*r)))),
                Form::Ball(c, r, _) => (*c - DVec3::splat(r.max_element()), *c + DVec3::splat(r.max_element())),
            };
            lo = lo.min(a);
            hi = hi.max(b);
        }
        let c = self.cell;
        let half = (hi.x.max(-lo.x) / c).ceil() as i64 + 3;
        // The middle runs through the middle of a cell, so its points lie on it.
        let (y0, z0) = ((lo.y / c).floor() as i64 - 3, (lo.z / c).floor() as i64 - 3);
        let n = [2 * half as usize + 1, ((hi.y / c).ceil() as i64 + 3 - y0) as usize, ((hi.z / c).ceil() as i64 + 3 - z0) as usize];
        let corner = |i: usize, j: usize, k: usize| v((i as f64 - half as f64 - 0.5) * c, ((j as i64 + y0) as f64 + shift) * c, ((k as i64 + z0) as f64 + shift * 0.7) * c);
        let id = |i: usize, j: usize, k: usize| (k * n[1] + j) * n[0] + i;
        let d: Vec<f64> = (0..n[0] * n[1] * n[2]).into_par_iter().map(|t| self.at(corner(t % n[0], t / n[0] % n[1], t / (n[0] * n[1])))).collect();
        let mut points = Vec::new();
        let mut cells = HashMap::new();
        for k in 0..n[2] - 1 {
            for j in 0..n[1] - 1 {
                for i in 0..n[0] - 1 {
                    // The corners inside, in groups joined along the cell's edges: a point for each group, so parts
                    // that only nearly touch stay apart.
                    let at = |q: usize| (i + (q & 1), j + (q >> 1 & 1), k + (q >> 2));
                    let dist = |q: usize| d[id(at(q).0, at(q).1, at(q).2)];
                    let mut group: [usize; 8] = std::array::from_fn(|q| q);
                    for _ in 0..4 {
                        for (a, b) in CELL_EDGES {
                            if dist(a) < 0.0 && dist(b) < 0.0 {
                                let g = group[a].min(group[b]);
                                (group[a], group[b]) = (g, g);
                            }
                        }
                    }
                    for g in 0..8 {
                        let (mut sum, mut hits) = (DVec3::ZERO, 0.0);
                        for (a, b) in CELL_EDGES {
                            let (da, db) = (dist(a), dist(b));
                            if (da < 0.0) != (db < 0.0) && group[if da < 0.0 { a } else { b }] == g {
                                let (p, q) = (at(a), at(b));
                                sum += corner(p.0, p.1, p.2).lerp(corner(q.0, q.1, q.2), da / (da - db));
                                hits += 1.0;
                            }
                        }
                        if hits > 0.0 {
                            for q in (0..8).filter(|&q| dist(q) < 0.0 && group[q] == g) {
                                cells.insert((id(i, j, k), id(at(q).0, at(q).1, at(q).2)), points.len() as u32);
                            }
                            points.push(sum / hits);
                        }
                    }
                }
            }
        }
        let mut faces = Vec::new();
        for k in 1..n[2] - 1 {
            for j in 1..n[1] - 1 {
                for i in 1..n[0] - 1 {
                    let here = d[id(i, j, k)] < 0.0;
                    for (there, around) in [
                        (id(i + 1, j, k), [(i, j - 1, k - 1), (i, j, k - 1), (i, j, k), (i, j - 1, k)]),
                        (id(i, j + 1, k), [(i - 1, j, k - 1), (i - 1, j, k), (i, j, k), (i, j, k - 1)]),
                        (id(i, j, k + 1), [(i - 1, j - 1, k), (i, j - 1, k), (i, j, k), (i - 1, j, k)]),
                    ] {
                        if here != (d[there] < 0.0) {
                            let inside = if here { id(i, j, k) } else { there };
                            let mut f = around.map(|(a, b, c)| cells[&(id(a, b, c), inside)]);
                            if !here {
                                f.reverse();
                            }
                            faces.push(f);
                        }
                    }
                }
            }
        }
        (points, faces)
    }
}

const CELL_EDGES: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

fn limb(p: DVec3, a: DVec3, b: DVec3, ra: f64, rb: f64) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (p - a - ab * t).length() - (ra + (rb - ra) * t)
}

fn soft_min(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Evens the faces out along the surface, both sides alike.
fn relax(s: &Shape, points: &mut [DVec3], faces: &[Vec<u32>], times: usize) {
    let mut near: Vec<Vec<u32>> = vec![Vec::new(); points.len()];
    for f in faces {
        for k in 0..f.len() {
            let (a, b) = (f[k], f[(k + 1) % f.len()]);
            for (x, y) in [(a, b), (b, a)] {
                if !near[x as usize].contains(&y) {
                    near[x as usize].push(y);
                }
            }
        }
    }
    for _ in 0..times {
        let was = points.to_vec();
        points.par_iter_mut().enumerate().for_each(|(i, p)| {
            if near[i].is_empty() {
                return;
            }
            let mid = near[i].iter().map(|&j| was[j as usize]).sum::<DVec3>() / near[i].len() as f64;
            let g = s.slope(was[i]).normalize_or_zero();
            let mut d = mid - was[i];
            d -= g * d.dot(g);
            let on_middle = was[i].x.abs() < 1e-9;
            *p = s.onto(was[i] + d * 0.6);
            if on_middle {
                p.x = 0.0;
            }
        });
    }
}

/// The scene file: the mesh with UVs laid out, no history.
fn save(points: &[DVec3], faces: &[Vec<u32>], name: &str, dir: &str) {
    // A hundredth of a millimetre, to keep the files small.
    let round = |x: f64| (x * 1000.0).round() / 1000.0 + 0.0;
    let mut s = Session::new();
    let mut run = |c: &str, a: Value| s.run(c, a.clone()).unwrap_or_else(|e| panic!("{c}: {e}"));
    let points: Vec<_> = points.iter().map(|p| [round(p.x), round(p.y), round(p.z)]).collect();
    let up = run("createMesh", json!({"points": points, "faces": faces, "name": name}));
    let up = up.as_str().or_else(|| up[0].as_str()).unwrap().to_string();
    run("polyAutoProjection", json!({"args": [format!("{up}.f[*]")], "layout": 2, "optimize": 1, "planes": 6, "percentageSpace": 0.2}));
    run("polySoftEdge", json!({"args": [up], "angle": 180}));
    run("delete", json!({"args": [up], "constructionHistory": true}));
    run("select", json!({"clear": true}));
    run("file", json!({"rename": format!("{dir}/{name}.ma")}));
    run("file", json!({"save": true, "type": "mayaAscii"}));
}

fn picture(points: &[DVec3], faces: &[Vec<u32>], turn: f64, size: usize) -> image::RgbaImage {
    let big = size * 3;
    let r = DMat3::from_rotation_x(0.18) * DMat3::from_rotation_y(turn.to_radians());
    let p: Vec<DVec3> = points.iter().map(|q| r * *q).collect();
    let lo = p.iter().fold(DVec3::splat(f64::MAX), |a, b| a.min(*b));
    let hi = p.iter().fold(DVec3::splat(f64::MIN), |a, b| a.max(*b));
    let k = big as f64 * 0.9 / (hi - lo).truncate().max_element();
    let mid = (lo + hi) * 0.5;
    let to = |q: DVec3| v((q.x - mid.x) * k + big as f64 * 0.5, big as f64 * 0.5 - (q.y - mid.y) * k, q.z);
    let mut normals = vec![DVec3::ZERO; p.len()];
    for f in faces {
        let n = (p[f[2] as usize] - p[f[0] as usize]).cross(p[f[f.len() - 1] as usize] - p[f[1] as usize]);
        for &i in f {
            normals[i as usize] += n;
        }
    }
    let mut depth = vec![f64::MIN; big * big];
    let mut shade = vec![0.0f64; big * big];
    for f in faces {
        for t in 1..f.len() - 1 {
            let ids = [f[0], f[t], f[t + 1]].map(|x| x as usize);
            let [a, b, c] = ids.map(|i| to(p[i]));
            let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
            if area.abs() < 1e-9 {
                continue;
            }
            for y in a.y.min(b.y).min(c.y).floor() as i64..=a.y.max(b.y).max(c.y).ceil() as i64 {
                for x in a.x.min(b.x).min(c.x).floor() as i64..=a.x.max(b.x).max(c.x).ceil() as i64 {
                    if x < 0 || y < 0 || x >= big as i64 || y >= big as i64 {
                        continue;
                    }
                    let q = (x as f64 + 0.5, y as f64 + 0.5);
                    let w1 = ((q.0 - a.x) * (c.y - a.y) - (c.x - a.x) * (q.1 - a.y)) / area;
                    let w2 = ((b.x - a.x) * (q.1 - a.y) - (q.0 - a.x) * (b.y - a.y)) / area;
                    let w0 = 1.0 - w1 - w2;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * a.z + w1 * b.z + w2 * c.z;
                    let at = y as usize * big + x as usize;
                    if z > depth[at] {
                        depth[at] = z;
                        let n = (normals[ids[0]].normalize_or_zero() * w0 + normals[ids[1]].normalize_or_zero() * w1 + normals[ids[2]].normalize_or_zero() * w2).normalize_or_zero();
                        let key = n.dot(v(-0.45, 0.65, 0.6).normalize()).max(0.0);
                        let fill = n.dot(v(0.8, 0.1, 0.5).normalize()).max(0.0);
                        shade[at] = 0.12 + 0.68 * key + 0.2 * fill;
                    }
                }
            }
        }
    }
    image::RgbaImage::from_fn(size as u32, size as u32, |x, y| {
        let (mut c, mut a) = (0.0, 0.0);
        for j in 0..3 {
            for i in 0..3 {
                let at = (y as usize * 3 + j) * big + x as usize * 3 + i;
                if depth[at] > f64::MIN {
                    c += shade[at];
                    a += 1.0;
                }
            }
        }
        let g = if a > 0.0 { c / a } else { 0.0 };
        image::Rgba([(g * 226.0) as u8, (g * 214.0) as u8, (g * 204.0) as u8, (a / 9.0 * 255.0) as u8])
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args.first().cloned().unwrap_or_else(|| "examples/base_meshes".into());
    std::fs::create_dir_all(&dir).expect("the folder");
    for s in shapes() {
        if args.get(1).is_some_and(|n| *n != s.name) {
            continue;
        }
        // Where two parts nearly touch, an edge can end up with four faces: the cells moved a little along avoid it.
        let (points, faces) = (0..20)
            .map(|k| {
                let (mut points, quads) = s.mesh(k as f64 / 20.0);
                let faces: Vec<Vec<u32>> = quads.iter().map(|q| q.to_vec()).collect();
                relax(&s, &mut points, &faces, 12);
                (points, faces)
            })
            .find(|(points, faces)| {
                let flat: Vec<u32> = faces.iter().flatten().copied().collect();
                let m = Mesh::from_polygons(points, &vec![4; faces.len()], &flat);
                (0..m.num_edges()).all(|e| m.edge_face_count(e) == 2)
            })
            .unwrap_or_else(|| panic!("{}: edges with other than two faces", s.name));
        println!("{}: {} points, {} faces", s.name, points.len(), faces.len());
        save(&points, &faces, s.name, &dir);
        picture(&points, &faces, s.turn, 256).save(format!("{dir}/{}.png", s.name)).expect("the picture");
    }
}

include!("base_meshes/shapes.rs");
