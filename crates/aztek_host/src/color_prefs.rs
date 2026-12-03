//! colorManagementPrefs: the scene's colour management as defaultColorMgtGlobals holds it (on or off, the config, the
//! rendering space, the view transform, the output transforms for rendering and playblasts), and what the config
//! offers (its colour spaces, displays, views and view transforms). With the built-in config the names are the
//! reference's where it has one for a space, display or view. The settings that are not the scene's (the policy file,
//! colour managing pots and all nodes, OCIO rules, popups on error) are kept for the session; -exportPolicy writes the
//! scene's settings and those to a file in Aztek's own format and -loadPolicy reads one back.

use std::cell::RefCell;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, FlagDef};
use aztek_render::color::{self, Settings};
use aztek_scene::Session;
use serde_json::{json, Map, Value};

type Cmd = CommandDef<Session>;

const GLOBALS: &str = aztek_scene::color_mgt::GLOBALS;

thread_local! {
    /// The settings that are not the scene's, by flag.
    static HELD: RefCell<Map<String, Value>> = RefCell::new(Map::new());
}

fn held(key: &str) -> Value {
    HELD.with(|h| h.borrow().get(key).cloned()).unwrap_or_else(|| match key {
        "policyFileName" => json!(""),
        "colorManagePots" | "popupOnError" | "ocioRulesEnabled" => json!(true),
        _ => json!(false),
    })
}

fn truth(v: &Value) -> bool {
    v.as_bool().unwrap_or_else(|| v.as_f64().is_some_and(|x| x != 0.0) || v.as_str().is_some_and(|s| matches!(s, "true" | "on" | "yes" | "1")))
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        o => o.to_string(),
    }
}

fn get(s: &mut Session, attr: &str) -> Value {
    s.run("getAttr", json!({"args": [format!("{GLOBALS}.{attr}")]})).unwrap_or(Value::Null)
}

fn set(s: &mut Session, attr: &str, v: Value) -> CmdResult {
    let call = if v.is_string() { json!({"args": [format!("{GLOBALS}.{attr}"), v], "type": "string"}) } else { json!({"args": [format!("{GLOBALS}.{attr}"), v]}) };
    s.run("setAttr", call)
}

fn get_s(s: &mut Session, attr: &str, fallback: &str) -> String {
    let v = text(&get(s, attr));
    if v.is_empty() { fallback.to_string() } else { v }
}

/// The output flags' attributes for the renderer, or for playblasts with -outputTarget playblast.
fn output_attr(a: &Args, flag: &str) -> &'static str {
    let playblast = a.get("outputTarget").is_some_and(|v| text(v) == "playblast");
    match (flag, playblast) {
        ("outputTransformEnabled", false) => "outputTransformEnabled",
        ("outputTransformEnabled", true) => "playblastOutputTransformEnabled",
        ("outputTransformName", false) => "outputTransformName",
        ("outputTransformName", true) => "playblastOutputTransformName",
        ("outputUseViewTransform", false) => "outputUseViewTransform",
        ("outputUseViewTransform", true) => "playblastOutputUseViewTransform",
        ("outputTransformUseColorConversion", false) => "outputTransformUseColorConversion",
        _ => "playblastOutputTransformUseColorConversion",
    }
}

/// Every attribute a flag stands for: (flag, attribute, boolean).
const SCENE: &[(&str, &str, bool)] = &[
    ("cmEnabled", "cmEnabled", true),
    ("cmConfigFileEnabled", "configFileEnabled", true),
    ("configFilePath", "configFilePath", false),
    ("renderingSpaceName", "workingSpaceName", false),
    ("viewTransformName", "viewTransformName", false),
    ("displayName", "displayName", false),
    ("viewName", "viewName", false),
    ("defaultInputSpaceName", "defaultInputSpaceName", false),
];

const OUTPUT: &[(&str, bool)] = &[("outputTransformEnabled", true), ("outputTransformName", false), ("outputUseViewTransform", true), ("outputTransformUseColorConversion", true)];

const HELD_FLAGS: &[&str] = &["policyFileName", "colorManagePots", "colorManageAllNodes", "ocioRulesEnabled", "popupOnError", "inhibitEvents"];

