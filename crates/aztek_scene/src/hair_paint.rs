//! The Paint Hair Follicles tool: a brush that makes follicles at the places of a U by V grid it passes over, takes them away,
//! trims and lengthens their hairs and sets their attributes. hairFolliclePaint holds its settings and lets a script stamp it.

use std::collections::HashMap;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands};
use glam::{DMat3, DVec2, DVec3};
use serde_json::{json, Value};

use crate::curves;
use crate::deform::f;
use crate::hair::{Hair, System};
use crate::nurbs_nodes::FOLLICLE;
use crate::plug::{NodeId, PlugValue};
use crate::session::Session;
use crate::shading::plug_named;

pub const MODES: [&str; 7] = ["active", "passive", "static", "delete", "edit", "trim", "extend"];

#[derive(Clone, Debug)]
pub struct FolliclePaint {
    pub mode: String,
    pub density: [i64; 2],
    pub points: i64,
    pub length: f64,
    /// For the edit mode: inclination and polar (0 to 1), or any attribute a follicle has.
    pub attribute: String,
    pub value: f64,
    pub radius: f64,
    /// The hair system new follicles go on; when empty, the one the surface already has, the one selected, or a new one.
    pub system: String,
}

impl Default for FolliclePaint {
    fn default() -> Self {
        FolliclePaint { mode: "active".into(), density: [20, 20], points: 6, length: 2.0, attribute: "inclination".into(), value: 0.5, radius: 1.0, system: String::new() }
    }
}

struct Grown {
    follicle: NodeId,
    uv: DVec2,
    at: DVec3,
}

pub struct Stroke {
    skin: NodeId,
    /// The grid's places on the surface, world space.
    slots: Vec<(DVec2, DVec3)>,
    grown: Vec<Grown>,
    hair: Option<System>,
}

fn number(s: &mut Session, id: NodeId, attr: &str) -> f64 {
    plug_named(&s.graph, id, attr).and_then(|p| s.graph.value(&p).ok()).and_then(|v| v.scalar()).unwrap_or(0.0)
}

fn slots(s: &mut Session, skin: NodeId, density: [i64; 2]) -> Vec<(DVec2, DVec3)> {
    let (nu, nv) = (density[0], density[1]);
    let at = |i: i64, n: i64| (i as f64 + 0.5) / n as f64;
    let xf = crate::dag::transform_of(&s.graph, skin);
    let world = crate::rig::world(&mut s.graph, xf);
    if crate::surfaces::is_surface(&s.graph, skin) {
        let Some(f) = crate::surfaces::local_surface(&mut s.graph, skin) else { return Vec::new() };
        let ((ua, ub), (va, vb)) = (f.domain_u(), f.domain_v());
        return (0..nu)
            .flat_map(|i| (0..nv).map(move |j| DVec2::new(at(i, nu), at(j, nv))))
            .map(|uv| (uv, world.transform_point3(f.eval(ua + uv.x * (ub - ua), va + uv.y * (vb - va)))))
            .collect();
    }
    let Some(m) = crate::components::mesh_of(&mut s.graph, skin) else { return Vec::new() };
    let uvs = m.corner_attrs().get::<[f32; 2]>(crate::uv_ops::UV);
    if uvs.is_empty() {
        return Vec::new();
    }
    // Each triangle looks at the grid places its UVs could hold.
    let mut out: HashMap<(i64, i64), DVec3> = HashMap::new();
    for face in (0..m.face_capacity()).filter(|&x| m.face_valid(x)) {
        let c = m.face_corners(face);
        for k in 1..c.len().saturating_sub(1) {
            let t = [c[0], c[k], c[k + 1]];
            let [a, b, d] = t.map(|x| DVec2::new(uvs[x as usize][0] as f64, uvs[x as usize][1] as f64));
            let det = (b - a).perp_dot(d - a);
            if det.abs() < 1e-14 {
                continue;
            }
            let (lo, hi) = (a.min(b).min(d), a.max(b).max(d));
            let span = |l: f64, h: f64, n: i64| ((l * n as f64 - 0.5).ceil().max(0.0) as i64, (h * n as f64 - 0.5).floor().min(n as f64 - 1.0) as i64);
            let ((i0, i1), (j0, j1)) = (span(lo.x, hi.x, nu), span(lo.y, hi.y, nv));
            for i in i0..=i1 {
                for j in j0..=j1 {
                    let q = DVec2::new(at(i, nu), at(j, nv)) - a;
                    let (w1, w2) = (q.perp_dot(d - a) / det, (b - a).perp_dot(q) / det);
                    if w1 < -1e-9 || w2 < -1e-9 || w1 + w2 > 1.0 + 1e-9 {
                        continue;
                    }
                    let p = t.map(|x| m.position(m.corner_point(x)));
                    out.entry((i, j)).or_insert_with(|| world.transform_point3(p[0] * (1.0 - w1 - w2) + p[1] * w1 + p[2] * w2));
                }
            }
        }
    }
    let mut keys: Vec<_> = out.into_iter().collect();
    keys.sort_by_key(|x| x.0);
    keys.into_iter().map(|((i, j), p)| (DVec2::new(at(i, nu), at(j, nv)), p)).collect()
}

