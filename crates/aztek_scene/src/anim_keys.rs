//! The key commands proper: setKeyframe, keyframe, cutKey and keyTangent, and what picks the keys they work on.
//!
//! Tangents follow the reference: a tangent is a vector (x in seconds, y in value). An unweighted curve uses only its direction
//! and evaluates as a Hermite cubic; a weighted curve is a cubic Bezier in time and value whose handles are a third of
//! the tangent. Angles are measured in that space, so `-ia 45` is one unit of value per second.

use aztek_ops::{fail, ArgType, Args, CmdResult, Commands};
use serde_json::{json, Value};

use crate::anim::{self, f, query_flags, queried, Cmd, Key, Keys, Tangent, POST, PRE, WEIGHTED};
use crate::plug::{NodeId, PlugRef, PlugValue};
use crate::session::Session;

/// The flags every key command shares for saying which keys.
pub(crate) fn pick_flags(c: Cmd) -> Cmd {
    c.flag(f("attribute", "at", ArgType::Any, "Channel name(s).").multi(1))
        .flag(f("time", "t", ArgType::Any, "A frame or range \"10:20\"."))
        .flag(f("float", "f", ArgType::Any, "A range of driver values on driven key curves, as -t is for time."))
        .flag(f("index", "in", ArgType::Any, "Key index(es) on each curve, or a range \"0:2\"."))
        .flag(f("includeUpperBound", "iub", ArgType::Bool, "Whether a range's end counts (on by default)."))
        .flag(f("hierarchy", "hi", ArgType::String, "none, below, above or both.").choices(&["none", "below", "above", "both"]))
        .flag(f("controlPoints", "cp", ArgType::Bool, "Accepted for existing scripts: control points have no channels of their own here."))
        .flag(f("shape", "s", ArgType::Bool, "Include the channels of the objects' shapes."))
        .flag(f("animation", "an", ArgType::String, "objects (the default), keys or keysOrObjects: keys means the selected keys.").choices(&["objects", "keys", "keysOrObjects"]))
}

/// Which keys of a curve a command works on.
pub(crate) struct KeyPick {
    time: Option<(f64, f64)>,
    float: Option<(f64, f64)>,
    upper: bool,
    index: Option<Vec<usize>>,
    selected: Option<Vec<(NodeId, f64)>>,
}

impl KeyPick {
    pub(crate) fn new(s: &Session, a: &Args) -> CmdResult<KeyPick> {
        let index = match a.get("index") {
            Some(Value::Array(v)) => Some(v.iter().filter_map(Value::as_u64).map(|i| i as usize).collect()),
            Some(Value::Number(n)) => Some(vec![n.as_u64().unwrap_or(0) as usize]),
            Some(Value::String(x)) => match x.split_once(':') {
                Some((lo, hi)) => {
                    let (lo, hi): (usize, usize) = (lo.trim().parse().unwrap_or(0), hi.trim().parse().unwrap_or(usize::MAX - 1));
                    Some((lo..=hi.min(lo + 100_000)).collect())
                }
                None => Some(vec![x.trim().parse().unwrap_or(0)]),
            },
            _ => None,
        };
        let selected = if a.bool("selected") || a.string("animation", "") == "keys" {
            Some(s.key_selection.clone())
        } else if a.bool("lastSelected") {
            Some(s.key_selection.last().copied().into_iter().collect())
        } else {
            None
        };
        Ok(KeyPick {
            time: anim::range_flag(a, "time")?,
            float: anim::range_flag(a, "float")?,
            upper: a.get("includeUpperBound").and_then(Value::as_bool).unwrap_or(true),
            index,
            selected,
        })
    }

    fn in_span(&self, r: Option<(f64, f64)>, t: f64) -> bool {
        let Some((lo, hi)) = r else { return true };
        // A single frame always counts, whatever -iub says.
        let hi_ok = if self.upper || hi - lo < 1e-9 { t <= hi + 1e-6 } else { t < hi - 1e-6 };
        t >= lo - 1e-6 && hi_ok
    }

    pub(crate) fn hits(&self, curve: NodeId, i: usize, k: &Key) -> bool {
        self.in_span(self.time, k.t)
            && self.in_span(self.float, k.t)
            && self.index.as_ref().is_none_or(|ix| ix.contains(&i))
            && self.selected.as_ref().is_none_or(|sel| sel.iter().any(|(c, t)| *c == curve && (t - k.t).abs() < 1e-6))
    }

    pub(crate) fn range(&self) -> Option<(f64, f64)> {
        self.time.or(self.float)
    }

    pub(crate) fn time_range(&self) -> Option<(f64, f64)> {
        self.time
    }

    pub(crate) fn float_range(&self) -> Option<(f64, f64)> {
        self.float
    }
}

