//! Growing a collection description's hair: roots placed on the patch's Ptex faces by the generator, each grown
//! by the spline primitive (from its groom maps, or between its guides), then the FX modules in their order (Clumping,
//! Noise, Cut). Everything is in the patch mesh's object space.

use std::collections::HashMap;
use std::sync::Arc;

use aztek_geo::Mesh;
use glam::DVec3;
use rayon::prelude::*;

use super::expr::{Context, Expr, Ramp, Value};
use super::maps::PtexMap;
use super::xgen_file::{Description, Guide, Object};
use crate::xjen::Rng;

/// A Ptex face of the mesh: a quad face itself, or one corner's quarter of any other face (corner, the midpoint of
/// its next edge, the centre, the midpoint of its previous edge), as Ptex numbers them, in face order.
#[derive(Clone, Copy, Debug)]
pub struct PtexFace {
    pub p: [DVec3; 4],
    pub n: [DVec3; 4],
}

impl PtexFace {
    pub fn at(&self, u: f64, v: f64) -> (DVec3, DVec3, DVec3, DVec3) {
        let [p0, p1, p2, p3] = self.p;
        let w = [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v];
        let p = p0 * w[0] + p1 * w[1] + p2 * w[2] + p3 * w[3];
        let dpdu = (p1 - p0) * (1.0 - v) + (p2 - p3) * v;
        let dpdv = (p3 - p0) * (1.0 - u) + (p2 - p1) * u;
        let mut n = (self.n[0] * w[0] + self.n[1] * w[1] + self.n[2] * w[2] + self.n[3] * w[3]).normalize_or_zero();
        if n == DVec3::ZERO {
            n = dpdu.cross(dpdv).normalize_or(DVec3::Y);
        }
        // The frame the hair grows in, as the collection files write guides in it: U along the face's v, the normal,
        // and V = normal x U (checked against a guide's points in the scene).
        let along_v = (dpdv - n * dpdv.dot(n)).normalize_or(n.any_orthonormal_vector());
        let du = along_v;
        let dv = n.cross(du);
        (p, n, du, dv)
    }
    pub fn area(&self) -> f64 {
        let [p0, p1, p2, p3] = self.p;
        0.5 * (p2 - p0).cross(p3 - p1).length()
    }
}

/// The mesh's Ptex faces, in Ptex order.
pub fn ptex_faces(m: &Mesh) -> Vec<PtexFace> {
    // Smooth point normals, area-weighted.
    let mut pn = vec![DVec3::ZERO; m.point_capacity() as usize];
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let a = m.face_area_vector(f);
        for p in m.face_points(f) {
            pn[p as usize] += a;
        }
    }
    for n in &mut pn {
        *n = n.normalize_or_zero();
    }
    let mut out = Vec::with_capacity(m.num_faces() as usize);
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let pts = m.face_points(f);
        let pos: Vec<DVec3> = pts.iter().map(|&p| m.position(p)).collect();
        let nor: Vec<DVec3> = pts.iter().map(|&p| pn[p as usize]).collect();
        if pts.len() == 4 {
            out.push(PtexFace { p: [pos[0], pos[1], pos[2], pos[3]], n: [nor[0], nor[1], nor[2], nor[3]] });
            continue;
        }
        let k = pts.len();
        let c = pos.iter().copied().sum::<DVec3>() / k as f64;
        let cn = nor.iter().copied().sum::<DVec3>().normalize_or_zero();
        for i in 0..k {
            let (next, prev) = ((i + 1) % k, (i + k - 1) % k);
            out.push(PtexFace {
                p: [pos[i], (pos[i] + pos[next]) * 0.5, c, (pos[i] + pos[prev]) * 0.5],
                n: [nor[i], (nor[i] + nor[next]).normalize_or_zero(), cn, (nor[i] + nor[prev]).normalize_or_zero()],
            });
        }
    }
    out
}

/// One grown hair.
#[derive(Clone, Debug)]
pub struct Hair {
    pub id: u64,
    pub face: u32,
    pub u: f64,
    pub v: f64,
    pub points: Vec<DVec3>,
    pub widths: Vec<f32>,
    pub color: [f32; 3],
}

impl Hair {
    pub fn length(&self) -> f64 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }
}