/// The follicles on a mesh or surface.
fn growing(s: &mut Session, skin: NodeId) -> Vec<Grown> {
    let g = &s.graph;
    let ids: Vec<NodeId> = g
        .nodes()
        .into_iter()
        .filter(|&id| g.node(id).is_some_and(|n| n.ty().name == FOLLICLE))
        .filter(|&id| ["inputMesh", "inputSurface"].iter().any(|a| plug_named(g, id, a).and_then(|p| g.source(&p)).is_some_and(|p| p.node == skin)))
        .collect();
    ids.into_iter()
        .map(|id| {
            let at = plug_named(&s.graph, id, "outTranslate").and_then(|p| s.graph.value(&p).ok()).map_or(DVec3::ZERO, |v| v.as_vec3());
            Grown { follicle: id, uv: DVec2::new(number(s, id, "parameterU"), number(s, id, "parameterV")), at }
        })
        .collect()
}

fn source_of(s: &Session, id: NodeId, attr: &str) -> Option<NodeId> {
    plug_named(&s.graph, id, attr).and_then(|p| s.graph.source(&p)).map(|p| p.node)
}

/// The hair system a follicle is on.
fn system_of(s: &Session, follicle: NodeId) -> Option<NodeId> {
    source_of(s, follicle, "currentPosition")
}

/// What the brush paints on: the selected meshes and surfaces, and those the selected hair systems and follicles grow on.
pub fn targets(s: &Session) -> Vec<NodeId> {
    let g = &s.graph;
    let mut out = crate::putty::targets(s);
    let picked = |ty: &str| -> Vec<NodeId> { g.selection().iter().filter_map(|&i| crate::dag::shape_of_type(g, i, ty)).collect() };
    let (systems, follicles) = (picked("hairSystem"), picked(FOLLICLE));
    if systems.is_empty() && follicles.is_empty() {
        return out;
    }
    for id in g.nodes().into_iter().filter(|&id| g.node(id).is_some_and(|n| n.ty().name == FOLLICLE)) {
        if follicles.contains(&id) || system_of(s, id).is_some_and(|x| systems.contains(&x)) {
            if let Some(skin) = ["inputMesh", "inputSurface"].iter().find_map(|a| source_of(s, id, a)).filter(|x| !out.contains(x)) {
                out.push(skin);
            }
        }
    }
    out
}