fn delete_curve(s: &mut Session, curve: NodeId, plug: PlugRef) -> CmdResult<()> {
    if crate::characters::is_clip_curve(&s.graph, curve) {
        let mut k = anim::keys_of(&s.graph, curve);
        k.keys.clear();
        anim::set_keys(&mut s.graph, curve, k)?;
        return Ok(());
    }
    let v = anim::plug_scalar(&mut s.graph, &plug);
    s.graph.delete_node(curve)?;
    // Left with nothing driving it, the channel keeps the value it had; in a layer the blend node carries on.
    if plug.node != curve && s.graph.source(&plug).is_none() && s.graph.source(&plug.whole()).is_none() {
        let _ = s.graph.set_value(plug, PlugValue::Float(v));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// setKeyframe

fn set_keyframe(s: &mut Session, a: &Args) -> CmdResult {
    let mut clip_curves: Vec<NodeId> = Vec::new();
    for name in aztek_ops::objects(s, a) {
        if let Ok(Some(id)) = s.graph.find(&name) {
            if crate::characters::is_clip_curve(&s.graph, id) && !clip_curves.contains(&id) {
                clip_curves.push(id);
            }
        }
    }
    let mut plugs = anim::targets(s, a, "setKeyframe")?;
    if a.positional.is_empty() && !a.has("attribute") && !a.bool("query") && !a.bool("edit") && a.string("hierarchy", "none") == "none" {
        let targets = crate::hik_rig::prepare_key(s);
        if !targets.is_empty() {
            plugs.retain(|p| crate::hik_rig::membership(&s.graph, p.node).is_none());
            plugs.extend(targets);
        }
    }
    // Keying a keying group's activator keys the group too.
    let mut nodes: Vec<NodeId> = Vec::new();
    for p in &plugs {
        if !nodes.contains(&p.node) {
            nodes.push(p.node);
        }
    }
    for p in crate::anim_misc::activated_plugs(&s.graph, &nodes) {
        if !plugs.contains(&p) {
            plugs.push(p);
        }
    }
    let times: Vec<f64> = match a.get("time") {
        Some(Value::Array(v)) => v.iter().filter_map(Value::as_f64).collect(),
        Some(v) => v.as_f64().into_iter().collect(),
        None => vec![anim::frame(&s.graph)],
    };
    let value = a.get("value").and_then(Value::as_f64);
    let (itt, ott) = (anim::tangent_flag(a, "inTangentType")?, anim::tangent_flag(a, "outTangentType")?);
    let respect = a.bool("respectKeyable");
    let insert = a.bool("insert");
    let minimize = a.bool("minimizeRotation");
    let no_resolve = a.bool("noResolve");
    let layer = match a.get("animLayer").and_then(Value::as_str) {
        Some(n) => match s.graph.find(n)? {
            Some(id) if crate::anim_layers::is_layer(&s.graph, id) => Some(id),
            _ => fail!("setKeyframe: no animation layer named {n}"),
        },
        None => None,
    };
    let breakdown = a.get("breakdown").and_then(Value::as_bool);
    // -q -bd: whether the channels' keys at the time are breakdowns; -e -bd makes them so, or not, setting no keys.
    if a.bool("query") || a.bool("edit") {
        let mut out = Vec::new();
        for p in &plugs {
            let Some(c) = anim::curve_of(&s.graph, p) else { continue };
            let mut k = anim::keys_of(&s.graph, c);
            let mut changed = false;
            for &t in &times {
                if let Some(e) = k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6) {
                    if a.bool("query") {
                        out.push(json!(e.breakdown));
                    } else if let Some(b) = breakdown {
                        e.breakdown = b;
                        changed = true;
                        out.push(json!(b));
                    }
                }
            }
            if changed {
                anim::set_keys(&mut s.graph, c, k)?;
            }
        }
        for c in &clip_curves {
            let mut k = anim::keys_of(&s.graph, *c);
            let mut changed = false;
            for &t in &times {
                if let Some(e) = k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6) {
                    if a.bool("query") {
                        out.push(json!(e.breakdown));
                    } else if let Some(b) = breakdown {
                        e.breakdown = b;
                        changed = true;
                        out.push(json!(b));
                    }
                }
            }
            if changed {
                anim::set_keys(&mut s.graph, *c, k)?;
            }
        }
        return Ok(if a.bool("query") { Value::Array(out) } else { json!(out.len()) });
    }
    let animated = a.bool("animated");
    let insert_blend = a.get("insertBlend").and_then(Value::as_bool);
    let adjust = a.get("adjustTangent").and_then(Value::as_bool).unwrap_or(true);
    let locked_weights = a.bool("useCurrentLockedWeights");
    let clip = a.get("clip").and_then(Value::as_str).map(str::to_string);
    let opt_on = |s: &Session, n: &str| s.option_vars.get(n).is_some_and(|v| v.as_f64().is_some_and(|x| x != 0.0) || v.as_bool() == Some(true));
    let preserve = a.get("preserveCurveShape").and_then(Value::as_bool).unwrap_or_else(|| opt_on(s, "keySetPreserveCurveShape"));
    let mut n = 0;
    for c in &clip_curves {
        let curve = *c;
        if anim::curve_locked(&s.graph, curve) {
            continue;
        }
        let unit = aztek_ops::units::factor(anim::curve_unit(&s.graph, curve));
        let mut k = anim::keys_of(&s.graph, curve);
        for &t in &times {
            let shape_insert = insert
                || (preserve
                    && value.is_none()
                    && k.keys.len() >= 2
                    && !k.keys.iter().any(|e| (e.t - t).abs() < 1e-6)
                    && t > k.keys[0].t
                    && t < k.keys[k.keys.len() - 1].t);
            if shape_insert && !k.keys.is_empty() {
                let before = k.clone();
                if k.insert(t) {
                    if !adjust {
                        for e in k.keys.iter_mut() {
                            if let Some(b) = before.keys.iter().find(|b| (b.t - e.t).abs() < 1e-9) {
                                *e = *b;
                            }
                        }
                    }
                    if let (Some(b), Some(e)) = (breakdown, k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6)) {
                        e.breakdown = b;
                    }
                    anim::set_keys(&mut s.graph, curve, k.clone())?;
                    n += 1;
                }
                continue;
            }
            let v = value.map(|x| if aztek_ops::units::user_call() { x * unit } else { x });
            if let Some(e) = k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6) {
                if let Some(v) = v {
                    e.v = v;
                }
                if let Some(x) = itt {
                    e.itt = x;
                }
                if let Some(x) = ott {
                    e.ott = x;
                }
                if let Some(b) = breakdown {
                    e.breakdown = b;
                }
            } else {
                let r = anim::range();
                let v = v.unwrap_or_else(|| {
                    if k.keys.is_empty() {
                        if let Some(p) = crate::characters::clip_curve_plug(&s.graph, curve) {
                            return anim::plug_scalar(&mut s.graph, &p);
                        }
                    }
                    k.eval(t, anim::Infinity::Constant, anim::Infinity::Constant)
                });
                let mut key = anim::Key::new(t, v, itt.unwrap_or(r.default_in), ott.unwrap_or(r.default_out));
                if let Some(b) = breakdown {
                    key.breakdown = b;
                }
                k.keys.push(key);
                k.sort();
            }
            anim::set_keys(&mut s.graph, curve, k.clone())?;
            n += 1;
        }
    }
    let mut solved: std::collections::HashMap<(NodeId, i32, u64), glam::DVec3> = Default::default();
    for p in plugs {
        if respect && !anim::is_keyable(&s.graph, &p) {
            continue;
        }
        // -animated: only channels that already have keys.
        if animated && anim::curve_of(&s.graph, &p).is_none() {
            continue;
        }
        // -insertBlend: a channel something else drives gets a pairBlend for its keys.
        if insert_blend == Some(true) && anim::curve_of(&s.graph, &p).is_none() {
            anim::insert_pair_blend(&mut s.graph, &p)?;
        }
        for &t in &times {
            // -clip: the key goes into that clip of the channel's character, when it is in one.
            if let Some(cn) = &clip {
                let v = value.map(|x| if aztek_ops::units::user_call() { aztek_ops::units::to_stored(s.graph.attr(&p).unit, x) } else { x });
                let r = anim::range();
                if crate::characters::key_in_clip(&mut s.graph, &p, cn, t, v, itt.unwrap_or(r.default_in), ott.unwrap_or(r.default_out))? {
                    n += 1;
                    continue;
                }
            }
            // A key added between keys with its current value keeps the curve's shape when asked to.
            let shape_insert = insert
                || (preserve
                    && value.is_none()
                    && anim::curve_of(&s.graph, &p).is_some_and(|c| {
                        let k = anim::keys_of(&s.graph, c);
                        k.keys.len() >= 2 && !k.keys.iter().any(|e| (e.t - t).abs() < 1e-6) && t > k.keys[0].t && t < k.keys[k.keys.len() - 1].t
                    }));
            if shape_insert {
                // Keeps the curve as it is; a channel with no curve has nothing to insert into.
                if let Some(c) = anim::curve_of(&s.graph, &p) {
                    let mut k = anim::keys_of(&s.graph, c);
                    let before = k.clone();
                    if k.insert(t) {
                        if !adjust {
                            // -adt off: the keys either side keep their tangents.
                            for e in k.keys.iter_mut() {
                                if let Some(b) = before.keys.iter().find(|b| (b.t - e.t).abs() < 1e-9) {
                                    *e = *b;
                                }
                            }
                        }
                        if let (Some(b), Some(e)) = (breakdown, k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6)) {
                            e.breakdown = b;
                        }
                        anim::set_keys(&mut s.graph, c, k)?;
                        n += 1;
                    }
                }
                continue;
            }
            // A script's value is in the current unit of what it keys.
            let mut v = value.map(|x| if aztek_ops::units::user_call() { aztek_ops::units::to_stored(s.graph.attr(&p).unit, x) } else { x });
            if minimize && anim::curve_type_for(&s.graph, &p) == "animCurveTA" {
                // The turn nearest the previous key's, so the curve doesn't spin round the long way.
                let now = match v {
                    Some(x) => x,
                    None => anim::plug_scalar(&mut s.graph, &p),
                };
                if let Some(c) = anim::curve_of(&s.graph, &p) {
                    let k = anim::keys_of(&s.graph, c);
                    let before = k.keys.iter().rev().find(|e| e.t < t - 1e-6).or(k.keys.first());
                    if let Some(prev) = before {
                        v = Some(now + std::f64::consts::TAU * ((prev.v - now) / std::f64::consts::TAU).round());
                    }
                }
            }
            // An identity key nullifies the layer, and only means anything on a layered channel.
            let identity = if a.bool("identity") { crate::anim_layers::identity_value(&s.graph, &p, layer, t) } else { None };
            let (v, no_resolve) = match identity {
                Some(x) => (Some(x), true),
                None => (v, no_resolve),
            };
            // A layered rotate keyed as it stands is solved once for all its axes.
            let (v, no_resolve) = if v.is_none() && !no_resolve && p.component >= 0 && g_is_rotate(&s.graph, &p) {
                let key = (p.node, p.attr, t.to_bits());
                if !solved.contains_key(&key) {
                    if let Some(x) = crate::anim_layers::solve_rotate_key(&mut s.graph, &p, t, layer, None) {
                        solved.insert(key, x);
                    }
                }
                match solved.get(&key) {
                    Some(x) => (Some(x[p.component as usize]), true),
                    None => (v, no_resolve),
                }
            } else {
                (v, no_resolve)
            };
            // The key being keyed over, if any: its weights stay only with -lw.
            let over = anim::curve_of(&s.graph, &p).and_then(|c| anim::keys_of(&s.graph, c).keys.iter().find(|e| (e.t - t).abs() < 1e-6).copied());
            // A held (changed but unkeyed) value is what gets keyed at the current frame.
            if anim::key_plug_in(&mut s.graph, &p, t, v, itt, ott, layer, no_resolve)? {
                if let (Some(old), Some(c)) = (over, anim::curve_of(&s.graph, &p)) {
                    let mut k = anim::keys_of(&s.graph, c);
                    if k.weighted {
                        if let Some(e) = k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6) {
                            let fresh = anim::Key::new(t, 0.0, e.itt, e.ott);
                            let (iw, ow) = if locked_weights && old.weight_lock { (old.in_weight, old.out_weight) } else { (fresh.in_weight, fresh.out_weight) };
                            e.in_weight = iw;
                            e.out_weight = ow;
                        }
                        anim::set_keys(&mut s.graph, c, k)?;
                    }
                }
                if let Some(bd) = breakdown {
                    if let Some(c) = anim::curve_of(&s.graph, &p) {
                        let mut k = anim::keys_of(&s.graph, c);
                        if let Some(e) = k.keys.iter_mut().find(|e| (e.t - t).abs() < 1e-6) {
                            e.breakdown = bd;
                        }
                        anim::set_keys(&mut s.graph, c, k)?;
                    }
                }
                n += 1;
            }
        }
    }
    Ok(json!(n))
}