/// Expressions of one object, read once.
struct Attrs {
    exprs: HashMap<String, Expr>,
}

impl Attrs {
    fn of(o: Option<&Object>) -> Attrs {
        let exprs = o.map(|o| o.attrs.iter().map(|(k, v)| (k.clone(), Expr::parse(v))).collect()).unwrap_or_default();
        Attrs { exprs }
    }
    fn get(&self, name: &str) -> Option<&Expr> {
        self.exprs.get(name)
    }
}

/// What a description's expressions read: its maps by the path they are written with.
pub struct Maps {
    pub by_path: HashMap<String, Option<Arc<PtexMap>>>,
}

/// One primitive's view of its expressions: its root, its random numbers, its length and width once known.
struct Prim<'a> {
    maps: &'a Maps,
    face: u32,
    u: f64,
    v: f64,
    rng: Rng,
    length: f64,
    width: f64,
}

impl Context for Prim<'_> {
    fn rand(&mut self) -> f64 {
        self.rng.next_f64()
    }
    fn map(&mut self, path: &str, channel: Option<usize>) -> Value {
        match self.maps.by_path.get(path) {
            Some(Some(m)) => m.sample(self.face, self.u, self.v, channel),
            // A map not there reads as 1, as an unpainted mask does, so the hair still grows.
            _ => Value::Num(1.0),
        }
    }
    fn var(&self, name: &str) -> Option<Value> {
        Some(Value::Num(match name {
            "cLength" | "length" => self.length,
            "cWidth" | "width" => self.width,
            "u" => self.u,
            "v" => self.v,
            "faceId" => self.face as f64,
            _ => return None,
        }))
    }
}

fn prim<'a>(maps: &'a Maps, face: u32, u: f64, v: f64, seed: u64) -> Prim<'a> {
    Prim { maps, face, u, v, rng: Rng::new(seed), length: 1.0, width: 0.01 }
}

fn eval(e: Option<&Expr>, cx: &mut Prim, default: f64) -> f64 {
    match e {
        Some(e) => e.eval(cx).num(),
        None => default,
    }
}

/// Mixes numbers into a seed.
fn seed(parts: &[u64]) -> u64 {
    let mut r = Rng::new(0x5eed);
    let mut h = 0u64;
    for &p in parts {
        h = (h ^ p).wrapping_mul(0x100_0000_01B3);
        h ^= r.next_u64();
    }
    h
}

/// Rotates v about the axis by an angle.
fn rotate(v: DVec3, axis: DVec3, angle: f64) -> DVec3 {
    if angle == 0.0 || axis == DVec3::ZERO {
        return v;
    }
    glam::DQuat::from_axis_angle(axis.normalize(), angle) * v
}

/// The settings of a description that every hair reads.
pub struct Recipe<'a> {
    pub desc: &'a Description,
    pub maps: &'a Maps,
    prim: Attrs,
    gen: Attrs,
    gl: Attrs,
    fx: Vec<Fx<'a>>,
    guide_shaped: bool,
    width_ramp: Ramp,
    cv: usize,
    salt: u64,
}

impl<'a> Recipe<'a> {
    pub fn new(desc: &'a Description, maps: &'a Maps, salt: u64) -> Recipe<'a> {
        let p = desc.active("Primitive");
        let prim = Attrs::of(p);
        let gen = Attrs::of(desc.active("Generator"));
        let gl = Attrs::of(desc.objects.iter().find(|o| o.kind == "GLRenderer"));
        let fx = desc.fx_modules().filter(|o| o.get("active").is_none_or(|a| a == "true")).map(|o| Fx { obj: o, attrs: Attrs::of(Some(o)) }).collect();
        // Interpolation 1 shapes hair between the guides; 0 (and a groomed description) from the groom maps.
        let i_method = p.and_then(|p| p.get("iMethod")).and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(0);
        let guide_shaped = i_method == 1 && !desc.guides.is_empty() && desc.attr("groom").is_none_or(str::is_empty);
        let width_ramp = p.and_then(|p| p.get("widthRamp")).and_then(Ramp::parse).unwrap_or(Ramp::constant(1.0));
        let cv = p.and_then(|p| p.get("fxCVCount")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(5).clamp(2, 64);
        Recipe { desc, maps, prim, gen, gl, fx, guide_shaped, width_ramp, cv, salt }
    }

