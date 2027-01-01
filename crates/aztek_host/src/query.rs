//! Scene snapshots for the panels, as JSON: outliner, channel box, attribute editor, layers, state.

use aztek_scene::plug::PlugRef;
use aztek_scene::components::{self, ComponentMode};
use aztek_scene::graph::Graph;
use aztek_scene::plug::{flags, AttrDef, NodeId, PlugType, PlugValue, NO_NODE};
use aztek_scene::transform::DagNode;
use serde_json::{json, Value};

use crate::core::Core;

/// camelCase to "Camel Case", as the reference's nice names.
pub fn nice(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if i == 0 {
            out.extend(ch.to_uppercase());
        } else if ch.is_uppercase() && !out.ends_with(' ') {
            out.push(' ');
            out.push(ch);
        } else {
            out.push(ch);
        }
    }
    out
}

fn attr_nice(a: &AttrDef) -> String {
    if !a.nice_name.is_empty() && a.nice_name != "json" {
        a.nice_name.clone()
    } else {
        nice(&a.name)
    }
}

fn value_json(v: &PlugValue) -> Value {
    match v {
        PlugValue::Bool(b) => json!(b),
        PlugValue::Int(i) => json!(i),
        PlugValue::Float(f) => json!(f),
        PlugValue::Vec3(v) => json!([v.x, v.y, v.z]),
        PlugValue::String(s) => json!(s),
        PlugValue::Matrix(m) => json!(m.to_cols_array()),
        _ => Value::Null,
    }
}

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

fn is_shape(g: &Graph, id: NodeId) -> bool {
    g.node(id).is_some_and(|n| n.ty().is_a("shape"))
}

/// A transform with shapes reads as what its shapes are, since those are hidden in the usual Outliner view.
fn outliner_display(g: &Graph, id: NodeId) -> i32 {
    use aztek_scene::draw_style::{display_kind, DisplayKind};
    let own = display_kind(g, id);
    if own != DisplayKind::Normal || !g.node(id).is_some_and(|n| n.ty().is_a("transform")) {
        return own as i32;
    }
    let kinds: Vec<DisplayKind> = aztek_scene::dag::shapes(g, id, false).iter().map(|&s| display_kind(g, s)).collect();
    match kinds.first() {
        Some(&k) if kinds.iter().all(|&x| x == k) => k as i32,
        _ => own as i32,
    }
}

/// What the Outliner's Display menu asks of the list beyond shapes: Assigned Materials under shapes, Ignore 'Hidden In
/// Outliner'.
#[derive(Clone, Copy, Default)]
struct OutlinerAsk {
    materials: bool,
    show_hidden: bool,
}

fn outliner_node_with(g: &Graph, id: NodeId, shapes: bool, show_intermediate: bool, sel: &[NodeId], ask: OutlinerAsk) -> Option<Value> {
    let n = g.node(id)?;
    let shape = n.ty().is_a("shape");
    let intermediate = shape && n.bool(DagNode::INTERMEDIATE_OBJECT);
    // The original shapes deformers read from (pSphereShape1Orig) only show with Display > Intermediate Objects on, as
    // in the reference: Shapes alone leaves them out.
    if intermediate && !show_intermediate {
        return None;
    }
    if shape && !shapes {
        return None;
    }
    if n.ty().dag && n.bool(DagNode::HIDDEN_IN_OUTLINER) && !ask.show_hidden {
        return None;
    }
    let mut kids: Vec<Value> = g.children(id).iter().filter_map(|&c| outliner_node_with(g, c, shapes, show_intermediate, sel, ask)).collect();
    // Assigned Materials: each shape's materials under it.
    if ask.materials && shape {
        for sg in aztek_scene::shading::groups_of(g, id) {
            if let Some(m) = aztek_scene::shading::material_of_group(g, sg).and_then(|m| g.node(m).map(|x| (m, x))) {
                kids.push(json!({"name": m.1.name(), "path": g.path(m.0), "type": m.1.ty().name, "icon": "material", "selected": sel.contains(&m.0), "visible": true, "intermediate": false, "material": true, "children": []}));
            }
        }
    }
    // What the icon shows: a transform over a mesh is a mesh to the user.
    let icon = if n.ty().is_a("joint") {
        "joint".into()
    } else if n.ty().is_a("ikHandle") {
        "ik".into()
    } else if aztek_scene::deform::handle_shape(g, id).is_some() {
        // The Deformers filter's icon, for a deformer's handle.
        "deformHandle".into()
    } else if n.ty().is_a("transform") {
        match aztek_scene::dag::shapes(g, id, false).first().and_then(|&s| g.node(s)) {
            Some(s) => s.ty().name.clone(),
            None if g.children(id).is_empty() => "transform".into(),
            None => "group".into(),
        }
    } else {
        n.ty().name.clone()
    };
    Some(json!({
        "name": n.name(),
        "path": g.path(id),
        "type": n.ty().name,
        "icon": icon,
        "uuid": n.uuid(),
        "usdShape": usd_shape_of(g, id),
        "referenced": n.reference_id() != 0,
        "selected": sel.contains(&id),
        "visible": !n.ty().dag || n.bool(DagNode::VISIBILITY),
        "intermediate": intermediate,
        // 0 normal, 1 template, 2 reference, inherited; the name's colour when useOutlinerColor is on.
        "display": outliner_display(g, id),
        "outlinerColor": (n.ty().dag && n.bool(DagNode::USE_OUTLINER_COLOR)).then(|| n.data().vec3(DagNode::OUTLINER_COLOR).to_array()),
        "children": kids,
    }))
}

/// The proxy shape a node is or holds: the outliner lists prims under it.
fn usd_shape_of(g: &Graph, id: NodeId) -> Value {
    let shape = if aztek_usd::stages::is_proxy(g, id) { Some(id) } else { g.children(id).iter().copied().find(|&c| aztek_usd::stages::is_proxy(g, c)) };
    shape.map_or(Value::Null, |s| json!(g.full_path(s)))
}