// ---------------------------------------------------------------------------------------------------------------------
// keyframe

fn bool_value(v: &Value) -> Option<bool> {
    v.as_bool().or(v.as_i64().map(|i| i != 0))
}

/// Moves picked keys in time as -option says: over (the default) may pass other keys and replaces any it lands on,
/// move stops short of them, insert moves the keys beyond along too, segmentOver takes the picked keys as one block and
/// moves what it passes to the other side.
fn retime(keys: &mut Vec<Key>, picked: &[usize], new_t: impl Fn(f64) -> f64, option: &str) {
    if picked.is_empty() {
        return;
    }
    let (first, last) = (picked[0], picked[picked.len() - 1]);
    let is_picked = |i: usize| picked.contains(&i);
    match option {
        "move" => {
            let before = (0..first).rev().find(|&i| !is_picked(i)).map(|i| keys[i].t);
            let after = (last + 1..keys.len()).find(|&i| !is_picked(i)).map(|i| keys[i].t);
            for &i in picked {
                let t = new_t(keys[i].t);
                let lo = before.map(|b| b + 1.0).unwrap_or(f64::NEG_INFINITY);
                let hi = after.map(|b| b - 1.0).unwrap_or(f64::INFINITY);
                keys[i].t = if lo <= hi { t.clamp(lo, hi) } else { keys[i].t };
            }
        }
        "insert" => {
            let d = new_t(keys[first].t) - keys[first].t;
            for i in 0..keys.len() {
                if (d >= 0.0 && i >= first) || (d < 0.0 && i <= last) {
                    keys[i].t += d;
                }
            }
        }
        "segmentOver" => {
            let (lo0, hi0) = (keys[first].t, keys[last].t);
            let d = new_t(lo0) - lo0;
            let (lo, hi) = (lo0 + d, hi0 + d);
            let span = hi0 - lo0 + 1.0;
            for i in 0..keys.len() {
                if is_picked(i) {
                    keys[i].t += d;
                } else if keys[i].t >= lo - 1e-6 && keys[i].t <= hi + 1e-6 {
                    keys[i].t += if d >= 0.0 { -span } else { span };
                }
            }
        }
        _ => {
            for &i in picked {
                keys[i].t = new_t(keys[i].t);
            }
        }
    }
    // Moved keys replace what they landed on.
    let moved: Vec<f64> = picked.iter().map(|&i| keys[i].t).collect();
    let mut i = 0;
    keys.retain(|k| {
        let keep = is_picked(i) || !moved.iter().any(|t| (t - k.t).abs() < 1e-6);
        i += 1;
        keep
    });
    keys.sort_by(|a, b| a.t.total_cmp(&b.t));
}

