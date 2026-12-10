//! The native queries the Python API (aztek.api.OpenAztek) is built on: nodes by id, plug descriptions, matrices, bulk
//! mesh data, ray hits and closest points. Everything else it does goes through the commands.

use aztek_geo::normals::{corner_normals, corner_tangents, point_normals, CornerNormalOptions, NormalWeight};
use aztek_geo::{Index, Mesh, INVALID};
use aztek_scene::graph::Graph;
use aztek_scene::mesh_nodes::MeshNode;
use aztek_scene::node_bounds::object_bounds;
use aztek_scene::plug::{flags, AttrDef, MeshPtr, NodeId, PlugRef, PlugType, NO_NODE};
use aztek_scene::scripted::value_to_json;
use aztek_scene::transform::{DagNode, Transform};
use aztek_scene::{components, curves, skin};
use glam::{DMat4, DVec3};
use serde_json::{json, Value};

use crate::core::Core;

fn type_name(t: PlugType) -> &'static str {
    match t {
        PlugType::Bool => "bool",
        PlugType::Int => "int",
        PlugType::Float => "float",
        PlugType::Vec3 => "vec3",
        PlugType::Matrix => "matrix",
        PlugType::String => "string",
        PlugType::Enum => "enum",
        PlugType::Mesh => "mesh",
        PlugType::Data => "data",
    }
}

fn describe_attr(a: &AttrDef) -> Value {
    let on = |f: u32| a.flags & f != 0;
    json!({
        "long": a.name,
        "short": a.short_name,
        "type": type_name(a.ty),
        "array": a.is_array(),
        "input": on(flags::INPUT),
        "output": on(flags::OUTPUT),
        "keyable": on(flags::KEYABLE),
        "storable": on(flags::STORABLE),
        "hidden": on(flags::HIDDEN),
        "channelBox": on(flags::CHANNEL_BOX),
        "user": on(flags::USER),
        "color": on(flags::COLOR),
        "children": if a.ty == PlugType::Vec3 { a.child_names.to_vec() } else { Vec::new() },
        "childShort": if a.ty == PlugType::Vec3 { a.child_short.to_vec() } else { Vec::new() },
        "enum": a.enum_names,
        "min": a.min_value,
        "max": a.max_value,
        "softMin": a.soft_min,
        "softMax": a.soft_max,
        "nice": a.nice_name,
        "default": value_to_json(&a.default_value),
        "extension": on(flags::EXTENSION),
        // A typed attribute's array data: doubleArray, Int32Array, stringArray, pointArray, vectorArray or floatArray.
        "arrayData": aztek_scene::array_data::of(&a.default_value).map(|d| d.kind.clone()),
    })
}

fn id_of(a: &Value) -> Result<NodeId, String> {
    a.get("id").and_then(Value::as_u64).ok_or_else(|| "(kInvalidParameter): Object is incompatible with this method".to_string())
}

fn text_of<'a>(a: &'a Value, k: &str) -> Result<&'a str, String> {
    a.get(k).and_then(Value::as_str).ok_or_else(|| format!("(kInvalidParameter): {k} expected"))
}

fn vec_of(a: &Value, k: &str) -> DVec3 {
    let n = |i: usize| a.get(k).and_then(|v| v.get(i)).and_then(Value::as_f64).unwrap_or(0.0);
    DVec3::new(n(0), n(1), n(2))
}

fn matrix_of(g: &Graph, id: NodeId, attr: usize) -> Vec<f64> {
    g.node(id).map_or(DMat4::IDENTITY, |n| n.matrix(attr)).to_cols_array().to_vec()
}

fn out_mesh(g: &mut Graph, id: NodeId) -> Result<(NodeId, Option<MeshPtr>), String> {
    let shape = components::as_mesh(g, id).ok_or("(kInvalidParameter): Object is incompatible with this method")?;
    g.evaluate();
    let m = g.node(shape).and_then(|n| n.data().mesh(MeshNode::OUT_MESH).cloned());
    Ok((shape, m))
}

/// The faces' triangles as a fan: (face, triangle in face, three points).
fn triangles(m: &Mesh, mut f: impl FnMut(i64, i64, [DVec3; 3])) {
    let mut face = 0;
    for id in 0..m.face_capacity() {
        if !m.face_valid(id) {
            continue;
        }
        let pts = m.face_points(id);
        for t in 1..pts.len().saturating_sub(1) {
            f(face, t as i64 - 1, [m.position(pts[0]), m.position(pts[t]), m.position(pts[t + 1])]);
        }
        face += 1;
    }
}

