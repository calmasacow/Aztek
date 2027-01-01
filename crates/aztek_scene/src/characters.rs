//! Character sets, clips and poses. A `character` node lists channels. `clip` moves their keys into a source clip kept
//! on a `clipLibrary` and schedules it on a `clipScheduler`; each member channel then reads the schedule through a small
//! node of its own (`clipChannel`). `pose` keeps values on the library.
//!
//! The reference routes these through the character node's value arrays and one scheduler output per channel. Array elements
//! can't drive plugs in this graph, hence the per-channel node.

use std::any::Any;
use std::sync::Arc;

use aztek_ops::{fail, objects, ArgType, Args, CmdResult, Commands};
use serde_json::{json, Map, Value};

use crate::anim::{self, f, query_flags, queried, Cmd, Keys};
use crate::graph::Graph;
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::rig::{data_attr, json_of, set_json};
use crate::session::Session;
use crate::transform::DagNode;

// character: which node each member is on comes from a connection, so it follows renames; which attr from the list.
const MEMBER_OBJECTS: usize = 0;
const MEMBER_ATTRS: usize = 1;
// The links run from the library and scheduler to the character: they drive its members, and the members feed it.
const LINK_LIBRARY: usize = 2;
const LINK_SCHEDULER: usize = 3;
/// Sub-characters: each one's message, connected in.
const SUB_CHARACTERS: usize = 4;
/// The members marked as offset objects (character -addOffsetObject), by name.
const OFFSET_OBJECTS: usize = 5;
/// character -text.
const ANNOTATION: usize = 6;
/// The characterOffset node's message, when the character has a root.
const OFFSET_LINK: usize = 7;

const LIB_SOURCES: usize = 0;
const LIB_POSES: usize = 1;
/// A library imported on its own, without a character: its channel plug names, by clip element.
const LIB_CHANNELS: usize = 2;

const SCHED_CLIPS: usize = 0;

const CH_SCHEDULE: usize = 0;
const CH_SOURCES: usize = 1;
const CH_MEMBER: usize = 2;
const CH_BASE: usize = 3;
const CH_REST: usize = 4;
const CH_OUTPUT: usize = 5;

/// A clip's value for a member at a frame, with its scale and cycles.
fn clip_value(clip: &Value, keys: &Keys, t: f64) -> f64 {
    let n = |k: &str, d: f64| clip.get(k).and_then(Value::as_f64).unwrap_or(d);
    let (start, ss, se, scale) = (n("start", 1.0), n("sourceStart", 1.0), n("sourceEnd", 1.0), n("scale", 1.0).abs().max(1e-6));
    let (pre, post) = (n("preCycle", 0.0), n("postCycle", 1.0).max(1.0));
    let span = (se - ss).max(1e-9);
    let local = (t - start) / scale;
    let wrapped = if span <= 1e-9 {
        0.0
    } else if local < 0.0 {
        if pre > 0.0 {
            local.max(-pre * span).rem_euclid(span)
        } else {
            0.0
        }
    } else if local >= span * post {
        // Holds its last value past the end of its last cycle.
        span
    } else if post > 1.0 {
        local.rem_euclid(span)
    } else {
        local.min(span)
    };
    keys.eval_inside(ss + wrapped, keys.weighted) * n("weight", 1.0)
}

fn clip_span(clip: &Value) -> (f64, f64) {
    let n = |k: &str, d: f64| clip.get(k).and_then(Value::as_f64).unwrap_or(d);
    let (start, scale, span) = (n("start", 1.0), n("scale", 1.0).abs(), n("sourceEnd", 1.0) - n("sourceStart", 1.0));
    (start - n("preCycle", 0.0) * span * scale, start + span * scale * n("postCycle", 1.0).max(1.0))
}

fn usable(clip: &Value) -> bool {
    clip.get("enabled").and_then(Value::as_bool).unwrap_or(true) && !clip.get("mute").and_then(Value::as_bool).unwrap_or(false)
}

#[derive(Clone, Debug)]
struct ClipCurveRef {
    character: NodeId,
    library: NodeId,
    source: String,
    member: i32,
}

/// A selected scheduled clip, as the Trax Editor's selection names it.
#[derive(Clone, Debug)]
pub struct TraxClipRef {
    pub character: NodeId,
    pub character_path: String,
    pub clip_name: String,
    pub source: String,
    pub index: usize,
}

/// One source-clip curve exposed to the Graph Editor, with every selected clip that plays it.
#[derive(Clone, Debug)]
pub struct ClipCurveEntry {
    pub character: NodeId,
    pub plug: PlugRef,
    pub curve: NodeId,
    pub clips: Vec<String>,
    pub source: String,
    pub source_start: f64,
    pub source_end: f64,
}

/// The animation curve's keys in a source clip keep their weighted flag beside the key list.
fn source_curve_json(k: &Keys) -> Value {
    let mut v = crate::plug::Data::to_json(k);
    v["weighted"] = json!(k.weighted);
    v
}

fn source_keys_json(k: &Value) -> Keys {
    let mut keys = Keys::from_json(k);
    if let Some(w) = k.get("weighted").and_then(Value::as_bool) {
        keys.weighted = w;
    }
    keys
}

const CLIP_CURVE_ATTR: &str = "clipCurveData";

fn clip_curve_ref(g: &Graph, id: NodeId) -> Option<ClipCurveRef> {
    let n = g.node(id)?;
    let at = n.ty().attr_index(CLIP_CURVE_ATTR)?;
    let raw = n.data().string(at);
    let v: Value = serde_json::from_str(raw).ok()?;
    Some(ClipCurveRef {
        character: v.get("character")?.as_u64()? as NodeId,
        library: v.get("library")?.as_u64()? as NodeId,
        source: v.get("source")?.as_str()?.to_string(),
        member: v.get("member")?.as_i64()? as i32,
    })
}

pub fn is_clip_curve(g: &Graph, id: NodeId) -> bool {
    clip_curve_ref(g, id).is_some()
}

/// The canonical id of a hidden clip curve: ["character path", source clip, member] with the clip: prefix.
pub fn clip_curve_identity(g: &Graph, id: NodeId) -> Option<String> {
    let r = clip_curve_ref(g, id)?;
    Some(format!("clip:{}", json!([g.path(r.character), r.source, r.member])))
}

/// The member channel a clip curve edits in the character, when its member is still there.
pub fn clip_curve_plug(g: &Graph, id: NodeId) -> Option<PlugRef> {
    let r = clip_curve_ref(g, id)?;
    if !is_character(g, r.character) {
        return None;
    }
    let m = member_list(g, r.character).into_iter().find(|m| m.0 == r.member)?;
    member_plug(g, r.character, &m)
}

/// A clip curve's keys, read straight from its source clip.
pub fn clip_curve_keys(g: &Graph, id: NodeId) -> Option<Keys> {
    let r = clip_curve_ref(g, id)?;
    let lib = g.node(r.library)?;
    let sources = json_of(lib.data(), LIB_SOURCES);
    let entry = sources.get(&r.source)?.get("curves")?.get(&r.member.to_string())?;
    Some(source_keys_json(entry))
}

/// Writes a clip curve's keys back into its source clip, where the Trax Editor and clip playback read them.
pub fn write_clip_curve_keys(g: &mut Graph, id: NodeId, k: &Keys) -> CmdResult<()> {
    let Some(r) = clip_curve_ref(g, id) else { fail!("clip curve: {} is not a clip curve", g.path(id)) };
    if !is_character(g, r.character) {
        fail!("clip curve: its character is gone");
    }
    let mut sources = node_json(g, r.library, LIB_SOURCES);
    if !sources.get(&r.source).and_then(|x| x.get("curves")).is_some_and(Value::is_object) {
        fail!("clip curve: source clip {} is gone", r.source);
    }
    sources[&r.source]["curves"][&r.member.to_string()] = source_curve_json(k);
    set_json(g, r.library, LIB_SOURCES, sources)?;
    Ok(())
}

/// Finds the graph node standing for one source-clip curve.
fn clip_curve_node(g: &Graph, library: NodeId, source: &str, member: i32) -> Option<NodeId> {
    g.nodes().into_iter().find(|&id| {
        clip_curve_ref(g, id).is_some_and(|r| r.library == library && r.source == source && r.member == member)
    })
}

/// Keeps one hidden graph curve per source-clip curve, so the Graph Editor's key commands can edit source clips.
pub fn sync_all_clip_curves(g: &mut Graph) {
    struct Want {
        character: NodeId,
        library: NodeId,
        source: String,
        member: i32,
        type_name: &'static str,
        name: String,
        weighted: bool,
        keys: Keys,
    }
    let mut wants: Vec<Want> = Vec::new();
    let chars: Vec<NodeId> = g.nodes().into_iter().filter(|&n| is_character(g, n)).collect();
    for c in chars {
        let Some(lib) = library_of(g, c) else { continue };
        let sources = node_json(g, lib, LIB_SOURCES);
        let Some(map) = sources.as_object() else { continue };
        for (src, info) in map {
            let Some(curves) = info.get("curves").and_then(Value::as_object) else { continue };
            for (mkey, kj) in curves {
                let Ok(member) = mkey.parse::<i32>() else { continue };
                let Some(m) = member_list(g, c).into_iter().find(|m| m.0 == member) else { continue };
                let Some(plug) = member_plug(g, c, &m) else { continue };
                let type_name = match g.attr(&plug).unit {
                    aztek_ops::units::Unit::Angle => "animCurveTA",
                    aztek_ops::units::Unit::Linear => "animCurveTL",
                    _ => "animCurveTU",
                };
                let a = g.attr(&plug);
                let attr_name = if plug.component >= 0 && a.ty == PlugType::Vec3 { a.child_names[plug.component as usize].clone() } else { a.name.clone() };
                let alias = g.node(plug.node).map(|n| n.name.rsplit('|').next().unwrap_or(&n.name).replace(':', "_")).unwrap_or_default();
                if wants.iter().any(|w| w.library == lib && w.source == *src && w.member == member) {
                    continue;
                }
                let keys = source_keys_json(kj);
                wants.push(Want {
                    character: c,
                    library: lib,
                    source: src.clone(),
                    member,
                    type_name,
                    name: format!("{src}_{alias}_{attr_name}"),
                    weighted: keys.weighted || keys.keys.iter().any(|x| x.in_weight != 1.0 || x.out_weight != 1.0),
                    keys,
                });
            }
        }
    }
    let existing: Vec<(NodeId, ClipCurveRef)> = g.nodes().into_iter().filter_map(|id| clip_curve_ref(g, id).map(|r| (id, r))).collect();
    let mut remove = Vec::new();
    for (id, r) in &existing {
        if !wants.iter().any(|w| w.library == r.library && w.source == r.source && w.member == r.member) {
            remove.push(*id);
        }
    }
    g.without_undo(|g| {
        for id in remove {
            let _ = g.delete_node(id);
        }
        for w in wants {
            if existing.iter().any(|(id, r)| g.node(*id).is_some() && r.library == w.library && r.source == w.source && r.member == w.member) {
                continue;
            }
            let Some(ty) = types::find(w.type_name) else { continue };
            let Ok(id) = g.create_node(&ty, &w.name, NO_NODE, true) else { continue };
            let marker = json!({"character": w.character, "library": w.library, "source": w.source, "member": w.member}).to_string();
            let attr = AttrDef {
                name: CLIP_CURVE_ATTR.into(),
                short_name: "ccd".into(),
                ty: PlugType::String,
                default_value: PlugValue::String(String::new()),
                flags: flags::INPUT | flags::STORABLE | flags::HIDDEN,
                doc: "The source-clip curve this node edits, as JSON.".into(),
                ..Default::default()
            };
            if let Ok(at) = g.add_attr(id, attr) {
                let _ = g.set_value(PlugRef::new(id, at as i32), PlugValue::String(marker));
            }
            let _ = g.set_value(PlugRef::new(id, anim::WEIGHTED as i32), PlugValue::Bool(w.weighted));
            let data: Arc<dyn crate::plug::Data> = Arc::new(w.keys);
            let _ = g.set_value(PlugRef::new(id, anim::KEYS as i32), PlugValue::Data(Some(data)));
        }
    });
}

fn char_clip_lookup(g: &Graph, c: NodeId, name: &str) -> Option<(usize, Value)> {
    let sched = scheduler_of(g, c)?;
    let clips = node_json(g, sched, SCHED_CLIPS);
    clips.as_array()?.iter().enumerate().find_map(|(i, clip)| (clip.get("name").and_then(Value::as_str) == Some(name)).then(|| (i, clip.clone())))
}

fn clip_ref_from_name(g: &Graph, character: &str, clip_name: &str) -> Option<TraxClipRef> {
    let c = if character.is_empty() {
        g.nodes().into_iter().find(|&c| is_character(g, c) && char_clip_lookup(g, c, clip_name).is_some())
    } else {
        g.find(character).ok().flatten().filter(|&c| is_character(g, c))
    }?;
    let (index, clip) = char_clip_lookup(g, c, clip_name)?;
    let source = clip.get("source").and_then(Value::as_str).unwrap_or("").to_string();
    Some(TraxClipRef { character: c, character_path: g.path(c), clip_name: clip_name.to_string(), source, index })
}

fn parse_trax_selection(raw: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let parsed = match raw {
        Value::String(s) => serde_json::from_str::<Value>(s).unwrap_or(Value::String(s.clone())),
        other => other.clone(),
    };
    let mut push_item = |v: &Value| match v {
        Value::Object(o) => {
            let ch = o.get("character").or_else(|| o.get("char")).or_else(|| o.get("path")).and_then(Value::as_str).unwrap_or("").to_string();
            let cl = o.get("clip").or_else(|| o.get("name")).and_then(Value::as_str);
            if let Some(cl) = cl {
                out.push((ch, cl.to_string()));
            }
        }
        Value::Array(a) => {
            let ch = a.first().and_then(Value::as_str).unwrap_or("").to_string();
            if let Some(cl) = a.get(1).and_then(Value::as_str) {
                out.push((ch, cl.to_string()));
            }
        }
        Value::String(s) => {
            if let Some((ch, cl)) = s.split_once('\t').or_else(|| s.split_once('|')) {
                out.push((ch.to_string(), cl.to_string()));
            } else {
                out.push((String::new(), s.to_string()));
            }
        }
        _ => {}
    };
    match &parsed {
        Value::Array(items) => {
            for item in items {
                push_item(item);
            }
        }
        other => push_item(other),
    }
    out
}

/// The clips selected in the Trax Editor, inferred from the UI's selection option variables. Only scheduled clips count,
/// as the reference's clipGraphEditor leaves out source clips.
pub fn selected_trax_clips(g: &Graph, s: &Session) -> Vec<TraxClipRef> {
    let mut pairs = s.option_vars.get("clipEditorSelectedClips").map(parse_trax_selection).unwrap_or_default();
    if pairs.is_empty() {
        if let Some(name) = s.option_vars.get("clipEditorHighlightedClip").and_then(Value::as_str) {
            pairs.push((String::new(), name.to_string()));
        }
    }
    let mut out: Vec<TraxClipRef> = Vec::new();
    for (ch, cl) in pairs {
        let Some(r) = clip_ref_from_name(g, &ch, &cl) else { continue };
        if !out.iter().any(|x| x.character == r.character && x.clip_name == r.clip_name) {
            out.push(r);
        }
    }
    out.sort_by(|a, b| a.character_path.cmp(&b.character_path).then(a.index.cmp(&b.index)).then(a.clip_name.cmp(&b.clip_name)));
    out
}

/// The source clip curves of the selected clips, paired with the clips that play each one.
pub fn selected_clip_curve_entries(g: &Graph, selected: &[TraxClipRef]) -> Vec<ClipCurveEntry> {
    let mut out: Vec<ClipCurveEntry> = Vec::new();
    for clip in selected {
        let c = clip.character;
        let Some(lib) = library_of(g, c) else { continue };
        let sources = node_json(g, lib, LIB_SOURCES);
        let Some(info) = sources.get(&clip.source) else { continue };
        let source_start = info.get("start").and_then(Value::as_f64).unwrap_or(0.0);
        let source_end = info.get("end").and_then(Value::as_f64).unwrap_or(0.0);
        let Some(curves) = info.get("curves").and_then(Value::as_object) else { continue };
        let mut keys: Vec<(i32, &Value)> = curves.iter().filter_map(|(k, v)| Some((k.parse::<i32>().ok()?, v))).collect();
        keys.sort_by_key(|(m, _)| *m);
        for (member, _) in keys {
            let Some(m) = member_list(g, c).into_iter().find(|m| m.0 == member) else { continue };
            let Some(plug) = member_plug(g, c, &m) else { continue };
            let Some(curve) = clip_curve_node(g, lib, &clip.source, member) else { continue };
            if let Some(entry) = out.iter_mut().find(|e| e.curve == curve) {
                if !entry.clips.contains(&clip.clip_name) {
                    entry.clips.push(clip.clip_name.clone());
                }
            } else {
                out.push(ClipCurveEntry {
                    character: c,
                    plug,
                    curve,
                    clips: vec![clip.clip_name.clone()],
                    source: clip.source.clone(),
                    source_start,
                    source_end,
                });
            }
        }
    }
    out
}

struct ClipChannel;

