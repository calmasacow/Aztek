//! The scene's colour management, from defaultColorMgtGlobals into the renderer's (`aztek_render::color`): whether it
//! is on, the config, the rendering space, the view transform and the output transform.

use std::sync::Arc;

use aztek_render::color::{self, Management, Settings};

use crate::graph::Graph;
use crate::harold::network::{get_b, get_s};

pub const GLOBALS: &str = "defaultColorMgtGlobals";

/// A config file the scene names, when it names one and it is there: `<MAYA_RESOURCES>` and environment variables
/// expanded.
fn config_file(path: &str) -> Option<String> {
    let mut p = path.trim().to_string();
    if p.is_empty() {
        return None;
    }
    if let Ok(r) = std::env::var("MAYA_RESOURCES").or_else(|_| std::env::var("AZTEK_RESOURCES")) {
        p = p.replace("<MAYA_RESOURCES>", &r);
    }
    let expanded = crate::shading::expand_env(&p);
    std::path::Path::new(&expanded).is_file().then_some(expanded)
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
            if !display.is_empty() && !view.is_empty() { format!("{view} ({display})") } else { view_transform.clone() }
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