/// `arg` holds the words shapes, intermediate and dg (the nodes that aren't in the DAG as well). Original shapes show with shapes; deformers' sets show only with intermediate, as
/// The reference's Display > Intermediate Objects does.
pub fn outliner(core: &Core, arg: &str) -> Value {
    let show_intermediate = arg.contains("intermediate");
    let shapes = arg.contains("shapes") || show_intermediate;
    let all_nodes = arg.split_whitespace().any(|w| w == "dg");
    let word = |w: &str| arg.split_whitespace().any(|x| x == w);
    let ask = OutlinerAsk { materials: word("materials"), show_hidden: word("showHidden") };
    let set_members = word("setMembers");
    let g = &core.s.graph;
    let sel = g.selection().to_vec();
    let mut out = Vec::new();
    for &r in g.roots() {
        if g.node(r).is_some_and(|n| n.ty().dag) {
            if let Some(v) = outliner_node_with(g, r, shapes, show_intermediate, &sel, ask) {
                out.push(v);
            }
        }
    }
    // Sets and layers at the end, as the reference lists its default sets.
    for id in g.nodes() {
        let Some(n) = g.node(id) else { continue };
        // Shading groups stay in the Hypershade unless everything is asked for, as the reference's outliner leaves them out.
        if n.ty().is_a("objectSet") && (show_intermediate || (aztek_scene::deform_sets::deformer_of_set(g, id).is_none() && !n.ty().is_a(aztek_scene::shading::SG_TYPE))) {
            // Set Members: what the set holds, under it.
            let members: Vec<Value> = if set_members {
                aztek_scene::object_sets::members(g, id)
                    .iter()
                    .filter_map(|m| {
                        let x = g.node(m.node)?;
                        let name = if m.kind == aztek_scene::components::ComponentMode::Object { x.name().to_string() } else { format!("{} ({} components)", x.name(), m.ids.len()) };
                        Some(json!({"name": name, "path": g.path(m.node), "type": x.ty().name, "icon": x.ty().name, "selected": sel.contains(&m.node), "visible": true, "intermediate": false, "member": true, "children": []}))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            out.push(json!({"name": n.name(), "path": g.path(id), "type": n.ty().name, "icon": "set", "selected": sel.contains(&id), "visible": true, "intermediate": false, "children": members}));
        } else if n.ty().name == aztek_scene::bookmarks::TYPE {
            // Keep the editable node name separate from the label drawn on the Time Slider.
            let label = n.ty().attr_index("name").map(|i| n.data().string(i)).unwrap_or_default();
            out.push(json!({"name": n.name(), "path": g.path(id), "uuid": n.uuid(), "type": n.ty().name,
                "icon": n.ty().icon, "label": label, "referenced": n.reference_id() != 0, "selected": sel.contains(&id), "visible": true, "intermediate": false, "children": []}));
        } else if aztek_scene::characters::is_character(g, id) {
            // A character set is listed like any other set, even with DAG Objects Only on, with its own orange icon.
            let hidden = n.ty().attr_index("hiddenInOutliner").is_some_and(|i| n.data().bool(i));
            if hidden && !ask.show_hidden {
                continue;
            }
            let members: Vec<Value> = if set_members {
                aztek_scene::characters::member_plugs(g, id)
                    .iter()
                    .filter_map(|p| {
                        let x = g.node(p.node)?;
                        Some(json!({"name": g.plug_name(p), "path": g.path(p.node), "type": x.ty().name, "icon": x.ty().name, "selected": sel.contains(&p.node), "visible": true, "intermediate": false, "member": true, "channel": g.plug_name(p), "children": []}))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            out.push(json!({"name": n.name(), "path": g.path(id), "type": n.ty().name, "icon": "character", "uuid": n.uuid(), "selected": sel.contains(&id), "visible": true, "intermediate": false, "children": members}));
        } else if all_nodes && !n.ty().dag && !n.ty().is_a("objectSet") && !aztek_scene::characters::is_clip_curve(g, id) {
            // DAG Objects Only off: every other node too (a skin's bind pose, materials, history, time1), as the
            // reference lists them.
            out.push(json!({"name": n.name(), "path": g.path(id), "type": n.ty().name, "icon": "dgNode", "selected": sel.contains(&id), "visible": true, "intermediate": false, "children": []}));
        }
    }
    Value::Array(out)
}

/// How the channel box colours a channel: keyed, keyed on this frame, driven by another connection, locked, or "".
pub(crate) fn channel_state(g: &Graph, p: &PlugRef) -> &'static str {
    if g.source(p).is_some_and(|x| aztek_scene::anim_filter::is_mute(g, x.node)) {
        return "muted";
    }
    if let Some(c) = aztek_scene::anim::curve_of(g, p) {
        let now = aztek_scene::anim::frame(g);
        if g.is_held(p) {
            return "changed";
        }
        return if aztek_scene::anim::keys_of(g, c).keys.iter().any(|k| (k.t - now).abs() < 1e-6) { "keyOnFrame" } else { "keyed" };
    }
    if !aztek_scene::anim_layers::chain(g, p).is_empty() {
        return "layered";
    }
    if g.source(p).is_some() || (p.component >= 0 && g.source(&p.whole()).is_some()) {
        return "connected";
    }
    if g.is_locked(p) {
        return "locked";
    }
    ""
}

/// Whether a Channel Box channel can take the virtual slider: an input channel that is not locked, not driven by a
/// plain connection or a display layer, and driven only by the animation sources `setAttr` holds at the current frame
/// (curves, layer/mute routing, clip channels). PairBlend, choice, constraint and IK drivers do not hold the channel's
/// value and stay out. Unknown plugs stay out, as setAttr rejects them, and so does a whole Vec3 with any driven or
/// locked component even when the whole plug itself has no source or lock.
pub fn channel_slideable(g: &Graph, plug: &str) -> bool {
    let Ok(p) = g.plug(plug) else { return false };
    if !g.attr(&p).has(flags::INPUT) || g.any_locked(&p) || aztek_scene::draw_style::driven_by_layer(g, &p) {
        return false;
    }
    if let Some(src) = g.source(&p) {
        // A whole vector takes setAttr's vector driven hook, which holds only through layer/mute routing.
        if p.component < 0 && g.attr(&p).ty == PlugType::Vec3 {
            return aztek_scene::anim_layers::is_routing(g, src.node);
        }
        return aztek_scene::anim::holds(g, &src);
    }
    if p.component >= 0 {
        if let Some(src) = g.source(&p.whole()) {
            return aztek_scene::anim_layers::is_routing(g, src.node);
        }
        return true;
    }
    if g.attr(&p).ty == PlugType::Vec3 {
        for c in 0..3 {
            if g.source(&PlugRef { component: c, ..p }).is_some() {
                return false;
            }
        }
    }
    true
}

/// The selected clips in the Trax Editor, as the Graph Editor sees them: scheduled clips only.
pub fn trax_selection(core: &Core) -> Value {
    let g = &core.s.graph;
    let clips: Vec<Value> = aztek_scene::characters::selected_trax_clips(g, &core.s)
        .into_iter()
        .map(|c| json!({"character": c.character_path, "clip": c.clip_name, "source": c.source, "index": c.index}))
        .collect();
    Value::Array(clips)
}

/// Clip curves for the Graph Editor: the source curves of the selected Trax clips, in the clip's own time, marked with
/// the clips each belongs to. None when no clip is selected.
fn clip_anim_curves(core: &Core, start: f64, end: f64, step: f64) -> Option<Value> {
    use aztek_scene::anim;
    let g = &core.s.graph;
    let selected = aztek_scene::characters::selected_trax_clips(g, &core.s);
    if selected.is_empty() {
        return None;
    }
    let entries = aztek_scene::characters::selected_clip_curve_entries(g, &selected);
    let mut objects: Vec<Value> = Vec::new();
    let mut node_pos: Vec<(String, usize)> = Vec::new();
    for e in entries {
        let node_path = g.path(e.plug.node);
        let oi = match node_pos.iter().find(|(path, _)| *path == node_path).map(|(_, i)| *i) {
            Some(i) => i,
            None => {
                let i = objects.len();
                objects.push(json!({"node": node_path.clone(), "curves": []}));
                node_pos.push((node_path, i));
                i
            }
        };
        let c = e.curve;
        let k = anim::keys_of(g, c);
        let (pre, post) = (g.node(c).map(|n| n.data().int(anim::PRE)).unwrap_or(0), g.node(c).map(|n| n.data().int(anim::POST)).unwrap_or(0));
        let inf = |i: i64| match i {
            1 => anim::Infinity::Linear,
            3 => anim::Infinity::Cycle,
            4 => anim::Infinity::CycleRelative,
            5 => anim::Infinity::Oscillate,
            _ => anim::Infinity::Constant,
        };
        let unit_kind = anim::curve_unit(g, c);
        let unit = aztek_ops::units::factor(unit_kind);
        let keys: Vec<Value> = (0..k.keys.len())
            .map(|i| {
                let (si, so) = k.slopes(i);
                let key = &k.keys[i];
                let f = anim::fps() / 3.0;
                let (ix, iy) = k.tangent_xy(i, false);
                let (ox, oy) = k.tangent_xy(i, true);
                let key_v = aztek_ops::units::to_user(unit_kind, key.v);
                let (si, so, iy, oy) = (si / unit, so / unit, iy / unit, oy / unit);
                json!([key.t, key_v, si, so, key.itt.name(), key.ott.name(), key.breakdown, ix * f, iy / 3.0, ox * f, oy / 3.0, key.tan_lock, key.weight_lock, key.tick])
            })
            .collect();
        let mut samples = Vec::new();
        let mut t = start;
        while t <= end + 1e-9 {
            samples.push(json!([t, aztek_ops::units::to_user(unit_kind, k.eval(t, inf(pre), inf(post)))]));
            t += step;
        }
        let a = g.attr(&e.plug);
        let channel = if e.plug.component >= 0 { a.child_names[e.plug.component as usize].clone() } else { a.name.clone() };
        let short_channel = if e.plug.component >= 0 { a.child_short[e.plug.component as usize].clone() } else { a.short_name.clone() };
        let clip_label = e.clips.join(", ");
        let channel = format!("{channel} ({clip_label})");
        let short_channel = format!("{short_channel} ({clip_label})");
        let custom = {
            let (long, short) = if e.plug.component >= 0 { (a.child_names[e.plug.component as usize].clone(), a.child_short[e.plug.component as usize].clone()) } else { (a.name.clone(), a.short_name.clone()) };
            let curve_name = g.node(c).map(|n| n.name().to_string()).unwrap_or_default();
            [long, short, curve_name].iter().filter(|x| !x.is_empty()).find_map(|x| aztek_scene::draw_style::curve_color(x))
        };
        let own = g.node(c).and_then(|n| {
            let ty = n.ty();
            let on = ty.attr_index("useCurveColor")?;
            if !n.data().bool(on) {
                return None;
            }
            let v = n.data().vec3(ty.attr_index("curveColor")?);
            Some([v.x, v.y, v.z])
        });
        let curve_type = g.node(c).map(|n| n.ty().name.clone()).unwrap_or_default();
        let locked = g.is_locked(&e.plug);
        let mut entry = json!({
            "curve": g.path(c),
            "channel": channel,
            "shortChannel": short_channel,
            "plug": g.plug_name(&e.plug),
            "component": e.plug.component,
            "keys": keys,
            "samples": samples,
            "weighted": k.weighted,
            "buffer": [],
            "curveType": curve_type,
            "locked": locked,
            "muted": false,
            "clip": e.clips.first().cloned().unwrap_or_default(),
            "clips": e.clips,
            "source": e.source,
            "sourceStart": e.source_start,
            "sourceEnd": e.source_end,
            "character": g.path(e.character),
        });
        if let Some(rgb) = own.or(custom) {
            entry["rgb"] = json!(rgb);
        }
        if let Some(arr) = objects[oi]["curves"].as_array_mut() {
            arr.push(entry);
        }
    }
    let names: Vec<String> = selected.iter().map(|c| c.clip_name.clone()).collect();
    Some(json!({"time": anim::frame(g), "objects": objects, "clips": names, "clipMode": true}))
}

/// The animation curves on the selected objects, for the graph editor: keys with their actual slopes, and the curve
/// sampled over [start, end].
pub fn anim_curves(core: &Core, arg: &str) -> Value {
    use aztek_scene::anim;
    let g = &core.s.graph;
    let base = arg.split(';').next().unwrap_or("");
    let hide_layer_weight = base.ends_with(":hideLayerWeight");
    let range_part = if hide_layer_weight { &base[..base.len() - ":hideLayerWeight".len()] } else { base };
    let mut it = range_part.split(':').filter_map(|x| x.parse::<f64>().ok());
    let (start, end, step) = (it.next().unwrap_or(0.0), it.next().unwrap_or(100.0), it.next().unwrap_or(1.0).max(1e-3));
    // An explicit node list keeps the auto-load-off Graph Editor refreshing its own objects instead of the scene selection.
    let mut explicit: Vec<String> = Vec::new();
    for part in arg.split(';').skip(1) {
        if let Some(rest) = part.strip_prefix("nodes=") {
            for name in rest.split(',').filter(|n| !n.is_empty()) {
                explicit.push(name.to_string());
            }
        }
    }
    if explicit.is_empty() {
        if let Some(v) = clip_anim_curves(core, start, end, step) {
            return v;
        }
    }
    let mut out = Vec::new();
    let mut nodes: Vec<NodeId> = Vec::new();
    if explicit.is_empty() {
        for &id in g.selection() {
            let id = if g.node(id).is_some_and(|n| n.ty().dag && !n.ty().is_a("transform")) { aztek_scene::dag::transform_of(g, id) } else { id };
            if !nodes.contains(&id) {
                nodes.push(id);
            }
        }
        if !hide_layer_weight {
            for (plug, _) in aztek_scene::anim_layers::selected_weight_curves(g) {
                if !nodes.contains(&plug.node) {
                    nodes.insert(0, plug.node);
                }
            }
        }
    } else {
        // An explicit list names the nodes to query as written: shapes stay shapes, so shape animation curves are found.
        for name in &explicit {
            if let Ok(Some(id)) = g.find(name) {
                if !nodes.contains(&id) {
                    nodes.push(id);
                }
            }
        }
    }
    for id in nodes {
        let mut curves = Vec::new();
        // A channel in layers shows a curve per layer, by the layer editor's Show filter.
        let mut shown: Vec<(PlugRef, NodeId, Option<String>)> = Vec::new();
        for (p, c) in anim::curves_on(g, id) {
            if aztek_scene::anim_layers::chain(g, &p).is_empty() {
                shown.push((p, c, None));
            }
        }
        for p in aztek_scene::anim_layers::layered_plugs(g, id) {
            for (l, x) in aztek_scene::anim_layers::shown_curves(g, &p) {
                shown.push((p, x, g.node(l).map(|n| n.name().to_string())));
            }
        }
        for (p, c, layer) in shown {
            let k = anim::keys_of(g, c);
            let (pre, post) = (g.node(c).map(|n| n.data().int(anim::PRE)).unwrap_or(0), g.node(c).map(|n| n.data().int(anim::POST)).unwrap_or(0));
            let inf = |i: i64| match i {
                1 => anim::Infinity::Linear,
                3 => anim::Infinity::Cycle,
                4 => anim::Infinity::CycleRelative,
                5 => anim::Infinity::Oscillate,
                _ => anim::Infinity::Constant,
            };
            let unit_kind = aztek_scene::anim::curve_unit(g, c);
            let unit = aztek_ops::units::factor(unit_kind);
            let keys: Vec<Value> = (0..k.keys.len())
                .map(|i| {
                    let (si, so) = k.slopes(i);
                    let key = &k.keys[i];
                    // The handles, in frames and value: a third of the tangents.
                    let f = anim::fps() / 3.0;
                    let (ix, iy) = k.tangent_xy(i, false);
                    let (ox, oy) = k.tangent_xy(i, true);
                    let key_v = aztek_ops::units::to_user(unit_kind, key.v);
                    let (si, so, iy, oy) = (si / unit, so / unit, iy / unit, oy / unit);
                    json!([key.t, key_v, si, so, key.itt.name(), key.ott.name(), key.breakdown, ix * f, iy / 3.0, ox * f, oy / 3.0, key.tan_lock, key.weight_lock, key.tick])
                })
                .collect();
            let mut samples = Vec::new();
            let mut t = start;
            while t <= end + 1e-9 {
                // Samples are in the same current unit as the keys, as the reference's Graph Editor shows them.
                samples.push(json!([t, aztek_ops::units::to_user(unit_kind, k.eval(t, inf(pre), inf(post)))]));
                t += step;
            }
            let a = g.attr(&p);
            let channel = if p.component >= 0 { a.child_names[p.component as usize].clone() } else { a.name.clone() };
            let short_channel = if p.component >= 0 { a.child_short[p.component as usize].clone() } else { a.short_name.clone() };
            let (channel, short_channel) = match &layer {
                Some(l) => (format!("{channel} ({l})"), format!("{short_channel} ({l})")),
                None => (channel, short_channel),
            };
            // What the buffer holds, sampled the same way.
            let mut buffer = Vec::new();
            if let Some(b) = core.s.buffer_curves.get(&c) {
                let mut held = b.clone();
                held.weighted = k.weighted;
                let mut t = start;
                while !held.keys.is_empty() && t <= end + 1e-9 {
                    buffer.push(json!([t, aztek_ops::units::to_user(unit_kind, held.eval(t, inf(pre), inf(post)))]));
                    t += step;
                }
            }
            // curveRGBColor: a custom colour for the attribute's name, its long or short one, or the curve's.
            let custom = {
                let a = g.attr(&p);
                let (long, short) = if p.component >= 0 { (a.child_names[p.component as usize].clone(), a.child_short[p.component as usize].clone()) } else { (a.name.clone(), a.short_name.clone()) };
                let curve_name = g.node(c).map(|n| n.name().to_string()).unwrap_or_default();
                [long, short, curve_name].iter().filter(|x| !x.is_empty()).find_map(|x| aztek_scene::draw_style::curve_color(x))
            };
            // The curve's own colour: useCurveColor turns curveColor on for this curve (Change Curve Color).
            let own = g.node(c).and_then(|n| {
                let ty = n.ty();
                let on = ty.attr_index("useCurveColor")?;
                if !n.data().bool(on) {
                    return None;
                }
                let v = n.data().vec3(ty.attr_index("curveColor")?);
                Some([v.x, v.y, v.z])
            });
            let curve_type = g.node(c).map(|n| n.ty().name.clone()).unwrap_or_default();
            let locked = g.is_locked(&p);
            let muted = g.source(&p).is_some_and(|s| g.node(s.node).is_some_and(|n| n.ty().name == "mute" && n.data().bool(aztek_scene::anim_filter::MUTE_MUTE)));
            let mut entry = json!({"curve": g.path(c), "channel": channel, "shortChannel": short_channel, "plug": g.plug_name(&p), "component": p.component, "keys": keys, "samples": samples, "weighted": k.weighted, "buffer": buffer, "curveType": curve_type, "locked": locked, "muted": muted});
            let weight = aztek_scene::anim_layers::is_layer(g, id) && p.attr == aztek_scene::anim_layer_nodes::L_WEIGHT as i32;
            if let Some(rgb) = own.or(custom).or_else(|| weight.then_some([0.72, 0.49, 0.88])) {
                entry["rgb"] = json!(rgb);
            }
            curves.push(entry);
        }
        if !curves.is_empty() {
            out.push(json!({"node": g.path(id), "curves": curves}));
        }
    }
    json!({"time": anim::frame(g), "objects": out})
}


/// The Dope Sheet's source-clip animation: `arg` is JSON of the selected clips (objects with `character` and `clip`
/// names). Each selected clip contributes the curves of its source clip in the source clip's own time; clips sharing a
/// source share the curve and carry all their clip names.
pub fn dope_clip_anim_curves(core: &Core, arg: &str) -> Value {
    let selection: Vec<Value> = serde_json::from_str(arg).unwrap_or_default();
    let mut v = aztek_scene::characters::clip_anim_curves(&core.s.graph, &selection);
    v["time"] = json!(aztek_scene::anim::frame(&core.s.graph));
    v["clipMode"] = json!(true);
    v
}

/// The Trax Editor's scene snapshot: the characters, their scheduled clips and source-clip names, the current time and
/// the panel's option-var settings.
pub fn trax(core: &Core) -> Value {
    let mut v = aztek_scene::characters::trax(&core.s.graph, &core.s.current_characters);
    let h = core.s.option_vars.get("clipEdTrackHeight").and_then(Value::as_i64).unwrap_or(26);
    v["trackHeight"] = json!(h.max(16));
    v["clipStyle"] = core.s.option_vars.get("clipEditorClipStyle").cloned().unwrap_or(json!("absolute"));
    v["snapTime"] = core.s.option_vars.get("clipEditorSnapTime").cloned().unwrap_or(json!(true));
    let sounds = aztek_scene::sound::trax(&core.s.graph);
    v["soundTracks"] = aztek_scene::sound::tracks_from_trax(&sounds);
    v["sounds"] = sounds;
    v["selectedClips"] = trax_selection(core);
    v
}

/// Channels of a node as the channel box lists them: keyable scalar attributes, vectors split per axis.
/// A value as the panels show it: in the current unit of what it measures.
fn shown_json(a: &aztek_scene::plug::AttrDef, v: &PlugValue) -> Value {
    let mut j = value_json(v);
    aztek_ops::units::json_to_user(a.unit, &mut j);
    j
}

pub(crate) fn channels(g: &Graph, id: NodeId, all_inputs: bool) -> Vec<Value> {
    let Some(n) = g.node(id) else { return Vec::new() };
    let path = g.path(id);
    let ty = n.ty();
    let mut out = Vec::new();
    for (i, a) in ty.attrs.iter().enumerate() {
        if a.flags & (flags::HIDDEN | flags::OUTPUT) != 0 {
            continue;
        }
        // A multi with aliases shows each element under its alias: a blend shape's target weights.
        if a.is_array() {
            for e in g.elements(&PlugRef::new(id, i as i32)) {
                let Some(alias) = g.alias_of(&e) else { continue };
                out.push(json!({
                    "attr": alias,
                    "plug": format!("{path}.{alias}"),
                    "nice": alias,
                    "short": alias,
                    "type": "float",
                    "value": n.data().element(i, e.element).map_or(0.0, |v| v.as_float()) / aztek_ops::units::factor(a.unit),
                    "enum": [],
                    "connected": g.source(&e).is_some(),
                    "keyable": true,
                    "state": channel_state(g, &e),
                }));
            }
            continue;
        }
        // Keyable as this node has it (setAttr -k), or shown by setAttr -cb.
        let whole = PlugRef::new(id, i as i32);
        let vector = a.ty == PlugType::Vec3;
        let shown = |p: &PlugRef| aztek_scene::anim::is_keyable(g, p) || g.channel_state(p).1;
        let keyable = !vector && shown(&whole);
        if !vector && !keyable && !(all_inputs && matches!(a.ty, PlugType::Bool | PlugType::Int | PlugType::Float | PlugType::Enum | PlugType::String)) {
            continue;
        }
        let v = n.value(i);
        match (a.ty, v) {
            (PlugType::Vec3, PlugValue::Vec3(v)) => {
                for k in 0..3 {
                    if !shown(&PlugRef::component(id, i as i32, k as i32)) {
                        continue;
                    }
                    let child = if a.child_names[k].is_empty() { format!("{}{}", a.name, ["X", "Y", "Z"][k]) } else { a.child_names[k].clone() };
                    out.push(json!({
                        "attr": child,
                        "short": if a.child_short[k].is_empty() { child.clone() } else { a.child_short[k].clone() },
                        "plug": format!("{path}.{child}"),
                        "nice": format!("{} {}", attr_nice(a), if a.has(flags::COLOR) { ["R", "G", "B"][k] } else { ["X", "Y", "Z"][k] }),
                        "type": "float",
                        "value": v[k] / aztek_ops::units::factor(a.unit),
                        "connected": g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).is_some(),
                        "keyable": shown(&PlugRef::component(id, i as i32, k as i32)),
                        "state": channel_state(g, &PlugRef::component(id, i as i32, k as i32)),
                    }));
                }
            }
            (t, v) if matches!(t, PlugType::Bool | PlugType::Int | PlugType::Float | PlugType::Enum | PlugType::String) => {
                out.push(json!({
                    "attr": a.name,
                    "short": if a.short_name.is_empty() { a.name.clone() } else { a.short_name.clone() },
                    "plug": format!("{path}.{}", a.name),
                    "nice": attr_nice(a),
                    "type": type_name(t),
                    "value": shown_json(a, v),
                    "enum": a.enum_names,
                    "connected": g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).is_some(),
                    "keyable": keyable,
                    "state": channel_state(g, &PlugRef::new(id, i as i32)),
                }));
            }
            _ => {}
        }
    }
    out
}

pub fn channel_box(core: &Core) -> Value {
    let g = &core.s.graph;
    let Some(&lead) = g.selection().last() else { return Value::Null };
    channel_box_of(g, lead, g.selection().len())
}

/// A Channel Box node's channels. The reference shows Visibility last on the selected object and not at all on its
/// shapes, inputs or outputs.
pub fn channel_box_channels(g: &Graph, id: NodeId, all_inputs: bool, keep_visibility: bool) -> Vec<Value> {
    let mut list = channels(g, id, all_inputs);
    let mut visibility = None;
    list.retain(|c| {
        if c["attr"].as_str() == Some("visibility") {
            visibility = Some(c.clone());
            false
        } else {
            true
        }
    });
    if keep_visibility {
        if let Some(c) = visibility {
            list.push(c);
        }
    }
    list
}

/// The channel box for one object: its channels, its shapes' and its inputs'. `count` is how many objects it stands for.
pub fn channel_box_of(g: &Graph, lead: NodeId, count: usize) -> Value {
    let Some(n) = g.node(lead) else { return Value::Null };
    let is_xf = n.ty().is_a("transform");
    let shapes: Vec<NodeId> = if is_xf { aztek_scene::dag::shapes(g, lead, false) } else if is_shape(g, lead) { vec![lead] } else { vec![] };
    let mut inputs = Vec::new();
    for &sh in &shapes {
        if g.node(sh).is_some_and(|n| n.ty().is_a("mesh")) {
            for h in aztek_scene::history::history_of(g, sh) {
                let Some(hn) = g.node(h) else { continue };
                if hn.ty().dag {
                    continue;
                }
                inputs.push(json!({"name": hn.name(), "path": g.path(h), "type": hn.ty().name, "channels": channel_box_channels(g, h, true, false)}));
            }
        }
    }
    let shape_list: Vec<Value> = shapes
        .iter()
        .filter_map(|&s| g.node(s).map(|n| json!({"name": n.name(), "path": g.path(s), "type": n.ty().name, "channels": channel_box_channels(g, s, false, false)})))
        .collect();
    json!({
        "name": n.name(),
        "path": g.path(lead),
        "type": n.ty().name,
        "channels": if is_xf || !is_shape(g, lead) { channel_box_channels(g, lead, !n.ty().dag, true) } else { Vec::new() },
        "shapes": shape_list,
        "inputs": inputs,
        "count": count,
    })
}

/// Every attribute of a node, for the attribute editor.
fn node_attrs(g: &Graph, id: NodeId) -> Value {
    let Some(n) = g.node(id) else { return Value::Null };
    let path = g.path(id);
    let mut attrs = Vec::new();
    for (i, a) in n.ty().attrs.iter().enumerate() {
        if a.flags & flags::HIDDEN != 0 || matches!(a.ty, PlugType::Mesh | PlugType::Data) {
            continue;
        }
        // A shading node's results aren't settings.
        if a.flags & flags::OUTPUT != 0 && aztek_scene::shading::classification(&n.ty().name).is_some() {
            continue;
        }
        let mut attr_type = type_name(a.ty);
        let mut attr_value = shown_json(a, &aztek_scene::draw_style::through_layer(g, &aztek_scene::plug::PlugRef::new(id, i as i32)).unwrap_or_else(|| n.value(i).clone()));
        if n.ty().name == "character" && a.name == "matchNode" {
            attr_type = "string";
            attr_value = json!(g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).map(|s| g.path(s.node)).unwrap_or_default());
        }
        attrs.push(json!({
            "attr": a.name,
            "plug": format!("{path}.{}", a.name),
            "nice": attr_nice(a),
            "type": attr_type,
            "value": attr_value,
            "enum": a.enum_names,
            "children": a.child_names,
            "output": a.flags & flags::OUTPUT != 0,
            "keyable": a.flags & flags::KEYABLE != 0,
            // The heading is the first of an added attribute's categories.
            "category": a.category.split(';').next().unwrap_or(""),
            "doc": a.doc,
            "min": a.soft_min.or(a.min_value),
            "max": a.soft_max.or(a.max_value),
            "connected": g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).is_some() || aztek_scene::draw_style::driven_by_layer(g, &aztek_scene::plug::PlugRef::new(id, i as i32)),
            "source": g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).map(|s| g.path(s.node)),
            // Its connection is ignored when rendering.
            "ignored": aztek_scene::shading_connection::is_ignored(g, &aztek_scene::plug::PlugRef::new(id, i as i32)),
            // Driven by keys (an animation curve, or a layer's): it can still be typed into and keyed again (#174).
            "keyed": g.source(&aztek_scene::plug::PlugRef::new(id, i as i32)).is_some_and(|s| g.node(s.node).is_some_and(|n| n.ty().name.starts_with("animCurve")))
                || aztek_scene::draw_style::driven_by_layer(g, &aztek_scene::plug::PlugRef::new(id, i as i32)),
            // Locked: shown but not typed into, as in the Channel Box (#212). A vector's parts lock one by one.
            "locked": g.is_locked(&aztek_scene::plug::PlugRef::new(id, i as i32)),
            "childLocked": (0..3).map(|k| g.is_locked(&aztek_scene::plug::PlugRef::component(id, i as i32, k as i32))).collect::<Vec<bool>>(),
            // A vector's parts keyed or driven one by one, as Set Key and Connect on its row do.
            "childKeyed": (0..3).map(|k| g.source(&aztek_scene::plug::PlugRef::component(id, i as i32, k)).is_some_and(|s| g.node(s.node).is_some_and(|n| n.ty().name.starts_with("animCurve")))).collect::<Vec<bool>>(),
            "childConnected": (0..3).map(|k| g.source(&aztek_scene::plug::PlugRef::component(id, i as i32, k)).is_some()).collect::<Vec<bool>>(),
            // Wire and interface colours are shown as they are stored; materials' are linear.
            "displayColor": matches!(a.name.as_str(), "overrideColorRGB" | "objectColorRGB" | "wireColorRGB" | "outlinerColor"),
            "color": a.flags & flags::COLOR != 0,
            "pair": !a.child_names[0].is_empty() && a.child_names[2].is_empty(),
            "file": a.flags & flags::FILE != 0,
            // A path naming an image: its browse button looks for images and the row says where it was found (#344).
            "image": a.flags & flags::IMAGE != 0,
            // What a texture can drive: the colours and the numbers of materials, textures, utilities and lights, as the
            // reference puts a map button on each of those rows.
            "mappable": a.flags & flags::INPUT != 0
                && a.flags & flags::OUTPUT == 0
                && (a.flags & flags::COLOR != 0 || a.ty == aztek_scene::plug::PlugType::Float)
                && (aztek_scene::shading::takes_textures(n.ty()) || (a.name == "texture" && n.ty().is_a("textureDeformer"))),
            "hardMin": a.min_value,
            "hardMax": a.max_value,
        }));
    }
    // A blend shape's targets, as the reference lists them in its Weight frame: the alias is the target's name.
    let mut weights = Vec::new();
    if n.ty().name == "blendShape" {
        let blend = aztek_scene::deform_blend::blend_of(g, id);
        for t in &blend.targets {
            let plug = format!("{path}.weight[{}]", t.index);
            let value = g.plug(&plug).ok().and_then(|p| g.peek(&p)).map(|v| match v {
                PlugValue::Float(x) => x,
                PlugValue::Int(x) => x as f64,
                PlugValue::Bool(x) => if x { 1.0 } else { 0.0 },
                _ => 0.0,
            }).unwrap_or(0.0);
            weights.push(json!({"name": t.name, "index": t.index, "plug": plug, "value": value}));
        }
    }
    // A deformer's input geometry, for its Deformer Attributes table.
    let mut geometry = String::new();
    if matches!(n.ty().name.as_str(), "skinCluster" | "blendShape" | "cluster" | "sculpt" | "wrap" | "shrinkWrap" | "softMod" | "nonLinear" | "lattice") {
        for (src, dst) in g.connections() {
            if dst.node != id || src.node == id {
                continue;
            }
            if let Some(sn) = g.node(src.node) {
                if sn.ty().is_a("shape") || sn.ty().name == "mesh" {
                    geometry = g.path(src.node);
                    break;
                }
            }
        }
    }
    // A character's member channels, for its Character Set Attributes section.
    let mut character_members = Vec::new();
    if n.ty().name == "character" {
        for (i, p) in aztek_scene::characters::member_plugs(g, id).into_iter().enumerate() {
            let attr = g.attr(&p);
            let (long, short) = if p.component >= 0 && attr.ty == aztek_scene::plug::PlugType::Vec3 {
                let k = p.component as usize;
                (attr.child_names[k].clone(), attr.child_short[k].clone())
            } else {
                (attr.name.clone(), attr.short_name.clone())
            };
            let leaf = g.node(p.node).map(|x| x.name().rsplit('|').next().unwrap_or(x.name()).to_string()).unwrap_or_default();
            let kind = match attr.ty {
                aztek_scene::plug::PlugType::Bool => "bool",
                aztek_scene::plug::PlugType::Int => "int",
                aztek_scene::plug::PlugType::Enum => "enum",
                _ => "float",
            };
            let value = g.peek(&p).map(|v| shown_json(attr, &v)).unwrap_or(Value::Null);
            let slider = if long.starts_with("translate") || short.starts_with('t') {
                (-100.0, 100.0)
            } else if long.starts_with("rotate") || short.starts_with('r') {
                (-360.0, 360.0)
            } else if long.starts_with("scale") || short.starts_with('s') {
                (-10.0, 10.0)
            } else {
                (-25.0, 25.0)
            };
            character_members.push(json!({
                "key": format!("member:{i}"),
                "label": format!("{leaf}.{short}"),
                "node": leaf,
                "attr": long,
                "plug": g.plug_name(&p),
                "type": kind,
                "value": value,
                "enum": attr.enum_names,
                "sliderMin": slider.0,
                "sliderMax": slider.1,
                "locked": g.is_locked(&p),
                "connected": g.source(&p).is_some(),
                "keyed": g.source(&p).is_some_and(|s| g.node(s.node).is_some_and(|x| x.ty().name.starts_with("animCurve"))),
                "doc": attr.doc,
                "output": attr.flags & flags::OUTPUT != 0,
            }));
        }
    }
    // The first node this one reads from and the first it feeds, for the two buttons beside its name.
    let mut input_node = String::new();
    let mut output_node = String::new();
    for i in 0..n.ty().attrs.len() {
        let plug = aztek_scene::plug::PlugRef::new(id, i as i32);
        if let Some(src) = g.source(&plug) {
            if src.node != id {
                input_node = g.path(src.node);
                break;
            }
        }
    }
    for (src, dst) in g.connections() {
        if src.node == id && dst.node != id {
            output_node = g.path(dst.node);
            break;
        }
    }
    json!({"name": n.name(), "path": path, "type": n.ty().name, "doc": n.ty().doc, "attrs": attrs, "weights": weights,
           "characterMembers": character_members,
           "isShape": is_shape(g, id), "isTransform": n.ty().is_a("transform"),
           "inputNode": input_node, "outputNode": output_node, "geometry": geometry, "uuid": n.uuid()})
}

