//! Quick Rig: a skeleton, a Humanoid IK character, a control rig and a skin for a figure's meshes, in one go or a step at a
//! time. Guides (locators) hold where the joints go between the steps; the character's node holds its meshes and guides, so
//! the steps carry on after a save. The places come from aztek_geo's embed, the weights from the geodesic voxel bind.

use std::collections::BTreeMap;

use aztek_geo::embed::{self, Fill, Places};
use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, CommandError, Commands, FlagDef};
use glam::DVec3;
use serde_json::{json, Value};

use crate::graph::Graph;
use crate::hik;
use crate::plug::{NodeId, PlugRef, PlugValue};
use crate::rig::world;
use crate::session::Session;

const MESHES: &str = "quickRigMeshes";
const GUIDES: &str = "quickRigGuides";
const SLOT: &str = "quickRigSlot";

/// A plug of the attribute, added when the node hasn't got it: a message, or the slot's name.
fn attr(s: &mut Session, id: NodeId, name: &str, multi: bool) -> CmdResult<PlugRef> {
    let find = |g: &Graph| g.node(id).and_then(|n| n.ty().attr_index(name));
    if find(&s.graph).is_none() {
        let path = s.graph.path(id);
        let mut call = json!({"args": [path], "longName": name});
        if name == SLOT {
            call["dataType"] = json!("string");
        } else {
            call["attributeType"] = json!("message");
        }
        if multi {
            call["multi"] = json!(true);
        }
        s.run("addAttr", call)?;
    }
    match find(&s.graph) {
        Some(i) => Ok(PlugRef::new(id, i as i32)),
        None => fail!("aztekQuickRig: {} takes no {name}", s.graph.path(id)),
    }
}

fn message(g: &Graph, id: NodeId) -> CmdResult<PlugRef> {
    match g.node(id).and_then(|n| n.ty().attr_index("message")) {
        Some(i) => Ok(PlugRef::new(id, i as i32)),
        None => fail!("aztekQuickRig: {} can't be held", g.path(id)),
    }
}

/// The meshes a character's rig is for, by their transforms.
fn meshes(g: &Graph, c: NodeId) -> Vec<NodeId> {
    let Some(i) = g.node(c).and_then(|n| n.ty().attr_index(MESHES)) else { return Vec::new() };
    let mut out: Vec<(i32, NodeId)> = g.connections().into_iter().filter(|(d, _)| d.node == c && d.attr == i as i32).map(|(d, s)| (d.element, s.node)).collect();
    out.sort_unstable();
    out.into_iter().map(|x| x.1).collect()
}

fn set_meshes(s: &mut Session, c: NodeId, list: &[NodeId]) -> CmdResult<()> {
    let p = attr(s, c, MESHES, true)?;
    let g = &mut s.graph;
    let old: Vec<PlugRef> = g.connections().into_iter().map(|x| x.0).filter(|d| d.node == c && d.attr == p.attr).collect();
    for d in old {
        g.disconnect(&d);
    }
    for (k, &m) in list.iter().enumerate() {
        let from = message(g, m)?;
        g.connect(&from, &PlugRef::element(c, p.attr, k as i32), true)?;
    }
    Ok(())
}

fn guide_group(g: &Graph, c: NodeId) -> Option<NodeId> {
    let i = g.node(c)?.ty().attr_index(GUIDES)?;
    g.source(&PlugRef::new(c, i as i32)).map(|p| p.node)
}

/// The guides by the slot each is for.
fn guides(g: &Graph, c: NodeId) -> BTreeMap<String, NodeId> {
    let Some(group) = guide_group(g, c) else { return BTreeMap::new() };
    g.descendants(group)
        .into_iter()
        .filter_map(|x| {
            let n = g.node(x)?;
            let i = n.ty().attr_index(SLOT)?;
            Some((n.data().string(i).to_string(), x))
        })
        .collect()
}

fn delete(s: &mut Session, id: NodeId) -> CmdResult<()> {
    let p = s.graph.path(id);
    s.run("delete", json!({"args": [p]}))?;
    Ok(())
}

