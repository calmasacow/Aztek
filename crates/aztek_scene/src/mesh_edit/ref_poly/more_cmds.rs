//! The remaining polygon commands: polyCut, polySewEdge, polyClean, polyOutput, polyCheck, polyCompare, blind data, colour
//! edits, moveVertexAlongDirection, symmetricModelling, polyDuplicateAndConnect.
//!
//! Differs from the reference: blind data holds numbers only (booleans and ints as numbers), per component as a mesh attribute, and
//! blindDataType isn't needed first. polyGeoSampler has no lights to sample: it fills the colour set from the mesh's own
//! colours, scaled. polyBlendColor's -bfn numbers aren't checked against the reference.

use std::collections::BTreeMap;

use aztek_geo::ops::*;
use aztek_geo::symmetry::SymmetryMap;
use aztek_geo::{colors, AttrType, Index, Mesh};
use aztek_ops::{fail, objects, ArgType as T, Args, CmdResult, Commands};
use glam::DVec3;
use serde_json::{json, Value};

use super::*;
use crate::components::{self, ComponentMode as K, Ids};
use crate::history::{register_op, HistoryOp};
use crate::mesh_edit::{faces, points, EditResult};

// ---------------------------------------------------------------------------------------------------------------------
// polyCut

/// The plane polyCut's flags give, in object space: a point on it and its normal. +Z before -ro turns it.
fn cut_plane(a: &Args) -> (DVec3, DVec3) {
    let c = vec_flag(a, "cutPlaneCenter", DVec3::ZERO);
    let r = vec_flag(a, "cutPlaneRotate", DVec3::ZERO);
    let turn = glam::DMat3::from_euler(glam::EulerRot::ZYX, r.z, r.y, r.x);
    let n = turn * DVec3::Z;
    let w = object_to_world(a);
    let inv = w.inverse();
    (inv.transform_point3(c), inv.transpose().transform_vector3(n).normalize_or_zero())
}

/// Cuts the faces with a plane. Returns the faces on its positive side, among those cut or not.
fn cut_faces(m: &mut Mesh, sel: &[Index], at: DVec3, n: DVec3) -> Vec<Index> {
    let eps = 1e-7 * m.bounds().size().length().max(1.0);
    let dist = |m: &Mesh, p: Index| (m.position(p) - at).dot(n);
    let mut edges: Vec<Index> = sel.iter().filter(|&&f| m.face_valid(f)).flat_map(|&f| m.face_corners(f)).map(|c| m.corner_edge(c)).collect();
    edges.sort_unstable();
    edges.dedup();
    for e in edges {
        let (d0, d1) = (dist(m, m.edge_point(e, 0)), dist(m, m.edge_point(e, 1)));
        if d0.abs() > eps && d1.abs() > eps && (d0 > 0.0) != (d1 > 0.0) {
            m.split_edge(e, d0 / (d0 - d1));
        }
    }
    // The line the plane leaves across a face runs through its corners on the plane.
    let mut all: Vec<Index> = sel.to_vec();
    for &f in sel {
        if !m.face_valid(f) {
            continue;
        }
        let mut on: Vec<Index> = m.face_points(f).into_iter().filter(|&p| dist(m, p).abs() <= eps).collect();
        if on.len() < 2 {
            continue;
        }
        let dir = n.cross(m.face_normal(f)).normalize_or_zero();
        on.sort_by(|&x, &y| m.position(x).dot(dir).total_cmp(&m.position(y).dot(dir)));
        for pair in on.chunks_exact(2) {
            let owner = all.iter().copied().find(|&g| m.face_valid(g) && m.find_corner(g, pair[0]) != aztek_geo::INVALID && m.find_corner(g, pair[1]) != aztek_geo::INVALID);
            let Some(g) = owner else { continue };
            let (ca, cb) = (m.find_corner(g, pair[0]), m.find_corner(g, pair[1]));
            if m.corner_next(ca) == cb || m.corner_next(cb) == ca {
                continue;
            }
            let made = m.split_face(g, ca, cb);
            all.push(made);
        }
    }
    all.into_iter().filter(|&f| m.face_valid(f) && (m.face_centroid(f) - at).dot(n) > 0.0).collect()
}

fn cut_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let (at, n) = cut_plane(a);
    if n == DVec3::ZERO {
        fail!("polyCut: the cut plane has no direction");
    }
    let side = cut_faces(m, sel, at, n);
    if a.bool("deleteFaces") {
        delete_faces(m, &side, None);
        return Ok(EditResult::default());
    }
    if a.bool("extractFaces") {
        let mut part = extract_faces(m, &side);
        part.compact(None);
        let first_face = m.face_capacity();
        let first_point = m.point_capacity();
        m.append(&part);
        delete_faces(m, &side, None);
        let off = vec_flag(a, "extractOffset", DVec3::ZERO);
        for p in first_point..m.point_capacity() {
            if m.point_valid(p) {
                let q = m.position(p) + off;
                m.set_position(p, q);
            }
        }
        return Ok(faces((first_face..m.face_capacity()).filter(|&f| m.face_valid(f)).collect()));
    }
    Ok(EditResult::default())
}

// ---------------------------------------------------------------------------------------------------------------------
// Sew and clean

fn sew_op(a: &Args, m: &mut Mesh, sel: &Ids, sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let mut pts: Vec<Index> = sel.iter().filter(|&&e| m.edge_valid(e) && m.is_boundary_edge(e)).flat_map(|&e| [m.edge_point(e, 0), m.edge_point(e, 1)]).collect();
    pts.sort_unstable();
    pts.dedup();
    let o = MergeOptions { distance: a.float("tolerance", 0.0).max(1e-9), average: true, symmetry: sym };
    let r = merge_by_distance(m, &pts, &o);
    if on(a, "texture", true) {
        // The UVs are sewn too: each edge the sew joined gets one UV each end, halfway between the two sides'.
        let near: std::collections::BTreeSet<Index> = r.iter().copied().collect();
        let joined: Vec<Index> = (0..m.edge_capacity())
            .filter(|&e| m.edge_valid(e) && !m.is_boundary_edge(e) && near.contains(&m.edge_point(e, 0)) && near.contains(&m.edge_point(e, 1)))
            .collect();
        crate::uv_ops::sew(m, &joined);
    }
    Ok(points(r))
}

fn clean_op(a: &Args, m: &mut Mesh, _sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    if on(a, "cleanEdges", true) || on(a, "cleanVertices", true) {
        m.remove_all_loose();
    }
    if on(a, "cleanPartialUVMapping", true) {
        // Every face has corners in the UV layer; a face with no UVs set shows as NaNs in files read from elsewhere.
        let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(aztek_geo::names::uv(0).as_str());
        for x in uv.iter_mut() {
            if !x[0].is_finite() || !x[1].is_finite() {
                *x = [0.0, 0.0];
            }
        }
    }
    Ok(EditResult::default())
}

// ---------------------------------------------------------------------------------------------------------------------
// Colours

fn color_set_of(a: &Args, m: &Mesh) -> String {
    let n = a.string("baseColorName", &a.string("colorSetName", ""));
    if n.is_empty() {
        colors::current(m)
    } else {
        n
    }
}

fn rgb_hsv(c: [f32; 4]) -> (f64, f64, f64) {
    let (r, g, b) = (c[0] as f64, c[1] as f64, c[2] as f64);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d < 1e-12 {
        0.0
    } else if hi == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if hi == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if hi > 0.0 { d / hi } else { 0.0 }, hi)
}

fn hsv_rgb(h: f64, s: f64, v: f64) -> (f64, f64, f64) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

/// The corners at the points named.
fn corners_at(m: &Mesh, pts: &[Index]) -> Vec<Index> {
    let mut out = Vec::new();
    for &p in pts {
        m.for_each_point_corner(p, |c| out.push(c));
    }
    out
}

fn color_mod_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let set = color_set_of(a, m);
    let list = corners_at(m, sel);
    if !colors::has(m, &set) {
        colors::add_white(m, &set);
    }
    let (dh, ms, mv) = (a.float("huev", 0.0), a.float("satv", 1.0), a.float("value", 1.0));
    let vals = colors::values_mut(m, &set);
    for c in list {
        let Some(x) = vals.get_mut(c as usize) else { continue };
        let (h, s, v) = rgb_hsv(*x);
        let (r, g, b) = hsv_rgb(h + dh, (s * ms).clamp(0.0, 1.0), (v * mv).max(0.0));
        // Each channel's scale ramp, then the intensity ramp over red, green and blue.
        let (r, g, b, al) = (r * ramp(a, "redScale", r), g * ramp(a, "greenScale", g), b * ramp(a, "blueScale", b), x[3] as f64 * ramp(a, "alphaScale", x[3] as f64));
        let k = ramp(a, "intensityScale", (r + g + b) / 3.0);
        *x = [(r * k) as f32, (g * k) as f32, (b * k) as f32, al as f32];
    }
    Ok(EditResult::default())
}

/// A scale ramp of polyColorMod at a channel's value: one entry, its value at its position, holds that value all along
/// (linear, smooth and spline alike); none gives 1.
fn ramp(a: &Args, name: &str, _at: f64) -> f64 {
    a.get(&format!("{name}_FloatValue")).and_then(Value::as_f64).unwrap_or(1.0)
}

