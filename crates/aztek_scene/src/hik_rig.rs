//! Humanoid IK's commands: the procedures scripts call, the T-pose checks, name templates, the standard skeleton, the control rig,
//! and baking. Nothing here is documented by the reference apart from `characterize` and `hikGlobals`: names and arguments are as community
//! scripts quote them, and what the checks say is written here to read like the reference's rather than copied from it.

use std::collections::BTreeMap;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat4, DVec3};
use serde_json::{json, Value};

use crate::graph::Graph;
use crate::hik::*;
use crate::hik_nodes::*;
use crate::hik_slots::{mirror_slot, slot_index, slot_names, REQUIRED, SLOT_COUNT};
use crate::hik_solve::{position_of, rotation_of};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::rig::{is_joint, world};
use crate::session::Session;
use crate::transform::{matrix_to_euler, RotateOrder};

type Cmd = CommandDef<Session>;

fn f(name: &str, short: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, doc)
}

fn current(s: &Session) -> Option<String> {
    let g = &s.graph;
    let named = s.extras.more.characterize.get("currentCharacter").and_then(Value::as_str).filter(|n| g.find(n).ok().flatten().is_some()).map(str::to_string);
    named.or_else(|| characters(g).first().map(|&c| g.path(c)))
}

/// The character named first, or the current one.
fn the_character(s: &Session, a: &Args, cmd: &str) -> CmdResult<(String, NodeId)> {
    let name = match a.pos_str(0) {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => match current(s) {
            Some(n) => n,
            None => fail!("{cmd}: no character"),
        },
    };
    let c = character(&s.graph, &name, cmd)?;
    Ok((name, c))
}

fn slot_arg(a: &Args, i: usize) -> Option<usize> {
    let v = a.positional.get(i)?;
    if let Some(n) = v.as_str() {
        return n.parse::<usize>().ok().filter(|&x| x < SLOT_COUNT).or_else(|| slot_index(n));
    }
    v.as_i64().map(|x| x as usize).filter(|&x| x < SLOT_COUNT)
}

fn set_current(s: &mut Session, name: &str) {
    s.extras.more.characterize.insert("currentCharacter".into(), json!(name));
}

// ---------------------------------------------------------------------------------------------------------------------
// The definition's checks

/// Each mapped slot's parent in the body, for checking the hierarchy.
fn body_parent(slot: &str) -> Option<&'static str> {
    Some(match slot {
        "LeftLeg" => "LeftUpLeg",
        "LeftFoot" => "LeftLeg",
        "RightLeg" => "RightUpLeg",
        "RightFoot" => "RightLeg",
        "LeftUpLeg" | "RightUpLeg" | "Spine" => "Hips",
        "Head" => "Spine",
        "LeftForeArm" => "LeftArm",
        "LeftHand" => "LeftForeArm",
        "RightForeArm" => "RightArm",
        "RightHand" => "RightForeArm",
        "LeftArm" | "RightArm" => "Spine",
        _ => return None,
    })
}

fn is_below(g: &Graph, mut n: NodeId, up: NodeId) -> bool {
    loop {
        n = g.parent(n);
        if n == NO_NODE {
            return false;
        }
        if n == up {
            return true;
        }
    }
}