fn delete_guides(s: &mut Session, c: NodeId) -> CmdResult<()> {
    if let Some(group) = guide_group(&s.graph, c) {
        delete(s, group)?;
    }
    Ok(())
}

struct Shape {
    spine: i64,
    neck: i64,
    clavicles: bool,
}

impl Shape {
    fn of(a: &Args) -> Shape {
        Shape { spine: a.int("spineCount", 3).clamp(1, 10), neck: a.int("neckCount", 1).clamp(0, 10), clavicles: a.int("shoulderCount", 1) > 0 }
    }
}

fn numbered(word: &str, k: i64) -> String {
    if k == 0 { word.to_string() } else { format!("{word}{k}") }
}

/// Each joint's slot, its parent's and its place, a parent before its children.
fn joints(p: &Places, shape: &Shape) -> Vec<(String, String, DVec3)> {
    let mut out = vec![("Hips".to_string(), String::new(), p["hips"])];
    let mut last = "Hips".to_string();
    let bend = [p["hips"], p["back"], p["shoulders"]];
    let (one, two) = ((bend[1] - bend[0]).length(), (bend[2] - bend[1]).length());
    for k in 0..shape.spine {
        let t = (k + 1) as f64 / shape.spine as f64 * (one + two);
        let at = if t <= one { bend[0].lerp(bend[1], t / one.max(1e-9)) } else { bend[1].lerp(bend[2], (t - one) / two.max(1e-9)) };
        let n = numbered("Spine", k);
        out.push((n.clone(), last, at));
        last = n;
    }
    let chest = last.clone();
    for k in 0..shape.neck {
        let n = numbered("Neck", k);
        out.push((n.clone(), last, p["neck"].lerp(p["head"], k as f64 / shape.neck as f64)));
        last = n;
    }
    out.push(("Head".into(), last, p["head"]));
    for (side, from) in [("Left", "left"), ("Right", "right")] {
        let at = |n: &str| p[&format!("{from}_{n}")];
        let mut parent = chest.clone();
        if shape.clavicles {
            out.push((format!("{side}Shoulder"), parent, at("clavicle")));
            parent = format!("{side}Shoulder");
        }
        for (slot, place) in [("Arm", "shoulder"), ("ForeArm", "elbow"), ("Hand", "hand")] {
            out.push((format!("{side}{slot}"), parent, at(place)));
            parent = format!("{side}{slot}");
        }
        parent = "Hips".into();
        for (slot, place) in [("UpLeg", "hip"), ("Leg", "knee"), ("Foot", "ankle"), ("ToeBase", "foot")] {
            out.push((format!("{side}{slot}"), parent, at(place)));
            parent = format!("{side}{slot}");
        }
    }
    out
}

fn body_parent(slot: &str, have: &BTreeMap<String, NodeId>) -> Option<String> {
    let chain = |word: &str| (0..10).rev().map(|k| numbered(word, k)).find(|n| have.contains_key(n));
    let number = |word: &str| slot.strip_prefix(word).and_then(|r| if r.is_empty() { Some(0) } else { r.parse::<i64>().ok() });
    if slot == "Hips" {
        return None;
    }
    let hips = || Some("Hips".to_string());
    let chest = || chain("Spine").or_else(hips);
    if let Some(k) = number("Spine") {
        return if k == 0 { hips() } else { Some(numbered("Spine", k - 1)) };
    }
    if let Some(k) = number("Neck") {
        return if k == 0 { chest() } else { Some(numbered("Neck", k - 1)) };
    }
    if slot == "Head" {
        return chain("Neck").or_else(chest);
    }
    let (side, part) = slot.strip_prefix("Left").map(|x| ("Left", x)).or_else(|| slot.strip_prefix("Right").map(|x| ("Right", x)))?;
    let up = match part {
        "Shoulder" => return chest(),
        "Arm" if have.contains_key(&format!("{side}Shoulder")) => "Shoulder",
        "Arm" => return chest(),
        "ForeArm" => "Arm",
        "Hand" => "ForeArm",
        "UpLeg" => return hips(),
        "Leg" => "UpLeg",
        "Foot" => "Leg",
        _ => "Foot",
    };
    Some(format!("{side}{up}"))
}

