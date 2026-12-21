//! Deformers as the reference makes them from the Deform menu: nonlinear deformers (bend, twist, squash, flare, sine, wave)
//! with their handles, clusters, and blend shapes. Each sits in the mesh's history like a skinCluster. The other
//! deformers build on what is here: `deform_lattice`, `deform_soft`, `deform_mush`, `deform_wrap`, `deform_wire`, and
//! the general commands in `deform_cmds`.
//!
//! A node holds one mesh, so a deformer on several meshes is one chain node per mesh: the first is the leader, the
//! others have the leader's settings connected into theirs and read as one deformer through `group`.

use std::any::Any;
use std::sync::Arc;

use aztek_geo::Mesh;
use aztek_ops::{fail, ArgType, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat4, DVec3};
use serde_json::{json, Value};

use crate::attr_defs::{float_attr_short, mesh_attr, STORED_FLAGS};
use crate::components::{self, ComponentMode};
use crate::graph::{Graph, SelectMode};
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::rig::{world, JsonData};
use crate::session::Session;
use crate::transform::Transform;

pub(crate) fn plug(n: NodeId, a: usize) -> PlugRef {
    PlugRef::new(n, a as i32)
}

pub(crate) fn data_attr(name: &str, short: &str, doc: &str) -> AttrDef {
    AttrDef {
        name: name.into(),
        short_name: short.into(),
        ty: PlugType::Data,
        default_value: PlugValue::Data(None),
        flags: flags::INPUT | flags::STORABLE | flags::HIDDEN,
        doc: doc.into(),
        ..Default::default()
    }
}

pub(crate) fn matrix_in(name: &str, short: &str, doc: &str) -> AttrDef {
    AttrDef {
        name: name.into(),
        short_name: short.into(),
        ty: PlugType::Matrix,
        default_value: PlugValue::Matrix(DMat4::IDENTITY),
        flags: flags::INPUT | flags::HIDDEN,
        doc: doc.into(),
        ..Default::default()
    }
}

/// An integer setting with a short name.
pub(crate) fn int_attr(name: &str, short: &str, def: i64, doc: &str, lo: Option<f64>) -> AttrDef {
    AttrDef {
        name: name.into(),
        short_name: short.into(),
        ty: PlugType::Int,
        default_value: PlugValue::Int(def),
        flags: STORED_FLAGS | flags::KEYABLE,
        doc: doc.into(),
        min_value: lo,
        ..Default::default()
    }
}

pub(crate) fn json_of(d: &NodeData, attr: usize) -> Value {
    match d.value(attr) {
        PlugValue::Data(Some(x)) => x.as_any().downcast_ref::<JsonData>().map(|j| j.0.clone()).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

pub(crate) fn mat_json(m: &DMat4) -> Value {
    json!(m.to_cols_array().to_vec())
}

pub(crate) fn mat_from(v: &Value) -> DMat4 {
    let a: Vec<f64> = v.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    if a.len() == 16 {
        DMat4::from_cols_array(&a.try_into().unwrap())
    } else {
        DMat4::IDENTITY
    }
}

// Shared deformer plugs.
pub(crate) const IN: usize = 0;
pub(crate) const OUT: usize = 1;
pub(crate) const ENVELOPE: usize = 2;
pub(crate) const DATA: usize = 3;
pub(crate) const HANDLE: usize = 4;
/// Per-point weights (Floats); none means 1 everywhere.
pub(crate) const WEIGHTS: usize = 5;
/// World matrix of the mesh's transform. The older deformers keep theirs in deformerData from when they were made.
pub(crate) const GEOM: usize = 6;
/// Connected from the deformer's set (cluster1Set).
pub(crate) const DEFORMER_SET: usize = 7;
/// input[].componentTagExpression: the points it names are the deformer's (empty: its set decides).
pub(crate) const COMPONENT_TAGS: usize = 8;
/// weightFunction: a falloff's weights, times the painted ones.
pub(crate) const WEIGHT_FUNCTION: usize = 9;
pub(crate) const BASE_COUNT: usize = 10;

/// The kinds of the reference's nonlinear deformer, as `nonLinear -type` names them.
pub const NONLINEAR: &[&str] = &["bend", "twist", "squash", "flare", "sine", "wave"];

/// Each kind: its handle shape's type and its settings (long name, short name, default), as the reference has them on
/// the shape and adds them to the nonLinear node.
pub const NONLINEAR_PARAMS: &[(&str, &str, &[(&str, &str, f64)])] = &[
    ("bend", "deformBend", &[("curvature", "cur", 0.0), ("lowBound", "lb", -1.0), ("highBound", "hb", 1.0)]),
    ("twist", "deformTwist", &[("startAngle", "sa", 0.0), ("endAngle", "ea", 0.0), ("lowBound", "lb", -1.0), ("highBound", "hb", 1.0)]),
    ("squash", "deformSquash", &[("factor", "fac", 0.0), ("expand", "exp", 1.0), ("maxExpandPos", "mp", 0.5), ("startSmoothness", "ss", 0.0), ("endSmoothness", "es", 0.0), ("lowBound", "lb", -1.0), ("highBound", "hb", 1.0)]),
    ("flare", "deformFlare", &[("startFlareX", "sfx", 1.0), ("startFlareZ", "sfz", 1.0), ("endFlareX", "efx", 1.0), ("endFlareZ", "efz", 1.0), ("curve", "crv", 0.0), ("lowBound", "lb", -1.0), ("highBound", "hb", 1.0)]),
    ("sine", "deformSine", &[("amplitude", "amp", 0.0), ("wavelength", "wav", 2.0), ("offset", "off", 0.0), ("dropoff", "dr", 0.0), ("lowBound", "lb", -1.0), ("highBound", "hb", 1.0)]),
    ("wave", "deformWave", &[("amplitude", "amp", 0.0), ("wavelength", "wav", 1.0), ("offset", "off", 0.0), ("dropoff", "dr", 0.0), ("dropoffPosition", "dp", 0.0), ("minRadius", "mnr", 0.0), ("maxRadius", "mxr", 1.0)]),
];

fn params_of(kind: &str) -> Option<&'static (&'static str, &'static str, &'static [(&'static str, &'static str, f64)])> {
    NONLINEAR_PARAMS.iter().find(|k| k.0 == kind)
}

/// Which kind a nonLinear node is: the one whose settings it has.
fn kind_index(t: &NodeType) -> Option<usize> {
    NONLINEAR_PARAMS.iter().position(|(_, _, ps)| ps.iter().all(|(n, _, _)| t.attr_index(n).is_some()))
}

/// A nonLinear node's kind (bend, twist...).
pub fn nonlinear_kind(g: &Graph, n: NodeId) -> Option<&'static str> {
    let t = g.node(n)?.type_arc().clone();
    t.is_a("nonLinear").then(|| kind_index(&t)).flatten().map(|k| NONLINEAR_PARAMS[k].0)
}

/// What a handle shape draws as: a nonlinear kind, cluster, or sculpt.
pub fn handle_shape_kind(shape_type: &str) -> Option<&'static str> {
    if let Some(k) = NONLINEAR_PARAMS.iter().find(|k| k.1 == shape_type) {
        return Some(k.0);
    }
    match shape_type {
        "clusterHandle" => Some("cluster"),
        "implicitSphere" => Some("sculpt"),
        "textureDeformerHandle" => Some("textureDeformer"),
        _ => None,
    }
}

/// A nonlinear kind's settings on a nonLinear node, as the reference adds them there.
pub(crate) fn add_nonlinear_attrs(g: &mut Graph, n: NodeId, kind: &str) -> CmdResult<()> {
    let Some((_, _, ps)) = params_of(kind) else { fail!("nonLinear: type must be one of {}", NONLINEAR.join(", ")) };
    for (name, short, def) in ps.iter() {
        if g.node(n).is_some_and(|x| x.ty().attr_index(name).is_some()) {
            continue;
        }
        let mut a = float_attr_short(name, short, *def, "", None, None);
        a.flags |= flags::USER | flags::INPUT | flags::STORABLE | flags::KEYABLE;
        a.unit = crate::unit_tables::attr_unit("nonLinear", name);
        g.add_attr(n, a)?;
    }
    Ok(())
}

/// A nonLinear's settings into its handle shape's, as the reference connects them.
pub fn link_handle_shape(g: &mut Graph, n: NodeId) -> CmdResult<()> {
    let Some(kind) = nonlinear_kind(g, n) else { return Ok(()) };
    let Some(h) = g.source(&plug(n, HANDLE)).map(|s| s.node) else { return Ok(()) };
    let Some(shape) = g.children(h).iter().copied().find(|&c| g.node(c).is_some_and(|x| x.ty().is_a("deformFunc"))) else { return Ok(()) };
    let (_, _, ps) = params_of(kind).unwrap();
    for (name, _, _) in ps.iter() {
        let (Some(a), Some(b)) = (g.node(n).and_then(|x| x.ty().attr_index(name)), g.node(shape).and_then(|x| x.ty().attr_index(name))) else { continue };
        if g.source(&plug(shape, b)).is_none() {
            g.connect(&plug(n, a), &plug(shape, b), false)?;
        }
    }
    Ok(())
}

