//! shadingNetworkCompare: compares the shading networks behind two nodes. Making a comparison gives back its name; it
//! is then asked whether the networks are the same (-query -equivalent), which nodes make up each (-query -network1,
//! -network2), and deleted (-delete).
//!
//! A network is the node and what feeds it, followed through connections, and with -upstreamOnly off also what it
//! feeds. Two networks are the same when, walked the same way from each, the nodes have the same types and are
//! connected through the same attributes; with -byValue (on by default) their attributes that aren't connected also
//! hold the same values, and with -byName their names are the same too.

use std::collections::BTreeMap;
use std::sync::Mutex;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, CommandError, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Value};

struct Comparison {
    network1: Vec<String>,
    network2: Vec<String>,
    equivalent: bool,
}

static COMPARISONS: Mutex<BTreeMap<String, Comparison>> = Mutex::new(BTreeMap::new());

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

fn asked(a: &Args) -> Vec<String> {
    a.get("queried").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

fn on(a: &Args, k: &str, def: bool) -> bool {
    a.get(k).filter(|v| !v.is_null()).map_or(def, |v| v.as_bool().unwrap_or(v.as_f64().is_some_and(|x| x != 0.0)))
}

/// A node's connections as (this node's attribute, the other node, its attribute), sources first when `upstream`.
fn links(s: &mut Session, node: &str, upstream: bool) -> Vec<(String, String, String)> {
    let flags = if upstream { json!({"args": [node], "source": true, "destination": false, "connections": true, "plugs": true}) } else { json!({"args": [node], "source": false, "destination": true, "connections": true, "plugs": true}) };
    let list = s.run("listConnections", flags).map(|v| strings(&v)).unwrap_or_default();
    let mut out = Vec::new();
    for pair in list.chunks(2) {
        let [mine, theirs] = pair else { continue };
        let attr = mine.split_once('.').map_or(String::new(), |x| x.1.to_string());
        let Some((other, other_attr)) = theirs.split_once('.') else { continue };
        out.push((attr, other.to_string(), other_attr.to_string()));
    }
    out.sort();
    out
}

/// The nodes of a network in the order they are met, with each one's signature: type, name, its links by attribute
/// and the place in the order of the node at the other end, and its values.
fn walk(s: &mut Session, root: &str, upstream_only: bool, by_value: bool, by_name: bool) -> (Vec<String>, Vec<String>) {
    let mut order: Vec<String> = vec![root.to_string()];
    let mut i = 0;
    let mut edges: Vec<Vec<(String, String, String)>> = Vec::new();
    while i < order.len() {
        let n = order[i].clone();
        let mut e = links(s, &n, true);
        if !upstream_only {
            e.extend(links(s, &n, false));
        }
        for (_, other, _) in &e {
            if !order.contains(other) {
                order.push(other.clone());
            }
        }
        edges.push(e);
        i += 1;
    }
    let mut sigs = Vec::new();
    for (k, n) in order.iter().enumerate() {
        let ty = s.run("nodeType", json!({"args": [n]})).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        let mut sig = ty;
        if by_name {
            sig.push_str(&format!(" name={n}"));
        }
        let mut connected: Vec<String> = Vec::new();
        for (attr, other, other_attr) in &edges[k] {
            let at = order.iter().position(|x| x == other).unwrap_or(usize::MAX);
            sig.push_str(&format!(" {attr}<{at}.{other_attr}>"));
            connected.push(attr.clone());
        }
        if by_value {
            let attrs = s.run("listAttr", json!({"args": [n], "scalar": true, "write": true, "settable": true})).map(|v| strings(&v)).unwrap_or_default();
            for at in attrs {
                if connected.iter().any(|c| *c == at || c.starts_with(&format!("{at}."))) || at == "binMembership" {
                    continue;
                }
                if let Ok(v) = s.run("getAttr", json!({"args": [format!("{n}.{at}")]})) {
                    sig.push_str(&format!(" {at}={v}"));
                }
            }
        }
        sigs.push(sig);
    }
    (order, sigs)
}

fn compare(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    if a.bool("query") {
        let Some(name) = names.first() else { fail!("shadingNetworkCompare: name the comparison to query") };
        let all = COMPARISONS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(c) = all.get(name) else { fail!("shadingNetworkCompare: no comparison named {name}") };
        return Ok(match asked(a).first().map(String::as_str) {
            Some("equivalent") => json!(c.equivalent),
            Some("network1") => json!(c.network1),
            Some("network2") => json!(c.network2),
            Some(o) => fail!("shadingNetworkCompare: -{o} can't be queried."),
            None => fail!("shadingNetworkCompare: name the flag to query."),
        });
    }
    if a.bool("delete") {
        let Some(name) = names.first() else { fail!("shadingNetworkCompare: name the comparison to delete") };
        if COMPARISONS.lock().unwrap_or_else(|e| e.into_inner()).remove(name).is_none() {
            fail!("shadingNetworkCompare: no comparison named {name}");
        }
        return Ok(Value::Null);
    }
    let [first, second] = names.as_slice() else { fail!("shadingNetworkCompare: name the two nodes to compare") };
    for n in [first, second] {
        let there = s.run("objExists", json!({"args": [n]})).ok().and_then(|v| v.as_bool()).unwrap_or(false);
        if !there {
            return Err(CommandError::new(format!("shadingNetworkCompare: no object named {n}")));
        }
    }
    let upstream = on(a, "upstreamOnly", true);
    let by_value = on(a, "byValue", true);
    let by_name = on(a, "byName", false);
    let (n1, s1) = walk(s, first, upstream, by_value, by_name);
    let (n2, s2) = walk(s, second, upstream, by_value, by_name);
    let mut all = COMPARISONS.lock().unwrap_or_else(|e| e.into_inner());
    let mut k = 1;
    while all.contains_key(&format!("shadingNetworkCompare{k}")) {
        k += 1;
    }
    let name = format!("shadingNetworkCompare{k}");
    all.insert(name.clone(), Comparison { network1: n1, network2: n2, equivalent: s1 == s2 });
    Ok(json!(name))
}

pub fn register(s: &mut Session) {
    let b = ArgType::Bool;
    s.register(
        CommandDef::new("shadingNetworkCompare", "Compare the shading networks behind two nodes; gives back the comparison, which -q -equivalent, -network1 and -network2 then ask about and -delete removes.", compare)
            .undoable(false)
            .positional("two nodes, or a comparison")
            .flag(f("query", "q", b, "Query mode."))
            .flag(f("queried", "", ArgType::List, "Flags asked about in query mode."))
            .flag(f("byName", "nam", b, "The nodes' names must match too (off)."))
            .flag(f("byValue", "val", b, "Attributes that aren't connected must hold the same values (on)."))
            .flag(f("upstreamOnly", "up", b, "Only what feeds the nodes (on); off, what they feed as well."))
            .flag(f("equivalent", "eq", b, "Query: whether the networks are the same."))
            .flag(f("network1", "n1", b, "Query: the first network's nodes."))
            .flag(f("network2", "n2", b, "Query: the second network's nodes."))
            .flag(f("delete", "", b, "Remove the comparison.")),
    );
}