fn other_side(slot: &str) -> Option<String> {
    slot.strip_prefix("Left").map(|x| format!("Right{x}")).or_else(|| slot.strip_prefix("Right").map(|x| format!("Left{x}")))
}

/// The triangles of some meshes in the world, with Y up.
pub fn triangles(g: &mut Graph, list: &[NodeId], z_up: bool) -> Vec<[DVec3; 3]> {
    g.evaluate();
    let mut out = Vec::new();
    for &m in list {
        let Some(shape) = crate::components::as_mesh(g, m) else { continue };
        let Some(mesh) = crate::modifiers::cage(g, shape) else { continue };
        let w = world(g, crate::dag::transform_of(g, shape));
        for c in aztek_geo::triangulate::triangulate(&mesh, &Default::default()).corners.chunks_exact(3) {
            out.push(std::array::from_fn(|k| {
                let p = w.transform_point3(mesh.position(mesh.corner_point(c[k])));
                if z_up { DVec3::new(p.x, p.z, -p.y) } else { p }
            }));
        }
    }
    out
}

/// Where a figure's joints go, in the world.
pub fn places(g: &mut Graph, list: &[NodeId], method: i64, resolution: i64, z_up: bool) -> CmdResult<Places> {
    let Some(fill) = Fill::from_number(method) else { fail!("skeletonEmbed: segmentation method {method} is not 0, 1, 2, 3 or 99") };
    let tris = triangles(g, list, z_up);
    let mut p = embed::embed(&tris, fill, resolution.clamp(32, 512) as usize).map_err(CommandError::new)?;
    if z_up {
        for v in p.values_mut() {
            *v = DVec3::new(v.x, -v.z, v.y);
        }
    }
    Ok(p)
}

/// Both sides made each other's mirror about the middle.
fn even(p: &mut Places) {
    let cx = p["hips"].x;
    let names: Vec<String> = p.keys().filter_map(|k| k.strip_prefix("left_").map(str::to_string)).collect();
    for n in names {
        let (l, r) = (p[&format!("left_{n}")], p[&format!("right_{n}")]);
        let half = ((l.x - cx) - (r.x - cx)) * 0.5;
        let m = (l + r) * 0.5;
        p.insert(format!("left_{n}"), DVec3::new(cx + half, m.y, m.z));
        p.insert(format!("right_{n}"), DVec3::new(cx - half, m.y, m.z));
    }
}

fn make_guides(s: &mut Session, c: NodeId, a: &Args) -> CmdResult<()> {
    let list = meshes(&s.graph, c);
    if list.is_empty() {
        fail!("aztekQuickRig: add the meshes to rig first");
    }
    let z_up = crate::world::up_z();
    let mut p = places(&mut s.graph, &list, a.int("segmentationMethod", 3), a.int("segmentationResolution", 256), z_up)?;
    if a.flags.get("symmetry").is_none_or(|v| v.as_bool().unwrap_or(v.as_i64() != Some(0))) {
        even(&mut p);
    }
    delete_guides(s, c)?;
    let name = s.graph.path(c);
    let size = (p["head_end"] - p["left_ankle"]).length() * 0.02;
    let made = s.run("group", json!({"empty": true, "world": true, "name": format!("{name}_Guides")}))?;
    let Some(group) = s.graph.find(made.as_str().unwrap_or_default())? else { fail!("aztekQuickRig: no guides made") };
    let to = attr(s, c, GUIDES, false)?;
    let from = message(&s.graph, group)?;
    s.graph.connect(&from, &to, true)?;
    let group = s.graph.path(group);
    for (slot, _, at) in joints(&p, &Shape::of(a)) {
        let r = s.run("spaceLocator", json!({"name": format!("{name}_Guides_{slot}")}))?;
        let n = r.as_str().or_else(|| r[0].as_str()).unwrap_or_default().to_string();
        let r = s.run("parent", json!({"args": [n, group]}))?;
        let n = r.as_str().or_else(|| r[0].as_str()).unwrap_or(&n).to_string();
        s.run("setAttr", json!({"args": [format!("{n}.translate"), at.x, at.y, at.z]}))?;
        s.run("setAttr", json!({"args": [format!("{n}.localScale"), size, size, size]}))?;
        let color = if slot.starts_with("Left") { 6 } else if slot.starts_with("Right") { 13 } else { 17 };
        s.run("setAttr", json!({"args": [format!("{n}.overrideEnabled"), true]}))?;
        s.run("setAttr", json!({"args": [format!("{n}.overrideColor"), color]}))?;
        let Some(id) = s.graph.find(&n)? else { continue };
        let p = attr(s, id, SLOT, false)?;
        s.graph.set_value(p, PlugValue::String(slot))?;
    }
    Ok(())
}