impl NodeBehavior for ClipChannel {
    fn compute(&mut self, ctx: &EvalContext, d: &mut NodeData) {
        let t = ctx.time * anim::fps();
        let r = t.round();
        let t = if (t - r).abs() < 1e-6 { r } else { t };
        let schedule = json_of(d, CH_SCHEDULE);
        let sources = json_of(d, CH_SOURCES);
        let member = d.int(CH_MEMBER).to_string();
        let clips: Vec<&Value> = schedule.as_array().map(|a| a.iter().filter(|c| usable(c)).collect()).unwrap_or_default();
        let keys_for = |c: &Value| -> Option<Keys> {
            let src = c.get("source").and_then(Value::as_str)?;
            sources.get(src)?.get("curves")?.get(&member).map(source_keys_json)
        };
        let soloed = clips.iter().any(|c| c.get("solo").and_then(Value::as_bool).unwrap_or(false));
        let playing: Vec<&&Value> = clips.iter().filter(|c| !soloed || c.get("solo").and_then(Value::as_bool).unwrap_or(false)).collect();
        // Absolute clips: the one playing on the highest track; between clips the last one to have finished holds, and
        // before them all the first. Relative clips add what they have moved from their start.
        let track = |c: &Value| c.get("track").and_then(Value::as_i64).unwrap_or(0);
        let relative = |c: &Value| c.get("relative").and_then(Value::as_bool).unwrap_or(false);
        let abs: Vec<&&&Value> = playing.iter().filter(|c| !relative(c)).collect();
        let active = abs.iter().filter(|c| {
            let (a, b) = clip_span(c);
            t >= a - 1e-9 && t <= b + 1e-9
        });
        let chosen = active
            .max_by(|x, y| (track(x), clip_span(x).0).partial_cmp(&(track(y), clip_span(y).0)).unwrap_or(std::cmp::Ordering::Equal))
            .or_else(|| abs.iter().filter(|c| clip_span(c).1 < t).max_by(|x, y| clip_span(x).1.total_cmp(&clip_span(y).1)))
            .or_else(|| abs.iter().min_by(|x, y| clip_span(x).0.total_cmp(&clip_span(y).0)));
        let mut value = match chosen.and_then(|c| keys_for(c).map(|k| (c, k))) {
            Some((c, k)) if !k.keys.is_empty() => Some(clip_value(c, &k, t)),
            _ => None,
        };
        // A blend between the chosen clip and another: from the earlier clip to the later one across their overlap,
        // or across the gap between them, each holding its end there.
        let name_of = |c: &Value| c.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(ch) = chosen {
            let me = name_of(ch);
            for x in abs.iter() {
                for b in x.get("blends").and_then(Value::as_array).into_iter().flatten() {
                    let other = b.get("clip").and_then(Value::as_str).unwrap_or("");
                    let Some(y) = abs.iter().find(|y| name_of(y) == other) else { continue };
                    if name_of(x) != me && other != me {
                        continue;
                    }
                    let (early, late) = if clip_span(x).0 <= clip_span(y).0 { (x, y) } else { (y, x) };
                    let (e_end, l_start) = (clip_span(early).1, clip_span(late).0);
                    let (lo, hi) = (e_end.min(l_start), e_end.max(l_start));
                    if hi - lo < 1e-9 || t < lo - 1e-9 || t > hi + 1e-9 {
                        continue;
                    }
                    let (Some(ke), Some(kl)) = (keys_for(early).filter(|k| !k.keys.is_empty()), keys_for(late).filter(|k| !k.keys.is_empty())) else { continue };
                    let w = ((t - lo) / (hi - lo)).clamp(0.0, 1.0);
                    value = Some((1.0 - w) * clip_value(early, &ke, t) + w * clip_value(late, &kl, t));
                }
            }
        }
        for c in playing.iter().filter(|c| relative(c)) {
            let (a, b) = clip_span(c);
            if t < a {
                continue;
            }
            if let Some(k) = keys_for(c).filter(|k| !k.keys.is_empty()) {
                let start = c.get("start").and_then(Value::as_f64).unwrap_or(a);
                value = Some(value.unwrap_or_else(|| d.float(CH_BASE).max(d.float(CH_REST))) + clip_value(c, &k, t.min(b)) - clip_value(c, &k, start));
            }
        }
        // Keys left outside a clip carry on where no clip has anything; otherwise the value it had.
        let out = value.unwrap_or_else(|| if d.bool(CH_REST + 2) { d.float(CH_BASE) } else { d.float(CH_REST) });
        d.set_output(CH_OUTPUT, PlugValue::Float(out));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct PlainNode;

impl NodeBehavior for PlainNode {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Scale a scheduled clip's timeline/source frames and source-clip keys when the scene is retimed, keeping the
/// character animation and every scheduled clip at the same seconds on the new timeline. Clip scale stays unchanged
/// because both timeline and source frames scale by the same ratio.
pub fn retime(g: &mut Graph, ratio: f64) {
    if !ratio.is_finite() || ratio <= 0.0 || (ratio - 1.0).abs() < 1e-12 {
        return;
    }
    let retime_keys = |value: &Value| -> Option<Value> {
        let mut keys = source_keys_json(value);
        for key in keys.keys.iter_mut() {
            key.t *= ratio;
            key.in_slope /= ratio;
            key.out_slope /= ratio;
        }
        Some(source_curve_json(&keys))
    };
    let libraries: Vec<NodeId> = g.nodes().into_iter().filter(|&id| g.node(id).is_some_and(|n| n.ty().name == "clipLibrary")).collect();
    for lib in libraries {
        let mut sources = node_json(g, lib, LIB_SOURCES);
        if let Some(object) = sources.as_object_mut() {
            for info in object.values_mut() {
                let Some(info) = info.as_object_mut() else { continue };
                for key in ["start", "end"] {
                    if let Some(v) = info.get(key).and_then(Value::as_f64) {
                        info.insert(key.into(), json!(v * ratio));
                    }
                }
                if let Some(curves) = info.get_mut("curves").and_then(Value::as_object_mut) {
                    for keys in curves.values_mut() {
                        if let Some(updated) = retime_keys(keys) {
                            *keys = updated;
                        }
                    }
                }
            }
        }
        let _ = set_json(g, lib, LIB_SOURCES, sources.clone());
        // Keep the hidden graph curve standing for each source-clip curve in step; key commands read and write the
        // library JSON through these nodes.
        if let Some(map) = sources.as_object() {
            for (source, info) in map {
                let Some(curves) = info.get("curves").and_then(Value::as_object) else { continue };
                for (member_key, keys_json) in curves {
                    let Ok(member) = member_key.parse::<i32>() else { continue };
                    let Some(curve) = clip_curve_node(g, lib, source, member) else { continue };
                    let mut keys = source_keys_json(keys_json);
                    let weighted = keys.weighted || keys.keys.iter().any(|x| x.in_weight != 1.0 || x.out_weight != 1.0);
                    keys.weighted = weighted;
                    let data: Arc<dyn crate::plug::Data> = Arc::new(keys);
                    let _ = g.set_value(PlugRef::new(curve, crate::anim::KEYS as i32), PlugValue::Data(Some(data)));
                    let _ = g.set_value(PlugRef::new(curve, crate::anim::WEIGHTED as i32), PlugValue::Bool(weighted));
                }
            }
        }
    }
    let schedulers: Vec<NodeId> = g.nodes().into_iter().filter(|&id| g.node(id).is_some_and(|n| n.ty().name == "clipScheduler")).collect();
    for sched in schedulers {
        let mut clips = node_json(g, sched, SCHED_CLIPS);
        if let Some(list) = clips.as_array_mut() {
            for clip in list {
                let Some(clip) = clip.as_object_mut() else { continue };
                for key in ["start", "sourceStart", "sourceEnd", "hold", "preHold", "postHold"] {
                    if let Some(v) = clip.get(key).and_then(Value::as_f64) {
                        clip.insert(key.into(), json!(v * ratio));
                    }
                }
            }
        }
        let _ = set_json(g, sched, SCHED_CLIPS, clips);
    }
}

pub fn is_character(g: &Graph, id: NodeId) -> bool {
    g.node(id).is_some_and(|n| n.ty().name == "character")
}

pub fn is_clip_channel(g: &Graph, id: NodeId) -> bool {
    g.node(id).is_some_and(|n| n.ty().name == "clipChannel")
}

fn member_list(g: &Graph, c: NodeId) -> Vec<(i32, String, i32)> {
    let Some(n) = g.node(c) else { return Vec::new() };
    json_of(n.data(), MEMBER_ATTRS)
        .as_array()
        .map(|v| v.iter().filter_map(|e| Some((e.get(0)?.as_i64()? as i32, e.get(1)?.as_str()?.to_string(), e.get(2)?.as_i64()? as i32))).collect())
        .unwrap_or_default()
}

fn member_plug(g: &Graph, c: NodeId, m: &(i32, String, i32)) -> Option<PlugRef> {
    let owner = g.source(&PlugRef::element(c, MEMBER_OBJECTS as i32, m.0))?.node;
    let at = g.node(owner)?.ty().attr_index(&m.1)? as i32;
    Some(if m.2 >= 0 { PlugRef::component(owner, at, m.2) } else { PlugRef::new(owner, at) })
}

/// The channels of a character. Members whose nodes have been deleted drop out.
pub fn member_plugs(g: &Graph, c: NodeId) -> Vec<PlugRef> {
    member_list(g, c).iter().filter_map(|m| member_plug(g, c, m)).collect()
}

/// Whether a plug is what an -at flag names: tx, translateX or translate.
pub fn plug_matches(g: &Graph, p: &PlugRef, name: &str) -> bool {
    let a = g.attr(p);
    if p.component >= 0 && a.ty == PlugType::Vec3 {
        let c = p.component as usize;
        return a.child_names[c] == name || a.child_short[c] == name || a.name == name || a.short_name == name;
    }
    a.name == name || a.short_name == name
}

fn character_arg(g: &Graph, name: &str, cmd: &str) -> CmdResult<NodeId> {
    match g.find(name)? {
        Some(id) if is_character(g, id) => Ok(id),
        _ => fail!("{cmd}: no character named {name}"),
    }
}

fn add_members(g: &mut Graph, c: NodeId, plugs: &[PlugRef]) -> CmdResult<usize> {
    let mut list = member_list(g, c);
    let existing = member_plugs(g, c);
    let mut n = 0;
    for p in plugs {
        if existing.contains(p) {
            continue;
        }
        // Cache providers such as cloth and rigidBody have no world matrix.
        let ty = g.node(p.node).unwrap().ty();
        let owner = if ty.dag { DagNode::WORLD_MATRIX } else if let Some(i) = ty.attr_index("message") {
            i
        } else {
            fail!("character: {} has no owner link", g.plug_name(p));
        };
        let elem = g.connect(&PlugRef::new(p.node, owner as i32), &PlugRef::new(c, MEMBER_OBJECTS as i32), false)?;
        let name = g.attr(p).name.clone();
        list.push((elem.element, name, p.component));
        n += 1;
    }
    let v: Vec<Value> = list.iter().map(|m| json!([m.0, m.1, m.2])).collect();
    set_json(g, c, MEMBER_ATTRS, json!(v))?;
    Ok(n)
}

fn remove_members(g: &mut Graph, c: NodeId, plugs: &[PlugRef]) -> CmdResult<usize> {
    let list = member_list(g, c);
    let mut keep = Vec::new();
    let mut n = 0;
    for m in list {
        if member_plug(g, c, &m).is_some_and(|p| plugs.contains(&p)) {
            let e = PlugRef::element(c, MEMBER_OBJECTS as i32, m.0);
            g.disconnect(&e);
            g.remove_element(&e)?;
            n += 1;
        } else {
            keep.push(json!([m.0, m.1, m.2]));
        }
    }
    set_json(g, c, MEMBER_ATTRS, json!(keep))?;
    Ok(n)
}

/// The channels the command's names mean: plugs as named, objects as their keyable channels less those excluded.
fn named_plugs(s: &Session, names: &[String], a: &Args) -> CmdResult<Vec<PlugRef>> {
    let g = &s.graph;
    let mut out = Vec::new();
    for n in names {
        if n.contains('.') {
            let p = g.plug(n)?;
            if g.attr(&p).ty == PlugType::Vec3 && p.component < 0 {
                out.extend((0..3).map(|c| PlugRef::component(p.node, p.attr, c)));
            } else {
                out.push(p);
            }
        } else {
            let Some(id) = g.find(n)? else { fail!("character: no object named {n}") };
            out.extend(anim::keyable_plugs(g, crate::dag::transform_of(g, id)));
        }
    }
    out.retain(|p| {
        let name = g.attr(p).name.clone();
        !((a.bool("excludeTranslate") && name.starts_with("translate"))
            || (a.bool("excludeRotate") && name.starts_with("rotate"))
            || (a.bool("excludeScale") && name.starts_with("scale"))
            || (a.bool("excludeVisibility") && name == "visibility")
            || (a.bool("excludeDynamic") && g.attr(p).has(flags::USER)))
    });
    Ok(out)
}

/// The characters directly inside one.
pub fn sub_characters(g: &Graph, c: NodeId) -> Vec<NodeId> {
    g.elements(&PlugRef::new(c, SUB_CHARACTERS as i32)).iter().filter_map(|e| g.source(e)).map(|p| p.node).filter(|&n| is_character(g, n)).collect()
}

/// The character a character is inside, if any.
fn parent_character(g: &Graph, c: NodeId) -> Option<NodeId> {
    let msg = g.node(c)?.ty().attr_index("message")? as i32;
    g.destinations(&PlugRef::new(c, msg)).into_iter().find(|d| is_character(g, d.node) && d.attr == SUB_CHARACTERS as i32).map(|d| d.node)
}

fn add_sub(g: &mut Graph, c: NodeId, sub: NodeId) -> CmdResult<()> {
    if sub == c || sub_characters(g, c).contains(&sub) {
        return Ok(());
    }
    // A character can't hold one it is inside.
    let mut up = Some(c);
    while let Some(x) = up {
        if x == sub {
            fail!("character: {} is inside {}", g.path(c), g.path(sub));
        }
        up = parent_character(g, x);
    }
    if let Some(old) = parent_character(g, sub) {
        remove_sub(g, old, sub)?;
    }
    let msg = g.node(sub).and_then(|n| n.ty().attr_index("message")).unwrap() as i32;
    g.connect(&PlugRef::new(sub, msg), &PlugRef::new(c, SUB_CHARACTERS as i32), false)?;
    Ok(())
}

fn remove_sub(g: &mut Graph, c: NodeId, sub: NodeId) -> CmdResult<()> {
    for e in g.elements(&PlugRef::new(c, SUB_CHARACTERS as i32)) {
        if g.source(&e).is_some_and(|p| p.node == sub) {
            g.disconnect(&e);
            g.remove_element(&e)?;
        }
    }
    Ok(())
}

/// Every channel a character holds, its sub-characters' too.
pub fn all_member_plugs(g: &Graph, c: NodeId) -> Vec<PlugRef> {
    let mut out = member_plugs(g, c);
    for sub in sub_characters(g, c) {
        out.extend(all_member_plugs(g, sub));
    }
    out
}

/// What a character's query lists: its channels as plugs, then its sub-characters.
fn member_names(g: &Graph, c: NodeId) -> Vec<String> {
    let mut out: Vec<String> = member_plugs(g, c).iter().map(|p| g.plug_name(p)).collect();
    out.extend(sub_characters(g, c).iter().map(|&x| g.path(x)));
    out
}

/// The character's own plug for a member, as the reference names it: linearValues, angularValues or unitlessValues
/// by the member's unit, numbered from 1 in the order members were added.
fn character_plug(g: &Graph, c: NodeId, p: &PlugRef) -> Option<(String, String)> {
    let mut counts = [0usize; 3];
    for m in member_plugs(g, c) {
        let (kind, long, short) = match g.attr(&m).unit {
            aztek_ops::units::Unit::Linear => (1, "linearValues", "lv"),
            aztek_ops::units::Unit::Angle => (2, "angularValues", "av"),
            _ => (0, "unitlessValues", "uv"),
        };
        counts[kind] += 1;
        if m == *p {
            return Some((format!("{long}[{}]", counts[kind]), format!("{short}[{}]", counts[kind])));
        }
    }
    None
}

/// The names given as members: characters as themselves, the rest as channels.
fn split_names(s: &Session, names: &[String], a: &Args) -> CmdResult<(Vec<PlugRef>, Vec<NodeId>)> {
    let g = &s.graph;
    let mut chars = Vec::new();
    let mut rest = Vec::new();
    for n in names {
        match g.find(n).ok().flatten() {
            Some(id) if !n.contains('.') && is_character(g, id) => chars.push(id),
            _ => rest.push(n.clone()),
        }
    }
    Ok((named_plugs(s, &rest, a)?, chars))
}

fn set_lists(s: &Session, first: &str, others: &[String]) -> CmdResult<Vec<Vec<String>>> {
    let g = &s.graph;
    let mut out = Vec::new();
    for n in std::iter::once(first.to_string()).chain(others.iter().cloned()) {
        let c = character_arg(g, &n, "character")?;
        out.push(all_member_plugs(g, c).iter().map(|p| g.plug_name(p)).collect());
    }
    Ok(out)
}

fn character(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    // The set operations: -union, -intersection, -subtract and -isIntersecting take the first character, the others
    // follow.
    for key in ["union", "intersection", "subtract", "isIntersecting"] {
        // After -q the flag is a switch and the characters are all named after it.
        let (first, others) = match a.get(key).and_then(Value::as_str) {
            Some(f) => (f.to_string(), names.clone()),
            None if a.bool("query") && queried(a, &[key]) && !names.is_empty() => (names[0].clone(), names[1..].to_vec()),
            None => continue,
        };
        let lists = set_lists(s, &first, &others)?;
        let mut acc = lists[0].clone();
        for l in &lists[1..] {
            match key {
                "union" => {
                    for x in l {
                        if !acc.contains(x) {
                            acc.push(x.clone());
                        }
                    }
                }
                "subtract" => acc.retain(|x| !l.contains(x)),
                _ => acc.retain(|x| l.contains(x)),
            }
        }
        if key == "isIntersecting" {
            return Ok(json!(lists.len() > 1 && !acc.is_empty()));
        }
        return Ok(json!(acc));
    }
    if a.bool("query") {
        // -q -mi before the character: the member at that index, or with a member named, its index.
        let index_value = a.get("memberIndex").filter(|v| !matches!(v, Value::Bool(_)));
        if index_value.is_some() || queried(a, &["memberIndex"]) {
            let cname = names.iter().find(|n| s.graph.find(n).ok().flatten().is_some_and(|id| is_character(&s.graph, id))).cloned();
            let Some(cname) = cname else { fail!("character: name the character") };
            let c = character_arg(&s.graph, &cname, "character")?;
            let list = member_names(&s.graph, c);
            if let Some(i) = index_value.and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|x| x.parse().ok()))) {
                return Ok(list.get(i as usize).map(|x| json!(x)).unwrap_or(Value::Null));
            }
            let named = names.iter().find(|n| **n != cname).cloned();
            let want = index_value.and_then(Value::as_str).map(str::to_string).or(named).unwrap_or_default();
            let want = want.as_str();
            let full = s.graph.plug(want).map(|p| s.graph.plug_name(&p)).unwrap_or_else(|_| want.to_string());
            return Ok(list.iter().position(|x| *x == full || x == want).map(|i| json!(i)).unwrap_or(json!(-1)));
        }
        // -q -cp member: the character's own plug for it; -q -ua member: that plug's alias, if one was given.
        if queried(a, &["characterPlug"]) || queried(a, &["userAlias"]) {
            let g = &s.graph;
            let mut out = Vec::new();
            for n in names.iter().chain(a.get("userAlias").and_then(Value::as_str).map(str::to_string).iter()) {
                let Ok(p) = g.plug(n) else { continue };
                let p = if g.attr(&p).ty == PlugType::Vec3 && p.component < 0 { PlugRef::component(p.node, p.attr, 0) } else { p };
                let Some(c) = g.nodes().into_iter().find(|&c| is_character(g, c) && member_plugs(g, c).contains(&p)) else { continue };
                let (long, short) = character_plug(g, c, &p).unwrap();
                if queried(a, &["userAlias"]) {
                    let alias = g.node(c).and_then(|n| n.aliases().iter().find(|(_, at)| **at == long || **at == short).map(|(al, _)| al.clone()));
                    out.push(alias.unwrap_or_default());
                } else {
                    out.push(format!("{}.{long}", g.path(c)));
                }
            }
            return Ok(if out.len() == 1 { json!(out[0]) } else { json!(out) });
        }
        let Some(name) = names.first() else { fail!("character: name the character") };
        let c = character_arg(&s.graph, name, "character")?;
        let g = &s.graph;
        let plugs = member_plugs(g, c);
        if queried(a, &["offsetNode"]) {
            return Ok(g.source(&PlugRef::new(c, OFFSET_LINK as i32)).map(|p| json!(g.path(p.node))).unwrap_or(json!("")));
        }
        if queried(a, &["addOffsetObject"]) {
            return Ok(json_of(g.node(c).unwrap().data(), OFFSET_OBJECTS).as_array().cloned().map(Value::Array).unwrap_or(json!([])));
        }
        if queried(a, &["text"]) {
            return Ok(json!(g.node(c).map(|n| n.data().string(ANNOTATION).to_string()).unwrap_or_default()));
        }
        if a.bool("nodesOnly") || queried(a, &["nodesOnly"]) {
            let mut nodes: Vec<String> = Vec::new();
            for p in &plugs {
                let n = g.path(p.node);
                if !nodes.contains(&n) {
                    nodes.push(n);
                }
            }
            for sub in sub_characters(g, c) {
                let n = g.path(sub);
                if !nodes.contains(&n) {
                    nodes.push(n);
                }
            }
            return Ok(json!(nodes));
        }
        if queried(a, &["attributes"]) {
            return Ok(json!(plugs.iter().map(|p| anim::channel_name(g, p)).collect::<Vec<_>>()));
        }
        if queried(a, &["library"]) {
            return Ok(library_of(g, c).map(|l| json!(g.path(l))).unwrap_or(Value::Null));
        }
        if queried(a, &["scheduler"]) {
            return Ok(scheduler_of(g, c).map(|l| json!(g.path(l))).unwrap_or(Value::Null));
        }
        return Ok(json!(member_names(g, c)));
    }
    if let Some(n) = a.get("isMember").and_then(Value::as_str) {
        let c = character_arg(&s.graph, n, "character")?;
        let (plugs, chars) = split_names(s, &names, a)?;
        let members = member_plugs(&s.graph, c);
        let subs = sub_characters(&s.graph, c);
        return Ok(json!((!plugs.is_empty() || !chars.is_empty()) && plugs.iter().all(|p| members.contains(p)) && chars.iter().all(|x| subs.contains(x))));
    }
    if let Some(n) = a.get("anyMember").and_then(Value::as_str) {
        let c = character_arg(&s.graph, n, "character")?;
        let (plugs, chars) = split_names(s, &objects(s, a), a)?;
        let members = member_plugs(&s.graph, c);
        let subs = sub_characters(&s.graph, c);
        return Ok(json!(plugs.iter().any(|p| members.contains(p)) || chars.iter().any(|x| subs.contains(x))));
    }
    if a.bool("edit") || a.has("addElement") || a.has("forceElement") || a.has("include") || a.has("remove") || a.has("clear") || a.has("flatten") || a.has("removeOffsetObject") || a.has("addOffsetObject") {
        // -text with -e names the character as the object.
        if let (Some(t), true) = (a.get("text").and_then(Value::as_str), a.bool("edit")) {
            let Some(n) = names.first() else { fail!("character: name the character") };
            let c = character_arg(&s.graph, n, "character")?;
            s.graph.set_value(PlugRef::new(c, ANNOTATION as i32), PlugValue::String(t.to_string()))?;
            return Ok(json!(s.graph.path(c)));
        }
    }
    for (flag, force, lenient) in [("addElement", false, false), ("forceElement", true, false), ("include", false, true)] {
        if let Some(n) = a.get(flag).and_then(Value::as_str) {
            let c = character_arg(&s.graph, n, "character")?;
            let (plugs, chars) = split_names(s, &objects(s, a), a)?;
            let g = &mut s.graph;
            let others: Vec<NodeId> = g.nodes().into_iter().filter(|&x| is_character(g, x) && x != c).collect();
            let mut take = Vec::new();
            for p in plugs {
                let holder = others.iter().copied().find(|&o| member_plugs(g, o).contains(&p));
                match holder {
                    // Characters share no channels: forcing takes them from the other one.
                    Some(o) if force => {
                        remove_members(g, o, &[p])?;
                        take.push(p);
                    }
                    Some(o) if lenient => {
                        if !a.bool("noWarnings") {
                            log::warn!("{} is already in {}; not added to {}.", g.plug_name(&p), g.path(o), g.path(c));
                        }
                    }
                    Some(o) => fail!("character: {} is already in {}", g.plug_name(&p), g.path(o)),
                    None => take.push(p),
                }
            }
            add_members(g, c, &take)?;
            for sub in chars {
                match add_sub(g, c, sub) {
                    Err(e) if lenient => {
                        if !a.bool("noWarnings") {
                            log::warn!("{e}");
                        }
                    }
                    r => r?,
                }
            }
            return Ok(json!(s.graph.path(c)));
        }
    }
    if let Some(n) = a.get("remove").and_then(Value::as_str) {
        let c = character_arg(&s.graph, n, "character")?;
        let (plugs, chars) = split_names(s, &objects(s, a), a)?;
        remove_members(&mut s.graph, c, &plugs)?;
        for sub in chars {
            remove_sub(&mut s.graph, c, sub)?;
        }
        return Ok(json!(s.graph.path(c)));
    }
    if let Some(n) = a.get("clear").and_then(Value::as_str) {
        let c = character_arg(&s.graph, n, "character")?;
        let plugs = member_plugs(&s.graph, c);
        remove_members(&mut s.graph, c, &plugs)?;
        for sub in sub_characters(&s.graph, c) {
            remove_sub(&mut s.graph, c, sub)?;
        }
        return Ok(json!(s.graph.path(c)));
    }
    // -flatten: the characters inside give up their members to this one.
    if let Some(n) = a.get("flatten").and_then(Value::as_str) {
        let c = character_arg(&s.graph, n, "character")?;
        let g = &mut s.graph;
        let mut stack = sub_characters(g, c);
        while let Some(sub) = stack.pop() {
            stack.extend(sub_characters(g, sub));
            let plugs = member_plugs(g, sub);
            remove_members(g, sub, &plugs)?;
            add_members(g, c, &plugs)?;
            for inner in sub_characters(g, sub) {
                remove_sub(g, sub, inner)?;
            }
            remove_sub(g, c, sub)?;
        }
        return Ok(json!(g.path(c)));
    }
    // -addOffsetObject / -removeOffsetObject: the selected members (or those named) as the character's offset objects.
    for (flag, add) in [("addOffsetObject", true), ("removeOffsetObject", false)] {
        let Some(n) = a.get(flag).and_then(Value::as_str) else { continue };
        let c = character_arg(&s.graph, n, "character")?;
        let g = &mut s.graph;
        let picked: Vec<String> = if names.is_empty() { g.selection().iter().map(|&i| g.path(crate::dag::transform_of(g, i))).collect() } else { names.clone() };
        let mut list: Vec<String> = json_of(g.node(c).unwrap().data(), OFFSET_OBJECTS).as_array().map(|v| v.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let members: Vec<NodeId> = all_member_plugs(g, c).iter().map(|p| p.node).collect();
        for o in picked {
            let Some(id) = g.find(&o)? else { fail!("character: no object named {o}") };
            let path = g.path(id);
            if add {
                if !members.contains(&id) {
                    fail!("character: {path} is not a member of {}", g.path(c));
                }
                if !list.contains(&path) {
                    list.push(path);
                }
            } else {
                list.retain(|x| *x != path);
            }
        }
        set_json(g, c, OFFSET_OBJECTS, json!(list))?;
        return Ok(json!(g.path(c)));
    }
    // -split: the items leave the named character for a new one.
    if let Some(n) = a.get("split").and_then(Value::as_str) {
        let from = character_arg(&s.graph, n, "character")?;
        let (plugs, chars) = split_names(s, &objects(s, a), a)?;
        let g = &mut s.graph;
        remove_members(g, from, &plugs)?;
        let t = types::find("character").unwrap();
        let c = g.create_node(&t, a.get("name").and_then(Value::as_str).unwrap_or("character1"), NO_NODE, true)?;
        add_members(g, c, &plugs)?;
        for sub in chars {
            remove_sub(g, from, sub)?;
            add_sub(g, c, sub)?;
        }
        return Ok(json!(g.path(c)));
    }
    let (plugs, chars) = if a.bool("empty") { (Vec::new(), Vec::new()) } else { split_names(s, &objects(s, a), a)? };
    if plugs.is_empty() && chars.is_empty() && !a.bool("empty") {
        fail!("character: name or select what goes in it, or use -em");
    }
    let t = types::find("character").unwrap();
    let g = &mut s.graph;
    let c = g.create_node(&t, a.get("name").and_then(Value::as_str).unwrap_or("character1"), NO_NODE, true)?;
    add_members(g, c, &plugs)?;
    for sub in chars {
        add_sub(g, c, sub)?;
    }
    if let Some(t) = a.get("text").and_then(Value::as_str) {
        g.set_value(PlugRef::new(c, ANNOTATION as i32), PlugValue::String(t.to_string()))?;
    }
    if let Some(root) = a.get("root").and_then(Value::as_str) {
        let Some(r) = g.find(root)? else { fail!("character: no object named {root}") };
        make_offset(g, c, r)?;
    }
    Ok(json!(g.path(c)))
}

// ---------------------------------------------------------------------------------------------------------------------
// characterOffset

const OFS_ACPT: usize = 0;
const OFS_ENABLE: usize = 1;
const OFS_IN_R: usize = 2;
const OFS_IN_T: usize = 3;
const OFS_INIT_T: usize = 4;
const OFS_OFF_R: usize = 5;
const OFS_OFF_ORDER: usize = 6;
const OFS_PIVOT: usize = 7;
const OFS_OFF_T: usize = 8;
const OFS_OUT_R: usize = 9;
const OFS_OUT_T: usize = 10;
const OFS_JOINT_ORIENT: usize = 11;
const OFS_PARENT_INV: usize = 12;
const OFS_PARENT: usize = 13;
const OFS_ORDER: usize = 14;
const OFS_CONTROL_PARENT: usize = 15;
const OFS_CONTROL_SCALE: usize = 16;

/// Redirects a root's motion: its rotation turned by the offset rotation about the pivot, then moved by the offset
/// translation less where the translation's driver started. Matrices taken as the root's parent space.
struct CharacterOffset;

impl NodeBehavior for CharacterOffset {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        use crate::transform::{euler_near, euler_to_matrix, RotateOrder};
        let (rin, tin) = (d.vec3(OFS_IN_R), d.vec3(OFS_IN_T));
        if !d.bool(OFS_ENABLE) {
            d.set_output(OFS_OUT_R, PlugValue::Vec3(rin));
            d.set_output(OFS_OUT_T, PlugValue::Vec3(tin));
            return;
        }
        let order = RotateOrder::from_index(d.int(OFS_ORDER));
        let jo = glam::DMat3::from_mat4(euler_to_matrix(d.vec3(OFS_JOINT_ORIENT), RotateOrder::from_index(0)));
        let off = glam::DMat3::from_mat4(euler_to_matrix(d.vec3(OFS_OFF_R), RotateOrder::from_index(d.int(OFS_OFF_ORDER))));
        // Into the parent's space and back: the offset is in world space.
        let parent = d.matrix(OFS_PARENT);
        let parent_inv = d.matrix(OFS_PARENT_INV);
        let control = if d.bool(OFS_ACPT) { d.matrix(OFS_CONTROL_PARENT) } else { glam::DMat4::IDENTITY };
        let scale = d.vec3(OFS_CONTROL_SCALE);
        let world_t = parent.transform_point3(tin);
        let pivot = control.transform_point3(d.vec3(OFS_PIVOT) * scale);
        let moved = off * (world_t - pivot) + pivot + control.transform_vector3(d.vec3(OFS_OFF_T) - d.vec3(OFS_INIT_T));
        let tout = parent_inv.transform_point3(moved);
        let pr = glam::DMat3::from_mat4(parent);
        let rot = jo * glam::DMat3::from_mat4(euler_to_matrix(rin, order));
        let world_r = pr * rot;
        let out_r = pr.inverse() * off * world_r;
        let local = jo.inverse() * out_r;
        let rout = euler_near(&local, order, rin);
        d.set_output(OFS_OUT_R, PlugValue::Vec3(rout));
        d.set_output(OFS_OUT_T, PlugValue::Vec3(tout));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn register_offset_type() {
    use aztek_ops::units::Unit;
    let v3 = |name: &str, short: &str, shorts: [&str; 3], default: f64, fl: u32, unit: Unit, doc: &str| {
        let mut a = crate::node::vec3_attr(name, short, glam::DVec3::splat(default), fl, doc);
        for (i, s) in shorts.iter().enumerate() {
            a.child_short[i] = s.to_string();
        }
        a.unit = unit;
        a
    };
    let io = flags::INPUT | flags::STORABLE;
    let ax = |b: &str| [format!("{b}x"), format!("{b}y"), format!("{b}z")];
    let sh = |b: &str| {
        let v = ax(b);
        [v[0].clone(), v[1].clone(), v[2].clone()]
    };
    fn s3(v: &[String; 3]) -> [&str; 3] {
        [v[0].as_str(), v[1].as_str(), v[2].as_str()]
    }
    let (rri, rti, itf, rrf, rpf, rtf, rro, rto, rjo, rcs) = (sh("rri"), sh("rti"), sh("itf"), sh("rrf"), [String::from("rppfx"), String::from("rppfy"), String::from("rppfz")], sh("rtf"), sh("rro"), sh("rto"), sh("rjo"), sh("rcs"));
    let mat = |name: &str, short: &str, doc: &str| AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Matrix, default_value: PlugValue::Matrix(glam::DMat4::IDENTITY), flags: io, doc: doc.into(), ..Default::default() };
    let enm = |name: &str, short: &str, doc: &str| AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Enum, default_value: PlugValue::Int(0), flags: io, enum_names: ["xyz", "yzx", "zxy", "xzy", "yxz", "zyx"].iter().map(|x| x.to_string()).collect(), doc: doc.into(), ..Default::default() };
    let boolean = |name: &str, short: &str, d: bool, fl: u32, doc: &str| AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Bool, default_value: PlugValue::Bool(d), flags: fl, doc: doc.into(), ..Default::default() };
    types::register_type(NodeType {
        name: "characterOffset".into(),
        icon: "chart-line".into(),
        doc: "Offsets a character's root: turns and moves its motion, as when redirecting a walk.".into(),
        own_attrs: vec![
            boolean("applyControlParentTransform", "acpx", false, io, "Take the offset control's parent matrix into account."),
            boolean("enable", "nabl", true, io | flags::KEYABLE, "The offset is on."),
            v3("inRootRotate", "rri", s3(&rri), 0.0, io, Unit::Angle, "The root's rotation before the offset."),
            v3("inRootTranslate", "rti", s3(&rti), 0.0, io, Unit::Linear, "The root's translation before the offset."),
            v3("initialOffsetRootTranslate", "itf", s3(&itf), 0.0, io, Unit::Linear, "Where the translation offset's driver starts."),
            v3("offsetRootRotate", "rrf", s3(&rrf), 0.0, io | flags::KEYABLE, Unit::Angle, "The rotation offset."),
            enm("offsetRootRotateOrder", "rfor", "The order the rotation offset applies in."),
            v3("offsetRootRotatePivot", "rpf", s3(&rpf), 0.0, io | flags::KEYABLE, Unit::Linear, "What the rotation offset turns about."),
            v3("offsetRootTranslate", "rtf", s3(&rtf), 0.0, io | flags::KEYABLE, Unit::Linear, "The translation offset."),
            v3("outRootRotate", "rro", s3(&rro), 0.0, flags::OUTPUT, Unit::Angle, "The root's rotation after the offset."),
            v3("outRootTranslate", "rto", s3(&rto), 0.0, flags::OUTPUT, Unit::Linear, "The root's translation after the offset."),
            v3("rootJointOrient", "rjo", s3(&rjo), 0.0, io, Unit::Angle, "The root joint's orient."),
            mat("rootParentInverseMatrix", "rpim", "The inverse of the root's parent matrix."),
            mat("rootParentMatrix", "rpm", "The root's parent matrix."),
            enm("rootRotateOrder", "rror", "The root's rotate order."),
            mat("rotateControlParentMatrix", "rcpm", "The rotate control's parent matrix."),
            v3("rotateControlScale", "rcs", s3(&rcs), 1.0, io, Unit::None, "The rotate control's scale."),
        ],
        create: Some(Arc::new(|| Box::new(CharacterOffset))),
        ..Default::default()
    })
    .expect("characterOffset");
}