impl Stroke {
    /// Starts a stroke, and the one undo step it is.
    pub fn begin(s: &mut Session, skin: NodeId) -> CmdResult<Stroke> {
        let make = matches!(s.follicle_paint.mode.as_str(), "active" | "passive" | "static");
        let density = s.follicle_paint.density;
        let slots = if make { slots(s, skin, density) } else { Vec::new() };
        if make && slots.is_empty() {
            fail!("Paint Hair Follicles: the surface has no UVs from 0 to 1 to put follicles at");
        }
        let grown = growing(s, skin);
        s.graph.open_chunk("Paint Hair Follicles");
        Ok(Stroke { skin, slots, grown, hair: None })
    }

    pub fn dab(&mut self, s: &mut Session, at: DVec3) -> CmdResult<()> {
        // Making and deleting select things; the surface being painted stays the selection.
        let selected = s.graph.selection().to_vec();
        let r = self.paint(s, at);
        s.graph.select(&selected, crate::graph::SelectMode::Replace);
        r
    }

    fn paint(&mut self, s: &mut Session, at: DVec3) -> CmdResult<()> {
        let k = s.follicle_paint.clone();
        let r = k.radius;
        if matches!(k.mode.as_str(), "active" | "passive" | "static") {
            // Half a place of the grid: nearer than that, a place is taken.
            let half = DVec2::new(0.5 / k.density[0] as f64, 0.5 / k.density[1] as f64);
            let taken = |g: &[Grown], uv: DVec2| g.iter().any(|x| (x.uv - uv).abs().cmplt(half).all());
            let new: Vec<(DVec2, DVec3)> = self.slots.iter().filter(|x| (x.1 - at).length() <= r && !taken(&self.grown, x.0)).copied().collect();
            if new.is_empty() {
                return Ok(());
            }
            if self.hair.is_none() {
                let on = self.system(s, &k.system)?;
                self.hair = Some(System::open(s, on)?);
            }
            let hair = self.hair.as_mut().unwrap();
            let how = match k.mode.as_str() {
                "static" => Some(0),
                "passive" => Some(1),
                _ => None,
            };
            for (uv, p) in new {
                let fs = hair.plant(s, self.skin, uv.x, uv.y, &Hair { points: k.points as usize, length: k.length, how })?;
                if let Some(id) = s.graph.find(&fs)? {
                    self.grown.push(Grown { follicle: id, uv, at: p });
                }
            }
            return Ok(());
        }
        let under: Vec<NodeId> = self.grown.iter().filter(|x| (x.at - at).length() <= r).map(|x| x.follicle).collect();
        for id in under {
            match k.mode.as_str() {
                "delete" => {
                    let mut gone = vec![crate::dag::transform_of(&s.graph, id)];
                    if let Some(p) = plug_named(&s.graph, id, "outCurve") {
                        gone.extend(s.graph.destinations(&p).into_iter().map(|d| crate::dag::transform_of(&s.graph, d.node)));
                    }
                    gone.dedup();
                    let names: Vec<String> = gone.iter().map(|&x| s.graph.path(x)).collect();
                    s.run("delete", json!({"args": names}))?;
                    self.grown.retain(|x| x.follicle != id);
                }
                "trim" | "extend" => {
                    if let Some(shape) = source_of(s, id, "startPosition").filter(|&x| curves::as_curve(&s.graph, x).is_some()) {
                        resize(s, shape, k.points as usize, k.mode == "extend")?;
                    }
                }
                _ => edit(s, id, &k)?,
            }
        }
        Ok(())
    }

    pub fn end(self, s: &mut Session) {
        s.graph.close_chunk();
    }

    fn system(&self, s: &mut Session, name: &str) -> CmdResult<Option<NodeId>> {
        if !name.is_empty() {
            if let Some(h) = s.graph.find(name)?.and_then(|id| crate::hair::hair_shape_of(&s.graph, id)) {
                return Ok(Some(h));
            }
        }
        let has = self.grown.iter().find_map(|x| system_of(s, x.follicle));
        Ok(has.or_else(|| s.graph.selection().iter().find_map(|&id| crate::hair::hair_shape_of(&s.graph, id))))
    }
}