/// The attribute editor's tabs for a node: the transform, its shape, and the shape's history, as the reference shows them.
pub fn attribute_editor(core: &Core, path: &str) -> Value {
    let g = &core.s.graph;
    let id = if path.is_empty() {
        match g.selection().last() {
            Some(&id) => id,
            None => return Value::Null,
        }
    } else {
        match g.find(path) {
            Ok(Some(id)) => id,
            _ => return Value::Null,
        }
    };
    let mut tabs = vec![id];
    let Some(n) = g.node(id) else { return Value::Null };
    let add_connections = |tabs: &mut Vec<NodeId>, s: NodeId| {
        if g.node(s).is_some_and(|n| n.ty().is_a("mesh")) {
            tabs.extend(aztek_scene::history::history_of(g, s).into_iter().filter(|&h| g.node(h).is_some_and(|n| !n.ty().dag)));
        }
        // Its shading groups and their materials, the last tabs as in the reference.
        for sg in aztek_scene::shading::groups_of(g, s) {
            if !tabs.contains(&sg) {
                tabs.push(sg);
            }
            if let Some(m) = aztek_scene::shading::material_of_group(g, sg).filter(|m| !tabs.contains(m)) {
                tabs.push(m);
            }
        }
    };
    if n.ty().is_a("transform") {
        let visible = aztek_scene::dag::shapes(g, id, false);
        // The original shapes deformers read from (pSphereShape1Orig) get a tab of their own straight after the shape, as
        // in the reference.
        let originals: Vec<NodeId> = aztek_scene::dag::shapes(g, id, true).into_iter().filter(|s| !visible.contains(s)).collect();
        for (k, s) in visible.into_iter().enumerate() {
            tabs.push(s);
            if k == 0 {
                tabs.extend(originals.iter().copied());
            }
            add_connections(&mut tabs, s);
        }
    } else if is_shape(g, id) {
        let xf = aztek_scene::dag::transform_of(g, id);
        if xf != id && xf != NO_NODE {
            tabs.insert(0, xf);
        }
        add_connections(&mut tabs, id);
    } else if n.ty().name == "shadingEngine" {
        if let Some(material) = aztek_scene::shading::material_of_group(g, id).filter(|&m| m != id) {
            tabs.push(material);
        }
    }
    // A light's default light set comes last, as the reference tabifies it.
    let light = tabs.iter().any(|&t| g.node(t).is_some_and(|n| n.ty().is_a("light") || matches!(n.ty().name.as_str(), "ambientLight" | "directionalLight" | "pointLight" | "spotLight" | "areaLight" | "volumeLight")));
    if light {
        if let Ok(Some(set)) = g.find("defaultLightSet") {
            if !tabs.contains(&set) {
                tabs.push(set);
            }
        }
    }
    json!({"focus": g.path(id), "tabs": tabs.iter().map(|&t| node_attrs(g, t)).collect::<Vec<_>>()})
}