/// character -root: a characterOffset between the root's channels and what drives them.
fn make_offset(g: &mut Graph, c: NodeId, root: NodeId) -> CmdResult<NodeId> {
    let t = types::find("characterOffset").unwrap();
    let o = g.create_node(&t, "characterOffset1", NO_NODE, true)?;
    let msg = g.node(o).and_then(|n| n.ty().attr_index("message")).unwrap() as i32;
    g.connect(&PlugRef::new(o, msg), &PlugRef::new(c, OFFSET_LINK as i32), false)?;
    let ty = g.node(root).unwrap().ty().clone();
    let at = |n: &str| ty.attr_index(n).map(|i| i as i32);
    let pairs = [("rotate", OFS_IN_R, OFS_OUT_R), ("translate", OFS_IN_T, OFS_OUT_T)];
    for (name, input, output) in pairs {
        let Some(a) = at(name) else { continue };
        let whole = PlugRef::new(root, a);
        let v = g.value(&whole)?;
        g.set_value(PlugRef::new(o, input as i32), v)?;
        // Whatever drove the channel now drives the offset's input.
        if let Some(src) = g.source(&whole) {
            g.disconnect(&whole);
            g.connect(&src, &PlugRef::new(o, input as i32), false)?;
        }
        for k in 0..3 {
            let comp = PlugRef::component(root, a, k);
            if let Some(src) = g.source(&comp) {
                g.disconnect(&comp);
                g.connect(&src, &PlugRef::component(o, input as i32, k), false)?;
            }
        }
        g.connect(&PlugRef::new(o, output as i32), &whole, true)?;
    }
    if let Some(a) = at("rotateOrder") {
        let v = g.value(&PlugRef::new(root, a))?;
        g.set_value(PlugRef::new(o, OFS_ORDER as i32), v)?;
    }
    if let Some(a) = at("jointOrient") {
        let v = g.value(&PlugRef::new(root, a))?;
        g.set_value(PlugRef::new(o, OFS_JOINT_ORIENT as i32), v)?;
    }
    for (name, dst) in [("parentMatrix", OFS_PARENT), ("parentInverseMatrix", OFS_PARENT_INV)] {
        if let Some(a) = at(name) {
            g.connect(&PlugRef::new(root, a), &PlugRef::new(o, dst as i32), false)?;
        }
    }
    Ok(o)
}

// ---------------------------------------------------------------------------------------------------------------------
// Clips

fn library_of(g: &Graph, c: NodeId) -> Option<NodeId> {
    g.source(&PlugRef::new(c, LINK_LIBRARY as i32)).map(|s| s.node)
}

fn scheduler_of(g: &Graph, c: NodeId) -> Option<NodeId> {
    g.source(&PlugRef::new(c, LINK_SCHEDULER as i32)).map(|s| s.node)
}

/// The library and scheduler of a character, made the first time.
fn ensure_clip_nodes(g: &mut Graph, c: NodeId) -> CmdResult<(NodeId, NodeId)> {
    let base = g.node(c).map(|n| n.name.clone()).unwrap_or_default();
    let lib = match library_of(g, c) {
        Some(l) => l,
        None => {
            let t = types::find("clipLibrary").unwrap();
            let l = g.create_node(&t, &format!("{base}Clips"), NO_NODE, true)?;
            g.connect(&PlugRef::new(l, LIB_SOURCES as i32), &PlugRef::new(c, LINK_LIBRARY as i32), false)?;
            set_json(g, l, LIB_SOURCES, json!({}))?;
            set_json(g, l, LIB_POSES, json!({}))?;
            l
        }
    };
    let sched = match scheduler_of(g, c) {
        Some(x) => x,
        None => {
            let t = types::find("clipScheduler").unwrap();
            let x = g.create_node(&t, &format!("{base}Scheduler"), NO_NODE, true)?;
            g.connect(&PlugRef::new(x, SCHED_CLIPS as i32), &PlugRef::new(c, LINK_SCHEDULER as i32), false)?;
            set_json(g, x, SCHED_CLIPS, json!([]))?;
            x
        }
    };
    Ok((lib, sched))
}

fn node_json(g: &Graph, id: NodeId, attr: usize) -> Value {
    g.node(id).map(|n| json_of(n.data(), attr)).unwrap_or(Value::Null)
}

fn unique_in(names: &[String], wanted: &str) -> String {
    if !names.iter().any(|n| n == wanted) {
        return wanted.to_string();
    }
    let stem = wanted.trim_end_matches(|c: char| c.is_ascii_digit());
    (1..).map(|i| format!("{stem}{i}")).find(|n| !names.iter().any(|x| x == n)).unwrap()
}

