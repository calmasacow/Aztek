//! Attribute patterns: named sets of attribute definitions, made from JSON (createAttrPatterns), listed
//! (listAttrPatterns), deleted (deleteAttrPattern) and applied to a node type as extension attributes or to the selected
//! nodes as dynamic ones (applyAttrPattern).
//!
//! A JSON definition is a list of patterns (or one), each {"name": ..., "attributes": [...]}. An attribute has "name"
//! and "attributeType" (addAttr's types: bool, long, short, byte, enum, float, double, doubleLinear, doubleAngle,
//! message, float3, double3, compound and the rest, or "string" for a string attribute), and optionally "shortName",
//! "niceName", "defaultValue", "min", "max", "softMin", "softMax", "enumNames" (a list or "a:b:c"), "keyable",
//! "hidden", "storable", "readable", "writable" and, for a compound, "children" in the same form.

use std::sync::Mutex;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, CommandError, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Map, Value};

struct Pattern {
    name: String,
    kind: String,
    attributes: Vec<Value>,
}

static PATTERNS: Mutex<Vec<Pattern>> = Mutex::new(Vec::new());

fn with<R>(f: impl FnOnce(&mut Vec<Pattern>) -> R) -> R {
    f(&mut PATTERNS.lock().unwrap_or_else(|e| e.into_inner()))
}

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

fn err(msg: impl Into<String>) -> CommandError {
    CommandError::new(msg)
}

fn read_patterns(text: &str) -> Result<Vec<Pattern>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("the definition isn't valid JSON: {e}"))?;
    let list = match v {
        Value::Array(a) => a,
        o @ Value::Object(_) => vec![o],
        _ => return Err("the definition is neither a pattern nor a list of them".into()),
    };
    let mut out = Vec::new();
    for p in list {
        let Some(name) = p.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else {
            return Err("a pattern has no name".into());
        };
        let attributes = p.get("attributes").and_then(Value::as_array).cloned().unwrap_or_default();
        for a in &attributes {
            check_attribute(a).map_err(|e| format!("pattern {name}: {e}"))?;
        }
        out.push(Pattern { name: name.to_string(), kind: "json".into(), attributes });
    }
    Ok(out)
}

fn check_attribute(a: &Value) -> Result<(), String> {
    let Some(name) = a.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else {
        return Err("an attribute has no name".into());
    };
    if a.get("attributeType").and_then(Value::as_str).is_none() {
        return Err(format!("attribute {name} has no attributeType"));
    }
    for c in a.get("children").and_then(Value::as_array).into_iter().flatten() {
        check_attribute(c)?;
    }
    Ok(())
}

fn create(_s: &mut Session, a: &Args) -> CmdResult {
    let kind = a.string("patternType", "json");
    if kind != "json" {
        fail!("createAttrPatterns: pattern type '{kind}' isn't known; json is.");
    }
    let text = match (a.get("patternFile").and_then(Value::as_str), a.get("patternDefinition").and_then(Value::as_str)) {
        (Some(file), _) => std::fs::read_to_string(file).map_err(|e| err(format!("createAttrPatterns: can't read {file}: {e}")))?,
        (None, Some(def)) => def.to_string(),
        (None, None) => fail!("createAttrPatterns: give -patternFile or -patternDefinition."),
    };
    let made = read_patterns(&text).map_err(|e| err(format!("createAttrPatterns: {e}")))?;
    let names: Vec<String> = made.iter().map(|p| p.name.clone()).collect();
    with(|all| {
        for p in made {
            all.retain(|q| q.name != p.name);
            all.push(p);
        }
    });
    Ok(json!(names))
}

fn describe(a: &Value, depth: usize, out: &mut Vec<String>) {
    let name = a.get("name").and_then(Value::as_str).unwrap_or("");
    let ty = a.get("attributeType").and_then(Value::as_str).unwrap_or("");
    out.push(format!("{}{name} ({ty})", "    ".repeat(depth)));
    for c in a.get("children").and_then(Value::as_array).into_iter().flatten() {
        describe(c, depth + 1, out);
    }
}

fn list(_s: &mut Session, a: &Args) -> CmdResult {
    let kind = a.get("patternType").and_then(Value::as_str).map(str::to_string);
    let verbose = a.bool("verbose");
    Ok(with(|all| {
        let mut out = Vec::new();
        for p in all.iter().filter(|p| kind.as_ref().is_none_or(|k| *k == p.kind)) {
            if verbose {
                out.push(format!("Pattern {} ({})", p.name, p.kind));
                for at in &p.attributes {
                    describe(at, 1, &mut out);
                }
            } else {
                out.push(p.name.clone());
            }
        }
        json!(out)
    }))
}

fn delete(_s: &mut Session, a: &Args) -> CmdResult {
    let kind = a.get("patternType").and_then(Value::as_str).map(str::to_string);
    if a.bool("allPatterns") {
        let gone = with(|all| {
            let gone: Vec<String> = all.iter().filter(|p| kind.as_ref().is_none_or(|k| *k == p.kind)).map(|p| p.name.clone()).collect();
            all.retain(|p| !gone.contains(&p.name));
            gone
        });
        return Ok(json!(gone.join(" ")));
    }
    let Some(name) = a.get("patternName").and_then(Value::as_str).map(str::to_string) else {
        fail!("deleteAttrPattern: give -patternName or -allPatterns.")
    };
    let found = with(|all| {
        let before = all.len();
        all.retain(|p| p.name != name || kind.as_ref().is_some_and(|k| *k != p.kind));
        before != all.len()
    });
    if !found {
        fail!("deleteAttrPattern: no pattern named '{name}'.");
    }
    Ok(json!(name))
}

