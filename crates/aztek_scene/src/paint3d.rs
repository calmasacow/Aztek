//! The 3D Paint Tool (art3dPaintCtx): paints on a surface into the file textures of its material, through its UVs.
//!
//! Assign/Edit Textures makes a file texture for an attribute of the material, filled with the colour the attribute had, in
//! sourceimages/3dPaintTextures. A file texture from anywhere else is copied there first, so a stroke never changes a picture
//! the scene was given. While a texture is painted its pixels are held here and the views draw from them; they go to disk at
//! the end of each stroke, or with Save Textures when Save texture on stroke is off. A stroke is one undo step.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use aztek_geo::bvh::MeshBvh;
use aztek_geo::triangulate::{triangulate, TriangulateOptions};
use aztek_geo::Mesh;
use aztek_ops::{fail, CmdResult, CommandError};
use glam::{DMat4, DVec2, DVec3, Vec3};
use serde_json::{json, Map, Value};

use crate::graph::Graph;
use crate::plug::{NodeId, PlugRef, PlugValue};
use crate::session::Session;
use crate::shading::{self, plug_named};

pub const OPERATIONS: [&str; 5] = ["Paint", "Erase", "Clone", "Smear", "Blur"];
pub const BLENDS: [&str; 5] = ["constant", "lighten", "darken", "multiply", "screen"];
pub const FORMATS: [&str; 5] = ["png", "tif", "tga", "jpg", "bmp"];

/// What can be painted: the name the tool shows, the attributes it is on the materials that have it, and whether the picture
/// holds plain numbers rather than a colour.
const ATTRS: [(&str, &[&str], bool); 9] = [
    ("color", &["color", "baseColor"], false),
    ("transparency", &["transparency", "opacity"], true),
    ("incandescence", &["incandescence", "emissionColor"], false),
    ("ambient", &["ambientColor"], false),
    ("specularColor", &["specularColor"], false),
    ("diffuse", &["diffuse", "base"], true),
    ("roughness", &["specularRoughness", "roughness"], true),
    ("reflectedColor", &["reflectedColor"], false),
    ("bumpMap", &["normalCamera"], true),
];

#[derive(Clone, Debug)]
pub struct Paint3dCtx {
    pub attr: String,
    pub size: [u32; 2],
    pub keep_aspect: bool,
    pub format: String,
    pub color: Vec3,
    pub flood_color: Vec3,
    pub radius: f64,
    pub lower_radius: f64,
    pub opacity: f64,
    pub flood_opacity: f64,
    pub accumulate: bool,
    pub operation: String,
    pub blend: String,
    pub profile: String,
    /// Paint runs a little past the edges of the UV shells, so no seam shows.
    pub extend: bool,
    pub save_on_stroke: bool,
    pub reflection: bool,
    pub reflection_axis: String,
    /// Clone: where it copies from, world space, and the next press sets it.
    pub clone_from: Option<DVec3>,
    pub picking_clone: bool,
}

impl Default for Paint3dCtx {
    fn default() -> Self {
        Paint3dCtx {
            attr: "color".into(),
            size: [512, 512],
            keep_aspect: true,
            format: "png".into(),
            color: Vec3::new(1.0, 0.0, 0.0),
            flood_color: Vec3::ONE,
            radius: 0.5,
            lower_radius: 0.0,
            opacity: 1.0,
            flood_opacity: 1.0,
            accumulate: false,
            operation: "Paint".into(),
            blend: "constant".into(),
            profile: "gaussian".into(),
            extend: true,
            save_on_stroke: true,
            reflection: false,
            reflection_axis: "x".into(),
            clone_from: None,
            picking_clone: false,
        }
    }
}

fn on(v: &Value) -> bool {
    v.as_bool().or_else(|| v.as_f64().map(|x| x != 0.0)).unwrap_or(matches!(v.as_str(), Some("on" | "true" | "yes")))
}

fn numbers(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(a) => a.iter().flat_map(numbers).collect(),
        Value::String(s) => s.split_whitespace().filter_map(|x| x.parse().ok()).collect(),
        o => o.as_f64().into_iter().collect(),
    }
}

impl Paint3dCtx {
    /// A setting by art3dPaintCtx's flag, long name.
    pub fn get(&self, flag: &str) -> Option<Value> {
        Some(match flag {
            "painttxtattr" | "painttxtattrname" => json!(self.attr),
            "filetxtsizex" => json!(self.size[0]),
            "filetxtsizey" => json!(self.size[1]),
            "filetxtaspectratio" => json!(self.size[0] as f64 / self.size[1] as f64),
            "keepaspectratio" => json!(self.keep_aspect),
            "fileformat" => json!(self.format),
            "rgbcolor" => json!(self.color.as_dvec3().to_array()),
            "rgbflood" => json!(self.flood_color.as_dvec3().to_array()),
            "radius" => json!(self.radius),
            "lowerradius" => json!(self.lower_radius),
            "opacity" => json!(self.opacity),
            "floodOpacity" => json!(self.flood_opacity),
            "accopacity" => json!(self.accumulate),
            "paintoperationtype" => json!(self.operation),
            "alphablendmode" => json!(self.blend),
            "stampProfile" => json!(self.profile),
            "extendFillColor" => json!(self.extend),
            "saveonstroke" | "saveTextureOnStroke" => json!(self.save_on_stroke),
            "reflection" => json!(self.reflection),
            "reflectionaxis" => json!(self.reflection_axis),
            "selectclonesource" => json!(self.picking_clone),
            _ => return None,
        })
    }