    /// Every hair of one patch.
    pub fn grow(&self, faces: &[PtexFace], patch_faces: &[u32]) -> Vec<Hair> {
        let guides = self.guide_roots(faces);
        let generator = self.desc.active("Generator").map(|o| o.kind.as_str()).unwrap_or("RandomGenerator");
        let mut hairs: Vec<Hair> = if generator == "GuideGenerator" {
            guides.iter().enumerate().filter_map(|(i, g)| self.hair_at(faces, g.face, g.u, g.v, i as u64, &guides)).collect()
        } else {
            let density = self.gen.get("density").and_then(Expr::constant).map_or(1.0, |v| v.num()).max(0.0);
            patch_faces
                .par_iter()
                .flat_map_iter(|&f| {
                    let mut out = Vec::new();
                    let Some(face) = faces.get(f as usize) else { return out.into_iter() };
                    let want = density * face.area();
                    let mut r = Rng::new(seed(&[self.salt, f as u64, 1]));
                    let count = want.floor() as u64 + u64::from(r.next_f64() < want.fract());
                    for k in 0..count {
                        let (u, v) = (r.next_f64(), r.next_f64());
                        let id = ((f as u64) << 24) | k;
                        // The generator's mask keeps a root with its value's chance.
                        let mut cx = prim(self.maps, f, u, v, seed(&[self.salt, id, 2]));
                        let mask = eval(self.gen.get("mask"), &mut cx, 1.0);
                        if mask < 1.0 && r.next_f64() >= mask {
                            continue;
                        }
                        if let Some(h) = self.hair_at(faces, f, u, v, id, &guides) {
                            out.push(h);
                        }
                    }
                    out.into_iter()
                })
                .collect()
        };
        for fx in &self.fx {
            match fx.obj.kind.as_str() {
                "ClumpingFXModule" => self.clump(fx, faces, patch_faces, &guides, &mut hairs),
                "NoiseFXModule" => self.noise(fx, &mut hairs),
                "CutFXModule" => self.cut(fx, &mut hairs),
                _ => {}
            }
        }
        hairs
    }

    /// The guides' roots and their points in their root's frame (U, normal, V), on this patch.
    fn guide_roots(&self, faces: &[PtexFace]) -> Vec<GuideRoot> {
        self.desc
            .guides
            .iter()
            .filter_map(|g: &Guide| {
                let face = faces.get(g.face as usize)?;
                let (root, n, du, dv) = face.at(g.u, g.v);
                let mut pts = vec![DVec3::ZERO];
                pts.extend(g.points.iter().map(|p| DVec3::from_array(*p)));
                Some(GuideRoot { face: g.face, u: g.u, v: g.v, root, frame: [du, n, dv], local: pts })
            })
            .collect()
    }

    /// One hair at a root, grown by the primitive.
    fn hair_at(&self, faces: &[PtexFace], f: u32, u: f64, v: f64, id: u64, guides: &[GuideRoot]) -> Option<Hair> {
        let face = faces.get(f as usize)?;
        let (mut root, n, du, dv) = face.at(u, v);
        let mut cx = prim(self.maps, f, u, v, seed(&[self.salt, id, 3]));
        // The generator's offset moves the root along the normal.
        let off = eval(self.gen.get("offset"), &mut cx, 0.0);
        root += n * off;
        let length = eval(self.prim.get("length"), &mut cx, 1.0).max(0.0);
        cx.length = length;
        let width = eval(self.prim.get("width"), &mut cx, 0.01).max(0.0);
        cx.width = width;
        if length <= 0.0 {
            return None;
        }
        let cv = self.cv;
        let points = if self.guide_shaped {
            self.between_guides(root, [du, n, dv], guides, length, cv)?
        } else {
            self.groomed(&mut cx, root, n, du, dv, length, cv)
        };
        let taper = eval(self.prim.get("taper"), &mut cx, 0.0);
        let taper_start = eval(self.prim.get("taperStart"), &mut cx, 0.0).clamp(0.0, 0.999);
        let widths = (0..cv)
            .map(|i| {
                let t = i as f64 / (cv - 1) as f64;
                let s = if t > taper_start { (t - taper_start) / (1.0 - taper_start) } else { 0.0 };
                (width * self.width_ramp.at(t) * (1.0 - taper * s).max(0.0)) as f32
            })
            .collect();
        let color = self.gl.get("color").map_or([0.5; 3], |e| {
            let c = e.eval(&mut cx).vec();
            [c[0] as f32, c[1] as f32, c[2] as f32]
        });
        Some(Hair { id, face: f, u, v, points, widths, color })
    }

