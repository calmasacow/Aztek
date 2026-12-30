//! The render settings and the background, written for the reference renderer's USD reader: with `haroldUsd`, a
//! /Render/Settings prim holding what the scene's settings say, and the background (the legacy sky plug of the render
//! options) as a node graph under the materials scope that the settings name.

use aztek_scene::graph::Graph;
use aztek_scene::plug::{NodeId, PlugRef};
use aztek_scene::session::Session;
use openusd::gf;
use openusd::sdf::Specifier;
use openusd::vt::Value;

use crate::export::{Item, Kind, Opts};
use crate::out::{Out, Track};
use crate::util::*;

const SETTINGS: &str = "/Render/Settings";
const OPTIONS: &str = "defaultHaroldRenderOptions";
const RESOLUTION: &str = "defaultResolution";

#[derive(Clone, Copy)]
enum K {
    Int,
    Float,
    Bool,
}

/// The options node's attributes that have a global of the same meaning in the reference's USD: (Harold's, the global's).
const GLOBALS: &[(&str, &str, K)] = &[
    ("AASamples", "AA_samples", K::Int),
    ("GIDiffuseSamples", "GI_diffuse_samples", K::Int),
    ("GISpecularSamples", "GI_specular_samples", K::Int),
    ("GITransmissionSamples", "GI_transmission_samples", K::Int),
    ("GISssSamples", "GI_sss_samples", K::Int),
    ("GIVolumeSamples", "GI_volume_samples", K::Int),
    ("GITotalDepth", "GI_total_depth", K::Int),
    ("GIDiffuseDepth", "GI_diffuse_depth", K::Int),
    ("GISpecularDepth", "GI_specular_depth", K::Int),
    ("GITransmissionDepth", "GI_transmission_depth", K::Int),
    ("GIVolumeDepth", "GI_volume_depth", K::Int),
    ("autoTransparencyDepth", "auto_transparency_depth", K::Int),
    ("lowLightThreshold", "low_light_threshold", K::Float),
    ("enableAdaptiveSampling", "enable_adaptive_sampling", K::Bool),
    ("AASamplesMax", "AA_samples_max", K::Int),
    ("AAAdaptiveThreshold", "AA_adaptive_threshold", K::Float),
    ("AASeed", "AA_seed", K::Int),
    ("textureMaxMemoryMB", "texture_max_memory_MB", K::Int),
    ("textureAutomip", "texture_automip", K::Bool),
    ("textureAcceptUntiled", "texture_accept_untiled", K::Bool),
    ("bucketSize", "bucket_size", K::Int),
    ("abortOnError", "abort_on_error", K::Bool),
];

/// A parameter of a background shader: (Harold's attribute, the shader's parameter, what it holds).
#[derive(Clone, Copy)]
enum P {
    Float,
    Bool,
    Colour,
    /// An enum, by its names: the index is Harold's, the name the shader's.
    Names(&'static [&'static str]),
}

type Param = (&'static str, &'static str, P);

/// The nodes a background can be: (Harold's type, the reference's shader, its parameters).
const BACKGROUNDS: &[(&str, &str, &[Param])] = &[
    ("aiSky", "sky", &[("format", "format", P::Names(&["mirrored_ball", "angular", "latlong"])), ("color", "color", P::Colour), ("intensity", "intensity", P::Float)]),
    ("aiFlat", "flat", &[("color", "color", P::Colour)]),
    (
        "aiPhysicalSky",
        "physical_sky",
        &[
            ("turbidity", "turbidity", P::Float),
            ("groundAlbedo", "ground_albedo", P::Colour),
            ("elevation", "elevation", P::Float),
            ("azimuth", "azimuth", P::Float),
            ("intensity", "intensity", P::Float),
            ("skyTint", "sky_tint", P::Colour),
            ("sunTint", "sun_tint", P::Colour),
            ("sunSize", "sun_size", P::Float),
            ("enableSun", "enable_sun", P::Bool),
            ("enableSky", "enable_sky", P::Bool),
        ],
    ),
];

/// The node the options' Background (Legacy) plug takes, if there is one.
fn background_node(g: &mut Graph, options: NodeId) -> Option<NodeId> {
    let attr = g.node(options)?.ty().attr_index("background")? as i32;
    g.source(&PlugRef::new(options, attr)).map(|p| p.node)
}