/// The file node's image found on disk, for its Attribute Editor: {resolved} or nothing.
pub fn texture_path(core: &mut Core, node: &str) -> Value {
    let project = aztek_scene::shading::project_dir(&mut core.s);
    let scene = core.s.scene_path.clone();
    aztek_scene::shading::rewrite_texture_paths_in(&mut core.s.graph, scene.as_deref(), project.as_deref());
    let g = &mut core.s.graph;
    // A node's fileTextureName, or the image attribute named (aiImage.filename, imagePlane.imageName, #344).
    let plug = if node.contains('.') { node.to_string() } else { format!("{node}.fileTextureName") };
    let Ok(p) = g.plug(&plug) else { return Value::Null };
    let written = match g.value(&p) {
        Ok(PlugValue::String(x)) => x,
        _ => String::new(),
    };
    let found = aztek_scene::shading::resolve_texture_uncached_for_graph(g, &written, scene.as_deref(), project.as_deref());
    json!({"written": written, "resolved": found.map(|p| p.display().to_string())})
}

/// The Hypershade's lists: materials with their colour and groups, textures with their images, utilities.
pub fn shading(core: &mut Core) -> Value {
    let project = aztek_scene::shading::project_dir(&mut core.s);
    let scene = core.s.scene_path.clone();
    let g = &mut core.s.graph;
    let mut ids = g.nodes();
    ids.sort_unstable();
    let (mut materials, mut textures, mut utilities) = (Vec::new(), Vec::new(), Vec::new());
    for id in ids {
        let Some(n) = g.node(id) else { continue };
        let t = n.type_arc().clone();
        let name = g.path(id);
        if aztek_scene::shading::is_material_type(&t) {
            let sg = aztek_scene::shading::group_of_material(g, id, false).ok().flatten();
            let drawn = sg.and_then(|s| aztek_scene::shading::draw_material(g, s, scene.as_deref(), project.as_deref()));
            let color = drawn.as_ref().map(|d| d.color);
            let map = drawn.as_ref().and_then(|d| d.color_map.as_ref()).filter(|m| m.baked.is_none()).and_then(|m| m.resolved.clone());
            materials.push(json!({"name": name, "type": t.name, "group": sg.map(|s| g.path(s)), "color": color, "image": map}));
        } else if aztek_scene::shading::is_texture_type(&t) {
            let p = g.plug(&format!("{name}.fileTextureName"));
            let written = p.ok().and_then(|p| g.value(&p).ok()).and_then(|v| if let PlugValue::String(x) = v { Some(x) } else { None }).unwrap_or_default();
            let found = aztek_scene::shading::resolve_texture_for_graph(g, &written, scene.as_deref(), project.as_deref());
            let found = found.and_then(|p| aztek_scene::shading::on_disk(g, id, p));
            textures.push(json!({"name": name, "type": t.name, "written": written, "image": found.map(|p| p.display().to_string())}));
        } else if aztek_scene::shading::classification(&t.name).is_some_and(|c| c.starts_with("utility")) && t.name != "materialInfo" {
            utilities.push(json!({"name": name, "type": t.name}));
        }
    }
    // The Browser's other tabs: lights and cameras by their transforms' shapes, shading groups, and the render nodes.
    let (mut lights, mut cameras, mut groups, mut rendering) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut ids = g.nodes();
    ids.sort_unstable();
    for id in ids {
        let Some(n) = g.node(id) else { continue };
        let t = n.type_arc().clone();
        let name = g.path(id);
        if t.is_a("light") || aztek_scene::lights::is_light_type(&t.name) {
            lights.push(json!({"name": name, "type": t.name}));
        } else if t.name == "camera" {
            let leaf = name.rsplit('|').next().unwrap_or(&name);
            cameras.push(json!({"name": leaf, "type": t.name}));
        } else if t.name == "shadingEngine" {
            groups.push(json!({"name": name, "type": t.name}));
        } else if matches!(t.name.as_str(), "renderLayer" | "renderGlobals" | "resolution" | "renderQuality") || aztek_scene::harold_nodes::is_default_node(&name) {
            rendering.push(json!({"name": name, "type": t.name}));
        }
    }
    json!({"materials": materials, "textures": textures, "utilities": utilities, "lights": lights, "cameras": cameras, "groups": groups, "rendering": rendering, "project": project})
}

