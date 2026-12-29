//! What the Pose Editor does beyond a pose interpolator's own poses: corrective shapes driven by them, a mirrored
//! interpolator for the other side, and pose files. poseInterpolator's flags run these.

use aztek_ops::{fail, CmdResult, CommandError};
use glam::{DMat3, DMat4, DQuat, DVec3};
use serde_json::{json, Value};

use crate::deform_blend;
use crate::plug::{NodeId, PlugValue};
use crate::pose_interpolator as pi;
use crate::session::Session;
use crate::shading::plug_named;

/// The meshes a pose's shape is for: the selected ones, else those the drivers' skin moves.
fn meshes(s: &mut Session, sh: NodeId) -> CmdResult<Vec<NodeId>> {
    let g = &s.graph;
    let mut out: Vec<NodeId> = g.selection().iter().filter_map(|&x| crate::components::as_mesh(g, x)).collect();
    if out.is_empty() {
        let drivers: Vec<NodeId> = pi::drivers(s, sh)?.into_iter().map(|d| d.1).collect();
        let g = &s.graph;
        out = g
            .nodes()
            .into_iter()
            .filter(|&m| g.node(m).is_some_and(|n| n.ty().name == "mesh" && !n.data().bool(n.ty().attr_index("intermediateObject").unwrap_or(0))))
            .filter(|&m| crate::skin::skin_of(g, m).is_some_and(|k| crate::skin::influences(g, k).iter().any(|j| drivers.contains(&j.1))))
            .collect();
    }
    out.dedup();
    Ok(out)
}

/// The blend shape targets a pose drives: (blendShape, target index).
pub fn shapes(s: &Session, sh: NodeId, pose: i32) -> Vec<(NodeId, i32)> {
    let g = &s.graph;
    let Ok(p) = g.plug(&format!("{}.output[{pose}]", g.path(sh))) else { return Vec::new() };
    g.destinations(&p).into_iter().filter(|d| g.node(d.node).is_some_and(|n| n.ty().is_a("blendShape"))).map(|d| (d.node, d.element)).collect()
}