    /// Takes the settings among art3dPaintCtx's flags; a word it doesn't know leaves the setting as it was.
    pub fn set(&mut self, flags: &Map<String, Value>) {
        let word = |k: &str, known: &[&str]| flags.get(k).and_then(Value::as_str).and_then(|w| known.iter().find(|x| x.eq_ignore_ascii_case(w))).map(|x| x.to_string());
        let names: Vec<&str> = ATTRS.iter().map(|a| a.0).collect();
        for (k, known, to) in [
            ("painttxtattr", names.as_slice(), &mut self.attr),
            ("fileformat", &FORMATS, &mut self.format),
            ("paintoperationtype", &OPERATIONS, &mut self.operation),
            ("alphablendmode", &BLENDS, &mut self.blend),
            ("stampProfile", &crate::putty::PROFILES, &mut self.profile),
            ("reflectionaxis", &["x", "y", "z"], &mut self.reflection_axis),
        ] {
            if let Some(w) = word(k, known) {
                *to = w;
            }
        }
        let num = |k: &str| flags.get(k).and_then(Value::as_f64);
        if let Some(r) = num("radius") {
            self.radius = r.max(1e-4);
        }
        if let Some(r) = num("lowerradius") {
            self.lower_radius = r.max(0.0);
        }
        if let Some(o) = num("opacity") {
            self.opacity = o.clamp(0.0, 1.0);
        }
        if let Some(o) = num("floodOpacity") {
            self.flood_opacity = o.clamp(0.0, 1.0);
        }
        let side = |v: f64| (v.round() as i64).clamp(16, 8192) as u32;
        match (num("filetxtsizex"), num("filetxtsizey")) {
            (Some(x), Some(y)) => self.size = [side(x), side(y)],
            (Some(x), None) => self.size = [side(x), if self.keep_aspect { side(x * self.size[1] as f64 / self.size[0] as f64) } else { self.size[1] }],
            (None, Some(y)) => self.size = [if self.keep_aspect { side(y * self.size[0] as f64 / self.size[1] as f64) } else { self.size[0] }, side(y)],
            _ => {}
        }
        for (k, to) in [("rgbcolor", &mut self.color), ("rgbflood", &mut self.flood_color)] {
            if let Some([r, g, b]) = flags.get(k).map(numbers).as_deref() {
                *to = Vec3::new(*r as f32, *g as f32, *b as f32).max(Vec3::ZERO);
            }
        }
        if let Some(v) = flags.get("saveonstroke") {
            self.save_on_stroke = on(v);
        }
        for (k, to) in [
            ("keepaspectratio", &mut self.keep_aspect),
            ("accopacity", &mut self.accumulate),
            ("extendFillColor", &mut self.extend),
            ("saveTextureOnStroke", &mut self.save_on_stroke),
            ("reflection", &mut self.reflection),
            ("selectclonesource", &mut self.picking_clone),
        ] {
            if let Some(v) = flags.get(k) {
                *to = on(v);
            }
        }
    }