/// The image to draw behind the UV Editor's UVs: the first selected mesh's first material with a file on its colour.
pub fn uv_texture(core: &mut Core) -> Value {
    // Image > UV Editor Baking: the material's colour baked over the UVs, whatever makes it (#108).
    if crate::ui_cmds::pref_bool("uvEditorBaking", false) {
        let size = crate::ui_cmds::pref_f64("uvEditorBakingResolution", 512.0).clamp(16.0, 4096.0) as u32;
        if let Some(path) = aztek_scene::harold::bake::uv_editor_bake(&mut core.s, size) {
            return json!({"path": path, "repeat": [1.0, 1.0], "offset": [0.0, 0.0], "baked": true});
        }
    }
    let project = aztek_scene::shading::project_dir(&mut core.s);
    let scene = core.s.scene_path.clone();
    let g = &mut core.s.graph;
    for id in g.selection().to_vec() {
        let Some(m) = components::as_mesh(g, id) else { continue };
        for sg in aztek_scene::shading::groups_of(g, m) {
            let Some(d) = aztek_scene::shading::draw_material(g, sg, scene.as_deref(), project.as_deref()) else { continue };
            if let Some(t) = d.color_map.filter(|t| t.baked.is_none()) {
                if let Some(path) = t.resolved {
                    return json!({"path": path, "repeat": t.repeat, "offset": t.offset});
                }
            }
        }
    }
    Value::Null
}