/// The deformers that bind what they deform and lock its transform for as long as they do: the skinCluster today.
/// A binding deformer added later belongs here too, so Delete History frees the transform along with it (#207).
pub fn locks_transform(type_name: &str) -> bool {
    matches!(type_name, "skinCluster")
}

pub fn is_deformer(type_name: &str) -> bool {
    type_name == "nonLinear" || NONLINEAR.contains(&type_name) || matches!(type_name, "cluster" | "blendShape" | "ffd" | "softMod" | "deltaMush" | "tension" | "wrap" | "wire") || crate::deform_extra::TYPES.contains(&type_name) || matches!(type_name, "cloth" | "nCloth")
}

/// Heavy per-point data: weights, rest points, lattice mappings, wrap bindings. A flat list of numbers.
#[derive(Debug, Clone, Default)]
pub struct Floats(pub Vec<f64>);

impl crate::plug::Data for Floats {
    fn kind(&self) -> &str {
        "deformFloats"
    }
    fn to_json(&self) -> Value {
        json!({"kind": "deformFloats", "values": self.0})
    }
    fn bytes(&self) -> usize {
        self.0.len() * 8
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn floats_of(d: &NodeData, attr: usize) -> Option<&Floats> {
    match d.value(attr) {
        PlugValue::Data(Some(x)) => x.as_any().downcast_ref::<Floats>(),
        _ => None,
    }
}

pub(crate) fn set_floats(g: &mut Graph, n: NodeId, attr: usize, v: Vec<f64>) -> CmdResult<()> {
    g.set_value(plug(n, attr), PlugValue::Data(Some(Arc::new(Floats(v)))))?;
    Ok(())
}

/// Flattens points to x, y, z, x, y, z...
pub(crate) fn flat(points: &[DVec3]) -> Vec<f64> {
    points.iter().flat_map(|p| [p.x, p.y, p.z]).collect()
}

pub(crate) fn unflat(v: &[f64]) -> Vec<DVec3> {
    v.chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

/// A deformer's weight per point: its painted weights, limited to the points its componentTagExpression names, times
/// its weightFunction's. Borrowed as they are when neither is set.
pub(crate) fn weights_of<'a>(d: &'a NodeData, m: &Mesh) -> Option<std::borrow::Cow<'a, Floats>> {
    let base = floats_of(d, WEIGHTS);
    let expr = match d.value(COMPONENT_TAGS) {
        PlugValue::String(s) => s.as_str(),
        _ => "",
    };
    let members = crate::component_tags::points(m, expr);
    let function = crate::falloff::function_of(d.value(WEIGHT_FUNCTION));
    if members.is_none() && function.is_none() {
        return base.map(std::borrow::Cow::Borrowed);
    }
    let n = m.point_capacity() as usize;
    let mut w: Vec<f64> = (0..n).map(|p| base.map_or(1.0, |b| b.0.get(p).copied().unwrap_or(0.0))).collect();
    if let Some(on) = &members {
        for (p, x) in w.iter_mut().enumerate() {
            if !on.get(p).copied().unwrap_or(false) {
                *x = 0.0;
            }
        }
    }
    if let Some(f) = function {
        let cx = crate::falloff::Cx { mesh: m, geom: d.matrix(GEOM), members: members.as_deref() };
        for (x, y) in w.iter_mut().zip(f.weights(&cx)) {
            *x *= y;
        }
    }
    Some(std::borrow::Cow::Owned(Floats(w)))
}

/// A point's weight: its entry times the envelope.
pub(crate) fn weight_at(weights: Option<&Floats>, p: u32, env: f64) -> f64 {
    weights.map_or(1.0, |w| w.0.get(p as usize).copied().unwrap_or(0.0)) * env
}

/// The mesh's points through f in the handle's space: p -> G^-1 H f(H^-1 G p).
fn through_handle(m: &mut Mesh, geom: &DMat4, handle: &DMat4, env: f64, weights: Option<&Floats>, f: impl Fn(DVec3) -> DVec3) {
    let to_h = handle.inverse() * *geom;
    let back = geom.inverse() * *handle;
    for p in 0..m.point_capacity() {
        if !m.point_valid(p) {
            continue;
        }
        let w = weight_at(weights, p, env);
        if w == 0.0 {
            continue;
        }
        let rest = m.position(p);
        let moved = back.transform_point3(f(to_h.transform_point3(rest)));
        m.set_position(p, rest + (moved - rest) * w);
    }
}

/// The reference's nonLinear: one type for every kind, which the settings added to it say.
pub struct NonLinear;

fn nonlinear(kind: usize, a: f64, b: f64, c: f64, d: f64, e: f64, lo: f64, hi: f64, p: DVec3) -> DVec3 {
    let span = (hi - lo).max(1e-9);
    match kind {
        0 => {
            // bend: curvature a (radians per unit) about Z.
            let curv = a;
            if curv.abs() < 1e-9 {
                return p;
            }
            let r = 1.0 / curv;
            let yc = p.y.clamp(lo, hi);
            let th = curv * yc;
            let (s, co) = th.sin_cos();
            let centre = DVec3::new(r - r * co, r * s, 0.0);
            let n = DVec3::new(co, -s, 0.0);
            let t = DVec3::new(s, co, 0.0);
            centre + n * p.x + t * (p.y - yc) + DVec3::Z * p.z
        }
        1 => {
            // twist: start angle a at the low bound to end angle b at the high one, degrees, about Y.
            let t = ((p.y - lo) / span).clamp(0.0, 1.0);
            let ang = a + (b - a) * t;
            let (s, co) = ang.sin_cos();
            DVec3::new(p.x * co + p.z * s, p.y, -p.x * s + p.z * co)
        }
        2 => {
            // squash: factor a along Y, bulging by expand b in XZ.
            let t = ((p.y - lo) / span).clamp(0.0, 1.0);
            let sy = 1.0 + a;
            let mid = (lo + hi) * 0.5;
            let y = if p.y >= lo && p.y <= hi { mid + (p.y - mid) * sy } else if p.y < lo { mid + (lo - mid) * sy + (p.y - lo) } else { mid + (hi - mid) * sy + (p.y - hi) };
            let bulge = 1.0 + (1.0 / sy.max(0.05).sqrt() - 1.0) * b * 4.0 * t * (1.0 - t);
            DVec3::new(p.x * bulge, y, p.z * bulge)
        }
        3 => {
            // flare: X scale from a to b, Z scale from d to e, c the curve.
            let t = ((p.y - lo) / span).clamp(0.0, 1.0);
            let curve = c * (std::f64::consts::PI * t).sin();
            let sx = a + (b - a) * t + curve;
            let sz = d + (e - d) * t + curve;
            DVec3::new(p.x * sx, p.y, p.z * sz)
        }
        4 => {
            // sine: amplitude a, wavelength b, offset c along Y, displacing X.
            if p.y < lo || p.y > hi {
                return p;
            }
            let wl = b.max(1e-6);
            DVec3::new(p.x + a * (std::f64::consts::TAU * p.y / wl + c).sin(), p.y, p.z)
        }
        _ => {
            // wave: rings in XZ, amplitude a, wavelength b, offset c, out to the high bound.
            let r = (p.x * p.x + p.z * p.z).sqrt();
            if r > hi.abs().max(1e-6) {
                return p;
            }
            let wl = b.max(1e-6);
            DVec3::new(p.x, p.y + a * (std::f64::consts::TAU * r / wl + c).sin(), p.z)
        }
    }
}

impl NodeBehavior for NonLinear {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(IN).cloned() else {
            d.set_output(OUT, PlugValue::Mesh(None));
            return;
        };
        let data = json_of(d, DATA);
        let geom = mat_from(data.get("geom").unwrap_or(&Value::Null));
        let handle = d.matrix(HANDLE);
        let t = d.ty().clone();
        let Some(kind) = kind_index(&t) else {
            d.set_output(OUT, PlugValue::Mesh(Some(input)));
            return;
        };
        let get = |name: &str, def: f64| t.attr_index(name).map_or(def, |i| d.float(i));
        // The settings each kind's function takes, in its order.
        let (a, b, c, dd, ee, lo, hi) = match kind {
            0 => (get("curvature", 0.0), 0.0, 0.0, 0.0, 0.0, get("lowBound", -1.0), get("highBound", 1.0)),
            1 => (get("startAngle", 0.0), get("endAngle", 0.0), 0.0, 0.0, 0.0, get("lowBound", -1.0), get("highBound", 1.0)),
            2 => (get("factor", 0.0), get("expand", 1.0), 0.0, 0.0, 0.0, get("lowBound", -1.0), get("highBound", 1.0)),
            3 => (get("startFlareX", 1.0), get("endFlareX", 1.0), get("curve", 0.0), get("startFlareZ", 1.0), get("endFlareZ", 1.0), get("lowBound", -1.0), get("highBound", 1.0)),
            4 => (get("amplitude", 0.0), get("wavelength", 2.0), get("offset", 0.0), 0.0, 0.0, get("lowBound", -1.0), get("highBound", 1.0)),
            _ => (get("amplitude", 0.0), get("wavelength", 1.0), get("offset", 0.0), 0.0, 0.0, get("minRadius", 0.0), get("maxRadius", 1.0)),
        };
        let mut m = (*input).clone();
        let weights_owned = weights_of(d, &input);
        through_handle(&mut m, &geom, &handle, d.float(ENVELOPE), weights_owned.as_deref(), |p| nonlinear(kind, a, b, c, dd, ee, lo, hi, p));
        d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct Cluster;

impl NodeBehavior for Cluster {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(IN).cloned() else {
            d.set_output(OUT, PlugValue::Mesh(None));
            return;
        };
        let data = json_of(d, DATA);
        let geom = mat_from(data.get("geom").unwrap_or(&Value::Null));
        let bind = mat_from(data.get("bindPre").unwrap_or(&Value::Null));
        let weights_owned = weights_of(d, &input);
        let weights = weights_owned.as_deref();
        // Files from before weightList keep the weights in deformerData.
        let old: Vec<f64> = data.get("weights").and_then(Value::as_array).map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect()).unwrap_or_default();
        // Relative: only the handle's own transform, not its parents'.
        let t = d.ty().clone();
        let relative = t.attr_index("relative").is_some_and(|i| d.bool(i));
        let driver = match t.attr_index("weightedMatrix") {
            Some(i) if relative => d.matrix(i),
            _ => d.matrix(HANDLE),
        };
        let h = driver * bind;
        let mut m = (*input).clone();
        let gi = geom.inverse();
        let env = d.float(ENVELOPE);
        for p in 0..m.point_capacity() {
            let w = if weights.is_some() || old.is_empty() { weight_at(weights, p, env) } else { old.get(p as usize).copied().unwrap_or(0.0) * env };
            if w == 0.0 || !m.point_valid(p) {
                continue;
            }
            let rest = m.position(p);
            let moved = gi.transform_point3(h.transform_point3(geom.transform_point3(rest)));
            m.set_position(p, rest + (moved - rest) * w);
        }
        d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A deformer's handle shape: it only follows its transform, which the deformer reads.
#[derive(Default)]
pub struct HandleShape;
impl NodeBehavior for HandleShape {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        crate::transform::Shape::compute_matrices(d);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // The handles' shapes, as the reference has them under each handle's transform.
        let shape = types::find("shape").expect("shape");
        let df = types::register_type(NodeType {
            name: "deformFunc".into(),
            base: Some(shape.clone()),
            dag: true,
            icon: "axis-y".into(),
            doc: "A nonlinear deformer's handle shape: the deformation's settings, drawn at its transform.".into(),
            own_attrs: vec![
                data_attr("deformerData", "dd", "The settings, for the nonLinear node; the reference connects it there."),
                float_attr_short("handleWidth", "hw", 1.0, "How wide the handle draws.", Some(0.0), None),
            ],
            ..Default::default()
        })
        .expect("deformFunc");
        for (kind, shape_type, ps) in NONLINEAR_PARAMS {
            let own: Vec<AttrDef> = ps
                .iter()
                .map(|(n, sh, def)| {
                    let mut a = float_attr_short(n, sh, *def, "", None, None);
                    a.flags |= flags::KEYABLE;
                    a.unit = crate::unit_tables::attr_unit("nonLinear", n);
                    a
                })
                .collect();
            types::register_type(NodeType {
                name: shape_type.to_string(),
                base: Some(df.clone()),
                dag: true,
                doc: format!("The {kind} handle's shape: its settings, from the nonLinear node, and its drawing."),
                own_attrs: own,
                create: Some(Arc::new(|| Box::<HandleShape>::default())),
                ..Default::default()
            })
            .expect(shape_type);
        }
        let mut origin = crate::attr_defs::vec3_attr("origin", "or", DVec3::ZERO, STORED_FLAGS, "Where the handle draws, object space.");
        origin.child_short = ["ox".into(), "oy".into(), "oz".into()];
        types::register_type(NodeType {
            name: "clusterHandle".into(),
            base: Some(shape.clone()),
            dag: true,
            icon: "circle-letter-c".into(),
            doc: "A cluster's handle shape, drawn at its origin; the cluster follows its transform.".into(),
            own_attrs: vec![
                origin,
                AttrDef { name: "weightedNode".into(), short_name: "wn".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: flags::INPUT | flags::HIDDEN | flags::MESSAGE, doc: "The node whose transform weights the cluster.".into(), ..Default::default() },
            ],
            create: Some(Arc::new(|| Box::<HandleShape>::default())),
            ..Default::default()
        })
        .expect("clusterHandle");
        types::register_type(NodeType {
            name: "textureDeformerHandle".into(),
            base: Some(shape.clone()),
            dag: true,
            icon: "wave-sine".into(),
            doc: "A texture deformer's handle shape: the deformer moves points along its up axis, and samples world space through it.".into(),
            own_attrs: vec![],
            create: Some(Arc::new(|| Box::<HandleShape>::default())),
            ..Default::default()
        })
        .expect("textureDeformerHandle");
        types::register_type(NodeType {
            name: "implicitSphere".into(),
            base: Some(shape),
            dag: true,
            icon: "sphere".into(),
            doc: "A sphere for a sculpt deformer to push points with.".into(),
            own_attrs: vec![float_attr_short("radius", "rad", 1.0, "The sphere's radius.", Some(0.0), None)],
            create: Some(Arc::new(|| Box::<HandleShape>::default())),
            ..Default::default()
        })
        .expect("implicitSphere");
        let shared = |extra: Vec<AttrDef>| {
            let mut v = vec![
                mesh_attr("inputPolymesh", "ip", flags::INPUT | flags::HIDDEN, "The mesh before the deformer."),
                mesh_attr("output", "out", flags::OUTPUT | flags::HIDDEN, "The deformed mesh."),
                float_attr_short("envelope", "en", 1.0, "How much of the deformation applies.", Some(0.0), Some(1.0)),
                data_attr("deformerData", "dd", "Bind matrices and weights."),
                matrix_in("handleMatrix", "hm", "The handle's world matrix."),
                data_attr("weightList", "wl", "Each point's weight (percent)."),
                matrix_in("geomMatrix", "gm", "World matrix of the deformed mesh."),
                AttrDef { flags: flags::INPUT | flags::HIDDEN, ..float_attr_short("deformerSet", "dfs", 0.0, "The deformer's set of points, connected from it.", None, None) },
                AttrDef {
                    name: "componentTagExpression".into(),
                    short_name: "gtg".into(),
                    ty: PlugType::String,
                    default_value: PlugValue::String(String::new()),
                    flags: STORED_FLAGS | flags::HIDDEN,
                    doc: "The component tags the deformer acts on (*, tagA+tagB, !tagC...); empty: its set's points.".into(),
                    ..Default::default()
                },
                AttrDef {
                    name: "weightFunction".into(),
                    short_name: "wfl".into(),
                    ty: PlugType::Data,
                    default_value: PlugValue::Data(None),
                    flags: flags::INPUT | flags::HIDDEN,
                    doc: "A falloff's weights, from its outputWeightFunction; they multiply the painted weights.".into(),
                    ..Default::default()
                },
            ];
            v.extend(extra);
            v
        };
        crate::plug::data::register_kind("deformFloats", Arc::new(|j| Ok(Arc::new(Floats(j.get("values").and_then(Value::as_array).map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect()).unwrap_or_default())) as Arc<dyn crate::plug::Data>)));
        let gf = types::register_type(NodeType { name: "geometryFilter".into(), icon: "wave-sine".into(), doc: "What every deformer is: a mesh in, the deformed mesh out.".into(), own_attrs: shared(vec![]), ..Default::default() }).expect("geometryFilter");
        crate::deform_lattice::register_types(gf.clone());
        crate::deform_soft::register_types(gf.clone());
        crate::deform_mush::register_types(gf.clone());
        crate::deform_wrap::register_types(gf.clone());
        crate::deform_wire::register_types(gf.clone());
        crate::deform_blend::register_types(gf.clone());
        crate::deform_extra::register_types(gf.clone());
        crate::dynamics::register_cloth(gf.clone());
        types::register_type(NodeType {
            name: "nonLinear".into(),
            base: Some(gf.clone()),
            icon: "wave-sine".into(),
            doc: "A nonlinear deformer: the mesh bends, twists, squashes, flares or waves in its handle's frame, as the settings added to it say.".into(),
            create: Some(Arc::new(|| Box::new(NonLinear))),
            ..Default::default()
        })
        .expect("nonLinear");
        types::register_type(NodeType {
            name: "cluster".into(),
            base: Some(gf.clone()),
            icon: "circle-letter-c".into(),
            doc: "Points that follow a handle, each by its weight.".into(),
            own_attrs: vec![
                AttrDef { short_name: "rel".into(), ..crate::attr_defs::bool_attr("relative", false, "Only the handle's own transform moves the points, not its parents'.") },
                AttrDef { short_name: "wt".into(), ..crate::attr_defs::matrix_attr("weightedMatrix", flags::INPUT | flags::HIDDEN, "The handle's own matrix, for relative.") },
            ],
            create: Some(Arc::new(|| Box::new(Cluster))),
            ..Default::default()
        })
        .expect("cluster");
    });
}