/// Writes /Render/Settings, and the background it names. Only with `haroldUsd`: the reference's USD reader is what takes them.
pub fn write(s: &mut Session, o: &Opts, items: &[Item], out: &mut Out) -> Result<(), String> {
    if !o.harold_usd {
        return Ok(());
    }
    let g = &mut s.graph;
    let options = g.find(OPTIONS).ok().flatten();
    let resolution = g.find(RESOLUTION).ok().flatten();

    if !out.has_prim("/Render") {
        out.prim("/Render", Specifier::Def, "Scope")?;
    }
    out.prim(SETTINGS, Specifier::Def, "RenderSettings")?;
    out.layer_meta("renderSettingsPrimPath", Value::String(SETTINGS.into()));

    let (mut w, mut h, mut aspect) = (960, 540, 1.0);
    if let Some(r) = resolution {
        w = get_f64(g, r, "width").map_or(w, |v| v as i32);
        h = get_f64(g, r, "height").map_or(h, |v| v as i32);
        aspect = get_f64(g, r, "pixelAspect").unwrap_or(1.0);
    }
    out.attr(SETTINGS, "resolution", "int2", Value::Vec2i(gf::vec2i(w, h)))?;
    out.attr(SETTINGS, "pixelAspectRatio", "float", Value::Float(aspect as f32))?;

    // The camera the scene renders through: the first renderable one written.
    let camera = items.iter().find(|i| i.kind == Kind::Camera && i.shape != aztek_scene::plug::NO_NODE && get_f64(g, i.shape, "renderable").is_none_or(|v| v != 0.0));
    if let Some(c) = camera {
        out.rel(SETTINGS, "camera", &[c.shape_path.clone()])?;
    }

    let Some(opt) = options else { return Ok(()) };
    let on = |g: &mut Graph, name: &str| get_f64(g, opt, name).is_some_and(|v| v != 0.0);
    let (dof, blur) = (on(g, "ignoreDof"), on(g, "ignoreMotionBlur"));
    out.uniform(SETTINGS, "disableDepthOfField", "bool", Value::Bool(dof))?;
    out.uniform(SETTINGS, "disableMotionBlur", "bool", Value::Bool(blur))?;

    for &(harold, global, kind) in GLOBALS {
        let Some(v) = get_f64(g, opt, harold) else { continue };
        let name = format!("arnold:global:{global}");
        match kind {
            K::Int => out.attr(SETTINGS, &name, "int", Value::Int(v as i32))?,
            K::Float => out.attr(SETTINGS, &name, "float", Value::Float(v as f32))?,
            K::Bool => out.attr(SETTINGS, &name, "bool", Value::Bool(v != 0.0))?,
        };
    }

    if let Some(node) = background_node(g, opt) {
        if let Some(graph) = write_background(s, o, node, out)? {
            out.attr(SETTINGS, "arnold:global:background", "string", Value::String(graph))?;
        }
    }
    Ok(())
}

/// The background node as a node graph: `/<materials scope>/background/nodeGraph` with the shader under it and the graph's
/// background output connected to it. The prim's path is the reference's name for the graph, which the settings name. None
/// for a node that isn't a kind of background.
fn write_background(s: &mut Session, o: &Opts, node: NodeId, out: &mut Out) -> Result<Option<String>, String> {
    let g = &mut s.graph;
    let Some(ty) = g.node(node).map(|n| n.ty().name.clone()) else { return Ok(None) };
    let Some(&(_, entry, params)) = BACKGROUNDS.iter().find(|b| b.0 == ty) else { return Ok(None) };
    let node_name = g.node(node).map_or("background", |n| n.name()).to_string();

    let scope = format!("/{}", o.materials_scope);
    let holder = format!("{scope}/background");
    let graph = format!("{holder}/nodeGraph");
    let shader = format!("{graph}/{}", prim_name(&node_name, o.strip_namespaces));
    for (path, ty) in [(&scope, "Scope"), (&holder, "Scope")] {
        if !out.has_prim(path) {
            out.prim(path, Specifier::Def, ty)?;
        }
    }
    out.prim(&graph, Specifier::Def, "ArnoldNodeGraph")?;
    out.prim(&shader, Specifier::Def, "Shader")?;
    out.uniform(&shader, "info:id", "token", Value::Token(format!("arnold:{entry}").into()))?;
    for &(harold, param, kind) in params {
        let name = format!("inputs:{param}");
        match kind {
            P::Float => {
                if let Some(v) = get_f64(g, node, harold) {
                    out.attr(&shader, &name, "float", Value::Float(v as f32))?;
                }
            }
            P::Bool => {
                if let Some(v) = get_f64(g, node, harold) {
                    out.attr(&shader, &name, "bool", Value::Bool(v != 0.0))?;
                }
            }
            P::Colour => {
                if let Some(c) = get_v3(g, node, harold) {
                    out.attr(&shader, &name, "color3f", Value::Vec3f(v3f(c)))?;
                }
            }
            P::Names(names) => {
                if let Some(v) = get_f64(g, node, harold) {
                    if let Some(n) = names.get(v as usize) {
                        out.attr(&shader, &name, "string", Value::String((*n).into()))?;
                    }
                }
            }
        }
    }
    out.attr_track(&shader, "outputs:out", "token", &Track::default())?;
    out.attr(&shader, "primvars:arnold:name", "string", Value::String(shader.clone()))?;
    out.connect(&graph, "outputs:background", "token", &format!("{shader}.outputs:out"))?;
    out.attr(&graph, "primvars:arnold:name", "string", Value::String(graph.clone()))?;
    Ok(Some(graph))
}