/// The flags addAttr and addExtension both take for one attribute of a pattern.
fn attr_flags(a: &Value, parent: Option<&str>) -> Map<String, Value> {
    let mut m = Map::new();
    let s = |k: &str| a.get(k).and_then(Value::as_str);
    m.insert("longName".into(), json!(s("name").unwrap_or("")));
    if let Some(v) = s("shortName") {
        m.insert("shortName".into(), json!(v));
    }
    if let Some(v) = s("niceName") {
        m.insert("niceName".into(), json!(v));
    }
    let ty = s("attributeType").unwrap_or("double");
    if ty == "string" {
        m.insert("dataType".into(), json!("string"));
    } else {
        m.insert("attributeType".into(), json!(ty));
    }
    if let Some(p) = parent {
        m.insert("parent".into(), json!(p));
    }
    if let Some(kids) = a.get("children").and_then(Value::as_array) {
        m.insert("numberOfChildren".into(), json!(kids.len()));
    }
    for (key, flag) in [("defaultValue", "defaultValue"), ("min", "minValue"), ("max", "maxValue"), ("softMin", "softMinValue"), ("softMax", "softMaxValue")] {
        if let Some(v) = a.get(key).and_then(Value::as_f64) {
            m.insert(flag.into(), json!(v));
        }
    }
    match a.get("enumNames") {
        Some(Value::String(t)) => {
            m.insert("enumName".into(), json!(t));
        }
        Some(Value::Array(v)) => {
            let names: Vec<String> = v.iter().filter_map(Value::as_str).map(str::to_string).collect();
            m.insert("enumName".into(), json!(names.join(":")));
        }
        _ => {}
    }
    for key in ["keyable", "hidden", "storable", "readable", "writable"] {
        if let Some(v) = a.get(key).and_then(Value::as_bool) {
            m.insert(key.into(), json!(v));
        }
    }
    m
}

/// Adds one attribute and its children, parents first, through addExtension on a type or addAttr on a node.
fn add_tree(s: &mut Session, a: &Value, parent: Option<&str>, target: &Target) -> Result<(), CommandError> {
    let mut flags = attr_flags(a, parent);
    match target {
        Target::Type(t) => {
            flags.insert("nodeType".into(), json!(t));
            s.run("addExtension", Value::Object(flags))?;
        }
        Target::Node(n) => {
            flags.insert("args".into(), json!([n]));
            s.run("addAttr", Value::Object(flags))?;
        }
    }
    let name = a.get("name").and_then(Value::as_str).unwrap_or("").to_string();
    for c in a.get("children").and_then(Value::as_array).into_iter().flatten() {
        add_tree(s, c, Some(&name), target)?;
    }
    Ok(())
}

enum Target {
    Type(String),
    Node(String),
}

fn apply(s: &mut Session, a: &Args) -> CmdResult {
    let Some(name) = a.get("patternName").and_then(Value::as_str).map(str::to_string) else { fail!("applyAttrPattern: give -patternName.") };
    let Some(attributes) = with(|all| all.iter().find(|p| p.name == name).map(|p| p.attributes.clone())) else {
        fail!("applyAttrPattern: no pattern named '{name}'.")
    };
    let targets: Vec<Target> = match a.get("nodeType").and_then(Value::as_str) {
        Some(t) => vec![Target::Type(t.to_string())],
        None => {
            let picked = s.run("ls", json!({"selection": true}))?;
            picked.as_array().into_iter().flatten().filter_map(Value::as_str).map(|n| Target::Node(n.to_string())).collect()
        }
    };
    if targets.is_empty() {
        fail!("applyAttrPattern: give -nodeType, or select the nodes.");
    }
    for t in &targets {
        for at in &attributes {
            add_tree(s, at, None, t).map_err(|e| err(format!("applyAttrPattern: {e}")))?;
        }
    }
    Ok(json!(targets.len()))
}

pub fn register(s: &mut Session) {
    let st = ArgType::String;
    let b = ArgType::Bool;
    s.register(
        CommandDef::new("createAttrPatterns", "Makes attribute patterns from a JSON file or text; gives back their names. A pattern of a name already there replaces it.", create)
            .undoable(false)
            .flag(f("patternType", "pt", st, "The definition's format: json (the default)."))
            .flag(f("patternFile", "pf", st, "The file holding the definition."))
            .flag(f("patternDefinition", "pd", st, "The definition itself.")),
    );
    s.register(
        CommandDef::new("listAttrPatterns", "The attribute patterns there are, of one -patternType or all; -verbose lists their attributes too.", list)
            .undoable(false)
            .flag(f("patternType", "pt", st, "Only patterns of this format."))
            .flag(f("verbose", "v", b, "Each pattern with its attributes, a line each.")),
    );
    s.register(
        CommandDef::new("deleteAttrPattern", "Deletes the attribute pattern named, or all of them (of one -patternType); gives back the names.", delete)
            .undoable(false)
            .flag(f("allPatterns", "all", b, "Every pattern."))
            .flag(f("patternName", "pn", st, "The pattern."))
            .flag(f("patternType", "pt", st, "Only patterns of this format.")),
    );
    s.register(
        CommandDef::new("applyAttrPattern", "Adds a pattern's attributes to every node of -nodeType (as extension attributes), or to the selected nodes; gives back how many types or nodes.", apply)
            .flag(f("patternName", "pn", st, "The pattern."))
            .flag(f("nodeType", "nt", st, "The node type; with none, the selected nodes.")),
    );
}