fn position(g: &mut Graph, id: NodeId) -> DVec3 {
    world(g, id).w_axis.truncate()
}

/// Puts one side's guides at the mirror of the other's.
fn mirror_guides(s: &mut Session, c: NodeId, from: &str) -> CmdResult<()> {
    let have = guides(&s.graph, c);
    let Some(&hips) = have.get("Hips") else { fail!("aztekQuickRig: make the guides first") };
    let cx = position(&mut s.graph, hips).x;
    for (slot, &id) in &have {
        if !slot.starts_with(from) {
            continue;
        }
        let Some(&to) = other_side(slot).and_then(|o| have.get(&o)) else { continue };
        let p = position(&mut s.graph, id);
        let path = s.graph.path(to);
        s.run("xform", json!({"args": [path], "worldSpace": true, "translation": [2.0 * cx - p.x, p.y, p.z]}))?;
    }
    Ok(())
}

fn skeleton_root(g: &Graph, c: NodeId) -> Option<NodeId> {
    hik::slot_joint(g, c, crate::hik_slots::slot_index("Hips")?)
}

fn skeleton_joints(g: &Graph, c: NodeId) -> Vec<NodeId> {
    let Some(r) = skeleton_root(g, c) else { return Vec::new() };
    std::iter::once(r).chain(g.descendants(r)).filter(|&j| crate::rig::is_joint(g, j)).collect()
}

fn skins(g: &Graph, c: NodeId) -> Vec<NodeId> {
    meshes(g, c).into_iter().filter_map(|m| crate::components::as_mesh(g, m)).filter_map(|m| crate::skin::skin_of(g, m)).collect()
}

fn unbind(s: &mut Session, c: NodeId) -> CmdResult<()> {
    for m in meshes(&s.graph, c) {
        if crate::components::as_mesh(&s.graph, m).and_then(|x| crate::skin::skin_of(&s.graph, x)).is_some() {
            let p = s.graph.path(m);
            s.run("skinCluster", json!({"args": [p], "edit": true, "unbind": true}))?;
        }
    }
    Ok(())
}

fn delete_rig(s: &mut Session, c: NodeId) -> CmdResult<()> {
    if hik::locked(&s.graph, c) {
        hik::lock_character(&mut s.graph, c, false)?;
    }
    if crate::hik_rig::has_control_rig(&s.graph, c) {
        let n = s.graph.path(c);
        s.run("hikDeleteControlRig", json!({"args": [n]}))?;
    }
    Ok(())
}

fn delete_skeleton(s: &mut Session, c: NodeId) -> CmdResult<()> {
    delete_rig(s, c)?;
    unbind(s, c)?;
    if let Some(r) = skeleton_root(&s.graph, c) {
        delete(s, r)?;
    }
    Ok(())
}