/// polyColorMod's ramp flags: each channel's one entry, by position, value and interpolation.
pub(crate) fn color_mod_ramp_flags(mut c: Cmd) -> Cmd {
    for (name, p, v, i) in [
        ("redScale", "rp", "rfv", "ri"),
        ("greenScale", "gp", "gfv", "gi"),
        ("blueScale", "bp", "bfv", "bi"),
        ("alphaScale", "ap", "afv", "ai"),
        ("intensityScale", "np", "nfv", "ni"),
    ] {
        c = c
            .flag(fl(&format!("{name}_Position"), p, T::Float, Value::Null, "Where the ramp's entry sits along the channel, 0 to 1."))
            .flag(fl(&format!("{name}_FloatValue"), v, T::Float, json!(1.0), "The ramp entry's value: the channel is scaled by it (1)."))
            .flag(fl(&format!("{name}_Interp"), i, T::Int, json!(0), "How the ramp blends to its next entry: 0 none, 1 linear, 2 smooth, 3 spline."));
    }
    c
}

fn color_del_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let set = color_set_of(a, m);
    let faces: Vec<Index> = sel.iter().copied().filter(|&f| m.face_valid(f)).collect();
    let all = (0..m.face_capacity()).filter(|&f| m.face_valid(f)).count();
    if faces.len() >= all {
        colors::remove(m, &set);
        return Ok(EditResult::default());
    }
    // Some faces only: their corners lose their colour, which shows as none (white over the material).
    if colors::has(m, &set) {
        let corners: Vec<Index> = faces.iter().flat_map(|&f| m.face_corners(f)).collect();
        let vals = colors::values_mut(m, &set);
        for c in corners {
            if let Some(x) = vals.get_mut(c as usize) {
                *x = [1.0, 1.0, 1.0, 1.0];
            }
        }
    }
    Ok(EditResult::default())
}

fn average_color_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let set = color_set_of(a, m);
    if !colors::has(m, &set) {
        fail!("polyAverageColor: no colour set {set}");
    }
    for _ in 0..a.int("iterations", 1).max(1) {
        // Each point's colour: the mean of its own corners, then with its neighbours'.
        let vals = colors::values(m, &set).to_vec();
        let mean_at = |p: Index| -> [f32; 4] {
            let mut sum = [0f32; 4];
            let mut k = 0f32;
            m.for_each_point_corner(p, |c| {
                if let Some(v) = vals.get(c as usize) {
                    (0..4).for_each(|i| sum[i] += v[i]);
                    k += 1.0;
                }
            });
            sum.map(|x| x / k.max(1.0))
        };
        let mut next: Vec<(Index, [f32; 4])> = Vec::new();
        for &p in sel {
            if !m.point_valid(p) {
                continue;
            }
            let mut sum = mean_at(p);
            let mut count = 1f32;
            m.for_each_point_edge(p, |e| {
                let v = mean_at(m.edge_other_point(e, p));
                (0..4).for_each(|i| sum[i] += v[i]);
                count += 1.0;
            });
            next.push((p, sum.map(|x| x / count)));
        }
        let lists: Vec<(Vec<Index>, [f32; 4])> = next.iter().map(|(p, c)| (corners_at(m, &[*p]), *c)).collect();
        let out = colors::values_mut(m, &set);
        for (cs, c) in lists {
            for k in cs {
                if let Some(x) = out.get_mut(k as usize) {
                    *x = c;
                }
            }
        }
    }
    Ok(EditResult::default())
}

/// -bfn: 0 custom (A*src + B*dst, with C and D for alpha), 1 add, 2 subtract, 3 multiply, 4 average, 5 replace.
fn blend_color_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let (src, dst) = (a.string("baseColorName", ""), a.string("dstColorName", ""));
    let src = if src.is_empty() { colors::current(m) } else { src };
    if !colors::has(m, &src) {
        fail!("polyBlendColor: no colour set {src}");
    }
    let other = a.string("srcColorName", "");
    let other_set = if other.is_empty() { src.clone() } else { other };
    if !colors::has(m, &other_set) {
        fail!("polyBlendColor: no colour set {other_set}");
    }
    let dst = if dst.is_empty() { src.clone() } else { dst };
    if !colors::has(m, &dst) {
        colors::add_white(m, &dst);
    }
    let (x, y) = (colors::values(m, &src).to_vec(), colors::values(m, &other_set).to_vec());
    let w = [a.float("blendWeightA", 0.5) as f32, a.float("blendWeightB", 0.5) as f32, a.float("blendWeightC", 0.0) as f32, a.float("blendWeightD", 1.0) as f32];
    let func = a.int("blendFunc", 0);
    let list = corners_at(m, sel);
    let out = colors::values_mut(m, &dst);
    for c in list {
        let i = c as usize;
        let (Some(p), Some(q), Some(o)) = (x.get(i), y.get(i), out.get_mut(i)) else { continue };
        for k in 0..3 {
            o[k] = match func {
                1 => p[k] + q[k],
                2 => p[k] - q[k],
                3 => p[k] * q[k],
                4 => (p[k] + q[k]) * 0.5,
                5 => q[k],
                _ => w[0] * p[k] + w[1] * q[k],
            };
        }
        o[3] = if func == 0 { w[2] * p[3] + w[3] * q[3] } else { p[3] };
    }
    Ok(EditResult::default())
}

fn geo_sampler_op(a: &Args, m: &mut Mesh, sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let set = color_set_of(a, m);
    crate::poly_model::geo_sample_apply(a, m, sel, &set);
    Ok(EditResult::default())
}

// ---------------------------------------------------------------------------------------------------------------------
// Blind data

fn blind_layer(a: &Args) -> String {
    let long = a.string("longDataName", "");
    format!("blind:{}:{}", a.int("typeId", 0), if long.is_empty() { a.string("shortDataName", "") } else { long })
}

fn blind_value(a: &Args) -> Option<f32> {
    a.get("doubleData").and_then(Value::as_f64).or(a.get("intData").and_then(Value::as_f64)).or(a.get("int64Data").and_then(Value::as_f64)).or(a.get("booleanData").map(|v| if v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0) { 1.0 } else { 0.0 })).map(|v| v as f32)
}

fn blind_domain(ty: &str) -> K {
    match ty {
        "vertex" | "vtx" => K::Vertex,
        "edge" => K::Edge,
        _ => K::Face,
    }
}

fn blind_op(a: &Args, m: &mut Mesh, _sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let layer = blind_layer(a);
    let list: Vec<Index> = a.get("blindIds").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_u64).map(|x| x as Index).collect()).unwrap_or_default();
    let v = if a.bool("reset") || a.bool("delete") { f32::NAN } else { a.float("blindValue", f64::NAN) as f32 };
    let attrs = match blind_domain(&a.string("associationType", "face")) {
        K::Vertex => m.point_attrs_mut(),
        K::Edge => m.edge_attrs_mut(),
        _ => m.face_attrs_mut(),
    };
    if !attrs.has(&layer) {
        attrs.add(&layer, AttrType::Float);
        for x in attrs.get_mut::<f32>(&layer).iter_mut() {
            *x = f32::NAN;
        }
    }
    let data = attrs.get_mut::<f32>(&layer);
    for i in list {
        if let Some(x) = data.get_mut(i as usize) {
            *x = v;
        }
    }
    Ok(EditResult::default())
}

fn poly_blind_data(s: &mut Session, a: &Args) -> CmdResult {
    // Nothing is cached about blind data here: a rescan finds it all as it is.
    if a.bool("rescan") && !a.has("typeId") {
        return Ok(json!([]));
    }
    if !a.has("typeId") {
        fail!("polyBlindData: give -id");
    }
    if !a.has("longDataName") && !a.has("shortDataName") {
        fail!("polyBlindData: give -ldn or -sdn");
    }
    if a.has("stringData") || a.has("binaryData") {
        fail!("polyBlindData: only numbers are held here");
    }
    if blind_value(a).is_none() && !a.bool("reset") && !a.bool("delete") {
        fail!("polyBlindData: give -dbd, -ind or -bd");
    }
    let kind = blind_domain(&a.string("associationType", "face"));
    // The ids of the domain asked for, carried to the op, which works on faces.
    let (targets, _) = gather(s, a, kind)?;
    let value = blind_value(a);
    // Edit: the node of this type, name and association already on the mesh takes the new value and components.
    if a.bool("edit") {
        let mut edited = Vec::new();
        let mut rest = BTreeMap::new();
        for (mesh, ids) in targets.clone() {
            match blind_node_of(&s.graph, mesh, a) {
                Some(node) => {
                    let path = s.graph.path(node);
                    let was: Vec<u64> = s.run("getAttr", json!({"args": [format!("{path}.blindIds")]})).ok().and_then(|v| v.as_str().and_then(|t| serde_json::from_str::<Vec<u64>>(t).ok())).unwrap_or_default();
                    let mut all: Vec<u64> = was.into_iter().chain(ids.iter().map(|&i| i as u64)).collect();
                    all.sort_unstable();
                    all.dedup();
                    let ids_plug = s.graph.plug(&format!("{path}.blindIds")).map_err(|e| aztek_ops::CommandError::new(e.to_string()))?;
                    s.graph.set_value(ids_plug, crate::plug::PlugValue::String(json!(all).to_string()))?;
                    if let Some(v) = value {
                        s.run("setAttr", json!({"args": [format!("{path}.blindValue"), v as f64]}))?;
                    }
                    for k in ["reset", "delete"] {
                        let p = format!("{path}.{k}");
                        if s.graph.plug(&p).is_ok() {
                            s.run("setAttr", json!({"args": [p, a.bool(k) as i64]}))?;
                        }
                    }
                    edited.push(json!(path));
                }
                None => {
                    rest.insert(mesh, ids);
                }
            }
        }
        if rest.is_empty() {
            s.graph.evaluate();
            return Ok(Value::Array(edited));
        }
        let mut made = edited;
        let mut b = a.clone();
        b.flags.remove("edit");
        let prefix = match kind {
            K::Vertex => "vtx",
            K::Edge => "e",
            _ => "f",
        };
        b.positional = rest.iter().flat_map(|(&m, ids)| component_list(&s.graph, m, prefix, ids, false)).map(Value::String).collect();
        if let Some(Value::Array(more)) = poly_blind_data(s, &b).ok() {
            made.extend(more);
        }
        return Ok(Value::Array(made));
    }
    run_op_with(s, "polyBlindData", a, &mut |_, node, _, _, args| {
        let list = targets.get(&node).cloned().unwrap_or_default();
        args.flags.insert("blindIds".into(), json!(list));
        if let Some(v) = value {
            args.flags.insert("blindValue".into(), json!(v));
        }
        Ok(())
    })
}