fn clip_names(g: &Graph, sched: NodeId) -> Vec<String> {
    node_json(g, sched, SCHED_CLIPS).as_array().map(|a| a.iter().filter_map(|c| c.get("name")?.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// Puts a channel node on each member that has none yet.
fn wire_channels(g: &mut Graph, c: NodeId, lib: NodeId, sched: NodeId) -> CmdResult<()> {
    let t = types::find("clipChannel").unwrap();
    for m in member_list(g, c) {
        let Some(p) = member_plug(g, c, &m) else { continue };
        if g.source(&p).is_some_and(|s| is_clip_channel(g, s.node)) {
            continue;
        }
        let name = format!("{}_{}_clip", g.node(p.node).map(|n| n.name.clone()).unwrap_or_default(), anim::channel_name(g, &p));
        let ch = g.create_node(&t, &name, NO_NODE, true)?;
        g.connect(&PlugRef::new(sched, SCHED_CLIPS as i32), &PlugRef::new(ch, CH_SCHEDULE as i32), false)?;
        g.connect(&PlugRef::new(lib, LIB_SOURCES as i32), &PlugRef::new(ch, CH_SOURCES as i32), false)?;
        g.set_value(PlugRef::new(ch, CH_MEMBER as i32), PlugValue::Int(m.0 as i64))?;
        let v = anim::plug_scalar(g, &p);
        g.set_value(PlugRef::new(ch, CH_REST as i32), PlugValue::Float(v))?;
        // Keys the clip didn't take stay in play under it.
        if let Some(src) = g.source(&p) {
            g.disconnect(&p);
            g.connect(&src, &PlugRef::new(ch, CH_BASE as i32), false)?;
            g.set_value(PlugRef::new(ch, CH_REST as i32 + 2), PlugValue::Bool(true))?;
        }
        g.connect(&PlugRef::new(ch, CH_OUTPUT as i32), &p, true)?;
    }
    Ok(())
}

/// A member's keys: on it, or under the clip channel that now reads through to them.
fn member_curve(g: &Graph, p: &PlugRef) -> Option<NodeId> {
    anim::curve_of(g, p).or_else(|| {
        let ch = g.source(p).or_else(|| g.source(&p.whole())).filter(|x| is_clip_channel(g, x.node))?;
        g.source(&PlugRef::new(ch.node, CH_BASE as i32)).map(|x| x.node).filter(|&c| anim::is_curve(g, c))
    })
}

/// setKeyframe -clip: a key on a member channel goes into the named clip's source curve, at the clip's own time for
/// the frame. False when the channel is in no character with that clip, so the key goes on the channel as usual.
pub(crate) fn key_in_clip(g: &mut Graph, p: &PlugRef, clip_name: &str, t: f64, value: Option<f64>, itt: anim::Tangent, ott: anim::Tangent) -> CmdResult<bool> {
    let chars: Vec<NodeId> = g.nodes().into_iter().filter(|&n| is_character(g, n)).collect();
    for c in chars {
        let Some(m) = member_list(g, c).into_iter().find(|m| member_plug(g, c, m) == Some(*p)) else { continue };
        let (Some(lib), Some(sched)) = (library_of(g, c), scheduler_of(g, c)) else { continue };
        let clips = node_json(g, sched, SCHED_CLIPS);
        let Some(clip) = clips.as_array().and_then(|v| v.iter().find(|x| x.get("name").and_then(Value::as_str) == Some(clip_name)).cloned()) else { continue };
        let n = |k: &str, d: f64| clip.get(k).and_then(Value::as_f64).unwrap_or(d);
        let local = n("sourceStart", 1.0) + (t - n("start", 1.0)) / n("scale", 1.0).abs().max(1e-6);
        let source = clip.get("source").and_then(Value::as_str).unwrap_or("").to_string();
        let mut sources = node_json(g, lib, LIB_SOURCES);
        let Some(entry) = sources.get_mut(&source).and_then(|x| x.get_mut("curves")).and_then(Value::as_object_mut) else { continue };
        let mut keys = entry.get(&m.0.to_string()).map(source_keys_json).unwrap_or_default();
        let v = match value {
            Some(v) => v,
            None => anim::plug_scalar(g, p) / n("weight", 1.0).max(1e-9),
        };
        match keys.keys.iter_mut().find(|k| (k.t - local).abs() < 1e-6) {
            Some(k) => k.v = v,
            None => keys.set(anim::Key::new(local, v, itt, ott)),
        }
        entry.insert(m.0.to_string(), source_curve_json(&keys));
        set_json(g, lib, LIB_SOURCES, sources)?;
        return Ok(true);
    }
    Ok(false)
}

// ---------------------------------------------------------------------------------------------------------------------
// Source clip animation as the Dope Sheet shows and edits it

/// The prefix of a source-clip curve id: the Dope Sheet uses these ids to show a selected clip's source curves in the
/// clip's own time and to write key edits back to the source.
pub const CLIP_CURVE_PREFIX: &str = "clip:";

/// A source-clip curve id: the character path, the source clip name and the member element, so clips sharing a source
/// resolve to the same curve and independent duplicates stay separate.
pub fn clip_curve_id(character: &str, source: &str, member: i32) -> String {
    format!("{}{}", CLIP_CURVE_PREFIX, json!([character, source, member]))
}

/// Splits a source-clip curve id back into its character path, source clip and member element.
pub fn parse_clip_curve_id(id: &str) -> Option<(String, String, i32)> {
    let rest = id.strip_prefix(CLIP_CURVE_PREFIX)?;
    let parts: Vec<Value> = serde_json::from_str(rest).ok()?;
    Some((parts.first()?.as_str()?.to_string(), parts.get(1)?.as_str()?.to_string(), parts.get(2)?.as_i64()? as i32))
}

/// The canonical clip curve id of a hidden clip curve node path, when the node carries the clip curve marker.
/// A Graph Editor copy records that node path, while a Dope Sheet copy records the canonical id; both paste in
/// either editor.
pub fn clip_curve_identity_from_path(g: &Graph, path: &str) -> Option<String> {
    let id = g.find(path).ok().flatten()?;
    let n = g.node(id)?;
    let at = n.ty().attr_index("clipCurveData")?;
    let v: Value = serde_json::from_str(&n.data().string(at)).ok()?;
    let character = v.get("character")?.as_u64()? as NodeId;
    g.node(character)?;
    Some(clip_curve_id(&g.path(character), v.get("source")?.as_str()?, v.get("member")?.as_i64()? as i32))
}

#[derive(Clone, Debug)]
struct DopeClipCurveRef {
    lib: NodeId,
    source: String,
    member: i32,
    char_node: NodeId,
}

fn resolve_clip_curve(g: &Graph, id: &str) -> Option<DopeClipCurveRef> {
    let (character, source, member) = parse_clip_curve_id(id)?;
    let char_node = g.find(&character).ok().flatten()?;
    if !is_character(g, char_node) {
        return None;
    }
    let lib = library_of(g, char_node)?;
    Some(DopeClipCurveRef { lib, source, member, char_node })
}

fn dope_clip_curve_plug(g: &Graph, r: &DopeClipCurveRef) -> Option<PlugRef> {
    let member = member_list(g, r.char_node).into_iter().find(|m| m.0 == r.member)?;
    member_plug(g, r.char_node, &member)
}

fn clip_curve_unit(g: &Graph, r: &DopeClipCurveRef) -> aztek_ops::units::Unit {
    dope_clip_curve_plug(g, r).map(|p| g.attr(&p).unit).unwrap_or(aztek_ops::units::Unit::None)
}

fn dope_clip_curve_keys(g: &Graph, r: &DopeClipCurveRef) -> Keys {
    let sources = node_json(g, r.lib, LIB_SOURCES);
    sources
        .get(&r.source)
        .and_then(|s| s.get("curves"))
        .and_then(|c| c.get(&r.member.to_string()))
        .map(Keys::from_json)
        .unwrap_or_default()
}

fn set_clip_curve_keys(g: &mut Graph, r: &DopeClipCurveRef, keys: &Keys) -> CmdResult<()> {
    let mut sources = node_json(g, r.lib, LIB_SOURCES);
    let Some(entry) = sources.get_mut(&r.source).and_then(|s| s.get_mut("curves")).and_then(Value::as_object_mut) else {
        fail!("clipKeys: no source clip named {}", r.source);
    };
    entry.insert(r.member.to_string(), crate::plug::Data::to_json(keys));
    set_json(g, r.lib, LIB_SOURCES, sources)
}

/// The selected clips' source animation for the Dope Sheet. `selection` holds objects with `character` and `clip`
/// names (in selection order). Every selected clip's source curves are included; clips sharing a source share one
/// curve entry, marked with all their clip names. Keys stay in the source clip's own time.
pub fn clip_anim_curves(g: &Graph, selection: &[Value]) -> Value {
    #[derive(Clone)]
    struct CurveOut {
        id: String,
        member: i32,
        plug: Option<PlugRef>,
        keys: Keys,
        clips: Vec<String>,
    }
    struct ObjectOut {
        character: String,
        source: String,
        node: NodeId,
        clips: Vec<String>,
        curves: Vec<CurveOut>,
    }
    let mut groups: Vec<ObjectOut> = Vec::new();
    let mut matched = 0usize;
    for item in selection {
        let Some(character) = item.get("character").and_then(Value::as_str) else { continue };
        let Some(clip_name) = item.get("clip").and_then(Value::as_str) else { continue };
        let Some(c) = g.find(character).ok().flatten().filter(|&c| is_character(g, c)) else { continue };
        let Some(sched) = scheduler_of(g, c) else { continue };
        let clips_json = node_json(g, sched, SCHED_CLIPS);
        let Some(clip) = clips_json.as_array().and_then(|v| v.iter().find(|k| k.get("name").and_then(Value::as_str) == Some(clip_name))) else { continue };
        let source = clip.get("source").and_then(Value::as_str).unwrap_or("").to_string();
        let Some(lib) = library_of(g, c) else { continue };
        let sources = node_json(g, lib, LIB_SOURCES);
        let Some(curves) = sources.get(&source).and_then(|s| s.get("curves")).and_then(Value::as_object) else { continue };
        matched += 1;
        let character_path = g.path(c);
        for (member_key, keys_json) in curves {
            let Ok(member) = member_key.parse::<i32>() else { continue };
            let Some(m) = member_list(g, c).into_iter().find(|m| m.0 == member) else { continue };
            let Some(plug) = member_plug(g, c, &m) else { continue };
            let node = plug.node;
            let id = clip_curve_id(&character_path, &source, member);
            let gi = match groups.iter().position(|o| o.character == character_path && o.source == source && o.node == node) {
                Some(i) => i,
                None => {
                    groups.push(ObjectOut { character: character_path.clone(), source: source.clone(), node, clips: Vec::new(), curves: Vec::new() });
                    groups.len() - 1
                }
            };
            if !groups[gi].clips.iter().any(|x| x == clip_name) {
                groups[gi].clips.push(clip_name.to_string());
            }
            if let Some(curve) = groups[gi].curves.iter_mut().find(|x| x.id == id) {
                if !curve.clips.iter().any(|x| x == clip_name) {
                    curve.clips.push(clip_name.to_string());
                }
            } else {
                groups[gi].curves.push(CurveOut { id, member, plug: Some(plug), keys: Keys::from_json(keys_json), clips: vec![clip_name.to_string()] });
            }
        }
    }
    let mut objects = Vec::new();
    for group in groups {
        let Some(n) = g.node(group.node) else { continue };
        let node_path = g.path(group.node);
        let mut curves = Vec::new();
        for curve in group.curves {
            let Some(p) = curve.plug else { continue };
            let a = g.attr(&p);
            let channel = if p.component >= 0 { a.child_names[p.component as usize].clone() } else { a.name.clone() };
            let short_channel = if p.component >= 0 { a.child_short[p.component as usize].clone() } else { a.short_name.clone() };
            let unit_kind = a.unit;
            let uf = aztek_ops::units::factor(unit_kind);
            let k = curve.keys;
            let keys: Vec<Value> = (0..k.keys.len())
                .map(|i| {
                    let (si, so) = k.slopes(i);
                    let key = &k.keys[i];
                    let f = anim::fps() / 3.0;
                    let (ix, iy) = k.tangent_xy(i, false);
                    let (ox, oy) = k.tangent_xy(i, true);
                    let key_v = aztek_ops::units::to_user(unit_kind, key.v);
                    json!([
                        key.t, key_v, si / uf, so / uf, key.itt.name(), key.ott.name(), key.breakdown,
                        ix * f, iy / 3.0, ox * f, oy / 3.0, key.tan_lock, key.weight_lock, key.tick
                    ])
                })
                .collect();
            let curve_type = if a.name.starts_with("rotate") { "animCurveTA" } else if a.name.starts_with("scale") || a.name == "visibility" { "animCurveTU" } else { "animCurveTL" };
            curves.push(json!({
                "curve": curve.id,
                "channel": channel,
                "shortChannel": short_channel,
                "plug": g.plug_name(&p),
                "component": p.component,
                "keys": keys,
                "locked": g.is_locked(&p),
                "muted": false,
                "curveType": curve_type,
                "clips": Value::Array(curve.clips.iter().map(|x| json!(x)).collect()),
                "clipSource": group.source,
                "clipCharacter": group.character,
                "sourceMember": curve.member,
            }));
        }
        if curves.is_empty() {
            continue;
        }
        let row_id = format!("{}::{}::{}", group.character, group.source, node_path);
        objects.push(json!({
            "node": node_path,
            "name": n.name(),
            "type": n.ty().name,
            "rowId": row_id,
            "clips": Value::Array(group.clips.iter().map(|x| json!(x)).collect()),
            "clipSource": group.source,
            "clipCharacter": group.character,
            "curves": curves,
        }));
    }
    json!({"objects": objects, "matched": matched})
}

#[derive(Clone)]
struct ClipKeyTarget {
    id: String,
    idx: Vec<usize>,
}

fn parse_clip_key_targets(list: &[Value]) -> CmdResult<Vec<ClipKeyTarget>> {
    let mut out: Vec<ClipKeyTarget> = Vec::new();
    for e in list {
        let (Some(name), Some(i)) = (e.get(0).and_then(Value::as_str), e.get(1).and_then(Value::as_u64)) else {
            fail!("clipKeys: bad key {e}")
        };
        match out.iter_mut().find(|t| t.id == name) {
            Some(t) => t.idx.push(i as usize),
            None => out.push(ClipKeyTarget { id: name.to_string(), idx: vec![i as usize] }),
        }
    }
    Ok(out)
}

/// `clipKeys`: edits the source clip keys the Dope Sheet shows for selected clips. Keys are `[[curve, index], ...]`
/// with the curve ids the clipAnimCurves query returns; edits write the source clip itself, so every scheduled instance
/// of that source plays the edited animation. Independent duplicates have their own source and stay untouched.
fn clip_keys(s: &mut Session, a: &Args) -> CmdResult {
    let user = aztek_ops::units::user_call();
    let dt = a.float("timeOffset", 0.0);
    let dv_in = a.float("valueOffset", 0.0);
    let value_in = a.get("value").and_then(Value::as_f64);
    let time_in = a.get("time").and_then(Value::as_f64);
    let itt = a.get("inTangentType").and_then(Value::as_str).and_then(anim::Tangent::parse);
    let ott = a.get("outTangentType").and_then(Value::as_str).and_then(anim::Tangent::parse);
    let breakdown = a.get("breakdown").and_then(Value::as_bool);
    let delete = a.bool("delete");
    let copy = a.bool("copy") || a.bool("cut");
    let cut = a.bool("cut");
    let paste = a.bool("paste");
    let insert = a.bool("insert");
    let time_scale = a.get("timeScale").and_then(Value::as_f64);
    let time_pivot = a.float("timePivot", 0.0);
    let value_scale = a.get("valueScale").and_then(Value::as_f64);
    let value_pivot = a.float("valuePivot", 0.0);
    let time_multiple = a.get("timeMultiple").and_then(Value::as_f64).unwrap_or(0.0);
    let value_multiple = a.get("valueMultiple").and_then(Value::as_f64).unwrap_or(0.0);
    let merge_duplicates = a.bool("mergeDuplicate");
    let curves: Vec<String> = a
        .get("curves")
        .and_then(Value::as_array)
        .map(|v| v.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let targets = match a.get("keys").and_then(Value::as_array) {
        Some(list) => parse_clip_key_targets(list)?,
        None => Vec::new(),
    };
    let mut n = 0usize;

    // Insert keys on whole curves: the Dope Sheet's insert tool and Add Inbetween.
    if insert {
        let t = a.get("time").and_then(Value::as_f64).unwrap_or_else(|| anim::frame(&s.graph));
        let inserted_value = a.get("value").and_then(Value::as_f64);
        for id in &curves {
            let Some(r) = resolve_clip_curve(&s.graph, id) else { fail!("clipKeys: no clip curve named {id}") };
            let mut k = dope_clip_curve_keys(&s.graph, &r);
            let unit = clip_curve_unit(&s.graph, &r);
            let val = inserted_value.map(|v| if user { aztek_ops::units::to_stored(unit, v) } else { v });
            let existing = k.keys.iter().position(|x| (x.t - t).abs() < 1e-6);
            if let Some(i) = existing {
                if let Some(v) = val {
                    k.keys[i].v = v;
                }
                if let Some(b) = breakdown {
                    k.keys[i].breakdown = b;
                }
                n += 1;
            } else {
                let rng = anim::range();
                // A curve emptied by deleting its keys has nothing to interpolate: key the member channel's current
                // value, or zero when the member no longer resolves. (eval_inside also returns 0 for an empty curve.)
                let fallback = if val.is_none() && k.keys.is_empty() {
                    s.graph.evaluate();
                    match dope_clip_curve_plug(&s.graph, &r) {
                        Some(p) => anim::plug_scalar(&mut s.graph, &p),
                        None => 0.0,
                    }
                } else {
                    0.0
                };
                let value = val.unwrap_or_else(|| if k.keys.is_empty() { fallback } else { k.eval_inside(t, k.weighted) });
                let key = anim::Key::new(t, value, rng.default_in, rng.default_out);
                k.keys.push(key);
                k.keys.sort_by(|x, y| x.t.total_cmp(&y.t));
                if let Some(b) = breakdown {
                    if let Some(e) = k.keys.iter_mut().find(|x| (x.t - t).abs() < 1e-6) {
                        e.breakdown = b;
                    }
                }
                n += 1;
            }
            set_clip_curve_keys(&mut s.graph, &r, &k)?;
        }
        return Ok(json!(n));
    }

    // Paste the key clipboard onto clip curves.
    if paste {
        let cb = s.key_clipboard.clone();
        if cb.entries.is_empty() {
            fail!("clipKeys: the clipboard is empty");
        }
        let option = a.string("option", "merge");
        let now = a.get("time").and_then(Value::as_f64).unwrap_or_else(|| anim::frame(&s.graph));
        let f_offset = a.float("valueOffset", 0.0);
        let t_offset = a.float("timeOffset", 0.0);
        let upper = a.get("includeUpperBound").and_then(Value::as_bool).unwrap_or(true);
        let span = (cb.end - cb.start).max(0.0);
        let mut pasted = 0usize;
        for id in a.get("curves").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            let Some(r) = resolve_clip_curve(&s.graph, id) else { fail!("clipKeys: no clip curve named {id}") };
            let Some(p) = dope_clip_curve_plug(&s.graph, &r) else { continue };
            let attr = anim::channel_name(&s.graph, &p);
            let node = crate::anim_edit::short_name(&s.graph, p.node);
            // A clip copy records its exact source curve: two independent clips can share the same member node and
            // attribute name, so matching by name alone would paste the first clip's keys onto both. Only fall back
            // to name matching when the copied curve differs from the paste target (cross-curve paste or graph copy).
            let entry = cb
                .entries
                .iter()
                .find(|e| e.curve == id || clip_curve_identity_from_path(&s.graph, &e.curve).as_deref() == Some(id))
                .or_else(|| cb.entries.iter().find(|e| e.attr == attr && e.node == node))
                .or_else(|| cb.entries.iter().find(|e| e.attr == attr))
                .or_else(|| if cb.entries.len() == 1 { cb.entries.first() } else { None });
            let Some(entry) = entry else { continue };
            if entry.keys.is_empty() {
                continue;
            }
            let unit = clip_curve_unit(&s.graph, &r);
            let vo = if user { f_offset * aztek_ops::units::factor(unit) } else { f_offset };
            let mut k = dope_clip_curve_keys(&s.graph, &r);
            let base = now + t_offset;
            // No target range is given for clip paste, so the scale/fit insert and replace options land like their
            // plain forms, as ordinary pasteKey does without a range.
            match option.as_str() {
                "merge" | "scaleMerge" | "fitMerge" => {}
                "replaceCompletely" => k.keys.clear(),
                "insert" | "scaleInsert" | "fitInsert" => {
                    let shift = span + 1.0;
                    for x in k.keys.iter_mut() {
                        if x.t >= base - 1e-6 {
                            x.t += shift;
                        }
                    }
                }
                "replace" | "scaleReplace" | "fitReplace" => k.keys.retain(|x| x.t < base - 1e-6 || (if upper { x.t > base + span + 1e-6 } else { x.t >= base + span - 1e-6 })),
                other => fail!("clipKeys: unknown paste option {other}"),
            }
            for key in &entry.keys {
                let mut nk = *key;
                nk.t = base + (key.t - cb.start);
                nk.v += vo;
                k.keys.retain(|x| (x.t - nk.t).abs() > 1e-6);
                k.keys.push(nk);
            }
            k.keys.sort_by(|x, y| x.t.total_cmp(&y.t));
            set_clip_curve_keys(&mut s.graph, &r, &k)?;
            pasted += 1;
        }
        return Ok(json!(pasted));
    }

    let mut clipboard = if copy { Some(crate::anim_edit::KeyClipboard::default()) } else { None };
    let (mut clip_lo, mut clip_hi) = (f64::MAX, f64::MIN);
    for target in &targets {
        let Some(r) = resolve_clip_curve(&s.graph, &target.id) else { fail!("clipKeys: no clip curve named {}", target.id) };
        let mut k = dope_clip_curve_keys(&s.graph, &r);
        let unit = clip_curve_unit(&s.graph, &r);
        if copy {
            let keys_here: Vec<anim::Key> = target.idx.iter().filter_map(|&i| k.keys.get(i).copied()).collect();
            if !keys_here.is_empty() {
                let p = dope_clip_curve_plug(&s.graph, &r);
                let node = p.map(|p| crate::anim_edit::short_name(&s.graph, p.node)).unwrap_or_default();
                let attr = p.map(|p| anim::channel_name(&s.graph, &p)).unwrap_or_else(|| r.member.to_string());
                for key in &keys_here {
                    clip_lo = clip_lo.min(key.t);
                    clip_hi = clip_hi.max(key.t);
                }
                if let Some(cb) = clipboard.as_mut() {
                    n += keys_here.len();
                    cb.entries.push(crate::anim_edit::ClipEntry { curve: target.id.clone(), node, attr, keys: keys_here, pre: 0, post: 0, rot_interp: 0 });
                }
            }
        }
        if cut || delete {
            let mut i = 0usize;
            k.keys.retain(|_| {
                let keep = !target.idx.contains(&i);
                i += 1;
                keep
            });
            n += target.idx.len();
            set_clip_curve_keys(&mut s.graph, &r, &k)?;
            continue;
        }
        if copy {
            continue;
        }
        let sc = time_scale.unwrap_or(1.0);
        let scaling = time_scale.is_some() || value_scale.is_some();
        let snapping = time_multiple.abs() > 1e-12 || value_multiple.abs() > 1e-12;
        if !scaling && !snapping && !copy {
            let vu = aztek_ops::units::factor(unit);
            let dv = if user { dv_in * vu } else { dv_in };
            let value = value_in.map(|v| if user { v * vu } else { v });
            let before = k.keys.clone();
            for &i in &target.idx {
                let Some(key) = k.keys.get_mut(i) else { continue };
                if let Some(b) = breakdown {
                    key.breakdown = b;
                }
                if let Some(t) = time_in {
                    key.t = t;
                } else if dt != 0.0 {
                    key.t += dt;
                }
                if let Some(v) = value {
                    key.v = v;
                } else if dv != 0.0 {
                    key.v += dv;
                }
                if let Some(t) = itt {
                    key.itt = t;
                }
                if let Some(t) = ott {
                    key.ott = t;
                }
                n += 1;
            }
            if (time_in.is_some() || dt != 0.0) && target.idx.len() < k.keys.len() {
                crate::anim_edit::retime_breakdowns(&before, &mut k.keys);
            }
            let moved: Vec<anim::Key> = target.idx.iter().filter_map(|&i| k.keys.get(i).copied()).collect();
            let mut rest: Vec<anim::Key> = k.keys.iter().enumerate().filter(|(i, _)| !target.idx.contains(i)).map(|(_, key)| *key).collect();
            rest.retain(|rkey| !moved.iter().any(|m| (m.t - rkey.t).abs() < 1e-6));
            rest.extend(moved);
            k.keys = rest;
            k.keys.sort_by(|x, y| x.t.total_cmp(&y.t));
        } else if scaling {
            let vu = aztek_ops::units::factor(unit);
            let dv = if user { dv_in * vu } else { dv_in };
            let value = value_in.map(|v| if user { v * vu } else { v });
            for &i in &target.idx {
                let Some(key) = k.keys.get_mut(i) else { continue };
                if let Some(s) = time_scale {
                    key.t = time_pivot + (key.t - time_pivot) * s;
                }
                if let Some(vs) = value_scale {
                    key.v = value_pivot + (key.v - value_pivot) * vs;
                    let ratio = vs / sc.abs().max(1e-9);
                    key.in_slope *= ratio;
                    key.out_slope *= ratio;
                }
                if let Some(v) = value {
                    key.v = v;
                } else if dv != 0.0 {
                    key.v += dv;
                }
                n += 1;
            }
            k.keys.sort_by(|x, y| x.t.total_cmp(&y.t));
        } else if snapping {
            let vu = aztek_ops::units::factor(unit);
            let vm = if user { value_multiple * vu } else { value_multiple };
            let mut picked: Vec<usize> = target.idx.iter().copied().filter(|&i| i < k.keys.len()).collect();
            picked.sort_unstable();
            picked.dedup();
            let mut drop: Vec<usize> = Vec::new();
            // As keyframe snapKey: a snapped key may not pass or overwrite a neighbour unless merging duplicates is
            // asked for. Earlier snapped keys are the neighbours the later ones see.
            for i in 0..k.keys.len() {
                if !picked.contains(&i) {
                    continue;
                }
                if vm.abs() > 1e-12 {
                    k.keys[i].v = (k.keys[i].v / vm).round() * vm;
                }
                n += 1;
                if time_multiple <= 0.0 {
                    continue;
                }
                let t = (k.keys[i].t / time_multiple).round() * time_multiple;
                let prev = (0..i).rev().find(|j| !drop.contains(j)).map(|j| k.keys[j].t);
                let next = k.keys.get(i + 1).map(|x| x.t);
                let past_prev = prev.is_some_and(|p| t < p - 1e-6);
                let past_next = next.is_some_and(|q| t > q + 1e-6);
                let on_prev = prev.is_some_and(|p| (t - p).abs() < 1e-6);
                let on_next = next.is_some_and(|q| (t - q).abs() < 1e-6 && (q / time_multiple - (q / time_multiple).round()).abs() < 1e-9);
                if past_prev || past_next {
                    continue;
                }
                if on_prev || on_next {
                    if merge_duplicates {
                        k.keys[i].t = t;
                        if on_prev {
                            // The later key wins, as with keys moved onto others.
                            if let Some(j) = (0..i).rev().find(|j| !drop.contains(j)) {
                                drop.push(j);
                            }
                        }
                    }
                    continue;
                }
                k.keys[i].t = t;
            }
            let mut i = 0;
            k.keys.retain(|_| {
                let keep = !drop.contains(&i);
                i += 1;
                keep
            });
            k.sort();
        }
        set_clip_curve_keys(&mut s.graph, &r, &k)?;
    }
    if let Some(mut cb) = clipboard {
        if !cb.entries.is_empty() {
            cb.start = clip_lo;
            cb.end = clip_hi;
            s.key_clipboard = cb;
        }
    }
    Ok(json!(n))
}

/// The character and scheduler holding the scheduled clip `name`, and its index.
fn clip_owner(g: &Graph, name: &str) -> Option<(NodeId, NodeId, usize)> {
    let chars: Vec<NodeId> = g.nodes().into_iter().filter(|&n| is_character(g, n)).collect();
    chars.into_iter().find_map(|c| {
        let sched = scheduler_of(g, c)?;
        let i = clip_names(g, sched).iter().position(|n| n == name)?;
        Some((c, sched, i))
    })
}

/// The clips a clip edit acts on: -n, else the positional names that are scheduled clips.
fn named_clips(g: &Graph, a: &Args) -> Vec<String> {
    if let Some(n) = a.get("name").and_then(Value::as_str) {
        return vec![n.to_string()];
    }
    a.named().into_iter().filter(|n| clip_owner(g, n).is_some()).collect()
}

/// A copy of part of a source clip, `lo` to `hi` of its own time, with a key at each end where it had none.
fn cut_source(source: &Value, lo: f64, hi: f64) -> Value {
    let mut out = source.clone();
    out["start"] = json!(lo);
    out["end"] = json!(hi);
    if let Some(curves) = source.get("curves").and_then(Value::as_object) {
        let mut cut = Map::new();
        for (m, k) in curves {
            let keys = Keys::from_json(k);
            let mut part = Keys { weighted: keys.weighted, ..Default::default() };
            if keys.keys.is_empty() {
                cut.insert(m.clone(), k.clone());
                continue;
            }
            for t in [lo, hi] {
                if !keys.keys.iter().any(|x| (x.t - t).abs() < 1e-6) {
                    // A cut keeps the curve's shape: linear between linear keys, else the slope it had there.
                    let before = keys.keys.iter().filter(|x| x.t < t).last();
                    let after = keys.keys.iter().find(|x| x.t > t);
                    let linear = before.is_some_and(|k| k.ott == anim::Tangent::Linear) && after.is_some_and(|k| k.itt == anim::Tangent::Linear);
                    let mut k = anim::Key::new(t, keys.eval_inside(t, keys.weighted), anim::Tangent::Fixed, anim::Tangent::Fixed);
                    if linear {
                        k.itt = anim::Tangent::Linear;
                        k.ott = anim::Tangent::Linear;
                    } else {
                        let h = 1e-3;
                        let slope = (keys.eval_inside(t + h, keys.weighted) - keys.eval_inside(t - h, keys.weighted)) / (2.0 * h);
                        k.in_slope = slope;
                        k.out_slope = slope;
                    }
                    part.keys.push(k);
                }
            }
            part.keys.extend(keys.keys.iter().filter(|x| x.t >= lo - 1e-6 && x.t <= hi + 1e-6).copied());
            part.keys.sort_by(|x, y| x.t.total_cmp(&y.t));
            cut.insert(m.clone(), source_curve_json(&part));
        }
        out["curves"] = Value::Object(cut);
    }
    out
}

/// The lowest track from `from` on where a clip spanning `span` overlaps nothing scheduled.
fn free_track(list: &[Value], span: (f64, f64), from: i64) -> i64 {
    let track = |c: &Value| c.get("track").and_then(Value::as_i64).unwrap_or(0);
    (from..).find(|&t| list.iter().filter(|c| track(c) == t).all(|c| {
        let (a, b) = clip_span(c);
        b <= span.0 + 1e-9 || a >= span.1 - 1e-9
    })).unwrap_or(from)
}

/// clip -split t: the clip ends at t and a new clip, with a source of its own, carries on from there.
fn split_clip(g: &mut Graph, name: &str, at: f64) -> CmdResult {
    let Some((c, sched, i)) = clip_owner(g, name) else { fail!("clip: no clip named {name}") };
    let Some(lib) = library_of(g, c) else { fail!("clip: {name} has no library") };
    let mut clips = node_json(g, sched, SCHED_CLIPS);
    let list = clips.as_array_mut().unwrap();
    let one = list[i].clone();
    let n = |k: &str, d: f64| one.get(k).and_then(Value::as_f64).unwrap_or(d);
    if n("postCycle", 1.0) > 1.0 + 1e-9 || n("preCycle", 0.0) > 1e-9 {
        fail!("clip: {name} cycles: split it where it doesn't");
    }
    let (start, end) = clip_span(&one);
    if at <= start + 1e-6 || at >= end - 1e-6 {
        fail!("clip: {at} is not inside {name}");
    }
    let scale = n("scale", 1.0).abs().max(1e-6);
    let local = n("sourceStart", 1.0) + (at - n("start", 1.0)) / scale;
    let mut sources = node_json(g, lib, LIB_SOURCES);
    let src = one.get("source").and_then(Value::as_str).unwrap_or("").to_string();
    let Some(info) = sources.get(&src).cloned() else { fail!("clip: {name} has no source clip") };
    let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let names = clip_names(g, sched);
    let new_name = unique_in(&names, name);
    let new_source = unique_in(&existing, &format!("{new_name}Source"));
    sources.as_object_mut().unwrap().insert(new_source.clone(), cut_source(&info, local, n("sourceEnd", 1.0)));
    let mut second = one.clone();
    second["name"] = json!(new_name);
    second["source"] = json!(new_source);
    second["start"] = json!(at);
    second["sourceStart"] = json!(local);
    list[i]["sourceEnd"] = json!(local);
    list.insert(i + 1, second);
    g.open_chunk("Split Clip");
    let r = set_json(g, lib, LIB_SOURCES, sources).and_then(|_| set_json(g, sched, SCHED_CLIPS, clips));
    g.close_chunk();
    r?;
    sync_all_clip_curves(g);
    Ok(json!([name, new_name]))
}

/// clip -duplicate: the clip again, with a copy of its source, at -startTime (where it is by default) on the first
/// track where it fits.
fn duplicate_clip(g: &mut Graph, name: &str, a: &Args) -> CmdResult {
    let Some((c, sched, i)) = clip_owner(g, name) else { fail!("clip: no clip named {name}") };
    let Some(lib) = library_of(g, c) else { fail!("clip: {name} has no library") };
    let mut clips = node_json(g, sched, SCHED_CLIPS);
    let list = clips.as_array_mut().unwrap();
    let mut copy = list[i].clone();
    let mut sources = node_json(g, lib, LIB_SOURCES);
    let src = copy.get("source").and_then(Value::as_str).unwrap_or("").to_string();
    let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let names: Vec<String> = list.iter().filter_map(|x| x.get("name")?.as_str().map(str::to_string)).collect();
    let new_name = unique_in(&names, name);
    let new_source = unique_in(&existing, &format!("{new_name}Source"));
    if let Some(info) = sources.get(&src).cloned() {
        sources.as_object_mut().unwrap().insert(new_source.clone(), info);
    }
    copy["name"] = json!(new_name);
    copy["source"] = json!(new_source);
    if let Some(t) = a.get("startTime").or(a.get("st")).and_then(Value::as_f64) {
        copy["start"] = json!(t);
    }
    let track = copy.get("track").and_then(Value::as_i64).unwrap_or(0);
    copy["track"] = json!(free_track(list, clip_span(&copy), track));
    list.push(copy);
    g.open_chunk("Duplicate Clip");
    let r = set_json(g, lib, LIB_SOURCES, sources).and_then(|_| set_json(g, sched, SCHED_CLIPS, clips));
    g.close_chunk();
    r?;
    sync_all_clip_curves(g);
    Ok(json!([new_name]))
}

/// clip -newName: renames a scheduled clip, or a source clip.
fn rename_clip(g: &mut Graph, c: Option<NodeId>, name: &str, wanted: &str) -> CmdResult {
    if let Some((_, sched, i)) = clip_owner(g, name) {
        let mut clips = node_json(g, sched, SCHED_CLIPS);
        let names = clip_names(g, sched);
        let new_name = unique_in(&names, wanted);
        clips[i]["name"] = json!(new_name);
        // Blends name their clips.
        for x in clips.as_array_mut().unwrap() {
            if let Some(b) = x.get_mut("blends").and_then(Value::as_array_mut) {
                for e in b.iter_mut() {
                    if e.get("clip").and_then(Value::as_str) == Some(name) {
                        e["clip"] = json!(new_name);
                    }
                }
            }
        }
        set_json(g, sched, SCHED_CLIPS, clips)?;
        return Ok(json!(new_name));
    }
    let chars: Vec<NodeId> = match c {
        Some(c) => vec![c],
        None => g.nodes().into_iter().filter(|&n| is_character(g, n)).collect(),
    };
    for c in chars {
        let Some(lib) = library_of(g, c) else { continue };
        let mut sources = node_json(g, lib, LIB_SOURCES);
        let Some(info) = sources.as_object_mut().and_then(|o| o.remove(name)) else { continue };
        let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        let new_name = unique_in(&existing, wanted);
        sources.as_object_mut().unwrap().insert(new_name.clone(), info);
        set_json(g, lib, LIB_SOURCES, sources)?;
        if let Some(sched) = scheduler_of(g, c) {
            let mut clips = node_json(g, sched, SCHED_CLIPS);
            for x in clips.as_array_mut().unwrap() {
                if x.get("source").and_then(Value::as_str) == Some(name) {
                    x["source"] = json!(new_name);
                }
            }
            set_json(g, sched, SCHED_CLIPS, clips)?;
        }
        sync_all_clip_curves(g);
        return Ok(json!(new_name));
    }
    fail!("clip: no clip named {name}")
}

/// Whether a source clip of this name is in any library, a character's or a standalone imported one.
fn has_source_clip(g: &Graph, name: &str) -> bool {
    g.nodes().into_iter().any(|lib| {
        g.node(lib).is_some_and(|n| n.ty().name == "clipLibrary") && node_json(g, lib, LIB_SOURCES).get(name).is_some()
    })
}

/// A source clip kept in a library, made into a copyable clip for -paste: its channel mapping names the node and
/// attribute each curve drives. A standalone imported library has its own mapping; a character's library uses its
/// members.
fn source_clip_item(g: &Graph, name: &str) -> Option<Value> {
    let libs: Vec<NodeId> = g.nodes().into_iter().filter(|&n| g.node(n).is_some_and(|x| x.ty().name == "clipLibrary")).collect();
    for lib in libs {
        let sources = node_json(g, lib, LIB_SOURCES);
        let Some(info) = sources.get(name).cloned() else { continue };
        let owner = g.nodes().into_iter().find(|&c| is_character(g, c) && library_of(g, c) == Some(lib));
        let members: Vec<Value> = match owner {
            Some(c) => member_list(g, c)
                .iter()
                .map(|m| {
                    let node = member_plug(g, c, m).map(|p| g.node(p.node).map(|n| n.name.clone()).unwrap_or_default()).unwrap_or_default();
                    let attr = member_plug(g, c, m).map(|p| anim::channel_name(g, &p)).unwrap_or_else(|| m.1.clone());
                    json!({"element": m.0, "node": node, "attr": attr})
                })
                .collect(),
            None => node_json(g, lib, LIB_CHANNELS)
                .as_array()
                .map(|a| {
                    a.iter()
                        .enumerate()
                        .map(|(k, e)| json!({"element": k as i64, "node": e.get("node").and_then(Value::as_str).unwrap_or(""), "attr": e.get("attr").and_then(Value::as_str).unwrap_or("")}))
                        .collect()
                })
                .unwrap_or_default(),
        };
        let ss = info.get("start").and_then(Value::as_f64).unwrap_or(0.0);
        let se = info.get("end").and_then(Value::as_f64).unwrap_or(0.0);
        let stripped = name.trim_end_matches("Source");
        let clip_name = if stripped.is_empty() { name } else { stripped };
        let clip = json!({
            "name": clip_name, "source": name, "start": ss, "sourceStart": ss, "sourceEnd": se,
            "scale": 1.0, "preCycle": 0.0, "postCycle": 1.0, "weight": 1.0,
            "enabled": true, "track": 0, "relative": false
        });
        return Some(json!({"clip": clip, "source_name": name, "source": info, "character": "", "members": members}));
    }
    None
}

/// clip -copy: the clips, their sources and the channels they drive, for -paste.
fn copy_clips(s: &mut Session, names: &[String]) -> CmdResult {
    let g = &s.graph;
    let mut copied = Vec::new();
    for name in names {
        if clip_owner(g, name).is_none() {
            if let Some(item) = source_clip_item(g, name) {
                copied.push(item);
                continue;
            }
            fail!("clip: no clip named {name}");
        }
        let Some((c, sched, i)) = clip_owner(g, name) else { unreachable!() };
        let clip = node_json(g, sched, SCHED_CLIPS)[i].clone();
        let src = clip.get("source").and_then(Value::as_str).unwrap_or("").to_string();
        let source = library_of(g, c).map(|l| node_json(g, l, LIB_SOURCES)[&src].clone()).unwrap_or(Value::Null);
        // Each member's attribute and node, by its element, for pasting by name or order.
        let members: Vec<Value> = member_list(g, c)
            .iter()
            .map(|m| {
                let node = member_plug(g, c, m).map(|p| g.node(p.node).map(|n| n.name.clone()).unwrap_or_default()).unwrap_or_default();
                let attr = member_plug(g, c, m).map(|p| anim::channel_name(g, &p)).unwrap_or_else(|| m.1.clone());
                json!({"element": m.0, "node": node, "attr": attr})
            })
            .collect();
        copied.push(json!({"clip": clip, "source_name": src, "source": source, "character": g.path(c), "members": members}));
    }
    if copied.is_empty() {
        fail!("clip: name the clips to copy");
    }
    s.clip_clipboard = Some(Value::Array(copied));
    Ok(Value::Null)
}

/// The scale of a scheduled clip, as setting its animClip node's `.scale` would read it.
pub(crate) fn clip_scale(g: &Graph, name: &str) -> Option<f64> {
    let (_, sched, i) = clip_owner(g, name)?;
    node_json(g, sched, SCHED_CLIPS).get(i)?.get("scale").and_then(Value::as_f64).or(Some(1.0))
}

/// Sets a scheduled clip's scale, as setting its animClip node's `.scale` would.
pub(crate) fn set_clip_scale(g: &mut Graph, name: &str, scale: f64) -> CmdResult<bool> {
    let Some((_, sched, i)) = clip_owner(g, name) else { return Ok(false) };
    let mut clips = node_json(g, sched, SCHED_CLIPS);
    let Some(list) = clips.as_array_mut() else { return Ok(false) };
    let Some(clip) = list.get_mut(i) else { return Ok(false) };
    clip["scale"] = json!(scale);
    set_json(g, sched, SCHED_CLIPS, clips)?;
    Ok(true)
}

/// clip -paste / -pasteInstance: the copied clips on a character, the first at -startTime (the current frame by
/// default) and the rest keeping their spacing, each on the first track where it fits. Channels are matched by
/// -mapMethod: byAttrOrder (the default), byAttrName or byNodeName.
fn paste_clips(s: &mut Session, c: NodeId, a: &Args) -> CmdResult {
    let Some(Value::Array(copied)) = s.clip_clipboard.clone() else { fail!("clip: nothing copied to paste") };
    let method = a.string("mapMethod", "byAttrOrder");
    if !matches!(method.as_str(), "byAttrOrder" | "byAttrName" | "byNodeName") {
        fail!("clip: -mapMethod {method} is not one Aztek has: byAttrOrder, byAttrName or byNodeName");
    }
    let instance = a.bool("pasteInstance");
    let g = &mut s.graph;
    let first = copied.iter().filter_map(|x| x["clip"]["start"].as_f64()).fold(f64::MAX, f64::min);
    let at = a.get("startTime").or(a.get("st")).and_then(Value::as_f64).unwrap_or_else(|| anim::frame(g));
    let here: Vec<(i32, String, String)> = member_list(g, c)
        .iter()
        .map(|m| {
            let node = member_plug(g, c, m).map(|p| g.node(p.node).map(|n| n.name.clone()).unwrap_or_default()).unwrap_or_default();
            let attr = member_plug(g, c, m).map(|p| anim::channel_name(g, &p)).unwrap_or_else(|| m.1.clone());
            (m.0, node, attr)
        })
        .collect();
    g.open_chunk("Paste Clip");
    let r = (|| -> CmdResult {
        let (lib, sched) = ensure_clip_nodes(g, c)?;
        wire_channels(g, c, lib, sched)?;
        let mut sources = node_json(g, lib, LIB_SOURCES);
        let mut clips = node_json(g, sched, SCHED_CLIPS);
        let mut made = Vec::new();
        for item in &copied {
            let same = item["character"].as_str() == Some(g.path(c).as_str());
            let members = item["members"].as_array().cloned().unwrap_or_default();
            let source_name = if instance && same && sources.get(item["source_name"].as_str().unwrap_or("")).is_some() {
                item["source_name"].as_str().unwrap_or("").to_string()
            } else {
                // The source's curves, keyed by this character's members.
                let mut curves = Map::new();
                let from = item["source"]["curves"].as_object().cloned().unwrap_or_default();
                for (k, m) in members.iter().enumerate() {
                    let Some(keys) = from.get(&m["element"].as_i64().unwrap_or(-1).to_string()) else { continue };
                    let target = match method.as_str() {
                        "byAttrName" => here.iter().find(|h| h.2 == m["attr"].as_str().unwrap_or("")),
                        "byNodeName" => here.iter().find(|h| h.1 == m["node"].as_str().unwrap_or("") && h.2 == m["attr"].as_str().unwrap_or("")),
                        _ => here.get(k),
                    };
                    if let Some(t) = target {
                        curves.insert(t.0.to_string(), keys.clone());
                    }
                }
                let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
                let wanted = item["source_name"].as_str().unwrap_or("clip1Source");
                let name = unique_in(&existing, wanted);
                let mut info = item["source"].clone();
                info["curves"] = Value::Object(curves);
                sources.as_object_mut().unwrap().insert(name.clone(), info);
                name
            };
            let list = clips.as_array_mut().unwrap();
            let names: Vec<String> = list.iter().filter_map(|x| x.get("name")?.as_str().map(str::to_string)).collect();
            let mut clip = item["clip"].clone();
            let name = unique_in(&names, clip["name"].as_str().unwrap_or("clip1"));
            clip["name"] = json!(name);
            clip["source"] = json!(source_name);
            clip["start"] = json!(at + clip["start"].as_f64().unwrap_or(first) - first);
            clip.as_object_mut().unwrap().remove("blends");
            if a.bool("absolute") || a.bool("allAbsolute") {
                clip["relative"] = json!(false);
            } else if a.bool("allRelative") {
                clip["relative"] = json!(true);
            }
            clip["track"] = json!(free_track(list, clip_span(&clip), 0));
            list.push(clip);
            made.push(name);
        }
        set_json(g, lib, LIB_SOURCES, sources)?;
        set_json(g, sched, SCHED_CLIPS, clips)?;
        Ok(json!(made))
    })();
    g.close_chunk();
    let made = r?;
    sync_all_clip_curves(g);
    Ok(made)
}

pub(crate) const SCENE_TIME: f64 = -1e12;

pub(crate) fn cache_frame_attr() -> AttrDef {
    crate::attr_defs::float_attr_short("cacheFrame", "cfr", SCENE_TIME, "Source frame sampled by the Trax cache clip.", None, None)
}

/// Bind the provider itself, not its parent transform. Empty curves keep channels
/// available to both key editors while the original values still drive playback.
fn cache_character(g: &mut Graph, name: &str) -> CmdResult<NodeId> {
    use crate::dynamics as dy;
    let provider = crate::dyn_cmds::resolve(g, name, &[dy::CLOTH, dy::PARTICLES, dy::RIGID, crate::gpu_cache::NODE_TYPE]).or(g.find(name)?);
    let Some(id) = provider else { fail!("clip: no cache node named {name}") };
    let mut plugs = anim::keyable_plugs(g, id);
    plugs.retain(|p| !g.is_locked(p));
    if plugs.is_empty() { fail!("clip: {name} has no editable channels"); }
    let existing = g.nodes().into_iter().find(|&n| is_character(g, n) && member_plugs(g, n).iter().any(|p| plugs.contains(p)));
    let c = if let Some(c) = existing {
        if member_plugs(g, c).iter().any(|p| p.node != id) {
            fail!("clip: {name} shares its character with other nodes");
        }
        c
    } else {
        let label = format!("{}Cache", g.node(id).unwrap().name);
        g.create_node(&types::find("character").unwrap(), &label, NO_NODE, true)?
    };
    add_members(g, c, &plugs)?;
    Ok(c)
}

fn clip(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("copy") {
        let names: Vec<String> = if let Some(n) = a.get("name").and_then(Value::as_str) {
            vec![n.to_string()]
        } else {
            a.named().into_iter().filter(|n| clip_owner(&s.graph, n).is_some() || has_source_clip(&s.graph, n)).collect()
        };
        return copy_clips(s, &names);
    }
    if !a.bool("query") {
        if let Some(at) = a.get("split").and_then(Value::as_f64) {
            let Some(name) = named_clips(&s.graph, a).into_iter().next() else { fail!("clip: -split needs the clip, by -n") };
            return split_clip(&mut s.graph, &name, at);
        }
        if a.bool("duplicate") {
            let Some(name) = named_clips(&s.graph, a).into_iter().next() else { fail!("clip: -duplicate needs the clip, by -n") };
            return duplicate_clip(&mut s.graph, &name, a);
        }
        if let Some(wanted) = a.get("newName").and_then(Value::as_str).map(str::to_string) {
            let Some(name) = a.get("name").and_then(Value::as_str).map(str::to_string) else { fail!("clip: -newName needs the clip, by -n") };
            let c = a.get("character").and_then(Value::as_str).and_then(|n| character_arg(&s.graph, n, "clip").ok());
            return rename_clip(&mut s.graph, c, &name, &wanted);
        }
    }
    let names = a.named();
    let char_name = a.get("character").and_then(Value::as_str).map(str::to_string).or_else(|| names.iter().find(|n| s.graph.find(n).ok().flatten().is_some_and(|id| is_character(&s.graph, id))).cloned());
    let char_name = char_name.or_else(|| s.current_characters.first().map(|&c| s.graph.path(c)));
    let cache = a.get("cache").and_then(Value::as_str);
    let c = if let Some(node) = cache {
        let r = anim::range();
        let start = a.float("startTime", r.min);
        let end = a.float("endTime", r.max);
        if !start.is_finite() || !end.is_finite() || start >= end || a.bool("query") || a.bool("remove") {
            fail!("clip: -cache needs a valid increasing source range");
        }
        cache_character(&mut s.graph, node)?
    } else {
        let Some(char_name) = char_name else { fail!("clip: name the character") };
        character_arg(&s.graph, &char_name, "clip")?
    };
    let char_name = s.graph.path(c);

    if !a.bool("query") && (a.bool("paste") || a.bool("pasteInstance")) {
        return paste_clips(s, c, a);
    }

    if a.bool("query") {
        let g = &s.graph;
        let Some(sched) = scheduler_of(g, c) else { return Ok(json!([])) };
        let clips = node_json(g, sched, SCHED_CLIPS);
        let lib = library_of(g, c);
        if queried(a, &["allSourceClips"]) {
            let sources = lib.map(|l| node_json(g, l, LIB_SOURCES)).unwrap_or(Value::Null);
            return Ok(json!(sources.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default()));
        }
        if queried(a, &["allClips"]) {
            return Ok(json!(clip_names(g, sched)));
        }
        let which = a.get("name").and_then(Value::as_str).unwrap_or("");
        let one = clips.as_array().and_then(|v| v.iter().find(|x| x.get("name").and_then(Value::as_str) == Some(which)).cloned());
        let Some(one) = one else { return Ok(json!(clip_names(g, sched))) };
        return Ok(if queried(a, &["startTime", "st"]) {
            one["sourceStart"].clone()
        } else if queried(a, &["endTime", "et"]) {
            one["sourceEnd"].clone()
        } else if queried(a, &["sourceClipName"]) {
            one["source"].clone()
        } else {
            one
        });
    }

    let (lib, sched) = ensure_clip_nodes(&mut s.graph, c)?;
    let g = &mut s.graph;
    if a.bool("remove") {
        let Some(name) = a.get("name").and_then(Value::as_str) else { fail!("clip: -rm needs -n") };
        let mut clips = node_json(g, sched, SCHED_CLIPS);
        if let Some(v) = clips.as_array_mut() {
            v.retain(|x| x.get("name").and_then(Value::as_str) != Some(name));
        }
        set_json(g, sched, SCHED_CLIPS, clips)?;
        return Ok(Value::Null);
    }

    let wanted = a.get("name").and_then(Value::as_str).unwrap_or("clip1").to_string();
    let times = |flag: &str, alt: &str| a.get(flag).or(a.get(alt)).and_then(Value::as_f64);
    let (mut lo, mut hi) = (times("startTime", "st"), times("endTime", "et"));
    if cache.is_some() {
        let r = anim::range();
        lo = lo.or(Some(r.min));
        hi = hi.or(Some(r.max));
    }
    let members = member_list(g, c);
    let mut plugs: Vec<((i32, String, i32), PlugRef)> = members.into_iter().filter_map(|m| member_plug(g, c, &m).map(|p| (m, p))).collect();
    // -useChannel: only these of the character's channels go into the clip.
    let wanted_channels: Vec<String> = match a.get("useChannel") {
        Some(Value::String(x)) => vec![x.clone()],
        Some(Value::Array(v)) => v.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    };
    if !wanted_channels.is_empty() {
        plugs.retain(|(_, p)| {
            wanted_channels.iter().any(|w| match w.rsplit_once('.') {
                Some((node, attr)) => g.node(p.node).is_some_and(|n| n.name == node || g.path(p.node) == node) && plug_matches(g, p, attr),
                None => plug_matches(g, p, w),
            })
        });
    }
    if plugs.is_empty() {
        fail!("clip: {char_name} has no members");
    }
    if lo.is_none() || hi.is_none() {
        // The range of all the members' keys.
        let t: Vec<f64> = plugs.iter().filter_map(|(_, p)| member_curve(g, p)).flat_map(|c| anim::keys_of(g, c).keys.into_iter().map(|k| k.t)).collect();
        lo = lo.or(t.iter().copied().reduce(f64::min));
        hi = hi.or(t.iter().copied().reduce(f64::max));
    }
    let (Some(lo), Some(hi)) = (lo, hi) else { fail!("clip: no keys to make a clip of: give -s and -end") };

    // The keys in the range move to the source clip; a channel without any holds its value.
    let mut sources = node_json(g, lib, LIB_SOURCES);
    let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let source_name = unique_in(&existing, a.get("sourceClipName").and_then(Value::as_str).map(str::to_string).unwrap_or(format!("{wanted}Source")).as_str());
    let mut curves = Map::new();
    if cache.is_some() {
        crate::dyn_solve::retain_clip(g, plugs[0].1.node, lo, hi);
    }
    let leave = cache.is_some() || a.bool("leaveOriginal");
    for (m, p) in &plugs {
        let curve = member_curve(g, p);
        let mut taken = Keys::default();
        if let Some(cu) = curve {
            let mut k = anim::keys_of(g, cu);
            taken.weighted = k.weighted;
            taken.keys = k.keys.iter().filter(|x| x.t >= lo - 1e-6 && x.t <= hi + 1e-6).copied().collect();
            if !leave {
                k.keys.retain(|x| x.t < lo - 1e-6 || x.t > hi + 1e-6);
                if k.keys.is_empty() {
                    let v = anim::plug_scalar(g, p);
                    g.delete_node(cu)?;
                    if g.source(p).is_none() {
                        let _ = g.set_value(*p, PlugValue::Float(v));
                    }
                } else {
                    anim::set_keys(g, cu, k)?;
                }
            }
        }
        if cache.is_some() && g.attr(p).name == "cacheFrame" && taken.keys.is_empty() {
            for t in [lo, hi] {
                taken.keys.push(anim::Key::new(t, t, anim::Tangent::Linear, anim::Tangent::Linear));
            }
        } else if cache.is_none() && taken.keys.is_empty() {
            let v = anim::plug_scalar(g, p);
            let r = anim::range();
            taken.keys.push(anim::Key::new(lo, v, r.default_in, r.default_out));
        }
        curves.insert(m.0.to_string(), source_curve_json(&taken));
    }
    if let Some(o) = sources.as_object_mut() {
        o.insert(source_name.clone(), json!({"start": lo, "end": hi, "curves": Value::Object(curves)}));
    }
    set_json(g, lib, LIB_SOURCES, sources)?;

    let scheduled = a.get("scheduleClip").and_then(Value::as_bool).unwrap_or(true);
    if !scheduled {
        sync_all_clip_curves(g);
        return Ok(json!([source_name]));
    }
    wire_channels(g, c, lib, sched)?;
    let mut clips = node_json(g, sched, SCHED_CLIPS);
    let name = unique_in(&clip_names(g, sched), &wanted);
    let entry = json!({"name": name, "source": source_name, "start": a.get("scheduleStart").and_then(Value::as_f64).unwrap_or(lo), "sourceStart": lo, "sourceEnd": hi, "scale": 1.0, "preCycle": 0.0, "postCycle": 1.0, "weight": 1.0, "enabled": true, "track": 0, "relative": a.bool("allRelative") && !a.bool("absolute") && !a.bool("allAbsolute")});
    clips.as_array_mut().unwrap().push(entry);
    set_json(g, sched, SCHED_CLIPS, clips)?;
    sync_all_clip_curves(g);
    Ok(json!([source_name, name]))
}

// ---------------------------------------------------------------------------------------------------------------------
// bakeClip and clipMatching

/// bakeClip: the clips picked (all by default) sampled frame by frame into one new source clip, scheduled in their place.
fn bake_clip(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    let char_name = names.first().cloned().or_else(|| s.current_characters.first().map(|&c| s.graph.path(c)));
    let Some(char_name) = char_name else { fail!("bakeClip: name the character") };
    let g = &mut s.graph;
    let c = character_arg(g, &char_name, "bakeClip")?;
    let (Some(lib), Some(sched)) = (library_of(g, c), scheduler_of(g, c)) else { fail!("bakeClip: {char_name} has no clips") };
    // -ci and -b together: the clips named and the blend's two.
    let mut picked: Vec<usize> = Vec::new();
    for flag in ["clipIndex", "blend"] {
        let idx: Vec<usize> = match a.get(flag) {
            Some(Value::Array(v)) => v.iter().filter_map(|x| x.as_u64().or_else(|| x.as_str().and_then(|s| s.parse().ok()))).map(|x| x as usize).collect(),
            Some(v) => v.as_u64().map(|x| x as usize).into_iter().collect(),
            None => Vec::new(),
        };
        for i in idx {
            if !picked.contains(&i) {
                picked.push(i);
            }
        }
    }
    let clips = node_json(g, sched, SCHED_CLIPS);
    let list = clips.as_array().cloned().unwrap_or_default();
    if picked.is_empty() {
        picked = (0..list.len()).collect();
    }
    if picked.iter().any(|&i| i >= list.len()) || picked.is_empty() {
        fail!("bakeClip: no such clip");
    }
    let spans: Vec<(f64, f64)> = picked.iter().map(|&i| clip_span(&list[i])).collect();
    let lo = spans.iter().map(|x| x.0).fold(f64::MAX, f64::min);
    let hi = spans.iter().map(|x| x.1).fold(f64::MIN, f64::max);
    let members = member_list(g, c);
    let plugs: Vec<((i32, String, i32), PlugRef)> = members.into_iter().filter_map(|m| member_plug(g, c, &m).map(|p| (m, p))).collect();
    let now = anim::frame(g);
    g.open_chunk("Bake Clip");
    let r = (|| -> CmdResult<Value> {
        // Only the clips asked for count while sampling.
        let mut sampling = list.clone();
        for (i, one) in sampling.iter_mut().enumerate() {
            if !picked.contains(&i) {
                one["enabled"] = json!(false);
            }
        }
        set_json(g, sched, SCHED_CLIPS, Value::Array(sampling))?;
        let mut curves = Map::new();
        let rg = anim::range();
        let mut samples: Vec<Keys> = vec![Keys::default(); plugs.len()];
        let mut t = lo;
        while t <= hi + 1e-9 {
            anim::set_frame(g, t);
            g.evaluate();
            for (k, (_, p)) in plugs.iter().enumerate() {
                let v = anim::plug_scalar(g, p);
                samples[k].keys.push(anim::Key::new(t, v, rg.default_in, rg.default_out));
            }
            t += 1.0;
        }
        anim::set_frame(g, now);
        for ((m, _), k) in plugs.iter().zip(&samples) {
            curves.insert(m.0.to_string(), source_curve_json(k));
        }
        let mut sources = node_json(g, lib, LIB_SOURCES);
        let existing: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        let wanted = a.get("name").and_then(Value::as_str).unwrap_or("bakedClip1").to_string();
        let source = unique_in(&existing, &format!("{wanted}Source"));
        sources.as_object_mut().map(|o| o.insert(source.clone(), json!({"start": lo, "end": hi, "curves": Value::Object(curves)})));
        set_json(g, lib, LIB_SOURCES, sources)?;
        let mut kept: Vec<Value> = if a.bool("keepOriginals") { list.iter().map(|x| { let mut x = x.clone(); x["enabled"] = json!(false); x }).collect() } else { list.iter().enumerate().filter(|(i, _)| !picked.contains(i)).map(|(_, x)| x.clone()).collect() };
        let taken: Vec<String> = kept.iter().filter_map(|x| x.get("name").and_then(Value::as_str).map(str::to_string)).collect();
        let name = unique_in(&taken, &wanted);
        kept.push(json!({"name": name, "source": source, "start": lo, "sourceStart": lo, "sourceEnd": hi, "scale": 1.0, "preCycle": 0.0, "postCycle": 1.0, "weight": 1.0, "enabled": true, "track": 0, "relative": false}));
        set_json(g, sched, SCHED_CLIPS, Value::Array(kept))?;
        Ok(json!(name))
    })();
    g.close_chunk();
    if r.is_ok() {
        sync_all_clip_curves(g);
    }
    r
}

/// clipMatching: -cs clip time, -cd clip time: shifts the destination's channels so it starts from where the source is.
fn clip_matching(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    let char_name = names.first().cloned().or_else(|| s.current_characters.first().map(|&c| s.graph.path(c)));
    let Some(char_name) = char_name else { fail!("clipMatching: name the character") };
    let g = &mut s.graph;
    let c = character_arg(g, &char_name, "clipMatching")?;
    let (Some(lib), Some(sched)) = (library_of(g, c), scheduler_of(g, c)) else { fail!("clipMatching: {char_name} has no clips") };
    let pair = |flag: &str| -> Option<(String, f64)> {
        let l = a.get(flag)?.as_array()?;
        Some((l.first()?.as_str()?.to_string(), l.get(1)?.as_f64()?))
    };
    let (Some(src), Some(dst)) = (pair("clipSrc"), pair("clipDst")) else { fail!("clipMatching: give -cs and -cd") };
    let clips = node_json(g, sched, SCHED_CLIPS);
    let find_clip = |n: &str| clips.as_array().and_then(|v| v.iter().find(|x| x.get("name").and_then(Value::as_str) == Some(n)).cloned());
    let (Some(sc), Some(dc)) = (find_clip(&src.0), find_clip(&dst.0)) else { fail!("clipMatching: no such clip") };
    let mut sources = node_json(g, lib, LIB_SOURCES);
    let (ss, ds) = (sc["source"].as_str().unwrap_or("").to_string(), dc["source"].as_str().unwrap_or("").to_string());
    let (match_t, match_r) = (a.get("matchTranslation").and_then(Value::as_i64).unwrap_or(1) != 0, a.get("matchRotation").and_then(Value::as_i64).unwrap_or(0) != 0);
    for m in member_list(g, c) {
        let attr = m.1.as_str();
        let translate = attr.starts_with("translate") || attr.starts_with("t");
        let rotate = attr.starts_with("rotate") || attr.starts_with("r");
        if !(translate && match_t || rotate && match_r) {
            continue;
        }
        let key = m.0.to_string();
        let (Some(a_keys), Some(b_keys)) = (sources[&ss]["curves"].get(&key).map(source_keys_json), sources[&ds]["curves"].get(&key).map(source_keys_json)) else { continue };
        if a_keys.keys.is_empty() || b_keys.keys.is_empty() {
            continue;
        }
        let d = clip_value(&sc, &a_keys, src.1) - clip_value(&dc, &b_keys, dst.1);
        let mut moved = b_keys;
        for k in &mut moved.keys {
            k.v += d;
        }
        sources[&ds]["curves"][&key] = source_curve_json(&moved);
    }
    set_json(g, lib, LIB_SOURCES, sources)?;
    g.evaluate();
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// clipSchedule

fn scheduler_arg(g: &Graph, a: &Args) -> CmdResult<NodeId> {
    let Some(name) = a.named().first().cloned() else { fail!("clipSchedule: name the scheduler") };
    match g.find(&name)? {
        Some(id) if g.node(id).is_some_and(|n| n.ty().name == "clipScheduler") => Ok(id),
        Some(id) if is_character(g, id) => match scheduler_of(g, id) {
            Some(s) => Ok(s),
            None => fail!("clipSchedule: {name} has no clips"),
        },
        _ => fail!("clipSchedule: no scheduler named {name}"),
    }
}

fn clip_schedule(s: &mut Session, a: &Args) -> CmdResult {
    let g = &mut s.graph;
    let sched = scheduler_arg(g, a)?;
    let mut clips = node_json(g, sched, SCHED_CLIPS);
    let list = clips.as_array_mut().unwrap_or_else(|| unreachable!("the schedule is a list"));
    let by_name = a.get("name").and_then(Value::as_str).map(str::to_string);
    let by_index = a.get("clipIndex").and_then(Value::as_u64).map(|i| i as usize);
    let index = by_index.or_else(|| by_name.as_ref().and_then(|n| list.iter().position(|c| c.get("name").and_then(Value::as_str) == Some(n))));
    if a.bool("query") {
        let line = |i: usize, c: &Value| {
            let n = |k: &str| c.get(k).and_then(Value::as_f64).unwrap_or(0.0);
            // The reference's order: name, index, start, source start, source end, scale, pre cycle, post cycle, hold.
            format!("{},{},{},{},{},{},{},{},{}", c.get("name").and_then(Value::as_str).unwrap_or(""), i, n("start"), n("sourceStart"), n("sourceEnd"), n("scale"), n("preCycle"), n("postCycle"), n("hold"))
        };
        if queried(a, &["character"]) {
            let chars: Vec<String> = g.destinations(&PlugRef::new(sched, SCHED_CLIPS as i32)).into_iter().map(|d| d.node).filter(|&n| is_character(g, n)).map(|n| g.path(n)).collect();
            return Ok(json!(chars));
        }
        if queried(a, &["listPairs"]) {
            // Each blend as the indices of its two clips.
            let mut pairs = Vec::new();
            for (j, c) in list.iter().enumerate() {
                for b in c.get("blends").and_then(Value::as_array).into_iter().flatten() {
                    let other = b.get("clip").and_then(Value::as_str);
                    if let Some(i) = list.iter().position(|x| x.get("name").and_then(Value::as_str) == other) {
                        pairs.push(format!("{},{}", i.min(j), i.max(j)));
                    }
                }
            }
            return Ok(json!(pairs));
        }
        let Some(i) = index else {
            return Ok(json!(list.iter().enumerate().map(|(i, c)| line(i, c)).collect::<Vec<_>>()));
        };
        if queried(a, &["sourceClipName"]) {
            return Ok(list.get(i).and_then(|c| c.get("source").cloned()).unwrap_or(Value::Null));
        }
        let Some(c) = list.get(i) else { fail!("clipSchedule: no clip {i}") };
        for (flag, key) in [("start", "start"), ("sourceStart", "sourceStart"), ("sourceEnd", "sourceEnd"), ("scale", "scale"), ("cycle", "postCycle"), ("postCycle", "postCycle"), ("preCycle", "preCycle"), ("weight", "weight"), ("track", "track"), ("enable", "enabled"), ("mute", "mute"), ("solo", "solo"), ("hold", "hold"), ("group", "groupName"), ("groupName", "groupName"), ("groupIndex", "groupIndex")] {
            if queried(a, &[flag]) {
                return Ok(c.get(key).cloned().unwrap_or(Value::Null));
            }
        }
        return Ok(json!(line(i, c)));
    }
    if a.bool("removeEmptyTracks") {
        // Tracks close up, keeping their order.
        let mut used: Vec<i64> = list.iter().filter_map(|c| c.get("track").and_then(Value::as_i64)).collect();
        used.sort();
        used.dedup();
        for c in list.iter_mut() {
            let t = c.get("track").and_then(Value::as_i64).unwrap_or(0);
            c["track"] = json!(used.iter().position(|x| *x == t).unwrap_or(0));
        }
    }
    if let Some(t) = a.get("insertTrack").and_then(Value::as_i64) {
        for c in list.iter_mut() {
            let x = c.get("track").and_then(Value::as_i64).unwrap_or(0);
            if x >= t {
                c["track"] = json!(x + 1);
            }
        }
    }
    if let Some(t) = a.get("removeTrack").and_then(Value::as_i64) {
        list.retain(|c| c.get("track").and_then(Value::as_i64).unwrap_or(0) != t);
        for c in list.iter_mut() {
            let x = c.get("track").and_then(Value::as_i64).unwrap_or(0);
            if x > t {
                c["track"] = json!(x - 1);
            }
        }
    }
    let pair = |flag: &str| -> Option<(usize, usize)> {
        let v: Vec<usize> = match a.get(flag)? {
            Value::Array(v) => v.iter().filter_map(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f as u64))).map(|x| x as usize).collect(),
            _ => Vec::new(),
        };
        (v.len() == 2).then(|| (v[0], v[1]))
    };
    if let Some((i, j)) = pair("blend") {
        if i == j || i >= list.len() || j >= list.len() {
            fail!("clipSchedule: -blend takes two different clips' indices");
        }
        let first = list[i].get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let second = list[j].get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let has = |c: &Value, other: &str| c.get("blends").and_then(Value::as_array).is_some_and(|b| b.iter().any(|e| e.get("clip").and_then(Value::as_str) == Some(other)));
        if !has(&list[i], &second) && !has(&list[j], &first) {
            let c = &mut list[j];
            if c.get("blends").and_then(Value::as_array).is_none() {
                c["blends"] = json!([]);
            }
            c["blends"].as_array_mut().unwrap().push(json!({"clip": first}));
        }
    }
    if let Some((i, j)) = pair("removeBlend") {
        let names: Vec<String> = [i, j].iter().map(|&k| list.get(k).and_then(|c| c.get("name")?.as_str().map(str::to_string)).unwrap_or_default()).collect();
        for (k, other) in [(i, &names[1]), (j, &names[0])] {
            if let Some(b) = list.get_mut(k).and_then(|c| c.get_mut("blends")).and_then(Value::as_array_mut) {
                b.retain(|e| e.get("clip").and_then(Value::as_str) != Some(other.as_str()));
            }
        }
    }
    if let (Some(v), Some(which)) = (a.get("shift").and_then(Value::as_i64), a.get("shiftIndex")) {
        let which: Vec<Value> = match which {
            Value::Array(w) => w.clone(),
            one => vec![one.clone()],
        };
        for k in which.iter().filter_map(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f as u64))) {
            if let Some(c) = list.get_mut(k as usize) {
                let t = c.get("track").and_then(Value::as_i64).unwrap_or(0);
                c["track"] = json!((t + v).max(0));
            }
        }
    }
    let mut result = Value::Null;
    if let Some(src) = a.get("instance").and_then(Value::as_str) {
        // Schedules a source clip again.
        let characters = g.destinations(&PlugRef::new(sched, SCHED_CLIPS as i32)).into_iter().map(|d| d.node).find(|&n| is_character(g, n));
        let lib = characters.and_then(|c| library_of(g, c));
        let sources = lib.map(|l| node_json(g, l, LIB_SOURCES)).unwrap_or(Value::Null);
        let Some(info) = sources.get(src) else { fail!("clipSchedule: no source clip named {src}") };
        let names: Vec<String> = list.iter().filter_map(|c| c.get("name")?.as_str().map(str::to_string)).collect();
        let name = unique_in(&names, by_name.as_deref().unwrap_or(src.trim_end_matches("Source")));
        let (ss, se) = (info["start"].as_f64().unwrap_or(1.0), info["end"].as_f64().unwrap_or(1.0));
        list.push(json!({"name": name, "source": src, "start": a.float("start", ss), "sourceStart": ss, "sourceEnd": se, "scale": a.float("scale", 1.0), "preCycle": 0.0, "postCycle": a.float("cycle", 1.0), "weight": a.float("weight", 1.0), "enabled": true, "track": a.int("track", 0), "relative": false}));
        result = json!(name);
    } else if let Some(i) = index {
        let Some(c) = list.get_mut(i) else { fail!("clipSchedule: no clip {i}") };
        if a.bool("remove") {
            let gone = list.remove(i);
            let gone = gone.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            for c in list.iter_mut() {
                if let Some(b) = c.get_mut("blends").and_then(Value::as_array_mut) {
                    b.retain(|e| e.get("clip").and_then(Value::as_str) != Some(gone.as_str()));
                }
            }
        } else {
            for (flag, key) in [("start", "start"), ("sourceStart", "sourceStart"), ("sourceEnd", "sourceEnd"), ("scale", "scale"), ("cycle", "postCycle"), ("postCycle", "postCycle"), ("preCycle", "preCycle"), ("weight", "weight"), ("hold", "hold"), ("postHold", "postHold"), ("preHold", "preHold")] {
                if let Some(v) = a.get(flag).and_then(Value::as_f64) {
                    c[key] = json!(v);
                }
            }
            if let Some(v) = a.get("track").and_then(Value::as_i64) {
                c["track"] = json!(v);
            }
            if let (Some(v), false) = (a.get("shift").and_then(Value::as_i64), a.has("shiftIndex")) {
                let t = c.get("track").and_then(Value::as_i64).unwrap_or(0);
                c["track"] = json!((t + v).max(0));
            }
            for (flag, key) in [("enable", "enabled"), ("mute", "mute"), ("solo", "solo"), ("lock", "lock")] {
                if let Some(v) = a.get(flag).and_then(Value::as_bool) {
                    c[key] = json!(v);
                }
            }
            // Groups are clips' own names and order; an empty name takes the clip out of its group.
            if let Some(v) = a.get("groupName").and_then(Value::as_str) {
                if v.is_empty() {
                    if let Some(o) = c.as_object_mut() {
                        o.remove("groupName");
                        o.remove("groupIndex");
                    }
                } else {
                    c["groupName"] = json!(v);
                }
            }
            if let Some(v) = a.get("groupIndex").and_then(Value::as_i64) {
                c["groupIndex"] = json!(v);
            }
            if let Some(v) = a.get("group") {
                match v {
                    Value::String(name) => {
                        c["groupName"] = json!(name);
                    }
                    Value::Bool(false) => {
                        if let Some(o) = c.as_object_mut() {
                            o.remove("groupName");
                            o.remove("groupIndex");
                        }
                    }
                    Value::Bool(true) => {
                        if c.get("groupName").is_none() {
                            c["groupName"] = json!("group");
                        }
                    }
                    Value::Number(n) => {
                        c["groupIndex"] = json!(n);
                    }
                    _ => {}
                }
            }
            if a.bool("allRelative") {
                c["relative"] = json!(true);
            }
            if a.bool("allAbsolute") {
                c["relative"] = json!(false);
            }
        }
    } else if a.bool("remove") {
        fail!("clipSchedule: -rm needs -n or -ci");
    }
    set_json(g, sched, SCHED_CLIPS, clips)?;
    Ok(result)
}