    /// A hair from the primitive's own settings: out along the normal, leaned over toward Offset U along the face's u
    /// and Offset V along its v by their length in quarter turns (1 lays it flat), turned about the normal by Offset N
    /// in degrees, then bent at each Bend Parameter toward Bend U and V the same way. Read so that a groom's hair runs
    /// down the legs and back along the spine (checked on a groomed scene).
    #[allow(clippy::too_many_arguments)]
    fn groomed(&self, cx: &mut Prim, root: DVec3, n: DVec3, du: DVec3, dv: DVec3, length: f64, cv: usize) -> Vec<DVec3> {
        let quarter = std::f64::consts::FRAC_PI_2;
        // `at` gives the guides' frame; the groom reads the face's own u and v.
        let off_n = eval(self.prim.get("offN"), cx, 0.0).to_radians();
        let tu = rotate(-dv, n, off_n);
        let tv = rotate(du, n, off_n);
        let off_u = eval(self.prim.get("offU"), cx, 0.0);
        let off_v = eval(self.prim.get("offV"), cx, 0.0);
        let lean = |d: DVec3, toward: DVec3, amount: f64| -> DVec3 {
            let axis = d.cross(toward);
            if amount == 0.0 || axis.length_squared() < 1e-18 {
                return d;
            }
            rotate(d, axis, amount * quarter)
        };
        let t = tu * off_u + tv * off_v;
        let mut dir = lean(n, t, t.length());
        let mut bends: Vec<(f64, f64, f64)> = Vec::new();
        for k in 0..16 {
            let Some(p) = self.prim.get(&format!("bendParam[{k}]")) else { break };
            let at = p.eval(cx).num().clamp(0.0, 1.0);
            let bu = eval(self.prim.get(&format!("bendU[{k}]")), cx, 0.0);
            let bv = eval(self.prim.get(&format!("bendV[{k}]")), cx, 0.0);
            bends.push((at, bu, bv));
        }
        bends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let step = length / (cv - 1) as f64;
        let mut pts = Vec::with_capacity(cv);
        let mut p = root;
        pts.push(p);
        for i in 1..cv {
            let t0 = (i - 1) as f64 / (cv - 1) as f64;
            let t1 = i as f64 / (cv - 1) as f64;
            for &(at, bu, bv) in &bends {
                if at >= t0 && at < t1 {
                    let b = tu * bu + tv * bv;
                    dir = lean(dir, b, b.length());
                }
            }
            p += dir.normalize_or(n) * step;
            pts.push(p);
        }
        pts
    }

