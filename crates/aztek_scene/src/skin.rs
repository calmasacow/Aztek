//! Smooth skinning as the reference does it: the skinCluster node (linear and dual quaternion), binding, skinCluster's edit and
//! query modes, skinPercent, copySkinWeights (mirror and copy), the bind pose (dagPose) and the paint brush behind
//! artAttrSkinPaintCtx.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use aztek_geo::bvh::MeshBvh;
use rayon::prelude::*;
use aztek_geo::Mesh;
use aztek_ops::{fail, objects, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat3, DMat4, DQuat, DVec3};
use serde_json::{json, Value};

use crate::attr_defs::{float_attr_short, mesh_attr};
use crate::components::{self, ComponentMode};
use crate::graph::Graph;
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::rig::{data_attr, find, is_joint, mat_from, mat_json, matrix_in, plug, world, JsonData};
use crate::session::Session;
use crate::transform::Transform;

pub const SKIN_TYPE: &str = "skinCluster";
pub(crate) const SK_IN: usize = 0;
pub(crate) const SK_OUT: usize = 1;
const SK_MATRIX: usize = 2;
const SK_BIND: usize = 3;
const SK_ENVELOPE: usize = 4;
const SK_METHOD: usize = 5;
pub(crate) const SK_MAX_INF: usize = 6;
const SK_MAINTAIN: usize = 7;
const SK_DROPOFF: usize = 8;
const SK_NORMALIZE: usize = 9;
const SK_HEAT: usize = 10;
pub(crate) const SK_BLEND: usize = 11;
const SK_MOVE: usize = 12;
const SK_BIND_METHOD: usize = 13;
const SK_BIND_PRE: usize = 14;

/// What a skinCluster stores: per influence (by matrix[] element) its bind pre-matrix and lock, per point its weights.
#[derive(Debug, Clone, Default)]
pub struct SkinBind {
    pub bind_pre: Vec<DMat4>,
    pub geom: DMat4,
    /// Per point: (influence element, weight), no zero entries.
    pub weights: Vec<Vec<(u32, f64)>>,
    pub locks: Vec<bool>,
    /// Edits leave the other influences alone: normalizeWeights is not interactive. Read from the node, not stored.
    pub raw_edit: bool,
}