/// Every blendShape an interpolator drives.
pub fn deformers(s: &mut Session, sh: NodeId) -> CmdResult<Vec<NodeId>> {
    let mut out = Vec::new();
    for (k, _) in pi::poses(s, sh)? {
        out.extend(shapes(s, sh, k).into_iter().map(|x| x.0));
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// A corrective target for a pose: on the blendShape named, on the one the interpolator already drives on that mesh, or on a
/// new one in front of the mesh's other deformers. The target starts empty and the pose's weight drives it.
pub fn add_shape(s: &mut Session, sh: NodeId, pose: i32, name: &str, mesh: Option<&str>, blend: Option<&str>) -> CmdResult<Vec<(NodeId, i32)>> {
    let have = deformers(s, sh)?;
    let nodes: Vec<NodeId> = match (blend, mesh) {
        (Some(b), _) => vec![deform_blend::blend_named(&s.graph, b, "poseInterpolator")?],
        (None, m) => {
            let on = match m {
                Some(m) => {
                    let Some(id) = s.graph.find(m)?.and_then(|id| crate::components::as_mesh(&s.graph, id)) else { fail!("poseInterpolator: {m} is not a mesh") };
                    vec![id]
                }
                None => meshes(s, sh)?,
            };
            if on.is_empty() {
                fail!("poseInterpolator: select the mesh the pose's shape is for");
            }
            let mut out = Vec::new();
            for m in on {
                let old = have.iter().copied().find(|&b| crate::deform::mesh_fed_by(&s.graph, b) == Some(m));
                out.push(match old {
                    Some(b) => b,
                    None => {
                        let path = s.graph.path(m);
                        let made = s.run("blendShape", json!({"args": [path], "frontOfChain": true}))?;
                        let made = made.as_array().and_then(|v| v.first()).unwrap_or(&made).as_str().unwrap_or_default().to_string();
                        deform_blend::blend_named(&s.graph, &made, "poseInterpolator")?
                    }
                });
            }
            out
        }
    };
    let mut out = Vec::new();
    for b in nodes {
        let index = deform_blend::add_empty_target(&mut s.graph, b, name)?;
        let from = s.graph.plug(&format!("{}.output[{pose}]", s.graph.path(sh)))?;
        let to = s.graph.plug(&format!("{}.weight[{index}]", s.graph.path(b)))?;
        s.graph.connect(&from, &to, true)?;
        out.push((b, index));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------
// Mirror

fn swapped(name: &str, search: &str, replace: &str) -> Option<String> {
    (!search.is_empty() && name.contains(search)).then(|| name.replacen(search, replace, 1))
}

fn rotation(m: &DMat4) -> DMat3 {
    let c = DMat3::from_mat4(*m);
    DMat3::from_cols(c.x_axis.normalize_or_zero(), c.y_axis.normalize_or_zero(), c.z_axis.normalize_or_zero())
}

/// The parent space of a driver: what takes its local matrix to the world.
fn parent_space(s: &mut Session, id: NodeId, local: &DMat4) -> DMat4 {
    crate::rig::world(&mut s.graph, id) * local.inverse()
}

/// Mirror: an interpolator on the joints on the other side, its poses the same bends seen in the mirror, its shapes flipped
/// copies of this one's on the same blendShapes. The other side's joints are found by swapping `search` for `replace`.
pub fn mirror(s: &mut Session, sh: NodeId, search: &str, replace: &str, axis: usize) -> CmdResult<NodeId> {
    let from = pi::drivers(s, sh)?;
    let node_name = |s: &Session, id: NodeId| s.graph.node(id).map(|n| n.name().to_string()).unwrap_or_default();
    let mut to = Vec::new();
    for (_, id, _) in &from {
        let n = node_name(s, *id);
        let Some(other) = swapped(&n, search, replace) else { fail!("poseInterpolator: {n} has no {search} in its name to replace") };
        let Some(j) = s.graph.find(&other)? else { fail!("poseInterpolator: no {other} to mirror onto") };
        to.push(j);
    }
    let Some(&first) = to.first() else { fail!("poseInterpolator: no drivers to mirror") };
    // One made before is made again.
    let mine = node_name(s, crate::dag::transform_of(&s.graph, sh));
    let name = swapped(&mine, search, replace).unwrap_or_else(|| format!("{}_poseInterpolator", node_name(s, first)));
    if let Some(old) = s.graph.find(&name)? {
        let p = s.graph.path(old);
        s.run("delete", json!({"args": [p]}))?;
    }
    let made = pi::create(s, first, false)?;
    let tr = crate::dag::transform_of(&s.graph, made);
    s.graph.rename(tr, &name)?;
    s.graph.rename(made, &format!("{name}Shape"))?;
    let (src, dst) = (s.graph.path(sh), s.graph.path(made));
    for (k, j) in to.iter().enumerate().skip(1) {
        let p = s.graph.path(*j);
        s.run("connectAttr", json!({"args": [format!("{p}.matrix"), format!("{dst}.driver[{k}].driverMatrix")]}))?;
    }
    let copy = |s: &mut Session, attr: &str| -> CmdResult<()> {
        let v = {
            let p = s.graph.plug(&format!("{src}.{attr}"))?;
            s.graph.value(&p)?
        };
        let q = s.graph.plug(&format!("{dst}.{attr}"))?;
        s.graph.set_value(q, v)?;
        Ok(())
    };
    for a in ["allowNegativeWeights", "enableRotation", "enableTranslation", "interpolation", "outputSmoothing", "regularization"] {
        copy(s, a)?;
    }
    for k in 0..to.len() {
        copy(s, &format!("driver[{k}].driverTwistAxis"))?;
        copy(s, &format!("driver[{k}].driverEulerTwist"))?;
    }
    let mut flip = DVec3::ONE;
    flip[axis] = -1.0;
    let m = DMat4::from_scale(flip);
    let m3 = DMat3::from_diagonal(flip);
    let all = pi::poses(s, sh)?;
    let neutral = all.iter().find(|p| p.1 == "neutral").map(|p| p.0);
    let mut spaces = Vec::new();
    let there = pi::drivers(s, made)?;
    for (k, (_, id, local)) in from.iter().enumerate() {
        let (p, p2) = (parent_space(s, *id, local), parent_space(s, to[k], &there[k].2));
        let rest = match neutral {
            Some(n) => pi::pose_rots(s, sh, n)?.get(k).copied().unwrap_or(DQuat::IDENTITY),
            None => DQuat::from_mat3(&rotation(local)),
        };
        // How the other joint's axes sit against the mirror image of this one's, both at rest.
        let image = m3 * rotation(&p) * DMat3::from_quat(rest) * m3;
        let turn = image.transpose() * rotation(&p2) * rotation(&there[k].2);
        spaces.push((p, p2, turn));
    }
    for (n, (index, pose)) in all.iter().enumerate() {
        let n = n as i32;
        let new_name = swapped(pose, search, replace).unwrap_or_else(|| pose.clone());
        let p = s.graph.plug(&format!("{dst}.pose[{n}].poseName"))?;
        s.graph.set_value(p, PlugValue::String(new_name.clone()))?;
        for a in ["isEnabled", "isIndependent", "poseFalloff", "poseRotationFalloff", "poseTranslationFalloff", "poseType"] {
            let v = {
                let p = s.graph.plug(&format!("{src}.pose[{index}].{a}"))?;
                s.graph.value(&p)?
            };
            let q = s.graph.plug(&format!("{dst}.pose[{n}].{a}"))?;
            s.graph.set_value(q, v)?;
        }
        let (rots, pos) = (pi::pose_rots(s, sh, *index)?, pi::pose_points(s, sh, *index)?);
        let (mut r, mut t) = (Vec::new(), Vec::new());
        for (k, (p, p2, turn)) in spaces.iter().enumerate() {
            let q = rots.get(k).copied().unwrap_or(DQuat::IDENTITY);
            let world = m3 * rotation(p) * DMat3::from_quat(q) * m3;
            r.push(DQuat::from_mat3(&(rotation(p2).transpose() * world * *turn)).normalize());
            t.push(p2.inverse().transform_point3(m.transform_point3(p.transform_point3(pos.get(k).copied().unwrap_or_default()))));
        }
        pi::store_pose(s, made, n, &r, &t)?;
        // Its shapes: each copied to a new target of the same blendShape, then flipped.
        for (b, target) in shapes(s, sh, *index) {
            let bp = s.graph.path(b);
            let alias = s.graph.aliases(b).into_iter().find(|x| x.1 == format!("weight[{target}]")).map_or_else(|| new_name.clone(), |x| swapped(&x.0, search, replace).unwrap_or_else(|| new_name.clone()));
            // A mirror made again takes the target it had.
            let old = s.graph.aliases(b).into_iter().find(|x| x.0 == alias).and_then(|x| x.1.strip_prefix("weight[").and_then(|y| y.trim_end_matches(']').parse::<i32>().ok())).filter(|&x| x != target);
            let to = match old {
                Some(x) => x,
                None => deform_blend::add_empty_target(&mut s.graph, b, &alias)?,
            };
            s.run("blendShape", json!({"args": [bp], "edit": true, "copyDelta": [0, target, to]}))?;
            s.run("blendShape", json!({"args": [bp], "edit": true, "flipTarget": [0, to], "symmetryAxis": (["X", "Y", "Z"][axis]), "symmetrySpace": 1}))?;
            let f = s.graph.plug(&format!("{dst}.output[{n}]"))?;
            let w = s.graph.plug(&format!("{bp}.weight[{to}]"))?;
            s.graph.connect(&f, &w, true)?;
        }
    }
    Ok(made)
}

// ---------------------------------------------------------------------------------------------------------------------
// Pose files

const SETTINGS: [&str; 6] = ["allowNegativeWeights", "enableRotation", "enableTranslation", "interpolation", "outputSmoothing", "regularization"];
const POSE: [&str; 6] = ["isEnabled", "isIndependent", "poseFalloff", "poseRotationFalloff", "poseTranslationFalloff", "poseType"];

fn plain(v: &PlugValue) -> Value {
    match v {
        PlugValue::Bool(b) => json!(b),
        PlugValue::Int(i) => json!(i),
        v => json!(v.scalar().unwrap_or(0.0)),
    }
}

fn read(s: &mut Session, sh: NodeId, attr: &str) -> CmdResult<Value> {
    let p = s.graph.plug(&format!("{}.{attr}", s.graph.path(sh)))?;
    Ok(plain(&s.graph.value(&p)?))
}

fn write(s: &mut Session, sh: NodeId, attr: &str, v: &Value) -> CmdResult<()> {
    let name = format!("{}.{attr}", s.graph.path(sh));
    if !v.is_null() {
        s.run("setAttr", json!({"args": [name, v]}))?;
    }
    Ok(())
}

/// Writes interpolators and their poses to a file.
pub fn export(s: &mut Session, which: &[NodeId], path: &str) -> CmdResult<()> {
    let mut out = Vec::new();
    for &sh in which {
        let mut o = serde_json::Map::new();
        let tr = crate::dag::transform_of(&s.graph, sh);
        o.insert("name".into(), json!(s.graph.node(tr).map(|n| n.name().to_string())));
        for a in SETTINGS {
            o.insert(a.into(), read(s, sh, a)?);
        }
        let mut drivers = Vec::new();
        for (k, id, _) in pi::drivers(s, sh)? {
            let twist = read(s, sh, &format!("driver[{k}].driverTwistAxis"))?;
            drivers.push(json!({"node": s.graph.node(id).map(|n| n.name().to_string()), "twistAxis": twist}));
        }
        o.insert("drivers".into(), json!(drivers));
        let mut poses = Vec::new();
        for (k, name) in pi::poses(s, sh)? {
            let mut p = serde_json::Map::new();
            p.insert("name".into(), json!(name));
            for a in POSE {
                p.insert(a.into(), read(s, sh, &format!("pose[{k}].{a}"))?);
            }
            p.insert("rotation".into(), json!(pi::pose_rots(s, sh, k)?.iter().map(|q| q.to_array()).collect::<Vec<_>>()));
            p.insert("translation".into(), json!(pi::pose_points(s, sh, k)?.iter().map(|q| q.to_array()).collect::<Vec<_>>()));
            poses.push(Value::Object(p));
        }
        o.insert("poses".into(), json!(poses));
        out.push(Value::Object(o));
    }
    let text = serde_json::to_string_pretty(&json!({"poseInterpolators": out})).map_err(|e| CommandError::new(e.to_string()))?;
    std::fs::write(path, text).map_err(|e| CommandError::new(format!("poseInterpolator: {path}: {e}")))
}

/// Reads such a file: an interpolator of the same name takes the poses it doesn't have and new values for those it has, one
/// that isn't there is made on its drivers.
pub fn import(s: &mut Session, path: &str) -> CmdResult<Vec<NodeId>> {
    let text = std::fs::read_to_string(path).map_err(|e| CommandError::new(format!("poseInterpolator: {path}: {e}")))?;
    let file: Value = serde_json::from_str(&text).map_err(|e| CommandError::new(format!("poseInterpolator: {path}: {e}")))?;
    let Some(all) = file["poseInterpolators"].as_array() else { fail!("poseInterpolator: {path} has no pose interpolators") };
    let mut out = Vec::new();
    for o in all {
        let name = o["name"].as_str().unwrap_or("poseInterpolator1");
        let none = Vec::new();
        let drivers = o["drivers"].as_array().unwrap_or(&none);
        let there = s.graph.find(name)?.and_then(|_| pi::shape_of(s, name, "poseInterpolator").ok());
        let sh = match there {
            Some(x) => x,
            None => {
                let mut nodes = Vec::new();
                for d in drivers {
                    let n = d["node"].as_str().unwrap_or_default();
                    let Some(id) = s.graph.find(n)? else { fail!("poseInterpolator: {name} is driven by {n}, which is not in the scene") };
                    nodes.push(id);
                }
                let Some(&first) = nodes.first() else { fail!("poseInterpolator: {name} has no drivers") };
                let x = pi::create(s, first, false)?;
                let tr = crate::dag::transform_of(&s.graph, x);
                s.graph.rename(tr, name)?;
                s.graph.rename(x, &format!("{name}Shape"))?;
                let dst = s.graph.path(x);
                for (k, n) in nodes.iter().enumerate().skip(1) {
                    let p = s.graph.path(*n);
                    s.run("connectAttr", json!({"args": [format!("{p}.matrix"), format!("{dst}.driver[{k}].driverMatrix")]}))?;
                }
                x
            }
        };
        for a in SETTINGS {
            write(s, sh, a, &o[a])?;
        }
        for (k, d) in drivers.iter().enumerate() {
            write(s, sh, &format!("driver[{k}].driverTwistAxis"), &d["twistAxis"])?;
        }
        let nums = |v: &Value, n: usize| -> Vec<Vec<f64>> { v.as_array().map(|a| a.iter().map(|x| x.as_array().map(|y| y.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).unwrap_or_default()).filter(|x| x.len() == n).collect()).unwrap_or_default() };
        for p in o["poses"].as_array().unwrap_or(&none) {
            let pose = p["name"].as_str().unwrap_or("pose");
            let have = pi::poses(s, sh)?;
            let k = have.iter().find(|x| x.1 == pose).map(|x| x.0).unwrap_or_else(|| have.iter().map(|x| x.0 + 1).max().unwrap_or(0));
            let q = s.graph.plug(&format!("{}.pose[{k}].poseName", s.graph.path(sh)))?;
            s.graph.set_value(q, PlugValue::String(pose.to_string()))?;
            for a in POSE {
                write(s, sh, &format!("pose[{k}].{a}"), &p[a])?;
            }
            let r: Vec<DQuat> = nums(&p["rotation"], 4).iter().map(|x| DQuat::from_xyzw(x[0], x[1], x[2], x[3])).collect();
            let t: Vec<DVec3> = nums(&p["translation"], 3).iter().map(|x| DVec3::new(x[0], x[1], x[2])).collect();
            pi::store_pose(s, sh, k, &r, &t)?;
        }
        out.push(sh);
    }
    Ok(out)
}

/// Every pose interpolator with what the Pose Editor shows of it, for the window.
pub fn listing(s: &mut Session) -> Value {
    let g = &s.graph;
    let ids: Vec<NodeId> = g.nodes().into_iter().filter(|&x| g.node(x).is_some_and(|n| n.ty().is_a(pi::TYPE))).collect();
    let mut out = Vec::new();
    for sh in ids {
        let tr = crate::dag::transform_of(&s.graph, sh);
        let drivers: Vec<String> = pi::drivers(s, sh).unwrap_or_default().iter().filter(|d| s.graph.node(d.1).is_some()).map(|d| s.graph.path(d.1)).collect();
        let mut poses = Vec::new();
        for (k, name) in pi::poses(s, sh).unwrap_or_default() {
            let value = |s: &mut Session, a: &str| read(s, sh, a).unwrap_or(Value::Null);
            let targets: Vec<Value> = shapes(s, sh, k).into_iter().map(|(b, i)| {
                let editing = plug_named(&s.graph, b, "sculptTargetIndex").and_then(|p| s.graph.value(&p).ok()).and_then(|v| v.scalar()).is_some_and(|x| x as i32 == i);
                let alias = s.graph.aliases(b).into_iter().find(|x| x.1 == format!("weight[{i}]")).map_or_else(|| format!("weight[{i}]"), |x| x.0);
                json!({"blendShape": s.graph.path(b), "index": i, "name": alias, "editing": editing})
            }).collect();
            let row = json!({
                "index": k, "name": name,
                "weight": value(s, &format!("output[{k}]")),
                "type": value(s, &format!("pose[{k}].poseType")),
                "enabled": value(s, &format!("pose[{k}].isEnabled")),
                "independent": value(s, &format!("pose[{k}].isIndependent")),
                "falloff": value(s, &format!("pose[{k}].poseFalloff")),
                "rotationFalloff": value(s, &format!("pose[{k}].poseRotationFalloff")),
                "translationFalloff": value(s, &format!("pose[{k}].poseTranslationFalloff")),
                "shapes": targets,
            });
            poses.push(row);
        }
        let mut o = json!({"name": s.graph.node(tr).map(|n| n.name().to_string()), "path": s.graph.path(sh), "drivers": drivers, "poses": poses});
        for a in SETTINGS {
            o[a] = read(s, sh, a).unwrap_or(Value::Null);
        }
        o["twistAxis"] = read(s, sh, "driver[0].driverTwistAxis").unwrap_or(Value::Null);
        out.push(o);
    }
    json!(out)
}