/// What a scene's globals mean when an attribute is empty: the reference's defaults.
fn scene_value(s: &mut Session, flag: &str) -> Value {
    let d = Settings::default();
    match flag {
        "cmEnabled" => json!(truth(&get(s, "cmEnabled"))),
        "cmConfigFileEnabled" => json!(truth(&get(s, "configFileEnabled"))),
        "configFilePath" => json!(get_s(s, "configFilePath", "")),
        "renderingSpaceName" => json!(get_s(s, "workingSpaceName", &d.rendering_space)),
        "viewTransformName" => json!(get_s(s, "viewTransformName", &d.view_transform)),
        "displayName" => json!(get_s(s, "displayName", &d.display)),
        "viewName" => json!(get_s(s, "viewName", &d.view)),
        "defaultInputSpaceName" => json!(get_s(s, "defaultInputSpaceName", "sRGB")),
        _ => Value::Null,
    }
}

fn management(s: &mut Session) -> std::sync::Arc<color::Management> {
    aztek_scene::color_mgt::sync(&mut s.graph)
}

/// The scene's colour management back to a new scene's.
fn restore_defaults(s: &mut Session) -> CmdResult {
    let d = Settings::default();
    for (attr, v) in [
        ("cmEnabled", json!(true)),
        ("configFileEnabled", json!(false)),
        ("configFilePath", json!("")),
        ("workingSpaceName", json!(d.rendering_space)),
        ("viewTransformName", json!(d.view_transform)),
        ("displayName", json!(d.display)),
        ("viewName", json!(d.view)),
        ("outputTransformEnabled", json!(false)),
        ("outputUseViewTransform", json!(true)),
        ("outputTransformName", json!("")),
        ("playblastOutputTransformEnabled", json!(true)),
        ("playblastOutputUseViewTransform", json!(true)),
    ] {
        set(s, attr, v)?;
    }
    HELD.with(|h| h.borrow_mut().clear());
    Ok(Value::Null)
}

/// The settings a policy file holds: the scene's and the held ones, by flag.
fn policy(s: &mut Session) -> Map<String, Value> {
    let mut m = Map::new();
    for (flag, _, _) in SCENE {
        m.insert(flag.to_string(), scene_value(s, flag));
    }
    for (flag, boolean) in OUTPUT {
        for target in ["renderer", "playblast"] {
            let attr = output_attr(&Args { positional: Vec::new(), flags: Map::from_iter([("outputTarget".to_string(), json!(target))]) }, flag);
            let v = get(s, attr);
            m.insert(attr.to_string(), if *boolean { json!(truth(&v)) } else { json!(text(&v)) });
        }
    }
    for k in HELD_FLAGS.iter().filter(|k| **k != "inhibitEvents") {
        m.insert(k.to_string(), held(k));
    }
    m
}

fn apply_policy(s: &mut Session, m: &Map<String, Value>) -> CmdResult {
    for (flag, attr, _) in SCENE {
        if let Some(v) = m.get(*flag) {
            set(s, attr, v.clone())?;
        }
    }
    for (k, v) in m {
        if k.contains("utputTransform") || k.contains("utputUseViewTransform") {
            set(s, k, v.clone())?;
        }
        if HELD_FLAGS.contains(&k.as_str()) {
            HELD.with(|h| h.borrow_mut().insert(k.clone(), v.clone()));
        }
    }
    Ok(Value::Null)
}