// ---------------------------------------------------------------------------------------------------------------------
// Poses

fn pose(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    let Some(cn) = names.first().cloned().or_else(|| s.current_characters.first().map(|&c| s.graph.path(c))) else { fail!("pose: name the character") };
    let c = character_arg(&s.graph, &cn, "pose")?;
    let g = &mut s.graph;
    if a.bool("query") {
        let poses = library_of(g, c).map(|l| node_json(g, l, LIB_POSES)).unwrap_or(json!({}));
        return Ok(json!(poses.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default()));
    }
    let (lib, _) = ensure_clip_nodes(g, c)?;
    let mut poses = node_json(g, lib, LIB_POSES);
    if a.bool("apply") {
        let Some(name) = a.get("name").and_then(Value::as_str) else { fail!("pose: -a needs -n") };
        let Some(values) = poses.get(name).cloned() else { fail!("pose: no pose named {name}") };
        for m in member_list(g, c) {
            let (Some(p), Some(v)) = (member_plug(g, c, &m), values.get(m.0.to_string()).and_then(Value::as_f64)) else { continue };
            // A channel that is driven holds the value until the time changes, as a set does.
            let _ = g.set_value(p, PlugValue::Float(v));
        }
        return Ok(json!(name));
    }
    let existing: Vec<String> = poses.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let name = unique_in(&existing, a.get("name").and_then(Value::as_str).unwrap_or("pose1"));
    let mut values = Map::new();
    for m in member_list(g, c) {
        if let Some(p) = member_plug(g, c, &m) {
            values.insert(m.0.to_string(), json!(anim::plug_scalar(g, &p)));
        }
    }
    if let Some(o) = poses.as_object_mut() {
        o.insert(name.clone(), Value::Object(values));
    }
    set_json(g, lib, LIB_POSES, poses)?;
    Ok(json!(name))
}