/// Every ray hit: [t, face, triangle, barycentric 1, barycentric 2].
fn ray_hits(m: &Mesh, origin: DVec3, dir: DVec3, both: bool, max: f64) -> Vec<[f64; 5]> {
    let mut hits = Vec::new();
    triangles(m, |face, tri, [a, b, c]| {
        let (e1, e2) = (b - a, c - a);
        let p = dir.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-14 {
            return;
        }
        let s = origin - a;
        let u = s.dot(p) / det;
        if !(-1e-9..=1.0 + 1e-9).contains(&u) {
            return;
        }
        let q = s.cross(e1);
        let v = dir.dot(q) / det;
        if v < -1e-9 || u + v > 1.0 + 1e-9 {
            return;
        }
        let t = e2.dot(q) / det;
        if t.abs() > max || (!both && t < 0.0) {
            return;
        }
        hits.push([t, face as f64, tri as f64, u, v]);
    });
    hits.sort_by(|a, b| a[0].abs().total_cmp(&b[0].abs()));
    // Through the diagonal of a face, both its triangles answer: one hit.
    hits.dedup_by(|a, b| a[1] == b[1] && (a[0] - b[0]).abs() < 1e-9);
    hits
}

fn closest_on_triangle(p: DVec3, [a, b, c]: [DVec3; 3]) -> DVec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// A JSON query from Python.
/// One UV set's arrays: each corner's UV id and each UV's u and v, for a set that isn't the current one too.
pub fn uv_set_arrays(core: &mut Core, id: NodeId, set: &str) -> Result<(Vec<i64>, Vec<f64>), String> {
    let (_, m) = out_mesh(&mut core.s.graph, id)?;
    let Some(m) = m else { return Ok((Vec::new(), Vec::new())) };
    let mut copy = (*m).clone();
    if !aztek_scene::uv_sets::set_current(&mut copy, set) {
        return Err(format!("(kInvalidParameter): No UV set named {set}"));
    }
    let a = arrays_of(&copy);
    Ok((a.corner_maps, a.map_uvs))
}

pub fn out_mesh_of(core: &mut Core, id: NodeId) -> Result<Option<MeshPtr>, String> {
    out_mesh(&mut core.s.graph, id).map(|x| x.1)
}