/// The polyBlindData node in a mesh's history holding the type, name and association a call gives.
fn blind_node_of(g: &crate::graph::Graph, mesh: crate::plug::NodeId, a: &Args) -> Option<crate::plug::NodeId> {
    let want = |n: &crate::node::Node| {
        let d = n.data();
        let get = |k: &str| n.ty().attr_index(k);
        let id_ok = get("typeId").is_some_and(|i| d.int(i) == a.int("typeId", 0));
        let long = a.string("longDataName", "");
        let name = if long.is_empty() { a.string("shortDataName", "") } else { long };
        let name_ok = ["longDataName", "shortDataName"].iter().any(|k| get(k).is_some_and(|i| d.string(i) == name));
        let at_ok = get("associationType").is_none_or(|i| blind_domain(d.string(i)) == blind_domain(&a.string("associationType", "face")));
        id_ok && name_ok && at_ok
    };
    crate::history::history_of(g, mesh).into_iter().find(|&h| g.node(h).is_some_and(|n| n.ty().name == "polyBlindData" && want(n)))
}

fn poly_query_blind_data(s: &mut Session, a: &Args) -> CmdResult {
    let kind = blind_domain(&a.string("associationType", "face"));
    let (targets, _) = gather(s, a, kind)?;
    let id = a.int("typeId", 0);
    let wanted = {
        let long = a.string("longDataName", "");
        if long.is_empty() { a.string("shortDataName", "") } else { long }
    };
    let sub = a.string("subString", "");
    // The value to match: an exact number, or a range. Text and binary data are never stored here, so they match none.
    let exact = a.get("doubleData").and_then(Value::as_f64).or(a.get("intData").and_then(Value::as_f64)).or(a.get("booleanData").map(|v| if v.as_bool().unwrap_or(v.as_f64().unwrap_or(0.0) != 0.0) { 1.0 } else { 0.0 }));
    let (lo, hi) = (a.get("minValue").and_then(Value::as_f64), a.get("maxValue").and_then(Value::as_f64));
    let text = a.has("stringData") || a.has("binaryData");
    let keep = |v: f64| !text && exact.is_none_or(|x| (x - v).abs() <= 1e-6 * x.abs().max(1.0)) && lo.is_none_or(|l| v >= l - 1e-9) && hi.is_none_or(|h| v <= h + 1e-9);
    let prefix = match kind {
        K::Vertex => "vtx",
        K::Edge => "e",
        _ => "f",
    };
    let mut out = Vec::new();
    for (mesh, ids) in targets {
        let Some(m) = crate::modifiers::cage(&mut s.graph, mesh) else { continue };
        let attrs = match kind {
            K::Vertex => m.point_attrs(),
            K::Edge => m.edge_attrs(),
            _ => m.face_attrs(),
        };
        let path = components::display_path(&s.graph, crate::dag::transform_of(&s.graph, mesh));
        for name in attrs.names() {
            let Some(rest) = name.strip_prefix(&format!("blind:{id}:")) else { continue };
            if (!wanted.is_empty() && rest != wanted) || (!sub.is_empty() && !rest.contains(&sub)) {
                continue;
            }
            let data = attrs.get::<f32>(&name);
            for &i in &ids {
                let Some(&v) = data.get(i as usize) else { continue };
                if v.is_nan() || !keep(v as f64) {
                    continue;
                }
                if a.bool("showComp") {
                    out.push(json!(format!("{path}.{prefix}[{i}]")));
                }
                out.push(json!(v as f64));
            }
        }
    }
    Ok(Value::Array(out))
}

/// polyColorBlindData's node: paints the colours the command worked out, one per component of the domain it read, into
/// the colour set "blindData", which it makes current. Components with none take the no-data colour.
fn color_blind_op(a: &Args, m: &mut Mesh, _sel: &Ids, _sym: Option<&SymmetryMap>) -> CmdResult<EditResult> {
    let kind = blind_domain(&a.string("associationType", "face"));
    let none = [a.float("noColorRed", 0.2) as f32, a.float("noColorGreen", 0.2) as f32, a.float("noColorBlue", 0.2) as f32, 1.0];
    let mut by_id: BTreeMap<Index, [f32; 4]> = BTreeMap::new();
    for e in a.get("blindColors").and_then(Value::as_array).into_iter().flatten() {
        let n: Vec<f64> = e.as_array().map(|l| l.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        if n.len() == 4 {
            by_id.insert(n[0] as Index, [n[1] as f32, n[2] as f32, n[3] as f32, 1.0]);
        }
    }
    let set = "blindData".to_string();
    if !colors::has(m, &set) {
        colors::add_white(m, &set);
    }
    let mut corner_ids: Vec<(Index, Index)> = Vec::new();
    for c in 0..m.corner_capacity() {
        if !m.corner_valid(c) {
            continue;
        }
        let i = match kind {
            K::Vertex => m.corner_point(c),
            K::Edge => m.corner_edge(c),
            _ => m.corner_face(c),
        };
        corner_ids.push((c, i));
    }
    let out = colors::values_mut(m, &set);
    for (c, i) in corner_ids {
        if let Some(x) = out.get_mut(c as usize) {
            *x = by_id.get(&i).copied().unwrap_or(none);
        }
    }
    colors::set_current(m, &set);
    Ok(EditResult::default())
}

/// One rule of a polyColorBlindData call: a type id, its attributes' names and values, and how to colour by them.
struct BlindRule {
    id: i64,
    names: Vec<String>,
    values: Vec<String>,
    mode: i64,
    color: [f64; 3],
    min: Option<f64>,
    max: Option<f64>,
    min_color: [f64; 3],
    max_color: [f64; 3],
    below: [f64; 3],
    above: [f64; 3],
}

fn list_of(a: &Args, flag: &str) -> Vec<Value> {
    match a.get(flag) {
        Some(Value::Array(l)) => l.clone(),
        Some(v) => vec![v.clone()],
        None => Vec::new(),
    }
}

fn nth_f(a: &Args, flag: &str, i: usize, default: f64) -> f64 {
    let l = list_of(a, flag);
    l.get(i).or(l.last()).and_then(|v| v.as_f64().or(v.as_bool().map(|b| b as i64 as f64))).unwrap_or(default)
}

fn nth_b(a: &Args, flag: &str, i: usize) -> Option<bool> {
    let l = list_of(a, flag);
    l.get(i).or(l.last()).map(|v| v.as_bool().unwrap_or(v.as_f64().unwrap_or(0.0) != 0.0))
}

fn blind_rules(a: &Args) -> Vec<BlindRule> {
    let ids = list_of(a, "typeId");
    let mut names = list_of(a, "attrName");
    // Aztek's earlier spelling: the data's name by -ldn or -sdn.
    if names.is_empty() {
        names = list_of(a, "longDataName");
    }
    if names.is_empty() {
        names = list_of(a, "shortDataName");
    }
    let values = list_of(a, "value");
    // Names go to every rule; values only to the rules that compare them (modes 1, 3, 4 and 5).
    let (mut at, mut at_value) = (0usize, 0usize);
    let mut out = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        let n = nth_f(a, "numIdTypes", i, 1.0).max(0.0) as usize;
        let mode = nth_f(a, "mode", i, 0.0) as i64;
        let take = |l: &[Value], at: usize| -> Vec<String> { l.iter().skip(at).take(n).map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).collect() };
        let compares = matches!(mode, 1 | 3 | 4 | 5);
        let rule = BlindRule {
            id: id.as_i64().unwrap_or(0),
            names: take(&names, at),
            values: if compares { take(&values, at_value) } else { Vec::new() },
            mode,
            color: [nth_f(a, "colorRed", i, 1.0), nth_f(a, "colorGreen", i, 0.0), nth_f(a, "colorBlue", i, 0.0)],
            min: (nth_b(a, "useMin", i) != Some(false)).then(|| nth_f(a, "minValue", i, f64::MIN)).filter(|_| a.has("minValue")),
            max: (nth_b(a, "useMax", i) != Some(false)).then(|| nth_f(a, "maxValue", i, f64::MAX)).filter(|_| a.has("maxValue")),
            min_color: [nth_f(a, "minColorRed", i, 0.0), nth_f(a, "minColorGreen", i, 0.0), nth_f(a, "minColorBlue", i, 0.0)],
            max_color: [nth_f(a, "maxColorRed", i, 1.0), nth_f(a, "maxColorGreen", i, 1.0), nth_f(a, "maxColorBlue", i, 1.0)],
            below: [nth_f(a, "belowMinColorRed", i, 0.0), nth_f(a, "belowMinColorGreen", i, 0.0), nth_f(a, "belowMinColorBlue", i, 0.0)],
            above: [nth_f(a, "aboveMaxColorRed", i, 1.0), nth_f(a, "aboveMaxColorGreen", i, 1.0), nth_f(a, "aboveMaxColorBlue", i, 1.0)],
        };
        at += n;
        if compares {
            at_value += n;
        }
        out.push(rule);
    }
    out
}