    /// A hair shaped between its nearest guides: their shapes in their own frames, weighted by closeness, put in this
    /// root's frame and scaled by the primitive's length.
    fn between_guides(&self, root: DVec3, frame: [DVec3; 3], guides: &[GuideRoot], length: f64, cv: usize) -> Option<Vec<DVec3>> {
        let mut near: Vec<(f64, &GuideRoot)> = guides.iter().map(|g| (g.root.distance_squared(root), g)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(3);
        if near.is_empty() {
            return None;
        }
        if near[0].0 < 1e-12 {
            near.truncate(1);
        }
        let total: f64 = near.iter().map(|(d, _)| 1.0 / d.max(1e-12)).sum();
        let mut local = vec![DVec3::ZERO; cv];
        for (d, g) in &near {
            let w = (1.0 / d.max(1e-12)) / total;
            for (i, l) in local.iter_mut().enumerate() {
                *l += resample(&g.local, i as f64 / (cv - 1) as f64) * w;
            }
        }
        Some(local.iter().map(|l| root + (frame[0] * l.x + frame[1] * l.y + frame[2] * l.z) * length).collect())
    }

    /// Clumping: hair pulled toward the hair grown at its nearest clump point, more where Clump Scale is smaller,
    /// by Clump times the module's mask. The roots stay where they grew.
    fn clump(&self, fx: &Fx, faces: &[PtexFace], patch_faces: &[u32], guides: &[GuideRoot], hairs: &mut [Hair]) {
        let density = fx.attrs.get("ptDensity").and_then(Expr::constant).map_or(10.0, |v| v.num()).max(0.0);
        let scale_ramp = fx.ramp("clumpScale").unwrap_or(Ramp::constant(0.0));
        let module_salt = fx.salt();
        // Clump centres, each with the hair it would grow.
        let centres: Vec<Hair> = patch_faces
            .par_iter()
            .flat_map_iter(|&f| {
                let mut out = Vec::new();
                let Some(face) = faces.get(f as usize) else { return out.into_iter() };
                let want = density * face.area();
                let mut r = Rng::new(seed(&[self.salt, module_salt, f as u64]));
                let count = want.floor() as u64 + u64::from(r.next_f64() < want.fract());
                for k in 0..count {
                    let (u, v) = (r.next_f64(), r.next_f64());
                    if let Some(h) = self.hair_at(faces, f, u, v, (1u64 << 63) | ((f as u64) << 24) | k, guides) {
                        out.push(h);
                    }
                }
                out.into_iter()
            })
            .collect();
        if centres.is_empty() {
            return;
        }
        let cell = (1.0 / density.max(1e-6)).sqrt() * 1.5;
        let key = |p: DVec3| ((p.x / cell).floor() as i64, (p.y / cell).floor() as i64, (p.z / cell).floor() as i64);
        let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        for (i, c) in centres.iter().enumerate() {
            grid.entry(key(c.points[0])).or_default().push(i);
        }
        hairs.par_iter_mut().for_each(|h| {
            let root = h.points[0];
            let (kx, ky, kz) = key(root);
            let mut best: Option<(f64, usize)> = None;
            for x in -1..=1 {
                for y in -1..=1 {
                    for z in -1..=1 {
                        for &i in grid.get(&(kx + x, ky + y, kz + z)).map(Vec::as_slice).unwrap_or(&[]) {
                            let d = centres[i].points[0].distance_squared(root);
                            if best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, i));
                            }
                        }
                    }
                }
            }
            let Some((_, ci)) = best else { return };
            let c = &centres[ci];
            let mut cx = prim(self.maps, h.face, h.u, h.v, seed(&[self.salt, module_salt, h.id]));
            cx.length = h.length();
            cx.width = h.widths.first().copied().unwrap_or(0.0) as f64;
            let amount = (eval(fx.attrs.get("clump"), &mut cx, 0.0) * eval(fx.attrs.get("mask"), &mut cx, 1.0)).clamp(-1.0, 1.0);
            if amount == 0.0 {
                return;
            }
            let n = h.points.len();
            for i in 1..n {
                let t = i as f64 / (n - 1) as f64;
                let target = resample(&c.points, t);
                let s = amount * (1.0 - scale_ramp.at(t)).clamp(0.0, 1.0) * (t / 0.1).min(1.0);
                h.points[i] = h.points[i].lerp(target, s);
            }
        });
    }

    /// Noise: each point moved by a smooth random field, Magnitude times Magnitude Scale along the hair, read at the
    /// root scaled by Frequency; the mask decides which hair it touches.
    fn noise(&self, fx: &Fx, hairs: &mut [Hair]) {
        let ramp = fx.ramp("magnitudeScale").unwrap_or(Ramp::constant(1.0));
        let module_salt = fx.salt();
        hairs.par_iter_mut().for_each(|h| {
            let mut cx = prim(self.maps, h.face, h.u, h.v, seed(&[self.salt, module_salt, h.id]));
            cx.length = h.length();
            cx.width = h.widths.first().copied().unwrap_or(0.0) as f64;
            let mask = eval(fx.attrs.get("mask"), &mut cx, 1.0);
            if mask <= 0.0 {
                return;
            }
            let magnitude = eval(fx.attrs.get("magnitude"), &mut cx, 0.0) * mask;
            let frequency = eval(fx.attrs.get("frequency"), &mut cx, 1.0).max(1e-4);
            if magnitude == 0.0 {
                return;
            }
            let base = h.points[0] * frequency + DVec3::splat((h.id % 9973) as f64 * 7.31);
            let n = h.points.len();
            for i in 1..n {
                let t = i as f64 / (n - 1) as f64;
                let q = base + DVec3::new(0.0, t * 2.0, 0.0);
                let d = DVec3::new(value_noise(q), value_noise(q + DVec3::splat(31.7)), value_noise(q + DVec3::splat(77.3)));
                // Magnitude in the files scales with the hair ($cLength); a tenth of it is how far a point strays.
                h.points[i] += d * magnitude * 0.1 * ramp.at(t);
            }
        });
    }

    /// Cut: each hair shortened by Amount from its tip.
    fn cut(&self, fx: &Fx, hairs: &mut [Hair]) {
        let module_salt = fx.salt();
        hairs.par_iter_mut().for_each(|h| {
            let mut cx = prim(self.maps, h.face, h.u, h.v, seed(&[self.salt, module_salt, h.id]));
            let len = h.length();
            cx.length = len;
            let amount = eval(fx.attrs.get("amount"), &mut cx, 0.0) * eval(fx.attrs.get("mask"), &mut cx, 1.0);
            if amount <= 0.0 || len <= 0.0 {
                return;
            }
            let keep = ((len - amount) / len).clamp(0.05, 1.0);
            let n = h.points.len();
            let pts: Vec<DVec3> = (0..n).map(|i| resample(&h.points, keep * i as f64 / (n - 1) as f64)).collect();
            h.points = pts;
        });
    }
}