/// The queries that only read the scene: also what a plug-in's compute may ask, with the scene as it computes.
pub fn read_query(g: &Graph, op: &str, a: &Value) -> Option<Result<Value, String>> {
    let r = || -> Result<Value, String> {
        Ok(match op {
            "node.find" => json!(g.find(text_of(a, "name")?).map_err(|e| e.to_string())?),
            // A node being removed is there while its messages are sent, as the reference's MObject is.
            "node.exists" => {
                let id = id_of(a)?;
                json!(g.node(id).is_some() || crate::native_plugin::messages::departed_info(id).is_some())
            }
            "node.all" => json!(g.nodes()),
            "node.roots" => json!(g.roots()),
            "node.info" => {
                let id = id_of(a)?;
                let Some(n) = g.node(id) else { return Ok(crate::native_plugin::messages::departed_info(id).unwrap_or(Value::Null)) };
                let mut chain = Vec::new();
                let mut t = Some(n.ty());
                while let Some(ty) = t {
                    chain.push(ty.name.clone());
                    t = ty.base.as_deref();
                }
                let dag = n.ty().dag;
                json!({
                    "id": id,
                    "name": n.name(),
                    "type": n.ty().name,
                    "chain": chain,
                    "dag": dag,
                    "owner": n.ty().owner,
                    "path": g.path(id),
                    "full": if dag { g.full_path(id) } else { n.name().to_string() },
                    "parent": g.parent(id),
                    "children": g.children(id),
                    "intermediate": dag && n.bool(DagNode::INTERMEDIATE_OBJECT),
                    "locked": n.is_locked(),
                    "referenced": n.reference_id() != 0,
                })
            }
            "node.attrs" => {
                let n = g.node(id_of(a)?).ok_or("(kInvalidParameter): Object does not exist")?;
                Value::Array(n.ty().attrs.iter().map(describe_attr).collect())
            }
            "node.typeAttrs" => {
                // A type's attributes without making a node: what MNodeClass reads.
                let name = text_of(a, "type")?;
                let t = aztek_scene::node::types::find(name).ok_or_else(|| format!("(kInvalidParameter): unknown node type '{name}'"))?;
                let mut chain = Vec::new();
                let mut at = Some(t.clone());
                while let Some(ty) = at {
                    chain.push(ty.name.clone());
                    at = ty.base.clone();
                }
                let mut attrs = t.attrs.iter().map(describe_attr).collect::<Vec<_>>();
                attrs.extend(g.extensions.iter().filter(|(ty, _)| chain.contains(ty)).map(|(_, d)| describe_attr(d)));
                json!({"owner": t.owner, "attrs": attrs})
            }
            "node.connections" => {
                let id = id_of(a)?;
                // The graph lists them destination first; here it's source, destination.
                let pairs: Vec<(PlugRef, PlugRef)> = g.connections().into_iter().filter(|(d, s)| s.node == id || d.node == id).collect();
                Value::Array(pairs.iter().map(|(d, s)| json!([g.plug_name(s), g.plug_name(d)])).collect())
            }
            "plug.info" => {
                let p = g.plug(text_of(a, "name")?).map_err(|e| e.to_string())?;
                let attr = g.attr(&p);
                let mut d = describe_attr(attr);
                let o = d.as_object_mut().unwrap();
                o.insert("node".into(), json!(p.node));
                o.insert("component".into(), json!(p.component));
                o.insert("element".into(), json!(p.element));
                o.insert("name".into(), json!(g.plug_name(&p)));
                o.insert("locked".into(), json!(g.is_locked(&p)));
                d
            }
            "plug.connections" => {
                let p = g.plug(text_of(a, "name")?).map_err(|e| e.to_string())?;
                let source = g.source(&p).map(|s| g.plug_name(&s));
                let dests: Vec<String> = g.destinations(&p).iter().map(|d| g.plug_name(d)).collect();
                json!({"source": source, "dests": dests})
            }
            "plug.elements" => {
                let p = g.plug(text_of(a, "name")?).map_err(|e| e.to_string())?;
                json!(g.existing_elements(&p))
            }
            "plug.default" => {
                let p = g.plug(text_of(a, "name")?).map_err(|e| e.to_string())?;
                let value = g.peek(&p).ok_or_else(|| "(kInvalidParameter): no such plug".to_string())?;
                let stored = g.attr(&p).stored_default().clone();
                let default = if p.component >= 0 {
                    aztek_scene::plug::PlugValue::Float(stored.as_vec3()[p.component as usize])
                } else {
                    stored
                };
                json!(value == default)
            }
            "dag.matrices" => {
                let id = id_of(a)?;
                let n = g.node(id).ok_or("(kInvalidParameter): Object does not exist")?;
                if !n.ty().dag {
                    return Err("(kInvalidParameter): Object is incompatible with this method".into());
                }
                let is_xform = n.ty().is_a("transform");
                json!({
                    "world": matrix_of(g, id, DagNode::WORLD_MATRIX),
                    "parent": matrix_of(g, id, DagNode::PARENT_MATRIX),
                    "local": if is_xform { matrix_of(g, id, Transform::MATRIX) } else { DMat4::IDENTITY.to_cols_array().to_vec() },
                })
            }
            _ => unreachable!(),
        })
    };
    const READS: &[&str] = &["node.find", "node.exists", "node.all", "node.roots", "node.info", "node.attrs", "node.typeAttrs", "node.connections", "plug.info", "plug.connections", "plug.elements", "plug.default", "dag.matrices"];
    READS.contains(&op).then(r)
}

/// Reads a node's compute may make: what a solver asks of the DAG while the graph is mid-evaluation. The two reads
/// that evaluate the graph are left out, since that would re-enter the compute that is already running.
pub fn compute_read(op: &str) -> bool {
    matches!(
        op,
        "node.find" | "node.exists" | "node.all" | "node.roots" | "node.info" | "node.attrs"
            | "node.typeAttrs" | "node.connections" | "plug.info" | "plug.connections" | "plug.elements"
            | "dag.matrices"
    )
}

/// A read a compute makes: the same answers as `query`, without evaluating the graph it is already inside.
pub fn compute_query(core: &mut Core, op: &str, a: &Value) -> Result<Value, String> {
    if let Some(r) = read_query(&mut core.s.graph, op, a) {
        return r;
    }
    Err(format!("(kFailure): {op} is not a compute read"))
}

