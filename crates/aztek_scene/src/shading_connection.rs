//! shadingConnection and the Attribute Editor's Ignore when Rendering: a connection a render does as if it weren't there,
//! while it stays in the scene. The attribute then has its default, as the reference renders it.
//!
//! The ignored attributes of a node are named in a hidden string of its own, so undo, duplicating and saving keep them.
use std::collections::HashMap;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use serde_json::{json, Value};

use crate::graph::Graph;
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue};
use crate::session::Session;

type Cmd = CommandDef<Session>;

/// The hidden attribute, on nodes that have ignored a connection.
const ATTR: &str = "aztekIgnoredConnections";

fn names(g: &Graph, id: NodeId) -> Vec<String> {
    let Some(n) = g.node(id) else { return Vec::new() };
    let Some(i) = n.ty().attr_index(ATTR) else { return Vec::new() };
    match n.value(i) {
        PlugValue::String(s) => s.split_whitespace().map(str::to_string).collect(),
        _ => Vec::new(),
    }
}

/// A plug's name on its node.
fn own_name(g: &Graph, p: &PlugRef) -> String {
    let full = g.plug_name(p);
    full.split_once('.').map(|(_, a)| a.to_string()).unwrap_or_default()
}

/// Whether renders ignore what is connected to the plug. False for one with nothing connected.
pub fn is_ignored(g: &Graph, p: &PlugRef) -> bool {
    g.source(p).is_some() && names(g, p.node).contains(&own_name(g, p))
}

/// Has renders ignore a connected plug's connection, or not.
pub fn set_ignored(g: &mut Graph, p: PlugRef, on: bool) -> CmdResult<()> {
    let mut list = names(g, p.node);
    let name = own_name(g, &p);
    if list.contains(&name) == on {
        return Ok(());
    }
    if on {
        list.push(name);
    } else {
        list.retain(|n| *n != name);
    }
    let i = match g.node(p.node).and_then(|n| n.ty().attr_index(ATTR)) {
        Some(i) => i,
        None => g.add_attr(p.node, AttrDef { name: ATTR.into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN | flags::USER, ..Default::default() })?,
    };
    g.set_value(PlugRef::new(p.node, i as i32), PlugValue::String(list.join(" ")))?;
    Ok(())
}

/// Every connected plug whose connection renders ignore, with the default it has instead.
pub fn ignored(g: &Graph) -> HashMap<PlugRef, PlugValue> {
    let mut out = HashMap::new();
    let ids: Vec<NodeId> = g.connections().iter().map(|(d, _)| d.node).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    for id in ids {
        let list = names(g, id);
        if list.is_empty() {
            continue;
        }
        let path = g.path(id);
        for name in list {
            let Ok(p) = g.plug(&format!("{path}.{name}")) else { continue };
            if g.source(&p).is_none() {
                continue;
            }
            let v = g.attr(&p).default_value.clone();
            let v = match (&v, p.component) {
                (PlugValue::Vec3(v), k @ 0..=2) => PlugValue::Float(v[k as usize]),
                _ => v,
            };
            out.insert(p, v);
        }
    }
    out
}

fn shading_connection(s: &mut Session, a: &Args) -> CmdResult {
    let g = &mut s.graph;
    let plugs = a.named();
    let Some(first) = plugs.first() else { fail!("name an attribute") };
    let asked = a.get("queried").and_then(Value::as_array).is_some_and(|q| q.iter().any(|x| x == "connectionState"));
    if a.bool("query") {
        if !asked && !a.bool("connectionState") {
            fail!("shadingConnection -query needs -connectionState");
        }
        return Ok(json!(!is_ignored(g, &g.plug(first)?)));
    }
    if !a.has("connectionState") {
        fail!("shadingConnection needs -connectionState");
    }
    let on = a.bool("connectionState");
    for name in &plugs {
        let p = g.plug(name)?;
        if !on && g.source(&p).is_none() {
            fail!("{name} has no connection to ignore");
        }
        set_ignored(g, p, !on)?;
    }
    Ok(Value::Null)
}

pub fn register(c: &mut Commands<Session>) {
    c.register(
        crate::system_cmds::q_flags(Cmd::new("shadingConnection", "Turn the connection to an attribute off for rendering, or on again: Ignore when Rendering. The connection stays; a render gives the attribute its default.", shading_connection))
            .positional("the connected attributes")
            .flag(FlagDef::new("connectionState", "cs", ArgType::Bool, Value::Null, "Whether renders follow the connection.")),
    );
}