pub fn layers(core: &Core) -> Value {
    let g = &core.s.graph;
    let mut out = Vec::new();
    for id in g.nodes() {
        let Some(n) = g.node(id) else { continue };
        if n.ty().name != aztek_scene::display_layers::TYPE_NAME || n.name() == aztek_scene::display_layers::DEFAULT_LAYER {
            continue;
        }
        let members: Vec<String> = aztek_scene::display_layers::members(g, id).iter().map(|&m| g.path(m)).collect();
        out.push(json!({
            "name": n.name(),
            "visible": n.bool(aztek_scene::display_layers::VISIBILITY),
            "displayType": n.int(aztek_scene::display_layers::DISPLAY_TYPE),
            "order": n.int(aztek_scene::display_layers::DISPLAY_ORDER),
            "playback": !n.bool(aztek_scene::display_layers::HIDE_ON_PLAYBACK),
            "color": aztek_scene::display_layers::layer_color(n).map_or(Value::Null, |c| json!(c)),
            "colorIndex": n.int(aztek_scene::display_layers::COLOR),
            "useRgb": n.bool(aztek_scene::display_layers::OVERRIDE_RGB_COLORS),
            "rgb": n.vec3(aztek_scene::display_layers::OVERRIDE_COLOR_RGB).to_array(),
            "members": members,
        }));
    }
    out.sort_by_key(|l| -l["order"].as_i64().unwrap_or(0));
    Value::Array(out)
}