fn keyframe(s: &mut Session, a: &Args) -> CmdResult {
    let curves = anim::target_curves(s, a, "keyframe")?;
    let pick = KeyPick::new(s, a)?;
    if a.bool("query") {
        return keyframe_query(s, a, &curves, &pick);
    }
    let rel = a.bool("relative");
    let tc = a.get("timeChange").and_then(Value::as_f64).or(a.get("floatChange").and_then(Value::as_f64));
    let vc = a.get("valueChange").and_then(Value::as_f64);
    let bd = a.get("breakdown").and_then(bool_value);
    let tick = a.get("tickDrawSpecial").and_then(bool_value);
    let index_to = a.get("indexValue").and_then(Value::as_u64).map(|i| i as usize);
    let option = a.string("option", "over");
    let adjust = a.get("adjustBreakdown").and_then(bool_value).unwrap_or(true);
    let clip = match a.get("clipTime") {
        Some(Value::Array(v)) if v.len() == 3 => Some((v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0), v[2].as_f64().unwrap_or(1.0))),
        Some(v) => fail!("keyframe: -clipTime takes an offset, a pivot and a scale, not {v}"),
        None => None,
    };
    let mut n = 0;
    for (_, c) in &curves {
        if anim::curve_locked(&s.graph, *c) {
            continue;
        }
        let vu = aztek_ops::units::factor(anim::curve_unit(&s.graph, *c));
        let mut k = anim::keys_of(&s.graph, *c);
        let before = k.keys.clone();
        let picked: Vec<usize> = k.keys.iter().enumerate().filter(|(i, x)| pick.hits(*c, *i, x)).map(|(i, _)| i).collect();
        for &i in &picked {
            let key = &mut k.keys[i];
            if let Some(b) = bd {
                key.breakdown = b;
            }
            if let Some(b) = tick {
                key.tick = b;
            }
            if let Some(v) = vc {
                let v = if aztek_ops::units::user_call() { v * vu } else { v };
                key.v = if rel { key.v + v } else { v };
            }
        }
        n += picked.len();
        let target = index_to.and_then(|i| before.get(i).map(|x| x.t));
        if tc.is_some() || target.is_some() || clip.is_some() {
            let base = tc.or(target);
            // -clipTime offset pivot scale: where the keys end up, scaled about the pivot and then offset.
            let place = |t: f64| -> f64 {
                let t = match base {
                    Some(change) if rel => t + change,
                    Some(change) => change,
                    None => t,
                };
                match clip {
                    Some((off, piv, sc)) => piv + (t - piv) * sc + off,
                    None => t,
                }
            };
            if adjust && picked.len() < k.keys.len() {
                // Breakdowns between moved keys stretch with them.
                let mut moved = k.keys.clone();
                for &i in &picked {
                    moved[i].t = place(moved[i].t);
                }
                crate::anim_edit::retime_breakdowns(&before, &mut moved);
                let carried: Vec<usize> = (0..moved.len()).filter(|i| !picked.contains(i) && (moved[*i].t - k.keys[*i].t).abs() > 1e-9).collect();
                for i in carried {
                    k.keys[i].t = moved[i].t;
                }
            }
            retime(&mut k.keys, &picked, place, &option);
            let moved_from: Vec<f64> = picked.iter().map(|&i| before[i].t).collect();
            for sel in s.key_selection.iter_mut().filter(|x| x.0 == *c) {
                if moved_from.iter().any(|t| (t - sel.1).abs() < 1e-6) {
                    sel.1 = place(sel.1);
                }
            }
        }
        anim::set_keys(&mut s.graph, *c, k)?;
    }
    Ok(json!(n))
}

