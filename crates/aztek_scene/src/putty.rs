//! The Sculpt Geometry Tool (artPuttyCtx): a brush that pushes, pulls, smooths, relaxes, pinches, slides and erases on the
//! points of a mesh or the CVs of a NURBS surface.
//!
//! Push and pull are measured from the reference surface, which is the surface as it was when the stroke began unless Update
//! on stroke is off: going over the same place twice in a stroke doesn't push it further. Erase brings back the erase surface.
//! A stroke is one undo step.

use std::collections::HashMap;
use std::sync::Arc;

use aztek_geo::nurbs::NurbsSurface;
use aztek_geo::Mesh;
use glam::{DMat4, DVec2, DVec3};
use serde_json::{json, Map, Value};

use crate::plug::NodeId;
use crate::session::Session;

pub const OPERATIONS: [&str; 7] = ["push", "pull", "smooth", "relax", "pinch", "slide", "erase"];
pub const VECTORS: [&str; 9] = ["normal", "firstnormal", "view", "xaxis", "yaxis", "zaxis", "uisoparm", "visoparm", "uvvector"];
pub const PROFILES: [&str; 4] = ["gaussian", "poly", "solid", "square"];

#[derive(Clone, Debug)]
pub struct PuttyCtx {
    pub operation: String,
    pub radius: f64,
    pub lower_radius: f64,
    pub opacity: f64,
    /// Repeated passes of one stroke add up.
    pub accumulate: bool,
    pub profile: String,
    /// 1 to 100: how hard smooth, relax, pinch and slide work.
    pub strength: f64,
    pub max_disp: f64,
    pub vector: String,
    pub invert_vector: bool,
    pub uv_vector: DVec2,
    pub auto_smooth: bool,
    pub smooth_iterations: usize,
    pub reflection: bool,
    pub reflection_axis: String,
    /// CVs of a surface's edge closer together than this are one point: a pole.
    pub pole_tolerance: f64,
    pub reference_on_stroke: bool,
    pub erase_on_stroke: bool,
    /// By shape: how far each point has been pushed from the reference surface, and the erase surface, object space.
    cover: HashMap<NodeId, Vec<f64>>,
    erase: HashMap<NodeId, Vec<DVec3>>,
}

impl Default for PuttyCtx {
    fn default() -> Self {
        PuttyCtx {
            operation: "push".into(),
            radius: 1.0,
            lower_radius: 0.0,
            opacity: 0.2,
            accumulate: false,
            profile: "gaussian".into(),
            strength: 50.0,
            max_disp: 1.0,
            vector: "normal".into(),
            invert_vector: false,
            uv_vector: DVec2::new(1.0, 0.0),
            auto_smooth: false,
            smooth_iterations: 5,
            reflection: false,
            reflection_axis: "x".into(),
            pole_tolerance: 0.05,
            reference_on_stroke: true,
            erase_on_stroke: false,
            cover: HashMap::new(),
            erase: HashMap::new(),
        }
    }
}

fn on(v: &Value) -> bool {
    v.as_bool().or_else(|| v.as_f64().map(|x| x != 0.0)).unwrap_or(matches!(v.as_str(), Some("on" | "true" | "yes")))
}

impl PuttyCtx {
    /// A setting by artPuttyCtx's flag, long name.
    pub fn get(&self, flag: &str) -> Option<Value> {
        Some(match flag {
            "mouldtypemouse" | "mouldtypehead" | "mouldtypetail" => json!(self.operation),
            "radius" => json!(self.radius),
            "lowerradius" => json!(self.lower_radius),
            "opacity" => json!(self.opacity),
            "accopacity" => json!(self.accumulate),
            "stampProfile" => json!(self.profile),
            "brushStrength" => json!(self.strength),
            "maxdisp" => json!(self.max_disp),
            "refvector" => json!(self.vector),
            "invertrefvector" => json!(self.invert_vector),
            "refvectoru" => json!(self.uv_vector.x),
            "refvectorv" => json!(self.uv_vector.y),
            "autosmooth" => json!(self.auto_smooth),
            "smoothiters" => json!(self.smooth_iterations),
            "reflection" => json!(self.reflection),
            "reflectionaxis" => json!(self.reflection_axis),
            "collapsecvtol" => json!(self.pole_tolerance),
            "refsurface" => json!(self.reference_on_stroke),
            "erasesrfupd" => json!(self.erase_on_stroke),
            "whichTool" => json!("putty"),
            _ => return None,
        })
    }