fn make_skeleton(s: &mut Session, c: NodeId, a: &Args) -> CmdResult<()> {
    let have = guides(&s.graph, c);
    if !have.contains_key("Hips") {
        fail!("aztekQuickRig: make the guides first");
    }
    delete_skeleton(s, c)?;
    let name = s.graph.path(c);
    let at: BTreeMap<String, DVec3> = have.iter().map(|(k, &id)| (k.clone(), position(&mut s.graph, id))).collect();
    let tall = at.values().map(|p| p.length()).fold(0.0, f64::max).max(1e-6);
    let lo = at.values().fold(DVec3::splat(f64::MAX), |x, p| x.min(*p));
    let hi = at.values().fold(DVec3::splat(f64::MIN), |x, p| x.max(*p));
    let radius = ((hi - lo).max_element() / 90.0).clamp(tall * 1e-4, 1e6);
    let mut made: BTreeMap<String, NodeId> = BTreeMap::new();
    let mut waiting: Vec<&String> = at.keys().collect();
    while !waiting.is_empty() {
        let before = waiting.len();
        let mut left = Vec::new();
        for slot in waiting {
            let parent = body_parent(slot, &have);
            let from = match &parent {
                Some(p) if have.contains_key(p) => match made.get(p) {
                    Some(&x) => Some(x),
                    None => {
                        left.push(slot);
                        continue;
                    }
                },
                // A guide taken out: what hung from it hangs from the hips.
                Some(_) => match made.get("Hips") {
                    Some(&x) => Some(x),
                    None => {
                        left.push(slot);
                        continue;
                    }
                },
                None => None,
            };
            match from {
                Some(x) => {
                    let p = s.graph.path(x);
                    s.run("select", json!({"args": [p]}))?;
                }
                None => {
                    s.run("select", json!({"clear": true}))?;
                }
            }
            let p = at[slot];
            let r = s.run("joint", json!({"position": p.to_array(), "name": format!("{name}_{slot}"), "radius": radius}))?;
            let Some(id) = s.graph.find(r.as_str().unwrap_or_default())? else { fail!("aztekQuickRig: no joint made for {slot}") };
            made.insert(slot.clone(), id);
        }
        if left.len() == before {
            break;
        }
        waiting = left;
    }
    s.graph.evaluate();
    for (slot, &j) in &made {
        if let Some(i) = crate::hik_slots::slot_index(slot) {
            hik::set_slot(&mut s.graph, c, i, Some(j))?;
        }
    }
    hik::refresh_rig(&mut s.graph, c)?;
    // The solver measures from a T: arms that are not in one are straightened in the definition, the joints left alone.
    if a.flags.get("tStance").is_none_or(|v| v.as_bool().unwrap_or(v.as_i64() != Some(0))) {
        s.run("hikStraightenArms", json!({"args": [name]}))?;
    }
    // The guides have done their part: out of the way, there for the next change.
    if let Some(group) = guide_group(&s.graph, c) {
        let p = s.graph.path(group);
        s.run("setAttr", json!({"args": [format!("{p}.visibility"), false]}))?;
    }
    if a.bool("controlRig") {
        s.run("hikCreateControlRig", json!({"args": [name]}))?;
    }
    Ok(())
}

fn bind(s: &mut Session, c: NodeId, a: &Args) -> CmdResult<()> {
    let list = meshes(&s.graph, c);
    if list.is_empty() {
        fail!("aztekQuickRig: add the meshes to skin first");
    }
    let js: Vec<String> = skeleton_joints(&s.graph, c).into_iter().map(|j| s.graph.path(j)).collect();
    if js.is_empty() {
        fail!("aztekQuickRig: make the skeleton first");
    }
    unbind(s, c)?;
    let max = a.int("maxInfluences", 3).clamp(1, 32);
    let mut made = Vec::new();
    for m in list {
        let mut args = js.clone();
        args.push(s.graph.path(m));
        s.run("skinCluster", json!({"args": args, "toSelectedBones": true, "maximumInfluences": max, "obeyMaxInfluences": true, "bindMethod": 0}))?;
        if let Some(k) = crate::components::as_mesh(&s.graph, m).and_then(|x| crate::skin::skin_of(&s.graph, x)) {
            made.push(s.graph.path(k));
        }
    }
    if a.string("bind", "voxel") == "voxel" {
        // Joints that are outside the voxels or parts that don't touch are no reason to stop here.
        s.run("geomBind", json!({"args": made, "bindMethod": 3, "falloff": a.float("falloff", 0.2), "maxInfluences": max, "geodesicVoxelParams": [[a.int("voxelResolution", 256), false]]}))?;
    }
    Ok(())
}