// ---------------------------------------------------------------------------------------------------------------------
// The Trax Editor's view

/// What the Trax Editor shows: every character with its scheduled clips (source range, timeline range, track, state and
/// time scale) and the names of its source clips. `current` are the currentCharacters, marked so the panel can pick its
/// active character.
pub fn trax(g: &Graph, current: &[NodeId]) -> Value {
    let mut characters = Vec::new();
    for c in g.nodes().into_iter().filter(|&n| is_character(g, n)) {
        let sched = scheduler_of(g, c);
        let lib = library_of(g, c);
        let clips = sched.map(|s| node_json(g, s, SCHED_CLIPS)).unwrap_or(json!([]));
        let sources = lib.map(|l| node_json(g, l, LIB_SOURCES)).unwrap_or(json!({}));
        let mut list = Vec::new();
        if let Some(arr) = clips.as_array() {
            for (i, clip) in arr.iter().enumerate() {
                let n = |k: &str, d: f64| clip.get(k).and_then(Value::as_f64).unwrap_or(d);
                let b = |k: &str, d: bool| clip.get(k).and_then(Value::as_bool).unwrap_or(d);
                let (start, end) = clip_span(clip);
                list.push(json!({
                    "name": clip.get("name").and_then(Value::as_str).unwrap_or(""),
                    "index": i,
                    "source": clip.get("source").and_then(Value::as_str).unwrap_or(""),
                    "start": start,
                    "end": end,
                    "sourceStart": n("sourceStart", 1.0),
                    "sourceEnd": n("sourceEnd", 1.0),
                    "scale": n("scale", 1.0),
                    "weight": n("weight", 1.0),
                    "track": n("track", 0.0),
                    "preCycle": n("preCycle", 0.0),
                    "postCycle": n("postCycle", 1.0),
                    "enabled": b("enabled", true),
                    "mute": b("mute", false),
                    "solo": b("solo", false),
                    "lock": b("lock", false),
                    "relative": b("relative", false),
                    "groupName": clip.get("groupName").cloned().unwrap_or(json!("")),
                    "groupIndex": clip.get("groupIndex").cloned().unwrap_or(json!(-1)),
                    "blends": clip.get("blends").cloned().unwrap_or(json!([])),
                }));
            }
        }
        let mut source_names: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        source_names.sort();
        characters.push(json!({
            "name": g.node(c).map(|n| n.name.clone()).unwrap_or_default(),
            "path": g.path(c),
            "current": current.contains(&c),
            "clips": list,
            "sources": source_names,
        }));
    }
    json!({"time": crate::anim::frame(g), "fps": crate::anim::fps(), "characters": characters})
}

// ---------------------------------------------------------------------------------------------------------------------

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let plain = |name: &str, doc: &str, attrs: Vec<AttrDef>| {
            types::register_type(NodeType {
                name: name.into(),
                icon: "chart-line".into(),
                doc: doc.into(),
                own_attrs: attrs,
                create: Some(Arc::new(|| Box::new(PlainNode))),
                ..Default::default()
            })
            .expect(name);
        };
        let state = AttrDef {
            name: "nodeState".into(),
            short_name: "nds".into(),
            ty: PlugType::Enum,
            default_value: PlugValue::Int(0),
            flags: flags::INPUT | flags::STORABLE,
            enum_names: ["Normal", "HasNoEffect", "Blocking", "Waiting-Normal", "Waiting-HasNoEffect", "Waiting-Blocking"].iter().map(|s| s.to_string()).collect(),
            doc: "0 normal, 1 has no effect, 2 blocking.".into(),
            ..Default::default()
        };
        let bool_attr = |name: &str, short: &str, doc: &str| AttrDef {
            name: name.into(),
            short_name: short.into(),
            ty: PlugType::Bool,
            default_value: PlugValue::Bool(false),
            flags: flags::INPUT | flags::STORABLE,
            doc: doc.into(),
            ..Default::default()
        };
        types::register_type(NodeType {
            name: "character".into(),
            icon: "character".into(),
            doc: "A character set: channels gathered to key and clip together.".into(),
            own_attrs: vec![
                AttrDef { name: "memberObjects".into(), short_name: "mo".into(), ty: PlugType::Matrix, default_value: PlugValue::Matrix(glam::DMat4::IDENTITY), flags: flags::INPUT | flags::ARRAY | flags::HIDDEN | flags::ANY_VALUE, doc: "The members' nodes.".into(), ..Default::default() },
                data_attr("memberAttrs", "ma", "Each member's attr and component."),
                data_attr("clipLibrary", "cli", "From its library."),
                data_attr("clipScheduler", "cls", "From its scheduler."),
                AttrDef { name: "subCharacters".into(), short_name: "sch".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: flags::INPUT | flags::ARRAY | flags::HIDDEN | flags::MESSAGE, doc: "The characters inside this one.".into(), ..Default::default() },
                data_attr("offsetObjects", "ofo", "The members used to work out and apply offsets."),
                AttrDef { name: "annotation".into(), short_name: "an".into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE, doc: "A note kept with the character.".into(), ..Default::default() },
                AttrDef { name: "offsetNode".into(), short_name: "ofn".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: flags::INPUT | flags::HIDDEN | flags::MESSAGE, doc: "Its characterOffset node.".into(), ..Default::default() },
                bool_attr("caching", "cch", "Kept for scripts and scene files."),
                state,
                bool_attr("hiddenInOutliner", "hio", "Left out of the Outliner."),
                bool_attr("overrideEnabled", "ove", "Override enabled for the character set."),
                AttrDef { name: "matchNode".into(), short_name: "mn".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: flags::INPUT | flags::MESSAGE, doc: "The node whose motion clips are matched, connected by its message.".into(), ..Default::default() },
            ],
            create: Some(Arc::new(|| Box::new(PlainNode))),
            ..Default::default()
        })
        .expect("character");
        register_offset_type();
        plain(
            "clipLibrary",
            "A character's source clips and poses, or a standalone library imported from a clip file.",
            vec![
                data_attr("sources", "src", "Source clips by name: their range and keys."),
                data_attr("poses", "ps", "Poses by name."),
                data_attr("channelMap", "cmap", "A standalone library's channel node and attribute names, by element."),
            ],
        );
        plain("clipScheduler", "When a character's clips play.", vec![data_attr("clips", "cl", "The scheduled clips.")]);
        let float = |name: &str, short: &str, fl: u32, doc: &str| AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Float, default_value: PlugValue::Float(0.0), flags: fl, doc: doc.into(), ..Default::default() };
        types::register_type(NodeType {
            name: "clipChannel".into(),
            icon: "chart-line".into(),
            time_dependent: true,
            doc: "One member channel of a character, reading its schedule.".into(),
            own_attrs: vec![
                data_attr("schedule", "sc", "From the scheduler."),
                data_attr("sources", "src", "From the library."),
                AttrDef { name: "member".into(), short_name: "mb".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: "Which member, by its place on the character.".into(), ..Default::default() },
                float("base", "b", flags::INPUT | flags::STORABLE, "Keys the clips didn't take."),
                float("rest", "r", flags::INPUT | flags::STORABLE, "The value before there were clips."),
                float("output", "o", flags::OUTPUT, "What the channel takes."),
                AttrDef { name: "hasBase".into(), short_name: "hb".into(), ty: PlugType::Bool, default_value: PlugValue::Bool(false), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: "Whether base is connected.".into(), ..Default::default() },
            ],
            create: Some(Arc::new(|| Box::new(ClipChannel))),
            ..Default::default()
        })
        .expect("clipChannel");
    });
}