/// The domain a type's data lives in on a mesh, and each of the rule's attributes' values there.
fn blind_layers(m: &Mesh, rule: &BlindRule) -> Option<(K, Vec<Vec<f32>>)> {
    for kind in [K::Face, K::Vertex, K::Edge] {
        let attrs = match kind {
            K::Vertex => m.point_attrs(),
            K::Edge => m.edge_attrs(),
            _ => m.face_attrs(),
        };
        let prefix = format!("blind:{}:", rule.id);
        let layers: Vec<String> = if rule.names.is_empty() {
            attrs.names().into_iter().filter(|n| n.starts_with(&prefix)).collect()
        } else {
            rule.names.iter().map(|n| format!("{prefix}{n}")).filter(|n| attrs.has(n)).collect()
        };
        if layers.is_empty() || (!rule.names.is_empty() && layers.len() != rule.names.len()) {
            continue;
        }
        return Some((kind, layers.iter().map(|l| attrs.get::<f32>(l).to_vec()).collect()));
    }
    None
}

/// The colour a rule gives a component holding these values, or None where it doesn't colour it.
fn rule_color(rule: &BlindRule, vals: &[f32]) -> Option<[f64; 3]> {
    if vals.is_empty() || vals.iter().any(|v| v.is_nan()) {
        return None;
    }
    let given = |k: usize| rule.values.get(k).and_then(|v| v.trim().parse::<f64>().ok());
    let all = |test: &dyn Fn(f64, f64) -> bool| (0..vals.len()).all(|k| given(k).is_some_and(|g| test(g, vals[k] as f64)));
    let v0 = vals[0] as f64;
    match rule.mode {
        0 => Some(rule.color),
        1 => all(&|g, x| (g - x).abs() < 1e-6).then_some(rule.color),
        2 => (rule.min.is_none_or(|lo| v0 >= lo) && rule.max.is_none_or(|hi| v0 <= hi)).then_some(rule.color),
        3 => all(&|g, x| (g as i64 & x as i64) != 0).then_some(rule.color),
        4 => all(&|g, x| (g as i64 & x as i64) == 0).then_some(rule.color),
        5 => all(&|g, x| g as i64 == x as i64).then_some(rule.color),
        6 => {
            let (lo, hi) = (rule.min.unwrap_or(0.0), rule.max.unwrap_or(1.0));
            if v0 < lo {
                Some(rule.below)
            } else if v0 > hi {
                Some(rule.above)
            } else {
                let t = if hi > lo { (v0 - lo) / (hi - lo) } else { 0.0 };
                Some([0, 1, 2].map(|k| rule.min_color[k] + (rule.max_color[k] - rule.min_color[k]) * t))
            }
        }
        7 if vals.len() >= 3 => Some([vals[0] as f64, vals[1] as f64, vals[2] as f64]),
        _ => None,
    }
}

/// Whether a rule's colour counts for a query: out-of-range shades of a grayscale don't.
fn rule_selects(rule: &BlindRule, vals: &[f32]) -> bool {
    if rule.mode == 6 {
        let v0 = vals.first().copied().unwrap_or(f32::NAN) as f64;
        return !v0.is_nan() && rule.min.is_none_or(|lo| v0 >= lo) && rule.max.is_none_or(|hi| v0 <= hi);
    }
    rule_color(rule, vals).is_some()
}

fn poly_color_blind_data(s: &mut Session, a: &Args) -> CmdResult {
    // -efc off: the false colours come off every mesh showing them.
    if let Some(on_) = a.get("enableFalseColor").map(|v| v.as_bool().unwrap_or(v.as_f64().unwrap_or(0.0) != 0.0)) {
        if !on_ {
            let meshes: Vec<String> = s.graph.nodes().into_iter().filter(|&n| s.graph.node(n).is_some_and(|x| x.ty().is_a("mesh"))).map(|n| s.graph.path(n)).collect();
            for m in meshes {
                let has = s.run("polyColorSet", json!({"args": [m.clone()], "query": true, "queried": ["allColorSets"]})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
                if has.iter().any(|x| x == "blindData") {
                    s.run("polyColorSet", json!({"args": [m], "delete": true, "colorSet": "blindData"}))?;
                }
            }
        }
        if !a.has("typeId") {
            return Ok(json!([]));
        }
    }
    let rules = blind_rules(a);
    if rules.is_empty() {
        fail!("polyColorBlindData: give -id");
    }
    let clash = [a.float("clashColorRed", 0.0), a.float("clashColorGreen", 1.0), a.float("clashColorBlue", 1.0)];
    let mut picked: Vec<NodeId> = Vec::new();
    let names = a.named();
    let ids: Vec<NodeId> = if names.is_empty() { s.graph.selection().to_vec() } else { names.iter().filter_map(|n| s.graph.find(n.split('.').next().unwrap_or(n)).ok().flatten()).collect() };
    for id in ids {
        if let Some(m) = components::as_mesh(&s.graph, id) {
            if !picked.contains(&m) {
                picked.push(m);
            }
        }
    }
    if picked.is_empty() {
        picked = s.graph.nodes().into_iter().filter(|&n| s.graph.node(n).is_some_and(|x| x.ty().is_a("mesh") && !x.bool(crate::transform::DagNode::INTERMEDIATE_OBJECT))).collect();
    }
    let mut found = Vec::new();
    let mut paint: Vec<(NodeId, K, Vec<Value>)> = Vec::new();
    for mesh in picked {
        let Some(m) = crate::modifiers::cage(&mut s.graph, mesh) else { continue };
        let mut colours: BTreeMap<Index, Vec<[f64; 3]>> = BTreeMap::new();
        let mut selects: std::collections::BTreeSet<Index> = Default::default();
        let mut domain = None;
        for rule in &rules {
            let Some((kind, layers)) = blind_layers(&m, rule) else { continue };
            domain.get_or_insert(kind);
            if Some(kind) != domain {
                continue;
            }
            let count = layers.iter().map(Vec::len).min().unwrap_or(0);
            for i in 0..count {
                let vals: Vec<f32> = layers.iter().map(|l| l[i]).collect();
                if let Some(c) = rule_color(rule, &vals) {
                    colours.entry(i as Index).or_default().push(c);
                }
                if rule_selects(rule, &vals) {
                    selects.insert(i as Index);
                }
            }
        }
        let Some(kind) = domain else { continue };
        if a.bool("queryMode") {
            let prefix = match kind {
                K::Vertex => "vtx",
                K::Edge => "e",
                _ => "f",
            };
            let ids: Vec<Index> = selects.into_iter().collect();
            found.extend(component_list(&s.graph, mesh, prefix, &ids, true).into_iter().map(Value::String));
            continue;
        }
        let list: Vec<Value> = colours
            .into_iter()
            .map(|(i, cs)| {
                let first = cs[0];
                let c = if cs.iter().any(|x| x.iter().zip(first.iter()).any(|(p, q)| (p - q).abs() > 1e-9)) { clash } else { first };
                json!([i, c[0], c[1], c[2]])
            })
            .collect();
        paint.push((mesh, kind, list));
    }
    if a.bool("queryMode") {
        return Ok(Value::Array(found));
    }
    let mut made = Vec::new();
    for (mesh, kind, list) in paint {
        let mut b = a.clone();
        b.positional = vec![json!(s.graph.path(mesh))];
        b.flags.insert("blindColors".into(), Value::Array(list));
        b.flags.insert("associationType".into(), json!(match kind {
            K::Vertex => "vertex",
            K::Edge => "edge",
            _ => "face",
        }));
        if let Value::Array(n) = run_op(s, "polyColorBlindData", &b)? {
            made.extend(n);
        }
    }
    Ok(Value::Array(made))
}

// ---------------------------------------------------------------------------------------------------------------------
// Asking about meshes

fn mesh_of_arg(s: &mut Session, name: &str, cmd: &str) -> CmdResult<(NodeId, crate::plug::MeshPtr)> {
    let g = &mut s.graph;
    let Some(id) = g.find(name)? else { fail!("{cmd}: no object {name}") };
    let Some(mesh) = components::as_mesh(g, id) else { fail!("{cmd}: {name} is not a mesh") };
    let Some(m) = crate::modifiers::cage(g, mesh) else { fail!("{cmd}: {name} has no geometry") };
    Ok((mesh, m))
}

fn poly_check(s: &mut Session, a: &Args) -> CmdResult {
    let names = objects(s, a);
    let mut problems = 0;
    let mut lines = Vec::new();
    for n in &names {
        let (_, m) = mesh_of_arg(s, n, "polyCheck")?;
        let found = m.validate(u32::MAX);
        problems += found.len();
        lines.extend(found.into_iter().map(|l| format!("{n}: {l}")));
    }
    if let Some(p) = a.get("openFile").and_then(Value::as_str) {
        std::fs::write(p, lines.join("\n")).map_err(|e| aztek_ops::CommandError::new(format!("polyCheck: {p}: {e}")))?;
    }
    for l in &lines {
        log::warn!("{l}");
    }
    Ok(json!(problems))
}

/// polyCompare's bits: 1 vertices, 2 edges, 4 face description, 8 UV sets, 16 UV indices, 32 colour sets, 64 colour
/// indices, 128 user normals.
fn poly_compare(s: &mut Session, a: &Args) -> CmdResult {
    let names = objects(s, a);
    let [x, y] = names.as_slice() else { fail!("polyCompare: name or select two meshes") };
    let (_, p) = mesh_of_arg(s, x, "polyCompare")?;
    let (_, q) = mesh_of_arg(s, y, "polyCompare")?;
    let flags = ["vertices", "edges", "faceDesc", "uvSets", "uvSetIndices", "colorSets", "colorSetIndices", "userNormals"];
    let all = !flags.iter().any(|f| a.bool(f));
    let on = |f: &str| all || a.bool(f);
    let mut bits = 0;
    let (mut mp, mut mq) = ((*p).clone(), (*q).clone());
    mp.compact(None);
    mq.compact(None);
    if on("vertices") && (mp.num_points() != mq.num_points() || (0..mp.num_points()).any(|i| mp.position(i).distance(mq.position(i)) > 1e-5)) {
        bits |= 1;
    }
    let edge_list = |m: &Mesh| -> Vec<(Index, Index)> {
        let mut v: Vec<(Index, Index)> = (0..m.edge_capacity()).filter(|&e| m.edge_valid(e)).map(|e| { let (i, j) = (m.edge_point(e, 0), m.edge_point(e, 1)); (i.min(j), i.max(j)) }).collect();
        v.sort_unstable();
        v
    };
    if on("edges") && edge_list(&mp) != edge_list(&mq) {
        bits |= 2;
    }
    let face_list = |m: &Mesh| -> Vec<Vec<Index>> { (0..m.face_capacity()).filter(|&f| m.face_valid(f)).map(|f| m.face_points(f)).collect() };
    if on("faceDesc") && face_list(&mp) != face_list(&mq) {
        bits |= 4;
    }
    let uv_name = aztek_geo::names::uv(0);
    let uvs = |m: &Mesh| -> Vec<[f32; 2]> { (0..m.corner_capacity()).filter(|&c| m.corner_valid(c)).filter_map(|c| m.corner_attrs().get::<[f32; 2]>(uv_name.as_str()).get(c as usize).copied()).collect() };
    let same = |a: &[[f32; 2]], b: &[[f32; 2]]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p[0] - q[0]).abs() < 1e-5 && (p[1] - q[1]).abs() < 1e-5);
    if on("uvSets") && !same(&uvs(&mp), &uvs(&mq)) {
        bits |= 8;
    }
    if on("uvSetIndices") {
        let (tp, tq) = (crate::uv_ops::topo(&mp), crate::uv_ops::topo(&mq));
        if tp.maps.len() != tq.maps.len() {
            bits |= 16;
        }
    }
    if on("colorSets") || on("colorSetIndices") {
        let (cp, cq) = (colors::sets(&mp), colors::sets(&mq));
        if on("colorSets") && cp != cq {
            bits |= 32;
        }
        if on("colorSetIndices") && cp == cq {
            let differ = cp.iter().any(|n| {
                let (a, b) = (colors::values(&mp, n), colors::values(&mq, n));
                a.len() != b.len() || a.iter().zip(b).any(|(x, y)| (0..4).any(|i| (x[i] - y[i]).abs() > 1e-5))
            });
            if differ {
                bits |= 64;
            }
        }
    }
    Ok(json!(bits))
}

