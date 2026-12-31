//! The scene's colour management, from defaultColorMgtGlobals into the renderer's (`aztek_render::color`): whether it
//! is on, the config, the rendering space, the view transform and the output transform.

use std::sync::{Arc, Mutex};

use aztek_render::color::{self, Management, Settings};

use aztek_ops::CmdResult;

use crate::graph::Graph;
use crate::harold::network::{get_b, get_s};
use crate::plug::{flags, AttrDef, PlugRef, PlugType, PlugValue};
use crate::session::Session;

pub const GLOBALS: &str = "defaultColorMgtGlobals";

/// The view transform the viewports keep when the Render View is given another (#2178), hidden on the globals and saved
/// with them. Empty or not there, they draw through the scene's.
const VIEWPORTS: &str = "aztekViewportTransform";

/// The reference's folder of resources in a config's path and Aztek's, and the folders of the configs in them.
const RESOURCES: (&str, &str) = ("<MAYA_RESOURCES>/", "<AZTEK_RESOURCES>/");
const CONFIG_FOLDERS: &[(&str, &str)] = &[("OCIO-configs/Maya2022-default/", "OCIO-configs/Aztek-default/"), ("OCIO-configs/Maya-legacy/", "OCIO-configs/Aztek-legacy/")];

/// A config's path as Aztek writes it: the reference's own configs become Aztek's that stand for them. Other paths stay.
pub fn own_path(path: &str) -> String {
    let p = path.trim();
    let Some(rest) = p.strip_prefix(RESOURCES.0) else { return p.to_string() };
    let folder = CONFIG_FOLDERS.iter().find_map(|(theirs, ours)| rest.strip_prefix(theirs).map(|f| format!("{ours}{f}")));
    format!("{}{}", RESOURCES.1, folder.unwrap_or_else(|| rest.to_string()))
}

/// The other way, for a scene file, which the reference reads too.
pub fn file_path(path: &str) -> String {
    let Some(rest) = path.strip_prefix(RESOURCES.1) else { return path.to_string() };
    let folder = CONFIG_FOLDERS.iter().find_map(|(theirs, ours)| rest.strip_prefix(ours).map(|f| format!("{theirs}{f}")));
    format!("{}{}", RESOURCES.0, folder.unwrap_or_else(|| rest.to_string()))
}

/// Whether a file is one of the configs built in, as it was put beside the program. Looked at once.
fn is_built_in(file: &str, text: &str) -> bool {
    static SEEN: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());
    let mut seen = SEEN.lock().unwrap();
    if let Some((_, same)) = seen.iter().find(|(f, _)| f == file) {
        return *same;
    }
    let same = std::fs::read_to_string(file).is_ok_and(|t| t.replace("\r\n", "\n") == text.replace("\r\n", "\n"));
    seen.push((file.to_string(), same));
    same
}

/// The config file the scene names, when it is there: `<AZTEK_RESOURCES>` and environment variables expanded. Aztek's own
/// configs are built in, so their paths need no file; one that has been changed is read.
fn config_file(path: &str) -> Option<String> {
    let p = own_path(path);
    if p.is_empty() {
        return None;
    }
    let file = match p.strip_prefix(RESOURCES.1) {
        Some(rest) => ["AZTEK_RESOURCES", "MAYA_RESOURCES"].iter().filter_map(|v| std::env::var(v).ok().filter(|r| !r.is_empty())).map(|r| format!("{}/{rest}", r.trim_end_matches(['/', '\\']))).find(|f| std::path::Path::new(f).is_file()),
        None => Some(crate::shading::expand_env(&p)).filter(|f| std::path::Path::new(f).is_file()),
    };
    let own = [(color::DEFAULT_CONFIG_PATH, color::BUILTIN_CONFIG), (color::LEGACY_CONFIG_PATH, color::LEGACY_CONFIG)].into_iter().find(|(o, _)| *o == p);
    match (file, own) {
        (Some(f), Some((_, text))) if !is_built_in(&f, text) => Some(f),
        (_, Some((o, _))) => (o == color::LEGACY_CONFIG_PATH).then(|| o.to_string()),
        (f, None) => f,
    }
}

/// The settings the scene's globals hold; the reference's defaults where the scene has none.
pub fn settings(g: &mut Graph) -> Settings {
    let Some(n) = g.find(GLOBALS).ok().flatten() else { return Settings::default() };
    let d = Settings::default();
    let text = |g: &mut Graph, a: &str, fallback: &str| {
        let v = get_s(g, n, a);
        if v.is_empty() { fallback.to_string() } else { v }
    };
    let enabled = get_b(g, n, "cmEnabled", true);
    // $OCIO names the config over the scene's, as in the reference.
    let config_file = std::env::var("OCIO").ok().and_then(|p| config_file(&p)).or_else(|| if get_b(g, n, "configFileEnabled", false) { config_file(&get_s(g, n, "configFilePath")) } else { None });
    let rendering_space = text(g, "workingSpaceName", &d.rendering_space);
    let view_transform = text(g, "viewTransformName", &d.view_transform);
    let display = get_s(g, n, "displayName");
    let view = get_s(g, n, "viewName");
    // The output transform: the view's when the globals say to use it, else its own name.
    let output_transform = get_b(g, n, "outputTransformEnabled", false).then(|| {
        if get_b(g, n, "outputUseViewTransform", true) {
            if !display.is_empty() && !view.is_empty() { color::view_transform_name(&display, &view) } else { view_transform.clone() }
        } else {
            text(g, "outputTransformName", &view_transform)
        }
    });
    Settings { enabled, config_file, rendering_space, display, view, view_transform, output_transform }
}