fn angle_to(a: DVec3, b: DVec3) -> f64 {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Red for what stops the character working, yellow for what will spoil the retarget, green otherwise.
pub(crate) fn definition_status(g: &mut Graph, c: NodeId) -> Value {
    g.evaluate();
    let mut status: BTreeMap<String, String> = BTreeMap::new();
    let mut messages: Vec<String> = Vec::new();
    let joint = |g: &Graph, n: &str| slot_index(n).and_then(|i| slot_joint(g, c, i));
    for i in 0..SLOT_COUNT {
        if slot_joint(g, c, i).is_some() {
            status.insert(slot_names()[i].clone(), "green".into());
        }
    }
    for n in REQUIRED {
        if joint(g, n).is_none() {
            status.insert(n.to_string(), "red".into());
            messages.push(format!("{n} is required and not mapped."));
        }
    }
    let at = |g: &mut Graph, n: &str| joint(g, n).map(|j| position_of(&world(g, j)));
    for n in REQUIRED {
        if let (Some(p), Some(j)) = (body_parent(n), joint(g, n)) {
            if let Some(up) = joint(g, p) {
                if !is_below(g, j, up) {
                    status.insert(n.to_string(), "red".into());
                    messages.push(format!("{n} must be below {p} in the hierarchy."));
                }
            }
        }
    }
    let warn = |status: &mut BTreeMap<String, String>, messages: &mut Vec<String>, n: &str, text: String| {
        if status.get(n).map(String::as_str) != Some("red") {
            status.insert(n.to_string(), "yellow".into());
        }
        messages.push(text);
    };
    // The T-pose: facing +Z, up +Y, arms along X, legs straight down, left on +X.
    for (side, sign) in [("Left", 1.0), ("Right", -1.0)] {
        for (a, b, dir, what) in [("Arm", "ForeArm", DVec3::X * sign, "along the X axis"), ("ForeArm", "Hand", DVec3::X * sign, "along the X axis"), ("UpLeg", "Leg", DVec3::NEG_Y, "straight down"), ("Leg", "Foot", DVec3::NEG_Y, "straight down")] {
            let (na, nb) = (format!("{side}{a}"), format!("{side}{b}"));
            if let (Some(pa), Some(pb)) = (at(g, &na), at(g, &nb)) {
                let off = angle_to(pb - pa, dir);
                if off > 15.0 {
                    warn(&mut status, &mut messages, &nb, format!("{na} should point {what} in the T-pose: it is {off:.0} degrees off."));
                }
            }
        }
        if let (Some(p), Some(h)) = (at(g, &format!("{side}UpLeg")), at(g, "Hips")) {
            if (p.x - h.x) * sign < 0.0 {
                let n = format!("{side}UpLeg");
                warn(&mut status, &mut messages, &n, format!("{n} is on the wrong side: the character should face +Z, left on +X."));
            }
        }
    }
    if let (Some(a), Some(b)) = (at(g, "Hips"), at(g, "Head")) {
        let off = angle_to(b - a, DVec3::Y);
        if off > 15.0 {
            warn(&mut status, &mut messages, "Head", format!("The back should be straight up in the T-pose: it is {off:.0} degrees off."));
        }
    }
    let red = status.values().any(|v| v == "red");
    let yellow = status.values().any(|v| v == "yellow");
    let word = if red { "Invalid" } else if yellow { "Valid, with warnings" } else { "Valid" };
    json!({"status": status, "messages": messages, "valid": !red, "summary": format!("Character definition: {word}")})
}

/// A stored stance slot: world place and rotation.
fn stance_get(g: &Graph, c: NodeId, i: usize) -> (DVec3, DVec3) {
    let d = g.node(c).unwrap().data();
    (d.vec3(c_slot(i) + 1), d.vec3(c_slot(i) + 2))
}

/// Turns each arm's stance about the shoulder so the upper arm lies along X, then about the elbow so the forearm does.
fn straighten_arms(g: &mut Graph, c: NodeId) -> CmdResult<usize> {
    use crate::transform::euler_to_matrix;
    let mut changed = 0;
    for (side, sign) in [("Left", 1.0), ("Right", -1.0)] {
        // Everything of this side from the arm out.
        let members: Vec<usize> = (0..SLOT_COUNT)
            .filter(|&i| {
                let n = &slot_names()[i];
                let tail = n.strip_prefix(side).or_else(|| n.strip_prefix("Leaf").and_then(|x| x.strip_prefix(side)));
                tail.is_some_and(|t| t.starts_with("Arm") || t.starts_with("ForeArm") || t.starts_with("Hand") || t.starts_with("InHand") || t.starts_with("FingerBase")) && slot_joint(g, c, i).is_some()
            })
            .collect();
        for (pivot, next, from_pivot) in [("Arm", "ForeArm", true), ("ForeArm", "Hand", false)] {
            let (Some(pi), Some(ni)) = (slot_index(&format!("{side}{pivot}")), slot_index(&format!("{side}{next}"))) else { continue };
            if slot_joint(g, c, pi).is_none() || slot_joint(g, c, ni).is_none() {
                continue;
            }
            let (p0, _) = stance_get(g, c, pi);
            let (n0, _) = stance_get(g, c, ni);
            let dir = (n0 - p0).normalize_or_zero();
            if dir == DVec3::ZERO {
                continue;
            }
            let turn = glam::DQuat::from_rotation_arc(dir, DVec3::X * sign);
            for &i in &members {
                let name = &slot_names()[i];
                let moves = from_pivot || !(name.contains("Arm") && !name.contains("ForeArm")) && i != pi || i == pi;
                if !moves {
                    continue;
                }
                let (t, r) = stance_get(g, c, i);
                let q = turn * glam::DQuat::from_mat4(&euler_to_matrix(r, RotateOrder::Xyz));
                let e = matrix_to_euler(&glam::DMat3::from_quat(q.normalize()), RotateOrder::Xyz);
                g.set_value(PlugRef::new(c, (c_slot(i) + 1) as i32), crate::plug::PlugValue::Vec3(p0 + turn * (t - p0)))?;
                g.set_value(PlugRef::new(c, (c_slot(i) + 2) as i32), crate::plug::PlugValue::Vec3(e))?;
            }
            changed = changed.max(members.len());
        }
    }
    Ok(changed)
}

// ---------------------------------------------------------------------------------------------------------------------
// Mirror matching and templates

fn swap_side(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (a, b) in [("Left", "Right"), ("left", "right"), ("L_", "R_"), ("l_", "r_"), ("_L", "_R"), ("_l", "_r")] {
        for (x, y) in [(a, b), (b, a)] {
            if name.contains(x) {
                out.push(name.replacen(x, y, 1));
            }
        }
    }
    out
}

/// Fills each empty slot from its opposite: by name with the side changed, else the joint nearest the mirrored place.
fn mirror_match(g: &mut Graph, c: NodeId) -> CmdResult<usize> {
    g.evaluate();
    let joints: Vec<NodeId> = g.nodes().into_iter().filter(|&n| is_joint(g, n)).collect();
    let mut n = 0;
    for i in 0..SLOT_COUNT {
        let m = mirror_slot(i);
        if m == i || slot_joint(g, c, m).is_some() {
            continue;
        }
        let Some(j) = slot_joint(g, c, i) else { continue };
        let name = g.path(j);
        let by_name = swap_side(&name).iter().find_map(|x| g.find(x).ok().flatten());
        let found = by_name.or_else(|| {
            let want = position_of(&world(g, j)) * DVec3::new(-1.0, 1.0, 1.0);
            let mut best: Option<(f64, NodeId)> = None;
            for &o in &joints {
                let d = (position_of(&world(g, o)) - want).length();
                if d < 1e-3 && best.is_none_or(|b| d < b.0) {
                    best = Some((d, o));
                }
            }
            best.map(|b| b.1)
        });
        if let Some(o) = found {
            set_slot(g, c, m, Some(o))?;
            n += 1;
        }
    }
    refresh_rig(g, c)?;
    Ok(n)
}

fn xml_attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let at = tag.find(&format!("{key}=\""))? + key.len() + 2;
    let end = tag[at..].find('"')? + at;
    Some(&tag[at..end])
}