/// What the window shows.
fn info(s: &mut Session) -> Value {
    let current = s.run("hikGetCurrentCharacter", json!({})).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let g = &s.graph;
    let all: Vec<Value> = hik::characters(g)
        .into_iter()
        .map(|c| {
            let paths = |v: Vec<NodeId>| v.into_iter().map(|x| g.path(x)).collect::<Vec<_>>();
            json!({
                "name": g.path(c),
                "meshes": paths(meshes(g, c)),
                "guides": guides(g, c).into_iter().map(|(k, x)| json!({"slot": k, "node": g.path(x)})).collect::<Vec<_>>(),
                "guideGroup": guide_group(g, c).map(|x| g.path(x)),
                "skeleton": skeleton_root(g, c).map(|x| g.path(x)),
                "controlRig": crate::hik_rig::has_control_rig(g, c),
                "skins": paths(skins(g, c)),
            })
        })
        .collect();
    json!({"current": current, "characters": all})
}

fn quick_rig(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        return Ok(info(s));
    }
    let keep = s.graph.selection().to_vec();
    s.graph.open_chunk("Quick Rig");
    let r = (|| -> CmdResult {
        let given = a.string("character", "");
        let current = if given.is_empty() { s.run("hikGetCurrentCharacter", json!({}))?.as_str().unwrap_or_default().to_string() } else { given.clone() };
        let c = match s.graph.find(&current).ok().flatten().filter(|&x| !a.bool("create") && hik::characters(&s.graph).contains(&x)) {
            Some(c) => c,
            None => hik::new_character(s, if given.is_empty() { "Character1" } else { &given })?,
        };
        let named = a.named();
        let auto = a.bool("auto");
        if a.bool("addMeshes") || (auto && meshes(&s.graph, c).is_empty()) {
            let ids: Vec<NodeId> = if named.is_empty() { keep.clone() } else { named.iter().filter_map(|n| s.graph.find(n).ok().flatten()).collect() };
            let mut list = meshes(&s.graph, c);
            for id in ids {
                // A group stands for the meshes under it.
                let mut under = vec![id];
                under.extend(s.graph.descendants(id));
                for x in under {
                    let g = &s.graph;
                    if !g.node(x).is_some_and(|n| n.ty().name == "mesh" && !n.bool(crate::transform::DagNode::INTERMEDIATE_OBJECT)) {
                        if x != id || !g.node(x).is_some_and(|n| n.ty().name == "mesh") {
                            continue;
                        }
                    }
                    let t = crate::dag::transform_of(g, x);
                    if !list.contains(&t) {
                        list.push(t);
                    }
                }
            }
            if list.is_empty() {
                fail!("aztekQuickRig: select the meshes to rig");
            }
            set_meshes(s, c, &list)?;
        }
        if a.bool("removeMeshes") {
            let gone: Vec<NodeId> = named.iter().filter_map(|n| s.graph.find(n).ok().flatten()).collect();
            let list: Vec<NodeId> = meshes(&s.graph, c).into_iter().filter(|m| !gone.contains(m)).collect();
            set_meshes(s, c, &list)?;
        }
        if a.bool("clearMeshes") {
            set_meshes(s, c, &[])?;
        }
        if a.bool("deleteGuides") {
            delete_guides(s, c)?;
        }
        if a.bool("guides") || auto {
            make_guides(s, c, a)?;
        }
        if let Some(side) = a.get("mirrorGuides").and_then(Value::as_str) {
            let from = if side.eq_ignore_ascii_case("right") { "Right" } else { "Left" };
            mirror_guides(s, c, from)?;
        }
        if a.bool("deleteSkeleton") {
            delete_skeleton(s, c)?;
        }
        if a.bool("skeleton") || auto {
            let mut b = a.clone();
            if auto && !a.has("controlRig") {
                b.flags.insert("controlRig".into(), json!(true));
            }
            make_skeleton(s, c, &b)?;
        }
        if a.bool("unbind") {
            unbind(s, c)?;
        }
        if a.has("bind") || auto {
            bind(s, c, a)?;
        }
        Ok(json!(s.graph.path(c)))
    })();
    let there: Vec<NodeId> = keep.into_iter().filter(|&x| s.graph.node(x).is_some()).collect();
    s.graph.select(&there, crate::graph::SelectMode::Replace);
    s.graph.close_chunk();
    if r.is_err() {
        s.undo();
    }
    r
}