/// Where in the chain a new deformer goes: nearest the mesh (the reference's -after), just above the deformer nearest the mesh
/// (-before), or above every deformer (-frontOfChain).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    After,
    Before,
    Front,
}

impl Place {
    pub(crate) fn from_args(a: &aztek_ops::Args) -> Place {
        if a.bool("frontOfChain") {
            Place::Front
        } else if a.bool("before") {
            Place::Before
        } else {
            Place::After
        }
    }
}

/// Puts a deformer node at the bottom of the mesh's chain.
pub(crate) fn insert(g: &mut Graph, mesh: NodeId, ty: &str, name: &str) -> CmdResult<NodeId> {
    insert_at(g, mesh, ty, name, Place::After)
}

pub(crate) fn insert_at(g: &mut Graph, mesh: NodeId, ty: &str, name: &str, place: Place) -> CmdResult<NodeId> {
    let t = types::find(ty).unwrap();
    let (mut base, mut src) = crate::history::upstream(g, mesh)?;
    if place != Place::After {
        let chain: Vec<NodeId> = crate::history::history_of(g, mesh).into_iter().filter(|&h| g.node(h).is_some_and(|n| crate::rig::is_rig_chain_node(n.ty().name.as_str()))).collect();
        let target = if place == Place::Before { chain.first() } else { chain.last() };
        if let Some(&d) = target {
            if let Some(up) = g.source(&plug(d, IN)) {
                base = plug(d, IN);
                src = up;
            }
        }
    }
    let src = crate::deform_sets::orig_source(g, mesh, src)?;
    let n = g.create_node(&t, name, NO_NODE, true)?;
    g.disconnect(&base);
    g.connect(&src, &plug(n, IN), false)?;
    g.connect(&plug(n, OUT), &base, false)?;
    let xf = crate::dag::transform_of(g, mesh);
    g.connect(&plug(xf, Transform::WORLD_MATRIX), &plug(n, GEOM), false)?;
    crate::deform_sets::make_set(g, n, mesh)?;
    Ok(n)
}

