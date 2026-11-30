//! XJEN collections: the reference's original grooming system, where a palette (`xgmPalette`) of descriptions keeps
//! its settings in a `.xgen` file beside the scene and its maps in the project's `xgen/collections/<palette>` folder.
//! Scenes keep the palette and its descriptions as they came; this reads the `.xgen` file and the maps they name
//! and grows each description's hair on its patches, for the views and for Harold.

pub mod expr;
pub mod grow;
pub mod maps;
pub mod xgen_file;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use glam::{DMat4, Vec2};

use crate::graph::Graph;
use crate::harold::strands::{self, Strands};
use crate::mesh_nodes::MeshNode;
use crate::plug::{NodeId, PlugValue};
use crate::transform::DagNode;
use grow::{Hair, Maps, Recipe};

/// The collection node types kept as they came from the file and read here (with the `.xgen` file), so loading them
/// is not reported as a type that isn't here.
pub const READ_TYPES: &[&str] = &["xgmPalette", "xgmDescription", "xgmSubdPatch", "xgmSplineGuide", "xgmMakeGuide", "igmDescription"];

/// The most hair the views draw of one description; the renderer takes all of it.
const VIEW_MAX: usize = 150_000;

/// Where the open scene is and its project's root, for finding the `.xgen` files and the maps.
#[derive(Clone, Debug, Default)]
struct Places {
    scene: Option<PathBuf>,
    workspace: Option<PathBuf>,
}

fn places() -> &'static Mutex<Places> {
    static P: Mutex<Places> = Mutex::new(Places { scene: None, workspace: None });
    &P
}