/// Cheap selection change counters: object selection and component selection (including component mode). Equal pairs mean
/// the selection list did not change, without listing it.
pub fn selection_revision(core: &Core) -> (u64, u64) {
    let g = &core.s.graph;
    let components = if aztek_scene::components::mode(g) == aztek_scene::components::ComponentMode::Object {
        0
    } else {
        aztek_scene::components::selection_serial(g)
    };
    (g.selection_serial(), components)
}

pub fn state(core: &Core) -> Value {
    let g = &core.s.graph;
    let mode = if components::is_multi(g) { "multi" } else if components::is_uv_shell(g) { "uvShell" } else { components::mode_name(components::mode(g)) };
    // The reference's selection list: whole objects beside the components keep their places.
    let sel = components::selection_list(g);
    let sel = if sel.is_empty() { g.selection().iter().map(|&id| g.path(id)).collect() } else { sel };
    json!({
        "mode": mode,
        "selection": sel,
        "history": g.construction_history,
        "canUndo": g.undo_stack().can_undo(),
        "canRedo": g.undo_stack().can_redo(),
        "file": core.s.scene_path,
        "modified": core.s.is_modified(),
        "undoId": g.undo_stack().newest_id(),
        "undoLabel": g.undo_stack().undo_label(),
        "version": core.version,
    })
}

pub fn commands(core: &Core) -> Value {
    let mut v: Vec<Value> = core
        .s
        .commands
        .all()
        .map(|c| json!({"name": c.name, "doc": c.doc, "flags": c.flags.iter().map(|f| json!({"name": f.name, "short": f.short_name, "doc": f.doc})).collect::<Vec<_>>()}))
        .collect();
    v.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Value::Array(v)
}

/// The meshes the UV Editor shows: the selected objects and the shapes holding selected components.
fn editor_meshes(g: &Graph) -> Vec<NodeId> {
    let mut meshes: Vec<NodeId> = Vec::new();
    for id in g.selection().to_vec() {
        if let Some(m) = components::as_mesh(g, id) {
            if !meshes.contains(&m) {
                meshes.push(m);
            }
        }
    }
    // Object mode shows only the selected objects, with no component selections from earlier editing.
    let mode = components::mode(g);
    if mode != ComponentMode::Object {
        for kind in components::ALL_KINDS {
            for (&node, _) in components::selected_all(g, kind).iter() {
                if let Some(m) = components::as_mesh(g, node) {
                    if !meshes.contains(&m) {
                        meshes.push(m);
                    }
                }
            }
        }
    }
    meshes
}