/// polyOutput: the mesh's description as text lines, written to -of when given.
fn poly_output(s: &mut Session, a: &Args) -> CmdResult {
    let names = objects(s, a);
    let flags = ["vert", "edge", "face", "faceNorm", "vertNorm", "triangle", "uvValue", "color", "group"];
    let all = a.bool("allValues") || !flags.iter().any(|f| a.bool(f));
    let on = |f: &str| all || a.bool(f);
    let mut out: Vec<String> = Vec::new();
    for n in &names {
        let (_, m) = mesh_of_arg(s, n, "polyOutput")?;
        out.push(format!("{n}: {} vertices, {} edges, {} faces", m.num_points(), m.num_edges(), m.num_faces()));
        if on("vert") {
            for p in (0..m.point_capacity()).filter(|&p| m.point_valid(p)) {
                let q = m.position(p);
                out.push(format!("vtx {p}: {} {} {}", q.x, q.y, q.z));
            }
        }
        if on("edge") {
            for e in (0..m.edge_capacity()).filter(|&e| m.edge_valid(e)) {
                out.push(format!("edge {e}: {} {}", m.edge_point(e, 0), m.edge_point(e, 1)));
            }
        }
        if on("face") {
            for f in (0..m.face_capacity()).filter(|&f| m.face_valid(f)) {
                out.push(format!("face {f}: {}", m.face_points(f).iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")));
            }
        }
        if on("faceNorm") {
            for f in (0..m.face_capacity()).filter(|&f| m.face_valid(f)) {
                let q = m.face_normal(f);
                out.push(format!("faceNormal {f}: {} {} {}", q.x, q.y, q.z));
            }
        }
    }
    if let Some(p) = a.get("outputFile").and_then(Value::as_str) {
        std::fs::write(p, out.join("\n")).map_err(|e| aztek_ops::CommandError::new(format!("polyOutput: {p}: {e}")))?;
    }
    Ok(json!(out))
}

// ---------------------------------------------------------------------------------------------------------------------
// moveVertexAlongDirection

fn move_vertex_along(s: &mut Session, a: &Args) -> CmdResult {
    let (targets, _) = gather(s, a, K::Vertex)?;
    if targets.is_empty() {
        fail!("moveVertexAlongDirection: name or select vertices");
    }
    // Multi-use flags: one value (or vector) per vertex, repeating the last.
    let scalars = |flag: &str| -> Vec<f64> {
        match a.get(flag) {
            Some(Value::Array(l)) => l.iter().filter_map(Value::as_f64).collect(),
            Some(x) => x.as_f64().into_iter().collect(),
            None => Vec::new(),
        }
    };
    let (ns, us, vs, ms) = (scalars("normalDirection"), scalars("uDirection"), scalars("vDirection"), scalars("magnitude"));
    let dirs = scalars("direction");
    let uvn = scalars("uvNormalDirection");
    let pick = |l: &[f64], i: usize| l.get(i).or(l.last()).copied().unwrap_or(0.0);
    let triple = |l: &[f64], i: usize| -> DVec3 {
        if l.len() < 3 {
            return DVec3::ZERO;
        }
        let at = (i * 3).min(l.len() - 3);
        DVec3::new(l[at], l[at + 1], l[at + 2])
    };
    let g = &mut s.graph;
    g.open_chunk("Move Along Direction");
    let r = (|| -> CmdResult<()> {
        for (mesh, ids) in targets {
            let Some(m) = crate::modifiers::cage(g, mesh) else { continue };
            let mut moved: BTreeMap<u32, DVec3> = BTreeMap::new();
            for (k, &p) in ids.iter().enumerate() {
                if !m.point_valid(p) {
                    continue;
                }
                // The point's normal and two tangents along its first edge, as the reference's u and v.
                let normal = m.point_faces(p).iter().map(|&f| m.face_area_vector(f)).sum::<DVec3>().normalize_or_zero();
                let mut first = DVec3::ZERO;
                m.for_each_point_edge(p, |e| {
                    if first == DVec3::ZERO {
                        first = m.position(m.edge_other_point(e, p)) - m.position(p);
                    }
                });
                let u = (first - normal * first.dot(normal)).normalize_or_zero();
                let v = normal.cross(u);
                let mut d = normal * pick(&ns, k) + u * pick(&us, k) + v * pick(&vs, k);
                if !dirs.is_empty() {
                    d += triple(&dirs, k).normalize_or_zero() * if ms.is_empty() { 1.0 } else { pick(&ms, k) };
                }
                if !uvn.is_empty() {
                    let t = triple(&uvn, k);
                    d += u * t.x + v * t.y + normal * t.z;
                }
                moved.insert(p, m.position(p) + d);
            }
            let pp = components::point_provider(g.node(mesh).unwrap()).and_then(|x| x.set_points);
            if let Some(set) = pp {
                let list: Vec<(u32, DVec3)> = moved.into_iter().collect();
                set(g, mesh, &list);
            } else {
                let base = crate::modifiers::edit_plug(g, mesh)?;
                let mut edit = crate::mesh_edit::base_mesh(g, &base);
                for (p, q) in moved {
                    edit.set_position(p, q);
                }
                g.set_value(base, crate::plug::PlugValue::Mesh(Some(std::sync::Arc::new(edit))))?;
            }
        }
        Ok(())
    })();
    g.close_chunk();
    r?;
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// symmetricModelling

fn sym_meshes(s: &Session) -> Vec<String> {
    let g = &s.graph;
    let selected: Vec<NodeId> = g.selection().iter().filter_map(|&id| components::as_mesh(g, id)).collect();
    let list = if selected.is_empty() { g.nodes().into_iter().filter(|&n| components::is_mesh(g, n)).collect() } else { selected };
    list.into_iter().map(|n| g.path(n)).collect()
}

/// Where symmetricModelling -seamFalloffCurve is kept, and what it is to begin with: full strength on the seam, none at
/// the edge of its tolerance.
const SEAM_FALLOFF: &str = "__symmetricModelling:seamFalloffCurve";
const DEFAULT_SEAM_FALLOFF: &str = "1,0,2,0,1,2";

fn symmetric_modelling(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        let e = &s.extras.symmetry;
        if asked(a, "about") {
            return Ok(json!(e.about));
        }
        if asked(a, "axis") {
            return Ok(json!(e.axis));
        }
        if asked(a, "topoSymmetry") {
            return Ok(json!(e.about == "topo"));
        }
        if asked(a, "tolerance") {
            return Ok(json!(e.tolerance));
        }
        if asked(a, "preserveSeam") {
            return Ok(json!(if s.graph.move_opts.preserve_seam { 1 } else { 0 }));
        }
        if asked(a, "seamFalloffCurve") {
            return Ok(s.option_vars.get(SEAM_FALLOFF).cloned().unwrap_or_else(|| json!(DEFAULT_SEAM_FALLOFF)));
        }
        return Ok(json!(e.on));
    }
    if a.bool("reset") {
        s.extras.symmetry = Default::default();
        s.option_vars.remove(SEAM_FALLOFF);
    }
    if let Some(t) = a.get("seamFalloffCurve").and_then(Value::as_str) {
        let n: Result<Vec<f64>, _> = t.split(',').map(str::trim).filter(|x| !x.is_empty()).map(str::parse::<f64>).collect();
        match n {
            Ok(v) if !v.is_empty() && v.len() % 3 == 0 => {
                s.option_vars.insert(SEAM_FALLOFF.into(), json!(t));
            }
            _ => fail!("symmetricModelling: -seamFalloffCurve takes three numbers per point: strength, distance, interpolation"),
        }
    }
    if a.has("tolerance") {
        s.extras.symmetry.tolerance = a.float("tolerance", 0.001);
    }
    if a.has("preserveSeam") {
        s.graph.move_opts.preserve_seam = a.int("preserveSeam", 1) != 0;
    }
    if let Some(v) = a.get("axis").and_then(Value::as_str) {
        if !["x", "y", "z"].contains(&v) {
            fail!("symmetricModelling: the axis must be x, y or z");
        }
        s.extras.symmetry.axis = v.to_string();
    }
    if let Some(v) = a.get("about").and_then(Value::as_str) {
        if !["world", "object", "topo"].contains(&v) {
            fail!("symmetricModelling: -about must be world, object or topo");
        }
        s.extras.symmetry.about = v.to_string();
    }
    if a.bool("worldSpace") {
        s.extras.symmetry.about = "world".to_string();
    }
    let want_topo = a.get("topoSymmetry").map(|v| v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0));
    if let Some(on) = want_topo {
        if on {
            s.extras.symmetry.about = "topo".to_string();
            s.extras.symmetry.on = true;
        } else if s.extras.symmetry.about == "topo" {
            s.extras.symmetry.about = "world".to_string();
        }
    }
    if let Some(v) = a.get("symmetry") {
        s.extras.symmetry.on = v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0);
    }
    let meshes = sym_meshes(s);
    if meshes.is_empty() {
        if want_topo == Some(true) {
            fail!("symmetricModelling: select an edge on the seam for topological symmetry");
        }
        return Ok(Value::Null);
    }
    let e = (s.extras.symmetry.on, s.extras.symmetry.axis.clone(), s.extras.symmetry.about.clone());
    s.graph.open_chunk("Symmetry");
    let r = (|| -> CmdResult<()> {
        let axis = if e.0 { e.1.as_str() } else { "off" };
        s.run("setSymmetry", json!({"args": meshes, "axis": axis}))?;
        // World goes by the world's axis wherever the object is; object and topology by the object's own.
        let plane = if e.0 && e.2 == "world" { crate::mesh_nodes::SYMMETRY_PLANE_WORLD } else { 0 };
        for name in &meshes {
            let Some(id) = s.graph.find(name)?.and_then(|id| components::as_mesh(&s.graph, id)) else { continue };
            s.graph.set_value(crate::plug::PlugRef::new(id, crate::mesh_nodes::MeshNode::SYMMETRY_PLANE as i32), crate::plug::PlugValue::Int(plane))?;
        }
        if e.0 && e.2 == "topo" {
            // The pairs come from the seam edge selected; without one they stay as they are by position.
            let edge_selected = components::mode(&s.graph) == K::Edge && !components::selected_all(&s.graph, K::Edge).is_empty();
            if want_topo == Some(true) && !edge_selected {
                fail!("symmetricModelling: select an edge on the seam for topological symmetry");
            }
            if edge_selected {
                s.run("symmetryRebuild", json!({"args": meshes, "pairsOnly": true, "topological": true, "axis": e.1}))?;
            }
        }
        Ok(())
    })();
    s.graph.close_chunk();
    r?;
    Ok(Value::Null)
}