    /// Takes the settings among artPuttyCtx's flags; a word it doesn't know leaves the setting as it was.
    pub fn set(&mut self, flags: &Map<String, Value>) {
        let word = |k: &str, known: &[&str]| flags.get(k).and_then(Value::as_str).map(str::to_lowercase).filter(|w| known.contains(&w.as_str()));
        let num = |k: &str| flags.get(k).and_then(Value::as_f64);
        if let Some(w) = word("mouldtypemouse", &OPERATIONS) {
            self.operation = w;
        }
        if let Some(w) = word("refvector", &VECTORS) {
            self.vector = w;
        }
        if let Some(w) = word("stampProfile", &PROFILES) {
            self.profile = w;
        }
        if let Some(w) = word("reflectionaxis", &["x", "y", "z"]) {
            self.reflection_axis = w;
        }
        for (k, to, lo, hi) in [
            ("radius", &mut self.radius, 1e-4, f64::MAX),
            ("lowerradius", &mut self.lower_radius, 0.0, f64::MAX),
            ("opacity", &mut self.opacity, 0.0, 1.0),
            ("brushStrength", &mut self.strength, 1.0, 100.0),
            ("maxdisp", &mut self.max_disp, 0.0, f64::MAX),
            ("refvectoru", &mut self.uv_vector.x, -1.0, 1.0),
            ("refvectorv", &mut self.uv_vector.y, -1.0, 1.0),
            ("collapsecvtol", &mut self.pole_tolerance, 0.0001, 1.0),
        ] {
            if let Some(x) = num(k) {
                *to = x.clamp(lo, hi);
            }
        }
        for (k, to) in [
            ("accopacity", &mut self.accumulate),
            ("invertrefvector", &mut self.invert_vector),
            ("autosmooth", &mut self.auto_smooth),
            ("reflection", &mut self.reflection),
            ("refsurface", &mut self.reference_on_stroke),
            ("erasesrfupd", &mut self.erase_on_stroke),
        ] {
            if let Some(v) = flags.get(k) {
                *to = on(v);
            }
        }
        if let Some(n) = num("smoothiters") {
            self.smooth_iterations = n.clamp(1.0, 10.0) as usize;
        }
    }

    /// How much of the stamp a distance gets, as a fraction of the radius.
    fn stamp(&self, t: f64, square: f64) -> f64 {
        match self.profile.as_str() {
            "solid" if t < 1.0 => 1.0,
            "square" if square < 1.0 => 1.0,
            "poly" if t < 1.0 => (1.0 - t * t).powi(2),
            "gaussian" if t < 1.0 => (-(t * 2.2).powi(2)).exp() * (1.0 - t.powi(6)),
            _ => 0.0,
        }
    }
}

enum Kind {
    Mesh(Arc<Mesh>),
    Surface(Box<NurbsSurface>),
}

/// One stroke on one shape. Points are world space.
pub struct Stroke {
    pub shape: NodeId,
    kind: Kind,
    world: DMat4,
    pos: Vec<DVec3>,
    faces: Vec<Vec<u32>>,
    beside: Vec<Vec<u32>>,
    /// Points that are one point: a surface's poles.
    welds: Vec<Vec<u32>>,
    /// Which way a push at each point goes, from the reference surface.
    ways: Vec<DVec3>,
    cover: Vec<f64>,
    last: Option<DVec3>,
    invert: bool,
    smooth: bool,
    before: u64,
}

fn points(kind: &Kind, world: &DMat4) -> Vec<DVec3> {
    match kind {
        Kind::Mesh(m) => m.positions().iter().map(|p| world.transform_point3(*p)).collect(),
        Kind::Surface(s) => (0..s.distinct_u() * s.distinct_v()).map(|i| world.transform_point3(s.cv(i / s.distinct_v(), i % s.distinct_v()))).collect(),
    }
}