/// Trim and Extend: takes points off a hair's tip, or puts more on in the direction it ends in, until it has `points`.
fn resize(s: &mut Session, shape: NodeId, points: usize, longer: bool) -> CmdResult<()> {
    let Some(c) = curves::local_curve(&mut s.graph, shape) else { return Ok(()) };
    let points = points.max(2);
    let mut cvs = c.cvs.clone();
    if longer && cvs.len() < points {
        let n = cvs.len();
        let step = cvs[n - 1] - cvs[n - 2];
        while cvs.len() < points {
            cvs.push(cvs[cvs.len() - 1] + step);
        }
    } else if !longer && cvs.len() > points {
        cvs.truncate(points);
    } else {
        return Ok(());
    }
    let degree = c.degree.min(cvs.len() - 1);
    let knots = aztek_geo::nurbs::open_knots(cvs.len(), degree);
    curves::set_curve_data(&mut s.graph, shape, aztek_geo::nurbs::NurbsCurve { degree, form: c.form, cvs, knots })
}

fn edit(s: &mut Session, id: NodeId, k: &FolliclePaint) -> CmdResult<()> {
    match k.attribute.as_str() {
        // How far the hair leans from the surface's normal, 1 lying flat, and which way it leans, 0 to 1 once round.
        a @ ("inclination" | "polar") => {
            let Some(shape) = source_of(s, id, "startPosition").and_then(|x| curves::as_curve(&s.graph, x)) else { return Ok(()) };
            let Some(mut c) = curves::local_curve(&mut s.graph, shape) else { return Ok(()) };
            let root = c.cvs[0];
            let along = (c.cvs[c.cvs.len() - 1] - root).normalize_or_zero();
            if along == DVec3::ZERO {
                return Ok(());
            }
            let round = along.y.atan2(along.x);
            let (lean, turn) = if a == "polar" { (along.z.clamp(-1.0, 1.0).acos(), k.value * std::f64::consts::TAU) } else { (k.value * std::f64::consts::FRAC_PI_2, if along.z.abs() > 1.0 - 1e-9 { 0.0 } else { round }) };
            let to = DVec3::new(lean.sin() * turn.cos(), lean.sin() * turn.sin(), lean.cos());
            if to.dot(along) > 1.0 - 1e-12 {
                return Ok(());
            }
            let turn = DMat3::from_quat(glam::DQuat::from_rotation_arc(along, to));
            for p in &mut c.cvs {
                *p = root + turn * (*p - root);
            }
            curves::set_curve_data(&mut s.graph, shape, c)
        }
        a => {
            let Some(p) = plug_named(&s.graph, id, a) else { fail!("Paint Hair Follicles: a follicle has no attribute {a}") };
            let v = match s.graph.value(&p)? {
                PlugValue::Float(_) => json!(k.value),
                _ => json!(k.value.round() as i64),
            };
            let name = format!("{}.{a}", s.graph.path(id));
            s.run("setAttr", json!({"args": [name, v]}))?;
            Ok(())
        }
    }
}

fn text<'a>(a: &'a Args, flag: &str) -> Option<&'a str> {
    a.get(flag).and_then(Value::as_str)
}