pub fn query(core: &mut Core, op: &str, a: &Value) -> Result<Value, String> {
    let g = &mut core.s.graph;
    if op == "dag.matrices" {
        g.evaluate();
    }
    if op == "plug.default" && a.get("evaluate").and_then(Value::as_bool).unwrap_or(true) {
        g.evaluate();
    }
    if let Some(r) = read_query(g, op, a) {
        return r;
    }
    match op {
        "message.watch" => return crate::native_plugin::messages::watch(&mut core.s, a),
        "message.pywatch" => return crate::native_plugin::messages::watch_python(&mut core.s, a),
        "message.unwatch" => {
            crate::native_plugin::messages::unwatch(a.get("callback").and_then(Value::as_i64).unwrap_or(0));
            return Ok(Value::Null);
        }
        "message.nodeCallbacks" => return Ok(crate::native_plugin::messages::node_callbacks(id_of(a)?)),
        "message.reply" => {
            crate::native_plugin::messages::reply(a);
            return Ok(Value::Null);
        }
        _ => {}
    }
    let g = &mut core.s.graph;
    Ok(match op {
        "plug.setFlag" => {
            let p = g.plug(text_of(a, "name")?).map_err(|e| e.to_string())?;
            let bit = if text_of(a, "flag")? == "keyable" { flags::KEYABLE } else { flags::CHANNEL_BOX };
            let mut def = g.attr(&p).clone();
            if a.get("on").and_then(Value::as_bool).unwrap_or(false) {
                def.flags |= bit;
            } else {
                def.flags &= !bit;
            }
            g.edit_attr(&p, def).map_err(|e| e.to_string())?;
            Value::Null
        }
        "node.setLocked" => {
            g.set_node_locked(id_of(a)?, a.get("locked").and_then(Value::as_bool).unwrap_or(false));
            Value::Null
        }
        "attr.rename" => {
            // MDGModifier::renameAttribute gives both names at once, so one edit carries the pair.
            let id = id_of(a)?;
            let old = text_of(a, "attr")?;
            let short = text_of(a, "short")?;
            let long = text_of(a, "long")?;
            let p = g.plug(&format!("{}.{}", g.path(id), old)).map_err(|e| e.to_string())?;
            let mut def = g.attr(&p).clone();
            let leaf = |name: &str, new: &str| name.rsplit_once('.').map_or_else(|| new.to_string(), |(head, _)| format!("{head}.{new}"));
            def.name = leaf(&def.name, long);
            def.short_name = leaf(&def.short_name, short);
            if def.ty == PlugType::Vec3 {
                for (c, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                    def.child_names[c] = format!("{long}{axis}");
                    def.child_short[c] = format!("{short}{}", axis.to_lowercase());
                }
            }
            let at = PlugRef { component: -1, element: -1, ..p };
            g.edit_attr(&at, def).map_err(|e| e.to_string())?;
            Value::Null
        }
        "dag.bounds" => {
            g.evaluate();
            let b = object_bounds(g, id_of(a)?);
            if b.valid() {
                json!([b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z])
            } else {
                Value::Null
            }
        }
        "dag.colors" => {
            // The colours the viewport would draw this node in: dormant, active and the highlight, as 0 to 1 RGBA.
            let id = id_of(a)?;
            fn rgba(c: [u8; 4]) -> Value {
                json!([c[0] as f64 / 255.0, c[1] as f64 / 255.0, c[2] as f64 / 255.0, c[3] as f64 / 255.0])
            }
            let kind = match crate::viewport::type_category(g, id) {
                "polymesh" => "polymesh",
                "curve" => "nurbsCurve",
                "surface" => "nurbsSurface",
                "joint" => "joint",
                "locator" => "locator",
                "light" => "light",
                "camera" => "camera",
                "deformer" => "cluster",
                "ikHandle" => "ikHandle",
                _ => "background",
            };
            let dormant_index = aztek_scene::draw_style::display_index(kind, false).unwrap_or(0);
            let dormant = aztek_scene::draw_style::dormant_color(kind, aztek_scene::draw_style::palette_bytes(dormant_index));
            let active = match aztek_scene::draw_style::display_rgb(kind) {
                Some(c) => {
                    let b = |x: f64| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    [b(c[0]), b(c[1]), b(c[2]), 255]
                }
                None => {
                    let index = aztek_scene::draw_style::display_index(kind, true).unwrap_or(dormant_index);
                    aztek_scene::draw_style::palette_bytes(index)
                }
            };
            let sel = g.selection().to_vec();
            let state = aztek_scene::draw_style::select_state(g, id, &sel);
            let hilite = aztek_scene::draw_style::selected_color(g, id, &sel).unwrap_or_else(aztek_scene::draw_style::lead_color);
            json!({
                "dormant": rgba(dormant),
                "active": rgba(active),
                "hilite": rgba(hilite),
                "usingHilite": state != aztek_scene::draw_style::SelectState::None,
            })
        }
        "dag.override" => {
            let id = id_of(a)?;
            let o = aztek_scene::draw_style::override_on(g, id)
                .ok_or("(kInvalidParameter): Object is incompatible with this method")?;
            let has_color = o.enabled && (o.use_rgb || o.color > 0);
            let color = if !has_color {
                [0u8, 0, 0, 255]
            } else if o.use_rgb {
                let b = |x: f64| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                [b(o.rgb.x), b(o.rgb.y), b(o.rgb.z), 255]
            } else {
                aztek_scene::draw_style::palette_bytes(o.color)
            };
            json!({
                "enabled": o.enabled,
                "displayType": o.display_type,
                "hasColor": has_color,
                "color": [color[0] as f64 / 255.0, color[1] as f64 / 255.0, color[2] as f64 / 255.0, color[3] as f64 / 255.0],
            })
        }
        "dag.sets" => {
            // The sets a DAG node's instance belongs to, and its components in each: a null kind means the whole node.
            let id = id_of(a)?;
            let instance = a.get("instance").and_then(Value::as_u64).unwrap_or(0);
            if instance != 0 {
                return Err("(kFailure): Object is not instanced".into());
            }
            let renderable = a.get("renderable").and_then(Value::as_bool).unwrap_or(false);
            let mut out = Vec::new();
            for set in aztek_scene::object_sets::sets_of(g, id) {
                let Some(sn) = g.node(set) else { continue };
                if renderable
                    && !(sn.ty().is_a(aztek_scene::shading::SG_TYPE)
                        || sn.ty().attr_index("renderableOnlySet").is_some_and(|i| sn.bool(i)))
                {
                    continue;
                }
                let mine: Vec<_> = aztek_scene::object_sets::members(g, set).into_iter().filter(|m| m.node == id).collect();
                if mine.is_empty() {
                    continue;
                }
                if mine.iter().any(|m| m.kind == components::ComponentMode::Object) {
                    out.push(json!({"set": set, "kind": Value::Null, "ids": []}));
                    continue;
                }
                let kind = mine[0].kind;
                let mut ids: Vec<i64> = mine
                    .iter()
                    .filter(|m| m.kind == kind)
                    .flat_map(|m| m.ids.iter().map(|&i| i as i64))
                    .collect();
                ids.sort_unstable();
                ids.dedup();
                let name = match kind {
                    components::ComponentMode::Vertex => "vertex",
                    components::ComponentMode::Edge => "edge",
                    components::ComponentMode::Face => "face",
                    components::ComponentMode::VertexFace => "vtxFace",
                    components::ComponentMode::Uv => "uv",
                    components::ComponentMode::Object => continue,
                };
                out.push(json!({"set": set, "kind": name, "ids": ids}));
            }
            json!(out)
        }
        "mesh.hits" => {
            let (_, m) = out_mesh(g, id_of(a)?)?;
            let Some(m) = m else { return Ok(json!([])) };
            let max = a.get("max").and_then(Value::as_f64).unwrap_or(f64::MAX);
            let both = a.get("both").and_then(Value::as_bool).unwrap_or(false);
            json!(ray_hits(&m, vec_of(a, "origin"), vec_of(a, "dir"), both, max))
        }
        "mesh.closest" => {
            let (_, m) = out_mesh(g, id_of(a)?)?;
            let Some(m) = m else { return Ok(Value::Null) };
            let p = vec_of(a, "point");
            let mut best = (f64::MAX, DVec3::ZERO, -1);
            triangles(&m, |face, _, tri| {
                let q = closest_on_triangle(p, tri);
                let d = q.distance_squared(p);
                if d < best.0 {
                    best = (d, q, face);
                }
            });
            if best.2 < 0 {
                return Ok(Value::Null);
            }
            json!([best.1.x, best.1.y, best.1.z, best.2])
        }
        "mesh.colors" => {
            // A colour set's per-corner values in face order, plus the set names and the current one.
            let id = id_of(a)?;
            let (_, m) = out_mesh(g, id)?;
            let Some(m) = m else { return Ok(json!({"sets": [], "current": "", "set": "", "values": []})) };
            let sets = aztek_geo::colors::sets(&m);
            let current = aztek_geo::colors::current(&m);
            let asked = a.get("set").and_then(Value::as_str).unwrap_or("");
            let set = if asked.is_empty() { current.clone() } else { asked.to_string() };
            let values = aztek_geo::colors::values(&m, &set);
            let mut flat = Vec::new();
            if !values.is_empty() {
                for f in 0..m.face_capacity() {
                    if !m.face_valid(f) {
                        continue;
                    }
                    for c in m.face_corners(f) {
                        let v = values.get(c as usize).copied().unwrap_or([0.0; 4]);
                        flat.extend([v[0] as f64, v[1] as f64, v[2] as f64, v[3] as f64]);
                    }
                }
            }
            json!({
                "sets": sets,
                "current": current,
                "set": if values.is_empty() { String::new() } else { set },
                "values": flat,
            })
        }
        "mesh.edge_state" => {
            // The edge attributes the API reads back: hard (not smooth) edges and crease values.
            let id = id_of(a)?;
            let (_, m) = out_mesh(g, id)?;
            let Some(m) = m else { return Ok(json!({"hard": [], "crease": []})) };
            let attrs = m.edge_attrs();
            let hard: Vec<usize> = if attrs.has(aztek_geo::names::HARD) {
                attrs.get::<bool>(aztek_geo::names::HARD).iter().enumerate().filter(|(_, v)| **v).map(|(i, _)| i).collect()
            } else {
                Vec::new()
            };
            let crease: Vec<Value> = if attrs.has(aztek_geo::names::CREASE) {
                attrs.get::<f32>(aztek_geo::names::CREASE).iter().enumerate().filter(|(_, v)| **v != 0.0).map(|(i, v)| json!([i, *v as f64])).collect()
            } else {
                Vec::new()
            };
            json!({"hard": hard, "crease": crease})
        }
        "mesh.tangents" => {
            // MikkTSpace tangents for one UV set, per corner in face order (xyz and the bitangent sign).
            let id = id_of(a)?;
            let (_, m) = out_mesh(g, id)?;
            let Some(m) = m else { return Ok(json!({"uvSet": "", "tangents": []})) };
            let asked = a.get("set").and_then(Value::as_str).unwrap_or("");
            let set = if asked.is_empty() { aztek_scene::uv_sets::current(&m) } else { asked.to_string() };
            let Some(layer) = aztek_scene::uv_sets::layer(&m, &set) else {
                return Err(format!("(kInvalidParameter): No UV set named {set}"));
            };
            let normals = corner_normals(&m, &CornerNormalOptions::default());
            let tris = aztek_geo::triangulate::triangulate(&m, &Default::default());
            let t = corner_tangents(&m, &tris, &normals, &layer, true);
            let mut flat = Vec::new();
            if !t.is_empty() {
                for f in 0..m.face_capacity() {
                    if !m.face_valid(f) {
                        continue;
                    }
                    for c in m.face_corners(f) {
                        let v = t[c as usize];
                        flat.extend([v[0] as f64, v[1] as f64, v[2] as f64, v[3] as f64]);
                    }
                }
            }
            json!({"uvSet": set, "tangents": flat})
        }
        "curve.data" => {
            let id = id_of(a)?;
            let shape = curves::as_curve(g, id).ok_or("(kInvalidParameter): Object is incompatible with this method")?;
            let Some(c) = curves::local_curve(g, shape) else { return Err("(kFailure): no curve data".into()) };
            let (lo, hi) = c.domain();
            json!({
                "shape": shape,
                "degree": c.degree,
                "form": c.form.index(),
                "spans": c.spans(),
                "cvs": c.cvs.iter().flat_map(|p| [p.x, p.y, p.z]).collect::<Vec<f64>>(),
                "knots": c.knots,
                "domain": [lo, hi],
                "length": c.length(),
            })
        }
        "curve.eval" => {
            let id = id_of(a)?;
            let shape = curves::as_curve(g, id).ok_or("(kInvalidParameter): Object is incompatible with this method")?;
            let Some(c) = curves::local_curve(g, shape) else { return Err("(kFailure): no curve data".into()) };
            let u = a.get("param").and_then(Value::as_f64).unwrap_or(0.0);
            let v3 = |p: DVec3| json!([p.x, p.y, p.z]);
            match text_of(a, "what")? {
                "point" => v3(c.eval(u)),
                "tangent" => v3(c.tangent(u)),
                "closest" => {
                    let t = c.closest_param(vec_of(a, "point"));
                    json!({"param": t, "point": v3(c.eval(t))})
                }
                "paramAtLength" => {
                    let total = c.length();
                    let want = a.get("length").and_then(Value::as_f64).unwrap_or(0.0);
                    json!(c.param_at_fraction(if total > 0.0 { want / total } else { 0.0 }))
                }
                other => return Err(format!("(kInvalidParameter): {other}")),
            }
        }
        "surface.data" => {
            let id = id_of(a)?;
            let shape = aztek_scene::surfaces::as_surface(g, id).ok_or("(kInvalidParameter): Object is incompatible with this method")?;
            let Some(sf) = aztek_scene::surfaces::local_surface(g, shape) else { return Err("(kFailure): no surface data".into()) };
            let ((u0, u1), (v0, v1)) = (sf.domain_u(), sf.domain_v());
            json!({
                "shape": shape,
                "degreeU": sf.degree_u,
                "degreeV": sf.degree_v,
                "formU": sf.form_u.index(),
                "formV": sf.form_v.index(),
                "numU": sf.nu,
                "numV": sf.nv,
                "spansU": sf.spans_u(),
                "spansV": sf.spans_v(),
                // u-major: all of v for the first u, then the next.
                "cvs": (0..sf.nu).flat_map(|u| (0..sf.nv).map(move |v| (u, v))).flat_map(|(u, v)| { let p = sf.cv(u, v); [p.x, p.y, p.z] }).collect::<Vec<f64>>(),
                "knotsU": sf.knots_u,
                "knotsV": sf.knots_v,
                "domain": [u0, u1, v0, v1],
                "trimmed": !sf.trim.is_empty(),
            })
        }
        "surface.eval" => {
            let id = id_of(a)?;
            let shape = aztek_scene::surfaces::as_surface(g, id).ok_or("(kInvalidParameter): Object is incompatible with this method")?;
            let Some(sf) = aztek_scene::surfaces::local_surface(g, shape) else { return Err("(kFailure): no surface data".into()) };
            let (u, v) = (a.get("u").and_then(Value::as_f64).unwrap_or(0.0), a.get("v").and_then(Value::as_f64).unwrap_or(0.0));
            let v3 = |p: DVec3| json!([p.x, p.y, p.z]);
            match text_of(a, "what")? {
                "point" => v3(sf.eval(u, v)),
                "normal" => v3(sf.normal(u, v)),
                "derivatives" => {
                    let (p, du, dv) = sf.eval_ders(u, v);
                    json!({"point": v3(p), "du": v3(du), "dv": v3(dv)})
                }
                "closest" => {
                    let (cu, cv) = sf.closest_point(vec_of(a, "point"));
                    json!({"u": cu, "v": cv, "point": v3(sf.eval(cu, cv))})
                }
                "area" => {
                    let m = sf.tessellate(8, 8);
                    let mut area = 0.0;
                    triangles(&m, |_, _, [p, q, r]| area += (q - p).cross(r - p).length() * 0.5);
                    json!(area)
                }
                other => return Err(format!("(kInvalidParameter): {other}")),
            }
        }
        "anim.curves" => {
            // The curves animating a node, each with the plug it drives: [[plug, curve], ...].
            let pairs = aztek_scene::anim::curves_on(g, id_of(a)?);
            Value::Array(pairs.iter().map(|(p, c)| json!([g.plug_name(p), c])).collect())
        }
        "anim.keys" => aztek_scene::plug::Data::to_json(&aztek_scene::anim::keys_of(g, id_of(a)?)),
        "anim.setKeys" => {
            // MAnimCurveChange putting a curve's keys back as they were.
            let keys = aztek_scene::anim::Keys::from_json(a.get("keys").unwrap_or(&Value::Null));
            aztek_scene::anim::set_keys(g, id_of(a)?, keys).map_err(|e| e.to_string())?;
            Value::Null
        }
        "anim.eval" => {
            use aztek_scene::anim::{keys_of, Infinity};
            let t = a.get("frame").and_then(Value::as_f64).unwrap_or(0.0);
            json!(keys_of(g, id_of(a)?).eval(t, Infinity::Constant, Infinity::Constant))
        }
        "skin.data" => {
            let id = id_of(a)?;
            let inf: Vec<Value> = skin::influences(g, id).iter().map(|(i, j)| json!([i, j])).collect();
            let weights: Vec<Value> = skin::bind_of(g, id).map(|b| b.weights.iter().map(|w| json!(w.iter().flat_map(|&(i, x)| [i as f64, x]).collect::<Vec<f64>>())).collect()).unwrap_or_default();
            json!({"influences": inf, "weights": weights, "geometry": skin::skin_geometry(g, id).unwrap_or(NO_NODE)})
        }
        other => return Err(format!("(kInvalidParameter): unknown query {other}")),
    })
}