/// symmetricModelling's settings.
#[derive(Clone, Debug)]
pub struct SymmetryState {
    pub on: bool,
    pub about: String,
    pub axis: String,
    pub tolerance: f64,
}

impl Default for SymmetryState {
    fn default() -> Self {
        SymmetryState { on: false, about: "world".to_string(), axis: "x".to_string(), tolerance: 0.001 }
    }
}

// ---------------------------------------------------------------------------------------------------------------------

pub(super) fn register_ops() {
    let op = |node_type: &'static str, command: &'static str, label: &'static str, kind: K, run: crate::history::OpFn, doc: &'static str| {
        register_op(HistoryOp { node_type, command, label, kind, run, skip_flags: &[], doc })
    };
    op("polyCut", "polyCut", "Cut Faces", K::Face, cut_op, "Cuts faces with a plane; can delete or pull apart one side.");
    op("polySewEdge", "polySewEdge", "Sew Edges", K::Edge, sew_op, "Joins border edges that lie together.");
    op("polyClean", "polyClean", "Clean", K::Face, clean_op, "Removes edges and vertices no face uses.");
    op("polyColorMod", "polyColorMod", "Modify Colors", K::Vertex, color_mod_op, "Changes colours' hue, saturation and value.");
    op("polyColorDel", "polyColorDel", "Delete Colors", K::Face, color_del_op, "Removes a colour set.");
    op("polyAverageColor", "polyAverageColor", "Average Colors", K::Vertex, average_color_op, "Averages vertices' colours with their neighbours'.");
    op("polyBlendColor", "polyBlendColor", "Blend Colors", K::Vertex, blend_color_op, "Blends two colour sets.");
    op("polyGeoSampler", "polyGeoSampler", "Sample Colors", K::Face, geo_sampler_op, "Fills a colour set from the mesh's own colours, scaled and clamped.");
    op("polyBlindData", "polyBlindData", "Blind Data", K::Face, blind_op, "Numbers stored on components for tools to read.");
    op("polyColorBlindData", "polyColorBlindData", "Color Blind Data", K::Face, color_blind_op, "Shows blind data as colours.");
}

