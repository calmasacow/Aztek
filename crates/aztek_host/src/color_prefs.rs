//! colorManagementPrefs: the scene's colour management as defaultColorMgtGlobals holds it (on or off, the config, the
//! rendering space, the view transform, the output transforms for rendering and playblasts), and what the config
//! offers (its colour spaces, displays, views and view transforms). With the built-in config the names are the
//! reference's where it has one for a space, display or view. The settings that are not the scene's (the policy file,
//! colour managing pots and all nodes, OCIO rules, popups on error) are kept for the session; -exportPolicy writes the
//! scene's settings and those to a file in Aztek's own format and -loadPolicy reads one back.
//!
//! colorManagementFileRules: the rules that pick an image's colour space from its path, tried in order with the
//! Default rule last. colorManagementConvert: a colour through the view transform.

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
        "configFilePath" => json!(aztek_scene::color_mgt::own_path(&get_s(s, "configFilePath", ""))),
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
        ("configFileEnabled", json!(true)),
        ("configFilePath", json!(color::DEFAULT_CONFIG_PATH)),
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
    aztek_scene::color_mgt::viewports_follow(&mut s.graph)?;
    Ok(Value::Null)
}

/// After another config or display: the names it hasn't got give way to its own, and viewTransformName says what the
/// display and view do.
fn fit_to_config(s: &mut Session) -> CmdResult<()> {
    let m = management(s);
    if m.displays().is_empty() {
        return Ok(());
    }
    let space = text(&scene_value(s, "renderingSpaceName"));
    if m.space_name(&space).is_none() {
        set(s, "workingSpaceName", json!(m.default_rendering_space()))?;
    }
    let (mut d, mut v) = (text(&scene_value(s, "displayName")), text(&scene_value(s, "viewName")));
    if !m.displays().contains(&d) || !m.views(&d).contains(&v) {
        (d, v) = m.shown();
        set(s, "displayName", json!(d))?;
        set(s, "viewName", json!(v))?;
    }
    set(s, "viewTransformName", json!(color::view_transform_name(&d, &v)))?;
    aztek_scene::color_mgt::check_viewports(&mut s.graph)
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
    aztek_scene::color_mgt::viewports_follow(&mut s.graph)?;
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
        "configFileInUse" => json!(m.config_in_use().unwrap_or_default()),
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
            let v = if *flag == "configFilePath" { json!(aztek_scene::color_mgt::own_path(&text(v))) } else { v.clone() };
            set(s, attr, if *boolean { json!(truth(&v)) } else { json!(text(&v)) })?;
        }
    }
    // A view transform named as "view (display)" sets the display and view too.
    if let Some(vt) = a.get("viewTransformName").map(text) {
        if !a.has("displayName") && !a.has("viewName") {
            let (d, v) = management(s).view_transform_named(&vt).unwrap_or_else(|| color::split_view_transform(&vt));
            set(s, "displayName", json!(d))?;
            set(s, "viewName", json!(if d.is_empty() { String::new() } else { v }))?;
        }
    }
    if a.has("configFilePath") || a.has("cmConfigFileEnabled") || (!a.has("viewTransformName") && (a.has("displayName") || a.has("viewName"))) {
        fit_to_config(s)?;
    }
    if a.has("viewTransformName") || a.has("displayName") || a.has("viewName") {
        aztek_scene::color_mgt::viewports_follow(&mut s.graph)?;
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

// ---------------------------------------------------------------------------------------------------------------------
// colorManagementFileRules

#[derive(Clone, Debug, PartialEq)]
struct Rule {
    name: String,
    pattern: String,
    extension: String,
    space: String,
}

fn default_rules() -> Vec<Rule> {
    vec![Rule { name: "Default".into(), pattern: "*".into(), extension: "*".into(), space: "sRGB".into() }]
}

thread_local! {
    static RULES: RefCell<(Vec<Rule>, bool, Option<Vec<Rule>>)> = RefCell::new((default_rules(), true, None));
}

fn rules() -> Vec<Rule> {
    RULES.with(|r| r.borrow().0.clone())
}

/// The colour space the rules give a path: the first rule whose pattern and extension both match.
fn evaluate(path: &str) -> String {
    let path = path.replace('\\', "/");
    let leaf = path.rsplit('/').next().unwrap_or(&path).to_string();
    let ext = leaf.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default();
    let glob = |p: &str, t: &str| aztek_scene::ref_core::glob(&p.to_ascii_lowercase(), &t.to_ascii_lowercase());
    for r in rules() {
        let pattern_ok = glob(&r.pattern, &path) || glob(&r.pattern, &leaf);
        let ext_ok = glob(r.extension.trim_start_matches('.'), &ext);
        if pattern_ok && ext_ok {
            return r.space;
        }
    }
    "sRGB".into()
}

fn file_rules(s: &mut Session, a: &Args) -> CmdResult {
    let name = a.positional.first().map(text);
    if a.bool("query") {
        let asked: Vec<String> = a.get("queried").and_then(Value::as_array).map(|q| q.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
        let key = asked.into_iter().next().or_else(|| a.flags.keys().find(|k| !matches!(k.as_str(), "query" | "queried")).cloned()).unwrap_or_default();
        let m = management(s);
        return Ok(match key.as_str() {
            "enabled" => json!(RULES.with(|r| r.borrow().1)),
            "colorSpaceNames" => json!(m.spaces().into_iter().map(|x| x.name).collect::<Vec<_>>()),
            "colorSpaceFamilies" => {
                let mut f: Vec<String> = Vec::new();
                for x in m.spaces() {
                    if !f.contains(&x.family) {
                        f.push(x.family);
                    }
                }
                json!(f)
            }
            "colorSpaceDescription" => {
                let n = a.get("colorSpaceDescription").filter(|v| v.is_string()).map(text).or(name).unwrap_or_default();
                json!(m.spaces().into_iter().find(|x| x.name == n).map(|x| x.description).unwrap_or_default())
            }
            "listRules" => json!(rules().into_iter().map(|r| r.name).collect::<Vec<_>>()),
            "evaluate" => {
                let p = a.get("evaluate").filter(|v| v.is_string()).map(text).or(name).unwrap_or_default();
                json!(evaluate(&p))
            }
            "pattern" | "extension" | "colorSpace" => {
                let Some(n) = name else { fail!("colorManagementFileRules: name a rule.") };
                let Some(r) = rules().into_iter().find(|r| r.name == n) else { fail!("colorManagementFileRules: no rule {n}.") };
                json!(match key.as_str() {
                    "pattern" => r.pattern,
                    "extension" => r.extension,
                    _ => r.space,
                })
            }
            k => fail!("colorManagementFileRules: -q -{k} is not something it answers."),
        });
    }
    if let Some(p) = a.get("evaluate").filter(|v| v.is_string()).map(text) {
        return Ok(json!(evaluate(&p)));
    }
    if a.bool("listRules") {
        return Ok(json!(rules().into_iter().map(|r| r.name).collect::<Vec<_>>()));
    }
    let given = |k: &str| a.get(k).filter(|v| v.is_string()).map(text);
    RULES.with(|r| -> CmdResult {
        let mut st = r.borrow_mut();
        if a.bool("restoreDefaults") {
            st.0 = default_rules();
            st.1 = true;
        }
        if let Some(v) = a.get("enabled") {
            st.1 = truth(v);
        }
        if a.bool("save") {
            st.2 = Some(st.0.clone());
        }
        if a.bool("load") {
            st.0 = st.2.clone().unwrap_or_else(default_rules);
        }
        if let Some(n) = given("addRule") {
            if st.0.iter().any(|x| x.name == n) {
                fail!("colorManagementFileRules: a rule {n} is already there.");
            }
            let rule = Rule { name: n, pattern: given("pattern").unwrap_or_else(|| "*".into()), extension: given("extension").unwrap_or_else(|| "*".into()), space: given("colorSpace").unwrap_or_else(|| "sRGB".into()) };
            st.0.insert(0, rule);
            return Ok(Value::Null);
        }
        if let Some(n) = given("remove") {
            if n == "Default" {
                fail!("colorManagementFileRules: the Default rule stays.");
            }
            let before = st.0.len();
            st.0.retain(|x| x.name != n);
            if st.0.len() == before {
                fail!("colorManagementFileRules: no rule {n}.");
            }
        }
        for (flag, up) in [("moveUp", true), ("down", false)] {
            if let Some(n) = given(flag) {
                let Some(i) = st.0.iter().position(|x| x.name == n) else { fail!("colorManagementFileRules: no rule {n}.") };
                // The Default rule stays last.
                let last = st.0.len() - 1;
                if n != "Default" {
                    if up && i > 0 {
                        st.0.swap(i, i - 1);
                    } else if !up && i + 1 < last {
                        st.0.swap(i, i + 1);
                    }
                }
            }
        }
        if ["pattern", "extension", "colorSpace"].iter().any(|k| given(k).is_some()) {
            let Some(n) = name.clone() else { fail!("colorManagementFileRules: name a rule.") };
            let Some(rule) = st.0.iter_mut().find(|x| x.name == n) else { fail!("colorManagementFileRules: no rule {n}.") };
            if let Some(v) = given("pattern") {
                rule.pattern = v;
            }
            if let Some(v) = given("extension") {
                rule.extension = v;
            }
            if let Some(v) = given("colorSpace") {
                rule.space = v;
            }
        }
        Ok(Value::Null)
    })
}

/// colorManagementConvert -toDisplaySpace r g b: the colour as the view transform shows it.
fn convert(s: &mut Session, a: &Args) -> CmdResult {
    let v: Vec<f64> = a.get("toDisplaySpace").map(|v| match v {
        Value::Array(x) => x.iter().filter_map(Value::as_f64).collect(),
        o => o.as_f64().into_iter().collect(),
    }).unwrap_or_default();
    let [r, g, b] = v[..] else { fail!("colorManagementConvert: -toDisplaySpace takes three values.") };
    let mut c = [r as f32, g as f32, b as f32];
    if let Some(p) = management(s).view_processor() {
        p.apply_rgb(&mut c);
    }
    Ok(json!([c[0] as f64, c[1] as f64, c[2] as f64]))
}

pub fn register(s: &mut Session) {
    let mut fr = Cmd::new(
        "colorManagementFileRules",
        "The rules that give images their colour space from their path: -addRule name with -pattern, -extension and -colorSpace, -remove, -moveUp, -down, -e a rule's settings, -evaluate path, -listRules, -enabled, -save, -load, -restoreDefaults; -q -colorSpaceNames and the like list the config's spaces.",
        file_rules,
    )
    .positional("[rule]")
    .undoable(false);
    for (n, sh) in [("listRules", "lsr"), ("enabled", "ena"), ("save", "sav"), ("load", "ld"), ("restoreDefaults", "rde"), ("colorSpaceNames", "csn"), ("colorSpaceFamilies", "csf"), ("query", "q"), ("edit", "e")] {
        fr = fr.flag(f(n, sh, ArgType::Bool));
    }
    for (n, sh) in [("addRule", "add"), ("remove", "rm"), ("moveUp", "up"), ("down", "dwn"), ("pattern", "pat"), ("extension", "ext"), ("colorSpace", "cs"), ("evaluate", "ev"), ("colorSpaceDescription", "csd")] {
        fr = fr.flag(f(n, sh, ArgType::Any));
    }
    s.register(fr.flag(f("queried", "", ArgType::List)));
    s.register(Cmd::new("colorManagementConvert", "-toDisplaySpace r g b: the colour through the scene's view transform, as the views show it.", convert).flag(f("toDisplaySpace", "tds", ArgType::Any).multi(3)).undoable(false));

    let mut c = Cmd::new(
        "colorManagementPrefs",
        "The scene's colour management: -cmEnabled, -cmConfigFileEnabled, -configFilePath, -renderingSpaceName, -viewTransformName (or -displayName and -viewName), the output transform flags for the renderer or, with -outputTarget playblast, playblasts. -q lists what the config offers: -renderingSpaceNames, -inputSpaceNames, -displayNames, -viewNames, -viewTransformNames, -outputTransformNames, and -configFileInUse gives the config file being read, empty with the built-in one.",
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
        ("configFileInUse", "cfu"),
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