    fn stamp(&self, t: f64, square: f64) -> f32 {
        (match self.profile.as_str() {
            "solid" if t < 1.0 => 1.0,
            "square" if square < 1.0 => 1.0,
            "poly" if t < 1.0 => (1.0 - t * t).powi(2),
            "gaussian" if t < 1.0 => (-(t * 1.8).powi(2)).exp() * (1.0 - t.powi(6)),
            _ => 0.0,
        }) as f32
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The pictures being painted

/// A picture held while it is painted: 8 bit RGBA, top row first.
#[derive(Clone)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
    /// Goes up with every change, so a view knows to draw it again.
    pub version: u64,
    /// When the file was written, if what is here is what it has.
    saved: Option<SystemTime>,
}

fn written(path: &str) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl Canvas {
    /// The file has since been written by something else, so it is the file that counts.
    fn stale(&self, path: &str) -> bool {
        self.saved.is_some_and(|t| written(path) != Some(t))
    }
}

static HELD: LazyLock<Mutex<HashMap<String, Canvas>>> = LazyLock::new(Default::default);

/// The version of the picture held for a path, if it is being painted.
pub fn held_version(path: &str) -> Option<u64> {
    HELD.lock().unwrap().get(path).filter(|c| !c.stale(path)).map(|c| c.version)
}

pub fn held(path: &str) -> Option<Canvas> {
    HELD.lock().unwrap().get(path).filter(|c| !c.stale(path)).cloned()
}

fn hold(path: &str, width: u32, height: u32, rgba: Arc<Vec<u8>>, saved: bool) {
    let saved = if saved { written(path) } else { None };
    let mut h = HELD.lock().unwrap();
    let version = h.values().map(|c| c.version).max().unwrap_or(0) + 1;
    h.insert(path.to_string(), Canvas { width, height, rgba, version, saved });
}

fn load(path: &str) -> Result<Canvas, String> {
    if let Some(c) = held(path) {
        return Ok(c);
    }
    let (width, height, rgba) = aztek_render::texture::picture_rgba8(Path::new(path))?;
    hold(path, width, height, Arc::new(rgba), true);
    Ok(held(path).unwrap())
}

fn write(path: &str) -> Result<(), String> {
    let Some(c) = held(path) else { return Ok(()) };
    crate::harold::bake::save(Path::new(path), &c.rgba, c.width, c.height)?;
    if let Some(x) = HELD.lock().unwrap().get_mut(path) {
        x.saved = written(path);
    }
    Ok(())
}

/// Save Textures: every painted picture that isn't on disk yet.
pub fn save_all() -> Result<usize, String> {
    let paths: Vec<String> = HELD.lock().unwrap().iter().filter(|x| x.1.saved.is_none()).map(|x| x.0.clone()).collect();
    paths.iter().try_for_each(|p| write(p))?;
    Ok(paths.len())
}

// ---------------------------------------------------------------------------------------------------------------------
// Which picture an attribute has

/// The plug of a material that a paintable attribute's texture goes into, and whether it holds plain numbers.
fn painted_plug(g: &Graph, mat: NodeId, attr: &str) -> Option<(PlugRef, String, bool)> {
    let (_, names, raw) = ATTRS.iter().find(|a| a.0 == attr)?;
    names.iter().find_map(|n| plug_named(g, mat, n).map(|p| (p, n.to_string(), *raw)))
}

/// The attributes of the selected surfaces' materials that can be painted.
pub fn attributes(s: &Session, shapes: &[NodeId]) -> Vec<String> {
    let g = &s.graph;
    let mats: Vec<NodeId> = shapes.iter().flat_map(|&x| shading::membership_of(g, x)).filter_map(|x| shading::material_of_group(g, x.0)).collect();
    ATTRS.iter().filter(|a| mats.iter().any(|&m| painted_plug(g, m, a.0).is_some())).map(|a| a.0.to_string()).collect()
}

enum Fed {
    File(NodeId),
    Nothing,
    Other(NodeId),
}

fn fed(g: &Graph, plug: &PlugRef, bump: bool) -> Fed {
    let Some(s) = g.source(plug) else { return Fed::Nothing };
    let is = |id: NodeId, ty: &str| g.node(id).is_some_and(|n| n.ty().is_a(ty));
    if bump && is(s.node, "bump2d") {
        return match plug_named(g, s.node, "bumpValue").and_then(|p| g.source(&p)) {
            Some(f) if is(f.node, "file") => Fed::File(f.node),
            Some(f) => Fed::Other(f.node),
            None => Fed::Other(s.node),
        };
    }
    if is(s.node, "file") { Fed::File(s.node) } else { Fed::Other(s.node) }
}

fn text(g: &mut Graph, id: NodeId, attr: &str) -> String {
    match plug_named(g, id, attr).and_then(|p| g.value(&p).ok()) {
        Some(PlugValue::String(x)) => x,
        _ => String::new(),
    }
}

fn picture_of(s: &mut Session, file: NodeId) -> Option<String> {
    let (project, scene) = (shading::project_dir(s), s.scene_path.clone());
    let written = text(&mut s.graph, file, "fileTextureName");
    let slashes = |p: PathBuf| p.to_string_lossy().replace('\\', "/");
    if held_version(&written).is_some() {
        return Some(written);
    }
    shading::resolve_texture_for_graph(&s.graph, &written, scene.as_deref(), project.as_deref()).map(slashes)
}

const FOLDER: &str = "3dPaintTextures";

/// Where the tool keeps its pictures: the project's sourceimages/3dPaintTextures, or the temporary folder's with no project.
fn paint_folder(s: &mut Session) -> PathBuf {
    shading::project_dir(s).filter(|p| !p.is_empty()).map(|p| PathBuf::from(p).join("sourceimages")).unwrap_or_else(std::env::temp_dir).join(FOLDER)
}

/// Whether a picture is one of the tool's, in its folder on disk once links and `..` are followed. Any other is copied before
/// it is painted.
fn is_own(s: &mut Session, path: &str) -> bool {
    match (std::fs::canonicalize(path), std::fs::canonicalize(paint_folder(s))) {
        (Ok(p), Ok(folder)) => p.starts_with(folder),
        _ => false,
    }
}

/// A picture of its own for a shape's attribute, in sourceimages/3dPaintTextures/<scene>.
fn new_path(s: &mut Session, shape: NodeId, attr: &str) -> String {
    let scene = s.scene_path.as_deref().and_then(|p| Path::new(p).file_stem()).map_or_else(|| "untitled".to_string(), |x| x.to_string_lossy().to_string());
    let name: String = s.graph.node(shape).map_or("surface", |n| n.name()).chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let dir = paint_folder(s).join(scene);
    (0..)
        .map(|i| dir.join(if i == 0 { format!("{name}_{attr}.{}", s.paint3d.format) } else { format!("{name}_{attr}_{i}.{}", s.paint3d.format) }))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .find(|p| held_version(p).is_none() && !Path::new(p).exists())
        .unwrap()
}

fn encoded(c: Vec3, raw: bool) -> [u8; 3] {
    c.to_array().map(|x| {
        let x = x.clamp(0.0, 1.0);
        ((if raw { x } else { aztek_render::texture::linear_to_srgb(x) }) * 255.0 + 0.5) as u8
    })
}

/// Assign/Edit Textures: a picture to paint on for the attribute of every material on the shapes. Returns the file nodes.
pub fn assign(s: &mut Session, shapes: &[NodeId]) -> CmdResult<Vec<String>> {
    let attr = s.paint3d.attr.clone();
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for &shape in shapes {
        for (sg, _) in shading::membership_of(&s.graph, shape) {
            let Some(mat) = shading::material_of_group(&s.graph, sg).filter(|m| !seen.contains(m)) else { continue };
            seen.push(mat);
            let Some((plug, name, raw)) = painted_plug(&s.graph, mat, &attr) else { continue };
            let mat_name = s.graph.path(mat);
            let bump = attr == "bumpMap";
            let [w, h] = s.paint3d.size;
            let (file, pixels, size) = match fed(&s.graph, &plug, bump) {
                Fed::Other(n) => fail!("3D Paint: {mat_name}.{name} is driven by {}. Convert it to a file texture first.", s.graph.path(n)),
                Fed::File(f) => {
                    let had = picture_of(s, f).and_then(|p| Some((load(&p).ok()?, p)));
                    match had {
                        // One of its own already, at the size asked for: painted on as it is.
                        Some((c, p)) if is_own(s, &p) && [c.width, c.height] == [w, h] => {
                            out.push(s.graph.path(f));
                            continue;
                        }
                        Some((c, _)) => {
                            let img = image::RgbaImage::from_raw(c.width, c.height, c.rgba.to_vec()).ok_or_else(|| CommandError::new("3D Paint: the picture has no pixels"))?;
                            let img = if [c.width, c.height] == [w, h] { img } else { image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle) };
                            (Some(f), img.into_raw(), [w, h])
                        }
                        None => (Some(f), vec![255; (w * h * 4) as usize], [w, h]),
                    }
                }
                Fed::Nothing => {
                    let fill = if bump {
                        [128; 3]
                    } else {
                        let v = s.graph.value(&plug).map(|v| v.scalar().map_or_else(|| v.as_vec3(), DVec3::splat)).unwrap_or(DVec3::splat(0.5));
                        encoded(v.as_vec3(), raw)
                    };
                    (None, (0..w * h).flat_map(|_| [fill[0], fill[1], fill[2], 255]).collect(), [w, h])
                }
            };
            let path = new_path(s, shape, &attr);
            hold(&path, size[0], size[1], Arc::new(pixels), false);
            write(&path).map_err(|e| CommandError::new(format!("3D Paint: {e}")))?;
            let file = match file {
                Some(f) => s.graph.path(f),
                None => {
                    let f = s.run("shadingNode", json!({"args": ["file"], "asTexture": true}))?.as_str().unwrap_or_default().to_string();
                    let place = s.run("shadingNode", json!({"args": ["place2dTexture"], "asUtility": true}))?.as_str().unwrap_or_default().to_string();
                    s.run("defaultNavigation", json!({"connectToExisting": true, "source": place, "destination": f}))?;
                    if raw {
                        s.run("setAttr", json!({"args": [format!("{f}.colorSpace"), "Raw"], "type": "string"}))?;
                    }
                    if bump {
                        let b = s.run("shadingNode", json!({"args": ["bump2d"], "asUtility": true}))?.as_str().unwrap_or_default().to_string();
                        s.run("setAttr", json!({"args": [format!("{f}.alphaIsLuminance"), true]}))?;
                        s.run("connectAttr", json!({"args": [format!("{f}.outAlpha"), format!("{b}.bumpValue")]}))?;
                        s.run("connectAttr", json!({"args": [format!("{b}.outNormal"), format!("{mat_name}.normalCamera")]}))?;
                    } else if s.graph.value(&plug).is_ok_and(|v| v.scalar().is_some()) {
                        s.run("setAttr", json!({"args": [format!("{f}.alphaIsLuminance"), true]}))?;
                        s.run("connectAttr", json!({"args": [format!("{f}.outAlpha"), format!("{mat_name}.{name}")]}))?;
                    } else {
                        s.run("connectAttr", json!({"args": [format!("{f}.outColor"), format!("{mat_name}.{name}")]}))?;
                    }
                    f
                }
            };
            s.run("setAttr", json!({"args": [format!("{file}.fileTextureName"), path], "type": "string"}))?;
            out.push(file);
        }
    }
    if out.is_empty() {
        fail!("3D Paint: select a surface whose material has {attr}");
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------
// Strokes

struct Tri {
    uv: [DVec2; 3],
    at: [DVec3; 3],
    normal: DVec3,
    /// Its pixels' box: x0, y0, x1, y1, the last ones out.
    bbox: [i32; 4],
}

impl Tri {
    /// Barycentric coordinates of a pixel's middle.
    fn bary(&self, x: i32, y: i32) -> Option<DVec3> {
        let p = DVec2::new(x as f64 + 0.5, y as f64 + 0.5) - self.uv[0];
        let (a, b) = (self.uv[1] - self.uv[0], self.uv[2] - self.uv[0]);
        let det = a.perp_dot(b);
        (det.abs() > 1e-12).then(|| {
            let (v, w) = (p.perp_dot(b) / det, a.perp_dot(p) / det);
            DVec3::new(1.0 - v - w, v, w)
        })
    }

    /// The point on the surface a pixel shows; one just off the triangle shows the edge's.
    fn world(&self, x: i32, y: i32) -> Option<DVec3> {
        let b = self.bary(x, y)?.max(DVec3::ZERO);
        let b = b / b.element_sum().max(1e-12);
        Some(self.at[0] * b.x + self.at[1] * b.y + self.at[2] * b.z)
    }
}

/// One picture under the brush, and which triangle each of its pixels belongs to.
struct Layer {
    path: String,
    raw: bool,
    width: i32,
    height: i32,
    base: Arc<Vec<u8>>,
    now: Vec<u8>,
    /// What the pixels were when last saved by hand, or first loaded: what Erase brings back.
    erase: Arc<Vec<u8>>,
    cover: Vec<f32>,
    tris: Vec<Tri>,
    owner: Vec<u32>,
    carried: Option<Vec3>,
    touched: Option<[i32; 4]>,
}

const NOBODY: u32 = u32::MAX;
/// How far paint runs past a shell's edge, pixels.
const BLEED: i32 = 2;

pub struct Stroke {
    layers: Vec<Layer>,
    bvh: Option<(Arc<Mesh>, MeshBvh, DMat4)>,
    world: DMat4,
    last: Option<DVec3>,
    clone_by: Option<DVec3>,
}

static ERASE: LazyLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> = LazyLock::new(Default::default);

fn build_layer(path: String, raw: bool, c: Canvas, mesh: &Mesh, world: &DMat4, faces: &dyn Fn(u32) -> bool, extend: bool) -> Layer {
    let (w, h) = (c.width as i32, c.height as i32);
    let uvs = mesh.corner_attrs().get::<[f32; 2]>(crate::uv_ops::UV);
    let t = triangulate(mesh, &TriangulateOptions::default());
    let mut tris = Vec::new();
    for k in 0..t.faces.len() {
        if !faces(t.faces[k]) || uvs.is_empty() {
            continue;
        }
        let c = [t.corners[k * 3], t.corners[k * 3 + 1], t.corners[k * 3 + 2]];
        let uv = c.map(|c| uvs.get(c as usize).map_or(DVec2::ZERO, |u| DVec2::new(u[0] as f64, u[1] as f64)));
        // A shell in another tile paints the same picture, which repeats.
        let tile = ((uv[0] + uv[1] + uv[2]) / 3.0).floor();
        let uv = uv.map(|u| DVec2::new((u.x - tile.x) * w as f64, (1.0 - (u.y - tile.y)) * h as f64));
        let at = c.map(|c| world.transform_point3(mesh.position(mesh.corner_point(c))));
        let (lo, hi) = (uv[0].min(uv[1]).min(uv[2]), uv[0].max(uv[1]).max(uv[2]));
        let m = if extend { BLEED } else { 0 };
        let bbox = [(lo.x.floor() as i32 - m).max(0), (lo.y.floor() as i32 - m).max(0), (hi.x.ceil() as i32 + m).min(w), (hi.y.ceil() as i32 + m).min(h)];
        tris.push(Tri { uv, at, normal: (at[1] - at[0]).cross(at[2] - at[0]).normalize_or_zero(), bbox });
    }
    let mut owner = vec![NOBODY; (w * h) as usize];
    // Pixels inside a triangle first, then those just outside a shell.
    for bleed in [false, true] {
        if bleed && !extend {
            break;
        }
        for (k, t) in tris.iter().enumerate() {
            for y in t.bbox[1]..t.bbox[3] {
                for x in t.bbox[0]..t.bbox[2] {
                    let o = &mut owner[(y * w + x) as usize];
                    if *o != NOBODY {
                        continue;
                    }
                    let Some(b) = t.bary(x, y) else { continue };
                    let near = if bleed {
                        let c = b.max(DVec3::ZERO) / b.max(DVec3::ZERO).element_sum().max(1e-12);
                        let q = t.uv[0] * c.x + t.uv[1] * c.y + t.uv[2] * c.z;
                        (q - DVec2::new(x as f64 + 0.5, y as f64 + 0.5)).length() <= BLEED as f64
                    } else {
                        b.min_element() >= -1e-9
                    };
                    if near {
                        *o = k as u32;
                    }
                }
            }
        }
    }
    let erase = ERASE.lock().unwrap().entry(path.clone()).or_insert_with(|| c.rgba.clone()).clone();
    let erase = if erase.len() == c.rgba.len() { erase } else { c.rgba.clone() };
    Layer { path, raw, width: w, height: h, now: c.rgba.to_vec(), base: c.rgba, erase, cover: vec![0.0; (w * h) as usize], tris, owner, carried: None, touched: None }
}

fn blend(mode: &str, under: Vec3, over: Vec3) -> Vec3 {
    match mode {
        "lighten" => under.max(over),
        "darken" => under.min(over),
        "multiply" => under * over,
        "screen" => Vec3::ONE - (Vec3::ONE - under) * (Vec3::ONE - over),
        _ => over,
    }
}

impl Layer {
    fn pixel(&self, from: &[u8], i: usize) -> Vec3 {
        Vec3::new(from[i * 4] as f32, from[i * 4 + 1] as f32, from[i * 4 + 2] as f32) / 255.0
    }

    /// The pixels the brush touches, each with its share of the stamp and its place on the surface.
    fn under(&self, ctx: &Paint3dCtx, at: DVec3, normal: DVec3, radius: f64) -> Vec<(usize, f32, DVec3)> {
        let mut out = Vec::new();
        for (k, t) in self.tris.iter().enumerate() {
            let (lo, hi) = (t.at[0].min(t.at[1]).min(t.at[2]), t.at[0].max(t.at[1]).max(t.at[2]));
            // The far side of something thin isn't painted.
            if (at.clamp(lo, hi) - at).length() >= radius || t.normal.dot(normal) < -0.2 {
                continue;
            }
            for y in t.bbox[1]..t.bbox[3] {
                for x in t.bbox[0]..t.bbox[2] {
                    let i = (y * self.width + x) as usize;
                    if self.owner[i] != k as u32 {
                        continue;
                    }
                    let Some(p) = t.world(x, y) else { continue };
                    let d = p - at;
                    let w = ctx.stamp(d.length() / radius, d.abs().max_element() / radius);
                    if w > 0.0 {
                        out.push((i, w, p));
                    }
                }
            }
        }
        out
    }

    fn put(&mut self, i: usize, c: Vec3) {
        for (k, x) in c.to_array().into_iter().enumerate() {
            self.now[i * 4 + k] = (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
        self.now[i * 4 + 3] = 255;
        let (x, y) = (i as i32 % self.width, i as i32 / self.width);
        let t = self.touched.get_or_insert([x, y, x + 1, y + 1]);
        *t = [t[0].min(x), t[1].min(y), t[2].max(x + 1), t[3].max(y + 1)];
    }

    /// The mean of the pixels round one, of its own surface only.
    fn blurred(&self, from: &[u8], i: usize) -> Vec3 {
        let (x, y) = (i as i32 % self.width, i as i32 / self.width);
        let (mut sum, mut n) = (Vec3::ZERO, 0.0);
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= self.width || b >= self.height {
                    continue;
                }
                let j = (b * self.width + a) as usize;
                if self.owner[j] != NOBODY {
                    sum += self.pixel(from, j);
                    n += 1.0;
                }
            }
        }
        if n > 0.0 { sum / n } else { self.pixel(from, i) }
    }
}

impl Stroke {
    /// Starts on a shape as it is drawn: `mesh` in its own space, `world` its matrix.
    pub fn begin(s: &mut Session, shape: NodeId, mesh: &Arc<Mesh>, world: DMat4) -> CmdResult<Stroke> {
        let attr = s.paint3d.attr.clone();
        let groups = shading::membership_of(&s.graph, shape);
        let of = shading::face_groups(mesh, &groups);
        let mut layers = Vec::new();
        for (k, (sg, _)) in groups.iter().enumerate() {
            let Some((plug, _, raw)) = shading::material_of_group(&s.graph, *sg).and_then(|m| painted_plug(&s.graph, m, &attr)) else { continue };
            let Fed::File(file) = fed(&s.graph, &plug, attr == "bumpMap") else { continue };
            let Some(mut path) = picture_of(s, file) else { continue };
            if !is_own(s, &path) {
                // Somebody's own picture: a copy is painted, at its own size.
                let c = load(&path).map_err(CommandError::new)?;
                let copy = new_path(s, shape, &attr);
                hold(&copy, c.width, c.height, c.rgba.clone(), false);
                write(&copy).map_err(|e| CommandError::new(format!("3D Paint: {e}")))?;
                let node = s.graph.path(file);
                s.run("setAttr", json!({"args": [format!("{node}.fileTextureName"), copy], "type": "string"}))?;
                path = copy;
            }
            let c = load(&path).map_err(CommandError::new)?;
            layers.push(build_layer(path, raw, c, mesh, &world, &|f| of.get(f as usize).is_some_and(|&g| g == k), s.paint3d.extend));
        }
        if layers.is_empty() {
            fail!("3D Paint: the surface has no file texture on {attr}. Assign one with Assign/Edit Textures in the tool's settings.");
        }
        if layers.iter().all(|l| l.tris.is_empty()) {
            fail!("3D Paint: the surface has no UVs to paint through");
        }
        let bvh = (s.paint3d.operation == "Clone").then(|| (mesh.clone(), MeshBvh::new(mesh), world.inverse()));
        Ok(Stroke { layers, bvh, world, last: None, clone_by: None })
    }

    /// The colour the picture had at the start of the stroke, at the place on the surface nearest a point.
    fn sample(&self, p: DVec3) -> Option<Vec3> {
        let (_, bvh, back) = self.bvh.as_ref()?;
        let q = self.world.transform_point3(bvh.closest_point(back.transform_point3(p))?.point);
        // The triangle it is on, and the pixel there.
        self.layers
            .iter()
            .flat_map(|l| l.tris.iter().map(move |t| (l, t)))
            .filter_map(|(l, t)| {
                let (e1, e2, d) = (t.at[1] - t.at[0], t.at[2] - t.at[0], q - t.at[0]);
                let (a, b, c, e, f) = (e1.dot(e1), e1.dot(e2), e2.dot(e2), d.dot(e1), d.dot(e2));
                let den = a * c - b * b;
                if den.abs() < 1e-18 {
                    return None;
                }
                let (v, w) = ((c * e - b * f) / den, (a * f - b * e) / den);
                let k = DVec3::new(1.0 - v - w, v, w);
                let off = d.dot(t.normal).abs() + (-k.min_element()).max(0.0) * a.sqrt();
                Some((off, l, t.uv[0] * k.x + t.uv[1] * k.y + t.uv[2] * k.z))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, l, uv)| {
                let (x, y) = ((uv.x as i32).clamp(0, l.width - 1), (uv.y as i32).clamp(0, l.height - 1));
                l.pixel(&l.base, (y * l.width + x) as usize)
            })
    }

    pub fn dab(&mut self, ctx: &Paint3dCtx, at: DVec3, normal: DVec3, pressure: f64, erase: bool, blur: bool) {
        let low = ctx.lower_radius.min(ctx.radius);
        let radius = (low + (ctx.radius - low) * pressure).max(1e-9);
        if self.clone_by.is_none() {
            self.clone_by = ctx.clone_from.map(|c| c - at);
        }
        let from = self.last.unwrap_or(at);
        let steps = ((at - from).length() / (radius * 0.3)).ceil().clamp(1.0, 64.0) as usize;
        for k in 1..=steps {
            let p = from.lerp(at, k as f64 / steps as f64);
            self.stamp(ctx, p, normal, radius, erase, blur);
            if ctx.reflection {
                let flip = match ctx.reflection_axis.as_str() {
                    "y" => DVec3::new(1.0, -1.0, 1.0),
                    "z" => DVec3::new(1.0, 1.0, -1.0),
                    _ => DVec3::new(-1.0, 1.0, 1.0),
                };
                let back = self.world.inverse();
                let q = self.world.transform_point3(back.transform_point3(p) * flip);
                let n = self.world.transform_vector3(back.transform_vector3(normal) * flip).normalize_or_zero();
                self.stamp(ctx, q, n, radius, erase, blur);
            }
        }
        self.last = Some(at);
        self.show();
    }

    fn stamp(&mut self, ctx: &Paint3dCtx, at: DVec3, normal: DVec3, radius: f64, erase: bool, blur: bool) {
        let op = if erase { "Erase" } else if blur { "Blur" } else { ctx.operation.as_str() };
        for n in 0..self.layers.len() {
            let hit = self.layers[n].under(ctx, at, normal, radius);
            if hit.is_empty() {
                continue;
            }
            let copied: Vec<Option<Vec3>> = match (op, self.clone_by) {
                ("Clone", Some(by)) => hit.iter().map(|h| self.sample(h.2 + by)).collect(),
                _ => Vec::new(),
            };
            let l = &mut self.layers[n];
            let over = Vec3::from_array(encoded(ctx.color, l.raw).map(|x| x as f32 / 255.0));
            match op {
                "Blur" | "Smear" => {
                    let from = l.now.clone();
                    let total: f32 = hit.iter().map(|h| h.1).sum();
                    let mean = hit.iter().fold(Vec3::ZERO, |s, h| s + l.pixel(&from, h.0) * h.1) / total.max(1e-6);
                    // Smear carries the colour it passes over along with it.
                    let carried = l.carried.map_or(mean, |c| c.lerp(mean, 0.25));
                    for (i, w, _) in &hit {
                        let was = l.pixel(&from, *i);
                        let to = if op == "Blur" { l.blurred(&from, *i) } else { carried };
                        l.put(*i, was.lerp(to, w * ctx.opacity as f32));
                    }
                    l.carried = Some(carried);
                }
                _ => {
                    for (j, (i, w, _)) in hit.iter().enumerate() {
                        let had = l.cover[*i];
                        let c = if ctx.accumulate { (had + w * ctx.opacity as f32 * 0.25).min(1.0) } else { had.max(w * ctx.opacity as f32) };
                        l.cover[*i] = c;
                        let under = l.pixel(&l.base, *i);
                        let to = match op {
                            "Erase" => l.pixel(&l.erase, *i),
                            "Clone" => copied.get(j).copied().flatten().unwrap_or(under),
                            _ => blend(&ctx.blend, under, over),
                        };
                        l.put(*i, under.lerp(to, c));
                    }
                }
            }
        }
    }

    /// Flood: the whole surface in the flood colour, or erased.
    pub fn flood(&mut self, ctx: &Paint3dCtx) {
        for l in &mut self.layers {
            let over = Vec3::from_array(encoded(ctx.flood_color, l.raw).map(|x| x as f32 / 255.0));
            for i in (0..l.owner.len()).filter(|&i| l.owner[i] != NOBODY).collect::<Vec<_>>() {
                let under = l.pixel(&l.base, i);
                let to = if ctx.operation == "Erase" { l.pixel(&l.erase, i) } else { blend(&ctx.blend, under, over) };
                l.put(i, under.lerp(to, ctx.flood_opacity as f32));
            }
        }
        self.show();
    }

    /// The pixels so far, to the views.
    fn show(&self) {
        for l in self.layers.iter().filter(|l| l.touched.is_some()) {
            hold(&l.path, l.width as u32, l.height as u32, Arc::new(l.now.clone()), false);
        }
    }

    /// The end: to disk when strokes are saved, and one step to undo.
    pub fn end(self, s: &mut Session) -> CmdResult<()> {
        let save = s.paint3d.save_on_stroke;
        for l in self.layers {
            let Some([x0, y0, x1, y1]) = l.touched else { continue };
            if save {
                write(&l.path).map_err(|e| CommandError::new(format!("3D Paint: {e}")))?;
            }
            let w = l.width;
            let part = |px: &[u8]| -> Vec<u8> { (y0..y1).flat_map(|y| px[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize].to_vec()).collect() };
            let put = move |path: &str, piece: &[u8]| {
                let Ok(c) = load(path) else { return };
                if c.width as i32 != w || (c.height as i32) < y1 {
                    return;
                }
                let mut px = c.rgba.to_vec();
                let row = ((x1 - x0) * 4) as usize;
                for (k, y) in (y0..y1).enumerate() {
                    let at = ((y * w + x0) * 4) as usize;
                    px[at..at + row].copy_from_slice(&piece[k * row..(k + 1) * row]);
                }
                hold(path, c.width, c.height, Arc::new(px), false);
                if save {
                    let _ = write(path);
                }
            };
            let (before, after) = (part(&l.base), part(&l.now));
            let bytes = before.len() * 2 + 128;
            let (p, q) = (l.path.clone(), l.path);
            s.graph.undo_stack_mut().record(aztek_undo::FnAction::new(move |_| put(&p, &before), move |_| put(&q, &after)).sized(bytes, Default::default()));
        }
        Ok(())
    }
}

/// The selected surfaces, as art3dPaintCtx's actions take them.
pub fn targets(s: &Session) -> Vec<NodeId> {
    crate::putty::targets(s)
}

/// A shape's mesh as the views draw it, with its UVs from 0 to 1.
pub fn drawn_mesh(s: &mut Session, shape: NodeId) -> Option<Arc<Mesh>> {
    if crate::surfaces::is_surface(&s.graph, shape) {
        let f = crate::surfaces::local_surface(&mut s.graph, shape)?;
        return Some(Arc::new(f.tessellate(8, 8)));
    }
    crate::components::mesh_of(&mut s.graph, shape)
}

/// art3dPaintCtx's actions on the selected surfaces.
pub fn act(s: &mut Session, flags: &Map<String, Value>) -> CmdResult<()> {
    let asked = |k: &str| flags.get(k).is_some_and(on);
    let shapes = targets(s);
    if asked("assigntxt") || asked("resizetxt") {
        assign(s, &shapes)?;
    }
    if asked("clear") {
        for shape in shapes {
            let Some(mesh) = drawn_mesh(s, shape) else { continue };
            let mut st = Stroke::begin(s, shape, &mesh, DMat4::IDENTITY)?;
            st.flood(&s.paint3d.clone());
            st.end(s)?;
        }
    }
    if asked("savetexture") {
        save_all().map_err(|e| CommandError::new(format!("3D Paint: {e}")))?;
    }
    if asked("reloadtexfile") {
        // What is on disk again, for pictures another program changed.
        HELD.lock().unwrap().retain(|_, c| c.saved.is_none());
        ERASE.lock().unwrap().clear();
    }
    if asked("updateEraseTex") {
        let now: Vec<(String, Arc<Vec<u8>>)> = HELD.lock().unwrap().iter().map(|(p, c)| (p.clone(), c.rgba.clone())).collect();
        ERASE.lock().unwrap().extend(now);
    }
    Ok(())
}