/// A mesh as flat lists, compact indices, everything by face in order.
#[derive(Default)]
pub struct MeshArrays {
    pub shape: NodeId,
    pub points: Vec<f64>,
    pub counts: Vec<i64>,
    pub connects: Vec<i64>,
    /// Per corner: the edge from its point to the next.
    pub corner_edges: Vec<i64>,
    /// Two points per edge.
    pub edges: Vec<i64>,
    pub corner_normals: Vec<f64>,
    pub point_normals: Vec<f64>,
    pub has_uvs: bool,
    /// Per corner: its UV (map) id.
    pub corner_maps: Vec<i64>,
    /// u, v per map.
    pub map_uvs: Vec<f64>,
    /// The ids components use, when they differ from the compact indices (the mesh has holes); empty otherwise.
    pub point_ids: Vec<i64>,
    pub edge_ids: Vec<i64>,
    pub face_ids: Vec<i64>,
}

pub fn mesh_arrays(core: &mut Core, id: NodeId) -> Result<MeshArrays, String> {
    let (shape, m) = out_mesh(&mut core.s.graph, id)?;
    let Some(m) = m else { return Ok(MeshArrays { shape, ..Default::default() }) };
    Ok(MeshArrays { shape, ..arrays_of(&m) })
}

/// The arrays of a mesh that needn't be in the scene.
pub fn arrays_of(m: &Mesh) -> MeshArrays {
    let mut o = MeshArrays::default();
    let mut point_at = vec![INVALID; m.point_capacity() as usize];
    let mut next: Index = 0;
    for p in 0..m.point_capacity() {
        if m.point_valid(p) {
            point_at[p as usize] = next;
            next += 1;
            let q = m.position(p);
            o.points.extend([q.x, q.y, q.z]);
        }
    }
    let mut edge_at = vec![INVALID; m.edge_capacity() as usize];
    let mut next: Index = 0;
    for e in 0..m.edge_capacity() {
        if m.edge_valid(e) {
            edge_at[e as usize] = next;
            next += 1;
            o.edges.extend([point_at[m.edge_point(e, 0) as usize] as i64, point_at[m.edge_point(e, 1) as usize] as i64]);
        }
    }
    let normals = corner_normals(m, &CornerNormalOptions::default());
    let smooth = point_normals(m, NormalWeight::Angle);
    for p in 0..m.point_capacity() {
        if m.point_valid(p) {
            let n = smooth[p as usize];
            o.point_normals.extend([n.x as f64, n.y as f64, n.z as f64]);
        }
    }
    let topo = aztek_scene::uv_ops::topo(m);
    o.has_uvs = m.corner_attrs().has(aztek_scene::uv_ops::UV);
    let uv = m.corner_attrs().get::<[f32; 2]>(aztek_scene::uv_ops::UV);
    for corners in &topo.maps {
        let u = uv.get(corners[0] as usize).copied().unwrap_or([0.0, 0.0]);
        o.map_uvs.extend([u[0] as f64, u[1] as f64]);
    }
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let corners = m.face_corners(f);
        o.counts.push(corners.len() as i64);
        for c in corners {
            o.connects.push(point_at[m.corner_point(c) as usize] as i64);
            o.corner_edges.push(edge_at[m.corner_edge(c) as usize] as i64);
            o.corner_maps.push(topo.corner_map[c as usize] as i64);
            let n = normals[c as usize];
            o.corner_normals.extend([n.x as f64, n.y as f64, n.z as f64]);
        }
    }
    if m.has_deleted() {
        o.point_ids = (0..m.point_capacity()).filter(|&p| m.point_valid(p)).map(|p| p as i64).collect();
        o.edge_ids = (0..m.edge_capacity()).filter(|&e| m.edge_valid(e)).map(|e| e as i64).collect();
        o.face_ids = (0..m.face_capacity()).filter(|&f| m.face_valid(f)).map(|f| f as i64).collect();
    }
    o
}