pub fn register(c: &mut Commands<Session>) {
    let f = |n: &str, s: &str, t: ArgType, d: &str| FlagDef::new(n, s, t, Value::Null, d);
    c.register(
        CommandDef::<Session>::new(
            "aztekQuickRig",
            "The Quick Rig window's work on a character, made when there is none: -addMeshes, -guides (locators where the joints \
             go, found in the meshes), -mirrorGuides, -skeleton (the joints, in the character's slots, with -controlRig), -bind, \
             or -auto for all of it. Steps given together run in that order. Returns the character; -query, what each has.",
            quick_rig,
        )
        .positional("meshes (the selection when none)")
        .flag(f("character", "ch", ArgType::String, "The character (the current one)."))
        .flag(f("create", "cr", ArgType::Bool, "A new character, named by -character."))
        .flag(f("auto", "au", ArgType::Bool, "Every step: meshes, guides, skeleton, control rig and skin."))
        .flag(f("addMeshes", "am", ArgType::Bool, "Adds the meshes named or selected."))
        .flag(f("removeMeshes", "rm", ArgType::Bool, "Takes the meshes named off."))
        .flag(f("clearMeshes", "cm", ArgType::Bool, "Takes every mesh off."))
        .flag(f("guides", "gd", ArgType::Bool, "Makes the guides."))
        .flag(f("segmentationMethod", "sm", ArgType::Int, "How inside is told from outside: 0 for a closed mesh, 1 one with parts inside, 2 one with gaps, 3 any (the default), 99 not at all, for average proportions."))
        .flag(f("segmentationResolution", "sr", ArgType::Int, "Voxels along the longest side, 32 to 512 (256)."))
        .flag(f("symmetry", "sym", ArgType::Bool, "Makes both sides each other's mirror (on)."))
        .flag(f("spineCount", "sc", ArgType::Int, "Spine joints (3)."))
        .flag(f("neckCount", "nc", ArgType::Int, "Neck joints (1)."))
        .flag(f("shoulderCount", "shc", ArgType::Int, "Shoulder joints each side, 0 or 1 (1)."))
        .flag(f("mirrorGuides", "mg", ArgType::String, "Puts the other side's guides at the mirror of this side's: left or right."))
        .flag(f("deleteGuides", "dg", ArgType::Bool, "Deletes the guides."))
        .flag(f("skeleton", "sk", ArgType::Bool, "Makes the skeleton from the guides, in place of the one there is."))
        .flag(f("tStance", "ts", ArgType::Bool, "Writes the definition's stance as a T whatever the arms do (on)."))
        .flag(f("controlRig", "crg", ArgType::Bool, "With the skeleton: a control rig too."))
        .flag(f("deleteSkeleton", "ds", ArgType::Bool, "Deletes the skeleton, its control rig and skin."))
        .flag(f("bind", "b", ArgType::String, "Skins the meshes: voxel (geodesic voxel) or closest (closest distance)."))
        .flag(f("falloff", "fo", ArgType::Float, "With a voxel bind: how sharply weights change, 0 to 1 (0.2)."))
        .flag(f("maxInfluences", "mi", ArgType::Int, "The most joints that move a point (3)."))
        .flag(f("voxelResolution", "vr", ArgType::Int, "With a voxel bind: 64, 128, 256, 512 or 1024 (256)."))
        .flag(f("unbind", "ub", ArgType::Bool, "Takes the skin off."))
        .flag(f("query", "q", ArgType::Bool, "What each character has, for the window.")),
    );
}