fn query(s: &mut Session, a: &Args, key: &str) -> CmdResult {
    if let Some((_, _, _)) = SCENE.iter().find(|(f, _, _)| *f == key) {
        return Ok(scene_value(s, key));
    }
    if let Some((flag, boolean)) = OUTPUT.iter().find(|(f, _)| *f == key) {
        let v = get(s, output_attr(a, flag));
        return Ok(if *boolean { json!(truth(&v)) } else { json!(text(&v)) });
    }
    if HELD_FLAGS.contains(&key) {
        return Ok(held(key));
    }
    let m = management(s);
    Ok(match key {
        "outputTarget" => json!(a.get("outputTarget").map(text).unwrap_or_else(|| "renderer".into())),
        "renderingSpaceNames" => json!(m.spaces().into_iter().filter(|x| x.rendering).map(|x| x.name).collect::<Vec<_>>()),
        "inputSpaceNames" => json!(m.spaces().into_iter().map(|x| x.name).collect::<Vec<_>>()),
        "inputSpaceFamilies" => {
            let mut f: Vec<String> = Vec::new();
            for x in m.spaces() {
                if !f.contains(&x.family) {
                    f.push(x.family);
                }
            }
            json!(f)
        }
        "inputSpaceDescription" => {
            let name = a.get("inputSpaceDescription").filter(|v| v.is_string()).map(text).unwrap_or_default();
            json!(m.spaces().into_iter().find(|x| x.name == name).map(|x| x.description).unwrap_or_default())
        }
        "displayNames" => json!(m.displays()),
        "viewNames" => {
            let d = a.get("displayName").filter(|v| v.is_string()).map(text).unwrap_or_default();
            json!(m.views(&d))
        }
        "viewTransformNames" | "viewDisplayNames" => json!(m.view_transforms()),
        "outputTransformNames" => {
            let mut v = m.view_transforms();
            v.extend(m.spaces().into_iter().filter(|x| !x.data).map(|x| x.name));
            json!(v)
        }
        "colorManagementSDKVersion" => json!("2.4"),
        "configFileVersion" => json!(m.config_version()),
        "ociov2Enabled" => json!(true),
        // The scene's settings as it was opened: Aztek keeps the settings it has now.
        "loadedRenderingSpaceName" => scene_value(s, "renderingSpaceName"),
        "loadedViewTransformName" => scene_value(s, "viewTransformName"),
        "loadedDisplayName" => scene_value(s, "displayName"),
        "loadedViewName" => scene_value(s, "viewName"),
        "loadedDefaultInputSpaceName" => scene_value(s, "defaultInputSpaceName"),
        "loadedOutputTransformName" => json!(text(&get(s, "outputTransformName"))),
        "colorManagedNodes" | "missingColorSpaceNodes" => {
            let nodes: Vec<String> = s.run("ls", json!({})).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
            let names: Vec<String> = m.spaces().into_iter().map(|x| x.name).collect();
            let mut out = Vec::new();
            for n in nodes {
                let has = s.run("attributeQuery", json!({"args": ["colorSpace"], "node": n, "exists": true})).ok().is_some_and(|v| truth(&v));
                if !has {
                    continue;
                }
                if key == "missingColorSpaceNodes" {
                    let cs = text(&s.run("getAttr", json!({"args": [format!("{n}.colorSpace")]})).unwrap_or(Value::Null));
                    if cs.is_empty() || names.contains(&cs) || m.space_name(&cs).is_some() {
                        continue;
                    }
                }
                out.push(n);
            }
            json!(out)
        }
        "equalsToPolicyFile" => {
            let file = a.get("equalsToPolicyFile").filter(|v| v.is_string()).map(text).unwrap_or_default();
            let Ok(t) = std::fs::read_to_string(&file) else { fail!("colorManagementPrefs: cannot read {file}.") };
            let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(&t) else { fail!("colorManagementPrefs: {file} is not a policy file.") };
            json!(saved == policy(s))
        }
        _ => fail!("colorManagementPrefs: -q -{key} is not something it answers."),
    })
}