pub(super) fn register(c: &mut Commands<Session>) {
    c.register(ref_cmd("polyCut", "Cut Faces: -pc the plane's centre, -ro its rotation (world), -df deletes the side its normal points to, -ef pulls that side off by -eo. Returns the node.", &[], |s, a| {
        run_op_with(s, "polyCut", a, &mut |g, node, _, _, args| {
            args.flags.insert("worldSpace".into(), json!(true));
            add_world(g, node, args);
            Ok(())
        })
    })
    .flag(fl("cutPlaneCenter", "pc", T::Vec3, Value::Null, "The plane's centre."))
    .flag(fl("cutPlaneRotate", "ro", T::Vec3, Value::Null, "The plane's rotation."))
    .flag(fl("cutPlaneWidth", "pw", T::Float, json!(1.0), "Accepted: the plane has no edge here."))
    .flag(fl("cutPlaneHeight", "ph", T::Float, json!(1.0), "Accepted: the plane has no edge here."))
    .flag(fl("deleteFaces", "df", T::Bool, json!(false), "Delete the side the normal points to."))
    .flag(fl("extractFaces", "ef", T::Bool, json!(false), "Pull that side off."))
    .flag(fl("extractOffset", "eo", T::Vec3, json!([0.5, 0.5, 0.5]), "How far extracted faces move (0.5 each way)."))
    .flag(fl("onObject", "oo", T::Bool, Value::Null, "Accepted for existing scripts."))
    .flag(fl("worldSpace", "ws", T::Bool, Value::Null, "The plane is in world space (always)."))
    .flag(world_flag()));
    c.register(ref_cmd("polySewEdge", "Sew border edges together where their ends are within -tx. Returns the node.", &[], |s, a| run_op(s, "polySewEdge", a))
        .flag(fl("tolerance", "t", T::Float, json!(0.0), "How close the ends must be (0)."))
        .flag(fl("texture", "tx", T::Bool, json!(true), "Sew the UVs along with the edges (on)."))
        .flag(fl("worldSpace", "ws", T::Bool, Value::Null, "World-space values rather than the object's; the tolerance is a distance either way.")));
    c.register(ref_cmd("polyClean", "Remove edges and vertices no face uses: -ce, -cv, -cuv, -cpm (each on by default). Returns the node.", &[], |s, a| run_op(s, "polyClean", a))
        .flag(fl("cleanEdges", "ce", T::Bool, json!(true), "Loose edges."))
        .flag(fl("cleanVertices", "cv", T::Bool, json!(true), "Loose vertices."))
        .flag(fl("cleanUVs", "cuv", T::Bool, Value::Null, "Accepted: UVs belong to corners here, so none are loose."))
        .flag(fl("cleanPartialUVMapping", "cpm", T::Bool, json!(true), "UVs that aren't numbers go to 0.")));
    let colour = |c: Cmd| c.flag(fl("baseColorName", "bcn", T::String, Value::Null, "The colour set (the current one)."));
    c.register(color_mod_ramp_flags(colour(ref_cmd("polyColorMod", "Change colours: -h adds to hue, -s and -v scale saturation and value; each channel's ramp (-rfv, -gfv, -bfv, -afv, -nfv for intensity) scales it. Returns the node.", &[], |s, a| run_op(s, "polyColorMod", a)))
        .flag(fl("huev", "h", T::Float, json!(0.0), "Degrees the hue turns."))
        .flag(fl("satv", "s", T::Float, json!(1.0), "Saturation scale."))
        .flag(fl("value", "v", T::Float, json!(1.0), "Value (brightness) scale."))));
    c.register(ref_cmd("polyColorDel", "Delete the colour of the faces named or selected in a colour set: -cls (the current one); a whole mesh loses the set. Returns the node.", &[], |s, a| run_op(s, "polyColorDel", a)).flag(fl("colorSetName", "cls", T::String, Value::Null, "The colour set.")));
    c.register(colour(ref_cmd("polyAverageColor", "Average vertices' colours with their neighbours': -i passes. Returns the node.", &[], |s, a| run_op(s, "polyAverageColor", a))).flag(fl("iterations", "i", T::Int, json!(1), "How many passes.")));
    c.register(ref_cmd("polyBlendColor", "Blend two colour sets into -dst: -bcn, -src, -bfn (0 by weights -bwa -bwb, 1 add, 2 subtract, 3 multiply, 4 average, 5 replace). Returns the node.", &[], |s, a| run_op(s, "polyBlendColor", a))
        .flag(fl("baseColorName", "bcn", T::String, Value::Null, "One set."))
        .flag(fl("srcColorName", "src", T::String, Value::Null, "The other set."))
        .flag(fl("dstColorName", "dst", T::String, Value::Null, "Where it goes."))
        .flag(fl("blendFunc", "bfn", T::Int, json!(0), "How they combine."))
        .flag(fl("blendWeightA", "bwa", T::Float, json!(0.5), "Weight of the first."))
        .flag(fl("blendWeightB", "bwb", T::Float, json!(0.5), "Weight of the second."))
        .flag(fl("blendWeightC", "bwc", T::Float, json!(0.0), "Alpha weight of the first."))
        .flag(fl("blendWeightD", "bwd", T::Float, json!(1.0), "Alpha weight of the second.")));
    c.register(colour(ref_cmd("polyGeoSampler", "Fill a colour set from the mesh's own colours, scaled by -sf and clamped; there are no lights to sample here. Returns the node.", &[], |s, a| run_op(s, "polyGeoSampler", a)))
        .flag(fl("scaleFactor", "sf", T::Float, json!(1.0), "Scale."))
        .flag(fl("clampMin", "cmn", T::Float, json!(0.0), "Lowest value."))
        .flag(fl("clampMax", "cmx", T::Float, json!(1.0), "Highest value."))
        .flag(fl("computeShadows", "cs", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("sampleByFace", "sbf", T::Bool, Value::Null, "Accepted for existing scripts.")));
    c.register(ref_cmd("polyBlindData", "Store a number on components: -id, -at face|vertex|edge, -ldn name, -dbd, -ind or -bd; -rst removes it. Returns the node.", &[], poly_blind_data)
        .flag(fl("typeId", "id", T::Int, Value::Null, "The data's type id."))
        .flag(fl("associationType", "at", T::String, json!("face"), "face, vertex or edge."))
        .flag(fl("longDataName", "ldn", T::String, Value::Null, "The name."))
        .flag(fl("shortDataName", "sdn", T::String, Value::Null, "The short name."))
        .flag(fl("doubleData", "dbd", T::Float, Value::Null, "A number."))
        .flag(fl("intData", "ind", T::Int, Value::Null, "A whole number."))
        .flag(fl("int64Data", "lid", T::Int, Value::Null, "A whole number, 64 bits."))
        .flag(fl("delete", "del", T::Bool, Value::Null, "Remove the data from the components."))
        .flag(fl("rescan", "res", T::Bool, Value::Null, "Look over the blind data again; nothing is cached here, so it is always current."))
        .flag(fl("edit", "e", T::Bool, Value::Null, "Change the node that already holds this type and name on the mesh, or make one."))
        .flag(fl("booleanData", "bd", T::Bool, Value::Null, "On or off."))
        .flag(fl("stringData", "sd", T::String, Value::Null, "Refused: numbers only."))
        .flag(fl("binaryData", "bnd", T::String, Value::Null, "Refused: numbers only."))
        .flag(fl("reset", "rst", T::Bool, Value::Null, "Remove the data."))
        .flag(fl("rescale", "rs", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("shape", "sh", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("blindIds", "", T::List, Value::Null, "The components, worked out from the arguments."))
        .flag(fl("blindValue", "", T::Float, Value::Null, "The value, worked out from the arguments.")));
    c.register(Cmd::new("polyQueryBlindData", "Read blind data back: -id, -at, -ldn or -ss a part of the name, -sc lists each component before its value.", poly_query_blind_data)
        .positional("components or meshes (the selection when none)")
        .flag(fl("typeId", "id", T::Int, Value::Null, "The data's type id."))
        .flag(fl("associationType", "at", T::String, json!("face"), "face, vertex or edge."))
        .flag(fl("longDataName", "ldn", T::String, Value::Null, "The name."))
        .flag(fl("shortDataName", "sdn", T::String, Value::Null, "The short name."))
        .flag(fl("subString", "ss", T::String, Value::Null, "A part of the name."))
        .flag(fl("showComp", "sc", T::Bool, Value::Null, "List the components too."))
        .flag(fl("doubleData", "dbd", T::Float, Value::Null, "Only components whose value is this number."))
        .flag(fl("intData", "ind", T::Int, Value::Null, "Only components whose value is this whole number."))
        .flag(fl("booleanData", "bd", T::Bool, Value::Null, "Only components whose value is this on or off."))
        .flag(fl("minValue", "min", T::Float, Value::Null, "Only values of at least this."))
        .flag(fl("maxValue", "max", T::Float, Value::Null, "Only values of at most this."))
        .flag(fl("stringData", "sd", T::String, Value::Null, "Only text data of this value; blind data here holds numbers, so none match."))
        .flag(fl("binaryData", "bnd", T::String, Value::Null, "Only binary data of this value; blind data here holds numbers, so none match."))
        .undoable(false));
    {
        let mut cmd = Cmd::new(
            "polyColorBlindData",
            "Colour the components (or meshes) holding blind data, by -id and its attributes -n with -v values, in the colour set \
             \"blindData\". -m: 0 has the data, 1 equals -v, 2 between -mnv and -mxv, 3 bits set, 4 bits not set, 5 bits equal, \
             6 grayscale from -mnv to -mxv, 7 the data is the colour. Each rule repeats its flags; components two rules colour \
             differently take the clash colour. -q returns the components that match instead of colouring them.",
            poly_color_blind_data,
        )
        .positional("meshes (the selection, or every mesh, when none)");
        let fl1 = |n: &str, sh: &str, _t: T, doc: &str| fl(n, sh, T::Any, Value::Null, doc).multi(1);
        for (n, sh, t, doc) in [
            ("typeId", "id", T::Int, "The blind data type of this rule."),
            ("numIdTypes", "num", T::Int, "How many attributes of the type this rule reads."),
            ("attrName", "n", T::String, "An attribute's name; one for each of -num."),
            ("dataType", "dt", T::String, "An attribute's data type; one for each of -num."),
            ("value", "v", T::String, "An attribute's value to match; one for each of -num."),
            ("mode", "m", T::Int, "How this rule colours: 0 to 7."),
            ("colorRed", "cr", T::Float, "This rule's colour."),
            ("colorGreen", "cg", T::Float, "This rule's colour."),
            ("colorBlue", "cb", T::Float, "This rule's colour."),
            ("minValue", "mnv", T::Float, "Lowest value of the range or the grayscale."),
            ("maxValue", "mxv", T::Float, "Highest value of the range or the grayscale."),
            ("useMin", "umn", T::Bool, "Whether the range has a lowest value."),
            ("useMax", "umx", T::Bool, "Whether the range has a highest value."),
            ("minColorRed", "mnr", T::Float, "Grayscale: the colour at the lowest value."),
            ("minColorGreen", "mng", T::Float, "Grayscale: the colour at the lowest value."),
            ("minColorBlue", "mnb", T::Float, "Grayscale: the colour at the lowest value."),
            ("maxColorRed", "mxr", T::Float, "Grayscale: the colour at the highest value."),
            ("maxColorGreen", "mxg", T::Float, "Grayscale: the colour at the highest value."),
            ("maxColorBlue", "mxb", T::Float, "Grayscale: the colour at the highest value."),
            ("belowMinColorRed", "bmr", T::Float, "Grayscale: the colour below the lowest value."),
            ("belowMinColorGreen", "bmg", T::Float, "Grayscale: the colour below the lowest value."),
            ("belowMinColorBlue", "bmb", T::Float, "Grayscale: the colour below the lowest value."),
            ("aboveMaxColorRed", "amr", T::Float, "Grayscale: the colour above the highest value."),
            ("aboveMaxColorGreen", "amg", T::Float, "Grayscale: the colour above the highest value."),
            ("aboveMaxColorBlue", "amb", T::Float, "Grayscale: the colour above the highest value."),
        ] {
            cmd = cmd.flag(fl1(n, sh, t, doc));
        }
        cmd = cmd
            .flag(fl("noColorRed", "ncr", T::Float, json!(0.2), "Where no rule colours (0.2)."))
            .flag(fl("noColorGreen", "ncg", T::Float, json!(0.2), "Where no rule colours (0.2)."))
            .flag(fl("noColorBlue", "ncb", T::Float, json!(0.2), "Where no rule colours (0.2)."))
            .flag(fl("clashColorRed", "ccr", T::Float, Value::Null, "Where rules colour differently."))
            .flag(fl("clashColorGreen", "ccg", T::Float, Value::Null, "Where rules colour differently."))
            .flag(fl("clashColorBlue", "ccb", T::Float, Value::Null, "Where rules colour differently."))
            .flag(fl("enableFalseColor", "efc", T::Bool, Value::Null, "Off takes the false colours off every mesh."))
            .flag(fl("queryMode", "q", T::Bool, Value::Null, "Colour nothing: return the components that match."))
            .flag(fl("associationType", "at", T::String, json!("face"), "The domain the node paints: worked out from where the data is."))
            .flag(fl("longDataName", "ldn", T::Any, Value::Null, "The data's name, as -attrName.").multi(1))
            .flag(fl("shortDataName", "sdn", T::Any, Value::Null, "The data's short name, as -attrName.").multi(1))
            .flag(fl("blindColors", "", T::List, Value::Null, "The colour of each component, worked out from the rules."))
            .undoable(false);
        c.register(cmd);
    }
    c.register(Cmd::new("polyCheck", "Check a mesh's insides: returns how many problems, each logged; -of writes them to a file.", poly_check)
        .positional("meshes")
        .flag(fl("openFile", "of", T::String, Value::Null, "Write the problems here."))
        .flag(fl("edge", "e", T::Bool, Value::Null, "Accepted: every check runs."))
        .flag(fl("face", "f", T::Bool, Value::Null, "Accepted: every check runs."))
        .flag(fl("faceOffset", "fo", T::Bool, Value::Null, "Accepted: every check runs."))
        .undoable(false));
    c.register(Cmd::new("polyCompare", "Compare two meshes: 0 when alike, else the bits of what differs: 1 vertices, 2 edges, 4 faces, 8 UV sets, 16 UV indices, 32 colour sets, 64 colour values.", poly_compare)
        .positional("two meshes")
        .flag(fl("vertices", "v", T::Bool, Value::Null, "Compare vertices."))
        .flag(fl("edges", "e", T::Bool, Value::Null, "Compare edges."))
        .flag(fl("faceDesc", "fd", T::Bool, Value::Null, "Compare faces."))
        .flag(fl("uvSets", "uv", T::Bool, Value::Null, "Compare UVs."))
        .flag(fl("uvSetIndices", "iuv", T::Bool, Value::Null, "Compare how UVs are shared."))
        .flag(fl("colorSets", "c", T::Bool, Value::Null, "Compare colour sets."))
        .flag(fl("colorSetIndices", "ic", T::Bool, Value::Null, "Compare colour values."))
        .flag(fl("userNormals", "un", T::Bool, Value::Null, "Accepted for existing scripts."))
        .undoable(false));
    c.register(Cmd::new("polyOutput", "A mesh's description as text: -v, -ed, -f, -fn; -a all, the default; -of a file.", poly_output)
        .positional("meshes")
        .flag(fl("allValues", "a", T::Bool, Value::Null, "Everything."))
        .flag(fl("vert", "v", T::Bool, Value::Null, "Vertices."))
        .flag(fl("edge", "ed", T::Bool, Value::Null, "Edges."))
        .flag(fl("face", "f", T::Bool, Value::Null, "Faces."))
        .flag(fl("faceNorm", "fn", T::Bool, Value::Null, "Face normals."))
        .flag(fl("vertNorm", "vn", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("triangle", "t", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("uvValue", "uv", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("color", "c", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("group", "g", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("outputFile", "of", T::String, Value::Null, "Write here."))
        .undoable(false));
    c.register(Cmd::new("moveVertexAlongDirection", "Move vertices along their normal (-n), tangents (-u, -v), or -d with -m. One value per vertex, the last repeating.", move_vertex_along)
        .positional("vertices (the selection when none)")
        .flag(fl("normalDirection", "n", T::Any, Value::Null, "Along the normal.").multi(1))
        .flag(fl("uDirection", "u", T::Any, Value::Null, "Along the first tangent.").multi(1))
        .flag(fl("vDirection", "v", T::Any, Value::Null, "Along the second tangent.").multi(1))
        .flag(fl("direction", "d", T::Any, Value::Null, "A direction.").multi(3))
        .flag(fl("magnitude", "m", T::Any, Value::Null, "How far along it.").multi(1))
        .flag(fl("uvNormalDirection", "uvn", T::Any, Value::Null, "u, v and normal at once.").multi(3)));
    c.register(query_flags(Cmd::new("symmetricModelling", "Symmetry for component edits: -e -s on, -ax x|y|z, -ab world|object|topo, -ts on from the selected seam edge. On the selected meshes, or all. -q reads each.", symmetric_modelling))
        .flag(fl("symmetry", "s", T::Any, Value::Null, "On or off."))
        .flag(fl("axis", "ax", T::Any, Value::Null, "x, y or z."))
        .flag(fl("about", "a", T::Any, Value::Null, "world, object or topo. All mirror in the object's axes here; topo pairs by topology."))
        .flag(fl("topoSymmetry", "ts", T::Any, Value::Null, "Pair by topology from the selected seam edge."))
        .flag(fl("worldSpace", "ws", T::Bool, Value::Null, "About world."))
        .flag(fl("tolerance", "t", T::Any, Value::Null, "How close a pair must be."))
        .flag(fl("seamFalloffCurve", "sf", T::String, Value::Null, "The seam's falloff curve, how strongly the seam holds across its tolerance: three numbers per point, the strength, the distance (0 to 1) and the interpolation (0 none, 1 linear, 2 smooth, 3 spline), comma separated."))
        .flag(fl("reset", "r", T::Bool, Value::Null, "Back to the defaults."))
        .flag(fl("allowPartial", "ap", T::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(fl("preserveSeam", "ps", T::Int, Value::Null, "1 keeps points on the plane there; 0 lets them leave it."))
        .flag(fl("seamTolerance", "st", T::Float, Value::Null, "Accepted for existing scripts."))
        .undoable(false));
    c.register(Cmd::new("polyDuplicateAndConnect", "Duplicate a mesh with its inMesh fed by the original's outMesh, so edits to the first show on the second. Returns the new objects.", |s, a| {
        let names = objects(s, a);
        let mut out = Vec::new();
        s.graph.open_chunk("Duplicate and Connect");
        let r = (|| -> CmdResult<()> {
            for n in &names {
                let made = s.run("duplicate", json!({"args": [n]}))?;
                let Some(new_name) = made.get(0).and_then(Value::as_str).map(str::to_string) else { continue };
                let g = &mut s.graph;
                let (Some(src), Some(dst)) = (g.find(n)?, g.find(&new_name)?) else { continue };
                let (Some(ms), Some(md)) = (components::as_mesh(g, src), components::as_mesh(g, dst)) else { fail!("polyDuplicateAndConnect: {n} is not a mesh") };
                crate::instancing::connect_instance(g, ms, md)?;
                out.push(json!(g.path(dst)));
            }
            Ok(())
        })();
        s.graph.close_chunk();
        r?;
        Ok(Value::Array(out))
    })
    .positional("meshes")
    .flag(fl("removeOriginalFromShaders", "ros", T::Bool, Value::Null, "Accepted for existing scripts."))
    .flag(fl("renameChildren", "rc", T::Bool, Value::Null, "Accepted for existing scripts.")));
    // Under their other names.
    for (name, from, doc) in [("polySmartBevel", "polyBevel3", "Bevel: polyBevel3 under its other name."), ("polyMoveFacetUV", "polyMoveUV", "Move UVs of faces: polyMoveUV under its other name.")] {
        if let Some(mut def) = c.find(from).cloned() {
            def.name = name.to_string();
            def.doc = doc.to_string();
            c.register(def);
        }
    }
}