impl Stroke {
    /// Starts on a mesh or surface: `hit_normal` is the surface's at the press, `eye` points from there to the camera.
    pub fn begin(s: &mut Session, shape: NodeId, hit_normal: DVec3, eye: DVec3, invert: bool, smooth: bool) -> Option<Stroke> {
        s.graph.evaluate();
        let kind = if crate::surfaces::is_surface(&s.graph, shape) { Kind::Surface(Box::new(crate::surfaces::local_surface(&mut s.graph, shape)?)) } else { Kind::Mesh(crate::modifiers::cage(&mut s.graph, shape)?) };
        let xf = crate::dag::transform_of(&s.graph, shape);
        let world = crate::rig::world(&mut s.graph, xf);
        let pos = points(&kind, &world);
        let (faces, welds) = match &kind {
            Kind::Mesh(m) => ((0..m.face_capacity()).filter(|&f| m.face_valid(f)).map(|f| m.face_points(f)).collect::<Vec<_>>(), Vec::new()),
            Kind::Surface(x) => {
                let (nu, nv) = (x.distinct_u(), x.distinct_v());
                let at = |u: usize, v: usize| ((u % nu) * nv + v % nv) as u32;
                let (ru, rv) = (if x.form_u == aztek_geo::nurbs::Form::Periodic { nu } else { nu - 1 }, if x.form_v == aztek_geo::nurbs::Form::Periodic { nv } else { nv - 1 });
                let faces = (0..ru).flat_map(|u| (0..rv).map(move |v| (u, v))).map(|(u, v)| vec![at(u, v), at(u + 1, v), at(u + 1, v + 1), at(u, v + 1)]).collect();
                let rows = [(0..nu).map(|u| at(u, 0)).collect::<Vec<_>>(), (0..nu).map(|u| at(u, nv - 1)).collect(), (0..nv).map(|v| at(0, v)).collect(), (0..nv).map(|v| at(nu - 1, v)).collect()];
                let tol = s.putty.pole_tolerance;
                (faces, rows.into_iter().filter(|r| r.iter().all(|&i| (pos[i as usize] - pos[r[0] as usize]).length() < tol)).collect())
            }
        };
        let mut beside = vec![Vec::new(); pos.len()];
        for f in &faces {
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                if a != b {
                    beside[a as usize].push(b);
                    beside[b as usize].push(a);
                }
            }
        }
        beside.iter_mut().for_each(|b| {
            b.sort_unstable();
            b.dedup();
        });
        let ctx = &mut s.putty;
        if ctx.reference_on_stroke {
            ctx.cover.remove(&shape);
        }
        let cover = ctx.cover.remove(&shape).filter(|c| c.len() == pos.len()).unwrap_or_else(|| vec![0.0; pos.len()]);
        let back = world.inverse();
        let local = || pos.iter().map(|p| back.transform_point3(*p)).collect::<Vec<_>>();
        if ctx.erase_on_stroke || ctx.erase.get(&shape).is_none_or(|e| e.len() != pos.len()) {
            let now = local();
            ctx.erase.insert(shape, now);
        }
        let mut st = Stroke { shape, kind, world, pos, faces, beside, welds, ways: Vec::new(), cover, last: None, invert, smooth, before: s.graph.undo_stack().newest_id() };
        st.ways = st.ways_of(&s.putty, hit_normal, eye);
        Some(st)
    }

    fn normals(&self) -> Vec<DVec3> {
        let mut n = vec![DVec3::ZERO; self.pos.len()];
        for f in &self.faces {
            let p: Vec<DVec3> = f.iter().map(|&i| self.pos[i as usize]).collect();
            let a = (1..p.len().saturating_sub(1)).fold(DVec3::ZERO, |s, k| s + (p[k] - p[0]).cross(p[k + 1] - p[0]));
            f.iter().for_each(|&i| n[i as usize] += a);
        }
        for w in &self.welds {
            let sum = w.iter().fold(DVec3::ZERO, |s, &i| s + n[i as usize]);
            w.iter().for_each(|&i| n[i as usize] = sum);
        }
        n.iter().map(|x| x.normalize_or_zero()).collect()
    }

    /// Unit directions along U and V at every point.
    fn along_uv(&self) -> Vec<(DVec3, DVec3)> {
        match &self.kind {
            Kind::Surface(s) => {
                let (us, vs) = (s.cv_params_u(), s.cv_params_v());
                (0..self.pos.len())
                    .map(|i| {
                        let (_, a, b) = s.eval_ders(us[i / s.distinct_v()], vs[i % s.distinct_v()]);
                        (self.world.transform_vector3(a).normalize_or_zero(), self.world.transform_vector3(b).normalize_or_zero())
                    })
                    .collect()
            }
            Kind::Mesh(m) => {
                let uvs = m.corner_attrs().get::<[f32; 2]>(crate::uv_ops::UV);
                let mut out = vec![(DVec3::ZERO, DVec3::ZERO); self.pos.len()];
                for f in (0..m.face_capacity()).filter(|&f| m.face_valid(f)) {
                    let c: Vec<u32> = m.face_corners(f).into_iter().collect();
                    let uv = |k: usize| uvs.get(c[k] as usize).map_or(DVec2::ZERO, |u| DVec2::new(u[0] as f64, u[1] as f64));
                    let p = |k: usize| self.pos[m.corner_point(c[k]) as usize];
                    for k in 1..c.len().saturating_sub(1) {
                        let (e1, e2, w1, w2) = (p(k) - p(0), p(k + 1) - p(0), uv(k) - uv(0), uv(k + 1) - uv(0));
                        let det = w1.x * w2.y - w1.y * w2.x;
                        if det.abs() < 1e-14 {
                            continue;
                        }
                        let (du, dv) = ((e1 * w2.y - e2 * w1.y) / det, (e2 * w1.x - e1 * w2.x) / det);
                        for &x in &c {
                            let o = &mut out[m.corner_point(x) as usize];
                            o.0 += du;
                            o.1 += dv;
                        }
                    }
                }
                out.into_iter().map(|(a, b)| (a.normalize_or_zero(), b.normalize_or_zero())).collect()
            }
        }
    }

    fn ways_of(&self, ctx: &PuttyCtx, first: DVec3, eye: DVec3) -> Vec<DVec3> {
        let n = self.pos.len();
        let v = match ctx.vector.as_str() {
            "firstnormal" => vec![first.normalize_or_zero(); n],
            "view" => vec![eye.normalize_or_zero(); n],
            "xaxis" => vec![DVec3::X; n],
            "yaxis" => vec![DVec3::Y; n],
            "zaxis" => vec![DVec3::Z; n],
            "uisoparm" => self.along_uv().into_iter().map(|x| x.0).collect(),
            "visoparm" => self.along_uv().into_iter().map(|x| x.1).collect(),
            "uvvector" => self.along_uv().into_iter().map(|x| (x.0 * ctx.uv_vector.x + x.1 * ctx.uv_vector.y).normalize_or_zero()).collect(),
            _ => self.normals(),
        };
        if ctx.invert_vector { v.into_iter().map(|x| -x).collect() } else { v }
    }

    /// Where the points count as being under the brush: a CV works where it has most say on the surface.
    fn places(&self) -> Vec<DVec3> {
        match &self.kind {
            Kind::Mesh(_) => self.pos.clone(),
            Kind::Surface(s) => {
                let now = self.surface(s);
                let (us, vs) = (now.cv_params_u(), now.cv_params_v());
                (0..self.pos.len()).map(|i| now.eval(us[i / s.distinct_v()], vs[i % s.distinct_v()])).collect()
            }
        }
    }

    /// The surface with this stroke's CVs, world space.
    fn surface(&self, s: &NurbsSurface) -> NurbsSurface {
        let mut out = s.clone();
        for (i, p) in self.pos.iter().enumerate() {
            out.cvs[(i / s.distinct_v()) * s.nv + i % s.distinct_v()] = *p;
        }
        out.rewrap();
        out
    }

    fn mean_beside(&self, from: &[DVec3], i: usize) -> DVec3 {
        let b = &self.beside[i];
        if b.is_empty() { from[i] } else { b.iter().fold(DVec3::ZERO, |s, &j| s + from[j as usize]) / b.len() as f64 }
    }

    fn work(&mut self, ctx: &PuttyCtx, w: &[(usize, f64)], center: DVec3, normal: DVec3, pull: DVec3, erase: &[DVec3]) {
        let op = if self.smooth { "smooth" } else { ctx.operation.as_str() };
        let from = self.pos.clone();
        let strength = ctx.strength / 100.0;
        match op {
            "push" | "pull" => {
                // Push goes in, pull comes out.
                let sign = if (op == "pull") != self.invert { 1.0 } else { -1.0 };
                for &(i, k) in w {
                    let had = self.cover[i];
                    let now = if ctx.accumulate { (had + k * ctx.opacity * 0.25).min(1.0) } else { had.max(k * ctx.opacity) };
                    self.pos[i] += self.ways[i] * ((now - had) * ctx.max_disp * sign);
                    self.cover[i] = now;
                }
            }
            "smooth" | "relax" => {
                let normals = if op == "relax" { self.normals() } else { Vec::new() };
                for &(i, k) in w {
                    let mut d = self.mean_beside(&from, i) - from[i];
                    if op == "relax" {
                        // Along the surface only: the spacing evens out and the shape stays.
                        d -= normals[i] * d.dot(normals[i]);
                    }
                    self.pos[i] += d * (k * strength);
                }
            }
            "pinch" => {
                for &(i, k) in w {
                    let to = center - from[i];
                    let side = to - normal * to.dot(normal);
                    self.pos[i] += side * (k * strength * 0.25 * if self.invert { -1.0 } else { 1.0 });
                }
            }
            "slide" => {
                let normals = self.normals();
                for &(i, k) in w {
                    self.pos[i] += (pull - normals[i] * pull.dot(normals[i])) * (k * strength * 2.0).min(1.0);
                }
            }
            "erase" => {
                for &(i, k) in w {
                    if let Some(p) = erase.get(i) {
                        self.pos[i] += (self.world.transform_point3(*p) - from[i]) * (k * ctx.opacity);
                    }
                }
            }
            _ => {}
        }
        if ctx.auto_smooth && matches!(op, "push" | "pull" | "pinch" | "slide") {
            for _ in 0..ctx.smooth_iterations {
                let from = self.pos.clone();
                for &(i, k) in w {
                    let d = self.mean_beside(&from, i) - from[i];
                    self.pos[i] += d * (k * 0.1);
                }
            }
        }
        for weld in &self.welds {
            let mean = weld.iter().fold(DVec3::ZERO, |s, &i| s + self.pos[i as usize]) / weld.len().max(1) as f64;
            weld.iter().for_each(|&i| self.pos[i as usize] = mean);
        }
    }

    fn weights(&self, ctx: &PuttyCtx, center: DVec3, radius: f64) -> Vec<(usize, f64)> {
        let mut w: Vec<(usize, f64)> = self
            .places()
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let d = *p - center;
                let k = ctx.stamp(d.length() / radius, d.abs().max_element() / radius);
                (k > 0.0 && !self.beside[i].is_empty()).then_some((i, k))
            })
            .collect();
        for weld in &self.welds {
            if let Some(k) = w.iter().filter(|x| weld.contains(&(x.0 as u32))).map(|x| x.1).max_by(f64::total_cmp) {
                w.retain(|x| !weld.contains(&(x.0 as u32)));
                w.extend(weld.iter().map(|&i| (i as usize, k)));
            }
        }
        w
    }

    /// The brush at a world point. `pressure` 0 to 1 goes from the lower radius to the upper; a mouse has 1.
    pub fn dab(&mut self, s: &mut Session, center: DVec3, normal: DVec3, pressure: f64) {
        let ctx = std::mem::take(&mut s.putty);
        let erase = ctx.erase.get(&self.shape).cloned().unwrap_or_default();
        let low = ctx.lower_radius.min(ctx.radius);
        let radius = (low + (ctx.radius - low) * pressure).max(1e-9);
        // Stamps close enough together that a fast drag leaves no gaps.
        let from = self.last.unwrap_or(center);
        let steps = ((center - from).length() / (radius * 0.35)).ceil().clamp(1.0, 24.0) as usize;
        let pull = (center - from) / steps as f64;
        for k in 1..=steps {
            let at = from + pull * k as f64;
            let w = self.weights(&ctx, at, radius);
            self.work(&ctx, &w, at, normal, pull, &erase);
            if ctx.reflection {
                let flip = match ctx.reflection_axis.as_str() {
                    "y" => DVec3::new(1.0, -1.0, 1.0),
                    "z" => DVec3::new(1.0, 1.0, -1.0),
                    _ => DVec3::new(-1.0, 1.0, 1.0),
                };
                let back = self.world.inverse();
                let point = |p: DVec3| self.world.transform_point3(back.transform_point3(p) * flip);
                let vector = |p: DVec3| self.world.transform_vector3(back.transform_vector3(p) * flip);
                let (c, n, d) = (point(at), vector(normal).normalize_or_zero(), vector(pull));
                let w = self.weights(&ctx, c, radius);
                self.work(&ctx, &w, c, n, d, &erase);
            }
        }
        self.last = Some(center);
        s.putty = ctx;
        self.write(s);
    }

    /// Every point at once, as if under the middle of the brush.
    pub fn flood(&mut self, s: &mut Session) {
        let ctx = std::mem::take(&mut s.putty);
        let erase = ctx.erase.get(&self.shape).cloned().unwrap_or_default();
        let w: Vec<(usize, f64)> = (0..self.pos.len()).filter(|&i| !self.beside[i].is_empty()).map(|i| (i, 1.0)).collect();
        let c = w.iter().fold(DVec3::ZERO, |s, x| s + self.pos[x.0]) / w.len().max(1) as f64;
        self.work(&ctx, &w, c, DVec3::ZERO, DVec3::ZERO, &erase);
        s.putty = ctx;
        self.write(s);
    }

    /// The points into the shape, in place of what the stroke wrote before.
    fn write(&self, s: &mut Session) {
        if s.graph.undo_stack().newest_id() != self.before {
            s.undo();
        }
        let back = self.world.inverse();
        match &self.kind {
            Kind::Mesh(m) => {
                let moves: Vec<(u32, DVec3)> = (0..m.point_capacity()).filter(|&p| m.point_valid(p)).map(|p| (p, back.transform_point3(self.pos[p as usize]))).collect();
                let _ = crate::mesh_edit::transform::set_points(&mut s.graph, self.shape, &moves);
            }
            Kind::Surface(x) => crate::surfaces::set_world_cvs(&mut s.graph, self.shape, &self.surface(x)),
        }
    }

    /// The stroke's end: what it pushed is kept while the reference surface isn't renewed on each stroke.
    pub fn end(self, s: &mut Session) {
        if !s.putty.reference_on_stroke {
            s.putty.cover.insert(self.shape, self.cover);
        }
    }
}