/// Puts the scene's colour management in force, and gives it.
pub fn sync(g: &mut Graph) -> Arc<Management> {
    color::set(settings(g))
}

/// The view transform the scene's globals name, as "view (display)": the preferences' and the Render View's.
pub fn view_transform(g: &mut Graph) -> String {
    let s = settings(g);
    if s.display.is_empty() || s.view.is_empty() { s.view_transform } else { color::view_transform_name(&s.display, &s.view) }
}

/// Whether a change to a node is only to how pictures are shown: the view transform the scene's globals name, or the one
/// the viewports keep. Nothing is rendered differently for it.
pub fn only_shown(g: &Graph, n: &crate::node::Node, change: crate::graph::Change) -> bool {
    use crate::graph::Change;
    if n.name() != GLOBALS {
        return false;
    }
    match change {
        // The attribute that holds the viewports' is added the first time.
        Change::Attrs => true,
        Change::Value => g.changed_plug().is_some_and(|p| ["viewTransformName", "displayName", "viewName", VIEWPORTS].iter().any(|a| n.ty().attr_index(a) == Some(p.attr as usize))),
        _ => false,
    }
}

fn kept_by_viewports(g: &mut Graph) -> String {
    let Some(n) = g.find(GLOBALS).ok().flatten() else { return String::new() };
    if g.node(n).is_some_and(|x| x.ty().attr_index(VIEWPORTS).is_some()) { get_s(g, n, VIEWPORTS) } else { String::new() }
}

/// Has the viewports keep a view transform, or with an empty name follow the scene's.
fn keep_in_viewports(g: &mut Graph, name: &str) -> CmdResult<()> {
    if kept_by_viewports(g) == name {
        return Ok(());
    }
    let Some(n) = g.find(GLOBALS).ok().flatten() else { return Ok(()) };
    let i = match g.node(n).and_then(|x| x.ty().attr_index(VIEWPORTS)) {
        Some(i) => i,
        None => g.add_attr(n, AttrDef { name: VIEWPORTS.into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN | flags::USER, ..Default::default() })?,
    };
    g.set_value(PlugRef::new(n, i as i32), PlugValue::String(name.to_string()))?;
    Ok(())
}

/// Has the viewports draw through the scene's view transform again, as choosing one in the preferences does.
pub fn viewports_follow(g: &mut Graph) -> CmdResult<()> {
    keep_in_viewports(g, "")
}

/// After another config: the view transform the viewports keep goes when the config hasn't got it, and they follow the
/// scene's.
pub fn check_viewports(g: &mut Graph) -> CmdResult<()> {
    let kept = kept_by_viewports(g);
    if !kept.is_empty() && sync(g).view_transform_named(&kept).is_none() {
        keep_in_viewports(g, "")?;
    }
    Ok(())
}

/// Puts the scene's colour management in force, and gives it as the viewports draw through it.
pub fn viewports(g: &mut Graph) -> Arc<Management> {
    let scene = sync(g);
    let kept = kept_by_viewports(g);
    if kept.is_empty() { scene } else { color::with_view_transform(&kept) }
}

/// The view transform chosen in the Render View: the scene's, so the preferences show it too, while the viewports keep
/// the one they have. An empty name goes back to the viewports'.
pub fn choose_in_render_view(s: &mut Session, name: &str) -> CmdResult<()> {
    let m = sync(&mut s.graph);
    let now = view_transform(&mut s.graph);
    // What the viewports draw through. A name the config hasn't got, kept or the scene's, from before another config was
    // set, stands for what is shown in its place.
    let kept = Some(kept_by_viewports(&mut s.graph)).filter(|k| m.view_transform_named(k).is_some());
    let viewports = kept.unwrap_or_else(|| {
        let (d, v) = m.shown();
        if m.view_transform_named(&now).is_some() { now.clone() } else { color::view_transform_name(&d, &v) }
    });
    let name = if name.is_empty() { viewports.clone() } else { name.to_string() };
    if name == now {
        return if name == viewports { viewports_follow(&mut s.graph) } else { Ok(()) };
    }
    let Some((display, view)) = m.view_transform_named(&name) else {
        aztek_ops::fail!("renderWindowEditor: the colour management config has no view transform {name}.");
    };
    s.graph.open_chunk("viewTransformName");
    let mut r = Ok(());
    for (attr, v) in [("viewTransformName", &name), ("displayName", &display), ("viewName", &view)] {
        r = r.and_then(|_| s.run("setAttr", serde_json::json!({"args": [format!("{GLOBALS}.{attr}"), v], "type": "string"})).map(|_| ()));
    }
    let r = r.and_then(|_| keep_in_viewports(&mut s.graph, if name == viewports { "" } else { &viewports }));
    s.graph.close_chunk();
    sync(&mut s.graph);
    r
}