/// The UV Editor's soft selection state and per-UV weights for the meshes it shows. Used by the canvas to draw the
/// falloff heat map and to update it live while B is held and dragged.
pub fn uv_soft(core: &mut Core) -> Value {
    let g = &mut core.s.graph;
    let mode = components::mode(g);
    let falloff = aztek_scene::uv_soft::falloff_mode();
    // Gather each shown mesh's selected UV maps first, so Global's falloff can seed from all of them.
    let mut gathered = Vec::new();
    for m in editor_meshes(g) {
        let sel = |kind: ComponentMode| -> Vec<u32> {
            components::selected_all(g, kind)
                .iter()
                .filter(|(n, _)| components::as_mesh(g, **n) == Some(m))
                .flat_map(|(_, ids)| ids.iter().copied())
                .collect()
        };
        let sel_faces = sel(ComponentMode::Face);
        let sel_edges = sel(ComponentMode::Edge);
        let sel_points = sel(ComponentMode::Vertex);
        let sel_maps = sel(ComponentMode::Uv);
        let Some(cage) = aztek_scene::modifiers::cage(g, m) else { continue };
        let tp = aztek_scene::uv_ops::topo(&cage);
        let selected = if mode == ComponentMode::Object {
            (0..tp.maps.len() as aztek_geo::Index).collect()
        } else {
            aztek_scene::uv_soft::maps_for_selection(
                &cage,
                &tp,
                if mode == ComponentMode::Face { &sel_faces } else { &[] },
                if mode == ComponentMode::Edge { &sel_edges } else { &[] },
                if mode == ComponentMode::Vertex { &sel_points } else { &[] },
                &sel_maps,
            )
        };
        let path = components::display_path(g, m);
        gathered.push((path, cage, tp, selected));
    }
    let mut global_seeds = Vec::new();
    if falloff == "global" && aztek_scene::uv_soft::enabled() {
        for (_, cage, tp, selected) in &gathered {
            let uv = cage.corner_attrs().get::<[f32; 2]>(aztek_scene::uv_ops::UV);
            for &mp in selected {
                if let Some(p) = aztek_scene::uv_soft::map_position(tp, uv, mp) {
                    global_seeds.push(p);
                }
            }
        }
    }
    let mut meshes = Vec::new();
    for (path, cage, tp, selected) in gathered {
        let weights = aztek_scene::uv_soft::weights_maps_with(&cage, &tp, &selected, &global_seeds);
        meshes.push(json!({"path": path, "weights": weights}));
    }
    json!({
        "enabled": aztek_scene::uv_soft::enabled(),
        "radius": aztek_scene::uv_soft::uv_radius(),
        "mode": falloff,
        "colorCurve": aztek_scene::soft_select::color_curve_string(),
        "falseColor": aztek_scene::soft_select::false_color_enabled(),
        "meshes": meshes,
    })
}

/// The UV editor's view of the selected and hilited meshes: maps, faces, borders, and the components selected.
pub fn uv_data(core: &mut Core) -> Value {
    let g = &mut core.s.graph;
    let mode = components::mode(g);
    let meshes = editor_meshes(g);
    let mut out = Vec::new();
    for m in meshes {
        let Some(mut d) = aztek_scene::uv_ops::editor_data(g, m) else { continue };
        let sel = |kind| -> Vec<u32> {
            let all = components::selected_all(g, kind);
            all.iter().filter(|(n, _)| components::as_mesh(g, **n) == Some(m)).flat_map(|(_, ids)| ids.iter().copied()).collect()
        };
        d["selFaces"] = json!(sel(ComponentMode::Face));
        d["selEdges"] = json!(sel(ComponentMode::Edge));
        d["selPoints"] = json!(sel(ComponentMode::Vertex));
        d["selMaps"] = json!(sel(ComponentMode::Uv));
        out.push(d);
    }
    json!({"mode": components::mode_name(mode), "uvShell": components::is_uv_shell(g), "multi": components::is_multi(g), "meshes": out})
}

/// The Node Editor's graph: the root nodes and what's connected to them, `depth` connections out. arg is JSON:
/// {"roots": [names], "depth": n}. Node attrs: name, input, output; edges: [source, attr, destination, attr].
pub fn node_graph(core: &Core, arg: &str) -> Value {
    let g = &core.s.graph;
    let parsed: Value = serde_json::from_str(arg).unwrap_or(json!({}));
    let depth = parsed.get("depth").and_then(Value::as_i64).unwrap_or(1).max(0);
    let mut set: Vec<NodeId> = Vec::new();
    for r in parsed.get("roots").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        if let Ok(Some(id)) = g.find(r) {
            if !set.contains(&id) {
                set.push(id);
            }
            // A transform brings its shape, as the editor graphs them.
            if g.node(id).is_some_and(|n| n.ty().is_a("transform")) {
                for s in aztek_scene::dag::shapes(g, id, false) {
                    if !set.contains(&s) {
                        set.push(s);
                    }
                }
            }
        }
    }
    let conns = g.connections();
    let touches = |a: NodeId, b: NodeId, set: &[NodeId]| set.contains(&a) || set.contains(&b);
    for _ in 0..depth {
        let mut more = Vec::new();
        for (d, s) in &conns {
            if touches(d.node, s.node, &set) {
                for id in [d.node, s.node] {
                    if !set.contains(&id) && !more.contains(&id) {
                        more.push(id);
                    }
                }
            }
        }
        set.extend(more);
    }
    // Node types setNodeTypeFlag -display hides stay out, unless asked for by name.
    let roots: Vec<String> = parsed.get("roots").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    set.retain(|&id| g.node(id).is_some_and(|n| aztek_scene::sys_extra::type_displayed(&n.ty().name)) || roots.iter().any(|r| g.find(r).ok().flatten() == Some(id)));
    let nodes: Vec<Value> = set
        .iter()
        .filter_map(|&id| {
            let n = g.node(id)?;
            let attrs: Vec<Value> = n
                .ty()
                .attrs
                .iter()
                .filter(|a| !a.has(flags::HIDDEN) || conns.iter().any(|(d, s)| (d.node == id && g.attr(d).name == a.name) || (s.node == id && g.attr(s).name == a.name)))
                .map(|a| json!({"name": a.name, "input": a.has(flags::INPUT), "output": a.has(flags::OUTPUT) || !a.has(flags::INPUT)}))
                .collect();
            Some(json!({"name": g.path(id), "type": n.ty().name, "attrs": attrs}))
        })
        .collect();
    let plug_attr = |p: &PlugRef| -> String {
        let a = g.attr(p);
        if p.component >= 0 && a.ty == PlugType::Vec3 {
            a.child_names[p.component as usize].clone()
        } else if p.element >= 0 {
            format!("{}[{}]", a.name, p.element)
        } else {
            a.name.clone()
        }
    };
    let edges: Vec<Value> = conns
        .iter()
        .filter(|(d, s)| set.contains(&d.node) && set.contains(&s.node))
        .map(|(d, s)| json!([g.path(s.node), plug_attr(s), g.path(d.node), plug_attr(d)]))
        .collect();
    json!({"nodes": nodes, "edges": edges})
}

/// Tables for the General Editors. arg is JSON with "what":
/// spreadSheet: the selection's keyable and shape attributes; skinWeights: weights of the selected vertices per influence;
/// connections: {"node"}'s attributes both ways; hypergraph: the DAG as nodes and parents; namespaces: names with a colon.
pub fn editors(core: &mut Core, arg: &str) -> Value {
    let parsed: Value = serde_json::from_str(arg).unwrap_or(json!({}));
    let what = parsed.get("what").and_then(Value::as_str).unwrap_or("");
    let g = &core.s.graph;
    match what {
        "spreadSheet" => {
            let rows: Vec<Value> = g
                .selection()
                .iter()
                .map(|&id| {
                    let shapes = aztek_scene::dag::shapes(g, id, false);
                    json!({"node": g.path(id), "channels": channels(g, id, false), "shape": shapes.first().map(|&s| channels(g, s, true)).unwrap_or_default()})
                })
                .collect();
            Value::Array(rows)
        }
        "hypergraph" => {
            let mut out = Vec::new();
            for id in g.nodes() {
                let Some(n) = g.node(id) else { continue };
                if !n.ty().dag {
                    continue;
                }
                let p = g.parent(id);
                out.push(json!({"name": n.name(), "path": g.path(id), "type": n.ty().name, "parent": if p == NO_NODE { Value::Null } else { json!(g.path(p)) }, "selected": g.selection().contains(&id)}));
            }
            Value::Array(out)
        }
        "namespaces" => {
            let mut names = std::collections::BTreeMap::<String, i64>::new();
            for id in g.nodes() {
                if let Some(n) = g.node(id) {
                    if let Some((ns, _)) = n.name().rsplit_once(':') {
                        *names.entry(ns.to_string()).or_default() += 1;
                    }
                }
            }
            json!(names)
        }
        _ => Value::Null,
    }
}