/// Moves a node already in a mesh's chain to another place in it: Before just above the deformer nearest the mesh,
/// Front above every other, After nearest the mesh.
pub(crate) fn relocate(g: &mut Graph, mesh: NodeId, n: NodeId, place: Place) -> CmdResult<()> {
    splice(g, n)?;
    let (mut base, mut src) = crate::history::upstream(g, mesh)?;
    if place != Place::After {
        let chain: Vec<NodeId> = crate::history::history_of(g, mesh).into_iter().filter(|&h| h != n && g.node(h).is_some_and(|x| crate::rig::is_rig_chain_node(x.ty().name.as_str()))).collect();
        let target = if place == Place::Before { chain.first() } else { chain.last() };
        if let Some(&d) = target {
            if let Some(up) = g.source(&plug(d, IN)) {
                base = plug(d, IN);
                src = up;
            }
        }
    }
    let src = crate::deform_sets::orig_source(g, mesh, src)?;
    g.disconnect(&base);
    g.connect(&src, &plug(n, IN), false)?;
    g.connect(&plug(n, OUT), &base, false)?;
    Ok(())
}

/// A new deformer's input, evaluated.
pub(crate) fn input_mesh(g: &mut Graph, n: NodeId) -> Option<Arc<Mesh>> {
    g.evaluate();
    g.node(n)?.data().mesh(IN).cloned()
}

/// Limits a new deformer to some points: 1 on those and 0 elsewhere, and only those in its deformer set. None leaves all in.
pub(crate) fn limit_to(g: &mut Graph, n: NodeId, capacity: u32, pts: &Option<Vec<u32>>) -> CmdResult<()> {
    if let Some(w) = weights_for(capacity, pts) {
        set_floats(g, n, WEIGHTS, w)?;
    }
    if let (Some(ids), Some(mesh)) = (pts, mesh_fed_by(g, n)) {
        crate::deform_sets::replace_members(g, n, mesh, ids)?;
    }
    Ok(())
}