/// A guide's root, frame and points in that frame, root first.
pub struct GuideRoot {
    pub face: u32,
    pub u: f64,
    pub v: f64,
    pub root: DVec3,
    pub frame: [DVec3; 3],
    pub local: Vec<DVec3>,
}

/// An FX module of the stack: its object, for the ramps kept as text, and its expressions.
struct Fx<'a> {
    obj: &'a Object,
    attrs: Attrs,
}

impl Fx<'_> {
    fn ramp(&self, name: &str) -> Option<Ramp> {
        Ramp::parse(self.obj.get(name)?)
    }
    /// The module's own random streams: from its name, so two modules of a kind differ.
    fn salt(&self) -> u64 {
        let name = self.obj.get("name").unwrap_or(&self.obj.kind);
        name.bytes().fold(0xF00Du64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3))
    }
}

/// A point along a polyline at a fraction of its length.
pub fn resample(pts: &[DVec3], t: f64) -> DVec3 {
    if pts.len() < 2 {
        return pts.first().copied().unwrap_or(DVec3::ZERO);
    }
    let lens: Vec<f64> = pts.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f64 = lens.iter().sum();
    if total <= 0.0 {
        return pts[0];
    }
    let mut want = t.clamp(0.0, 1.0) * total;
    for (i, &l) in lens.iter().enumerate() {
        if want <= l || i == lens.len() - 1 {
            let s = if l > 0.0 { (want / l).min(1.0) } else { 0.0 };
            return pts[i].lerp(pts[i + 1], s);
        }
        want -= l;
    }
    pts[pts.len() - 1]
}

fn hash3(x: i64, y: i64, z: i64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Smooth value noise in [-1, 1].
pub fn value_noise(p: DVec3) -> f64 {
    let f = p.floor();
    let t = p - f;
    let s = t * t * (DVec3::splat(3.0) - t * 2.0);
    let (x, y, z) = (f.x as i64, f.y as i64, f.z as i64);
    let lerp = |a: f64, b: f64, w: f64| a + (b - a) * w;
    let c = |dx, dy, dz| hash3(x + dx, y + dy, z + dz);
    lerp(
        lerp(lerp(c(0, 0, 0), c(1, 0, 0), s.x), lerp(c(0, 1, 0), c(1, 1, 0), s.x), s.y),
        lerp(lerp(c(0, 0, 1), c(1, 0, 1), s.x), lerp(c(0, 1, 1), c(1, 1, 1), s.x), s.y),
        s.z,
    )
}