/// Called when a scene has been read: where it is, and its workspace's root. Grown hair is forgotten. Returns what
/// is missing for its palettes to grow (their `.xgen` file, their maps' folder), for the file's warnings.
pub fn scene_opened(s: &mut crate::Session) -> Vec<String> {
    let ws = s
        .run("workspace", serde_json::json!({"query": true, "queried": ["rootDirectory"]}))
        .ok()
        .and_then(|v| v.as_str().map(PathBuf::from));
    *places().lock().unwrap() = Places { scene: s.scene_path.as_ref().map(PathBuf::from), workspace: ws };
    cache().lock().unwrap().clear();
    maps::clear();
    let g = &s.graph;
    let mut out = Vec::new();
    for p in palettes(g) {
        let name = g.node(p).map(|n| n.name().to_string()).unwrap_or_default();
        let Some(file) = xgen_file(g, p) else {
            let want = held_string(g, p, "xfn").unwrap_or_default();
            out.push(format!("xgmPalette {name}: {want} isn't beside the scene or in its project, so its hair isn't grown"));
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        let pal = xgen_file::parse(&text);
        if data_folder(&pal).is_none() {
            out.push(format!("xgmPalette {name}: its maps' folder (xgen/collections/{}) isn't in the scene's project, so its hair grows without its maps", pal.name));
        }
    }
    out
}

/// The palette's data folder and the project it is in, when found.
fn data_folder(pal: &xgen_file::Palette) -> Option<(PathBuf, PathBuf)> {
    let data_path = data_path(pal);
    let roots = project_roots(pal.attrs.get("xgProjectPath").map(String::as_str));
    roots.into_iter().find_map(|r| {
        let d = expand(&data_path, &r, Path::new(""), "");
        d.is_dir().then_some((r, d))
    })
}

fn data_path(pal: &xgen_file::Palette) -> String {
    let p = pal.attrs.get("xgDataPath").cloned().unwrap_or_else(|| format!("${{PROJECT}}xgen/collections/{}", pal.name));
    p.split(';').next().unwrap_or("").to_string()
}

fn string_attr(g: &Graph, id: NodeId, name: &str) -> Option<String> {
    let n = g.node(id)?;
    match n.data().value(n.ty().attr_index(name)?) {
        PlugValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// A node held as it came from the file, by the type it had there.
fn held_type(g: &Graph, id: NodeId) -> Option<String> {
    string_attr(g, id, "fty")
}

/// A value the held node's file set, from its kept lines: `setAttr ".xfn" -type "string" "name.xgen";`.
fn held_string(g: &Graph, id: NodeId, attr: &str) -> Option<String> {
    let lines = string_attr(g, id, "fat")?;
    let key = format!("setAttr \".{attr}\" -type \"string\" \"");
    let line = lines.lines().find(|l| l.contains(&key))?;
    let rest = &line[line.find(&key)? + key.len()..];
    Some(rest[..rest.rfind('"')?].to_string())
}

/// The palettes in the scene.
pub fn palettes(g: &Graph) -> Vec<NodeId> {
    let mut v: Vec<NodeId> = g.nodes().into_iter().filter(|&id| held_type(g, id).as_deref() == Some("xgmPalette")).collect();
    v.sort_unstable();
    v
}

/// Folders a `${PROJECT}` may stand for, the likeliest first: the workspace's root, the scene's folder's parent
/// (a project's `scenes` folder), the scene's folder, and the project the file was written in.
fn project_roots(written: Option<&str>) -> Vec<PathBuf> {
    let p = places().lock().unwrap().clone();
    let mut out = Vec::new();
    if let Some(w) = p.workspace {
        out.push(w);
    }
    if let Some(dir) = p.scene.as_ref().and_then(|s| s.parent()) {
        if let Some(up) = dir.parent() {
            out.push(up.to_path_buf());
        }
        out.push(dir.to_path_buf());
    }
    if let Some(w) = written.filter(|w| !w.is_empty()) {
        out.push(PathBuf::from(w));
    }
    out.dedup();
    out
}

fn expand(path: &str, project: &Path, desc: &Path, module: &str) -> PathBuf {
    let mut root = project.to_string_lossy().into_owned();
    if !root.ends_with('/') && !root.ends_with('\\') {
        root.push('/');
    }
    let s = path.replace("${PROJECT}", &root).replace("${DESC}", &desc.to_string_lossy()).replace("${FXMODULE}", module);
    PathBuf::from(s)
}

/// The `.xgen` file a palette names: beside the scene, or in a project folder or its `scenes` folder.
fn xgen_file(g: &Graph, palette: NodeId) -> Option<PathBuf> {
    let name = held_string(g, palette, "xfn").or_else(|| held_string(g, palette, "xgFileName"))?;
    if name.is_empty() {
        return None;
    }
    let file = Path::new(&name).file_name()?.to_owned();
    let scene_dir = places().lock().unwrap().scene.as_ref().and_then(|s| s.parent().map(Path::to_path_buf));
    let mut dirs: Vec<PathBuf> = scene_dir.into_iter().collect();
    for r in project_roots(None) {
        dirs.push(r.join("scenes"));
        dirs.push(r);
    }
    let direct = PathBuf::from(&name);
    if direct.is_absolute() && direct.is_file() {
        return Some(direct);
    }
    dirs.into_iter().map(|d| d.join(&file)).find(|p| p.is_file())
}

/// One description's hair on one patch, ready for the views and Harold.
#[derive(Clone)]
struct Grown {
    description: NodeId,
    mesh: NodeId,
    hairs: Arc<Vec<Hair>>,
    color: [f32; 3],
}

#[derive(Default)]
struct Cached {
    /// What it was grown from: each patch mesh's data, by address, so a deformed mesh grows it again.
    key: Vec<usize>,
    grown: Vec<Grown>,
    problems: Vec<String>,
}

fn cache() -> &'static Mutex<HashMap<NodeId, Cached>> {
    static C: std::sync::OnceLock<Mutex<HashMap<NodeId, Cached>>> = std::sync::OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A description node of the palette by name: the held `xgmDescription` shape under the transform of that name.
fn description_node(g: &Graph, palette: NodeId, name: &str) -> Option<NodeId> {
    let xf = g.children(palette).iter().copied().find(|&c| g.node(c).is_some_and(|n| n.name() == name))?;
    g.children(xf).iter().copied().find(|&c| held_type(g, c).as_deref() == Some("xgmDescription")).or(Some(xf))
}

/// The mesh shape a patch grows on, by the mesh transform's name.
fn patch_mesh(g: &Graph, name: &str) -> Option<NodeId> {
    let id = g.find(name).ok().flatten()?;
    crate::dag::shape_of_type(g, id, "mesh")
}

/// Grows (or takes from the cache) a palette's hair.
fn palette_hair(g: &Graph, palette: NodeId) -> Vec<Grown> {
    let Some(file) = xgen_file(g, palette) else {
        remember_problem(palette, "the palette's .xgen file was not found beside the scene or in its project".into());
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(&file) else { return Vec::new() };
    let pal = xgen_file::parse(&text);
    // The mesh data each patch grows from, to know when to grow again.
    let mut key = vec![file.to_string_lossy().len()];
    let meshes: HashMap<String, (NodeId, Arc<aztek_geo::Mesh>)> = pal
        .descriptions
        .iter()
        .flat_map(|d| d.patches.iter().map(|p| p.name.clone()))
        .filter_map(|name| {
            let shape = patch_mesh(g, &name)?;
            let m = g.node(shape)?.data().mesh(MeshNode::OUT_MESH).cloned()?;
            Some((name, (shape, m)))
        })
        .collect();
    let mut names: Vec<&String> = meshes.keys().collect();
    names.sort();
    for n in names {
        key.push(Arc::as_ptr(&meshes[n].1) as usize);
    }
    if let Some(c) = cache().lock().unwrap().get(&palette) {
        if c.key == key {
            return c.grown.clone();
        }
    }
    // The project whose xgen folder holds this palette's data.
    let mut problems = Vec::new();
    let (project, data_dir) = match data_folder(&pal) {
        Some(found) => found,
        None => {
            problems.push(format!("the palette's maps ({}) were not found in the scene's project", data_path(&pal)));
            (PathBuf::new(), PathBuf::new())
        }
    };
    let mut grown = Vec::new();
    for (di, desc) in pal.descriptions.iter().enumerate() {
        let Some(node) = description_node(g, palette, &desc.name) else { continue };
        let desc_dir = data_dir.join(&desc.name);
        for patch in &desc.patches {
            let Some((shape, mesh)) = meshes.get(&patch.name) else {
                problems.push(format!("{}: the mesh {} is not in the scene", desc.name, patch.name));
                continue;
            };
            // The maps the expressions read, each the patch's file in the folder named.
            let mut by_path = HashMap::new();
            for o in &desc.objects {
                let module = o.get("name").unwrap_or("");
                for (_, v) in &o.attrs {
                    for m in expr::Expr::parse(v).maps() {
                        let folder = expand(&m, &project, &desc_dir, module);
                        let file = if folder.extension().is_some_and(|e| e == "ptx") { folder } else { folder.join(format!("{}.ptx", patch.name)) };
                        let loaded = maps::get(&file);
                        if loaded.is_none() {
                            problems.push(format!("{}: map {} not found", desc.name, file.display()));
                        }
                        by_path.insert(m, loaded);
                    }
                }
            }
            let faces = grow::ptex_faces(mesh);
            let patch_faces: Vec<u32> = if patch.faces.is_empty() { (0..faces.len() as u32).collect() } else { patch.faces.clone() };
            let maps = Maps { by_path };
            let recipe = Recipe::new(desc, &maps, (palette as u64) << 8 | di as u64);
            let hairs = recipe.grow(&faces, &patch_faces);
            let sample = hairs.iter().step_by((hairs.len() / 2000).max(1));
            let (sum, count) = sample.fold(([0f32; 3], 0usize), |(s, k), h| ([s[0] + h.color[0], s[1] + h.color[1], s[2] + h.color[2]], k + 1));
            let color = if count > 0 { [sum[0] / count as f32, sum[1] / count as f32, sum[2] / count as f32] } else { [0.5; 3] };
            grown.push(Grown { description: node, mesh: *shape, hairs: Arc::new(hairs), color });
        }
    }
    problems.sort();
    problems.dedup();
    cache().lock().unwrap().insert(palette, Cached { key, grown: grown.clone(), problems });
    grown
}

fn remember_problem(palette: NodeId, p: String) {
    let mut c = cache().lock().unwrap();
    let e = c.entry(palette).or_default();
    if !e.problems.contains(&p) {
        e.problems.push(p);
    }
}

/// What kept a palette's hair from growing in full, as last grown.
pub fn problems(palette: NodeId) -> Vec<String> {
    cache().lock().unwrap().get(&palette).map(|c| c.problems.clone()).unwrap_or_default()
}

/// The number of hairs each description of a palette grew, as last grown.
pub fn counts(g: &Graph, palette: NodeId) -> Vec<(String, usize)> {
    let grown = palette_hair(g, palette);
    let mut out: Vec<(String, usize)> = Vec::new();
    for gr in grown {
        let name = g.node(crate::dag::transform_of(g, gr.description)).map(|n| n.name().to_string()).unwrap_or_default();
        match out.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 += gr.hairs.len(),
            None => out.push((name, gr.hairs.len())),
        }
    }
    out
}

fn to_strands(g: &Graph, gr: &Grown, keep: f64) -> Strands {
    let mut st = Strands { shape: gr.description, ..Default::default() };
    for h in gr.hairs.iter() {
        if keep < 1.0 && crate::xjen::hash01(h.id) >= keep {
            continue;
        }
        st.counts.push(h.points.len() as u32);
        st.points.extend(h.points.iter().map(|p| p.as_vec3()));
        st.radius.extend(h.widths.iter().map(|w| w * 0.5));
        st.root_uv.push(Vec2::new(h.u as f32, h.v as f32));
    }
    // Grown in the patch mesh's space: placed with it.
    st.world = g.node(gr.mesh).map(|n| n.data().matrix(DagNode::WORLD_MATRIX)).unwrap_or(DMat4::IDENTITY);
    st.color = gr.color;
    st
}

fn shown(g: &Graph, gr: &Grown) -> bool {
    crate::harold::visible(g, gr.description) || g.node(gr.description).is_none()
}

fn view_source(g: &Graph) -> Vec<Strands> {
    let mut out = Vec::new();
    for p in palettes(g) {
        if !crate::harold::visible(g, p) {
            continue;
        }
        for gr in palette_hair(g, p).iter().filter(|gr| shown(g, gr)) {
            let keep = (VIEW_MAX as f64 / gr.hairs.len().max(1) as f64).min(1.0);
            out.push(to_strands(g, gr, keep));
        }
    }
    out
}

fn render_source(g: &mut Graph) -> Vec<Strands> {
    g.evaluate();
    let g: &Graph = g;
    let mut out = Vec::new();
    for p in palettes(g) {
        if !crate::harold::visible(g, p) {
            continue;
        }
        for gr in palette_hair(g, p).iter().filter(|gr| shown(g, gr)) {
            out.push(to_strands(g, gr, 1.0));
        }
    }
    out
}

/// Puts collection hair in the views and in Harold.
pub fn register_strands() {
    strands::register("xjen_collections", render_source);
    strands::register_view("xjen_collections", view_source);
}

pub fn unregister_strands() {
    strands::unregister("xjen_collections");
}