/// Weights for a deformer limited to some points: 1 on those, 0 elsewhere. None when all points are in.
pub(crate) fn weights_for(capacity: u32, pts: &Option<Vec<u32>>) -> Option<Vec<f64>> {
    pts.as_ref().map(|v| {
        let mut w = vec![0.0; capacity as usize];
        for &p in v {
            if let Some(x) = w.get_mut(p as usize) {
                *x = 1.0;
            }
        }
        w
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// One deformer over several meshes

/// Connects leader's settings into follower's, so the two read as one deformer.
pub(crate) fn link_follower(g: &mut Graph, leader: NodeId, follower: NodeId) -> CmdResult<()> {
    crate::deform_sets::merge_sets(g, leader, follower)?;
    // A nonLinear's settings are added to it: the follower takes the leader's kind.
    if let Some(kind) = nonlinear_kind(g, leader) {
        add_nonlinear_attrs(g, follower, kind)?;
    }
    let attrs: Vec<(usize, bool)> = g.node(leader).unwrap().ty().attrs.iter().enumerate().map(|(i, a)| (i, a.is_array() || a.has(flags::HIDDEN) || !a.has(flags::INPUT) || a.ty == PlugType::Mesh || a.ty == PlugType::Data || a.ty == PlugType::Matrix)).collect();
    let count = g.node(follower).map_or(0, |n| n.ty().attrs.len());
    for (i, skip) in attrs {
        if !skip && i < count {
            g.connect(&plug(leader, i), &plug(follower, i), false)?;
        }
    }
    Ok(())
}

/// The first node of a deformer's group.
pub fn leader_of(g: &Graph, n: NodeId) -> NodeId {
    match g.source(&plug(n, ENVELOPE)) {
        Some(s) if g.node(s.node).zip(g.node(n)).is_some_and(|(a, b)| a.ty().name == b.ty().name) => s.node,
        _ => n,
    }
}

/// The deformer's nodes, the leader first.
pub(crate) fn group(g: &Graph, n: NodeId) -> Vec<NodeId> {
    let leader = leader_of(g, n);
    let name = g.node(leader).map(|x| x.ty().name.clone()).unwrap_or_default();
    let mut out = vec![leader];
    for d in g.destinations(&plug(leader, ENVELOPE)) {
        if d.attr == ENVELOPE as i32 && g.node(d.node).is_some_and(|x| x.ty().name == name) && !out.contains(&d.node) {
            out.push(d.node);
        }
    }
    out
}

/// The mesh a chain node feeds, following the chain down.
pub(crate) fn mesh_fed_by(g: &Graph, n: NodeId) -> Option<NodeId> {
    let mut at = n;
    for _ in 0..4096 {
        let out = g.node(at)?.ty().attr_index("output").unwrap_or(OUT);
        let dst = g.destinations(&plug(at, out));
        if let Some(m) = dst.iter().find(|d| crate::components::is_mesh(g, d.node)) {
            return Some(m.node);
        }
        at = dst.first()?.node;
    }
    None
}

/// The deformed shapes of a deformer, as deformer -q -g answers.
pub(crate) fn geometry_names(g: &Graph, n: NodeId) -> Vec<String> {
    group(g, n).into_iter().filter_map(|x| mesh_fed_by(g, x)).map(|m| g.path(m)).collect()
}

/// A further mesh for a deformer: a chain node with the leader's settings connected in, the same drivers, and whatever
/// it binds taken from this mesh.
pub(crate) fn add_geometry(g: &mut Graph, leader: NodeId, mesh: NodeId, pts: &Option<Vec<u32>>) -> CmdResult<NodeId> {
    let (ty, name) = {
        let l = g.node(leader).unwrap();
        (l.ty().name.clone(), l.name().to_string())
    };
    let n = insert(g, mesh, &ty, &name)?;
    link_follower(g, leader, n)?;
    let attrs: Vec<(usize, AttrDef)> = g.node(leader).unwrap().ty().attrs.iter().cloned().enumerate().collect();
    let plugin = crate::scripted::is_plugin_deformer(&ty);
    for (i, a) in attrs {
        if matches!(i, IN | OUT | GEOM | WEIGHTS | COMPONENT_TAGS | WEIGHT_FUNCTION) || !a.has(flags::INPUT) {
            continue;
        }
        // A plug-in deformer's per-point map, list[g].map[p], is the leader mesh's: the new mesh starts unpainted, as a
        // new geometry index does in the reference.
        if plugin && a.nest_levels() == 2 && a.ty == PlugType::Float {
            continue;
        }
        if a.is_array() {
            for e in g.elements(&plug(leader, i)) {
                let to = PlugRef::element(n, i as i32, e.element);
                match g.source(&e) {
                    Some(s) => {
                        g.connect(&s, &to, false)?;
                    }
                    None => {
                        let v = g.value(&e)?;
                        g.set_value(to, v)?;
                    }
                }
            }
        } else if g.source(&plug(n, i)).is_none() {
            match g.source(&plug(leader, i)) {
                Some(s) => {
                    g.connect(&s, &plug(n, i), false)?;
                }
                None if a.ty == PlugType::Data => {
                    let v = g.stored_value(&plug(leader, i)).clone();
                    g.set_value(plug(n, i), v)?;
                }
                None => {}
            }
        }
    }
    // The older deformers keep the mesh's matrix in their data.
    let mut data = g.node(n).map(|x| json_of(x.data(), DATA)).unwrap_or(Value::Null);
    if data.get("geom").is_some() {
        let geom = world(g, crate::dag::transform_of(g, mesh));
        data["geom"] = mat_json(&geom);
        set_data(g, n, data)?;
    }
    if let Some(input) = input_mesh(g, n) {
        limit_to(g, n, input.point_capacity(), pts)?;
    }
    rebind(g, n)?;
    Ok(n)
}

/// Takes from a node's own mesh what it binds at creation.
fn rebind(g: &mut Graph, n: NodeId) -> CmdResult<()> {
    match g.node(n).map(|x| x.ty().name.clone()).unwrap_or_default().as_str() {
        "ffd" if crate::deform_lattice::is_frozen(g, n) => crate::deform_lattice::capture_stu(g, n),
        "deltaMush" | "tension" => crate::deform_mush::capture_rest(g, n),
        "wrap" => crate::deform_wrap::bind(g, n),
        "softMod" => crate::deform_soft::clear_selected(g, n),
        "blendShape" => crate::deform_blend::rebind(g, n),
        _ => Ok(()),
    }
}

/// Sets the attributes these flags name, where the flag has the attribute's own name.
pub(crate) fn apply_flags(g: &mut Graph, n: NodeId, a: &aztek_ops::Args, names: &[&str]) -> CmdResult<()> {
    for name in names {
        let Some(v) = a.get(name) else { continue };
        let Some(i) = g.node(n).and_then(|x| x.ty().attr_index(name)) else { continue };
        let def = g.node(n).unwrap().ty().attrs[i].clone();
        g.set_value(plug(n, i), crate::plug::from_json(&def, v)?)?;
    }
    Ok(())
}

/// Query mode's answer for attributes named like their flags.
pub(crate) fn query_flags(g: &mut Graph, n: NodeId, a: &aztek_ops::Args, names: &[&str]) -> CmdResult {
    for name in names {
        if crate::skin::asked(a, name) {
            let Some(i) = g.node(n).and_then(|x| x.ty().attr_index(name)) else { continue };
            return Ok(crate::plug::to_json(&g.value(&plug(n, i))?));
        }
    }
    fail!("nothing to query")
}

/// Edit > Prune Membership (`cluster -e -prune`, and the same on lattice, wire and sculpt): takes out of the deformer's
/// set the points it doesn't move as things are now, comparing each node's input and output at the current frame.
/// Returns the deformer.
pub(crate) fn prune(s: &mut Session, a: &aztek_ops::Args, cmd: &str) -> CmdResult {
    let Some(name) = a.named().into_iter().next() else { fail!("{cmd}: name the deformer to prune") };
    let g = &mut s.graph;
    let Some(n) = g.find(&name)? else { fail!("{cmd}: no deformer named {name}") };
    let Some(set) = crate::deform_sets::set_of(g, n) else { fail!("{cmd}: {name} has no deformer set") };
    g.evaluate();
    let mut cut = Vec::new();
    for x in group(g, n) {
        let Some(mesh) = mesh_fed_by(g, x) else { continue };
        let Some(node) = g.node(x) else { continue };
        let ty = node.ty();
        let (i, o) = (ty.attr_index("input").unwrap_or(IN), ty.attr_index("output").unwrap_or(OUT));
        let (Some(inp), Some(out)) = (node.data().mesh(i).cloned(), node.data().mesh(o).cloned()) else { continue };
        let still: Vec<u32> = (0..inp.point_capacity().min(out.point_capacity()))
            .filter(|&p| inp.point_valid(p) && (inp.position(p) - out.position(p)).length() < 1e-7)
            .collect();
        if !still.is_empty() {
            cut.push(crate::object_sets::Member { node: mesh, kind: crate::components::ComponentMode::Vertex, ids: still, plug: None });
        }
    }
    if !cut.is_empty() {
        crate::object_sets::remove(g, set, &cut)?;
    }
    Ok(json!([g.path(leader_of(g, n))]))
}

/// The flags every deformer command shares.
pub(crate) fn common_flags(c: Cmd) -> Cmd {
    c.flag(f("name", "n", ArgType::String, "Name of the deformer."))
        .flag(f("before", "bf", ArgType::Bool, "Go just above the deformer nearest the mesh."))
        .flag(f("after", "af", ArgType::Bool, "Go nearest the mesh, after the other deformers (the default)."))
        .flag(f("frontOfChain", "foc", ArgType::Bool, "Go above every other deformer."))
        .flag(f("envelope", "en", ArgType::Float, "How much of the deformation applies (1)."))
        .flag(f("prune", "pr", ArgType::Bool, "With -e: take the points it doesn't move out of its set (cluster, lattice, wire, sculpt)."))
}

/// The node of a deformer's group on this mesh.
pub(crate) fn node_on(g: &Graph, n: NodeId, mesh: NodeId) -> Option<NodeId> {
    let chain = crate::history::history_of(g, mesh);
    group(g, n).into_iter().find(|x| chain.contains(x))
}

/// Takes a chain node out of its chain, joining what fed it to what it fed.
pub(crate) fn splice(g: &mut Graph, n: NodeId) -> CmdResult<()> {
    let src = g.source(&plug(n, IN));
    let dst = g.destinations(&plug(n, OUT));
    g.disconnect(&plug(n, IN));
    for d in dst {
        g.disconnect(&d);
        if let Some(s) = &src {
            g.connect(s, &d, false)?;
        }
    }
    Ok(())
}

/// Whether an input of a deformer is its own handle or lattice, which goes when the deformer goes.
fn driver_attr(name: &str) -> bool {
    matches!(name, "handleMatrix" | "handleLocalMatrix" | "startPosMatrix" | "deformedLatticePoints" | "deformedLatticeMatrix" | "baseLatticeMatrix")
}

fn is_deformer_node(g: &Graph, id: NodeId) -> bool {
    g.node(id).is_some_and(|n| is_deformer(n.ty().name.as_str()))
}

/// The transforms of a deformer's handle or lattice.
fn driver_roots(g: &Graph, n: NodeId) -> Vec<NodeId> {
    let Some(node) = g.node(n) else { return Vec::new() };
    let mut out = Vec::new();
    for (i, a) in node.ty().attrs.iter().enumerate() {
        if driver_attr(&a.name) {
            if let Some(s) = g.source(&plug(n, i)) {
                let root = crate::dag::transform_of(g, s.node);
                if !out.contains(&root) {
                    out.push(root);
                }
            }
        }
    }
    out
}

/// The first handle or lattice driving a deformer.
pub fn driver_of(g: &Graph, n: NodeId) -> Option<NodeId> {
    driver_roots(g, n).into_iter().next()
}

/// The deformers a handle or lattice drives.
pub fn driven_deformers(g: &Graph, root: NodeId) -> Vec<NodeId> {
    let mut sources = g.descendants(root);
    sources.push(root);
    let mut out = Vec::new();
    for s in sources {
        let Some(node) = g.node(s) else { continue };
        for i in 0..node.ty().attrs.len() {
            for d in g.destinations(&plug(s, i)) {
                let Some(dn) = g.node(d.node) else { continue };
                if is_deformer(dn.ty().name.as_str()) && driver_attr(&dn.ty().attrs[d.attr as usize].name) && !out.contains(&d.node) {
                    out.push(d.node);
                }
            }
        }
    }
    out
}

/// delete's first step, as the reference deletes a deformer: its handle or lattice goes with it and the other way round, and the
/// chain closes up so the mesh keeps what fed the deformer. Returns everything to delete.
pub(crate) fn expand_delete(g: &mut Graph, ids: Vec<NodeId>) -> CmdResult<Vec<NodeId>> {
    let mut out = ids.clone();
    let mut queue = Vec::new();
    for &id in &ids {
        queue.push(id);
        queue.extend(g.descendants(id));
    }
    let mut seen = Vec::new();
    let mut deformers = Vec::new();
    while let Some(id) = queue.pop() {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if is_deformer_node(g, id) {
            deformers.push(id);
            if let Some(set) = crate::deform_sets::set_of(g, id) {
                if !out.contains(&set) {
                    out.push(set);
                }
            }
            for x in group(g, id) {
                queue.push(x);
                if !out.contains(&x) {
                    out.push(x);
                }
            }
            for r in driver_roots(g, id) {
                queue.push(r);
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        } else {
            // A target about to go: what the blend shapes take from it stays with them, baked.
            crate::deform_blend::bake_from(g, id)?;
            for d in driven_deformers(g, id) {
                queue.push(d);
                if !out.contains(&d) {
                    out.push(d);
                }
            }
        }
    }
    for d in deformers {
        let mesh = mesh_fed_by(g, d);
        splice(g, d)?;
        if let Some(m) = mesh {
            crate::deform_sets::drop_unused_orig(g, m)?;
        }
    }
    // Children go with their parents.
    let all = out.clone();
    out.retain(|&x| !all.iter().any(|&y| y != x && g.descendants(y).contains(&x)));
    Ok(out)
}

/// Handles and lattices of these deformers, for deleting once the deformers are gone (delete -ch).
pub(crate) fn orphan_drivers(g: &Graph, doomed: &[NodeId]) -> Vec<NodeId> {
    let mut out = Vec::new();
    for &d in doomed {
        if is_deformer_node(g, d) {
            for r in driver_roots(g, d) {
                if driven_deformers(g, r).iter().all(|x| doomed.contains(x)) && !out.contains(&r) {
                    out.push(r);
                }
            }
        }
    }
    out
}

pub(crate) fn set_data(g: &mut Graph, n: NodeId, v: Value) -> CmdResult<()> {
    g.set_value(plug(n, DATA), PlugValue::Data(Some(Arc::new(JsonData(v)))))?;
    Ok(())
}

/// A deformer's handle as the reference makes one: a transform with the kind's shape under it (deformBend...,
/// clusterHandle for a cluster or a wrinkle, implicitSphere for a sculpt).
pub(crate) fn make_handle(g: &mut Graph, name: &str, kind: &str, at: DVec3, scale: DVec3) -> CmdResult<NodeId> {
    let shape_type = match kind {
        "cluster" | "wrinkle" => "clusterHandle",
        "sculpt" => "implicitSphere",
        "textureDeformer" => "textureDeformerHandle",
        k => match params_of(k) {
            Some((_, t, _)) => *t,
            None => fail!("no handle for a {k}"),
        },
    };
    let (h, _) = crate::dag::create_with_shape(g, shape_type, name, NO_NODE)?;
    g.set_value(plug(h, Transform::TRANSLATE), PlugValue::Vec3(at))?;
    g.set_value(plug(h, Transform::SCALE), PlugValue::Vec3(scale))?;
    Ok(h)
}

/// The kind's shape under a handle transform that has none: an older document's handle.
pub(crate) fn add_handle_shape(g: &mut Graph, h: NodeId, kind: &str) -> CmdResult<()> {
    let shape_type = match kind {
        "cluster" | "wrinkle" => "clusterHandle",
        "sculpt" => "implicitSphere",
        "textureDeformer" => "textureDeformerHandle",
        k => match params_of(k) {
            Some((_, t, _)) => *t,
            None => return Ok(()),
        },
    };
    let t = types::find(shape_type).unwrap();
    let name = format!("{}Shape", g.node(h).map(|n| n.name().to_string()).unwrap_or_default());
    let sh = g.create_node(&t, &name, h, false)?;
    if kind == "cluster" {
        let pivot = g.node(h).map(|n| n.data().vec3(Transform::ROTATE_PIVOT)).unwrap_or(DVec3::ZERO);
        if let Some(a) = g.node(sh).and_then(|x| x.ty().attr_index("origin")) {
            g.set_value(plug(sh, a), PlugValue::Vec3(pivot))?;
        }
    }
    Ok(())
}

/// A handle's shape.
pub fn handle_shape(g: &Graph, h: NodeId) -> Option<NodeId> {
    g.children(h).iter().copied().find(|&c| g.node(c).is_some_and(|x| handle_shape_kind(&x.ty().name).is_some()))
}

/// Meshes from the arguments or selection, with the points picked on each (None for all).
pub(crate) fn targets(s: &mut Session, a: &aztek_ops::Args) -> CmdResult<Vec<(NodeId, Option<Vec<u32>>)>> {
    let g = &mut s.graph;
    let mut out: Vec<(NodeId, Option<Vec<u32>>)> = Vec::new();
    let names = a.named();
    if !names.is_empty() {
        return named_targets(g, &names);
    }
    let mode = components::mode(g);
    if mode != ComponentMode::Object {
        // Whole objects keep their places beside the components.
        let whole = components::whole_objects(g);
        for &(id, _) in whole.iter().filter(|w| !w.1) {
            if let Some(m) = components::as_mesh(g, id) {
                out.push((m, None));
            }
        }
        for (node, ids) in components::selected_all(g, mode).clone() {
            let Some(m) = components::as_mesh(g, node) else { continue };
            let Some(cage) = crate::modifiers::cage(g, m) else { continue };
            out.push((m, Some(components::convert(&cage, mode, &ids, ComponentMode::Vertex, false))));
        }
        for &(id, _) in whole.iter().filter(|w| w.1) {
            if let Some(m) = components::as_mesh(g, id) {
                out.push((m, None));
            }
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }
    for id in g.selection().to_vec() {
        if let Some(m) = components::as_mesh(g, id) {
            out.push((m, None));
        }
    }
    return Ok(out);
}

/// The CVs of a curve (`cv[a:b]`) or a surface (`cv[u][v]`, ranges in either) as point indices, U first on a surface:
/// `u * nv + v`, the order the deformers' weights use.
fn cv_ids(spec: &str, curve_count: Option<usize>, surface: Option<(usize, usize)>) -> Vec<u32> {
    let range = |r: &str, n: usize| -> Vec<usize> {
        if r == "*" || r == ":" {
            return (0..n).collect();
        }
        match r.split_once(':') {
            Some((a, b)) => {
                let a = a.parse().unwrap_or(0);
                let b = b.parse().unwrap_or(n.saturating_sub(1));
                (a..=b.min(n.saturating_sub(1))).collect()
            }
            None => r.parse::<usize>().ok().filter(|&i| i < n).into_iter().collect(),
        }
    };
    let parts: Vec<&str> = spec.trim_start_matches("cv").split('[').filter(|p| !p.is_empty()).map(|p| p.trim_end_matches(']')).collect();
    match (curve_count, surface, parts.as_slice()) {
        (Some(n), _, [r]) => range(r, n).into_iter().map(|i| i as u32).collect(),
        (_, Some((nu, nv)), [u, v]) => {
            let vs = range(v, nv);
            range(u, nu).into_iter().flat_map(|u| vs.iter().map(move |v| (u * nv + v) as u32)).collect()
        }
        _ => Vec::new(),
    }
}

/// Curves and surfaces named or selected, with the CVs picked on each (None for all of them).
pub(crate) fn nurbs_targets(s: &mut Session, a: &aztek_ops::Args) -> CmdResult<Vec<(NodeId, Option<Vec<u32>>)>> {
    let g = &mut s.graph;
    let shape_of = |g: &Graph, id: NodeId| crate::curves::as_curve(g, id).or_else(|| crate::surfaces::as_surface(g, id));
    fn add(out: &mut Vec<(NodeId, Option<Vec<u32>>)>, shape: NodeId, ids: Option<Vec<u32>>) {
        match out.iter_mut().find(|e| e.0 == shape) {
            Some((_, Some(v))) => match ids {
                Some(ids) => v.extend(ids),
                None => out.iter_mut().find(|e| e.0 == shape).unwrap().1 = None,
            },
            Some(_) => {}
            None => out.push((shape, ids)),
        }
    }
    let mut out = Vec::new();
    let names = a.named();
    if !names.is_empty() {
        for n in names {
            let (obj, comp) = match n.split_once('.') {
                Some((o, c)) => (o.to_string(), Some(c.to_string())),
                None => (n.clone(), None),
            };
            let Some(id) = g.find(&obj)? else { continue };
            let Some(shape) = shape_of(g, id) else { continue };
            match comp {
                None => add(&mut out, shape, None),
                Some(c) if c.starts_with("cv[") => {
                    let curve = crate::curves::local_curve(g, shape).map(|c| c.cvs.len());
                    let surface = if curve.is_none() { crate::surfaces::local_surface(g, shape).map(|s| (s.nu, s.nv)) } else { None };
                    add(&mut out, shape, Some(cv_ids(&c, curve, surface)));
                }
                Some(_) => {}
            }
        }
        return Ok(out);
    }
    if components::mode(g) == ComponentMode::Vertex {
        for (node, ids) in components::selected_all(g, ComponentMode::Vertex).clone() {
            if let Some(shape) = shape_of(g, node) {
                add(&mut out, shape, Some(ids));
            }
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }
    for id in g.selection().to_vec() {
        if let Some(shape) = shape_of(g, id) {
            add(&mut out, shape, None);
        }
    }
    Ok(out)
}

/// A deformer on a curve or surface: its CVs go through `nurbsToPoints`, the deformer and `pointsToNurbs`, from an
/// original shape (an intermediate object under the same transform, fed by what fed the shape) into the shape. A
/// second deformer joins the chain after the first.
pub(crate) fn nurbs_insert(g: &mut Graph, shape: NodeId, ty: &str, name: &str) -> CmdResult<NodeId> {
    use crate::nurbs_nodes::{FROM_POINTS, TO_POINTS};
    let curve = g.node(shape).is_some_and(|n| n.ty().is_a("nurbsCurve"));
    let (local, create) = if curve {
        (crate::curves::CurveShape::LOCAL, crate::curves::CurveShape::CREATE)
    } else {
        (crate::surfaces::SurfaceShape::LOCAL, crate::surfaces::SurfaceShape::CREATE)
    };
    let t = types::find(ty).unwrap();
    let n = g.create_node(&t, name, NO_NODE, true)?;
    let create_plug = PlugRef::new(shape, create as i32);
    let xf = crate::dag::transform_of(g, shape);
    if let Some(from) = g.source(&create_plug).filter(|p| g.node(p.node).is_some_and(|x| x.ty().name == FROM_POINTS)) {
        let at = PlugRef::new(from.node, 1);
        let Some(prev) = g.source(&at) else { fail!("{}: its deformer chain is broken", g.path(shape)) };
        g.disconnect(&at);
        g.connect(&prev, &plug(n, IN), false)?;
        g.connect(&plug(n, OUT), &at, false)?;
    } else {
        g.evaluate();
        let st = g.node(shape).unwrap().type_arc().clone();
        let orig_name = format!("{}Orig", g.node(shape).unwrap().name());
        let orig = g.create_node(&st, &orig_name, xf, true)?;
        match g.source(&create_plug) {
            Some(src) => {
                g.disconnect(&create_plug);
                g.connect(&src, &PlugRef::new(orig, create as i32), false)?;
            }
            None => {}
        }
        // What the shape holds of its own (its geometry with no history, its CV tweaks) moves to the original, so the
        // deformers start from it.
        let (cached, tweak) = if curve {
            (crate::curves::CurveShape::CACHED, crate::curves::CurveShape::TWEAK)
        } else {
            (crate::surfaces::SurfaceShape::CACHED, crate::surfaces::SurfaceShape::TWEAK)
        };
        for k in [cached, tweak] {
            let v = g.stored_value(&PlugRef::new(shape, k as i32)).clone();
            g.set_value(PlugRef::new(orig, k as i32), v)?;
        }
        g.set_value(PlugRef::new(shape, tweak as i32), PlugValue::Data(None))?;
        g.set_value(PlugRef::new(orig, crate::transform::DagNode::INTERMEDIATE_OBJECT as i32), PlugValue::Bool(true))?;
        let (to_t, from_t) = (types::find(TO_POINTS).unwrap(), types::find(FROM_POINTS).unwrap());
        let to = g.create_node(&to_t, "", NO_NODE, false)?;
        let from = g.create_node(&from_t, "", NO_NODE, false)?;
        let base_out = PlugRef::new(orig, local as i32);
        g.connect(&base_out, &PlugRef::new(to, 0), false)?;
        g.connect(&base_out, &PlugRef::new(from, 0), false)?;
        g.connect(&PlugRef::new(to, 1), &plug(n, IN), false)?;
        g.connect(&plug(n, OUT), &PlugRef::new(from, 1), false)?;
        g.connect(&PlugRef::new(from, 2), &create_plug, false)?;
    }
    g.connect(&plug(xf, Transform::WORLD_MATRIX), &plug(n, GEOM), false)?;
    Ok(n)
}

/// The world positions of a curve's or surface's CVs, U first on a surface.
pub(crate) fn world_cvs(g: &mut Graph, shape: NodeId) -> Vec<DVec3> {
    let w = world(g, crate::dag::transform_of(g, shape));
    let cvs = crate::curves::local_curve(g, shape).map(|c| c.cvs).or_else(|| crate::surfaces::local_surface(g, shape).map(|s| s.cvs)).unwrap_or_default();
    cvs.into_iter().map(|p| w.transform_point3(p)).collect()
}

/// Meshes and vertices by name, with the points named on each (None for all).
pub(crate) fn named_targets(g: &mut Graph, names: &[String]) -> CmdResult<Vec<(NodeId, Option<Vec<u32>>)>> {
    let mut out: Vec<(NodeId, Option<Vec<u32>>)> = Vec::new();
    for n in names {
        if components::is_component_string(n) {
            for (m, ids) in crate::skin::points_named(g, std::slice::from_ref(n)) {
                match out.iter_mut().find(|e| e.0 == m) {
                    Some((_, Some(v))) => v.extend(ids),
                    Some(_) => {}
                    None => out.push((m, Some(ids))),
                }
            }
            continue;
        }
        let Some(id) = g.find(n)? else { fail!("no object named {n}") };
        let Some(m) = components::as_mesh(g, id) else { fail!("{n} is not a mesh") };
        if !out.iter().any(|e| e.0 == m) {
            out.push((m, None));
        }
    }
    Ok(out)
}

pub(crate) fn world_bounds(g: &mut Graph, mesh: NodeId) -> (DVec3, DVec3) {
    world_bounds_of(g, mesh, None)
}

/// World bounds of a mesh's points, or just some of them.
pub(crate) fn world_bounds_of(g: &mut Graph, mesh: NodeId, pts: Option<&[u32]>) -> (DVec3, DVec3) {
    let cage = crate::modifiers::cage(g, mesh);
    let w = world(g, crate::dag::transform_of(g, mesh));
    let mut lo = DVec3::splat(f64::MAX);
    let mut hi = DVec3::splat(f64::MIN);
    if let Some(m) = cage {
        for p in 0..m.point_capacity() {
            if m.point_valid(p) && pts.is_none_or(|v| v.contains(&p)) {
                let q = w.transform_point3(m.position(p));
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
    }
    if lo.x > hi.x {
        return (DVec3::ZERO, DVec3::ZERO);
    }
    (lo, hi)
}

/// The nonLinear deformer a name stands for: the node, or the handle that drives it.
fn nonlinear_named(g: &Graph, name: &str) -> CmdResult<NodeId> {
    let id = crate::rig::find(g, name, "nonLinear")?;
    if g.node(id).is_some_and(|n| n.ty().is_a("nonLinear")) {
        return Ok(leader_of(g, id));
    }
    let xf = if g.node(id).is_some_and(|n| n.ty().is_a("transform")) { id } else { g.parent(id) };
    let found = g.nodes().into_iter().find(|&n| g.node(n).is_some_and(|x| x.ty().is_a("nonLinear")) && g.source(&plug(n, HANDLE)).is_some_and(|p| p.node == xf));
    match found {
        Some(n) => Ok(leader_of(g, n)),
        None => fail!("nonLinear: {name} is not a nonlinear deformer or its handle"),
    }
}

/// nonLinear: makes the deformer, or with -q and -e works on one named (the node or its handle): the shared deformer
/// queries and edits, and its type's settings (-curvature, -lowBound and the rest) by their names.
fn nonlinear_cmd(s: &mut Session, a: &aztek_ops::Args) -> CmdResult {
    if a.bool("query") || a.bool("edit") {
        let Some(name) = a.named().into_iter().next() else { fail!("nonLinear: name the deformer or its handle") };
        let n = nonlinear_named(&s.graph, &name)?;
        let kind = nonlinear_kind(&s.graph, n).unwrap_or("bend");
        let names: Vec<&str> = params_of(kind).map(|(_, _, ps)| ps.iter().map(|p| p.0).collect()).unwrap_or_default();
        let handle = s.graph.source(&plug(n, HANDLE)).map(|p| p.node);
        if a.bool("query") {
            let tools: Vec<NodeId> = handle.into_iter().collect();
            if let Some(v) = crate::deform_common::shared_query(&mut s.graph, n, a, &tools) {
                return Ok(v);
            }
            if crate::skin::asked(a, "type") {
                return Ok(json!(kind));
            }
            let mut all = names.clone();
            all.push("envelope");
            return query_flags(&mut s.graph, n, a, &all).map_err(|_| aztek_ops::CommandError::new("nonLinear: nothing to query"));
        }
        let path = s.graph.path(n);
        if let Some(r) = crate::deform_common::shared_edit(s, a, &path, "nonLinear") {
            r?;
            return Ok(json!([path]));
        }
        let g = &mut s.graph;
        g.open_chunk("nonLinear");
        let r = (|| -> CmdResult<()> {
            for x in group(g, n) {
                apply_flags(g, x, a, &names)?;
                apply_flags(g, x, a, &["envelope"])?;
            }
            Ok(())
        })();
        g.close_chunk();
        r?;
        return Ok(json!([path]));
    }
    nonlinear_create(s, a)
}

fn nonlinear_create(s: &mut Session, a: &aztek_ops::Args) -> CmdResult {
    let kind = a.string("type", "bend");
    if !NONLINEAR.contains(&kind.as_str()) {
        fail!("nonLinear: type must be one of {}", NONLINEAR.join(", "));
    }
    let a = &crate::deform_common::creation_args(s, a, "nonLinear")?;
    let meshes = targets(s, a)?;
    if meshes.is_empty() {
        fail!("nonLinear: select meshes");
    }
    let single = (meshes.len() == 1).then(|| crate::dag::transform_of(&s.graph, meshes[0].0));
    if (a.bool("autoParent") || a.bool("commonParent")) && single.is_none() {
        fail!("nonLinear: -autoParent and -commonParent take one object");
    }
    let g = &mut s.graph;
    g.evaluate();
    let mut lo = DVec3::splat(f64::MAX);
    let mut hi = DVec3::splat(f64::MIN);
    for (m, _) in &meshes {
        let (l, h) = world_bounds(g, *m);
        lo = lo.min(l);
        hi = hi.max(h);
    }
    let centre = (lo + hi) * 0.5;
    let half = ((hi - lo) * 0.5).max(DVec3::splat(1e-3));
    // -defaultScale: a handle of scale 1, rather than one the size of the objects.
    let sc = if a.bool("defaultScale") {
        DVec3::ONE
    } else if kind == "wave" {
        DVec3::splat(half.x.max(half.z))
    } else {
        DVec3::splat(half.y)
    };
    let name = a.string("name", &format!("{kind}1"));
    g.open_chunk("Nonlinear");
    let r = (|| -> CmdResult<(NodeId, NodeId)> {
        let h = make_handle(g, &format!("{name}Handle"), &kind, centre, sc)?;
        let mut first = NO_NODE;
        for (m, pts) in &meshes {
            let geom = world(g, crate::dag::transform_of(g, *m));
            let n = insert_at(g, *m, "nonLinear", &name, Place::from_args(a))?;
            // Only the picked points, when points were picked.
            if let Some(input) = input_mesh(g, n) {
                limit_to(g, n, input.point_capacity(), pts)?;
            }
            add_nonlinear_attrs(g, n, &kind)?;
            set_data(g, n, json!({"geom": mat_json(&geom)}))?;
            g.connect(&plug(h, Transform::WORLD_MATRIX), &plug(n, HANDLE), false)?;
            let names: Vec<&str> = params_of(&kind).map(|(_, _, ps)| ps.iter().map(|p| p.0).collect()).unwrap_or_default();
            apply_flags(g, n, a, &names)?;
            if first == NO_NODE {
                first = n;
            } else {
                link_follower(g, first, n)?;
            }
        }
        link_handle_shape(g, first)?;
        crate::deform_common::after_create(g, first, a)?;
        if let Some(obj) = single {
            // -autoParent: the handle under the object; -commonParent: both under a new transform.
            if a.bool("commonParent") {
                let t = types::find("transform").expect("transform");
                let grp = g.create_node(&t, &format!("{name}Group"), NO_NODE, true)?;
                g.set_parent(obj, grp, true, usize::MAX)?;
                g.set_parent(h, grp, true, usize::MAX)?;
            } else if a.bool("autoParent") {
                g.set_parent(h, obj, true, usize::MAX)?;
            }
        }
        g.select(&[h], SelectMode::Replace);
        Ok((first, h))
    })();
    g.close_chunk();
    let (n, h) = r?;
    Ok(json!([g.path(n), g.path(h)]))
}

pub(crate) type Cmd = CommandDef<Session>;

pub(crate) fn f(name: &str, short: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, doc)
}

pub fn register(c: &mut Commands<Session>) {
    register_types();
    let nl = Cmd::new(
            "nonLinear",
            "Add a nonlinear deformer (-type bend, twist, squash, flare, sine or wave) to the selected meshes, with a handle \
             fitted to them. Returns [deformer, handle].",
            nonlinear_cmd,
        )
        .positional("meshes (the selection when none)")
        .flag(f("type", "typ", ArgType::String, "bend, twist, squash, flare, sine or wave.").choices(NONLINEAR))
        .flag(f("curvature", "cur", ArgType::Float, "bend: how far it bends."))
        .flag(f("startAngle", "sa", ArgType::Float, "twist: degrees at the low bound."))
        .flag(f("endAngle", "ea", ArgType::Float, "twist: degrees at the high bound."))
        .flag(f("factor", "f", ArgType::Float, "squash: stretch (positive) or squash (negative)."))
        .flag(f("amplitude", "amp", ArgType::Float, "sine, wave: height of the waves."))
        .flag(f("wavelength", "wav", ArgType::Float, "sine, wave: length of the waves."))
        .flag(f("lowBound", "lb", ArgType::Float, "bend, twist, squash, flare, sine: where along the handle the deformation starts (-1)."))
        .flag(f("highBound", "hb", ArgType::Float, "bend, twist, squash, flare, sine: where along the handle it ends (1)."))
        .flag(f("autoParent", "ap", ArgType::Bool, "Parent the handle under the one object deformed."))
        .flag(f("commonParent", "cp", ArgType::Bool, "A new transform over the one object deformed and the handle."))
        .flag(f("defaultScale", "ds", ArgType::Bool, "A handle of scale 1, rather than as large as the objects."));
    c.register(crate::deform_common::geometry_flags(crate::deform_common::creation_flags(crate::skin::modes(common_flags(nl)))));

    crate::deform_cluster::register(c);

}

/// Lines drawing a deformer handle, in world space.
pub fn handle_lines(kind: &str, w: &DMat4) -> Vec<(DVec3, DVec3)> {
    let p = |x: f64, y: f64, z: f64| w.transform_point3(DVec3::new(x, y, z));
    let mut out = Vec::new();
    match kind {
        "sculpt" => {
            for plane in 0..3 {
                let n = 32;
                for i in 0..n {
                    let (a, b) = (i as f64 / n as f64 * std::f64::consts::TAU, (i + 1) as f64 / n as f64 * std::f64::consts::TAU);
                    let at = |t: f64| match plane {
                        0 => p(t.cos(), t.sin(), 0.0),
                        1 => p(t.cos(), 0.0, t.sin()),
                        _ => p(0.0, t.cos(), t.sin()),
                    };
                    out.push((at(a), at(b)));
                }
            }
        }
        "cluster" | "softMod" | "wrinkle" => {
            // A letter in the view's plane is the reference's; a small diamond reads the same here.
            let k = 0.25;
            let pts = [p(k, 0.0, 0.0), p(0.0, k, 0.0), p(-k, 0.0, 0.0), p(0.0, -k, 0.0)];
            for i in 0..4 {
                out.push((pts[i], pts[(i + 1) % 4]));
            }
            out.push((p(0.0, 0.0, -k), p(0.0, 0.0, k)));
        }
        "textureDeformer" => {
            // Three axes, the up one with a head: the direction points move in.
            for (a, len) in [(DVec3::X, 0.5), (DVec3::Z, 0.5), (DVec3::Y, 1.0)] {
                out.push((p(0.0, 0.0, 0.0), p(a.x * len, a.y * len, a.z * len)));
            }
            for (x, z) in [(0.08, 0.0), (-0.08, 0.0), (0.0, 0.08), (0.0, -0.08)] {
                out.push((p(0.0, 1.0, 0.0), p(x, 0.85, z)));
            }
        }
        "wave" => {
            let n = 24;
            for i in 0..n {
                let (a, b) = (i as f64 / n as f64 * std::f64::consts::TAU, (i + 1) as f64 / n as f64 * std::f64::consts::TAU);
                out.push((p(a.cos(), 0.0, a.sin()), p(b.cos(), 0.0, b.sin())));
            }
            out.push((p(-1.0, 0.0, 0.0), p(1.0, 0.0, 0.0)));
        }
        _ => {
            out.push((p(0.0, -1.0, 0.0), p(0.0, 1.0, 0.0)));
            for y in [-1.0, 1.0] {
                out.push((p(-0.15, y, 0.0), p(0.15, y, 0.0)));
                out.push((p(0.0, y, -0.15), p(0.0, y, 0.15)));
            }
        }
    }
    out
}