impl SkinBind {
    fn from_json(v: &Value) -> SkinBind {
        let weights = v
            .get("weights")
            .and_then(Value::as_array)
            .map(|pts| {
                pts.iter()
                    .map(|p| p.as_array().map(|a| a.chunks(2).filter_map(|c| Some((c.first()?.as_u64()? as u32, c.get(1)?.as_f64()?))).collect()).unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default();
        SkinBind {
            bind_pre: v.get("bindPre").and_then(Value::as_array).map(|a| a.iter().map(mat_from).collect()).unwrap_or_default(),
            geom: mat_from(v.get("geom").unwrap_or(&Value::Null)),
            weights,
            locks: v.get("locks").and_then(Value::as_array).map(|a| a.iter().map(|x| x.as_bool().unwrap_or(false)).collect()).unwrap_or_default(),
            raw_edit: false,
        }
    }

    fn locked(&self, inf: u32) -> bool {
        self.locks.get(inf as usize).copied().unwrap_or(false)
    }
}

impl crate::plug::Data for SkinBind {
    fn kind(&self) -> &str {
        "skinBind"
    }
    fn to_json(&self) -> Value {
        let w: Vec<Value> = self.weights.iter().map(|w| json!(w.iter().flat_map(|&(i, x)| [json!(i), json!(x)]).collect::<Vec<_>>())).collect();
        json!({"kind": "skinBind", "bindPre": self.bind_pre.iter().map(mat_json).collect::<Vec<_>>(), "geom": mat_json(&self.geom), "weights": w, "locks": self.locks})
    }
    fn bytes(&self) -> usize {
        self.bind_pre.len() * 128 + self.weights.iter().map(|w| w.len() * 16 + 24).sum::<usize>()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn bind_from_value(v: &PlugValue) -> Option<Arc<SkinBind>> {
    match v {
        PlugValue::Data(Some(x)) => {
            if let Some(b) = x.as_any().downcast_ref::<SkinBind>() {
                return Some(Arc::new(b.clone()));
            }
            // Scenes saved before the typed payload.
            x.as_any().downcast_ref::<JsonData>().map(|j| Arc::new(SkinBind::from_json(&j.0)))
        }
        _ => None,
    }
}

pub fn bind_of(g: &Graph, sk: NodeId) -> Option<Arc<SkinBind>> {
    let n = g.node(sk)?;
    let mut b = bind_from_value(n.data().value(SK_BIND))?;
    if let Some(x) = Arc::get_mut(&mut b) {
        x.raw_edit = n.data().int(SK_NORMALIZE) != 1;
    }
    Some(b)
}

/// The skin's undeformed mesh and the world matrix it was bound with: where its points were at bind time.
pub(crate) fn bind_mesh(g: &mut Graph, sk: NodeId) -> Option<(Mesh, DMat4)> {
    let b = bind_of(g, sk)?;
    g.evaluate();
    let m = g.value(&plug(sk, SK_IN)).ok()?.as_mesh().cloned()?;
    Some(((*m).clone(), b.geom))
}

/// Puts per point weights on a skin, keeping its bind matrices and locks.
pub(crate) fn write_weights(g: &mut Graph, sk: NodeId, weights: Vec<Vec<(u32, f64)>>) -> CmdResult<()> {
    let Some(mut b) = bind_of(g, sk).map(|b| (*b).clone()) else { fail!("{}: no bind data", g.path(sk)) };
    b.weights = weights;
    set_bind(g, sk, b)
}

/// Each point's blend between linear and dual quaternion skinning, and the method that reads it.
pub(crate) fn write_blend_weights(g: &mut Graph, sk: NodeId, w: Vec<f64>) -> CmdResult<()> {
    crate::deform::set_floats(g, sk, SK_BLEND, w)
}

pub(crate) fn blend_weights(g: &Graph, sk: NodeId) -> Option<Vec<f64>> {
    g.node(sk).and_then(|n| crate::deform::floats_of(n.data(), SK_BLEND)).map(|x| x.0.clone())
}

fn set_bind(g: &mut Graph, sk: NodeId, b: SkinBind) -> CmdResult<()> {
    g.set_value(plug(sk, SK_BIND), PlugValue::Data(Some(Arc::new(b))))?;
    Ok(())
}

/// The weights moved onto a mesh whose points changed under the skin (#172): each new point takes the weights of the
/// old point nearest it. Points missing on either side (NaN) are skipped.
pub(crate) fn remap_to_nearest(g: &mut Graph, sk: NodeId, old: &[DVec3], new: &[DVec3]) -> CmdResult<()> {
    let Some(b) = bind_of(g, sk) else { return Ok(()) };
    let mut b = (*b).clone();
    // A grid of the old points, cells about the spacing of the points.
    let live: Vec<usize> = (0..old.len()).filter(|&i| old[i].is_finite() && i < b.weights.len()).collect();
    if live.is_empty() {
        return Ok(());
    }
    let (mut lo, mut hi) = (old[live[0]], old[live[0]]);
    for &i in &live {
        lo = lo.min(old[i]);
        hi = hi.max(old[i]);
    }
    let cell = ((hi - lo).max_element() / (live.len() as f64).cbrt()).max(1e-9);
    let key = |p: DVec3| ((p - lo) / cell).floor().as_ivec3();
    let mut grid: std::collections::HashMap<glam::IVec3, Vec<usize>> = std::collections::HashMap::new();
    for &i in &live {
        grid.entry(key(old[i])).or_default().push(i);
    }
    let nearest = |p: DVec3| -> usize {
        let k = key(p);
        let mut best = (f64::INFINITY, live[0]);
        let mut r: i32 = 0;
        loop {
            for x in -r..=r {
                for y in -r..=r {
                    for z in -r..=r {
                        if x.abs().max(y.abs()).max(z.abs()) != r {
                            continue;
                        }
                        for &i in grid.get(&(k + glam::IVec3::new(x, y, z))).into_iter().flatten() {
                            let d = (old[i] - p).length_squared();
                            if d < best.0 {
                                best = (d, i);
                            }
                        }
                    }
                }
            }
            // Anything in a ring further out is at least r cells away.
            if best.0.is_finite() && best.0.sqrt() <= r as f64 * cell || r > 64 {
                return best.1;
            }
            r += 1;
        }
    };
    let weights: Vec<Vec<(u32, f64)>> = new.iter().map(|&p| if p.is_finite() { b.weights[nearest(p)].clone() } else { Vec::new() }).collect();
    b.weights = weights;
    set_bind(g, sk, b)
}

/// The weights moved onto a mesh whose points changed under the skin, as bakePartialHistory -prePostDeformers does
/// (#179): each new point takes the weights of where it lies on the old surface, blended across the triangle it lands
/// on, so a point a split puts halfway along an edge takes half of each end's, as if it had been there when the skin
/// was bound. With `smooth` (-postSmooth), the points that weren't there before then take the mean of their own and
/// their neighbours' weights once more.
pub(crate) fn remap_onto_surface(g: &mut Graph, sk: NodeId, old: &aztek_geo::Mesh, new: &aztek_geo::Mesh, smooth: bool) -> CmdResult<()> {
    let Some(b) = bind_of(g, sk) else { return Ok(()) };
    let mut b = (*b).clone();
    let bvh = aztek_geo::bvh::MeshBvh::new(old);
    let tris = bvh.triangles();
    let blend = |parts: &[(usize, f64)], weights: &[Vec<(u32, f64)>]| -> Vec<(u32, f64)> {
        let mut sum: std::collections::BTreeMap<u32, f64> = std::collections::BTreeMap::new();
        for &(p, t) in parts {
            if t <= 0.0 {
                continue;
            }
            for &(inf, w) in weights.get(p).map(Vec::as_slice).unwrap_or(&[]) {
                *sum.entry(inf).or_default() += w * t;
            }
        }
        let total: f64 = sum.values().sum();
        sum.into_iter().filter(|(_, w)| *w > 1e-9).map(|(i, w)| (i, if total > 0.0 { w / total } else { w })).collect()
    };
    let cap = new.point_capacity() as usize;
    let mut weights: Vec<Vec<(u32, f64)>> = vec![Vec::new(); cap];
    // Points that land on none of the old points: what the edits made.
    let mut made = vec![false; cap];
    for p in 0..cap {
        if !new.point_valid(p as aztek_geo::Index) {
            continue;
        }
        let at = new.position(p as aztek_geo::Index);
        let Some(hit) = bvh.closest_point(at) else { continue };
        let t = hit.triangle as usize;
        let corners = [tris.corners[3 * t], tris.corners[3 * t + 1], tris.corners[3 * t + 2]];
        let pts = corners.map(|c| old.corner_point(c) as usize);
        let parts = [(pts[0], hit.bary.x), (pts[1], hit.bary.y), (pts[2], hit.bary.z)];
        weights[p] = blend(&parts, &b.weights);
        made[p] = !pts.iter().any(|&o| (old.position(o as aztek_geo::Index) - at).length_squared() < 1e-12);
    }
    if smooth {
        let before = weights.clone();
        for p in 0..cap {
            if !made[p] {
                continue;
            }
            let mut parts = vec![(p, 1.0)];
            new.for_each_point_edge(p as aztek_geo::Index, |e| parts.push((new.edge_other_point(e, p as aztek_geo::Index) as usize, 1.0)));
            weights[p] = blend(&parts, &before);
        }
    }
    b.weights = weights;
    set_bind(g, sk, b)
}

#[derive(Default)]
pub struct SkinNode {
    flat: Option<FlatBind>,
}

/// Points handed to one thread at a time: small enough to balance, large enough not to waste time handing them out.
const POINTS_PER_TASK: usize = 1024;

/// The bind as it's computed from: each point's influences side by side in memory, so a mesh of any size stays cheap. Kept
/// while the bind it came from is the same one, which holds it so its address can't come round again.
struct FlatBind {
    source: crate::plug::DataPtr,
    bind_pre: Vec<DMat4>,
    geom: DMat4,
    offsets: Vec<u32>,
    influence: Vec<u32>,
    weight: Vec<f64>,
}

impl FlatBind {
    fn new(source: crate::plug::DataPtr) -> Option<FlatBind> {
        let any = source.as_any();
        let parsed;
        let bind: &SkinBind = if let Some(b) = any.downcast_ref::<SkinBind>() {
            b
        } else {
            // Scenes saved before the typed payload.
            parsed = SkinBind::from_json(&any.downcast_ref::<JsonData>()?.0);
            &parsed
        };
        let total: usize = bind.weights.iter().map(Vec::len).sum();
        let (mut offsets, mut influence, mut weight) = (Vec::with_capacity(bind.weights.len() + 1), Vec::with_capacity(total), Vec::with_capacity(total));
        offsets.push(0);
        for w in &bind.weights {
            for &(i, v) in w {
                influence.push(i);
                weight.push(v);
            }
            offsets.push(influence.len() as u32);
        }
        let (bind_pre, geom) = (bind.bind_pre.clone(), bind.geom);
        Some(FlatBind { source, bind_pre, geom, offsets, influence, weight })
    }
}

/// A rigid transform as a dual quaternion: (real, dual).
fn dual_quat(m: &DMat4) -> (DQuat, DQuat) {
    let m3 = DMat3::from_mat4(*m);
    let r = DQuat::from_mat3(&DMat3::from_cols(m3.x_axis.normalize_or_zero(), m3.y_axis.normalize_or_zero(), m3.z_axis.normalize_or_zero())).normalize();
    let t = m.w_axis.truncate();
    let d = DQuat::from_xyzw(t.x, t.y, t.z, 0.0) * r;
    (r, DQuat::from_xyzw(d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5))
}

fn dq_transform(real: DQuat, dual: DQuat, p: DVec3) -> DVec3 {
    let len = real.length();
    if len < 1e-12 {
        return p;
    }
    let (r, d) = (real / len, dual / len);
    let t = d * r.conjugate();
    r * p + DVec3::new(t.x, t.y, t.z) * 2.0
}

impl NodeBehavior for SkinNode {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(SK_IN).cloned() else {
            d.set_output(SK_OUT, PlugValue::Mesh(None));
            return;
        };
        // Move joints mode: the joints go where they like and the mesh stays.
        if d.bool(SK_MOVE) {
            d.set_output(SK_OUT, PlugValue::Mesh(Some(input)));
            return;
        }
        let PlugValue::Data(Some(held)) = d.value(SK_BIND) else {
            d.set_output(SK_OUT, PlugValue::Mesh(Some(input)));
            return;
        };
        if !self.flat.as_ref().is_some_and(|f| Arc::ptr_eq(&f.source, held)) {
            let source = held.clone();
            self.flat = FlatBind::new(source);
        }
        let Some(flat) = self.flat.as_ref() else {
            d.set_output(SK_OUT, PlugValue::Mesh(Some(input)));
            return;
        };
        let env = d.float(SK_ENVELOPE);
        let method = d.int(SK_METHOD);
        let blend = crate::deform::floats_of(d, SK_BLEND);
        let blend: &[f64] = blend.as_ref().map_or(&[], |b| b.0.as_slice());
        // One per influence: where the bind pose goes now, from the point in world space; None for one that isn't connected.
        let mats: Vec<Option<DMat4>> = flat
            .bind_pre
            .iter()
            .enumerate()
            .map(|(i, pre)| match d.element(SK_MATRIX, i as i32) {
                Some(PlugValue::Matrix(m)) => Some(*m * match d.element(SK_BIND_PRE, i as i32) {
                    Some(PlugValue::Matrix(p)) => *p,
                    _ => *pre,
                }),
                _ => None,
            })
            .collect();
        let duals: Vec<Option<(DQuat, DQuat)>> = if method != 0 { mats.iter().map(|m| m.as_ref().map(dual_quat)).collect() } else { Vec::new() };
        let (geom, gi) = (flat.geom, flat.geom.inverse());
        let rest = input.positions();
        let mut out = rest.to_vec();
        let (offsets, influence, weight) = (&flat.offsets, &flat.influence, &flat.weight);
        // Points in chunks across every core; each writes only its own.
        out.par_chunks_mut(POINTS_PER_TASK).enumerate().for_each(|(chunk, pts)| {
            for (k, pos) in pts.iter_mut().enumerate() {
                let p = chunk * POINTS_PER_TASK + k;
                if p + 1 >= offsets.len() || !input.point_valid(p as aztek_geo::Index) {
                    continue;
                }
                let (from, to) = (offsets[p] as usize, offsets[p + 1] as usize);
                if from == to {
                    continue;
                }
                let wp = geom.transform_point3(*pos);
                let mut dq_pos = None;
                if method != 0 {
                    let mut real = DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0);
                    let mut dual = real;
                    let mut tw = 0.0;
                    let mut pivot: Option<DQuat> = None;
                    for e in from..to {
                        let Some(Some((r, q))) = duals.get(influence[e] as usize) else { continue };
                        let wt = weight[e];
                        let first = *pivot.get_or_insert(*r);
                        let s = if first.dot(*r) < 0.0 { -wt } else { wt };
                        real = real + *r * s;
                        dual = dual + *q * s;
                        tw += wt;
                    }
                    if tw <= 0.0 {
                        continue;
                    }
                    dq_pos = Some(dq_transform(real, dual, wp));
                }
                let mut linear_pos = None;
                if method != 1 {
                    let mut acc = DVec3::ZERO;
                    let mut tw = 0.0;
                    for e in from..to {
                        if let Some(Some(mm)) = mats.get(influence[e] as usize) {
                            acc += mm.transform_point3(wp) * weight[e];
                            tw += weight[e];
                        }
                    }
                    if tw <= 0.0 {
                        continue;
                    }
                    linear_pos = Some(acc / tw);
                }
                // Weight blended: each point between the two by its blend weight, 0 linear and 1 dual quaternion.
                let world_pos = match (linear_pos, dq_pos) {
                    (Some(l), Some(q)) => l.lerp(q, blend.get(p).copied().unwrap_or(0.0)),
                    (Some(l), None) => l,
                    (None, Some(q)) => q,
                    (None, None) => continue,
                };
                let skinned = gi.transform_point3(world_pos);
                *pos += (skinned - *pos) * env;
            }
        });
        d.set_output(SK_OUT, PlugValue::Mesh(Some(Arc::new(input.with_positions(out)))));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct PoseNode;

impl NodeBehavior for PoseNode {
    fn compute(&mut self, _ctx: &EvalContext, _d: &mut NodeData) {}
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn int_attr(name: &str, short: &str, default: i64, doc: &str) -> AttrDef {
    AttrDef {
        name: name.into(),
        short_name: short.into(),
        ty: PlugType::Int,
        default_value: PlugValue::Int(default),
        flags: flags::INPUT | flags::STORABLE,
        doc: doc.into(),
        ..Default::default()
    }
}

fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        crate::plug::data::register_kind("skinBind", Arc::new(|j| Ok(Arc::new(SkinBind::from_json(j)) as Arc<dyn crate::plug::Data>)));
        types::register_type(NodeType {
            name: SKIN_TYPE.into(),
            icon: "bone".into(),
            doc: "Smooth skin: the mesh follows its influence joints by weight.".into(),
            own_attrs: vec![
                mesh_attr("inputPolymesh", "ip", flags::INPUT | flags::HIDDEN, "The mesh in bind pose."),
                mesh_attr("output", "out", flags::OUTPUT | flags::HIDDEN, "The skinned mesh."),
                matrix_in("matrix", "ma", true, "Each influence's world matrix."),
                data_attr("bindData", "bd", "Bind pre-matrices, the mesh's bind matrix, locks and the weights."),
                float_attr_short("envelope", "en", 1.0, "How much of the skinning applies.", Some(0.0), Some(1.0)),
                int_attr("skinningMethod", "sm", 0, "0 classic linear, 1 dual quaternion, 2 blended by blendWeights."),
                int_attr("maxInfluences", "mi", 5, "The most influences per point when maintainMaxInfluences is on."),
                AttrDef { flags: flags::INPUT | flags::STORABLE, ..crate::attr_defs::bool_attr("maintainMaxInfluences", false, "Hold points to maxInfluences while weights are edited.") },
                float_attr_short("dropoffRate", "dr", 4.0, "How fast influence falls off with distance at bind.", Some(0.1), None),
                int_attr("normalizeWeights", "nw", 1, "0 none, 1 interactive, 2 post."),
                float_attr_short("heatmapFalloff", "hmf", 0.68, "Heat map bind: 1 keeps the heat as solved, less tightens it.", Some(0.0), Some(1.0)),
                data_attr("blendWeights", "bw", "Each point between linear (0) and dual quaternion (1), with skinningMethod 2."),
                AttrDef { flags: flags::INPUT | flags::STORABLE, ..crate::attr_defs::bool_attr("moveJointsMode", false, "Joints move without moving the mesh.") },
                int_attr("bindMethod", "bm", 0, "How the skin was bound: 0 closest distance, 1 closest in hierarchy, 2 heat map, 3 geodesic voxel."),
                matrix_in("bindPreMatrix", "pm", true, "A connected bind pre-matrix for an influence; overrides the held one (a skin that moves with a local rig)."),
                int_attr("nurbsSamples", "ns", 10, "Sample points taken along a NURBS curve influence, or across a surface one: more follow its shape more closely."),
                AttrDef { flags: flags::INPUT | flags::HIDDEN, ..float_attr_short("deformerSet", "dfs", 0.0, "The skin's set of points, connected from it.", None, None) },
                AttrDef {
                    name: "geomBind".into(), short_name: "gb".into(), ty: PlugType::Int,
                    flags: flags::INPUT | flags::MESSAGE, default_value: PlugValue::Int(0),
                    doc: "The geodesic voxel bind settings for this skin.".into(), ..Default::default()
                },
            ],
            create: Some(Arc::new(|| Box::new(SkinNode::default()))),
            ..Default::default()
        })
        .expect(SKIN_TYPE);
        types::register_type(NodeType {
            name: "dagPose".into(),
            icon: "bone".into(),
            doc: "A saved pose of a skeleton (bindPose1).".into(),
            own_attrs: vec![
                matrix_in("worldMatrix", "wm", true, "Each member's world matrix, which keeps the link through renames."),
                data_attr("poseData", "pd", "Each member's local transform when the pose was saved."),
                AttrDef { flags: flags::INPUT | flags::STORABLE, ..crate::attr_defs::bool_attr("bindPose", false, "This pose is a bind pose.") },
            ],
            create: Some(Arc::new(|| Box::new(PoseNode))),
            ..Default::default()
        })
        .expect("dagPose");
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// Weight arithmetic

/// Rescales the unlocked weights so the point sums to 1; locked ones stay. A point with nothing unlocked stays too.
pub fn normalize_point(pw: &mut Vec<(u32, f64)>, b: &SkinBind) {
    let locked: f64 = pw.iter().filter(|x| b.locked(x.0)).map(|x| x.1).sum();
    let free: f64 = pw.iter().filter(|x| !b.locked(x.0)).map(|x| x.1).sum();
    if free <= 1e-12 {
        return;
    }
    let k = (1.0 - locked).max(0.0) / free;
    for x in pw.iter_mut() {
        if !b.locked(x.0) {
            x.1 *= k;
        }
    }
    pw.retain(|x| x.1 > 1e-9);
}

/// Sets one influence's weight on a point, the rest of the unlocked influences making up the difference; if none of them
/// holds any weight, `fallback` takes it. Locked influences never change, and a locked influence can't be painted.
pub fn set_point_weight(pw: &mut Vec<(u32, f64)>, inf: u32, value: f64, b: &SkinBind, fallback: Option<u32>) {
    if b.locked(inf) {
        return;
    }
    if b.raw_edit {
        pw.retain(|x| x.0 != inf);
        if value > 1e-9 {
            pw.push((inf, value.max(0.0)));
            pw.sort_by_key(|x| x.0);
        }
        return;
    }
    let locked: f64 = pw.iter().filter(|x| x.0 != inf && b.locked(x.0)).map(|x| x.1).sum();
    let avail = (1.0 - locked).max(0.0);
    let value = value.clamp(0.0, avail);
    let others: f64 = pw.iter().filter(|x| x.0 != inf && !b.locked(x.0)).map(|x| x.1).sum();
    let rest = avail - value;
    let mut next: Vec<(u32, f64)> = Vec::with_capacity(pw.len() + 1);
    let mut value = value;
    for &(i, x) in pw.iter() {
        if i == inf {
            continue;
        }
        if b.locked(i) {
            next.push((i, x));
        } else if others > 1e-12 {
            next.push((i, x * rest / others));
        }
    }
    if others <= 1e-12 && rest > 1e-12 {
        match fallback {
            Some(fb) if fb != inf && !b.locked(fb) => next.push((fb, rest)),
            // Nowhere for the weight to go: the influence keeps it.
            _ => value = avail,
        }
    }
    if value > 1e-9 {
        next.push((inf, value));
    }
    next.retain(|x| x.1 > 1e-9);
    next.sort_by_key(|x| x.0);
    *pw = next;
}

/// The largest weights only, renormalized.
fn hold_max(pw: &mut Vec<(u32, f64)>, max: usize, b: &SkinBind) {
    if pw.len() <= max {
        return;
    }
    pw.sort_by(|x, y| y.1.total_cmp(&x.1));
    pw.truncate(max.max(1));
    pw.sort_by_key(|x| x.0);
    normalize_point(pw, b);
}

fn weight_at(pw: &[(u32, f64)], inf: u32) -> f64 {
    pw.iter().find(|x| x.0 == inf).map(|x| x.1).unwrap_or(0.0)
}

pub(crate) fn neighbours(m: &Mesh, p: u32) -> Vec<u32> {
    let mut out = Vec::new();
    m.for_each_point_edge(p, |e| out.push(m.edge_other_point(e, p)));
    out
}

/// A point's weights averaged with its neighbours', blended in by `amount`; locked influences stay as they are.
fn smoothed_point(old: &[Vec<(u32, f64)>], m: &Mesh, p: u32, amount: f64, b: &SkinBind) -> Vec<(u32, f64)> {
    let own = &old[p as usize];
    let around = neighbours(m, p);
    if around.is_empty() {
        return own.clone();
    }
    let mut avg: HashMap<u32, f64> = HashMap::new();
    for &n in &around {
        for &(i, x) in old.get(n as usize).map(|v| v.as_slice()).unwrap_or(&[]) {
            *avg.entry(i).or_default() += x / around.len() as f64;
        }
    }
    let mut keys: Vec<u32> = own.iter().map(|x| x.0).chain(avg.keys().copied()).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut next = Vec::with_capacity(keys.len());
    for i in keys {
        let a = weight_at(own, i);
        let v = if b.locked(i) { a } else { a + (avg.get(&i).copied().unwrap_or(0.0) - a) * amount };
        if v > 1e-9 {
            next.push((i, v));
        }
    }
    normalize_point(&mut next, b);
    next
}

// ---------------------------------------------------------------------------------------------------------------------
// The paint brush

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaintOp {
    Replace,
    Add,
    Scale,
    Smooth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stamp {
    Gaussian,
    Poly,
    Solid,
    Square,
}

/// The tool's settings, the reference's defaults.
#[derive(Clone, Debug)]
pub struct PaintCtx {
    pub radius: f64,
    pub opacity: f64,
    pub value: f64,
    /// -mnv, -mxv: the range the value is set in, 0 to 1 unless widened.
    pub min_value: f64,
    pub max_value: f64,
    pub op: PaintOp,
    pub stamp: Stamp,
    pub influence: String,
    pub color_feedback: bool,
    /// -ucr: the weights through a colour ramp rather than in grey.
    pub use_color_ramp: bool,
    /// -spm: 1 paints weights, 0 marquee selects, 2 paint selects.
    pub skin_paint_mode: i64,
    /// -psm: paint select adds (1), removes (2) or toggles (3).
    pub paint_select_mode: i64,
    /// -und: the weights as numbers beside their points, -ndp decimals, -ndc their colour.
    pub numeric: bool,
    pub numeric_precision: i64,
    pub numeric_color: [f64; 3],
}

impl Default for PaintCtx {
    fn default() -> Self {
        PaintCtx {
            radius: 1.0,
            opacity: 1.0,
            value: 1.0,
            min_value: 0.0,
            max_value: 1.0,
            op: PaintOp::Replace,
            stamp: Stamp::Gaussian,
            influence: String::new(),
            color_feedback: true,
            use_color_ramp: false,
            skin_paint_mode: 1,
            paint_select_mode: 1,
            numeric: false,
            numeric_precision: 2,
            numeric_color: [1.0, 1.0, 1.0],
        }
    }
}

/// The painted influence's weight at each point of a skinned mesh, for numbers shown beside them.
pub fn influence_weights(s: &Session, mesh: NodeId) -> Option<Vec<f64>> {
    let sk = skin_of(&s.graph, mesh)?;
    // With Skin Tools layers, what the current layer holds for its paint target.
    if let Some(l) = crate::skin_layers::layers_of(&s.graph, sk) {
        if let Some(id) = l.current {
            if let Some(t) = crate::skin_layers::paint_target(&s.graph, sk, &l, id) {
                return Some(crate::skin_layers::target_values(&l, id, t));
            }
        }
    }
    let inf = paint_influence(s, sk)?;
    let b = bind_of(&s.graph, sk)?;
    Some(b.weights.iter().map(|pw| weight_at(pw, inf)).collect())
}

pub(crate) fn falloff(stamp: Stamp, t: f64) -> f64 {
    if t >= 1.0 {
        return 0.0;
    }
    match stamp {
        Stamp::Gaussian => (-(t * t) * 4.0).exp(),
        Stamp::Poly => (1.0 - t * t).powi(2),
        Stamp::Solid | Stamp::Square => 1.0,
    }
}

fn bind_position(b: &SkinBind, inf: u32) -> DVec3 {
    b.bind_pre.get(inf as usize).map(|m| m.inverse().w_axis.truncate()).unwrap_or(DVec3::ZERO)
}

/// The unlocked influence other than `inf` bound nearest a world point: where weight goes when nothing else holds any.
fn nearest_other(b: &SkinBind, inf: u32, at: DVec3) -> Option<u32> {
    (0..b.bind_pre.len() as u32)
        .filter(|&i| i != inf && !b.locked(i))
        .min_by(|&x, &y| (bind_position(b, x) - at).length_squared().total_cmp(&(bind_position(b, y) - at).length_squared()))
}

/// One dab of the brush: the points of `m` (posed, in object space) within reach of a world centre change. A dab from the
/// stroke's start repeats on `b`, so the opacity builds up as the brush passes. `normal` skips points facing away.
pub fn stamp(b: &mut SkinBind, m: &Mesh, world: &DMat4, center: DVec3, normal: Option<DVec3>, inf: u32, ctx: &PaintCtx, invert: bool, smooth: bool) -> usize {
    let mut hit = Vec::new();
    for p in 0..m.point_capacity() {
        if !m.point_valid(p) || p as usize >= b.weights.len() {
            continue;
        }
        let wp = world.transform_point3(m.position(p));
        let t = (wp - center).length() / ctx.radius.max(1e-9);
        if t >= 1.0 {
            continue;
        }
        if let Some(n) = normal {
            let mut pn = DVec3::ZERO;
            for f in m.point_faces(p) {
                pn += m.face_area_vector(f);
            }
            let pn = world.transform_vector3(pn).normalize_or_zero();
            if pn.dot(n) < 0.0 {
                continue;
            }
        }
        hit.push((p, falloff(ctx.stamp, t) * ctx.opacity, wp));
    }
    let op = if smooth { PaintOp::Smooth } else { ctx.op };
    if op == PaintOp::Smooth {
        let old = b.weights.clone();
        for &(p, f, _) in &hit {
            let next = smoothed_point(&old, m, p, f, b);
            b.weights[p as usize] = next;
        }
        return hit.len();
    }
    let value = ctx.value;
    for &(p, f, wp) in &hit {
        let now = weight_at(&b.weights[p as usize], inf);
        let next = match op {
            PaintOp::Replace => now + ((if invert { 1.0 - value } else { value }) - now) * f,
            PaintOp::Add => now + (if invert { -value } else { value }) * f,
            PaintOp::Scale => now * (1.0 + ((if invert { 1.0 / value.max(1e-6) } else { value }) - 1.0) * f),
            PaintOp::Smooth => now,
        };
        let fb = nearest_other(b, inf, wp);
        let mut pw = std::mem::take(&mut b.weights[p as usize]);
        set_point_weight(&mut pw, inf, next, b, fb);
        b.weights[p as usize] = pw;
    }
    hit.len()
}

/// Sets a stroke's result as one undoable change.
pub fn commit_paint(g: &mut Graph, sk: NodeId, b: SkinBind) -> CmdResult<()> {
    set_bind(g, sk, b)
}

/// The influence the tool is painting: the one set in the context, or else the first on the skin.
pub fn paint_influence(s: &Session, sk: NodeId) -> Option<u32> {
    let g = &s.graph;
    let list = influences(g, sk);
    if !s.paint_ctx.influence.is_empty() {
        if let Ok(Some(j)) = g.find(&s.paint_ctx.influence) {
            if let Some(x) = list.iter().find(|x| x.1 == j) {
                return Some(x.0 as u32);
            }
        }
    }
    list.first().map(|x| x.0 as u32)
}

/// The weight of one influence per point, for the colour feedback.
pub fn point_weights(b: &SkinBind, inf: u32) -> Vec<f64> {
    b.weights.iter().map(|w| weight_at(w, inf)).collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Queries used by the rest of the scene

pub fn skin_of(g: &Graph, mesh: NodeId) -> Option<NodeId> {
    crate::history::history_of(g, mesh).into_iter().find(|&h| g.node(h).is_some_and(|n| n.ty().name == SKIN_TYPE))
}

pub(crate) fn geom_bind_plug(g: &Graph, skin: NodeId) -> Option<PlugRef> {
    let t = g.node(skin)?.ty();
    (t.name == SKIN_TYPE).then(|| plug(skin, t.attr_index("geomBind").unwrap()))
}

/// (matrix element, influence), by element.
pub fn influences(g: &Graph, skin: NodeId) -> Vec<(i32, NodeId)> {
    let mut v: Vec<(i32, NodeId)> = g
        .connections()
        .into_iter()
        .filter(|(d, s)| d.node == skin && d.attr == SK_MATRIX as i32 && d.element >= 0 && s.attr == Transform::WORLD_MATRIX as i32)
        .map(|(d, s)| (d.element, s.node))
        .collect();
    v.sort();
    v
}

/// The skinCluster a name stands for: itself, or the one on a mesh, a transform or a component's mesh.
pub fn skin_named(g: &Graph, name: &str) -> Option<NodeId> {
    let base = name.split('.').next().unwrap_or(name);
    let id = g.find(base).ok().flatten()?;
    if g.node(id).is_some_and(|n| n.ty().name == SKIN_TYPE) {
        return Some(id);
    }
    components::as_mesh(g, id).and_then(|m| skin_of(g, m))
}

/// The mesh shape a skinCluster deforms.
pub fn skin_geometry(g: &Graph, sk: NodeId) -> Option<NodeId> {
    let mut out = vec![plug(sk, SK_OUT)];
    while let Some(p) = out.pop() {
        for d in g.destinations(&p) {
            let n = g.node(d.node)?;
            if n.ty().is_a("mesh") {
                return Some(d.node);
            }
            if let Some(i) = n.ty().attr_index("output") {
                out.push(plug(d.node, i));
            }
        }
    }
    None
}

/// Points named: pCube1.vtx[0:3] (or a whole mesh, or any component converted), per mesh.
pub fn points_named(g: &mut Graph, names: &[String]) -> Vec<(NodeId, Vec<u32>)> {
    let mut out: Vec<(NodeId, Vec<u32>)> = Vec::new();
    for n in names {
        let (obj, comp) = match n.split_once('.') {
            Some((o, c)) => (o, Some(c)),
            None => (n.as_str(), None),
        };
        let Ok(Some(id)) = g.find(obj) else { continue };
        let Some(mesh) = components::as_mesh(g, id) else { continue };
        let ids: Vec<u32> = match comp {
            None => {
                let Some(m) = components::mesh_of(g, mesh) else { continue };
                (0..m.point_capacity()).filter(|&p| m.point_valid(p)).collect()
            }
            Some(c) => {
                let Some(m) = components::mesh_of(g, mesh) else { continue };
                let (kind, inner) = match c.split_once('[') {
                    Some((k, r)) => (k, r.trim_end_matches(']')),
                    None => continue,
                };
                let mode = match kind {
                    "vtx" | "pt" | "cv" => ComponentMode::Vertex,
                    "e" => ComponentMode::Edge,
                    "f" => ComponentMode::Face,
                    _ => continue,
                };
                let ids = expand_range(inner, match mode {
                    ComponentMode::Vertex => m.point_capacity(),
                    ComponentMode::Edge => m.edge_capacity(),
                    _ => m.face_capacity(),
                });
                if mode == ComponentMode::Vertex {
                    ids
                } else {
                    components::convert(&m, mode, &ids, ComponentMode::Vertex, false).to_vec()
                }
            }
        };
        match out.iter_mut().find(|x| x.0 == mesh) {
            Some(e) => e.1.extend(ids),
            None => out.push((mesh, ids)),
        }
    }
    out
}

fn expand_range(s: &str, cap: u32) -> Vec<u32> {
    let mut v = Vec::new();
    for part in s.split(',') {
        if part == "*" {
            v.extend(0..cap);
        } else if let Some((a, b)) = part.split_once(':') {
            let (a, b): (u32, u32) = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
            v.extend(a..=b);
        } else if let Ok(i) = part.parse() {
            v.push(i);
        }
    }
    v
}

/// The selected points of a mesh: its selected components as points, or all of them when none are.
pub(crate) fn selected_points(g: &mut Graph, mesh: NodeId) -> Vec<u32> {
    let Some(m) = components::mesh_of(g, mesh) else { return Vec::new() };
    let mode = components::mode(g);
    if mode != ComponentMode::Object {
        let ids = components::selected(g, mesh, mode);
        if !ids.is_empty() {
            return components::convert(&m, mode, ids, ComponentMode::Vertex, false).to_vec();
        }
    }
    (0..m.point_capacity()).filter(|&p| m.point_valid(p)).collect()
}

fn seg_dist(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let t = if ab.length_squared() < 1e-12 { 0.0 } else { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
    (p - (a + ab * t)).length()
}

/// Bind weights. Closest distance (method 0): a point goes to its nearest bones, falling off with distance^dropoff.
/// Closest in hierarchy (method 1): only the nearest bone and those joined to it take part, so an arm against a body
/// stays with the arm. Heat map and geodesic voxel binds (2, 3) use closest in hierarchy.
fn bind_weights(m: &Mesh, geom: &DMat4, bones: &[(DVec3, DVec3)], joined: &[Vec<usize>], method: i64, max_inf: usize, dropoff: f64) -> Vec<Vec<(u32, f64)>> {
    let mut out = vec![Vec::new(); m.point_capacity() as usize];
    for p in 0..m.point_capacity() {
        if !m.point_valid(p) {
            continue;
        }
        let wp = geom.transform_point3(m.position(p));
        let mut d: Vec<(usize, f64)> = bones.iter().enumerate().map(|(i, (a, b))| (i, seg_dist(wp, *a, *b).max(1e-6))).collect();
        d.sort_by(|a, b| a.1.total_cmp(&b.1));
        if method >= 1 {
            let first = d[0].0;
            d.retain(|x| x.0 == first || joined[first].contains(&x.0));
        }
        d.truncate(max_inf.max(1));
        let nearest = d[0].1;
        let mut w: Vec<(u32, f64)> = d.iter().map(|&(i, x)| (i as u32, (nearest / x).powf(dropoff))).collect();
        w.retain(|x| x.1 > 1e-3);
        let s: f64 = w.iter().map(|x| x.1).sum();
        for x in w.iter_mut() {
            x.1 /= s;
        }
        w.sort_by_key(|x| x.0);
        out[p as usize] = w;
    }
    out
}

fn bone_of(g: &mut Graph, j: NodeId) -> (DVec3, DVec3) {
    let a0 = world(g, j).w_axis.truncate();
    let kid = g.children(j).iter().copied().find(|&k| is_joint(g, k));
    let b0 = kid.map(|k| world(g, k).w_axis.truncate()).unwrap_or(a0);
    (a0, b0)
}

// ---------------------------------------------------------------------------------------------------------------------
// The bind pose

fn local_of(g: &Graph, j: NodeId) -> Value {
    let v = |a: usize| g.node(j).map(|n| n.data().vec3(a)).unwrap_or(DVec3::ZERO);
    let (t, r, s) = (v(Transform::TRANSLATE), v(Transform::ROTATE), v(Transform::SCALE));
    json!({"t": [t.x, t.y, t.z], "r": [r.x, r.y, r.z], "s": [s.x, s.y, s.z]})
}

fn pose_node(g: &mut Graph, name: &str, members: &[NodeId], bind: bool) -> CmdResult<NodeId> {
    let t = types::find("dagPose").unwrap();
    let n = g.create_node(&t, name, NO_NODE, true)?;
    let data: Vec<Value> = members.iter().map(|&j| local_of(g, j)).collect();
    crate::rig::set_json(g, n, 1, json!(data))?;
    if bind {
        g.set_value(plug(n, 2), PlugValue::Bool(true))?;
    }
    for (i, &j) in members.iter().enumerate() {
        g.connect(&plug(j, Transform::WORLD_MATRIX), &PlugRef::element(n, 0, i as i32), false)?;
    }
    Ok(n)
}

fn pose_members(g: &Graph, pose: NodeId) -> Vec<(i32, NodeId)> {
    let mut v: Vec<(i32, NodeId)> = g.connections().into_iter().filter(|(d, _)| d.node == pose && d.attr == 0 && d.element >= 0).map(|(d, s)| (d.element, s.node)).collect();
    v.sort();
    v
}

fn restore_pose(g: &mut Graph, pose: NodeId, only: Option<&[NodeId]>) -> CmdResult<Vec<NodeId>> {
    let data = g.node(pose).map(|n| crate::rig::json_of(n.data(), 1)).unwrap_or(Value::Null);
    let mut done = Vec::new();
    for (i, j) in pose_members(g, pose) {
        if only.is_some_and(|o| !o.contains(&j)) {
            continue;
        }
        let Some(e) = data.get(i as usize) else { continue };
        let vec = |k: &str, d: f64| {
            let f = |x: usize| e.get(k).and_then(|a| a.get(x)).and_then(Value::as_f64).unwrap_or(d);
            DVec3::new(f(0), f(1), f(2))
        };
        // A member worked out as if parented to the world (-worldParent) is put back by where it sat in the world.
        if let Some(wm) = e.get("world").and_then(Value::as_array).filter(|w| w.len() == 16) {
            let m: Vec<f64> = wm.iter().filter_map(Value::as_f64).collect();
            if m.len() == 16 {
                g.evaluate();
                crate::repeat::set_world_matrix(g, j, &DMat4::from_cols_slice(&m), None)?;
                done.push(j);
                continue;
            }
        }
        for (attr, v) in [(Transform::TRANSLATE, vec("t", 0.0)), (Transform::ROTATE, vec("r", 0.0)), (Transform::SCALE, vec("s", 1.0))] {
            let p = plug(j, attr);
            // Driven channels (constraints, IK, keys) stay with their drivers, as in the reference.
            if g.source(&p).is_none() {
                g.set_value(p, PlugValue::Vec3(v))?;
            }
        }
        done.push(j);
    }
    Ok(done)
}

/// A member's saved local transform, or None when it isn't in the pose.
fn pose_entry(g: &Graph, pose: NodeId, j: NodeId) -> Option<(i32, Value)> {
    let (i, _) = pose_members(g, pose).into_iter().find(|x| x.1 == j)?;
    let data = g.node(pose).map(|n| crate::rig::json_of(n.data(), 1)).unwrap_or(Value::Null);
    Some((i, data.get(i as usize).cloned().unwrap_or(Value::Null)))
}

fn set_pose_entry(g: &mut Graph, pose: NodeId, i: i32, e: Value) -> CmdResult<()> {
    let mut data = g.node(pose).map(|n| crate::rig::json_of(n.data(), 1)).unwrap_or(Value::Null);
    if !data.is_array() {
        data = json!([]);
    }
    let list = data.as_array_mut().unwrap();
    while list.len() <= i as usize {
        list.push(Value::Null);
    }
    list[i as usize] = e;
    crate::rig::set_json(g, pose, 1, data)
}

/// Whether a member sits where the pose has it.
fn at_pose(g: &mut Graph, j: NodeId, e: &Value) -> bool {
    if let Some(wm) = e.get("world").and_then(Value::as_array) {
        let m: Vec<f64> = wm.iter().filter_map(Value::as_f64).collect();
        let now = crate::rig::world(g, j).to_cols_array();
        return m.len() == 16 && m.iter().zip(now.iter()).all(|(a, b)| (a - b).abs() < 1e-4);
    }
    let now = local_of(g, j);
    ["t", "r", "s"].iter().all(|k| {
        let (a, b) = (e.get(*k).and_then(Value::as_array), now.get(*k).and_then(Value::as_array));
        match (a, b) {
            (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| (x.as_f64().unwrap_or(0.0) - y.as_f64().unwrap_or(0.0)).abs() < 1e-4),
            _ => true,
        }
    })
}

/// Where a member sits in the world at the pose: its pose transform under its parent as it is now.
fn world_at_pose(g: &mut Graph, j: NodeId, e: &Value) -> CmdResult<DMat4> {
    let keep = local_of(g, j);
    let set = |g: &mut Graph, e: &Value| -> CmdResult<()> {
        for (attr, k, d) in [(Transform::TRANSLATE, "t", 0.0), (Transform::ROTATE, "r", 0.0), (Transform::SCALE, "s", 1.0)] {
            let f = |x: usize| e.get(k).and_then(|a| a.get(x)).and_then(Value::as_f64).unwrap_or(d);
            g.set_value(plug(j, attr), PlugValue::Vec3(DVec3::new(f(0), f(1), f(2))))?;
        }
        Ok(())
    };
    set(g, e)?;
    g.evaluate();
    let w = crate::rig::world(g, j);
    set(g, &keep)?;
    g.evaluate();
    Ok(w)
}

fn bind_pose_of(g: &Graph, joint: NodeId) -> Option<NodeId> {
    g.nodes().into_iter().find(|&n| g.node(n).is_some_and(|x| x.ty().name == "dagPose" && x.data().bool(2)) && pose_members(g, n).iter().any(|x| x.1 == joint))
}

/// The existing bind pose shared by the influenced joints of these skins.
pub(crate) fn common_bind_pose(g: &Graph, skins: &[NodeId]) -> Option<NodeId> {
    let joints: std::collections::BTreeSet<_> = skins.iter().flat_map(|&sk| influences(g, sk))
        .map(|(_, id)| id).filter(|&id| is_joint(g, id)).collect();
    if joints.is_empty() {
        return None;
    }
    g.nodes().into_iter().find(|&id| {
        if !g.node(id).is_some_and(|n| n.ty().name == "dagPose" && n.data().bool(2)) {
            return false;
        }
        let members = pose_members(g, id);
        joints.iter().all(|j| members.iter().any(|&(_, member)| member == *j))
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// Commands

type Cmd = CommandDef<Session>;

fn f(name: &str, short: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, doc)
}

/// Whether query mode asked about a flag.
pub(crate) fn asked(a: &Args, name: &str) -> bool {
    a.bool(name) || a.get("queried").and_then(Value::as_array).is_some_and(|q| q.iter().any(|x| x == name))
}

pub(crate) fn modes(c: Cmd) -> Cmd {
    c.flag(f("edit", "e", ArgType::Bool, "Edit mode."))
        .flag(f("query", "q", ArgType::Bool, "Query mode."))
        .flag(f("queried", "", ArgType::List, "Flags asked about in query mode."))
}

/// Flat name/value pairs from `[j, w, j, w]` or Python's `[(j, w), (j, w)]` or `(j, w)`.
fn pairs(v: &Value) -> Vec<(String, f64)> {
    let mut flat = Vec::new();
    fn walk(v: &Value, out: &mut Vec<Value>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            x => out.push(x.clone()),
        }
    }
    walk(v, &mut flat);
    flat.chunks(2).filter_map(|c| Some((c.first()?.as_str()?.to_string(), c.get(1)?.as_f64()?))).collect()
}

fn names_list(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

fn skeleton_of(g: &Graph, joint: NodeId) -> Vec<NodeId> {
    let mut root = joint;
    while g.parent(root) != NO_NODE && is_joint(g, g.parent(root)) {
        root = g.parent(root);
    }
    let mut all = vec![root];
    all.extend(g.descendants(root).into_iter().filter(|&d| is_joint(g, d)));
    all
}

fn hold_all(g: &Graph, sk: NodeId, b: &mut SkinBind) {
    let n = g.node(sk);
    if n.is_some_and(|n| n.data().bool(SK_MAINTAIN)) {
        let max = n.map(|n| n.data().int(SK_MAX_INF)).unwrap_or(5).max(1) as usize;
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        for w in b.weights.iter_mut() {
            hold_max(w, max, &locks);
        }
    }
}

/// Shown in the views: itself and every parent visible, nothing hidden by a display override.
fn shown(g: &Graph, id: NodeId) -> bool {
    let mut n = id;
    while n != NO_NODE {
        let Some(node) = g.node(n) else { return false };
        if node.ty().dag && !node.bool(crate::transform::DagNode::VISIBILITY) {
            return false;
        }
        if crate::draw_style::hidden_by_override(g, n) {
            return false;
        }
        n = g.parent(n);
    }
    true
}

/// Whether the joints stand as a bind pose of theirs recorded them.
fn at_bind_pose(g: &Graph, joints: &[NodeId]) -> bool {
    joints.iter().all(|&j| {
        let Some(pose) = bind_pose_of(g, j) else { return true };
        let data = g.node(pose).map(|n| crate::rig::json_of(n.data(), 1)).unwrap_or(Value::Null);
        let Some(&(i, _)) = pose_members(g, pose).iter().find(|m| m.1 == j) else { return true };
        let Some(e) = data.get(i as usize) else { return true };
        let now = local_of(g, j);
        ["t", "r", "s"].iter().all(|k| (0..3).all(|x| {
            let a = e.get(k).and_then(|v| v.get(x)).and_then(Value::as_f64).unwrap_or(if *k == "s" { 1.0 } else { 0.0 });
            let b = now.get(k).and_then(|v| v.get(x)).and_then(Value::as_f64).unwrap_or(0.0);
            (a - b).abs() < 1e-4
        }))
    })
}

fn bind(s: &mut Session, a: &Args, names: &[String]) -> CmdResult {
    let g = &mut s.graph;
    let mut joints = Vec::new();
    let mut mesh = None;
    // Hidden joints and geometry are left out unless -ihs, as the reference's Include hidden selections on creation.
    let hidden_too = a.bool("includeHiddenSelections");
    for n in names {
        let id = find(g, n, "skinCluster")?;
        if !hidden_too && !shown(g, id) {
            continue;
        }
        if g.node(id).is_some_and(|x| x.ty().is_a("transform")) && !components::as_mesh(g, id).is_some() {
            joints.push(id);
        } else if let Some(m) = components::as_mesh(g, id) {
            mesh = Some(m);
        }
    }
    let Some(mesh) = mesh else { fail!("skinCluster: name or select joints and a mesh{}", if hidden_too { "" } else { " (hidden ones count only with -includeHiddenSelections)" }) };
    if joints.is_empty() {
        fail!("skinCluster: name or select the joints to bind to");
    }
    // -multi: a second skin on the same geometry is allowed.
    if skin_of(g, mesh).is_some() && !a.bool("multi") {
        fail!("skinCluster: {} is already skinned (-multi allows another skinCluster)", components::display_path(g, mesh));
    }
    // The whole skeleton unless -tsb.
    if !a.bool("toSelectedBones") {
        if let Some(&j0) = joints.iter().find(|&&j| is_joint(g, j)) {
            for j in skeleton_of(g, j0) {
                if !joints.contains(&j) && (hidden_too || shown(g, j)) {
                    joints.push(j);
                }
            }
        }
    }
    // -toSkeletonAndTransforms: the transforms in the hierarchy are influences too, not just the joints.
    if a.bool("toSkeletonAndTransforms") {
        let mut roots: Vec<NodeId> = Vec::new();
        for &j in &joints {
            let mut r = j;
            while g.parent(r) != NO_NODE {
                r = g.parent(r);
            }
            if !roots.contains(&r) {
                roots.push(r);
            }
        }
        let mesh_xf = crate::dag::transform_of(g, mesh);
        for r in roots {
            let mut all = vec![r];
            all.extend(g.descendants(r));
            for d in all {
                let is_xf = g.node(d).is_some_and(|x| x.ty().is_a("transform"));
                if is_xf && d != mesh_xf && components::as_mesh(g, d).is_none() && !joints.contains(&d) && (hidden_too || shown(g, d)) {
                    joints.push(d);
                }
            }
        }
    }
    // A skeleton that has a bind pose: unless more than one is allowed, it must stand in it.
    let skeleton_now: Vec<NodeId> = joints.iter().copied().filter(|&j| is_joint(g, j)).collect();
    let has_pose = skeleton_now.iter().any(|&j| bind_pose_of(g, j).is_some());
    // Given: the Bind Skin options' choice. Not given, as a script's skinCluster: bound as it stands.
    let multiple = a.bool("multipleBindPose");
    if has_pose && a.has("multipleBindPose") && !multiple && !at_bind_pose(g, &skeleton_now) {
        fail!("skinCluster: the skeleton is not in its bind pose: go to the bind pose first, or allow multiple bind poses (-multipleBindPose)");
    }
    g.evaluate();
    let Some(cage) = crate::modifiers::cage(g, mesh) else { fail!("skinCluster: not a mesh") };
    let geom = world(g, crate::dag::transform_of(g, mesh));
    let jw: Vec<DMat4> = joints.iter().map(|&j| world(g, j)).collect();
    let bones: Vec<(DVec3, DVec3)> = joints.iter().map(|&j| bone_of(g, j)).collect();
    let joined: Vec<Vec<usize>> = joints
        .iter()
        .map(|&j| {
            joints
                .iter()
                .enumerate()
                .filter(|&(_, &o)| o != j && (g.parent(o) == j || g.parent(j) == o))
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    let max_inf = a.int("maximumInfluences", 5).max(1);
    let dropoff = a.float("dropoffRate", 4.0);
    let method = a.int("bindMethod", 0);
    let heat_falloff = a.float("heatmapFalloff", 0.68);
    let mut weights = if method == 2 { crate::skin_extra::heat_weights(&cage, &geom, &bones, max_inf as usize, heat_falloff) } else { bind_weights(&cage, &geom, &bones, &joined, method, max_inf as usize, dropoff) };
    let mut jw = jw;
    // -rui: influences no point would take weight from are not bound.
    if a.bool("removeUnusedInfluence") {
        let used: Vec<bool> = (0..joints.len()).map(|i| weights.iter().any(|w| weight_at(w, i as u32) > 0.0)).collect();
        if used.iter().any(|u| *u) && used.iter().any(|u| !*u) {
            let mut remap = vec![u32::MAX; joints.len()];
            let mut k = 0u32;
            for (i, u) in used.iter().enumerate() {
                if *u {
                    remap[i] = k;
                    k += 1;
                }
            }
            for w in weights.iter_mut() {
                w.retain(|x| used[x.0 as usize]);
                w.iter_mut().for_each(|x| x.0 = remap[x.0 as usize]);
            }
            fn keep<T>(v: &mut Vec<T>, used: &[bool]) {
                let mut i = 0;
                v.retain(|_| {
                    i += 1;
                    used[i - 1]
                });
            }
            keep(&mut joints, &used);
            keep(&mut jw, &used);
        }
    }
    let data = SkinBind { bind_pre: jw.iter().map(|m| m.inverse()).collect(), geom, weights, locks: vec![false; joints.len()], raw_edit: false };
    g.open_chunk("Bind Skin");
    let r = (|| -> CmdResult<NodeId> {
        let t = types::find(SKIN_TYPE).unwrap();
        let (base, src) = crate::history::upstream(g, mesh)?;
        let src = crate::deform_sets::orig_source(g, mesh, src)?;
        let sk = g.create_node(&t, &a.string("name", "skinCluster1"), NO_NODE, true)?;
        set_bind(g, sk, data)?;
        crate::deform_sets::make_set(g, sk, mesh)?;
        g.set_value(plug(sk, SK_HEAT), PlugValue::Float(heat_falloff))?;
        g.set_value(plug(sk, SK_BIND_METHOD), PlugValue::Int(method))?;
        g.set_value(plug(sk, SK_MAX_INF), PlugValue::Int(max_inf))?;
        g.set_value(plug(sk, SK_DROPOFF), PlugValue::Float(dropoff))?;
        g.set_value(plug(sk, SK_METHOD), PlugValue::Int(a.int("skinMethod", 0)))?;
        g.set_value(plug(sk, SK_NORMALIZE), PlugValue::Int(a.int("normalizeWeights", 1)))?;
        if a.bool("obeyMaxInfluences") {
            g.set_value(plug(sk, SK_MAINTAIN), PlugValue::Bool(true))?;
        }
        for (i, &j) in joints.iter().enumerate() {
            g.connect(&plug(j, Transform::WORLD_MATRIX), &PlugRef::element(sk, SK_MATRIX as i32, i as i32), false)?;
        }
        g.disconnect(&base);
        g.connect(&src, &plug(sk, SK_IN), false)?;
        g.connect(&plug(sk, SK_OUT), &base, false)?;
        // Joints the skeleton's bind pose doesn't yet know go in a bind pose of their own.
        // With multiple bind poses allowed, a skeleton bound again in another pose has that pose as a bind pose too.
        let skeleton: Vec<NodeId> = joints.iter().copied().filter(|&j| is_joint(g, j)).collect();
        if !skeleton.is_empty() && (!skeleton.iter().all(|&j| bind_pose_of(g, j).is_some()) || (multiple && !at_bind_pose(g, &skeleton))) {
            pose_node(g, "bindPose1", &skeleton, true)?;
        }
        // The bound geometry's transform is locked, as the reference locks it: the joints move the points now, and a
        // move of the object itself would be a second transform on top of theirs.
        lock_bound_transform(g, mesh, true)?;
        Ok(sk)
    })();
    g.close_chunk();
    let sk = r?;
    Ok(json!([g.path(sk)]))
}

/// A skin a file brought: its influences, their bind pre-matrices, the geometry's world matrix at bind and each point's
/// weights, as they are. The bind pose takes `pose`'s channels for the joints it names (a joint's channels at bind), the
/// joints' present channels otherwise. Returns the skinCluster.
#[allow(clippy::too_many_arguments)]
pub fn bind_imported(g: &mut Graph, object: NodeId, joints: &[NodeId], bind_pre: Vec<DMat4>, geom: DMat4, weights: Vec<Vec<(u32, f64)>>, normalize: bool, pose: &[(NodeId, Value)]) -> CmdResult<NodeId> {
    let Some(mesh) = components::as_mesh(g, object) else { fail!("skinCluster: not a mesh") };
    if skin_of(g, mesh).is_some() {
        fail!("skinCluster: {} is already skinned", components::display_path(g, mesh));
    }
    let max_inf = weights.iter().map(Vec::len).max().unwrap_or(1).max(1) as i64;
    let mut weights = weights;
    if normalize {
        for w in weights.iter_mut() {
            let sum: f64 = w.iter().map(|x| x.1).sum();
            if sum > 1e-12 && (sum - 1.0).abs() > 1e-9 {
                w.iter_mut().for_each(|x| x.1 /= sum);
            }
        }
    }
    let data = SkinBind { bind_pre, geom, weights, locks: vec![false; joints.len()], raw_edit: false };
    let t = types::find(SKIN_TYPE).unwrap();
    let (base, src) = crate::history::upstream(g, mesh)?;
    let src = crate::deform_sets::orig_source(g, mesh, src)?;
    let sk = g.create_node(&t, "skinCluster1", NO_NODE, true)?;
    set_bind(g, sk, data)?;
    g.set_value(plug(sk, SK_MAX_INF), PlugValue::Int(max_inf))?;
    g.set_value(plug(sk, SK_NORMALIZE), PlugValue::Int(1))?;
    for (i, &j) in joints.iter().enumerate() {
        g.connect(&plug(j, Transform::WORLD_MATRIX), &PlugRef::element(sk, SK_MATRIX as i32, i as i32), false)?;
    }
    g.disconnect(&base);
    g.connect(&src, &plug(sk, SK_IN), false)?;
    g.connect(&plug(sk, SK_OUT), &base, false)?;
    let mut members: Vec<NodeId> = pose.iter().map(|p| p.0).filter(|&j| is_joint(g, j)).collect();
    for &j in joints {
        if is_joint(g, j) && !members.contains(&j) {
            members.push(j);
        }
    }
    if !members.is_empty() && !members.iter().all(|&j| bind_pose_of(g, j).is_some()) {
        let n = pose_node(g, "bindPose1", &members, true)?;
        let data: Vec<Value> = members.iter().map(|&j| pose.iter().find(|p| p.0 == j).map(|p| p.1.clone()).unwrap_or_else(|| local_of(g, j))).collect();
        crate::rig::set_json(g, n, 1, json!(data))?;
    }
    lock_bound_transform(g, mesh, true)?;
    Ok(sk)
}

/// Computes weights for all skins against one world-space volume before changing any bind data.
pub(crate) fn voxel_weights(
    g: &mut Graph, skins: &[NodeId], resolution: i64, validate: bool, max: usize, stiffness: f64,
    mut accelerator: Option<aztek_geo::voxel_bind::DistanceBackend>,
) -> CmdResult<Vec<Vec<Vec<(u32, f64)>>>> {
    use aztek_geo::mesh::Bounds;
    use aztek_geo::triangulate::triangulate;
    use aztek_geo::voxel_bind::Volume;

    let mut bounds = Bounds::default();
    let mut triangles = Vec::new();
    let mut geometry = Vec::new();
    g.evaluate();
    for &sk in skins {
        let Some(bind) = bind_of(g, sk) else { fail!("geomBind: {} has no bind data", g.path(sk)) };
        let input = g.value(&plug(sk, SK_IN))?;
        let Some(mesh) = input.as_mesh() else { fail!("geomBind: {} has no input mesh", g.path(sk)) };
        let mut points = Vec::new();
        for p in 0..mesh.point_capacity() {
            if mesh.point_valid(p) {
                let p = bind.geom.transform_point3(mesh.position(p));
                if !p.is_finite() {
                    fail!("geomBind: {} has a non-finite bind-space vertex", g.path(sk));
                }
                bounds.extend(p);
                points.push(Some(p));
            } else {
                points.push(None);
            }
        }
        let reflected = bind.geom.determinant() < 0.0;
        for corners in triangulate(mesh, &Default::default()).corners.chunks_exact(3) {
            let mut v = std::array::from_fn(|k| points[mesh.corner_point(corners[k]) as usize].unwrap());
            if reflected {
                v.swap(1, 2);
            }
            triangles.push(v);
        }
        let mut joints = Vec::new();
        for (index, joint) in influences(g, sk) {
            // Use the held rest pose. Live pre-matrix connections can move with a posed rig.
            let position = bind.bind_pre.get(index as usize)
                .filter(|m| m.is_finite() && m.determinant() != 0.0)
                .map(|m| m.inverse().w_axis.truncate())
                .filter(|p| p.is_finite());
            let Some(position) = position else {
                fail!("geomBind: {} influence {} has no valid bind matrix", g.path(sk), g.path(joint));
            };
            joints.push((index as u32, joint, position));
        }
        if joints.is_empty() {
            fail!("geomBind: {} has no influences", g.path(sk));
        }
        geometry.push((points, joints));
    }

    let mut volume = Volume::new(bounds, &triangles, resolution).map_err(|e| aztek_ops::CommandError::new(format!("geomBind: {e}")))?;
    let mut result = Vec::new();
    for (&sk, (points, joints)) in skins.iter().zip(geometry) {
        volume.clear_targets();
        let vertices: Vec<_> = points.iter().map(|p| p.map(|p| volume.vertex(p))).collect();
        let mut accelerated = accelerator.and_then(|backend| match volume.accelerate(backend) {
            Ok(pass) => Some(pass),
            Err(e) => {
                log::warn!("geomBind: GPU setup failed, using CPU: {e}");
                accelerator = None;
                None
            }
        });
        let mut weights: Vec<Vec<(u32, f64)>> = vec![Vec::new(); points.len()];
        for &(index, joint, position) in &joints {
            let mut segments: Vec<_> = joints.iter().filter(|(_, child, _)| g.parent(*child) == joint)
                .map(|&(_, _, p)| (position, p)).collect();
            if segments.is_empty() {
                segments.push((position, position));
            }
            let seeded = accelerated.as_mut().map(|pass| volume.propagate_accelerated(&segments, pass));
            let seeded = match seeded {
                Some(Ok(seeded)) => seeded,
                Some(Err(e)) => {
                    log::warn!("geomBind: GPU traversal failed, using CPU: {e}");
                    accelerated = None;
                    accelerator = None;
                    volume.propagate(&segments)
                }
                None => volume.propagate(&segments),
            };
            if !seeded {
                if validate {
                    fail!("geomBind: {} influence {} has no occupied bind voxels. Enclose the influence or disable voxel validation.", g.path(sk), g.path(joint));
                }
                continue;
            }
            for (vertex, weights) in vertices.iter().zip(&mut weights) {
                let Some(weight) = vertex.and_then(|v| volume.weight(v, stiffness)) else { continue };
                if max == usize::MAX {
                    weights.push((index, weight));
                    continue;
                }
                let rank = weights.partition_point(|&(i, w)| w > weight || (w == weight && i < index));
                if rank < max {
                    if weights.len() == max {
                        weights.pop();
                    }
                    weights.insert(rank, (index, weight));
                }
            }
        }
        for (index, (point, weights)) in points.into_iter().zip(&mut weights).enumerate() {
            let Some(point) = point else { continue };
            if weights.is_empty() {
                if validate {
                    fail!("geomBind: {} vertex {index} is unreachable from its influences. Check connected geometry or disable voxel validation.", g.path(sk));
                }
                let &(closest, _, _) = joints.iter().min_by(|a, b| a.2.distance_squared(point).total_cmp(&b.2.distance_squared(point))).unwrap();
                weights.push((closest, 1.0));
            } else {
                let sum = weights.iter().map(|&(_, w)| w).sum::<f64>();
                weights.sort_unstable_by_key(|&(index, _)| index);
                for (_, weight) in weights {
                    *weight /= sum;
                }
            }
        }
        result.push(weights);
    }
    Ok(result)
}

/// Frees the transform a skin bound: what deleting the skin's history does (#207).
pub(crate) fn unlock_bound_transform(g: &mut Graph, mesh: NodeId) -> CmdResult<()> {
    lock_bound_transform(g, mesh, false)
}

/// Locks or frees translate, rotate and scale on the transform over a bound shape.
fn lock_bound_transform(g: &mut Graph, mesh: NodeId, locked: bool) -> CmdResult<()> {
    let xf = if g.node(mesh).is_some_and(|n| n.ty().is_a("transform")) { mesh } else { g.parent(mesh) };
    if xf == NO_NODE || !g.node(xf).is_some_and(|n| n.ty().is_a("transform")) {
        return Ok(());
    }
    for attr in [Transform::TRANSLATE, Transform::ROTATE, Transform::SCALE] {
        for c in 0..3 {
            g.set_locked(&PlugRef { component: c, ..plug(xf, attr) }, locked)?;
        }
    }
    Ok(())
}

fn unbind(g: &mut Graph, mesh: NodeId, keep_history: bool) -> CmdResult<()> {
    let Some(sk) = skin_of(g, mesh) else { return Ok(()) };
    if keep_history {
        // The skinning stops but the node stays, as Detach Skin with history kept does.
        g.set_value(plug(sk, SK_ENVELOPE), PlugValue::Float(0.0))?;
        return Ok(());
    }
    let src = g.source(&plug(sk, SK_IN));
    let dsts = g.destinations(&plug(sk, SK_OUT));
    lock_bound_transform(g, mesh, false)?;
    g.delete_node(sk)?;
    if let Some(src) = src {
        for d in dsts {
            g.connect(&src, &d, true)?;
        }
    }
    Ok(())
}

fn skin_cluster_query(s: &mut Session, a: &Args, names: &[String]) -> CmdResult {
    let g = &mut s.graph;
    let n = match names.first() {
        Some(n) => n.clone(),
        None => match g.selection().last() {
            Some(&id) => g.path(id),
            None => fail!("skinCluster: name a skinCluster or a skinned mesh"),
        },
    };
    let Some(sk) = skin_named(g, &n) else { fail!("skinCluster: {n} has no skin") };
    let attr_i = |g: &Graph, at: usize| g.node(sk).map(|x| x.data().int(at)).unwrap_or(0);
    if asked(a, "geometry") {
        return Ok(json!(skin_geometry(g, sk).map(|m| vec![g.path(m)]).unwrap_or_default()));
    }
    if asked(a, "maximumInfluences") {
        return Ok(json!(attr_i(g, SK_MAX_INF)));
    }
    if asked(a, "obeyMaxInfluences") {
        return Ok(json!(g.node(sk).is_some_and(|x| x.data().bool(SK_MAINTAIN))));
    }
    if asked(a, "skinMethod") {
        return Ok(json!(attr_i(g, SK_METHOD)));
    }
    if asked(a, "normalizeWeights") {
        return Ok(json!(attr_i(g, SK_NORMALIZE)));
    }
    if asked(a, "bindMethod") {
        return Ok(json!(attr_i(g, SK_BIND_METHOD)));
    }
    if asked(a, "heatmapFalloff") {
        return Ok(json!(g.node(sk).map(|x| x.data().float(SK_HEAT)).unwrap_or(0.68)));
    }
    if asked(a, "moveJointsMode") {
        return Ok(json!(g.node(sk).is_some_and(|x| x.data().bool(SK_MOVE))));
    }
    if asked(a, "dropoffRate") {
        return Ok(json!(g.node(sk).map(|x| x.data().float(SK_DROPOFF)).unwrap_or(4.0)));
    }
    let list = influences(g, sk);
    let bind = bind_of(g, sk).unwrap_or_default();
    if asked(a, "lockWeights") {
        let name = a.get("influence").and_then(Value::as_str).map(str::to_string);
        let Some(name) = name else { fail!("skinCluster: -q -lw needs -inf joint") };
        let j = find(g, &name, "skinCluster")?;
        let e = list.iter().find(|x| x.1 == j);
        return Ok(json!(e.is_some_and(|e| bind.locked(e.0 as u32))));
    }
    if asked(a, "weightedInfluence") {
        let used: Vec<String> = list
            .iter()
            .filter(|(i, _)| bind.weights.iter().any(|w| weight_at(w, *i as u32) > 0.0))
            .map(|&(_, j)| g.path(j))
            .collect();
        return Ok(json!(used));
    }
    Ok(json!(list.iter().map(|x| g.path(x.1)).collect::<Vec<_>>()))
}

fn skin_cluster_edit(s: &mut Session, a: &Args, names: &[String]) -> CmdResult {
    if a.bool("unbind") || a.bool("unbindKeepHistory") {
        let g = &mut s.graph;
        let list: Vec<String> = if names.is_empty() { g.selection().iter().map(|&i| g.path(i)).collect() } else { names.to_vec() };
        for n in &list {
            let id = find(g, n, "skinCluster")?;
            let mesh = if g.node(id).is_some_and(|x| x.ty().name == SKIN_TYPE) { skin_geometry(g, id) } else { components::as_mesh(g, id) };
            if let Some(m) = mesh {
                unbind(g, m, a.bool("unbindKeepHistory"))?;
            }
        }
        return Ok(Value::Null);
    }
    let g = &mut s.graph;
    let named = match names.first() {
        Some(n) => n.clone(),
        None => match g.selection().last() {
            Some(&id) => g.path(id),
            None => fail!("skinCluster: name a skinCluster or a skinned mesh"),
        },
    };
    let Some(sk) = skin_named(g, &named) else { fail!("skinCluster: {named} has no skin") };
    let mut b = (*bind_of(g, sk).unwrap_or_default()).clone();
    g.evaluate();
    let mut changed = false;
    if a.has("moveJointsMode") {
        let on = a.bool("moveJointsMode");
        let was = g.node(sk).is_some_and(|x| x.data().bool(SK_MOVE));
        g.set_value(plug(sk, SK_MOVE), PlugValue::Bool(on))?;
        // Leaving it: where the joints now are is the bind pose, so the mesh stays where it is.
        if was && !on {
            for (i, j) in influences(g, sk) {
                b.bind_pre[i as usize] = world(g, j).inverse();
            }
            changed = true;
        }
    }
    if a.has("heatmapFalloff") {
        g.set_value(plug(sk, SK_HEAT), PlugValue::Float(a.float("heatmapFalloff", 0.68)))?;
    }
    for (flag, at) in [("skinMethod", SK_METHOD), ("maximumInfluences", SK_MAX_INF), ("normalizeWeights", SK_NORMALIZE)] {
        if a.has(flag) {
            g.set_value(plug(sk, at), PlugValue::Int(a.int(flag, 0)))?;
        }
    }
    let smooth_weights = a.has("smoothWeights");
    if a.has("obeyMaxInfluences") && !smooth_weights {
        g.set_value(plug(sk, SK_MAINTAIN), PlugValue::Bool(a.bool("obeyMaxInfluences")))?;
        changed = true;
    }
    if let Some(list) = a.get("addInfluence") {
        for n in names_list(list) {
            let j = find(g, &n, "skinCluster")?;
            let cur = influences(g, sk);
            if cur.iter().any(|x| x.1 == j) {
                continue;
            }
            let i = cur.iter().map(|x| x.0 + 1).max().unwrap_or(0).max(b.bind_pre.len() as i32);
            if b.bind_pre.len() <= i as usize {
                b.bind_pre.resize(i as usize + 1, DMat4::IDENTITY);
                b.locks.resize(i as usize + 1, false);
            }
            b.bind_pre[i as usize] = world(g, j).inverse();
            g.connect(&plug(j, Transform::WORLD_MATRIX), &PlugRef::element(sk, SK_MATRIX as i32, i), false)?;
            let wt = a.float("weight", 0.0);
            if a.bool("useGeometry") {
                let Some(inf_mesh) = components::as_mesh(g, j) else { fail!("skinCluster: {n} is not a mesh, for -ug") };
                let (Some(own), Some(other)) = (skin_geometry(g, sk).and_then(|m| crate::modifiers::cage(g, m)), crate::modifiers::cage(g, inf_mesh)) else { fail!("skinCluster: no geometry") };
                let xf = crate::dag::transform_of(g, inf_mesh);
                let wm = world(g, xf);
                let rate = a.float("dropoffRate", 4.0);
                crate::skin_extra::geometry_influence_weights(&mut b, &own, i as u32, &other, &wm, rate);
            } else if wt > 0.0 {
                for w in b.weights.iter_mut() {
                    w.push((i as u32, wt));
                    normalize_point(w, &SkinBind { locks: b.locks.clone(), ..Default::default() });
                }
            }
            changed = true;
        }
    }
    let mut removal = Vec::new();
    if let Some(list) = a.get("removeInfluence") {
        for n in names_list(list) {
            removal.push(find(g, &n, "skinCluster")?);
        }
    }
    if a.bool("removeUnusedInfluence") {
        for (i, j) in influences(g, sk) {
            if !b.weights.iter().any(|w| weight_at(w, i as u32) > 0.0) {
                removal.push(j);
            }
        }
    }
    for j in removal {
        let cur = influences(g, sk);
        let Some(&(i, _)) = cur.iter().find(|x| x.1 == j) else { continue };
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        for w in b.weights.iter_mut() {
            if weight_at(w, i as u32) > 0.0 {
                w.retain(|x| x.0 != i as u32);
                normalize_point(w, &locks);
            }
        }
        g.disconnect(&PlugRef::element(sk, SK_MATRIX as i32, i));
        changed = true;
    }
    if a.has("lockWeights") {
        let name = a.get("influence").and_then(Value::as_str).map(str::to_string);
        let cur = influences(g, sk);
        let targets: Vec<i32> = match name {
            Some(n) => {
                let j = find(g, &n, "skinCluster")?;
                cur.iter().filter(|x| x.1 == j).map(|x| x.0).collect()
            }
            None => cur.iter().map(|x| x.0).collect(),
        };
        b.locks.resize(b.bind_pre.len(), false);
        for i in targets {
            b.locks[i as usize] = a.bool("lockWeights");
        }
        changed = true;
    }
    if a.bool("forceNormalizeWeights") {
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        let mut ids: Vec<u32> = Vec::new();
        if let Some(m) = skin_geometry(g, sk) {
            ids = selected_points(g, m);
        }
        for p in ids {
            if let Some(w) = b.weights.get_mut(p as usize) {
                normalize_point(w, &locks);
            }
        }
        changed = true;
    }
    if smooth_weights {
        let Some(mesh) = skin_geometry(g, sk) else { fail!("skinCluster: no geometry") };
        let Some(m) = crate::modifiers::cage(g, mesh) else { fail!("skinCluster: no geometry") };
        let amount = a.float("smoothWeights", 0.5).clamp(0.0, 1.0);
        let iters = a.int("smoothWeightsMaxIterations", 2).max(1);
        let ids = selected_points(g, mesh);
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        for _ in 0..iters {
            let old = b.weights.clone();
            for &p in &ids {
                if (p as usize) < old.len() {
                    b.weights[p as usize] = smoothed_point(&old, &m, p, amount, &locks);
                }
            }
        }
        // The smoothing option caps only the selected points and does not change the cluster's setting.
        if let Some(node) = g.node(sk) {
            if a.bool("obeyMaxInfluences") || node.data().bool(SK_MAINTAIN) {
                let max = node.data().int(SK_MAX_INF).max(1) as usize;
                for p in ids {
                    if let Some(w) = b.weights.get_mut(p as usize) {
                        hold_max(w, max, &locks);
                    }
                }
            }
        }
    }
    if a.bool("recacheBindMatrices") {
        for (i, j) in influences(g, sk) {
            b.bind_pre[i as usize] = world(g, j).inverse();
        }
        changed = true;
    }
    if changed {
        hold_all(g, sk, &mut b);
    }
    if changed || smooth_weights {
        set_bind(g, sk, b)?;
    }
    Ok(Value::Null)
}

fn skin_percent(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    let g = &mut s.graph;
    let Some(skin_name) = names.first() else { fail!("skinPercent: name the skinCluster") };
    let Some(sk) = skin_named(g, skin_name) else { fail!("skinPercent: no skinCluster {skin_name}") };
    let list = influences(g, sk);
    let targets = if names.len() > 1 {
        points_named(g, &names[1..])
    } else {
        match skin_geometry(g, sk) {
            Some(m) => {
                let ids = selected_points(g, m);
                vec![(m, ids)]
            }
            None => Vec::new(),
        }
    };
    let pts: Vec<u32> = targets.iter().flat_map(|x| x.1.iter().copied()).collect();
    let mut b = (*bind_of(g, sk).unwrap_or_default()).clone();
    let inf_named = |g: &Graph, n: &str| -> CmdResult<u32> {
        let j = find(g, n, "skinPercent")?;
        match list.iter().find(|x| x.1 == j) {
            Some(e) => Ok(e.0 as u32),
            None => fail!("skinPercent: {n} is not an influence of {skin_name}"),
        }
    };
    if a.bool("query") {
        let ib = a.float("ignoreBelow", 0.0);
        let wants_value = asked(a, "value");
        let t = a.get("transform");
        if let (Some(tn), true) = (t.and_then(Value::as_str), true) {
            // One influence's weight: averaged over the points, as the reference.
            let i = inf_named(g, tn)?;
            let total: f64 = pts.iter().map(|&p| b.weights.get(p as usize).map(|w| weight_at(w, i)).unwrap_or(0.0)).sum();
            return Ok(json!(total / pts.len().max(1) as f64));
        }
        if pts.is_empty() {
            fail!("skinPercent: name a vertex");
        }
        let avg = |i: i32| -> f64 { pts.iter().map(|&p| b.weights.get(p as usize).map(|w| weight_at(w, i as u32)).unwrap_or(0.0)).sum::<f64>() / pts.len() as f64 };
        let kept: Vec<&(i32, NodeId)> = list.iter().filter(|x| ib <= 0.0 || avg(x.0) > ib).collect();
        if wants_value {
            return Ok(json!(kept.iter().map(|x| avg(x.0)).collect::<Vec<_>>()));
        }
        return Ok(json!(kept.iter().map(|x| g.path(x.1)).collect::<Vec<_>>()));
    }
    if let Some(v) = a.get("dqBlendWeight").and_then(Value::as_f64) {
        let size = b.weights.len();
        let mut bw = g.node(sk).and_then(|n| crate::deform::floats_of(n.data(), SK_BLEND)).map(|x| x.0.clone()).unwrap_or_else(|| vec![0.0; size]);
        bw.resize(size, 0.0);
        for &p in &pts {
            if let Some(x) = bw.get_mut(p as usize) {
                *x = v.clamp(0.0, 1.0);
            }
        }
        crate::deform::set_floats(g, sk, SK_BLEND, bw)?;
        if !["transformValue", "transformMoveWeights", "pruneWeights", "normalize", "resetToDefault"].iter().any(|x| a.has(x)) {
            return Ok(Value::Null);
        }
    }
    let mut touched = false;
    if a.bool("resetToDefault") {
        let Some(mesh) = skin_geometry(g, sk) else { fail!("skinPercent: no geometry") };
        let Some(m) = crate::modifiers::cage(g, mesh) else { fail!("skinPercent: no geometry") };
        let bones: Vec<(DVec3, DVec3)> = list.iter().map(|x| x.1).collect::<Vec<_>>().into_iter().map(|j| bone_of(g, j)).collect();
        let joined = vec![Vec::new(); bones.len()];
        let mi = g.node(sk).map(|n| n.data().int(SK_MAX_INF)).unwrap_or(5).max(1) as usize;
        let dr = g.node(sk).map(|n| n.data().float(SK_DROPOFF)).unwrap_or(4.0);
        let fresh = bind_weights(&m, &b.geom, &bones, &joined, 0, mi, dr);
        for &p in &pts {
            if let (Some(w), Some(n)) = (b.weights.get_mut(p as usize), fresh.get(p as usize)) {
                *w = n.iter().map(|&(i, x)| (list[i as usize].0 as u32, x)).collect();
            }
        }
        touched = true;
    }
    if let Some(tv) = a.get("transformValue") {
        let rel = a.bool("relative");
        let sets: Vec<(u32, f64)> = pairs(tv).iter().map(|(n, v)| Ok((inf_named(g, n)?, *v))).collect::<CmdResult<_>>()?;
        let zero_rest = a.bool("zeroRemainingInfluences");
        let locks = SkinBind { locks: b.locks.clone(), raw_edit: b.raw_edit, ..Default::default() };
        for &p in &pts {
            let Some(mut pw) = b.weights.get(p as usize).cloned() else { continue };
            if zero_rest {
                pw.retain(|x| locks.locked(x.0));
            }
            let at = b.geom.transform_point3(DVec3::ZERO);
            for &(i, v) in &sets {
                let now = weight_at(&pw, i);
                let next = if rel { now + v } else { v };
                set_point_weight(&mut pw, i, next, &locks, nearest_other(&b, i, at));
            }
            b.weights[p as usize] = pw;
        }
        touched = true;
    }
    if let Some(tm) = a.get("transformMoveWeights") {
        // The first influence named gives its weight to the others, the reference's -tmw source -tmw target...:
        // shared evenly by the targets that aren't held.
        let list_names = names_list(tm);
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        if list_names.len() < 2 {
            fail!("skinPercent: -transformMoveWeights needs a source and at least one target");
        }
        let from = inf_named(g, &list_names[0])?;
        let mut targets = Vec::new();
        for n in &list_names[1..] {
            let t = inf_named(g, n)?;
            if t != from && !locks.locked(t) && !targets.contains(&t) {
                targets.push(t);
            }
        }
        if !targets.is_empty() && !locks.locked(from) {
            let share = 1.0 / targets.len() as f64;
            for &p in &pts {
                let Some(pw) = b.weights.get_mut(p as usize) else { continue };
                let x = weight_at(pw, from);
                if x <= 0.0 {
                    continue;
                }
                pw.retain(|e| e.0 != from);
                for &t in &targets {
                    let y = weight_at(pw, t);
                    pw.retain(|e| e.0 != t);
                    pw.push((t, y + x * share));
                }
                pw.sort_by_key(|e| e.0);
            }
        }
        touched = true;
    }
    if a.has("pruneWeights") {
        let t = a.float("pruneWeights", 0.0);
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        for &p in &pts {
            if let Some(pw) = b.weights.get_mut(p as usize) {
                pw.retain(|x| x.1 >= t || locks.locked(x.0));
                normalize_point(pw, &locks);
            }
        }
        touched = true;
    }
    if a.bool("normalize") {
        let locks = SkinBind { locks: b.locks.clone(), ..Default::default() };
        for &p in &pts {
            if let Some(pw) = b.weights.get_mut(p as usize) {
                normalize_point(pw, &locks);
            }
        }
        touched = true;
    }
    if !touched {
        fail!("skinPercent: nothing to do; give -tv, -tmw, -prw, -nrm, -rtd or -q");
    }
    hold_all(g, sk, &mut b);
    set_bind(g, sk, b)?;
    Ok(Value::Null)
}

/// Where a point's weights come from on a source mesh: pairs of source point and share.
fn surface_sample(m: &Mesh, bvh: Option<&MeshBvh>, near: &[(u32, DVec3)], p: DVec3) -> Vec<(u32, f64)> {
    if let Some(bvh) = bvh {
        if let Some(c) = bvh.closest_point(p) {
            let pts = m.face_points(c.face);
            let mut w: Vec<(u32, f64)> = pts.iter().map(|&q| (q, 1.0 / ((m.position(q) - c.point).length_squared() + 1e-12))).collect();
            let s: f64 = w.iter().map(|x| x.1).sum();
            for x in w.iter_mut() {
                x.1 /= s;
            }
            return w;
        }
    }
    near.iter()
        .min_by(|a, b| (a.1 - p).length_squared().total_cmp(&(b.1 - p).length_squared()))
        .map(|x| vec![(x.0, 1.0)])
        .unwrap_or_default()
}

fn short_name(g: &Graph, id: NodeId) -> String {
    g.node(id).map(|n| n.name.clone()).unwrap_or_default()
}

/// Left/right spellings a mirrored joint's name might use.
pub(crate) fn mirrored_name(name: &str) -> Option<String> {
    for (a, b) in [("L_", "R_"), ("R_", "L_"), ("l_", "r_"), ("r_", "l_"), ("left", "right"), ("right", "left"), ("Left", "Right"), ("Right", "Left")] {
        if let Some(rest) = name.strip_prefix(a) {
            return Some(format!("{b}{rest}"));
        }
    }
    for (a, b) in [("_L", "_R"), ("_R", "_L"), ("_l", "_r"), ("_r", "_l")] {
        if let Some(rest) = name.strip_suffix(a) {
            return Some(format!("{rest}{b}"));
        }
    }
    for (a, b) in [("left", "right"), ("right", "left"), ("Left", "Right"), ("Right", "Left")] {
        if name.contains(a) {
            return Some(name.replacen(a, b, 1));
        }
    }
    None
}

/// How source influences map to destination ones: per -ia in turn (the reference's default closestJoint).
fn influence_map(g: &mut Graph, src: &[(i32, NodeId)], dst: &[(i32, NodeId)], rules: &[String], mirror: Option<usize>) -> HashMap<u32, u32> {
    let mut out = HashMap::new();
    let flip = |p: DVec3| match mirror {
        Some(ax) => {
            let mut q = p;
            q[ax] = -q[ax];
            q
        }
        None => p,
    };
    let dst_pos: Vec<(u32, DVec3, String)> = dst
        .iter()
        .map(|&(i, j)| (i as u32, world(g, j).w_axis.truncate(), short_name(g, j)))
        .collect();
    for &(i, j) in src {
        let name = short_name(g, j);
        let at = flip(world(g, j).w_axis.truncate());
        let mut found = None;
        for r in rules {
            found = match r.as_str() {
                "name" | "label" => {
                    let want = if mirror.is_some() { mirrored_name(&name).unwrap_or_else(|| name.clone()) } else { name.clone() };
                    dst_pos.iter().find(|d| d.2 == want).map(|d| d.0)
                }
                "oneToOne" => dst.get(src.iter().position(|x| x.0 == i).unwrap_or(usize::MAX)).map(|x| x.0 as u32),
                _ => dst_pos.iter().min_by(|a, b| (a.1 - at).length_squared().total_cmp(&(b.1 - at).length_squared())).map(|d| d.0),
            };
            if found.is_some() {
                break;
            }
        }
        if let Some(d) = found {
            out.insert(i as u32, d);
        }
    }
    out
}

fn copy_skin_weights(s: &mut Session, a: &Args) -> CmdResult {
    let names = objects(s, a);
    let g = &mut s.graph;
    if a.bool("query") {
        // What a copy would use.
        let pick = |k: &str, at: Option<&String>| -> Value {
            let n = a.get(k).and_then(Value::as_str).map(str::to_string).or_else(|| at.cloned());
            json!(n.and_then(|n| skin_named(g, &n)).map(|x| g.path(x)).unwrap_or_default())
        };
        if asked(a, "sourceSkin") {
            return Ok(pick("sourceSkin", names.first()));
        }
        if asked(a, "destinationSkin") {
            return Ok(pick("destinationSkin", names.last()));
        }
        if asked(a, "mirrorMode") {
            return Ok(json!(a.string("mirrorMode", "XY")));
        }
        if asked(a, "surfaceAssociation") {
            return Ok(json!(a.string("surfaceAssociation", "closestPoint")));
        }
        if asked(a, "influenceAssociation") {
            return Ok(json!(a.get("influenceAssociation").map(names_list).unwrap_or_else(|| vec!["closestJoint".into()])));
        }
        if asked(a, "sampleSpace") {
            return Ok(json!(a.int("sampleSpace", 0)));
        }
        fail!("copySkinWeights: query -ss, -ds, -mm, -sa, -ia or -spa");
    }
    let source = match a.get("sourceSkin").and_then(Value::as_str) {
        Some(n) => skin_named(g, n),
        None => names.first().and_then(|n| skin_named(g, n)),
    };
    let dest = match a.get("destinationSkin").and_then(Value::as_str) {
        Some(n) => skin_named(g, n),
        None => names.last().and_then(|n| skin_named(g, n)),
    };
    let (Some(src), Some(dst)) = (source, dest) else { fail!("copySkinWeights: name or select a skinned source and destination") };
    let (Some(src_mesh), Some(dst_mesh)) = (skin_geometry(g, src), skin_geometry(g, dst)) else { fail!("copySkinWeights: no geometry") };
    let (Some(sm), Some(dm)) = (crate::modifiers::cage(g, src_mesh), crate::modifiers::cage(g, dst_mesh)) else { fail!("copySkinWeights: no geometry") };
    let mirror = if a.bool("noMirror") || src != dst && !a.has("mirrorMode") {
        None
    } else {
        match a.string("mirrorMode", "XY").to_uppercase().as_str() {
            "YZ" => Some(0usize),
            "XZ" => Some(1),
            "XY" => Some(2),
            m => fail!("copySkinWeights: mirror mode {m} is not YZ, XZ or XY"),
        }
    };
    let sb = bind_of(g, src).unwrap_or_default();
    let mut db = (*bind_of(g, dst).unwrap_or_default()).clone();
    let rules: Vec<String> = match a.get("influenceAssociation") {
        Some(v) => names_list(v),
        None => vec!["closestJoint".into()],
    };
    g.evaluate();
    let (sl, dl) = (influences(g, src), influences(g, dst));
    let map = influence_map(g, &sl, &dl, &rules, mirror);
    let sg = sb.geom;
    let dg = db.geom;
    let uv_lookup = a.has("uvSpace").then(|| crate::skin_extra::UvLookup::new(&sm));
    let sa = a.string("surfaceAssociation", "closestPoint");
    let bvh = (sa == "closestPoint" || sa == "rayCast").then(|| MeshBvh::new(&sm));
    let near: Vec<(u32, DVec3)> = (0..sm.point_capacity()).filter(|&p| sm.point_valid(p)).map(|p| (p, sm.position(p))).collect();
    let inverse = a.bool("mirrorInverse");
    // Named skins take every point, unless -selectedComponents; picked from the selection, the selected points.
    let named = a.has("sourceSkin") && a.has("destinationSkin");
    let wanted = if named && !a.bool("selectedComponents") { (0..dm.point_capacity()).filter(|&p| dm.point_valid(p)).collect() } else { selected_points(g, dst_mesh) };
    let smooth = a.bool("smooth");
    // Model space (1) compares the shapes as they sit in their own spaces rather than in the world.
    let model = a.int("sampleSpace", 0) == 1;
    let (sg, dg) = if model { (DMat4::IDENTITY, DMat4::IDENTITY) } else { (sg, dg) };
    let sgi = sg.inverse();
    let bw_attr = g.node(src).and_then(|x| x.ty().attr_index("blendWeights"));
    let src_bw: Option<Vec<f64>> = bw_attr.and_then(|i| crate::deform::floats_of(g.node(src).unwrap().data(), i).map(|f| f.0.clone()));
    let mut dst_bw: Option<Vec<f64>> = match (a.bool("noBlendWeight"), &src_bw, bw_attr) {
        (false, Some(_), Some(i)) => Some(crate::deform::floats_of(g.node(dst).unwrap().data(), i).map(|f| f.0.clone()).unwrap_or_default()),
        _ => None,
    };
    let locks = SkinBind { locks: db.locks.clone(), ..Default::default() };
    for p in wanted {
        if p as usize >= db.weights.len() {
            continue;
        }
        let wp = dg.transform_point3(dm.position(p));
        let query = match mirror {
            Some(ax) => {
                // The default direction copies the positive side onto the negative side; -mi the other way.
                let on_dest = if inverse { wp[ax] > 1e-9 } else { wp[ax] < -1e-9 };
                if !on_dest {
                    continue;
                }
                let mut q = wp;
                q[ax] = -q[ax];
                q
            }
            None => wp,
        };
        let by_uv = uv_lookup.as_ref().and_then(|l| crate::skin_extra::uv_of_point(&dm, p).and_then(|uv| l.sample(uv)));
        let local = sgi.transform_point3(query);
        let samples = by_uv.unwrap_or_else(|| {
            if smooth && bvh.is_none() {
                // Between the nearest points, by distance, rather than from the one nearest.
                let mut by: Vec<(u32, f64)> = near.iter().map(|x| (x.0, (x.1 - local).length())).collect();
                by.sort_by(|a, b| a.1.total_cmp(&b.1));
                by.truncate(4);
                if by.first().is_some_and(|x| x.1 < 1e-9) {
                    return vec![(by[0].0, 1.0)];
                }
                let total: f64 = by.iter().map(|x| 1.0 / x.1).sum();
                return by.iter().map(|x| (x.0, 1.0 / x.1 / total)).collect();
            }
            surface_sample(&sm, bvh.as_ref(), &near, local)
        });
        if let (Some(from), Some(to)) = (&src_bw, dst_bw.as_mut()) {
            let v: f64 = samples.iter().map(|&(q, share)| from.get(q as usize).copied().unwrap_or(0.0) * share).sum();
            if to.len() <= p as usize {
                to.resize(p as usize + 1, 0.0);
            }
            to[p as usize] = v;
        }
        let mut acc: HashMap<u32, f64> = HashMap::new();
        for (q, share) in samples {
            for &(i, x) in sb.weights.get(q as usize).map(|v| v.as_slice()).unwrap_or(&[]) {
                if let Some(&d) = map.get(&i) {
                    *acc.entry(d).or_default() += x * share;
                }
            }
        }
        if acc.is_empty() {
            continue;
        }
        let mut next: Vec<(u32, f64)> = acc.into_iter().filter(|x| x.1 > 1e-6).collect();
        // Locked influences keep their weight.
        let held: Vec<(u32, f64)> = db.weights[p as usize].iter().copied().filter(|x| locks.locked(x.0)).collect();
        next.retain(|x| !locks.locked(x.0));
        next.extend(held);
        next.sort_by_key(|x| x.0);
        if a.get("normalize").is_none_or(|v| v.as_bool().unwrap_or(true)) {
            normalize_point(&mut next, &locks);
        }
        db.weights[p as usize] = next;
    }
    hold_all(g, dst, &mut db);
    set_bind(g, dst, db)?;
    if let (Some(bw), Some(i)) = (dst_bw, bw_attr) {
        crate::deform::set_floats(g, dst, i, bw)?;
    }
    Ok(Value::Null)
}

pub fn register(c: &mut Commands<Session>) {
    register_types();

    c.register(modes(
        Cmd::new(
            "skinCluster",
            "Bind skin: the mesh named last (or selected last) follows the joints, weighted by closest distance. -mi caps the \
             influences per point, -dr sets the falloff, -bm the bind method, -sm the skinning method, -tsb binds to only the \
             joints given. Edit: -ub unbinds, -ubk unbinds keeping history, -ai and -ri add and remove influences, -lw with -inf \
             locks weights, -fnw normalizes, -sw smooths the selected points. Query: -inf, -wi, -g, -mi, -dr, -sm, -lw.",
            |s, a| {
                let names = objects(s, a);
                if a.bool("query") {
                    return skin_cluster_query(s, a, &names);
                }
                if a.bool("edit") {
                    return skin_cluster_edit(s, a, &names);
                }
                bind(s, a, &names)
            },
        )
        .positional("joints, then the mesh (the selection when none); a skinCluster or skinned mesh with -e and -q")
        .flag(f("toSelectedBones", "tsb", ArgType::Bool, "Only the joints given, not their whole skeleton."))
        .flag(f("maximumInfluences", "mi", ArgType::Int, "Most joints per point (5)."))
        .flag(f("obeyMaxInfluences", "omi", ArgType::Bool, "Hold points to maximumInfluences while weights are edited."))
        .flag(f("dropoffRate", "dr", ArgType::Float, "Falloff with distance (4)."))
        .flag(f("heatmapFalloff", "hmf", ArgType::Float, "Heat map bind: 1 keeps the heat as solved, less tightens it (0.68)."))
        .flag(f("moveJointsMode", "mjm", ArgType::Bool, "With -e: on, joints move without moving the mesh; off, where they are becomes the bind pose."))
        .flag(f("useGeometry", "ug", ArgType::Bool, "With -ai: the influence is a mesh, and points take weight by their distance from its surface."))
        .flag(f("baseShape", "bsh", ArgType::Any, "Accepted for existing scripts."))
        .flag(f("polySmoothness", "ps", ArgType::Float, "Accepted for existing scripts."))
        .flag(f("bindMethod", "bm", ArgType::Int, "0 closest distance, 1 closest in hierarchy, 2 heat map, 3 geodesic voxel."))
        .flag(f("skinMethod", "sm", ArgType::Int, "0 classic linear, 1 dual quaternion, 2 blended point by point by .blendWeights."))
        .flag(f("normalizeWeights", "nw", ArgType::Int, "0 none, 1 interactive, 2 post."))
        .flag(f("weightDistribution", "wd", ArgType::Int, "Accepted for existing scripts."))
        .flag(f("includeHiddenSelections", "ihs", ArgType::Bool, "Bind hidden joints and geometry in the selection too (off: they are left out)."))
        .flag(f("multipleBindPose", "mbp", ArgType::Bool, "The Bind Skin options' Allow multiple bind poses: bind a skeleton that has a bind pose in another pose, recording that one too. Off, it must stand in its bind pose."))
        .flag(f("name", "n", ArgType::String, "Name of the skinCluster."))
        .flag(f("unbind", "ub", ArgType::Bool, "With -e: remove the skin, back to the bind pose."))
        .flag(f("unbindKeepHistory", "ubk", ArgType::Bool, "With -e: stop the skinning, keeping the node and its weights."))
        .flag(f("addInfluence", "ai", ArgType::Any, "With -e: joints to add.").multi(1))
        .flag(f("removeInfluence", "ri", ArgType::Any, "With -e: joints to remove; their weight goes to the others.").multi(1))
        .flag(f("removeUnusedInfluence", "rui", ArgType::Bool, "Influences that hold no weight are not bound (and with -e, are removed)."))
        .flag(f("weight", "wt", ArgType::Float, "With -ai: starting weight of the added influence."))
        .flag(f("influence", "inf", ArgType::Any, "With -e -lw: the joint. Query: the influences."))
        .flag(f("weightedInfluence", "wi", ArgType::Bool, "Query: influences holding weight."))
        .flag(f("geometry", "g", ArgType::Bool, "Query: the deformed shape."))
        .flag(f("lockWeights", "lw", ArgType::Any, "With -inf: lock or unlock an influence's weights; alone on -e, every influence."))
        .flag(f("forceNormalizeWeights", "fnw", ArgType::Bool, "With -e: normalize the selected points now."))
        .flag(f("smoothWeights", "sw", ArgType::Float, "With -e: smooth the selected points' weights by this much (0 to 1)."))
        .flag(f("smoothWeightsMaxIterations", "swi", ArgType::Int, "With -sw: passes (2)."))
        .flag(f("recacheBindMatrices", "rbm", ArgType::Bool, "With -e: the joints' current pose becomes the bind pose.")),
    ));

    c.register(modes(
        Cmd::new(
            "skinPercent",
            "Set or query skin weights of points: skinPercent -tv joint1 1 skinCluster1 pCube1.vtx[0]. -tv joint value (multi), -r \
             relative, -zri zeroes the rest, -tmw source -tmw target... moves weight, -prw prunes weights below a value, -nrm normalizes, -rtd \
             resets to the default bind. Query: -v the weights, -t the influences or one influence's weight, -ib ignores small ones.",
            skin_percent,
        )
        .positional("skinCluster, then points or components (the selection when none)")
        .flag(f("transformValue", "tv", ArgType::List, "joint weight pairs.").multi(2))
        .flag(f("dqBlendWeight", "dqb", ArgType::Float, "The points' blend between linear and dual quaternion, for skinningMethod 2."))
        .flag(f("transformMoveWeights", "tmw", ArgType::List, "The first use names the influence to take weight from, the others the influences to give it to.").multi(1))
        .flag(f("relative", "r", ArgType::Bool, "-tv adds to the current weight."))
        .flag(f("zeroRemainingInfluences", "zri", ArgType::Bool, "-tv zeroes the influences it doesn't name."))
        .flag(f("pruneWeights", "prw", ArgType::Float, "Removes weights below this value, normalizing what's left."))
        .flag(f("normalize", "nrm", ArgType::Bool, "Normalizes the points."))
        .flag(f("resetToDefault", "rtd", ArgType::Bool, "Back to the weights of a default bind."))
        .flag(f("ignoreBelow", "ib", ArgType::Float, "Query: skip influences below this value."))
        .flag(f("transform", "t", ArgType::Any, "Query: one influence's weight, or the list of influences."))
        .flag(f("value", "v", ArgType::Bool, "Query: weights per influence.")),
    ));

    c.register(
        Cmd::new(
            "copySkinWeights",
            "Copy weights between skins, or mirror them on one skin: copySkinWeights -ss skinCluster1 -ds skinCluster2 -nm, or \
             copySkinWeights -ss skinCluster1 -ds skinCluster1 -mm YZ -mi. Selected points limit what the destination takes.",
            copy_skin_weights,
        )
        .positional("source then destination (the selection when none)")
        .flag(f("sourceSkin", "ss", ArgType::String, "Source skinCluster."))
        .flag(f("destinationSkin", "ds", ArgType::String, "Destination skinCluster."))
        .flag(f("mirrorMode", "mm", ArgType::String, "Mirror plane: XY (the default), YZ or XZ."))
        .flag(f("mirrorInverse", "mi", ArgType::Bool, "Copy from the negative side to the positive."))
        .flag(f("noMirror", "nm", ArgType::Bool, "A plain copy."))
        .flag(f("surfaceAssociation", "sa", ArgType::String, "closestPoint (default), rayCast or closestComponent."))
        .flag(f("influenceAssociation", "ia", ArgType::Any, "closestJoint (default), closestBone, oneToOne, label or name, tried in turn.").multi(1))
        .flag(f("normalize", "nr", ArgType::Bool, "Normalize the copied weights (default on)."))
        .flag(f("uvSpace", "uv", ArgType::Any, "Source and destination UV sets: points read the source at their UV position, between the corners of the face there. Sets beyond map1 aren't kept here.").multi(2))
        .flag(f("sampleSpace", "spa", ArgType::Int, "0 compare the shapes in world space (the default), 1 in their own spaces."))
        .flag(f("noBlendWeight", "nbw", ArgType::Bool, "Leave the destination's blend weights (linear against dual quaternion) as they are."))
        .flag(f("selectedComponents", "sc", ArgType::Bool, "With -ss and -ds: only the selected points take weights."))
        .flag(f("smooth", "sm", ArgType::Bool, "Between the nearest points rather than from the one nearest, with -sa closestComponent.")),
    );
    if let Some(d) = c.find("copySkinWeights").cloned() {
        c.register(modes(d));
    }

    c.register(
        Cmd::new(
            "findRelatedSkinCluster",
            "The skinCluster on a mesh or its transform, or an empty string.",
            |s, a| {
                let Some(n) = a.named().into_iter().next() else { fail!("findRelatedSkinCluster: name a mesh") };
                Ok(json!(skin_named(&s.graph, &n).map(|sk| s.graph.path(sk)).unwrap_or_default()))
            },
        )
        .undoable(false)
        .positional("a mesh or its transform"),
    );

    c.register(modes(
        Cmd::new(
            "artAttrSkinPaintCtx",
            "The paint skin weights tool's settings. Edit and query: -val value, -op opacity, -r radius, -sao the operation \
             (absolute, additive, scale, smooth), -stP the stamp (gaussian, poly, solid, square), -inf the influence. -clear \
             floods the mesh with the value.",
            |s, a| {
                if a.bool("query") {
                    let c = &s.paint_ctx;
                    for (flag, v) in [
                        ("value", json!(c.value)),
                        ("minvalue", json!(c.min_value)),
                        ("maxvalue", json!(c.max_value)),
                        ("opacity", json!(c.opacity)),
                        ("radius", json!(c.radius)),
                        ("selectedattroper", json!(op_name(c.op))),
                        ("stampProfile", json!(stamp_name(c.stamp))),
                        ("influence", json!(c.influence)),
                        ("colorfeedback", json!(c.color_feedback)),
                        ("useColorRamp", json!(c.use_color_ramp)),
                        ("skinPaintMode", json!(c.skin_paint_mode)),
                        ("paintSelectMode", json!(c.paint_select_mode)),
                        ("useNumericDisplay", json!(c.numeric)),
                        ("numericDisplayPrecision", json!(c.numeric_precision)),
                        ("numericDisplayColor", json!(c.numeric_color)),
                    ] {
                        if asked(a, flag) {
                            return Ok(v);
                        }
                    }
                    return Ok(Value::Null);
                }
                if a.has("minvalue") {
                    s.paint_ctx.min_value = a.float("minvalue", 0.0);
                }
                if a.has("maxvalue") {
                    s.paint_ctx.max_value = a.float("maxvalue", 1.0);
                }
                if a.has("value") {
                    // Min/Max value widen the range, as the reference's: Scale above 1 grows the weights.
                    let (lo, hi) = (s.paint_ctx.min_value, s.paint_ctx.max_value.max(s.paint_ctx.min_value));
                    s.paint_ctx.value = a.float("value", 1.0).clamp(lo, hi);
                }
                if a.has("opacity") {
                    s.paint_ctx.opacity = a.float("opacity", 1.0).clamp(0.0, 1.0);
                }
                if a.has("radius") {
                    s.paint_ctx.radius = a.float("radius", 1.0).max(1e-4);
                }
                if a.has("selectedattroper") {
                    s.paint_ctx.op = match a.string("selectedattroper", "").as_str() {
                        "absolute" => PaintOp::Replace,
                        "additive" => PaintOp::Add,
                        "scale" => PaintOp::Scale,
                        "smooth" => PaintOp::Smooth,
                        o => fail!("artAttrSkinPaintCtx: unknown operation {o}"),
                    };
                }
                if a.has("stampProfile") {
                    s.paint_ctx.stamp = match a.string("stampProfile", "").as_str() {
                        "gaussian" => Stamp::Gaussian,
                        "poly" => Stamp::Poly,
                        "solid" => Stamp::Solid,
                        "square" => Stamp::Square,
                        o => fail!("artAttrSkinPaintCtx: unknown stamp {o}"),
                    };
                }
                if a.has("influence") {
                    s.paint_ctx.influence = a.string("influence", "");
                }
                if a.has("useColorRamp") {
                    s.paint_ctx.use_color_ramp = a.bool("useColorRamp");
                }
                if a.has("colorfeedback") {
                    s.paint_ctx.color_feedback = a.bool("colorfeedback");
                }
                if a.has("skinPaintMode") {
                    s.paint_ctx.skin_paint_mode = a.int("skinPaintMode", 1).clamp(0, 2);
                }
                if a.has("paintSelectMode") {
                    s.paint_ctx.paint_select_mode = a.int("paintSelectMode", 1).clamp(1, 3);
                }
                if a.has("useNumericDisplay") {
                    s.paint_ctx.numeric = a.bool("useNumericDisplay");
                }
                if a.has("numericDisplayPrecision") {
                    s.paint_ctx.numeric_precision = a.int("numericDisplayPrecision", 2).clamp(0, 6);
                }
                if let Some(c) = a.get("numericDisplayColor").and_then(Value::as_array) {
                    let v: Vec<f64> = c.iter().filter_map(Value::as_f64).collect();
                    if v.len() == 3 {
                        s.paint_ctx.numeric_color = [v[0], v[1], v[2]];
                    }
                }
                if a.bool("clear") {
                    // Flood.
                    let names = {
                        let sel: Vec<NodeId> = s.graph.selection().to_vec();
                        sel
                    };
                    for id in names {
                        let Some(m) = components::as_mesh(&s.graph, id) else { continue };
                        let Some(sk) = skin_of(&s.graph, m) else { continue };
                        let Some(inf) = paint_influence(s, sk) else { continue };
                        flood(s, sk, m, inf)?;
                    }
                }
                Ok(Value::Null)
            },
        )
        .positional("the tool's name")
        .flag(f("value", "val", ArgType::Float, "The value the brush paints, between -mnv and -mxv."))
        .flag(f("minvalue", "mnv", ArgType::Float, "The lowest value, 0 by default."))
        .flag(f("maxvalue", "mxv", ArgType::Float, "The highest value, 1 by default."))
        .flag(f("opacity", "op", ArgType::Float, "How much of the value each dab applies."))
        .flag(f("radius", "r", ArgType::Float, "Brush radius in world units."))
        .flag(f("selectedattroper", "sao", ArgType::String, "absolute (replace), additive, scale or smooth."))
        .flag(f("stampProfile", "stP", ArgType::String, "gaussian, poly, solid or square."))
        .flag(f("influence", "inf", ArgType::String, "The joint painted."))
        .flag(f("colorfeedback", "cf", ArgType::Bool, "Show the weights in colour."))
        .flag(f("useColorRamp", "ucr", ArgType::Bool, "Show the weights through a colour ramp rather than in grey."))
        .flag(f("skinPaintMode", "spm", ArgType::Int, "1 paints weights, 0 marquee selects, 2 paint selects."))
        .flag(f("paintSelectMode", "psm", ArgType::Int, "Paint select adds to the selection (1), removes from it (2) or toggles it (3)."))
        .flag(f("useNumericDisplay", "und", ArgType::Bool, "The weights as numbers beside their points."))
        .flag(f("numericDisplayPrecision", "ndp", ArgType::Int, "Decimals of the numbers."))
        .flag(f("numericDisplayColor", "ndc", ArgType::List, "The numbers' colour."))
        .flag(f("clear", "clr", ArgType::Bool, "Flood: paint the value over the selection's points.")),
    ));

    c.register(
        Cmd::new(
            "skinPaintStamp",
            "One dab of the paint skin weights brush at a world point, from the tool's settings: for scripts and tests. -inv paints \
             the inverse, as Ctrl does in the tool; -sm smooths, as Shift does.",
            |s, a| {
                let names = objects(s, a);
                let Some(n) = names.first() else { fail!("skinPaintStamp: name a skinned mesh") };
                let Some(sk) = skin_named(&s.graph, n) else { fail!("skinPaintStamp: {n} has no skin") };
                let Some(mesh) = skin_geometry(&s.graph, sk) else { fail!("skinPaintStamp: no geometry") };
                let Some(at) = a.vec3("position") else { fail!("skinPaintStamp: -p x y z") };
                let Some(inf) = paint_influence(s, sk) else { fail!("skinPaintStamp: no influences") };
                s.graph.evaluate();
                let Some(m) = components::mesh_of(&mut s.graph, mesh) else { fail!("skinPaintStamp: no geometry") };
                let xf = crate::dag::transform_of(&s.graph, mesh);
                let w = world(&mut s.graph, xf);
                let mut b = (*bind_of(&s.graph, sk).unwrap_or_default()).clone();
                let ctx = s.paint_ctx.clone();
                let n = stamp(&mut b, &m, &w, DVec3::from_array(at), None, inf, &ctx, a.bool("invert"), a.bool("smooth"));
                hold_all(&s.graph, sk, &mut b);
                set_bind(&mut s.graph, sk, b)?;
                Ok(json!(n))
            },
        )
        .positional("a skinned mesh")
        .flag(f("position", "p", ArgType::Vec3, "World centre of the dab."))
        .flag(f("invert", "inv", ArgType::Bool, "Paint the inverse."))
        .flag(f("smooth", "sm", ArgType::Bool, "Smooth instead.")),
    );

    c.register(modes(
        Cmd::new(
            "dagPose",
            "Saved poses of skeletons. -restore -bp returns the joints named to their bind pose; -save stores a pose; -q -bp lists \
             the bind poses of the joints.",
            |s, a| {
                let names = objects(s, a);
                let g = &mut s.graph;
                let mut joints: Vec<NodeId> = Vec::new();
                let mut poses: Vec<NodeId> = Vec::new();
                for n in &names {
                    let id = find(g, n, "dagPose")?;
                    if g.node(id).is_some_and(|x| x.ty().name == "dagPose") {
                        poses.push(id);
                    } else {
                        joints.push(id);
                    }
                }
                // The pose a call works on: one named, -name's, or the bind pose of the joints.
                let named_pose = match a.get("name").and_then(Value::as_str) {
                    Some(n) if !a.bool("save") => {
                        let id = find(g, n, "dagPose")?;
                        if !g.node(id).is_some_and(|x| x.ty().name == "dagPose") {
                            fail!("dagPose: {n} is not a pose");
                        }
                        Some(id)
                    }
                    _ => None,
                };
                let pose = poses.first().copied().or(named_pose).or_else(|| joints.iter().find_map(|&j| bind_pose_of(g, j)));
                if a.bool("query") && (asked(a, "members") || asked(a, "atPose")) {
                    let Some(p) = pose else { fail!("dagPose: name a pose, or give -bp or -n") };
                    let members = pose_members(g, p);
                    if asked(a, "members") {
                        return Ok(json!(members.iter().map(|x| g.path(x.1)).collect::<Vec<_>>()));
                    }
                    let mut off = Vec::new();
                    for (_, j) in members {
                        let e = pose_entry(g, p, j).map(|x| x.1).unwrap_or(Value::Null);
                        if !at_pose(g, j, &e) {
                            off.push(json!(g.path(j)));
                        }
                    }
                    return Ok(Value::Array(off));
                }
                if a.bool("query") && asked(a, "name") {
                    let mut out: Vec<String> = Vec::new();
                    for &j in &joints {
                        for p in g.nodes().into_iter().filter(|&n| g.node(n).is_some_and(|x| x.ty().name == "dagPose") && pose_members(g, n).iter().any(|x| x.1 == j)) {
                            let name = g.path(p);
                            if !out.contains(&name) {
                                out.push(name);
                            }
                        }
                    }
                    return Ok(json!(out));
                }
                if a.bool("addToPose") || a.bool("remove") || a.bool("reset") || a.bool("worldParent") {
                    let Some(p) = pose else { fail!("dagPose: name a pose, or give -bp or -n") };
                    let mut list = joints.clone();
                    if a.bool("addToPose") && !a.bool("selection") {
                        // The hierarchies below too, as -save takes them.
                        for &j in &joints {
                            for k in skeleton_of(g, j) {
                                if !list.contains(&k) {
                                    list.push(k);
                                }
                            }
                        }
                    }
                    for j in list {
                        let entry = pose_entry(g, p, j);
                        if a.bool("addToPose") {
                            if entry.is_none() {
                                let next = pose_members(g, p).iter().map(|x| x.0 + 1).max().unwrap_or(0);
                                g.connect(&plug(j, Transform::WORLD_MATRIX), &PlugRef::element(p, 0, next), false)?;
                                set_pose_entry(g, p, next, local_of(g, j))?;
                            }
                        } else if a.bool("remove") {
                            if let Some((i, _)) = entry {
                                g.disconnect(&PlugRef::element(p, 0, i));
                            }
                        } else if a.bool("reset") {
                            if let Some((i, _)) = entry {
                                set_pose_entry(g, p, i, local_of(g, j))?;
                            }
                        } else if let Some((i, e)) = entry {
                            let w = world_at_pose(g, j, &e)?;
                            let mut e2 = e.clone();
                            if !e2.is_object() {
                                e2 = local_of(g, j);
                            }
                            e2["world"] = json!(w.to_cols_array().to_vec());
                            set_pose_entry(g, p, i, e2)?;
                        }
                    }
                    return Ok(json!(g.path(p)));
                }
                if a.bool("query") {
                    let mut out = Vec::new();
                    for &j in &joints {
                        if let Some(p) = bind_pose_of(g, j) {
                            let name = g.path(p);
                            if !out.contains(&name) {
                                out.push(name);
                            }
                        }
                    }
                    return Ok(json!(out));
                }
                if a.bool("save") {
                    let name = a.string("name", "pose1");
                    let mut all = Vec::new();
                    // -selection: only what's named, not the hierarchies below.
                    let named_only = a.bool("selection");
                    for &j in &joints {
                        if named_only {
                            if !all.contains(&j) {
                                all.push(j);
                            }
                            continue;
                        }
                        for k in skeleton_of(g, j) {
                            if !all.contains(&k) {
                                all.push(k);
                            }
                        }
                    }
                    let p = pose_node(g, &name, &all, a.bool("bindPose"))?;
                    return Ok(json!(g.path(p)));
                }
                if a.bool("restore") {
                    let mut targets = poses;
                    if targets.is_empty() {
                        for &j in &joints {
                            if let Some(p) = bind_pose_of(g, j) {
                                if !targets.contains(&p) {
                                    targets.push(p);
                                }
                            }
                        }
                    }
                    if targets.is_empty() {
                        fail!("dagPose: no bind pose for what's named");
                    }
                    let only: Option<Vec<NodeId>> = if joints.is_empty() || a.bool("global") {
                        None
                    } else {
                        let mut all = Vec::new();
                        for &j in &joints {
                            all.push(j);
                            all.extend(g.descendants(j));
                        }
                        Some(all)
                    };
                    for p in targets {
                        restore_pose(g, p, only.as_deref())?;
                    }
                    return Ok(Value::Null);
                }
                fail!("dagPose: give -restore, -save or -q");
            },
        )
        .positional("joints or a dagPose (the selection when none)")
        .flag(f("restore", "r", ArgType::Bool, "Return to the pose."))
        .flag(f("save", "s", ArgType::Bool, "Save a new pose."))
        .flag(f("bindPose", "bp", ArgType::Bool, "The bind pose."))
        .flag(f("global", "g", ArgType::Bool, "The whole pose, not only what's below the joints named."))
        .flag(f("selection", "sl", ArgType::Bool, "With -save, only the objects named or selected, not their hierarchies."))
        .flag(f("name", "n", ArgType::String, "Name of a saved pose; with -q, the poses the joints are in."))
        .flag(f("members", "m", ArgType::Bool, "With -q: the pose's members."))
        .flag(f("atPose", "ap", ArgType::Bool, "With -q: the members not where the pose has them; empty when all are."))
        .flag(f("addToPose", "a", ArgType::Bool, "Add the joints named or selected to the pose, as they are now."))
        .flag(f("remove", "rm", ArgType::Bool, "Take the joints named or selected out of the pose."))
        .flag(f("reset", "rs", ArgType::Bool, "The pose takes the joints named or selected as they are now."))
        .flag(f("worldParent", "wp", ArgType::Bool, "Work the members named out as if parented to the world, so they go back to where they sat after reparenting.")),
    ));
}

fn flood(s: &mut Session, sk: NodeId, mesh: NodeId, inf: u32) -> CmdResult<()> {
    let Some(m) = components::mesh_of(&mut s.graph, mesh) else { return Ok(()) };
    let mut b = (*bind_of(&s.graph, sk).unwrap_or_default()).clone();
    let ctx = s.paint_ctx.clone();
    let ids = selected_points(&mut s.graph, mesh);
    if ctx.op == PaintOp::Smooth {
        let old = b.weights.clone();
        for &p in &ids {
            if (p as usize) < old.len() {
                b.weights[p as usize] = smoothed_point(&old, &m, p, ctx.opacity, &b);
            }
        }
    } else {
        for &p in &ids {
            let Some(w) = b.weights.get(p as usize) else { continue };
            let now = weight_at(w, inf);
            let next = match ctx.op {
                PaintOp::Replace => now + (ctx.value - now) * ctx.opacity,
                PaintOp::Add => now + ctx.value * ctx.opacity,
                _ => now * (1.0 + (ctx.value - 1.0) * ctx.opacity),
            };
            let at = b.geom.transform_point3(m.position(p));
            let fb = nearest_other(&b, inf, at);
            let mut pw = std::mem::take(&mut b.weights[p as usize]);
            set_point_weight(&mut pw, inf, next, &b, fb);
            b.weights[p as usize] = pw;
        }
    }
    hold_all(&s.graph, sk, &mut b);
    set_bind(&mut s.graph, sk, b)
}

pub(crate) fn op_named(o: &str, cmd: &str) -> CmdResult<PaintOp> {
    Ok(match o {
        "absolute" => PaintOp::Replace,
        "additive" => PaintOp::Add,
        "scale" => PaintOp::Scale,
        "smooth" => PaintOp::Smooth,
        o => fail!("{cmd}: unknown operation {o}"),
    })
}

pub(crate) fn stamp_named(o: &str, cmd: &str) -> CmdResult<Stamp> {
    Ok(match o {
        "gaussian" => Stamp::Gaussian,
        "poly" => Stamp::Poly,
        "solid" => Stamp::Solid,
        "square" => Stamp::Square,
        o => fail!("{cmd}: unknown stamp {o}"),
    })
}

pub(crate) fn op_name(o: PaintOp) -> &'static str {
    match o {
        PaintOp::Replace => "absolute",
        PaintOp::Add => "additive",
        PaintOp::Scale => "scale",
        PaintOp::Smooth => "smooth",
    }
}

pub(crate) fn stamp_name(s: Stamp) -> &'static str {
    match s {
        Stamp::Gaussian => "gaussian",
        Stamp::Poly => "poly",
        Stamp::Solid => "solid",
        Stamp::Square => "square",
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// What skinCluster's further flags need of the skin

/// The points an influence moves: those holding weight from it.
pub(crate) fn influence_points(g: &Graph, sk: NodeId, joint: NodeId) -> Vec<u32> {
    let Some(e) = influences(g, sk).into_iter().find(|x| x.1 == joint).map(|x| x.0 as u32) else { return Vec::new() };
    let Some(b) = bind_of(g, sk) else { return Vec::new() };
    b.weights.iter().enumerate().filter(|(_, w)| weight_at(w, e) > 0.0).map(|(p, _)| p as u32).collect()
}

/// The points no influence holds any weight on.
pub(crate) fn unweighted_points(g: &Graph, sk: NodeId) -> Vec<u32> {
    let Some(b) = bind_of(g, sk) else { return Vec::new() };
    b.weights.iter().enumerate().filter(|(_, w)| w.iter().all(|x| x.1 <= 0.0)).map(|(p, _)| p as u32).collect()
}

/// Volume binding (-volumeBind): each influence gets a volume round its bone, a capsule (-volumeType 0 or 1) or a
/// cylinder (2), grown to take in the points that a closest distance bind weights at least `min` to it. Points take
/// weight from the volumes they are in, more the deeper in; a point in none keeps the closest distance weights.
pub(crate) fn volume_bind(g: &mut Graph, sk: NodeId, min: f64, kind: i64) -> CmdResult<()> {
    let Some(mut b) = bind_of(g, sk).map(|x| (*x).clone()) else { fail!("skinCluster: no bind data") };
    let infs = influences(g, sk);
    let bones: Vec<(i32, (DVec3, DVec3))> = infs.iter().map(|&(e, j)| (e, bone_of(g, j))).collect();
    g.evaluate();
    let Some(cage) = g.value(&plug(sk, SK_IN))?.as_mesh().cloned() else { fail!("skinCluster: no input mesh") };
    let cylinder = kind == 2;
    let dist = |p: DVec3, a: DVec3, c: DVec3| -> Option<f64> {
        if !cylinder {
            return Some(seg_dist(p, a, c));
        }
        // A cylinder: only along the bone's length, square to it.
        let ax = c - a;
        let len2 = ax.length_squared();
        if len2 < 1e-12 {
            return Some(p.distance(a));
        }
        let t = (p - a).dot(ax) / len2;
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        Some(p.distance(a + ax * t))
    };
    let world_of = |p: u32| b.geom.transform_point3(cage.position(p));
    // Each volume's radius: the farthest of the points weighted at least `min` to it.
    let radii: Vec<f64> = bones
        .iter()
        .map(|&(e, (a, c))| {
            (0..cage.point_capacity())
                .filter(|&p| cage.point_valid(p) && b.weights.get(p as usize).is_some_and(|w| weight_at(w, e as u32) >= min))
                .filter_map(|p| dist(world_of(p), a, c))
                .fold(0.0f64, f64::max)
        })
        .collect();
    for p in 0..cage.point_capacity() {
        if !cage.point_valid(p) {
            continue;
        }
        let wp = world_of(p);
        let mut w: Vec<(u32, f64)> = Vec::new();
        for (k, &(e, (a, c))) in bones.iter().enumerate() {
            let r = radii[k];
            if r <= 1e-9 {
                continue;
            }
            if let Some(d) = dist(wp, a, c) {
                if d <= r {
                    w.push((e as u32, (1.0 - d / r).max(1e-3)));
                }
            }
        }
        if w.is_empty() {
            continue;
        }
        let sum: f64 = w.iter().map(|x| x.1).sum();
        w.iter_mut().for_each(|x| x.1 /= sum);
        w.sort_by_key(|x| x.0);
        if let Some(slot) = b.weights.get_mut(p as usize) {
            *slot = w;
        }
    }
    set_bind(g, sk, b)
}

/// substituteGeometry -reWeightDistTolerance: points of the new geometry farther than `tol` from every point of the old
/// (a hole filled, say) were matched to points they have nothing to do with. They take their weights from their
/// neighbours instead, spreading in from the points that matched.
pub(crate) fn reweight_far(g: &mut Graph, sk: NodeId, old_points: &[DVec3], tol: f64) -> CmdResult<usize> {
    let Some(mut b) = bind_of(g, sk).map(|x| (*x).clone()) else { return Ok(0) };
    g.evaluate();
    let Some(cage) = g.value(&plug(sk, SK_IN))?.as_mesh().cloned() else { return Ok(0) };
    let n = cage.point_capacity();
    let mut far: Vec<bool> = (0..n)
        .map(|p| {
            cage.point_valid(p) && {
                let wp = b.geom.transform_point3(cage.position(p));
                old_points.iter().map(|q| q.distance(wp)).fold(f64::MAX, f64::min) > tol
            }
        })
        .collect();
    let count = far.iter().filter(|x| **x).count();
    for _ in 0..n {
        if !far.iter().any(|x| *x) {
            break;
        }
        let mut next = far.clone();
        let mut moved = false;
        for p in 0..n {
            if !far[p as usize] {
                continue;
            }
            let mut sum: HashMap<u32, f64> = HashMap::new();
            let mut k = 0;
            cage.for_each_point_edge(p, |e| {
                let q = cage.edge_other_point(e, p);
                if !far[q as usize] {
                    k += 1;
                    for &(i, w) in b.weights.get(q as usize).map(Vec::as_slice).unwrap_or(&[]) {
                        *sum.entry(i).or_default() += w;
                    }
                }
            });
            if k > 0 {
                let mut w: Vec<(u32, f64)> = sum.into_iter().map(|(i, w)| (i, w / k as f64)).filter(|x| x.1 > 0.0).collect();
                w.sort_by_key(|x| x.0);
                if let Some(slot) = b.weights.get_mut(p as usize) {
                    *slot = w;
                }
                next[p as usize] = false;
                moved = true;
            }
        }
        far = next;
        if !moved {
            break;
        }
    }
    set_bind(g, sk, b)?;
    Ok(count)
}