fn keyframe_query(s: &mut Session, a: &Args, curves: &[(PlugRef, NodeId)], pick: &KeyPick) -> CmdResult {
    let g = &s.graph;
    if queried(a, &["name"]) {
        // -sl -n: the curves with selected keys; otherwise every curve asked about.
        let names: Vec<String> = curves
            .iter()
            .filter(|(_, c)| pick.selected.is_none() || anim::keys_of(g, *c).keys.iter().enumerate().any(|(i, k)| pick.hits(*c, i, k)))
            .map(|(_, c)| g.path(*c))
            .collect();
        return Ok(json!(names));
    }
    if queried(a, &["eval"]) {
        let at = pick.range().map(|r| r.0).filter(|t| t.is_finite()).unwrap_or_else(|| anim::frame(g));
        let v: Vec<Value> = curves
            .iter()
            .map(|(_, c)| {
                let d = g.node(*c).map(|n| (n.data().int(PRE), n.data().int(POST))).unwrap_or((0, 0));
                json!(anim::keys_of(g, *c).eval(at, anim::infinity(d.0), anim::infinity(d.1)))
            })
            .collect();
        return Ok(Value::Array(v));
    }
    let mut count = 0;
    let (mut times, mut values, mut both, mut indices, mut breakdowns, mut ticks) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (_, c) in curves {
        for (i, k) in anim::keys_of(g, *c).keys.iter().enumerate() {
            if !pick.hits(*c, i, k) {
                continue;
            }
            count += 1;
            times.push(json!(k.t));
            let shown = if aztek_ops::units::user_call() { aztek_ops::units::to_user(anim::curve_unit(&s.graph, *c), k.v) } else { k.v };
            values.push(json!(shown));
            both.push(json!(k.t));
            both.push(json!(shown));
            indices.push(json!(i));
            ticks.push(json!(k.tick));
            if k.breakdown {
                breakdowns.push(json!(k.t));
            }
        }
    }
    Ok(if queried(a, &["keyframeCount"]) {
        json!(count)
    } else if queried(a, &["breakdown"]) {
        Value::Array(breakdowns)
    } else if queried(a, &["tickDrawSpecial"]) {
        Value::Array(ticks)
    } else if queried(a, &["indexValue"]) {
        Value::Array(indices)
    } else if queried(a, &["valueChange"]) && queried(a, &["timeChange"]) {
        Value::Array(both)
    } else if queried(a, &["valueChange"]) {
        Value::Array(values)
    } else {
        Value::Array(times)
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// cutKey

fn cut_key(s: &mut Session, a: &Args) -> CmdResult {
    let curves = anim::target_curves(s, a, "cutKey")?;
    let pick = KeyPick::new(s, a)?;
    let option = a.string("option", "keys");
    if !a.bool("clear") {
        // The reference's cut leaves what it took on the clipboard.
        let mut clip = crate::anim_edit::KeyClipboard::default();
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for (p, c) in &curves {
            if anim::curve_locked(&s.graph, *c) {
                continue;
            }
            let keys: Vec<Key> = anim::keys_of(&s.graph, *c).keys.iter().enumerate().filter(|(i, k)| pick.hits(*c, *i, k)).map(|(_, k)| *k).collect();
            if keys.is_empty() {
                continue;
            }
            for k in &keys {
                lo = lo.min(k.t);
                hi = hi.max(k.t);
            }
            let g = &s.graph;
            let (pre, post) = g.node(*c).map(|n| (n.data().int(PRE), n.data().int(POST))).unwrap_or((0, 0));
            clip.entries.push(crate::anim_edit::ClipEntry { curve: g.path(*c), node: crate::anim_edit::short_name(g, p.node), attr: anim::channel_name(g, p), keys, pre, post, rot_interp: g.node(*c).map(|x| x.data().int(anim::ROT_INTERP)).unwrap_or(0) });
        }
        if !clip.entries.is_empty() {
            clip.start = lo;
            clip.end = hi;
            s.key_clipboard = clip;
        }
    }
    let mut n = 0;
    let mut cut_curves: Vec<NodeId> = Vec::new();
    for (p, c) in curves {
        if anim::curve_locked(&s.graph, c) {
            continue;
        }
        let mut k = anim::keys_of(&s.graph, c);
        // Removing keys of a curve whose range is given: the range's ends, whether or not there are keys on them.
        let (lo, hi) = pick.range().filter(|r| r.0.is_finite() && r.1.is_finite()).unwrap_or_else(|| {
            let t: Vec<f64> = k.keys.iter().enumerate().filter(|(i, x)| pick.hits(c, *i, x)).map(|(_, x)| x.t).collect();
            (t.first().copied().unwrap_or(0.0), t.last().copied().unwrap_or(0.0))
        });
        if option == "curve" {
            // The rest of the curve keeps its shape: keys hold it at the ends of the range.
            k.insert(lo);
            k.insert(hi);
        }
        let before = k.keys.len();
        let keep_ends = option == "curve";
        let mut i = 0;
        k.keys.retain(|x| {
            let hit = pick.hits(c, i, x) || (pick.range().is_some() && keep_ends && x.t > lo && x.t < hi);
            let end = keep_ends && ((x.t - lo).abs() < 1e-6 || (x.t - hi).abs() < 1e-6);
            i += 1;
            !hit || end
        });
        n += before.saturating_sub(k.keys.len());
        if k.keys.len() < before {
            cut_curves.push(c);
        }
        // Collapsing closes the gap the range leaves.
        let span = hi - lo;
        match option.as_str() {
            "curveCollapse" | "areaCollapse" => k.keys.iter_mut().filter(|x| x.t > hi).for_each(|x| x.t -= span),
            "curveConnect" => {
                let v_lo = anim::keys_of(&s.graph, c).eval_inside(lo, k.weighted);
                let v_hi = anim::keys_of(&s.graph, c).eval_inside(hi, k.weighted);
                k.keys.iter_mut().filter(|x| x.t > hi).for_each(|x| {
                    x.t -= span;
                    x.v += v_lo - v_hi;
                });
            }
            _ => {}
        }
        if k.keys.is_empty() {
            delete_curve(s, c, p)?;
        } else {
            anim::set_keys(&mut s.graph, c, k)?;
        }
    }
    s.key_selection.retain(|(c, _)| s.graph.node(*c).is_some());
    // -selectKey: the keys left on the curves that lost some become the key selection.
    if a.bool("selectKey") {
        let mut sel = Vec::new();
        for c in cut_curves.into_iter().filter(|&c| s.graph.node(c).is_some()) {
            sel.extend(anim::keys_of(&s.graph, c).keys.iter().map(|k| (c, k.t)));
        }
        s.key_selection = sel;
    }
    Ok(json!(n))
}

// ---------------------------------------------------------------------------------------------------------------------
// keyTangent

/// A key's tangent while being edited: direction as a slope per frame, and length.
#[derive(Clone, Copy)]
struct Tan {
    slope: f64,
    weight: f64,
}

fn tan_of(k: &Keys, i: usize, out: bool) -> Tan {
    let (si, so) = k.slopes(i);
    let (x, y) = k.tangent_xy(i, out);
    Tan { slope: if out { so } else { si }, weight: if k.weighted { x.hypot(y) } else { 1.0 } }
}

/// The angle of a slope per frame: the reference measures in value per second, values as people read them, so a turn
/// of 45 degrees over a second is a tangent of 45 degrees whatever is stored.
fn angle_of(slope: f64, value_unit: f64) -> f64 {
    (slope / value_unit * anim::fps()).atan().to_degrees()
}

fn slope_of_angle(deg: f64, value_unit: f64) -> f64 {
    deg.to_radians().tan() / anim::fps() * value_unit
}

fn slope_of_xy(x: f64, y: f64) -> f64 {
    y / (x * anim::fps()).max(1e-12)
}

/// The stored mixed-unit norm for a user-space length at this slope, in the current value unit.
fn user_dir(slope: f64, vu: f64, user: bool) -> f64 {
    if user {
        let a = (slope / vu * anim::fps()).atan();
        (a.cos().powi(2) + (vu * a.sin()).powi(2)).sqrt()
    } else {
        1.0
    }
}

/// A weighted handle's length as people see it: seconds and current value units.
fn user_length(k: &Keys, i: usize, out: bool, vu: f64, user: bool) -> f64 {
    if !k.weighted {
        return 0.0;
    }
    let (x, y) = k.tangent_vector(i, out);
    if user { x.hypot(y / vu) } else { x.hypot(y) }
}

/// Writes one side's edits (angle, then x and y, then weight), absolute or relative.
fn edited(t: Tan, k: &Keys, i: usize, out: bool, flags: [Option<f64>; 4], rel: bool, vu: f64) -> Tan {
    let [angle, x, y, weight] = flags;
    let mut t = t;
    let user = aztek_ops::units::user_call();
    // The old user-visible length (seconds, current value units), kept by Lock Tangent Length as the angle turns.
    let old_user_len = user_length(k, i, out, vu, user);
    if let Some(d) = angle {
        t.slope = slope_of_angle(if rel { angle_of(t.slope, vu) + d } else { d }, vu);
    }
    if x.is_some() || y.is_some() {
        let (cx, cy) = k.tangent_vector(i, out);
        let nx = x.map(|v| if rel { cx + v } else { v }).unwrap_or(cx);
        let ny = y.map(|v| if rel { cy + v } else { v }).unwrap_or(cy);
        t.slope = slope_of_xy(nx, ny);
        if k.weighted && !k.keys[i].weight_lock {
            t.weight = nx.hypot(ny);
        }
    }
    if let Some(w) = weight {
        // Weight is the length of the user-visible (seconds, value) tangent vector. Convert a user length to the stored
        // mixed-unit norm for the current direction, and back for relative edits.
        let dir = if k.weighted { user_dir(t.slope, vu, user) } else { 1.0 };
        t.weight = if rel { (t.weight / dir + w).max(0.0) * dir } else { w.max(0.0) * dir };
    } else if k.weighted && k.keys[i].weight_lock && (angle.is_some() || x.is_some() || y.is_some()) {
        // Lock Tangent Length preserves the user-space length for the new direction in the current value unit.
        t.weight = old_user_len * user_dir(t.slope, vu, user);
    }
    t
}

fn key_tangent(s: &mut Session, a: &Args) -> CmdResult {
    // The plug-in tangent types loaded: plug-ins here add none, so the list is empty.
    if a.bool("query") && queried(a, &["pluginTangentTypes"]) {
        return Ok(json!(Vec::<String>::new()));
    }
    let (itt, ott) = (anim::tangent_flag(a, "inTangentType")?, anim::tangent_flag(a, "outTangentType")?);
    if a.bool("global") {
        return key_tangent_global(a, itt, ott);
    }
    let curves = anim::target_curves(s, a, "keyTangent")?;
    let pick = KeyPick::new(s, a)?;
    if a.bool("query") {
        return key_tangent_query(s, a, &curves, &pick);
    }
    let rel = a.bool("relative");
    let fl = |n: &str| a.get(n).and_then(Value::as_f64);
    let in_raw = [fl("inAngle"), fl("ix"), fl("iy"), fl("inWeight")];
    let out_raw = [fl("outAngle"), fl("ox"), fl("oy"), fl("outWeight")];
    let weight_lock = a.get("weightLock").and_then(bool_value);
    let lock = a.get("lock").and_then(bool_value);
    let unify = a.bool("unify");
    let weighted = a.get("weightedTangents").and_then(bool_value);
    let mut n = 0;
    for (_, c) in &curves {
        if anim::curve_locked(&s.graph, *c) {
            continue;
        }
        let vu = aztek_ops::units::factor(anim::curve_unit(&s.graph, *c));
        // Tangent x/y values arrive in the current units from scripts and the interface.
        let scale_y = |v: Option<f64>| v.map(|x| if aztek_ops::units::user_call() { x * vu } else { x });
        let in_flags = [in_raw[0], in_raw[1], scale_y(in_raw[2]), in_raw[3]];
        let out_flags = [out_raw[0], out_raw[1], scale_y(out_raw[2]), out_raw[3]];
        let mut k = anim::keys_of(&s.graph, *c);
        if let Some(w) = weighted {
            if w != k.weighted {
                set_curve_weighted(&mut k, w);
                s.graph.set_value(PlugRef::new(*c, WEIGHTED as i32), PlugValue::Bool(w))?;
            }
        }
        for i in 0..k.keys.len() {
            if !pick.hits(*c, i, &k.keys[i]) {
                continue;
            }
            n += 1;
            if let Some(t) = itt {
                if t == Tangent::Fixed {
                    let tan = tan_of(&k, i, false);
                    k.keys[i].in_slope = tan.slope;
                    k.keys[i].in_weight = tan.weight;
                }
                k.keys[i].itt = t;
            }
            if let Some(t) = ott {
                if t == Tangent::Fixed {
                    let tan = tan_of(&k, i, true);
                    k.keys[i].out_slope = tan.slope;
                    k.keys[i].out_weight = tan.weight;
                }
                k.keys[i].ott = t;
            }
            if let Some(b) = weight_lock {
                k.keys[i].weight_lock = b;
            }
            if let Some(b) = lock {
                k.keys[i].tan_lock = b;
            }
            let edit_in = in_flags.iter().any(Option::is_some);
            let edit_out = out_flags.iter().any(Option::is_some);
            if edit_in || edit_out {
                let (ti, to) = (tan_of(&k, i, false), tan_of(&k, i, true));
                let user = aztek_ops::units::user_call();
                // Sides not named keep their own user-space length even when the locked direction turns them.
                let (old_in_len, old_out_len) = (
                    user_length(&k, i, false, vu, user),
                    user_length(&k, i, true, vu, user),
                );
                let new_in = edited(ti, &k, i, false, in_flags, rel, vu);
                let new_out = edited(to, &k, i, true, out_flags, rel, vu);
                let locked = k.keys[i].tan_lock;
                let key_length_lock = k.keys[i].weight_lock;
                // Locked tangents turn together; only the side named changes length.
                let (slope_in, slope_out) = match (edit_in, edit_out, locked) {
                    (true, false, true) => (new_in.slope, new_in.slope),
                    (false, true, true) => (new_out.slope, new_out.slope),
                    _ => (new_in.slope, new_out.slope),
                };
                let mut in_weight = new_in.weight;
                let mut out_weight = new_out.weight;
                if locked && key_length_lock {
                    if !edit_in {
                        in_weight = old_in_len * user_dir(slope_in, vu, user);
                    }
                    if !edit_out {
                        out_weight = old_out_len * user_dir(slope_out, vu, user);
                    }
                }
                let key = &mut k.keys[i];
                if edit_in || locked {
                    key.itt = Tangent::Fixed;
                    key.in_slope = slope_in;
                    key.in_weight = in_weight;
                }
                if edit_out || locked {
                    key.ott = Tangent::Fixed;
                    key.out_slope = slope_out;
                    key.out_weight = out_weight;
                }
            }
            if unify {
                let (ti, to) = (tan_of(&k, i, false), tan_of(&k, i, true));
                let mid = slope_of_angle(0.5 * (angle_of(ti.slope, vu) + angle_of(to.slope, vu)), vu);
                let key = &mut k.keys[i];
                key.itt = Tangent::Fixed;
                key.ott = Tangent::Fixed;
                key.in_slope = mid;
                key.out_slope = mid;
                key.in_weight = ti.weight;
                key.out_weight = to.weight;
                key.tan_lock = true;
            }
        }
        anim::set_keys(&mut s.graph, *c, k)?;
    }
    Ok(json!(n))
}

/// Turns a curve weighted or back. Fixed tangents take a length reaching the next key, so the shape stays.
fn set_curve_weighted(k: &mut Keys, on: bool) {
    if on {
        let f = anim::fps();
        for i in 0..k.keys.len() {
            let (si, so) = k.slopes(i);
            let reach = |o: Option<&Key>, t: f64| o.map(|o| (o.t - t).abs()).unwrap_or(f);
            let t = k.keys[i].t;
            let prev = i.checked_sub(1).map(|j| k.keys[j]);
            let next = k.keys.get(i + 1).copied();
            let (di, do_) = (reach(prev.as_ref().or(next.as_ref()), t), reach(next.as_ref().or(prev.as_ref()), t));
            let key = &mut k.keys[i];
            if key.itt == Tangent::Fixed {
                key.in_weight = (di / f).hypot(si * di);
            }
            if key.ott == Tangent::Fixed {
                key.out_weight = (do_ / f).hypot(so * do_);
            }
        }
    }
    k.weighted = on;
}

fn key_tangent_global(a: &Args, itt: Option<Tangent>, ott: Option<Tangent>) -> CmdResult {
    if a.bool("query") {
        let r = anim::range();
        if queried(a, &["weightedTangents"]) {
            return Ok(json!(r.default_weighted));
        }
        return Ok(json!(if queried(a, &["outTangentType"]) { r.default_out.name() } else { r.default_in.name() }));
    }
    let weighted = a.get("weightedTangents").and_then(bool_value);
    anim::set_range(|r| {
        if let Some(t) = itt {
            r.default_in = t;
        }
        if let Some(t) = ott {
            r.default_out = t;
        }
        if let Some(w) = weighted {
            r.default_weighted = w;
        }
    });
    Ok(Value::Null)
}

const TANGENT_QUERIES: &[&str] = &["inAngle", "outAngle", "inWeight", "outWeight", "ix", "iy", "ox", "oy", "inTangentType", "outTangentType", "lock", "weightLock"];

fn key_tangent_query(s: &Session, a: &Args, curves: &[(PlugRef, NodeId)], pick: &KeyPick) -> CmdResult {
    let g = &s.graph;
    if queried(a, &["weightedTangents"]) {
        return Ok(Value::Array(curves.iter().map(|(_, c)| json!(anim::keys_of(g, *c).weighted)).collect()));
    }
    // Asked flags in the order asked; each key answers all of them in turn.
    let mut asked: Vec<String> = a.get("queried").and_then(Value::as_array).map(|v| v.iter().filter_map(|x| x.as_str().map(str::to_string)).filter(|x| TANGENT_QUERIES.contains(&x.as_str())).collect()).unwrap_or_default();
    for q in TANGENT_QUERIES {
        if !asked.iter().any(|x| x == q) && a.get(q).is_some_and(|v| v == &Value::Bool(true)) {
            asked.push(q.to_string());
        }
    }
    if asked.is_empty() {
        asked.push("inTangentType".into());
    }
    let mut out = Vec::new();
    let user = aztek_ops::units::user_call();
    for (_, c) in curves {
        let vu = aztek_ops::units::factor(anim::curve_unit(&s.graph, *c));
        let k = anim::keys_of(g, *c);
        for (i, key) in k.keys.iter().enumerate() {
            if !pick.hits(*c, i, key) {
                continue;
            }
            let (si, so) = k.slopes(i);
            let (ix, iy) = k.tangent_vector(i, false);
            let (ox, oy) = k.tangent_vector(i, true);
            // In the current units a weighted vector's y is a value, and an unweighted unit vector is at the user angle.
            let (uix, uiy, uox, uoy) = if !user {
                (ix, iy, ox, oy)
            } else if k.weighted {
                (ix, iy / vu, ox, oy / vu)
            } else {
                let (ai, ao) = (angle_of(si, vu).to_radians(), angle_of(so, vu).to_radians());
                (ai.cos(), ai.sin(), ao.cos(), ao.sin())
            };
            for q in &asked {
                out.push(match q.as_str() {
                    "inAngle" => json!(angle_of(si, vu)),
                    "outAngle" => json!(angle_of(so, vu)),
                    "inWeight" => json!(uix.hypot(uiy)),
                    "outWeight" => json!(uox.hypot(uoy)),
                    "ix" => json!(uix),
                    "iy" => json!(uiy),
                    "ox" => json!(uox),
                    "oy" => json!(uoy),
                    "outTangentType" => json!(key.ott.name()),
                    "lock" => json!(key.tan_lock),
                    "weightLock" => json!(key.weight_lock),
                    _ => json!(key.itt.name()),
                });
            }
        }
    }
    Ok(Value::Array(out))
}

// ---------------------------------------------------------------------------------------------------------------------

pub fn register(c: &mut Commands<Session>) {
    c.register(
        Cmd::new(
            "setKeyframe",
            "Key channels at the current frame (or -t). Objects key all their keyable channels unless -at names some. -i inserts a \
             key that keeps the curve's shape. -al names the animation layer. Returns the number of keys set.",
            set_keyframe,
        )
        .positional("objects or object.attribute plugs (the selection when none)")
        .flag(f("attribute", "at", ArgType::Any, "Channel name(s) to key: tx, rotateY...").multi(1))
        .flag(f("time", "t", ArgType::Any, "Frame(s) to key at.").multi(1))
        .flag(f("float", "f", ArgType::Any, "Accepted for existing scripts: driven keys are set with setDrivenKeyframe."))
        .flag(f("value", "v", ArgType::Float, "Value to key instead of the current one."))
        .flag(f("inTangentType", "itt", ArgType::String, "Tangent into the key.").choices(Tangent::NAMES))
        .flag(f("outTangentType", "ott", ArgType::String, "Tangent out of the key.").choices(Tangent::NAMES))
        .flag(f("breakdown", "bd", ArgType::Bool, "The key is a breakdown: it keeps its place between the keys around it."))
        .flag(f("insert", "i", ArgType::Bool, "Insert a key on the curve, keeping its shape. The tangents around it become fixed."))
        .flag(f("hierarchy", "hi", ArgType::String, "none, below, above or both.").choices(&["none", "below", "above", "both"]))
        .flag(f("minimizeRotation", "mr", ArgType::Bool, "Key rotations as the turn nearest the previous key."))
        .flag(f("noResolve", "nr", ArgType::Bool, "With -v: put the value straight on the layer's curve."))
        .flag(f("respectKeyable", "rk", ArgType::Bool, "Skip channels that aren't keyable."))
        .flag(f("controlPoints", "cp", ArgType::Bool, "Accepted for existing scripts: control points have no channels of their own here."))
        .flag(f("shape", "s", ArgType::Bool, "Key the shapes' keyable channels too."))
        .flag(f("animLayer", "al", ArgType::String, "The layer to key. Ignored for channels not in it, as in the reference."))
        .flag(f("dirtyDG", "dd", ArgType::Bool, "Accepted for existing scripts: keying always dirties what it drives."))
        .flag(f("identity", "id", ArgType::Bool, "An identity key: one that nullifies the layer here. Only on channels driven by layers."))
        .flag(f("animated", "an", ArgType::Bool, "Key only channels that already have keys (off)."))
        .flag(f("adjustTangent", "adt", ArgType::Bool, "With -i: the keys either side change their tangents to keep the curve's shape (on)."))
        .flag(f("preserveCurveShape", "pcs", ArgType::Bool, "A key added between keys at the curve's value keeps the curve's shape, as -i does (the keySetPreserveCurveShape option var by default)."))
        .flag(f("insertBlend", "ib", ArgType::Bool, "A translate or rotate channel driven by something other than keys gets a pairBlend between that driver and its keys."))
        .flag(f("clip", "c", ArgType::String, "Put the key in this clip of the channel's character; ignored when the channel isn't in it."))
        .flag(f("useCurrentLockedWeights", "lw", ArgType::Bool, "Keying over a key with locked weights keeps those weights (off: they go back to the default)."))
        .flag(f("query", "q", ArgType::Bool, "With -bd: whether the keys at the time are breakdowns."))
        .flag(f("edit", "e", ArgType::Bool, "With -bd: make the keys at the time breakdowns, or not, without setting keys."))
        .flag(f("queried", "", ArgType::List, "The flags asked about in query mode.")),
    );

    c.register(pick_flags(query_flags(Cmd::new(
        "keyframe",
        "Query or edit keys. -q -kc counts them, -q -tc lists their frames, -q -vc their values, -q -n the curves, -q -iv their \
         indices, -q -ev evaluates the curves. -tc/-vc (with -r for relative) move the keys picked by -t, -f, -in or -sl.",
        keyframe,
    )))
    .positional("objects, plugs or curves (the selection when none)")
    .flag(f("floatChange", "fc", ArgType::Float, "Driven keys: the driver value, as -tc for time keys."))
    .flag(f("breakdown", "bd", ArgType::Bool, "Query: the breakdown keys' frames. Edit: make keys breakdowns, or not."))
    .flag(f("keyframeCount", "kc", ArgType::Bool, "Query: how many keys."))
    .flag(f("timeChange", "tc", ArgType::Float, "Query: the keys' frames. Edit: their new frame (or offset with -r)."))
    .flag(f("valueChange", "vc", ArgType::Float, "Query: the keys' values. Edit: their new value (or offset with -r)."))
    .flag(f("indexValue", "iv", ArgType::Int, "Query: the keys' indices."))
    .flag(f("relative", "r", ArgType::Bool, "Edits are offsets."))
    .flag(f("absolute", "a", ArgType::Bool, "Edits are new values (the default)."))
    .flag(f("option", "o", ArgType::String, "How keys move past others: over (the default), move, insert or segmentOver.").choices(&["over", "move", "insert", "segmentOver"]))
    .flag(f("name", "n", ArgType::Bool, "Query: the curves' names."))
    .flag(f("eval", "ev", ArgType::Bool, "Query: the curves evaluated at -t (the current frame by default)."))
    .flag(f("selected", "sl", ArgType::Bool, "Work on the keys selectKey selected."))
    .flag(f("lastSelected", "lsl", ArgType::Bool, "Work on the key selected last."))
    .flag(f("adjustBreakdown", "abd", ArgType::Bool, "Breakdowns keep their place between keys that move (on by default)."))
    .flag(f("tickDrawSpecial", "tds", ArgType::Bool, "Query or set the special tick colour of keys."))
    .flag(f("clipTime", "ct", ArgType::List, "Offset, pivot and scale applied to where the keys end up.").multi(3)));

    c.register(
        pick_flags(Cmd::new(
            "cutKey",
            "Delete keys in -t (or all of them) from objects or channels. Curves left with no keys are deleted, leaving the channel \
             at its value. -o curve keeps the rest of the curve's shape; curveCollapse, curveConnect and areaCollapse close the gap.",
            cut_key,
        ))
        .positional("objects, plugs or curves (the selection when none)")
        .flag(f("clear", "cl", ArgType::Bool, "Delete without copying to the clipboard."))
        .flag(f("selectKey", "sl", ArgType::Bool, "Select the keys of the curves that had keys removed."))
        .flag(f("option", "o", ArgType::String, "keys (the default), curve, curveCollapse, curveConnect or areaCollapse.").choices(&["keys", "curve", "curveCollapse", "curveConnect", "areaCollapse"])),
    );

    c.register(pick_flags(query_flags(Cmd::new(
        "keyTangent",
        "Tangents of keys: types (-itt, -ott), angles in degrees (-ia, -oa), vectors (-ix, -iy, -ox, -oy), weights (-iw, -ow), locks (-l, -wl), \
         weighted curves (-wt), or with -g the defaults for new keys. -r makes edits offsets. In query mode each key answers the flags asked.",
        key_tangent,
    )))
    .positional("objects, plugs or curves (the selection when none)")
    .flag(f("inTangentType", "itt", ArgType::String, "Tangent into the keys.").choices(Tangent::NAMES))
    .flag(f("outTangentType", "ott", ArgType::String, "Tangent out of the keys.").choices(Tangent::NAMES))
    .flag(f("inAngle", "ia", ArgType::Float, "In tangent angle, degrees, in value per second (makes it fixed)."))
    .flag(f("outAngle", "oa", ArgType::Float, "Out tangent angle, degrees, in value per second (makes it fixed)."))
    .flag(f("inWeight", "iw", ArgType::Float, "Length of the in tangent, on weighted curves."))
    .flag(f("outWeight", "ow", ArgType::Float, "Length of the out tangent, on weighted curves."))
    .flag(f("ix", "ix", ArgType::Float, "In tangent x, seconds."))
    .flag(f("iy", "iy", ArgType::Float, "In tangent y, value."))
    .flag(f("ox", "ox", ArgType::Float, "Out tangent x, seconds."))
    .flag(f("oy", "oy", ArgType::Float, "Out tangent y, value."))
    .flag(f("lock", "l", ArgType::Bool, "In and out tangents move together (on by default)."))
    .flag(f("weightLock", "wl", ArgType::Bool, "The weight stays when the handle is dragged (on by default)."))
    .flag(f("weightedTangents", "wt", ArgType::Bool, "Make curves weighted or not; with -g, whether new ones are."))
    .flag(f("unify", "uni", ArgType::Bool, "Give a key's in and out tangents one angle, and lock them."))
    .flag(f("relative", "r", ArgType::Bool, "Edits add to what is there."))
    .flag(f("absolute", "a", ArgType::Bool, "Edits are new values (the default)."))
    .flag(f("selected", "sl", ArgType::Bool, "Work on the keys selectKey selected."))
    .flag(f("stepAttributes", "sa", ArgType::Bool, "Accepted for existing scripts: step tangents apply to any channel."))
    .flag(f("global", "g", ArgType::Bool, "The default tangents for new keys."))
    .flag(f("pluginTangentTypes", "ptt", ArgType::Bool, "Query: the plug-in tangent types loaded.")));
}

fn g_is_rotate(g: &crate::graph::Graph, p: &PlugRef) -> bool {
    g.attr(p).name == "rotate"
}