/// The selected meshes and NURBS surfaces.
pub fn targets(s: &Session) -> Vec<NodeId> {
    let g = &s.graph;
    let mut out: Vec<NodeId> = g.selection().iter().filter_map(|&i| crate::surfaces::as_surface(g, i).or_else(|| crate::components::as_mesh(g, i))).collect();
    out.dedup();
    out
}

/// artPuttyCtx's actions on the selected surfaces: -clear floods them, -updaterefsrf makes them the reference surface as they
/// are, -updateerasesrf the erase surface.
pub fn act(s: &mut Session, flags: &Map<String, Value>) {
    let asked = |k: &str| flags.get(k).is_some_and(on);
    let shapes = targets(s);
    for &shape in &shapes {
        if asked("updaterefsrf") {
            s.putty.cover.remove(&shape);
        }
        if asked("updateerasesrf") {
            s.putty.erase.remove(&shape);
            let world = DMat4::IDENTITY;
            let kind = if crate::surfaces::is_surface(&s.graph, shape) { crate::surfaces::local_surface(&mut s.graph, shape).map(|x| Kind::Surface(Box::new(x))) } else { crate::modifiers::cage(&mut s.graph, shape).map(Kind::Mesh) };
            if let Some(k) = kind {
                s.putty.erase.insert(shape, points(&k, &world));
            }
        }
        if asked("clear") {
            if let Some(mut st) = Stroke::begin(s, shape, DVec3::Y, DVec3::Y, false, false) {
                st.flood(s);
                st.end(s);
            }
        }
    }
}