pub fn register(c: &mut Commands<Session>) {
    register_types();
    c.register(
        Cmd::new("bakeClip", "Bake clips into one, frame by frame: -ci which (all by default), -b a blend's two, -k keeps the originals disabled, -n its name. Returns the new clip.", bake_clip)
            .positional("character")
            .flag(f("clipIndex", "ci", ArgType::Any, "A clip's place on the scheduler.").multi(1))
            .flag(f("blend", "b", ArgType::List, "The two clips of a blend, by index.").multi(2))
            .flag(f("keepOriginals", "k", ArgType::Bool, "Keep the clips, disabled."))
            .flag(f("name", "n", ArgType::String, "The new clip's name.")),
    );
    c.register(
        Cmd::new("clipMatching", "Line a clip up with another at a frame each: -cs clip frame, -cd clip frame, -mt and -mr which channels (translate by default).", clip_matching)
            .positional("character")
            .flag(f("clipSrc", "cs", ArgType::List, "The clip to match and its frame.").multi(2))
            .flag(f("clipDst", "cd", ArgType::List, "The clip to shift and its frame.").multi(2))
            .flag(f("matchTranslation", "mt", ArgType::Int, "Match translates (on by default)."))
            .flag(f("matchRotation", "mr", ArgType::Int, "Match rotates.")),
    );

    c.register(
        Cmd::new(
            "clipExport",
            "Write a character's clips to a file: as clip data (the sources, the clips and all their attributes, blends included), with -baked as sampled curves with no clip data, or with -single as one clip of the sampled result. .ma and .mb take all three; .fbx bakes the animation onto the member transforms.",
            clip_export,
        )
        .positional("path")
        .flag(f("character", "ch", ArgType::String, "The character; the current or selected one by default."))
        .flag(f("clips", "cls", ArgType::List, "The clips to write; -clip or -clipIndex names one."))
        .flag(f("clip", "n", ArgType::String, "The clip to write."))
        .flag(f("clipIndex", "ci", ArgType::Int, "The clip to write, by index."))
        .flag(f("name", "nm", ArgType::String, "The single baked clip's name."))
        .flag(f("baked", "b", ArgType::Bool, "Sample the clips frame by frame, with no clip data."))
        .flag(f("single", "sg", ArgType::Bool, "Sample the clips into one new clip.")),
    );
    c.register(
        Cmd::new(
            "clipImport",
            "Read an animation clip file onto a character: binary FBX takes, clip data (its sources and clips) or curves, mapped by node and attribute name. -toCharacters maps each character in the file to the scene's character of that name.",
            clip_import,
        )
        .positional("path")
        .flag(f("character", "ch", ArgType::String, "The character to import onto; the current or selected one by default."))
        .flag(f("toCharacters", "tc", ArgType::Bool, "Map each character in the file to the scene's character of that name."))
        .flag(f("name", "n", ArgType::String, "The imported clip's name."))
        .flag(f("at", "at", ArgType::Float, "The frame to schedule it at (the current one by default).")),
    );

    c.register(
        query_flags(Cmd::new(
            "character",
            "Create a character set from channels or objects (-n names it, -em for an empty one), add to one (-add), remove (-rm), clear (-cl). \
             -q lists its channels, -q -no its nodes, -q -at its attribute names; -im asks whether channels are in it. Returns its name.",
            character,
        ))
        .positional("channels or objects (the selection when none); the character when querying")
        .flag(f("name", "n", ArgType::String, "The new character's name."))
        .flag(f("addElement", "add", ArgType::String, "The character to add to."))
        .flag(f("forceElement", "fe", ArgType::String, "The character to move them to, from any other."))
        .flag(f("remove", "rm", ArgType::String, "The character to remove from."))
        .flag(f("clear", "cl", ArgType::String, "The character to empty."))
        .flag(f("isMember", "im", ArgType::String, "The character to test membership of."))
        .flag(f("empty", "em", ArgType::Bool, "Create it empty."))
        .flag(f("nodesOnly", "no", ArgType::Bool, "Query: the nodes rather than the channels."))
        .flag(f("attributes", "at", ArgType::Bool, "Query: the channels' attribute names."))
        .flag(f("library", "lib", ArgType::Bool, "Query: its clip library."))
        .flag(f("scheduler", "sc", ArgType::Bool, "Query: its clip scheduler."))
        .flag(f("excludeTranslate", "et", ArgType::Bool, "Leave out translate channels."))
        .flag(f("excludeRotate", "er", ArgType::Bool, "Leave out rotate channels."))
        .flag(f("excludeScale", "es", ArgType::Bool, "Leave out scale channels."))
        .flag(f("excludeVisibility", "ev", ArgType::Bool, "Leave out visibility."))
        .flag(f("excludeDynamic", "ed", ArgType::Bool, "Leave out dynamic (user-defined) attributes."))
        .flag(f("include", "in", ArgType::String, "The character to add to; what can't go in is left out with a warning."))
        .flag(f("anyMember", "am", ArgType::String, "Whether any of the items is in this character."))
        .flag(f("flatten", "fl", ArgType::String, "The character whose sub-characters give it their members."))
        .flag(f("union", "un", ArgType::String, "Query: the members of this character and the others named."))
        .flag(f("intersection", "int", ArgType::String, "Query: the members this character shares with all the others named."))
        .flag(f("subtract", "sub", ArgType::String, "Query: the members of this character not in the others named."))
        .flag(f("isIntersecting", "ii", ArgType::String, "Query: whether this character shares members with the others named."))
        .flag(f("split", "sp", ArgType::String, "The character the items leave for a new one."))
        .flag(f("noWarnings", "nw", ArgType::Bool, "No warnings for items that can't be added."))
        .flag(f("text", "t", ArgType::String, "A note kept with the character."))
        .flag(f("memberIndex", "mi", ArgType::Any, "Query: the member at this index, or the index of the member named."))
        .flag(f("characterPlug", "cp", ArgType::Bool, "Query: the character's plug for the member named."))
        .flag(f("userAlias", "ua", ArgType::Any, "Query: the alias given to the character's plug for a member, or an empty string."))
        .flag(f("root", "rt", ArgType::String, "A transform to be the character's root, with a characterOffset node."))
        .flag(f("offsetNode", "ofs", ArgType::Bool, "Query: the characterOffset node."))
        .flag(f("addOffsetObject", "aoo", ArgType::String, "The character whose offset objects the selected members join; -q lists them."))
        .flag(f("removeOffsetObject", "roo", ArgType::String, "The character whose offset objects the selected members leave.")),
    );

    c.register(
        query_flags(Cmd::new(
            "currentCharacters",
            "The characters keys go to when nothing is selected. Names set them, -cl clears them, -q lists them.",
            |s, a| {
                // With no names and no flags the command queries, as the bundled scripts call it; -clear clears.
                if a.bool("query") || (!a.has("clear") && a.named().is_empty()) {
                    return Ok(json!(s.current_characters.iter().map(|&c| s.graph.path(c)).collect::<Vec<_>>()));
                }
                let mut ids = Vec::new();
                if !a.bool("clear") {
                    for n in a.named() {
                        ids.push(character_arg(&s.graph, &n, "currentCharacters")?);
                    }
                }
                s.current_characters = ids;
                Ok(json!(s.current_characters.iter().map(|&c| s.graph.path(c)).collect::<Vec<_>>()))
            },
        ))
        .positional("characters")
        .flag(f("clear", "cl", ArgType::Bool, "No current character."))
        .undoable(false),
    );

    c.register(
        query_flags(Cmd::new(
            "clip",
            "Make a clip of a character's keys between -s and -end (all of them when not given): the keys move to a source clip and, unless -sc is off, it is scheduled. \
             Returns the source clip and the clip. -q -ac and -q -asc list clips, -rm -n removes one from the schedule.",
            clip,
        ))
        .positional("the character (the current one when none)")
        .flag(f("name", "n", ArgType::String, "The clip's name."))
        .flag(f("character", "ch", ArgType::String, "The character."))
        .flag(f("startTime", "s", ArgType::Float, "Start of the keys taken."))
        .flag(f("endTime", "end", ArgType::Float, "End of the keys taken."))
        .flag(f("st", "st", ArgType::Float, "As -s."))
        .flag(f("et", "et", ArgType::Float, "As -end."))
        .flag(f("scheduleClip", "sc", ArgType::Bool, "Schedule it as well as making the source (on by default)."))
        .flag(f("scheduleStart", "ss", ArgType::Float, "Where to schedule it (where the keys were)."))
        .flag(f("sourceClipName", "scn", ArgType::String, "The source clip's name (the clip's plus Source)."))
        .flag(f("leaveOriginal", "lo", ArgType::Bool, "Copy the keys rather than move them: the character keeps its curves."))
        .flag(f("allRelative", "ar", ArgType::Bool, "The clip adds to what is under it."))
        .flag(f("allAbsolute", "aa", ArgType::Bool, "The clip replaces what is under it (the default)."))
        .flag(f("absolute", "abs", ArgType::Bool, "As -allAbsolute, which it predates."))
        .flag(f("allClips", "ac", ArgType::Bool, "Query: the scheduled clips."))
        .flag(f("allSourceClips", "asc", ArgType::Bool, "Query: the source clips."))
        .flag(f("remove", "rm", ArgType::Bool, "Take the clip off the schedule."))
        .flag(f("cache", "ca", ArgType::String, "Make a clip from a cache node and expose its keyable channels."))
        .flag(f("useChannel", "uc", ArgType::Any, "Only this channel of the character goes into the clip (attr or node.attr); more than once for several.").multi(1))
        .flag(f("split", "sp", ArgType::Float, "Split the clip -n names at this time: it ends there and a new clip, with its own source, carries on. Returns the two."))
        .flag(f("duplicate", "d", ArgType::Bool, "Copy the clip -n names, with a copy of its source, to -startTime on a track where it fits. Returns the copy."))
        .flag(f("newName", "nn", ArgType::String, "Rename the clip (or source clip) -n names."))
        .flag(f("copy", "c", ArgType::Bool, "Copy the clips named by -n or given, for -paste."))
        .flag(f("paste", "p", ArgType::Bool, "Paste the copied clips on the character, at -startTime (the current frame by default), with copies of their sources."))
        .flag(f("pasteInstance", "pi", ArgType::Bool, "As -paste, but on the character they came from the clips share their sources."))
        .flag(f("mapMethod", "mm", ArgType::String, "How -paste matches channels: byAttrOrder (the default), byAttrName or byNodeName.")),
    );

    c.register(
        query_flags(Cmd::new(
            "clipSchedule",
            "A character's schedule. -q gives one line per clip: name, index, start, source start, source end, scale, pre cycle, post cycle, hold. -e with -n or -ci changes a clip \
             (-s, -sc, -ss, -se, -c, -w, -t, -en, -m, -so) or -rm removes it; -ins schedules a source clip again.",
            clip_schedule,
        ))
        .positional("the scheduler, or its character")
        .flag(f("name", "n", ArgType::String, "The clip."))
        .flag(f("clipIndex", "ci", ArgType::Int, "The clip, by index."))
        .flag(f("start", "s", ArgType::Float, "When it starts."))
        .flag(f("sourceStart", "ss", ArgType::Float, "The first of its source used."))
        .flag(f("sourceEnd", "se", ArgType::Float, "The last of its source used."))
        .flag(f("scale", "sc", ArgType::Float, "Its speed: 2 takes twice as long."))
        .flag(f("cycle", "c", ArgType::Float, "How many times it plays."))
        .flag(f("preCycle", "prc", ArgType::Float, "How many times it plays before its start."))
        .flag(f("weight", "w", ArgType::Float, "Its weight."))
        .flag(f("track", "t", ArgType::Any, "Its track; in query mode it is a switch that reads the clip's track."))
        .flag(f("shift", "sh", ArgType::Int, "Move it this many tracks."))
        .flag(f("hold", "h", ArgType::Float, "Frames held at the end."))
        .flag(f("postHold", "ph", ArgType::Float, "Frames held after."))
        .flag(f("preHold", "prh", ArgType::Float, "Frames held before."))
        .flag(f("enable", "en", ArgType::Bool, "Plays or not."))
        .flag(f("mute", "m", ArgType::Bool, "Muted or not."))
        .flag(f("solo", "so", ArgType::Bool, "Soloed or not."))
        .flag(f("lock", "l", ArgType::Bool, "Locked or not."))
        .flag(f("group", "grp", ArgType::Any, "Its group's name (a string) or order (a number); false takes it out of its group."))
        .flag(f("groupIndex", "gri", ArgType::Int, "Its group's order among the character's groups."))
        .flag(f("groupName", "gn", ArgType::String, "Its group's name; an empty name takes it out of its group."))
        .flag(f("remove", "rm", ArgType::Bool, "Take it off the schedule."))
        .flag(f("instance", "ins", ArgType::String, "Schedule this source clip."))
        .flag(f("insertTrack", "it", ArgType::Int, "Open a track here."))
        .flag(f("removeTrack", "rt", ArgType::Int, "Remove this track and its clips."))
        .flag(f("removeEmptyTracks", "ret", ArgType::Bool, "Close up empty tracks."))
        .flag(f("allRelative", "ar", ArgType::Bool, "It adds to what is under it."))
        .flag(f("allAbsolute", "aa", ArgType::Bool, "It replaces what is under it."))
        .flag(f("postCycle", "poc", ArgType::Float, "How many times it plays from its start, as -cycle."))
        .flag(f("blend", "b", ArgType::List, "Blend the two clips at these indices: from the earlier to the later across their overlap, or the gap between them.").multi(2))
        .flag(f("removeBlend", "rb", ArgType::List, "Take off the blend between the two clips at these indices.").multi(2))
        .flag(f("listPairs", "lp", ArgType::Bool, "Query: each blend, as the indices of its clips (\"0,1\")."))
        .flag(f("sourceClipName", "scn", ArgType::Bool, "Query: the source clip of the clip -ci or -n names."))
        .flag(f("character", "ch", ArgType::Bool, "Query: the characters the scheduler plays."))
        .flag(f("shiftIndex", "shi", ArgType::Any, "With -shift: the clips to move, by index, more than once for several.").multi(1)),
    );

    c.register(
        Cmd::new(
            "clipKeys",
            "Edit keys in source clips shown by the Dope Sheet: -keys [[curve, index], ...] with the source-clip curve ids the clipAnimCurves query gives, \
             or -curves [...] with -insert. Moves, sets, retimes, snaps, copies, pastes and deletes keys in the source, so the scheduled clips play them.",
            clip_keys,
        )
        .flag(f("keys", "k", ArgType::List, "The keys: [[curve, index], ...]."))
        .flag(f("curves", "c", ArgType::List, "Source-clip curve ids to insert on or paste onto."))
        .flag(f("timeOffset", "dt", ArgType::Float, "Frames to move them by."))
        .flag(f("valueOffset", "dv", ArgType::Float, "Value to move them by."))
        .flag(f("time", "t", ArgType::Float, "Frame to put them at, or to insert at."))
        .flag(f("value", "v", ArgType::Float, "Value to give them, or to insert."))
        .flag(f("inTangentType", "itt", ArgType::String, "Tangent into them.").choices(anim::Tangent::NAMES))
        .flag(f("outTangentType", "ott", ArgType::String, "Tangent out of them.").choices(anim::Tangent::NAMES))
        .flag(f("breakdown", "bd", ArgType::Bool, "Make them breakdowns, or normal keys."))
        .flag(f("delete", "del", ArgType::Bool, "Remove them."))
        .flag(f("insert", "i", ArgType::Bool, "Insert keys on the named curves at -time."))
        .flag(f("timeScale", "ts", ArgType::Float, "Scale their times about -timePivot."))
        .flag(f("timePivot", "tp", ArgType::Float, "Pivot for -timeScale."))
        .flag(f("valueScale", "vs", ArgType::Float, "Scale their values about -valuePivot."))
        .flag(f("valuePivot", "vp", ArgType::Float, "Pivot for -valueScale."))
        .flag(f("timeMultiple", "tm", ArgType::Float, "Snap their times to this multiple."))
        .flag(f("valueMultiple", "vm", ArgType::Float, "Snap their values to this multiple."))
        .flag(f("mergeDuplicate", "md", ArgType::Bool, "Let a snapped key merge onto a neighbour at the same time."))
        .flag(f("copy", "cp", ArgType::Bool, "Copy the selected keys to the key clipboard."))
        .flag(f("cut", "ct", ArgType::Bool, "Copy the selected keys to the key clipboard and delete them."))
        .flag(f("paste", "pst", ArgType::Bool, "Paste the key clipboard onto -curves."))
        .flag(f("option", "o", ArgType::String, "Paste mode: merge (default), insert, replace or replaceCompletely."))
        .flag(f("includeUpperBound", "iub", ArgType::Bool, "Whether a paste replace range's end counts.")),
    );

    c.register(
        query_flags(Cmd::new(
            "pose",
            "Keep a character's current values as a pose (-n names it), or apply one (-a -n). -q -ap lists them. Returns the pose's name.",
            pose,
        ))
        .positional("the character (the current one when none)")
        .flag(f("name", "n", ArgType::String, "The pose."))
        .flag(f("apply", "a", ArgType::Bool, "Apply the pose."))
        .flag(f("allPoses", "ap", ArgType::Bool, "Query: all poses.")),
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Scene files: what a character holds, by member position, for the file's layout (see ma_file/characters.rs).

/// A character as a file keeps it. Source clips' curves are keyed by member position, not by element.
pub(crate) struct Saved {
    pub members: Vec<PlugRef>,
    /// The library's name and its source clips: {name: {start, end, curves: {position: keys}}}.
    pub library: Option<(String, Value)>,
    /// The scheduler's name and its clips, as `clipSchedule` keeps them.
    pub scheduler: Option<(String, Value)>,
    pub has_poses: bool,
}

pub(crate) fn saved(g: &Graph, c: NodeId) -> Saved {
    let list: Vec<((i32, String, i32), PlugRef)> = member_list(g, c).into_iter().filter_map(|m| member_plug(g, c, &m).map(|p| (m, p))).collect();
    let position: std::collections::HashMap<String, usize> = list.iter().enumerate().map(|(k, (m, _))| (m.0.to_string(), k)).collect();
    let library = library_of(g, c).map(|l| {
        let mut sources = node_json(g, l, LIB_SOURCES);
        if let Some(o) = sources.as_object_mut() {
            for src in o.values_mut() {
                let curves: Map<String, Value> = src.get("curves").and_then(Value::as_object).map(|cs| cs.iter().filter_map(|(e, k)| Some((position.get(e)?.to_string(), k.clone()))).collect()).unwrap_or_default();
                src["curves"] = Value::Object(curves);
            }
        }
        (g.path(l), sources)
    });
    let has_poses = library_of(g, c).is_some_and(|l| node_json(g, l, LIB_POSES).as_object().is_some_and(|o| !o.is_empty()));
    let scheduler = scheduler_of(g, c).map(|x| (g.path(x), node_json(g, x, SCHED_CLIPS)));
    Saved { members: list.into_iter().map(|(_, p)| p).collect(), library, scheduler, has_poses }
}


/// Whether a plug is a clip channel's base: the keys left outside the clips.
pub(crate) fn is_channel_base(g: &Graph, p: &PlugRef) -> bool {
    is_clip_channel(g, p.node) && p.attr == CH_BASE as i32
}

/// Puts a standalone clip library from a file into the graph, under the file's name.
pub(crate) fn restore_library(g: &mut Graph, name: &str, sources: Value, channels: Value) -> CmdResult<NodeId> {
    let t = types::find("clipLibrary").unwrap();
    let lib = g.create_node(&t, name, NO_NODE, false)?;
    set_json(g, lib, LIB_SOURCES, sources)?;
    set_json(g, lib, LIB_POSES, json!({}))?;
    set_json(g, lib, LIB_CHANNELS, channels)?;
    Ok(lib)
}

/// Makes a character from a file: its members, then its library and scheduler under the file's names, with the
/// channels that play the clips. Source clips' curves come keyed by member position.
pub(crate) fn restore(g: &mut Graph, name: &str, plugs: &[PlugRef], library: Option<(String, Value)>, scheduler: Option<(String, Value)>) -> CmdResult<NodeId> {
    let t = types::find("character").unwrap();
    let c = g.create_node(&t, name, NO_NODE, true)?;
    add_members(g, c, plugs)?;
    if library.is_none() && scheduler.is_none() {
        return Ok(c);
    }
    let (lib, sched) = ensure_clip_nodes(g, c)?;
    let elements: Vec<String> = member_list(g, c).iter().map(|m| m.0.to_string()).collect();
    if let Some((lname, mut sources)) = library {
        if let Some(o) = sources.as_object_mut() {
            for src in o.values_mut() {
                let curves: Map<String, Value> = src.get("curves").and_then(Value::as_object).map(|cs| cs.iter().filter_map(|(k, keys)| Some((elements.get(k.parse::<usize>().ok()?)?.clone(), keys.clone()))).collect()).unwrap_or_default();
                src["curves"] = Value::Object(curves);
            }
        }
        set_json(g, lib, LIB_SOURCES, sources)?;
        let _ = g.rename(lib, &lname);
    }
    let has_clips = scheduler.as_ref().is_some_and(|(_, c)| c.as_array().is_some_and(|a| !a.is_empty()));
    if let Some((sname, clips)) = scheduler {
        set_json(g, sched, SCHED_CLIPS, clips)?;
        let _ = g.rename(sched, &sname);
    }
    if has_clips {
        wire_channels(g, c, lib, sched)?;
    }
    sync_all_clip_curves(g);
    Ok(c)
}

// ---------------------------------------------------------------------------------------------------------------------
// Trax Editor clip files: export and import of animation clips

/// A character's channels: each member's element, its node's name and its attribute's name.
pub(crate) fn channel_names(g: &Graph, c: NodeId) -> Vec<(i32, String, String)> {
    member_list(g, c)
        .into_iter()
        .filter_map(|m| {
            let p = member_plug(g, c, &m)?;
            Some((m.0, g.node(p.node)?.name.clone(), anim::channel_name(g, &p)))
        })
        .collect()
}

/// The character a clip import goes to: the one named, the current one, or the one selected.
fn clip_target(s: &Session, a: &Args, cmd: &str) -> CmdResult<NodeId> {
    if let Some(name) = a.get("character").and_then(Value::as_str) {
        return character_arg(&s.graph, name, cmd);
    }
    if let Some(&c) = s.current_characters.first() {
        return Ok(c);
    }
    if let Some(&c) = s.graph.selection().iter().find(|&&n| is_character(&s.graph, n)) {
        return Ok(c);
    }
    fail!("{cmd}: select a character")
}

/// Adds a source clip and schedules it: the curves are keyed by the target's member elements.
fn add_source_clip(g: &mut Graph, c: NodeId, lib: NodeId, sched: NodeId, curves: Map<String, Value>, start: f64, end: f64, at: f64, wanted: &str) -> CmdResult<Option<String>> {
    if curves.is_empty() {
        return Ok(None);
    }
    let mut sources = node_json(g, lib, LIB_SOURCES);
    let taken: Vec<String> = sources.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let source = unique_in(&taken, &format!("{wanted}Source"));
    sources.as_object_mut().unwrap().insert(source.clone(), json!({"start": start, "end": end, "curves": Value::Object(curves)}));
    set_json(g, lib, LIB_SOURCES, sources)?;
    let mut list = node_json(g, sched, SCHED_CLIPS);
    let taken: Vec<String> = list.as_array().map(|a| a.iter().filter_map(|x| x.get("name")?.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let name = unique_in(&taken, wanted);
    let span = (at, at + (end - start).max(1.0));
    let track = free_track(list.as_array().map(Vec::as_slice).unwrap_or(&[]), span, 0);
    list.as_array_mut().unwrap().push(json!({
        "name": name, "source": source, "start": at, "sourceStart": start, "sourceEnd": end, "scale": 1.0,
        "preCycle": 0.0, "postCycle": 1.0, "weight": 1.0, "enabled": true, "track": track, "relative": false
    }));
    set_json(g, sched, SCHED_CLIPS, list)?;
    wire_channels(g, c, lib, sched)?;
    sync_all_clip_curves(g);
    Ok(Some(name))
}

/// Adds another character's sources and clips (from an imported clip file) to this one, mapping each source curve's
/// member to the member of the same node and attribute here.
pub(crate) fn add_imported_clips(
    g: &mut Graph,
    c: NodeId,
    sources: &Map<String, Value>,
    clips: &[Value],
    from_channels: &[(i32, String, String)],
    at: f64,
    wanted: &str,
) -> CmdResult<Vec<String>> {
    let (lib, sched) = ensure_clip_nodes(g, c)?;
    let here = channel_names(g, c);
    let target_of = |node: &str, attr: &str| -> Option<String> {
        here.iter()
            .find(|h| h.1 == node && h.2 == attr)
            .or_else(|| here.iter().find(|h| h.2 == attr))
            .map(|h| h.0.to_string())
    };
    let mut taken: Vec<String> = node_json(g, lib, LIB_SOURCES).as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let mut renamed: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut made = Vec::new();
    for (src, info) in sources {
        let mut curves = Map::new();
        for (elem, keys) in info.get("curves").and_then(Value::as_object).into_iter().flatten() {
            let Some(from) = from_channels.iter().find(|f| f.0.to_string() == *elem) else { continue };
            let Some(target) = target_of(&from.1, &from.2) else { continue };
            curves.insert(target, keys.clone());
        }
        if curves.is_empty() {
            continue;
        }
        let name = unique_in(&taken, &format!("{wanted}Source"));
        taken.push(name.clone());
        let mut lib_sources = node_json(g, lib, LIB_SOURCES);
        lib_sources.as_object_mut().unwrap().insert(
            name.clone(),
            json!({"start": info.get("start").and_then(Value::as_f64).unwrap_or(0.0), "end": info.get("end").and_then(Value::as_f64).unwrap_or(0.0), "curves": Value::Object(curves)}),
        );
        set_json(g, lib, LIB_SOURCES, lib_sources)?;
        made.push(name.clone());
        renamed.insert(src.clone(), name);
    }
    // The file's clips, scheduled at the import's frame: their spacing is kept.
    let mut list = node_json(g, sched, SCHED_CLIPS);
    let taken_names: Vec<String> = list.as_array().map(|a| a.iter().filter_map(|x| x.get("name")?.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let mut taken_names = taken_names;
    let first = clips
        .iter()
        .filter(|one| renamed.contains_key(one.get("source").and_then(Value::as_str).unwrap_or("")))
        .filter_map(|one| one.get("start").and_then(Value::as_f64))
        .fold(f64::MAX, f64::min);
    let shift = if first.is_finite() { at - first } else { 0.0 };
    for one in clips {
        let src = one.get("source").and_then(Value::as_str).unwrap_or("");
        if !renamed.contains_key(src) {
            continue;
        }
        let mut clip = one.clone();
        let name = unique_in(&taken_names, clip.get("name").and_then(Value::as_str).unwrap_or("clip1"));
        taken_names.push(name.clone());
        clip["name"] = json!(name);
        clip["source"] = json!(renamed[src]);
        clip["start"] = json!(clip.get("start").and_then(Value::as_f64).unwrap_or(0.0) + shift);
        clip.as_object_mut().unwrap().remove("blends");
        let span = clip_span(&clip);
        clip["track"] = json!(free_track(list.as_array().map(Vec::as_slice).unwrap_or(&[]), span, 0));
        list.as_array_mut().unwrap().push(clip);
        made.push(name);
    }
    set_json(g, sched, SCHED_CLIPS, list)?;
    wire_channels(g, c, lib, sched)?;
    sync_all_clip_curves(g);
    Ok(made)
}

/// The connection pairs of an animation file: the curve's name and the plug it drives.
fn connect_pairs(text: &str) -> Vec<(String, String)> {
    let quoted = |line: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = line;
        while let Some(a) = rest.find('"') {
            let after = &rest[a + 1..];
            let Some(b) = after.find('"') else { break };
            out.push(after[..b].to_string());
            rest = &after[b + 1..];
        }
        out
    };
    text.lines()
        .filter(|l| l.trim_start().starts_with("connectAttr"))
        .filter_map(|l| {
            let q = quoted(l);
            (q.len() == 2).then(|| (q[0].trim_end_matches(".o").to_string(), q[1].clone()))
        })
        .collect()
}

/// "|a:b|node.translateX" → ("node", "translateX").
fn split_dest(dest: &str) -> Option<(String, String)> {
    let (node, attr) = dest.rsplit_once('.')?;
    let leaf = node.rsplit('|').next()?.rsplit(':').next()?;
    Some((leaf.to_string(), attr.to_string()))
}

/// The character a curve file names in its `fileInfo "clipCharacter"`, when it does.
fn curve_file_character(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("fileInfo")?;
        let mut quoted = rest.split('"');
        let _ = quoted.next()?;
        let key = quoted.next()?;
        let _ = quoted.next()?;
        let value = quoted.next()?;
        (key == "clipCharacter" && !value.is_empty()).then(|| value.to_string())
    })
}

/// Samples the picked clips' result over their span, frame by frame, for each member of the character.
fn sample_selection(s: &mut Session, c: NodeId, list: &[Value], picked: &[usize], lo: f64, hi: f64) -> CmdResult<Vec<(i32, String, String, Keys)>> {
    let members: Vec<(i32, PlugRef)> = member_list(&s.graph, c).into_iter().filter_map(|m| member_plug(&s.graph, c, &m).map(|p| (m.0, p))).collect();
    let sched = scheduler_of(&s.graph, c);
    let old = sched.map(|n| node_json(&s.graph, n, SCHED_CLIPS));
    if let Some(n) = sched {
        // Only the picked clips play while sampling.
        let mut only = list.to_vec();
        for (i, clip) in only.iter_mut().enumerate() {
            if !picked.contains(&i) {
                clip["enabled"] = json!(false);
            }
        }
        set_json(&mut s.graph, n, SCHED_CLIPS, Value::Array(only))?;
    }
    let now = anim::frame(&s.graph);
    let rg = anim::range();
    let mut series: Vec<Keys> = vec![Keys::default(); members.len()];
    let mut t = lo;
    while t <= hi + 1e-9 {
        anim::set_frame(&mut s.graph, t);
        s.graph.evaluate();
        for (k, (_, p)) in members.iter().enumerate() {
            let v = anim::plug_scalar(&mut s.graph, p);
            series[k].keys.push(anim::Key::new(t, v, rg.default_in, rg.default_out));
        }
        t += 1.0;
    }
    anim::set_frame(&mut s.graph, now);
    if let (Some(n), Some(clips)) = (sched, old) {
        set_json(&mut s.graph, n, SCHED_CLIPS, clips)?;
    }
    let names = channel_names(&s.graph, c);
    let mut out = Vec::new();
    for (k, (elem, p)) in members.iter().enumerate() {
        if series[k].keys.is_empty() {
            continue;
        }
        let (node, attr) = names
            .iter()
            .find(|n| n.0 == *elem)
            .map(|n| (n.1.clone(), n.2.clone()))
            .unwrap_or_else(|| (s.graph.node(p.node).map(|n| n.name.clone()).unwrap_or_default(), anim::channel_name(&s.graph, p)));
        out.push((*elem, node, attr, series[k].clone()));
    }
    Ok(out)
}

/// The nodes the exported file needs for its channels to map back: the character and its member transforms.
fn clip_only(s: &Session, c: NodeId) -> Vec<NodeId> {
    let mut only = vec![c];
    for p in member_list(&s.graph, c).iter().filter_map(|m| member_plug(&s.graph, c, m)) {
        let mut n = p.node;
        while n != NO_NODE && !only.contains(&n) {
            only.push(n);
            n = s.graph.parent(n);
        }
    }
    only
}

fn clip_export(s: &mut Session, a: &Args) -> CmdResult {
    let Some(path) = a.pos_str(0).map(str::to_string) else { fail!("clipExport: a path is needed") };
    let name = a
        .get("character")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| s.current_characters.first().map(|&c| s.graph.path(c)))
        .or_else(|| s.graph.selection().iter().copied().find(|&n| is_character(&s.graph, n)).map(|n| s.graph.path(n)));
    let Some(name) = name else { fail!("clipExport: select a character") };
    let c = character_arg(&s.graph, &name, "clipExport")?;
    let (Some(_), Some(sched)) = (library_of(&s.graph, c), scheduler_of(&s.graph, c)) else { fail!("clipExport: {name} has no clips") };
    let list = node_json(&s.graph, sched, SCHED_CLIPS).as_array().cloned().unwrap_or_default();
    let mut wanted: Vec<String> = match a.get("clips") {
        Some(Value::Array(v)) => v.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        Some(Value::String(x)) => vec![x.clone()],
        _ => Vec::new(),
    };
    if wanted.is_empty() {
        if let Some(n) = a.get("clip").and_then(Value::as_str) {
            wanted.push(n.to_string());
        } else if let Some(i) = a.get("clipIndex").and_then(Value::as_u64) {
            if let Some(v) = list.get(i as usize) {
                wanted.push(v.get("name").and_then(Value::as_str).unwrap_or("").to_string());
            }
        }
    }
    if wanted.is_empty() {
        fail!("clipExport: name the clips to export");
    }
    let mut picked: Vec<usize> = Vec::new();
    for n in &wanted {
        let Some(i) = list.iter().position(|c| c.get("name").and_then(Value::as_str) == Some(n.as_str())) else { fail!("clipExport: no clip named {n}") };
        if !picked.contains(&i) {
            picked.push(i);
        }
    }
    // A blend names another clip: it goes along, so the blend still means the same in the file.
    let mut k = 0;
    while k < picked.len() {
        for b in list[picked[k]].get("blends").and_then(Value::as_array).into_iter().flatten() {
            let other = b.get("clip").and_then(Value::as_str).unwrap_or("");
            if let Some(j) = list.iter().position(|x| x.get("name").and_then(Value::as_str) == Some(other)) {
                if !picked.contains(&j) {
                    picked.push(j);
                }
            }
        }
        k += 1;
    }
    picked.sort_unstable();
    let single = a.bool("single");
    let baked = a.bool("baked") || single;
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".fbx") {
        export_clip_fbx(s, c, &list, &picked, &path)?;
        return Ok(json!(path));
    }
    let format = crate::ma_file::Format::of_path(&path);
    let bounds = {
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        for &i in &picked {
            let (a, b) = clip_span(&list[i]);
            lo = lo.min(a);
            hi = hi.max(b);
        }
        (lo, hi)
    };
    if baked {
        let (lo, hi) = bounds;
        let samples = sample_selection(s, c, &list, &picked, lo, hi)?;
        if single {
            // One new source of the sampled result and one clip of it.
            let base = a
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| list[picked[0]].get("name").and_then(Value::as_str).map(|n| format!("{n}Baked")))
                .unwrap_or_else(|| "bakedClip".to_string());
            let (lib, _) = ensure_clip_nodes(&mut s.graph, c)?;
            let old_sources = node_json(&s.graph, lib, LIB_SOURCES);
            let old_clips = node_json(&s.graph, sched, SCHED_CLIPS);
            let mut curves = Map::new();
            for (elem, _, _, keys) in &samples {
                curves.insert(elem.to_string(), crate::plug::Data::to_json(keys));
            }
            let source = format!("{base}Source");
            let mut sources = Map::new();
            sources.insert(source.clone(), json!({"start": lo, "end": hi, "curves": Value::Object(curves)}));
            set_json(&mut s.graph, lib, LIB_SOURCES, Value::Object(sources))?;
            set_json(
                &mut s.graph,
                sched,
                SCHED_CLIPS,
                json!([{
                    "name": base, "source": source, "start": lo, "sourceStart": lo, "sourceEnd": hi, "scale": 1.0,
                    "preCycle": 0.0, "postCycle": 1.0, "weight": 1.0, "enabled": true, "track": 0, "relative": false
                }]),
            )?;
            let r = crate::ma_file::write_only(s, &path, format, &clip_only(s, c));
            set_json(&mut s.graph, lib, LIB_SOURCES, old_sources)?;
            set_json(&mut s.graph, sched, SCHED_CLIPS, old_clips)?;
            for w in r.map_err(aztek_ops::CommandError::new)? {
                log::warn!("{w}");
            }
            return Ok(json!(path));
        }
        // Curves alone, sampled frame by frame.
        let mut used: Vec<String> = Vec::new();
        let mut out = Vec::new();
        for (_, node, attr, keys) in &samples {
            let base = format!("{node}_{attr}");
            let mut cname = base.clone();
            let mut n = 1;
            while used.contains(&cname) || s.graph.find(&cname).ok().flatten().is_some() {
                cname = format!("{base}{n}");
                n += 1;
            }
            used.push(cname.clone());
            let ty = if attr.starts_with("rotate") || attr.starts_with("rx") || attr.starts_with("ry") || attr.starts_with("rz") { "animCurveTA" } else if attr.starts_with("translate") || attr.starts_with("tx") || attr.starts_with("ty") || attr.starts_with("tz") { "animCurveTL" } else { "animCurveTU" };
            let dest = format!("{node}.{attr}");
            out.push(crate::ma_file::CurveOut { ty, name: cname, keys: keys.clone(), dest });
        }
        crate::ma_file::write_curve_file(s, &path, format, &name, &out).map_err(aztek_ops::CommandError::new)?;
        return Ok(json!(path));
    }
    // The picked clips as they are, with their sources and all their attributes.
    let (lib, _) = ensure_clip_nodes(&mut s.graph, c)?;
    let old_sources = node_json(&s.graph, lib, LIB_SOURCES);
    let old_clips = node_json(&s.graph, sched, SCHED_CLIPS);
    let mut sources = Map::new();
    for &i in &picked {
        let src = list[i].get("source").and_then(Value::as_str).unwrap_or("");
        if let Some(v) = old_sources.get(src) {
            sources.insert(src.to_string(), v.clone());
        }
    }
    let clips: Vec<Value> = picked.iter().map(|&i| list[i].clone()).collect();
    set_json(&mut s.graph, lib, LIB_SOURCES, Value::Object(sources))?;
    set_json(&mut s.graph, sched, SCHED_CLIPS, Value::Array(clips))?;
    let r = crate::ma_file::write_only(s, &path, format, &clip_only(s, c));
    set_json(&mut s.graph, lib, LIB_SOURCES, old_sources)?;
    set_json(&mut s.graph, sched, SCHED_CLIPS, old_clips)?;
    for w in r.map_err(aztek_ops::CommandError::new)? {
        log::warn!("{w}");
    }
    Ok(json!(path))
}