fn command(s: &mut Session, a: &Args) -> CmdResult {
    let k = &s.follicle_paint;
    if a.bool("query") {
        let Some(q) = a.get("queried").and_then(Value::as_array).and_then(|q| q.first()).and_then(Value::as_str) else { fail!("hairFolliclePaint: name what to ask about") };
        return Ok(match q {
            "mode" => json!(k.mode),
            "uDensity" => json!(k.density[0]),
            "vDensity" => json!(k.density[1]),
            "pointsPerHair" => json!(k.points),
            "length" => json!(k.length),
            "attribute" => json!(k.attribute),
            "value" => json!(k.value),
            "radius" => json!(k.radius),
            "hairSystem" => json!(k.system),
            _ => Value::Null,
        });
    }
    let mut k = k.clone();
    if let Some(m) = text(a, "mode") {
        let Some(m) = MODES.iter().find(|x| x.eq_ignore_ascii_case(m)) else { fail!("hairFolliclePaint: the mode is one of {}", MODES.join(", ")) };
        k.mode = m.to_string();
    }
    k.density = [a.int("uDensity", k.density[0]).clamp(1, 1000), a.int("vDensity", k.density[1]).clamp(1, 1000)];
    k.points = a.int("pointsPerHair", k.points).clamp(2, 200);
    k.length = a.float("length", k.length).max(1e-4);
    k.value = a.float("value", k.value);
    k.radius = a.float("radius", k.radius).max(1e-4);
    if let Some(x) = text(a, "attribute") {
        k.attribute = x.to_string();
    }
    if let Some(x) = text(a, "hairSystem") {
        k.system = x.to_string();
    }
    s.follicle_paint = k;
    let Some(at) = a.get("at") else { return Ok(Value::Null) };
    let mut n = Vec::new();
    curves::flat_numbers(at, &mut n);
    let names = a.named();
    let skins = if names.is_empty() {
        targets(s)
    } else {
        let mut out = Vec::new();
        for x in &names {
            let Some(id) = s.graph.find(x)? else { fail!("hairFolliclePaint: no object {x}") };
            out.extend(crate::surfaces::as_surface(&s.graph, id).or_else(|| crate::components::as_mesh(&s.graph, id)));
        }
        out
    };
    if skins.is_empty() || n.len() % 3 != 0 {
        fail!("hairFolliclePaint: -at takes points of three numbers, on a mesh or a NURBS surface");
    }
    let mut made = Vec::new();
    for skin in skins {
        let mut st = Stroke::begin(s, skin)?;
        let r = n.chunks(3).try_for_each(|p| st.dab(s, DVec3::new(p[0], p[1], p[2])));
        made.extend(st.grown.iter().map(|x| s.graph.path(x.follicle)));
        st.end(s);
        r?;
    }
    Ok(json!(made))
}

pub fn register(c: &mut Commands<Session>) {
    c.register(
        CommandDef::<Session>::new(
            "hairFolliclePaint",
            "The Paint Hair Follicles tool's settings, and with -at a dab of it at each point on the meshes or NURBS surfaces given (or selected). Returns the follicles on them after it.",
            command,
        )
        .positional("meshes or NURBS surfaces (the selection when none)")
        .flag(f("mode", "m", ArgType::String, "active, passive or static (make follicles of that kind), delete, edit, trim or extend."))
        .flag(f("uDensity", "ud", ArgType::Int, "Places for follicles across U (20)."))
        .flag(f("vDensity", "vd", ArgType::Int, "Places for follicles across V (20)."))
        .flag(f("pointsPerHair", "pph", ArgType::Int, "Points on a new hair, and what trim and extend go to (6)."))
        .flag(f("length", "len", ArgType::Float, "How long a new hair is (2)."))
        .flag(f("attribute", "atr", ArgType::String, "What edit sets: inclination or polar, from 0 to 1, or an attribute of the follicle."))
        .flag(f("value", "v", ArgType::Float, "The value edit sets (0.5)."))
        .flag(f("radius", "r", ArgType::Float, "The brush's radius (1)."))
        .flag(f("hairSystem", "hs", ArgType::String, "The hair system new follicles go on. Empty: the one the surface has, the one selected, or a new one."))
        .flag(f("at", "p", ArgType::Any, "Points to dab at, world space.").multi(3))
        .flag(f("query", "q", ArgType::Bool, "Asks for a setting."))
        .flag(f("edit", "e", ArgType::Bool, "Sets settings, as without it."))
        .flag(f("queried", "", ArgType::List, "What -q asks for.")),
    );
}