fn command(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        let asked: Vec<String> = a.get("queried").and_then(Value::as_array).map(|q| q.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
        let key = asked.into_iter().find(|k| k != "outputTarget").or_else(|| a.flags.keys().find(|k| !matches!(k.as_str(), "query" | "queried" | "outputTarget")).cloned());
        let Some(key) = key else { fail!("colorManagementPrefs: name what to ask about.") };
        return query(s, a, &key);
    }
    if a.bool("restoreDefaults") {
        restore_defaults(s)?;
    }
    if let Some(file) = a.get("loadPolicy").map(text) {
        let Ok(t) = std::fs::read_to_string(&file) else { fail!("colorManagementPrefs: cannot read {file}.") };
        let Ok(Value::Object(m)) = serde_json::from_str::<Value>(&t) else { fail!("colorManagementPrefs: {file} is not a policy file.") };
        apply_policy(s, &m)?;
    }
    if let Some(t) = a.get("outputTarget").map(text) {
        if t != "renderer" && t != "playblast" {
            fail!("colorManagementPrefs: -outputTarget is renderer or playblast, not {t}.");
        }
    }
    for (flag, attr, boolean) in SCENE {
        if let Some(v) = a.get(flag) {
            set(s, attr, if *boolean { json!(truth(v)) } else { json!(text(v)) })?;
        }
    }
    // A view transform named as "view (display)" sets the display and view too.
    if let Some(vt) = a.get("viewTransformName").map(text) {
        if !a.has("displayName") && !a.has("viewName") {
            let (d, v) = color::split_view_transform(&vt);
            set(s, "displayName", json!(d))?;
            set(s, "viewName", json!(if d.is_empty() { String::new() } else { v }))?;
        }
    }
    for (flag, boolean) in OUTPUT {
        if let Some(v) = a.get(flag) {
            set(s, output_attr(a, flag), if *boolean { json!(truth(v)) } else { json!(text(v)) })?;
        }
    }
    for k in HELD_FLAGS {
        if let Some(v) = a.get(k) {
            let v = if *k == "policyFileName" { json!(text(v)) } else { json!(truth(v)) };
            HELD.with(|h| h.borrow_mut().insert(k.to_string(), v));
        }
    }
    if let Some(file) = a.get("exportPolicy").map(text) {
        let text = serde_json::to_string_pretty(&Value::Object(policy(s))).unwrap_or_default();
        if let Err(e) = std::fs::write(&file, text) {
            fail!("colorManagementPrefs: cannot write {file}: {e}");
        }
    }
    // Put what changed in force now, for the views and renders that follow.
    management(s);
    Ok(Value::Null)
}

fn f(n: &str, sh: &str, ty: ArgType) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, "")
}

pub fn register(s: &mut Session) {
    let mut c = Cmd::new(
        "colorManagementPrefs",
        "The scene's colour management: -cmEnabled, -cmConfigFileEnabled, -configFilePath, -renderingSpaceName, -viewTransformName (or -displayName and -viewName), the output transform flags for the renderer or, with -outputTarget playblast, playblasts. -q lists what the config offers: -renderingSpaceNames, -inputSpaceNames, -displayNames, -viewNames, -viewTransformNames, -outputTransformNames.",
        command,
    )
    .undoable(true);
    for (n, sh) in [
        ("cmEnabled", "cme"),
        ("cmConfigFileEnabled", "cfe"),
        ("outputTransformEnabled", "ote"),
        ("outputUseViewTransform", "ovt"),
        ("outputTransformUseColorConversion", "otc"),
        ("colorManagePots", "cmp"),
        ("colorManageAllNodes", "cma"),
        ("ocioRulesEnabled", "ore"),
        ("popupOnError", "poe"),
        ("inhibitEvents", "ie"),
        ("refresh", "rfr"),
        ("restoreDefaults", "rde"),
        ("query", "q"),
        ("edit", "e"),
        ("renderingSpaceNames", "rss"),
        ("inputSpaceNames", "iss"),
        ("inputSpaceFamilies", "isf"),
        ("displayNames", "dns"),
        ("viewNames", "vns"),
        ("viewTransformNames", "vts"),
        ("viewDisplayNames", "vds"),
        ("outputTransformNames", "ots"),
        ("colorManagementSDKVersion", "cmv"),
        ("configFileVersion", "cfv"),
        ("ociov2Enabled", "oci"),
        ("colorManagedNodes", "cmn"),
        ("missingColorSpaceNodes", "mcn"),
        ("loadedDefaultInputSpaceName", "ld"),
        ("loadedDisplayName", "ldn"),
        ("loadedOutputTransformName", "lon"),
        ("loadedRenderingSpaceName", "lrn"),
        ("loadedViewName", "lvn"),
        ("loadedViewTransformName", "lv"),
    ] {
        c = c.flag(f(n, sh, ArgType::Bool));
    }
    for (n, sh) in [
        ("configFilePath", "cfp"),
        ("renderingSpaceName", "rsn"),
        ("viewTransformName", "vtn"),
        ("displayName", "dn"),
        ("viewName", "vn"),
        ("defaultInputSpaceName", "din"),
        ("outputTransformName", "otn"),
        ("outputTarget", "ott"),
        ("policyFileName", "pfn"),
        ("exportPolicy", "epy"),
        ("loadPolicy", "lpy"),
        ("equalsToPolicyFile", "etp"),
        ("inputSpaceDescription", "isd"),
    ] {
        c = c.flag(f(n, sh, ArgType::Any));
    }
    s.register(c.flag(f("queried", "", ArgType::List)));
}