/// Slot to joint name from a template: any element with key and value, or slot and joint, attributes. The reference's own template
/// layout is not documented, so ours is the simple one and this reads anything of that shape.
fn read_template(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for tag in text.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        let k = xml_attr(tag, "key").or(xml_attr(tag, "slot"));
        let v = xml_attr(tag, "value").or(xml_attr(tag, "joint"));
        if let (Some(k), Some(v)) = (k, v) {
            if !v.is_empty() {
                out.push((k.to_string(), v.to_string()));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// The standard skeleton

fn make_skeleton(s: &mut Session, a: &Args) -> CmdResult {
    let name = a.string("name", "Character1");
    let h = a.float("height", 170.0) / 170.0 * a.float("characterScale", 1.0);
    let spines = a.int("spineCount", 3).clamp(1, 10);
    let necks = a.int("neckCount", 1).clamp(0, 10);
    let shoulders = a.int("shoulderCount", 1).clamp(0, 2);
    let rolls = |k: &str| a.int(k, 0).clamp(0, 5);
    // Fingers and toes as the Skeleton tab picks them: which digits, how many bones each, and the base and in-hand ones.
    let digits = ["Thumb", "Index", "Middle", "Ring", "Pinky", "ExtraFinger"];
    let finger_flags = ["thumb", "index", "middle", "ring", "pinky", "extraFinger"];
    let toe_flags = ["footThumb", "toeIndex", "toeMiddle", "toeRing", "toePinky", "extraToe"];
    let any_finger = a.bool("fingers");
    let fingers: Vec<bool> = finger_flags.iter().enumerate().map(|(k, f)| a.has(f).then(|| a.bool(f)).unwrap_or(any_finger && k < 5)).collect();
    let toes: Vec<bool> = toe_flags.iter().map(|f| a.bool(f)).collect();
    let finger_bones = a.int("fingerBones", 3).clamp(1, 4);
    let toe_bones = a.int("toeBones", 3).clamp(1, 4);
    let mut out: Vec<String> = Vec::new();
    let mut slots: BTreeMap<String, String> = BTreeMap::new();
    let mut joint = |s: &mut Session, slot: &str, parent: Option<&str>, p: [f64; 3]| -> CmdResult<String> {
        match parent {
            Some(x) => s.run("select", json!({"args": [x]}))?,
            None => s.run("select", json!({"clear": true}))?,
        };
        let n = format!("{name}_{slot}");
        let r = s.run("joint", json!({"position": [p[0] * h, p[1] * h, p[2] * h], "name": n, "radius": 3.0 * h}))?;
        let made = r.as_str().unwrap_or(&n).to_string();
        slots.insert(slot.to_string(), made.clone());
        out.push(made.clone());
        Ok(made)
    };
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let hips = joint(s, "Hips", None, [0.0, 95.0, 0.0])?;
    let mut last = hips.clone();
    for i in 0..spines {
        let slot = if i == 0 { "Spine".to_string() } else { format!("Spine{i}") };
        last = joint(s, &slot, Some(&last), [0.0, 95.0 + 45.0 * (i + 1) as f64 / spines as f64, 0.0])?;
    }
    let chest = last.clone();
    let mut top = chest.clone();
    for i in 0..necks {
        let slot = if i == 0 { "Neck".to_string() } else { format!("Neck{i}") };
        top = joint(s, &slot, Some(&top), [0.0, 146.0 + 9.0 * i as f64 / necks as f64, 0.0])?;
    }
    joint(s, "Head", Some(&top), [0.0, 158.0, 0.0])?;
    for (side, x) in [("Left", 1.0), ("Right", -1.0)] {
        let mut from = chest.clone();
        for k in 0..shoulders {
            let slot = if k == 0 { format!("{side}Shoulder") } else { format!("{side}ShoulderExtra") };
            from = joint(s, &slot, Some(&from), [x * (4.0 + 7.0 * k as f64), 142.0, 0.0])?;
        }
        let (pa, pf, ph) = ([x * 18.0, 142.0, 0.0], [x * 45.0, 142.0, -1.0], [x * 70.0, 142.0, 0.0]);
        let arm = joint(s, &format!("{side}Arm"), Some(&from), pa)?;
        let fore = joint(s, &format!("{side}ForeArm"), Some(&arm), pf)?;
        let hand = joint(s, &format!("{side}Hand"), Some(&fore), ph)?;
        // Roll bones, children of the bone they twist with, along it.
        for (seg, parent, a0, a1, flag) in [("Arm", &arm, pa, pf, "upperArmRolls"), ("ForeArm", &fore, pf, ph, "lowerArmRolls")] {
            let n = rolls(flag);
            for k in 1..=n {
                joint(s, &format!("Leaf{side}{seg}Roll{k}"), Some(parent), lerp(a0, a1, k as f64 / (n + 1) as f64))?;
            }
        }
        let mut base = hand.clone();
        if a.bool("fingerBase") {
            base = joint(s, &format!("{side}FingerBase"), Some(&hand), [x * 72.0, 142.0, 0.0])?;
        }
        for (k, d) in digits.iter().enumerate() {
            if !fingers[k] {
                continue;
            }
            let z = 3.0 - k as f64 * 1.5;
            let mut prev = base.clone();
            if a.bool("inHandBones") {
                prev = joint(s, &format!("{side}InHand{d}"), Some(&prev), [x * 73.0, 142.0, z])?;
            }
            for b in 1..=finger_bones {
                prev = joint(s, &format!("{side}Hand{d}{b}"), Some(&prev), [x * (74.0 + b as f64 * 2.5), 142.0, z])?;
            }
        }
        let (pu, pl, pft) = ([x * 9.0, 90.0, 0.0], [x * 9.0, 50.0, 1.0], [x * 9.0, 8.0, 0.0]);
        let up = joint(s, &format!("{side}UpLeg"), Some(&hips), pu)?;
        let leg = joint(s, &format!("{side}Leg"), Some(&up), pl)?;
        let foot = joint(s, &format!("{side}Foot"), Some(&leg), pft)?;
        for (seg, parent, a0, a1, flag) in [("UpLeg", &up, pu, pl, "upperLegRolls"), ("Leg", &leg, pl, pft, "lowerLegRolls")] {
            let n = rolls(flag);
            for k in 1..=n {
                joint(s, &format!("Leaf{side}{seg}Roll{k}"), Some(parent), lerp(a0, a1, k as f64 / (n + 1) as f64))?;
            }
        }
        let mut toe_from = foot.clone();
        if a.bool("toeBase") || toes.iter().all(|t| !t) {
            toe_from = joint(s, &format!("{side}ToeBase"), Some(&foot), [x * 9.0, 2.0, 12.0])?;
        }
        for (k, d) in digits.iter().enumerate() {
            if !toes[k] {
                continue;
            }
            let off = x * (12.0 - k as f64 * 1.2);
            let mut prev = toe_from.clone();
            if a.bool("inFootBones") {
                prev = joint(s, &format!("{side}InFoot{d}"), Some(&prev), [off, 2.0, 13.0])?;
            }
            for b in 1..=toe_bones {
                prev = joint(s, &format!("{side}Foot{d}{b}"), Some(&prev), [off, 1.5, 13.0 + b as f64 * 2.0])?;
            }
        }
    }
    s.run("select", json!({"args": [hips]}))?;
    if a.bool("character") {
        let c = new_character(s, &name)?;
        let g = &mut s.graph;
        g.evaluate();
        for (slot, j) in &slots {
            let (Some(i), Some(id)) = (slot_index(slot), g.find(j)?) else { continue };
            set_slot(g, c, i, Some(id))?;
        }
        refresh_rig(g, c)?;
    }
    Ok(json!(out))
}

// ---------------------------------------------------------------------------------------------------------------------
// The control rig: FK down the middle, IK hands and feet with pole vectors

fn at(g: &mut Graph, name: &str) -> Option<DVec3> {
    g.evaluate();
    let id = g.find(name).ok().flatten()?;
    Some(world(g, id).w_axis.truncate())
}

fn control(s: &mut Session, name: &str, at_p: DVec3, group: &str) -> CmdResult<String> {
    let r = s.run("spaceLocator", json!({"name": name}))?;
    let n = r.get(0).and_then(Value::as_str).unwrap_or(name).to_string();
    s.run("move", json!({"args": [n.clone()], "to": at_p.to_array()}))?;
    s.run("parent", json!({"args": [n.clone(), group]}))?;
    Ok(n)
}

fn rig_group(cname: &str) -> String {
    format!("{cname}_Ctrl_Reference")
}

pub(crate) fn has_control_rig(g: &Graph, c: NodeId) -> bool {
    control_set(g, c).is_some() || g.find(&rig_group(&g.path(c))).ok().flatten().is_some()
}

fn control_set(g: &Graph, c: NodeId) -> Option<NodeId> {
    g.destinations(&PlugRef::new(c, C_OUT_DEF as i32))
        .into_iter()
        .map(|plug| plug.node)
        .find(|&id| g.node(id).is_some_and(|node| node.ty().name == CONTROL_SET))
}

fn control_body_part(slot: &str) -> Option<u8> {
    // Slot and effector IDs from the public body-part query.
    const FIRST_SLOTS: [i8; 50] = [
        -1, 0, 4, 4, 4, 5, 5, 5, 1, 2, 2, 2, 3, 3, 3, 6, 4, 5, 2, 3, 6, 2, 3, 1, 1,
        1, 1, 1, 1, 1, 1, 1, 6, 6, 6, 6, 6, 6, 6, 6, 6, 4, 4, 5, 5, 2, 2, 3, 3, 0,
    ];
    if let Some(name) = slot.strip_suffix("Effector") {
        let id = EFFECTORS.iter().position(|&entry| entry == name)?;
        return Some(match id {
            0 => 0,
            1 | 5 | 11 | 16 => 4,
            2 | 6 | 12 | 17 => 5,
            3 | 7 | 13 | 18 => 2,
            4 | 8 | 14 | 19 => 3,
            9 | 10 => 1,
            15 => 6,
            20..=25 => 7,
            26..=31 => 8,
            32..=37 => 9,
            _ => 10,
        });
    }
    let id = slot_index(slot)?;
    match id {
        0..=49 => u8::try_from(FIRST_SLOTS[id]).ok(),
        50..=145 => Some(7 + ((id - 50) / 24) as u8),
        146..=169 => Some(7 + ((id - 146) / 6) as u8),
        170 => Some(2),
        171 => Some(3),
        _ => Some([4, 4, 5, 5, 2, 2, 3, 3][(id - 172) % 8]),
    }
}

fn attach_control(g: &mut Graph, set: NodeId, name: &str, slot: &str, effector: Option<usize>) -> CmdResult<()> {
    let id = g.find_node(name)?.id();
    let from = g.add_attr(id, control_message("ControlSet"))?;
    let to = match effector {
        Some(effector_id) => {
            g.add_attr(id, AttrDef {
                name: "effectorID".into(),
                short_name: "effectorID".into(),
                ty: PlugType::Int,
                default_value: PlugValue::Int(effector_id as i64),
                flags: flags::INPUT | flags::STORABLE,
                ..Default::default()
            })?;
            g.plug(&format!("{}.{slot}[0]", g.path(set)))?
        }
        None => g.plug(&format!("{}.{slot}", g.path(set)))?,
    };
    g.connect(&PlugRef::new(id, from as i32), &to, false)?;
    Ok(())
}

fn named_plug(g: &Graph, id: NodeId, attr: &str) -> CmdResult<PlugRef> {
    Ok(g.plug(&format!("{}.{attr}", g.path(id)))?)
}

fn link(g: &mut Graph, from: NodeId, output: &str, to: NodeId, input: &str) -> CmdResult<()> {
    g.connect(&named_plug(g, from, output)?, &named_plug(g, to, input)?, false)?;
    Ok(())
}

const RIG_NODES: [&str; 4] = ["poseReader", "fkWriter", "effectorFromCharacter", "ikWriter"];

fn owned_node(g: &Graph, set: NodeId, attr: &str) -> Option<NodeId> {
    named_plug(g, set, attr).ok().and_then(|p| g.source(&p)).map(|p| p.node)
}

fn build_writers(g: &mut Graph, c: NodeId, set: NodeId) -> CmdResult<()> {
    let solver = ensure_solver(g, c)?;
    let mut nodes = Vec::new();
    for (ty, attr) in ["HIKFK2State", "HIKState2FK", "HIKEffectorFromCharacter", "HIKState2Effector"].into_iter().zip(RIG_NODES) {
        let id = g.create_node(&crate::node::types::find(ty).unwrap(), &format!("{ty}1"), NO_NODE, true)?;
        g.add_attr(set, control_message(attr))?;
        link(g, id, "message", set, attr)?;
        nodes.push(id);
    }
    let (reader, fk, convert, ik) = (nodes[0], nodes[1], nodes[2], nodes[3]);
    for id in [reader, fk, convert] {
        link(g, c, "OutputCharacterDefinition", id, "InputCharacterDefinition")?;
    }
    // The native IK constraints solve the skeleton. Read that pose without a matrix feedback edge to its controls.
    for (i, slot) in slot_names().iter().enumerate() {
        if let Some(joint) = slot_joint(g, c, i) {
            link(g, joint, "worldMatrix", reader, &format!("{slot}GX"))?;
        }
    }
    link(g, reader, "OutputCharacterState", solver, "InputCharacterState")?;
    for id in [fk, convert] { link(g, solver, "OutputCharacterState", id, "InputCharacterState")?; }
    link(g, convert, "OutputEffectorState", ik, "InputEffectorState")?;
    Ok(())
}

pub(crate) fn restore_control_input(g: &mut Graph, c: NodeId) -> CmdResult<()> {
    if let Some(reader) = control_set(g, c).and_then(|set| owned_node(g, set, "poseReader")) {
        let solver = ensure_solver(g, c)?;
        link(g, reader, "OutputCharacterState", solver, "InputCharacterState")?;
    }
    Ok(())
}

fn rig_members(g: &Graph, set: NodeId) -> Vec<(NodeId, String, i32)> {
    g.connections().into_iter().filter(|(dest, src)| dest.node == set && g.attr(src).name == "ControlSet")
        .map(|(dest, src)| (src.node, g.attr(&dest).name.clone(), dest.element)).collect()
}

pub(crate) fn membership(g: &Graph, id: NodeId) -> Option<(NodeId, String)> {
    let plug = named_plug(g, id, "ControlSet").ok()?;
    let dest = g.destinations(&plug).into_iter().find(|d| g.node(d.node).is_some_and(|n| n.ty().name == CONTROL_SET))?;
    Some((dest.node, g.attr(&dest).name.clone()))
}

fn part_mask(slot: &str) -> u32 {
    control_body_part(slot).map_or(0, |part| 1 << part)
}

fn selected_mask(g: &Graph, set: NodeId) -> u32 {
    g.selection().iter().filter_map(|&id| membership(g, id)).filter(|(id, _)| *id == set)
        .fold(0, |mask, (_, slot)| mask | part_mask(&slot))
}

fn key_mode(s: &Session) -> i64 {
    s.option_vars.get("keyFullBody").and_then(Value::as_i64).unwrap_or(1)
}

pub fn selected_manip_rig(s: &Session) -> Option<NodeId> {
    if key_mode(s) == 3 { return None; }
    if !s.graph.selection().iter().any(|&id| membership(&s.graph, id).is_some()) { return None; }
    let character = current(s).and_then(|n| s.graph.find(&n).ok().flatten())?;
    control_set(&s.graph, character).filter(|&set| s.graph.selection().iter().any(|&id| membership(&s.graph, id).is_some_and(|m| m.0 == set)))
}

pub fn sync_selection(s: &mut Session) -> CmdResult<()> {
    if let Some(set) = selected_manip_rig(s) {
        let mask = if key_mode(s) == 2 { selected_mask(&s.graph, set) } else { 65535 };
        sync_controls(&mut s.graph, set, mask)?;
    }
    Ok(())
}

/// Resolve the HIK keying scope at the time of the event. A callback alone never authors a key.
pub(crate) fn prepare_key(s: &mut Session) -> Vec<PlugRef> {
    let mut sets = BTreeMap::new();
    let mode = match crate::anim_misc::active_filter().as_str() {
        "FullBody" => 1, "BodyPart" => 2, "NoKeyingGroups" => 3, _ => key_mode(s),
    };
    for &node in s.graph.selection() {
        if let Some((set, slot)) = membership(&s.graph, node) {
            *sets.entry(set).or_insert(0) |= part_mask(&slot);
        }
    }
    if sets.is_empty() { return Vec::new(); }
    s.graph.evaluate();
    let mut plugs = Vec::new();
    for (set, mask) in sets {
        for (node, slot, _) in rig_members(&s.graph, set) {
            if slot == "Reference" || (mode == 2 && part_mask(&slot) & mask == 0)
                || (mode == 3 && !s.graph.selection().contains(&node)) { continue; }
            for p in crate::anim::keyable_plugs(&s.graph, node) {
                if s.graph.attr(&p).name == "rotate" || (s.graph.attr(&p).name == "translate" &&
                    (slot.ends_with("Effector") || slot == "Hips" || slot == "HipsTranslation")) {
                    plugs.push(p);
                }
            }
        }
    }
    plugs
}

fn sync_controls(g: &mut Graph, set: NodeId, mask: u32) -> CmdResult<()> {
    use crate::transform::Transform;
    use crate::transform_ops::{rotated_euler, Space};
    g.evaluate();
    let mut poses = Vec::new();
    let character = named_plug(g, set, "InputCharacterDefinition").ok().and_then(|p| g.source(&p)).map(|p| p.node);
    for (id, slot, index) in rig_members(g, set) {
        if part_mask(&slot) & mask == 0 || index > 0 || !g.node(id).is_some_and(|n| n.ty().is_a("transform")) { continue; }
        let ik = slot.ends_with("Effector");
        let output = if ik { format!("{slot}GXM[0]") } else { format!("{slot}GX") };
        let pose = named_plug(g, id, "alternateGX").ok().and_then(|p| g.source(&p))
            .or_else(|| owned_node(g, set, if ik { "ikWriter" } else { "fkWriter" }).and_then(|w| named_plug(g, w, &output).ok()));
        let mut want = match pose {
            Some(p) => match g.value(&p)? { PlugValue::Matrix(m) => m, _ => continue },
            None => {
                // Rigs saved before state writers existed still carry skeleton and control membership.
                let bone = if ik { match slot.as_str() {
                    "LeftWristEffector" => "LeftHand", "RightWristEffector" => "RightHand",
                    "LeftAnkleEffector" => "LeftFoot", "RightAnkleEffector" => "RightFoot", _ => continue,
                } } else { &slot };
                let Some(joint) = character.and_then(|c| slot_index(bone).and_then(|i| slot_joint(g, c, i))) else { continue };
                world(g, joint)
            }
        };
        if let Ok(p) = named_plug(g, id, "rigBindOffset") {
            if let PlugValue::Matrix(offset) = g.stored_value(&p) { want *= *offset; }
        }
        let depth = std::iter::successors(Some(id), |&n| Some(g.parent(n)).filter(|&p| p != NO_NODE)).count();
        poses.push((depth, id, want, ik || slot == "Hips" || slot == "HipsTranslation"));
    }
    // Snapshot the entire solve before moving parents or feeding changed targets back into the IK constraints.
    poses.sort_by_key(|p| p.0);
    for (_, id, want, translate) in poses {
        let now = world(g, id);
        let delta = rotation_of(&want) * rotation_of(&now).inverse();
        let rotation = rotated_euler(g, id, &glam::DMat3::from_quat(delta), Space::World);
        let n = g.node(id).unwrap();
        let parent = n.matrix(Transform::PARENT_MATRIX);
        if !rotation.is_finite() || parent.determinant().abs() < 1e-12 { continue; }
        align_channels(g, id, Transform::ROTATE, rotation)?;
        if translate {
            let pos = position_of(&world(g, id));
            let v = g.node(id).unwrap().vec3(Transform::TRANSLATE) + parent.inverse().transform_vector3(position_of(&want) - pos);
            align_channels(g, id, Transform::TRANSLATE, v)?;
        }
    }
    Ok(())
}

fn align_channels(g: &mut Graph, id: NodeId, attr: usize, value: DVec3) -> CmdResult<()> {
    let old = g.node(id).unwrap().vec3(attr);
    for axis in 0..3 {
        let p = PlugRef::component(id, attr as i32, axis as i32);
        if !value[axis].is_finite() || (value[axis] - old[axis]).abs() <= 1e-10 || g.is_locked(&p) || g.source(&p.whole()).is_some() { continue; }
        match g.source(&p) {
            None => g.set_value(p, PlugValue::Float(value[axis]))?,
            Some(src) if crate::anim::is_curve(g, src.node) => g.hold_scalar(&p, value[axis]),
            _ => {}
        }
    }
    Ok(())
}

/// Returns the controls with the joint each answers to, parents first.
fn create_control_rig(s: &mut Session, cname: &str) -> CmdResult<Vec<(String, String)>> {
    let c = character(&s.graph, cname, "hikCreateControlRig")?;
    let slots = slots_of(&s.graph, c);
    if !slots.contains_key("Hips") {
        fail!("hikCreateControlRig: {cname} has no Hips");
    }
    let grp = rig_group(cname);
    let grp_result = s.run("group", json!({"empty": true, "name": grp}))?;
    let grp = grp_result.as_str().unwrap_or(&grp).to_string();
    let set_type = crate::node::types::find(CONTROL_SET).unwrap();
    let set = s.graph.create_node(&set_type, &format!("{cname}_ControlRig"), NO_NODE, true)?;
    let definition = s.graph.plug(&format!("{}.InputCharacterDefinition", s.graph.path(set)))?;
    s.graph.connect(&PlugRef::new(c, C_OUT_DEF as i32), &definition, false)?;
    attach_control(&mut s.graph, set, &grp, "Reference", None)?;
    let mut made = vec![(grp.clone(), String::new())];
    let mut parent_ctrl = grp.clone();
    let mut order = vec!["Hips".to_string(), "Spine".to_string()];
    for i in 1..=9 {
        order.push(format!("Spine{i}"));
    }
    order.push("Neck".into());
    order.push("Head".into());
    for slot in order {
        let Some(j) = slots.get(&slot).cloned() else { continue };
        let Some(p) = at(&mut s.graph, &j) else { continue };
        let ctrl = control(s, &format!("{cname}_Ctrl_{slot}"), p, &parent_ctrl)?;
        attach_control(&mut s.graph, set, &ctrl, &slot, None)?;
        if slot == "Hips" {
            s.run("parentConstraint", json!({"args": [ctrl.clone(), j.clone()], "maintainOffset": true}))?;
        } else {
            s.run("orientConstraint", json!({"args": [ctrl.clone(), j.clone()], "maintainOffset": true}))?;
        }
        made.push((ctrl.clone(), j));
        parent_ctrl = ctrl;
    }
    let hips_ctrl = format!("{cname}_Ctrl_Hips");
    for side in ["Left", "Right"] {
        for (root, mid, end, eff, pole_dir) in [("Arm", "ForeArm", "Hand", "HandEffector", DVec3::NEG_Z), ("UpLeg", "Leg", "Foot", "AnkleEffector", DVec3::Z)] {
            let (Some(r), Some(m), Some(e)) = (slots.get(&format!("{side}{root}")), slots.get(&format!("{side}{mid}")), slots.get(&format!("{side}{end}"))) else { continue };
            let (r, m, e) = (r.clone(), m.clone(), e.clone());
            let (Some(pe), Some(pm)) = (at(&mut s.graph, &e), at(&mut s.graph, &m)) else { continue };
            let ctrl = control(s, &format!("{cname}_Ctrl_{side}{eff}"), pe, &grp)?;
            let slot = format!("{side}{}", if root == "Arm" { "Wrist" } else { "Ankle" });
            let id = EFFECTORS.iter().position(|&entry| entry == slot).unwrap();
            attach_control(&mut s.graph, set, &ctrl, &format!("{slot}Effector"), Some(id))?;
            let pole = control(s, &format!("{cname}_Ctrl_{side}{mid}Pole"), pm + pole_dir * 30.0, &grp)?;
            let h = s.run("ikHandle", json!({"startJoint": r, "endEffector": e.clone(), "solver": "ikRPsolver", "name": format!("{cname}_{side}{end}IK")}))?;
            let hn = h.get(0).and_then(Value::as_str).unwrap_or("").to_string();
            s.run("parent", json!({"args": [hn.clone(), ctrl.clone()]}))?;
            s.run("poleVectorConstraint", json!({"args": [pole.clone(), hn]}))?;
            s.run("orientConstraint", json!({"args": [ctrl.clone(), e.clone()], "maintainOffset": true}))?;
            if root == "Arm" {
                s.run("parent", json!({"args": [pole.clone(), hips_ctrl.clone()]}))?;
            }
            made.push((ctrl, e));
        }
    }
    build_writers(&mut s.graph, c, set)?;
    for (ctrl, joint) in &made {
        if joint.is_empty() { continue; }
        let id = s.graph.find_node(ctrl)?.id();
        let joint = s.graph.find_node(joint)?.id();
        let offset = world(&mut s.graph, joint).inverse() * world(&mut s.graph, id);
        let attr = s.graph.add_attr(id, AttrDef { name: "rigBindOffset".into(), short_name: "rigBindOffset".into(),
            ty: PlugType::Matrix, default_value: PlugValue::Matrix(DMat4::IDENTITY), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, ..Default::default() })?;
        s.graph.set_value(PlugRef::new(id, attr as i32), PlugValue::Matrix(offset))?;
    }
    s.run("select", json!({"args": [grp]}))?;
    Ok(made)
}

fn constraints_on(g: &Graph, joint: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    for (d, src) in g.connections() {
        if d.node == joint && crate::rig::CONSTRAINT_TYPES.contains(&g.node(src.node).map(|n| n.ty().name.as_str()).unwrap_or("")) && !out.contains(&src.node) {
            out.push(src.node);
        }
    }
    out
}

fn delete_control_rig(s: &mut Session, cn: &str) -> CmdResult<()> {
    let c = character(&s.graph, cn, "hikDeleteControlRig")?;
    let set = control_set(&s.graph, c);
    let joints: Vec<String> = slots_of(&s.graph, c).into_values().collect();
    let mut doomed = Vec::new();
    for j in &joints {
        if let Some(id) = s.graph.find(j)? {
            doomed.extend(constraints_on(&s.graph, id));
        }
    }
    for d in doomed {
        if s.graph.node(d).is_some() {
            let p = s.graph.path(d);
            s.run("delete", json!({"args": [p]}))?;
        }
    }
    let grp = set
        .and_then(|id| s.graph.plug(&format!("{}.Reference", s.graph.path(id))).ok())
        .and_then(|plug| s.graph.source(&plug))
        .map(|plug| s.graph.path(plug.node))
        .unwrap_or_else(|| rig_group(cn));
    if s.graph.find(&grp)?.is_some() {
        s.run("delete", json!({"args": [grp]}))?;
    }
    if let Some(set) = set {
        for attr in RIG_NODES {
            if let Some(node) = owned_node(&s.graph, set, attr) { s.graph.delete_node(node)?; }
        }
        let name = s.graph.path(set);
        s.run("delete", json!({"args": [name]}))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Baking

fn bake_range(s: &mut Session, a: &Args) -> CmdResult<(f64, f64)> {
    let r = crate::anim::range();
    let _ = s;
    Ok(crate::anim::time_range(a)?.filter(|x| x.0.is_finite() && x.1.is_finite()).unwrap_or((r.min, r.max)))
}

fn euler_filter(s: &mut Session, plugs: &[Value]) {
    let curves: Vec<String> = plugs.iter().filter_map(Value::as_str).filter(|p| p.contains(".r")).filter_map(|p| s.graph.plug(p).ok()).filter_map(|p| crate::anim::curve_of(&s.graph, &p)).map(|c| s.graph.path(c)).collect();
    if !curves.is_empty() {
        let _ = s.run("filterCurve", json!({"args": curves}));
    }
}

/// Keys the character's joints with what they evaluate to, and takes them off the solver.
fn bake_to_skeleton(s: &mut Session, a: &Args) -> CmdResult {
    let (_, c) = the_character(s, a, "hikBakeToSkeleton")?;
    let (t0, t1) = bake_range(s, a)?;
    let joints: Vec<String> = slots_of(&s.graph, c).into_iter().filter(|(k, _)| k != "Reference").map(|(_, v)| v).collect();
    let mut plugs: Vec<Value> = Vec::new();
    for j in &joints {
        for n in ["translateX", "translateY", "translateZ", "rotateX", "rotateY", "rotateZ"] {
            plugs.push(json!(format!("{j}.{n}")));
        }
    }
    s.graph.open_chunk("Bake to Skeleton");
    let r = (|| -> CmdResult<Value> {
        let r = s.run("bakeResults", json!({"args": plugs.clone(), "time": format!("{t0}:{t1}"), "sampleBy": a.float("sampleBy", 1.0)}))?;
        release_after_bake(&mut s.graph, c)?;
        // Control rig constraints give way too.
        let doomed: Vec<NodeId> = joints.iter().filter_map(|j| s.graph.find(j).ok().flatten()).flat_map(|id| constraints_on(&s.graph, id)).collect();
        for d in doomed {
            if s.graph.node(d).is_some() {
                let p = s.graph.path(d);
                s.run("delete", json!({"args": [p]}))?;
            }
        }
        if a.get("eulerFilter").and_then(Value::as_bool).unwrap_or(true) {
            euler_filter(s, &plugs);
        }
        Ok(r)
    })();
    s.graph.close_chunk();
    r
}

/// Samples the retarget, builds a control rig on the joints, and keys its controls to the same motion.
fn bake_to_control_rig(s: &mut Session, a: &Args) -> CmdResult {
    let (cn, c) = the_character(s, a, "hikBakeToControlRig")?;
    let (t0, t1) = bake_range(s, a)?;
    let by = a.float("sampleBy", 1.0).max(1e-3);
    let now = crate::anim::frame(&s.graph);
    let ids: Vec<(String, NodeId)> = slots_of(&s.graph, c).into_iter().filter_map(|(k, v)| s.graph.find(&v).ok().flatten().map(|id| (k, id))).collect();
    let mut frames: Vec<(f64, BTreeMap<NodeId, DMat4>)> = Vec::new();
    let mut t = t0;
    while t <= t1 + 1e-9 {
        crate::anim::set_frame(&mut s.graph, t);
        s.graph.evaluate();
        let mut m = BTreeMap::new();
        for (_, id) in &ids {
            m.insert(*id, world(&mut s.graph, *id));
        }
        frames.push((t, m));
        t += by;
    }
    crate::anim::set_frame(&mut s.graph, now);
    s.graph.open_chunk("Bake to Control Rig");
    let r = (|| -> CmdResult<Value> {
        set_source(s, &cn, "None")?;
        s.graph.evaluate();
        if has_control_rig(&s.graph, c) {
            delete_control_rig(s, &cn)?;
        }
        let made = create_control_rig(s, &cn)?;
        s.graph.evaluate();
        // Each control's offset from its joint as built; controls are turned by nothing yet.
        let mut rows: Vec<(NodeId, NodeId, DMat4)> = Vec::new();
        for (ctrl, joint) in &made {
            if joint.is_empty() {
                continue;
            }
            let (Some(cid), Some(jid)) = (s.graph.find(ctrl)?, s.graph.find(joint)?) else { continue };
            let off = world(&mut s.graph, jid).inverse() * world(&mut s.graph, cid);
            rows.push((cid, jid, off));
        }
        for (t, poses) in &frames {
            let mut placed: BTreeMap<NodeId, DMat4> = BTreeMap::new();
            for &(cid, jid, off) in &rows {
                let Some(w) = poses.get(&jid) else { continue };
                let want = *w * off;
                placed.insert(cid, want);
                let up = s.graph.parent(cid);
                let parent = placed.get(&up).copied().unwrap_or_else(|| world(&mut s.graph, up));
                let local = parent.inverse() * want;
                let e = matrix_to_euler(&glam::DMat3::from_quat(rotation_of(&local)), RotateOrder::Xyz);
                let p = position_of(&local);
                let name = s.graph.path(cid);
                for (ch, v) in [("tx", p.x), ("ty", p.y), ("tz", p.z), ("rx", e.x), ("ry", e.y), ("rz", e.z)] {
                    s.run("setKeyframe", json!({"args": [format!("{name}.{ch}")], "time": *t, "value": v}))?;
                }
            }
        }
        Ok(json!(made.len()))
    })();
    s.graph.close_chunk();
    r
}

include!("hik_commands.rs");