/// `.fbx`: the picked clips' result sampled by the FBX exporter over their span, without changing the selection.
fn export_clip_fbx(s: &mut Session, c: NodeId, list: &[Value], picked: &[usize], path: &str) -> CmdResult {
    let objects: Vec<_> = member_plugs(&s.graph, c).into_iter().map(|p| p.node).collect();
    if objects.is_empty() {
        fail!("clipExport: {path}: the character has no members to animate");
    }
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for &i in picked {
        let (a, b) = clip_span(&list[i]);
        lo = lo.min(a);
        hi = hi.max(b);
    }
    let old = anim::range();
    let sched = scheduler_of(&s.graph, c);
    let old_clips = sched.map(|n| node_json(&s.graph, n, SCHED_CLIPS));
    let result = (|| -> CmdResult {
        s.run("playbackOptions", json!({"minTime": lo, "maxTime": hi}))?;
        if let Some(n) = sched {
            let mut only = list.to_vec();
            for (i, clip) in only.iter_mut().enumerate() {
                if !picked.contains(&i) {
                    clip["enabled"] = json!(false);
                }
            }
            set_json(&mut s.graph, n, SCHED_CLIPS, Value::Array(only))?;
        }
        crate::fbx_export::export(s, path, &objects)?;
        Ok(json!(path))
    })();
    if let Some(n) = sched {
        if let Some(clips) = old_clips {
            let _ = set_json(&mut s.graph, n, SCHED_CLIPS, clips);
        }
    }
    let _ = s.run("playbackOptions", json!({"minTime": old.min, "maxTime": old.max}));
    result
}

fn clip_import(s: &mut Session, a: &Args) -> CmdResult {
    let Some(path) = a.pos_str(0).map(str::to_string) else { fail!("clipImport: a path is needed") };
    if path.to_ascii_lowercase().ends_with(".fbx") {
        let takes = crate::fbx_import::animation_takes(&path)?;
        let targets = if a.bool("toCharacters") {
            s.graph.nodes().into_iter().filter(|&n| is_character(&s.graph, n)).collect()
        } else {
            vec![clip_target(s, a, "clipImport")?]
        };
        let mut made = Vec::new();
        for target in targets {
            let channels = channel_names(&s.graph, target);
            let mut at = a.float("at", anim::frame(&s.graph));
            for take in &takes {
                let mut per = Map::new();
                for (node, attr, keys) in &take.curves {
                    let mut matches = channels.iter().filter(|(_, n, k)| k == attr && n.rsplit(':').next() == node.rsplit(':').next());
                    let Some(first) = matches.next() else { continue };
                    let member = if matches.next().is_none() {
                        first
                    } else if let Some(exact) = channels.iter().find(|(_, n, k)| n == node && k == attr) {
                        exact
                    } else {
                        continue;
                    };
                    if per.insert(member.0.to_string(), crate::plug::Data::to_json(keys)).is_some() {
                        fail!("clipImport: multiple FBX curves drive {node}.{attr} in {}", take.name);
                    }
                }
                if per.is_empty() { continue; }
                let (lib, sched) = ensure_clip_nodes(&mut s.graph, target)?;
                let name = a.get("name").and_then(Value::as_str).unwrap_or(&take.name);
                let name = if name.is_empty() { "importedClip" } else { name };
                if let Some(clip) = add_source_clip(&mut s.graph, target, lib, sched, per, take.start, take.end, at, name)? {
                    made.push(clip);
                    at += (take.end - take.start).max(1.0);
                }
            }
        }
        if made.is_empty() { fail!("clipImport: no matching animation channels in {path}"); }
        return Ok(json!(made));
    }
    let to_characters = a.bool("toCharacters");
    let at = a.get("at").and_then(Value::as_f64).unwrap_or_else(|| anim::frame(&s.graph));
    let wanted = a.get("name").and_then(Value::as_str).unwrap_or("importedClip").to_string();
    // The file in a session of its own: nothing it holds is left in this scene.
    let mut temp = Session::new();
    let _ = crate::ma_file::import_scene(&mut temp, &path).map_err(aztek_ops::CommandError::new)?;
    let text = crate::ma_file::scene_text(&path).map_err(aztek_ops::CommandError::new)?;
    let files: Vec<(String, NodeId, Saved)> = temp
        .graph
        .nodes()
        .into_iter()
        .filter(|&n| is_character(&temp.graph, n))
        .map(|n| (temp.graph.path(n), n, saved(&temp.graph, n)))
        .collect();
    let has_clip_data = files.iter().any(|(_, _, sv)| sv.library.is_some() && sv.scheduler.is_some());
    let mut made: Vec<String> = Vec::new();
    if has_clip_data {
        let target = if to_characters { None } else { Some(clip_target(s, a, "clipImport")?) };
        for (name, node, sv) in &files {
            let Some((_, sources)) = &sv.library else { continue };
            let Some((_, clips)) = &sv.scheduler else { continue };
            let Some(sources) = sources.as_object() else { continue };
            let Some(clips) = clips.as_array() else { continue };
            let dest = match target {
                Some(t) => t,
                None => match s.graph.find(name).ok().flatten().filter(|&n| is_character(&s.graph, n)) {
                    Some(t) => t,
                    None => continue,
                },
            };
            let from = channel_names(&temp.graph, *node);
            made.extend(add_imported_clips(&mut s.graph, dest, sources, clips, &from, at, &wanted)?);
        }
    } else {
        // A file of curves alone: each connection names the plug its curve drives.
        let pairs = connect_pairs(&text);
        if pairs.is_empty() {
            fail!("clipImport: {path} holds no animation");
        }
        let mut curves: Vec<(String, String, Keys)> = Vec::new();
        for (curve, dest) in pairs {
            let Some((node, attr)) = split_dest(&dest) else { continue };
            let Some(c) = temp.graph.find(&curve).ok().flatten() else { continue };
            let keys = anim::keys_of(&temp.graph, c);
            if !keys.keys.is_empty() {
                curves.push((node, attr, keys));
            }
        }
        if curves.is_empty() {
            fail!("clipImport: {path} holds no keys");
        }
        let targets: Vec<NodeId> = if to_characters {
            let mut out: Vec<NodeId> = Vec::new();
            // The character the file names, or the characters whose members the curves' nodes are.
            if let Some(name) = curve_file_character(&text) {
                if let Some(t) = s.graph.find(&name).ok().flatten().filter(|&n| is_character(&s.graph, n)) {
                    out.push(t);
                }
            }
            if out.is_empty() {
                let nodes: Vec<String> = curves.iter().map(|(node, _, _)| node.clone()).collect();
                for c in s.graph.nodes() {
                    if !is_character(&s.graph, c) {
                        continue;
                    }
                    if channel_names(&s.graph, c).iter().any(|h| nodes.contains(&h.1)) {
                        out.push(c);
                    }
                }
            }
            out
        } else {
            vec![clip_target(s, a, "clipImport")?]
        };
        for target in targets {
            let here = channel_names(&s.graph, target);
            let mut per: Map<String, Value> = Map::new();
            let mut lo = f64::MAX;
            let mut hi = f64::MIN;
            for (node, attr, keys) in &curves {
                let element = here
                    .iter()
                    .find(|h| h.1 == *node && h.2 == *attr)
                    .or_else(|| here.iter().find(|h| h.2 == *attr))
                    .map(|h| h.0)
                    .filter(|_| !to_characters || here.iter().any(|h| h.1 == *node));
                let Some(element) = element else { continue };
                per.insert(element.to_string(), crate::plug::Data::to_json(keys));
                if let (Some(a), Some(b)) = (keys.keys.first().map(|k| k.t), keys.keys.last().map(|k| k.t)) {
                    lo = lo.min(a);
                    hi = hi.max(b);
                }
            }
            if per.is_empty() {
                continue;
            }
            let (lib, sched) = ensure_clip_nodes(&mut s.graph, target)?;
            if let Some(clip) = add_source_clip(&mut s.graph, target, lib, sched, per, lo, hi.max(lo + 1.0), at, &wanted)? {
                made.push(clip);
            }
        }
    }
    if made.is_empty() {
        fail!("clipImport: {path}: no clip could be imported onto the selected character");
    }
    Ok(json!(made))
}
