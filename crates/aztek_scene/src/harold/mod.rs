//! Harold, the renderer, from the scene: everything the viewport draws at the frame, translated into the renderer's
//! scene. Meshes are kept between translations by the identity of their evaluated mesh, so an interactive render after
//! a light or material edit reuses every mesh, and one after a deformation refits rather than rebuilds.

pub mod bake;
pub mod commands;
pub mod compat;
pub mod displace;
pub mod external;
pub mod lights;
pub mod materials;
pub mod network;
pub mod settings;
pub mod strands;
pub mod swatch;
pub mod viewport;

use std::collections::HashMap;
use std::sync::Arc;

use aztek_geo::Mesh;
use aztek_render::geom::{vis, Instance, MeshData};
use aztek_render::scene::{Atmosphere, Scene};
use aztek_render::shader::{Input, Material};
use aztek_render::texture::TextureCache;
use glam::{Mat4, Vec2, Vec3};
use rayon::prelude::*;

use crate::graph::Graph;
use crate::shading::Groups;
use crate::mesh_nodes::MeshNode;
use crate::plug::{NodeId, NO_NODE};
use crate::session::Session;
use crate::surfaces::SurfaceShape;
use crate::transform::DagNode;
use network::{get_b, get_f, NetBuilder};

pub const FORMATS: &[&str] = &["exr", "png", "tif", "tiff", "jpg", "jpeg", "tga"];

/// What one render asks for beyond the scene's settings.
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub camera: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// x0, y0, x1, y1 in pixels.
    pub region: Option<[u32; 4]>,
    /// Interactive: motion blur off unless asked, preview passes on.
    pub interactive: bool,
    /// Without subdivision or displacement, whatever the render settings say.
    pub no_subdivision: bool,
    pub no_displacement: bool,
    /// Without the default lights a scene with none is lit by.
    pub no_default_light: bool,
    /// AOVs to add to the scene's.
    pub aovs: Vec<String>,
    /// Per object path, the UV set its render mesh carries. An object not named here keeps its current set.
    pub uv_sets: HashMap<String, String>,
    /// Per object path, the (source UV set used for shading, target UV set used for output layout) of a bake.
    pub uv_pairs: HashMap<String, (String, String)>,
    /// Per texture or placement node name, the UV set it is explicitly linked to.
    pub uv_links: HashMap<String, String>,
}

/// One mesh as translated: the evaluated mesh it came from, and its subdivision, so the next translation can tell
/// whether it changed.
struct Cached {
    source: Arc<Mesh>,
    levels: u32,
    /// The source and target UV sets the mesh carries, empty for the current set.
    uv_key: (String, String, Vec<(String, String)>),
    data: Arc<MeshData>,
    /// Per triangle, the cage face it came from.
    tri_faces: Arc<Vec<u32>>,
    /// The shading groups the triangles' shader indices were made from.
    groups: Groups,
}

/// One shape's mesh to translate.
struct MeshJob<'a> {
    shape: NodeId,
    name: String,
    mesh: Arc<Mesh>,
    levels: u32,
    source: Option<String>,
    target: Option<String>,
    groups: &'a Groups,
}

/// How a mesh was come by.
enum Made {
    Reused,
    /// The same mesh with other shading groups.
    Shaded(Cached),
    Refit(Cached),
    Built(Cached),
}

/// Per triangle, which of the shape's shading groups draws it: through the cage face.
fn tri_shaders(mesh: &Mesh, groups: &Groups, tri_faces: &[u32]) -> Vec<u16> {
    let face_group = crate::shading::face_groups(mesh, groups);
    tri_faces.iter().map(|&f| face_group.get(f as usize).copied().filter(|&x| x != usize::MAX).unwrap_or(0) as u16).collect()
}

/// What survives between translations: meshes and the texture cache.
#[derive(Default)]
pub struct Translator {
    meshes: HashMap<NodeId, Cached>,
    /// The meshes of surfaces from outside the graph, by their geometry.
    external: external::Meshes,
    pub textures: Option<Arc<TextureCache>>,
    /// Statistics of the last translation.
    pub reused: usize,
    pub refit: usize,
    pub built: usize,
    /// The last translation lit the scene with the default lights, which follow the camera.
    pub camera_lights: bool,
}

pub(crate) fn visible(g: &Graph, id: NodeId) -> bool {
    let mut n = id;
    while n != NO_NODE {
        let Some(node) = g.node(n) else { return false };
        if node.ty().dag && !node.bool(DagNode::VISIBILITY) {
            return false;
        }
        if crate::draw_style::hidden_by_override(g, n) {
            return false;
        }
        n = g.parent(n);
    }
    crate::draw_style::display_kind(g, id) != crate::draw_style::DisplayKind::Template
}

fn mat4(m: &glam::DMat4) -> Mat4 {
    m.as_mat4()
}

/// A shape's evaluated mesh and world matrix now.
fn shape_state(g: &Graph, id: NodeId) -> Option<(Arc<Mesh>, glam::DMat4, i32)> {
    let n = g.node(id)?;
    let world = n.data().matrix(DagNode::WORLD_MATRIX);
    if n.ty().is_a("nurbsSurface") {
        return Some((n.data().mesh(SurfaceShape::OUT_MESH).cloned()?, world, 0));
    }
    Some((n.data().mesh(MeshNode::OUT_MESH).cloned()?, world, MeshNode::render_level(n) as i32))
}

/// Shapes to render: visible, not intermediate, not templated meshes and NURBS surfaces.
pub fn render_shapes(g: &mut Graph) -> Vec<NodeId> {
    g.evaluate();
    let mut out = Vec::new();
    for id in g.nodes() {
        let Some(n) = g.node(id) else { continue };
        let t = n.ty();
        if !(t.is_a("mesh") || t.is_a("nurbsSurface")) || n.bool(DagNode::INTERMEDIATE_OBJECT) {
            continue;
        }
        if visible(g, id) {
            out.push(id);
        }
    }
    out
}

/// Subdivision levels for a shape: its ai subdivision settings, or the smooth preview's.
fn subdiv_levels(g: &mut Graph, id: NodeId, smooth: i32, ignore: bool) -> u32 {
    if ignore {
        return 0;
    }
    let ty = get_f(g, id, "aiSubdivType", 0.0) as i64;
    if ty == 1 {
        return get_f(g, id, "aiSubdivIterations", 1.0).clamp(0.0, 6.0) as u32;
    }
    if smooth >= 1 {
        return smooth as u32;
    }
    0
}

/// The corner layer a named set lives in, as an index into the render mesh's UV lists. The current set is 0.
fn uv_layer(mesh: &Mesh, uv_set: Option<&str>) -> usize {
    let Some(set) = uv_set.filter(|s| !s.is_empty()) else { return 0 };
    crate::uv_sets::layer(mesh, set)
        .and_then(|layer| layer.strip_prefix("uv").and_then(|n| n.parse::<usize>().ok()))
        .unwrap_or(0)
}

fn build_mesh(name: &str, mesh: &Mesh, levels: u32, source: Option<&str>, target: Option<&str>, uv_slots: &HashMap<String, u32>) -> (MeshData, Vec<u32>) {
    let (data, tri_faces, _) = build_mesh_from(name, mesh, levels, source, target, uv_slots, None);
    (data, tri_faces)
}

/// The mesh, its triangles' cage faces, and whether `old`'s hierarchy, a mesh with the same triangles, was refit for it.
fn build_mesh_from(name: &str, mesh: &Mesh, levels: u32, source: Option<&str>, target: Option<&str>, uv_slots: &HashMap<String, u32>, old: Option<&Arc<MeshData>>) -> (MeshData, Vec<u32>, bool) {
    let target_layer = uv_layer(mesh, target);
    let source_layer = source.filter(|s| !s.is_empty()).map_or(target_layer, |s| uv_layer(mesh, Some(s)));
    let max_uv_sets = target_layer.max(source_layer).max(uv_slots.values().copied().max().unwrap_or(0) as usize) as i32 + 1;
    let (mesh, faces): (std::borrow::Cow<Mesh>, Option<Vec<u32>>) = if levels > 0 {
        let mut map = aztek_geo::ops::subdivide::SubdivideMap::default();
        let opts = aztek_geo::ops::subdivide::SubdivideOptions { levels: levels as i32, sharp_boundary: true, keep_hard_edges: false };
        let m = aztek_geo::ops::subdivide::subdivide(mesh, &opts, Some(&mut map));
        (std::borrow::Cow::Owned(m), Some(map.faces))
    } else {
        (std::borrow::Cow::Borrowed(mesh), None)
    };
    let opts = aztek_geo::render_mesh::RenderMeshOptions { max_uv_sets, tangents: false, colors: false, wireframe: false, sections: false, ..Default::default() };
    let rm = aztek_geo::render_mesh::build_render_mesh(&mesh, &opts);
    let conv = |u: &[[f32; 2]]| u.iter().map(|x| Vec2::new(x[0], x[1])).collect::<Vec<_>>();
    let uvs: Vec<Vec2> = rm.uvs.get(target_layer).map(|u| conv(u)).unwrap_or_default();
    let source_uvs: Vec<Vec2> = if source_layer != target_layer {
        rm.uvs.get(source_layer).map(|u| conv(u)).unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut uv_layers: Vec<(String, Vec<Vec2>)> = Vec::new();
    if !uv_slots.is_empty() {
        let mut ordered: Vec<(&String, u32)> = uv_slots.iter().map(|(k, &v)| (k, v)).collect();
        ordered.sort_by_key(|(_, slot)| *slot);
        uv_layers.resize(ordered.last().map_or(0, |(_, s)| *s as usize + 1), (String::new(), Vec::new()));
        for (set, slot) in ordered {
            let layer = uv_layer(&mesh, Some(set));
            uv_layers[slot as usize] = (set.clone(), rm.uvs.get(layer).map(|u| conv(u)).unwrap_or_default());
        }
    }
    let tris: Vec<[u32; 3]> = rm.indices.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let tri_faces: Vec<u32> = rm.triangle_faces.iter().map(|&f| faces.as_ref().map_or(f, |m| m.get(f as usize).copied().unwrap_or(f))).collect();
    let n = tris.len();
    let normals = if rm.normals.len() == rm.positions.len() { vec![rm.normals.clone()] } else { Vec::new() };
    let mut data = MeshData {
        name: name.into(),
        keys: vec![rm.positions.clone()],
        normals,
        uvs,
        source_uvs,
        uv_layers,
        tangents: Vec::new(),
        source_tangents: Vec::new(),
        tris,
        tri_shader: vec![0; n],
        bvh: Default::default(),
        tri_soa: Default::default(),
        curves: None,
    };
    let old = old.filter(|o| o.tris == data.tris && o.curves.is_none());
    data.build_from(old.map(|o| &o.bvh));
    (data, tri_faces, old.is_some())
}

fn uv_key(source: Option<&str>, target: Option<&str>, uv_slots: &HashMap<String, u32>) -> (String, String, Vec<(String, String)>) {
    let mut links: Vec<(String, String)> = uv_slots.iter().map(|(set, &slot)| (slot.to_string(), set.clone())).collect();
    links.sort();
    (source.unwrap_or("").into(), target.unwrap_or("").into(), links)
}

impl Translator {
    /// The renderer's mesh for a shape: the one kept when its evaluated mesh, UV sets and shading groups are the same,
    /// refit when only points moved.
    fn make(&self, job: &MeshJob, uv_slots: &HashMap<String, u32>) -> Made {
        let MeshJob { shape, name, mesh, levels, .. } = job;
        let (levels, source, target) = (*levels, job.source.as_deref(), job.target.as_deref());
        let wanted = uv_key(source, target, uv_slots);
        let kept = self.meshes.get(shape).filter(|c| c.levels == levels && c.uv_key == wanted);
        if let Some(c) = kept.filter(|c| Arc::ptr_eq(&c.source, mesh)) {
            if c.groups == *job.groups {
                return Made::Reused;
            }
            let tri_shader = tri_shaders(mesh, job.groups, &c.tri_faces);
            let data = if c.data.tri_shader == tri_shader { c.data.clone() } else { Arc::new(MeshData { tri_shader, ..(*c.data).clone() }) };
            return Made::Shaded(Cached { source: mesh.clone(), levels, uv_key: wanted, data, tri_faces: c.tri_faces.clone(), groups: job.groups.clone() });
        }
        // Same topology, points moved: a cheaper path when no subdivision is involved.
        let refit = kept.filter(|c| levels == 0 && c.source.only_points_differ(mesh)).map(|c| &c.data);
        let (mut data, tri_faces, fitted) = build_mesh_from(name, mesh, levels, source, target, uv_slots, refit);
        data.tri_shader = tri_shaders(mesh, job.groups, &tri_faces);
        let c = Cached { source: mesh.clone(), levels, uv_key: wanted, data: Arc::new(data), tri_faces: Arc::new(tri_faces), groups: job.groups.clone() };
        if fitted { Made::Refit(c) } else { Made::Built(c) }
    }

    /// Makes every mesh the jobs ask for, on all cores.
    fn make_all(&mut self, jobs: &[MeshJob], uv_slots: &HashMap<String, u32>) {
        let made: Vec<Made> = jobs.par_iter().map(|j| self.make(j, uv_slots)).collect();
        for (j, m) in jobs.iter().zip(made) {
            let c = match m {
                Made::Reused => {
                    self.reused += 1;
                    continue;
                }
                Made::Shaded(c) => {
                    self.reused += 1;
                    c
                }
                Made::Refit(c) => {
                    self.refit += 1;
                    c
                }
                Made::Built(c) => {
                    self.built += 1;
                    c
                }
            };
            self.meshes.insert(j.shape, c);
        }
    }
}

/// The camera to render through: one named, else the first renderable non-default camera, else persp.
pub fn find_camera(g: &Graph, name: Option<&str>) -> Option<NodeId> {
    if let Some(n) = name {
        let id = g.find(n).ok().flatten()?;
        return crate::cameras::shape_of(g, id);
    }
    let cams: Vec<NodeId> = g.nodes().into_iter().filter(|&id| g.node(id).is_some_and(|n| n.ty().name == crate::cameras::TYPE)).collect();
    let renderable = |id: NodeId| g.node(id).and_then(|n| n.ty().attr_index("renderable").map(|a| n.value(a).scalar().unwrap_or(1.0) != 0.0)).unwrap_or(true);
    cams.iter().copied().find(|&c| renderable(c) && !crate::cameras::is_startup(g, c)).or_else(|| cams.iter().copied().find(|&c| renderable(c))).or_else(|| g.find("perspShape").ok().flatten())
}

/// A camera's lens as Harold renders through it: its radius in scene units and the distance in focus, or None without
/// depth of field. The viewport's depth of field reads this so the two agree.
pub fn camera_lens(g: &mut Graph, shape: NodeId) -> Option<(f32, f32)> {
    camera_at(g, shape).lens()
}

fn camera_at(g: &mut Graph, shape: NodeId) -> aztek_render::camera::Camera {
    use aztek_render::camera::{Camera, FilmFit};
    let world = g.node(shape).map(|n| n.data().matrix(DagNode::WORLD_MATRIX)).unwrap_or_default();
    let f = |g: &mut Graph, a: &str, d: f64| get_f(g, shape, a, d) as f32;
    // Remove scale from the camera's matrix: a scaled camera still looks the same way.
    let (_, r, t) = world.to_scale_rotation_translation();
    let m = Mat4::from_rotation_translation(r.as_quat(), t.as_vec3());
    let pan_zoom = get_b(g, shape, "panZoomEnabled", false) && get_b(g, shape, "renderPanZoom", false);
    let shake = if get_b(g, shape, "shakeEnabled", false) { Vec2::new(f(g, "horizontalShake", 0.0), f(g, "verticalShake", 0.0)) } else { Vec2::ZERO };
    Camera {
        name: g.node(shape).map(|n| n.name().to_string()).unwrap_or_default(),
        xforms: vec![m],
        orthographic: get_b(g, shape, "orthographic", false),
        ortho_width: f(g, "orthographicWidth", 30.0),
        focal_mm: f(g, "focalLength", 35.0),
        h_aperture: f(g, "horizontalFilmAperture", 1.41732),
        v_aperture: f(g, "verticalFilmAperture", 0.94488),
        // Shake moves the image as the film offset does.
        film_offset: Vec2::new(f(g, "horizontalFilmOffset", 0.0), f(g, "verticalFilmOffset", 0.0)) + shake,
        film_fit: FilmFit::from_index(get_f(g, shape, "filmFit", 1.0) as i64),
        lens_squeeze: f(g, "lensSqueezeRatio", 1.0),
        dof: get_b(g, shape, "depthOfField", false),
        f_stop: f(g, "fStop", 5.6),
        focus_distance: f(g, "focusDistance", 5.0) * f(g, "focusRegionScale", 1.0),
        units_per_cm: 1.0,
        near: 0.0,
        camera_scale: f(g, "cameraScale", 1.0),
        pre_scale: f(g, "preScale", 1.0),
        post_scale: f(g, "postScale", 1.0),
        film_translate: Vec2::new(f(g, "filmTranslateH", 0.0), f(g, "filmTranslateV", 0.0)),
        pan: if pan_zoom { Vec2::new(f(g, "horizontalPan", 0.0), f(g, "verticalPan", 0.0)) } else { Vec2::ZERO },
        zoom: if pan_zoom { f(g, "zoom", 1.0) } else { 1.0 },
        fit_offset: f(g, "filmFitOffset", 0.0),
    }
}

/// Visibility bits from the reference's render stats and the ai visibility settings.
fn visibility_of(g: &mut Graph, id: NodeId) -> u8 {
    let mut m = 0u8;
    let on = |g: &mut Graph, a: &str| get_b(g, id, a, true);
    if on(g, "primaryVisibility") {
        m |= vis::CAMERA;
    }
    if on(g, "castsShadows") {
        m |= vis::SHADOW;
    }
    if on(g, "visibleInReflections") {
        if on(g, "aiVisibleInDiffuseReflection") {
            m |= vis::DIFFUSE_REFLECT;
        }
        if on(g, "aiVisibleInSpecularReflection") {
            m |= vis::SPECULAR_REFLECT;
        }
    }
    if on(g, "visibleInRefractions") {
        if on(g, "aiVisibleInDiffuseTransmission") {
            m |= vis::DIFFUSE_TRANSMIT;
        }
        if on(g, "aiVisibleInSpecularTransmission") {
            m |= vis::SPECULAR_TRANSMIT;
        }
    }
    if on(g, "aiVisibleInVolume") {
        m |= vis::VOLUME;
    }
    m | vis::SUBSURFACE
}

/// The times, in frames, a render samples for motion blur: the frame alone without it.
fn motion_times(frame: f64, m: &settings::Motion) -> Vec<f64> {
    if !m.enabled {
        return vec![frame];
    }
    (0..m.steps).map(|k| frame + m.start + (m.end - m.start) * k as f64 / (m.steps - 1) as f64).collect()
}

/// The materials' ids of a shape's shading groups.
fn shader_table(mb: &mut materials::MatBuilder, groups: &Groups) -> Vec<u32> {
    let mut ids = Vec::new();
    for (sg, _) in groups {
        let mat = crate::shading::material_of_group(mb.nb.g, *sg);
        ids.push(match mat {
            Some(m) => mb.material(m),
            None => 0,
        });
    }
    ids
}

/// Builds the renderer's scene from the session at its current frame.
pub fn translate(s: &mut Session, tr: &mut Translator, req: &Request) -> Result<(Scene, settings::Common), String> {
    // Ignore when Rendering: these connections aren't there while the render reads the scene.
    let ignored = crate::shading_connection::ignored(&s.graph);
    if ignored.is_empty() {
        return translate_scene(s, tr, req);
    }
    let taken = s.graph.take_out_inputs(ignored);
    // They go back whatever happens in between: a scene must not lose connections to a render that failed.
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate_scene(s, tr, req)));
    s.graph.put_back_inputs(taken);
    out.unwrap_or_else(|e| std::panic::resume_unwind(e))
}

fn translate_scene(s: &mut Session, tr: &mut Translator, req: &Request) -> Result<(Scene, settings::Common), String> {
    let mut warnings = Vec::new();
    // Colour management first: textures come into its rendering space as the render reads them.
    crate::color_mgt::sync(&mut s.graph);
    let (mut opts, common, mut motion) = settings::read(&mut s.graph, &mut warnings);
    if let Some(w) = req.width {
        opts.width = w.max(1);
    }
    if let Some(h) = req.height {
        opts.height = h.max(1);
    }
    opts.region = req.region;
    for a in &req.aovs {
        if !opts.aovs.contains(a) {
            opts.aovs.push(a.clone());
        }
    }
    if req.interactive {
        motion.enabled = false;
    }
    let scene_path = s.scene_path.clone();
    let project = crate::shading::project_dir(s);
    let textures = match &tr.textures {
        Some(t) => t.clone(),
        None => {
            let t = Arc::new(TextureCache::new(opts.texture_max_memory_mb));
            tr.textures = Some(t.clone());
            t
        }
    };
    let mut scene = Scene::new(opts.clone());
    scene.textures = textures;
    tr.reused = 0;
    tr.refit = 0;
    tr.built = 0;

    // Surfaces from outside the graph, the USD stages proxies hold among them, at the current time.
    let outside = external::gather(s);
    let g = &mut s.graph;
    let cam_shape = find_camera(g, req.camera.as_deref()).ok_or("no camera to render through")?;
    let fps = crate::anim::fps();
    let frame = g.time() * fps;
    let times = motion_times(frame, &motion);
    let shapes = render_shapes(g);

    // Per time, each shape's evaluated mesh and matrix, and the camera's.
    let mut states: Vec<HashMap<NodeId, (Arc<Mesh>, glam::DMat4, i32)>> = Vec::new();
    let mut cams: Vec<Mat4> = Vec::new();
    let original = g.time();
    for &t in &times {
        if times.len() > 1 {
            g.set_time(t / fps);
            g.evaluate();
        }
        states.push(shapes.iter().filter_map(|&id| shape_state(g, id).map(|st| (id, st))).collect());
        cams.push(camera_at(g, cam_shape).xforms[0]);
    }
    if times.len() > 1 {
        g.set_time(original);
        g.evaluate();
    }
    scene.camera = camera_at(g, cam_shape);
    if motion.enabled && motion.camera {
        scene.camera.xforms = cams;
    }

    let mut net = std::mem::take(&mut scene.network);
    let mut mats = std::mem::take(&mut scene.materials);
    let mut names = std::mem::take(&mut scene.material_names);
    let mut attrs = std::mem::take(&mut scene.bake_attributes);
    // Explicit UV links get a slot in the translated mesh's named UV layers. Up to four sets are carried, assigned
    // in sorted node order so the layout does not depend on hash-map iteration.
    let mut uv_slots: HashMap<String, u32> = HashMap::new();
    let mut uv_layer_of: HashMap<String, u32> = HashMap::new();
    let mut links: Vec<(&String, &String)> = req.uv_links.iter().filter(|(_, set)| !set.is_empty()).collect();
    links.sort();
    for (node, set) in links {
        let next = uv_slots.len() as u32;
        let slot = *uv_slots.entry(set.clone()).or_insert(next);
        if slot < 4 {
            uv_layer_of.insert(node.clone(), slot);
        } else {
            warnings.push(format!("{node}: UV set {set} exceeds the four linked UV layers; using the pass source UV"));
        }
    }
    {
        let mut nb = NetBuilder { g, net: &mut net, built: HashMap::new(), warnings: Vec::new(), scene_path: scene_path.clone(), project: project.clone(), ignore_textures: opts.ignore_textures, textures: scene.textures.clone(), uv_layer_of: uv_layer_of.clone() };
        let mut mb = materials::MatBuilder { nb: &mut nb, materials: &mut mats, names: &mut names, attributes: &mut attrs, built: HashMap::new() };
        let mid = times.len() / 2;
        let mut instance_shapes: Vec<NodeId> = Vec::new();
        let ignore_subdiv = req.no_subdivision || mb.nb.g.find(settings::OPTIONS).ok().flatten().is_some_and(|o| get_b(mb.nb.g, o, "ignoreSubdivision", false));
        let ignore_disp = req.no_displacement || mb.nb.g.find(settings::OPTIONS).ok().flatten().is_some_and(|o| get_b(mb.nb.g, o, "ignoreDisplacement", false));
        // What each shape is drawn by, read once, then every mesh, on all cores.
        let members = crate::shading::memberships(mb.nb.g);
        let none = Groups::new();
        let mut jobs: Vec<MeshJob> = Vec::new();
        for &shape in &shapes {
            let Some((mesh, _, smooth)) = states[mid].get(&shape).cloned() else { continue };
            if mesh.num_faces() == 0 {
                continue;
            }
            let name = mb.nb.g.path(shape);
            let levels = subdiv_levels(mb.nb.g, shape, smooth, ignore_subdiv);
            let uv_set = req.uv_sets.get(&name).filter(|s| !s.is_empty()).cloned();
            let pair = req.uv_pairs.get(&name).cloned();
            let target = pair.as_ref().map(|(_, t)| t.clone()).or_else(|| uv_set.clone());
            let source = pair.as_ref().map(|(s, _)| s.clone()).or_else(|| target.clone());
            if let Some(set) = &target {
                if crate::uv_sets::layer(&mesh, set).is_none() {
                    warnings.push(format!("{name}: no UV set {set}"));
                }
            }
            if let Some(set) = &source {
                if crate::uv_sets::layer(&mesh, set).is_none() {
                    warnings.push(format!("{name}: no UV set {set}"));
                }
            }
            jobs.push(MeshJob { shape, name, mesh, levels, source, target, groups: members.get(&shape).unwrap_or(&none) });
        }
        tr.make_all(&jobs, &uv_slots);
        let mut group_disps: HashMap<NodeId, Option<displace::Disp>> = HashMap::new();
        for MeshJob { shape, name, mesh, levels, source, target, groups } in jobs {
            let world = states[mid][&shape].1;
            let data = tr.meshes[&shape].data.clone();
            let shader_ids = shader_table(&mut mb, groups);
            // Deformation blur: the points at each time, when the topology holds.
            let mut keys = Vec::new();
            if times.len() > 1 && motion.deform {
                for st in &states {
                    let Some((m, _, _)) = st.get(&shape) else { break };
                    if !Arc::ptr_eq(m, &mesh) && !m.only_points_differ(&mesh) {
                        break;
                    }
                    let pts = if Arc::ptr_eq(m, &mesh) { data.keys[0].clone() } else { build_mesh(&name, m, levels, source.as_deref(), target.as_deref(), &uv_slots).0.keys[0].clone() };
                    if pts.len() != data.keys[0].len() {
                        break;
                    }
                    keys.push(pts);
                }
            }
            let moving = keys.len() == times.len() && keys.windows(2).any(|w| w[0] != w[1]);
            // Displacement, by shading group, unless switched off.
            let disps: Vec<Option<displace::Disp>> = if ignore_disp { Vec::new() } else { groups.iter().map(|(sg, _)| *group_disps.entry(*sg).or_insert_with(|| displace::of_group(mb.nb, *sg))).collect() };
            let displaced = disps.iter().any(Option::is_some);
            let data = if !moving && !displaced {
                data
            } else {
                let mut d = (*data).clone();
                if moving {
                    d.keys = keys;
                    d.normals.clear();
                    d.build();
                }
                if displaced {
                    let h = get_f(mb.nb.g, shape, "aiDispHeight", 1.0) as f32;
                    displace::displace(&mut d, &disps, h, mb.nb.net, &mb.nb.textures);
                }
                Arc::new(d)
            };
            let mesh_index = scene.geo.meshes.len() as u32;
            scene.geo.meshes.push(data);
            let mut inst = Instance::new(&name, mesh_index, mat4(&world), if shader_ids.is_empty() { vec![0] } else { shader_ids.clone() });
            if times.len() > 1 {
                let xs: Vec<Mat4> = states.iter().map(|st| st.get(&shape).map_or(mat4(&world), |x| mat4(&x.1))).collect();
                if xs.windows(2).any(|w| w[0] != w[1]) {
                    inst.set_xforms(xs);
                }
            }
            let g = &mut *mb.nb.g;
            inst.visibility = visibility_of(g, shape);
            inst.matte = get_b(g, shape, "aiMatte", false);
            inst.receive_shadows = get_b(g, shape, "receiveShadows", true);
            inst.self_shadows = get_b(g, shape, "aiSelfShadows", true);
            inst.id = crate::harold::object_id(&name);
            inst.opaque = inst.shaders.iter().all(|&m| material_opaque(mats_view(&mb), m));
            scene.geo.instances.push(inst);
            instance_shapes.push(shape);
        }
        // Strands: rendered curves and hair, each a set of curves with its own instance.
        for st in strands::gather(mb.nb.g) {
            if st.points.len() < 2 || st.counts.is_empty() {
                continue;
            }
            let name = mb.nb.g.path(st.shape);
            let shaders = match st.shader {
                Some(m) => vec![mb.material(m)],
                None => {
                    let ids = shader_table(&mut mb, members.get(&st.shape).unwrap_or(&none));
                    if ids.is_empty() { vec![0] } else { ids }
                }
            };
            let mode = if st.thick { aztek_render::geom::CurveMode::Thick } else { aztek_render::geom::CurveMode::Ribbon };
            let data = MeshData::curves(&name, st.points, st.radius, &st.counts, st.root_uv, Vec::new(), mode);
            let mesh_index = scene.geo.meshes.len() as u32;
            scene.geo.meshes.push(Arc::new(data));
            let mut inst = Instance::new(&name, mesh_index, mat4(&st.world), shaders);
            let g = &mut *mb.nb.g;
            inst.visibility = visibility_of(g, st.shape);
            inst.receive_shadows = get_b(g, st.shape, "receiveShadows", true);
            inst.id = crate::harold::object_id(&name);
            inst.opaque = inst.shaders.iter().all(|&m| material_opaque(mats_view(&mb), m));
            scene.geo.instances.push(inst);
            instance_shapes.push(st.shape);
        }
        // Surfaces from outside the graph: one material per look, each geometry's mesh shared by its placements.
        let mut looks: Vec<(external::Look, u32)> = Vec::new();
        for sf in &outside {
            if !visible(mb.nb.g, sf.shape) || sf.geometry.tris.is_empty() {
                continue;
            }
            let m = match looks.iter().find(|(l, _)| *l == sf.look) {
                Some((_, m)) => *m,
                None => {
                    let m = mb.preview(&format!("{}:look{}", mb.nb.g.path(sf.shape), looks.len()), &sf.look);
                    looks.push((sf.look.clone(), m));
                    m
                }
            };
            let data = tr.external.get(&sf.name, &sf.geometry);
            let mesh_index = scene.geo.meshes.len() as u32;
            scene.geo.meshes.push(data);
            let mut inst = Instance::new(&sf.name, mesh_index, mat4(&sf.world), vec![m]);
            let g = &mut *mb.nb.g;
            inst.visibility = visibility_of(g, sf.shape);
            inst.receive_shadows = get_b(g, sf.shape, "receiveShadows", true);
            inst.id = crate::harold::object_id(&sf.name);
            inst.opaque = sf.look.opacity >= 1.0;
            scene.geo.instances.push(inst);
            instance_shapes.push(sf.shape);
        }
        // Atmosphere: what the options node's atmosphere plug connects.
        let opts_node = mb.nb.g.find(settings::OPTIONS).ok().flatten();
        if let Some(o) = opts_node {
            if let Some(p) = network::attr(mb.nb.g, o, "atmosphere") {
                let src = (0..4).find_map(|k| mb.nb.g.source(&crate::plug::PlugRef::element(o, p.attr, k))).or_else(|| mb.nb.g.source(&p));
                if let Some(src) = src {
                    let a = src.node;
                    let g = &mut *mb.nb.g;
                    scene.atmosphere = Some(Atmosphere {
                        density: get_f(g, a, "density", 0.0).max(0.0) as f32,
                        rgb_density: network::get_v(g, a, "rgbDensity", Vec3::ONE).max(Vec3::ZERO),
                        attenuation: (network::get_v(g, a, "rgbAttenuation", Vec3::ONE) * get_f(g, a, "attenuation", 0.0) as f32).max(Vec3::ZERO),
                        eccentricity: get_f(g, a, "eccentricity", 0.0).clamp(-0.9, 0.9) as f32,
                        samples: get_f(g, a, "samples", 5.0).clamp(1.0, 100.0) as u32,
                        affect_camera: get_f(g, a, "affectCamera", 1.0) as f32,
                        affect_diffuse: get_f(g, a, "affectDiffuse", 0.0) as f32,
                        affect_specular: get_f(g, a, "affectSpecular", 1.0) as f32,
                    });
                }
            }
        }
        // Lights after materials: mesh lights need their instances.
        let mut lw = Vec::new();
        let light_list = lights::translate(&mut mb, &mut scene, &mut lw);
        // Light linking: a light breaks off from the shapes the link table says it doesn't light.
        let table = crate::light_cmds::LinkTable::read(mb.nb.g);
        if !table.is_empty() {
            let lights: Vec<NodeId> = light_list.iter().take(64).map(|(_, shape)| *shape).collect();
            for (k, links) in table.of_lights(mb.nb.g, &lights).iter().enumerate() {
                for (inst, &shape) in scene.geo.instances.iter_mut().zip(&instance_shapes) {
                    if !links.lights(mb.nb.g, shape) {
                        inst.light_mask &= !(1u64 << k);
                    }
                }
            }
        }
        scene.lights = light_list.into_iter().map(|(l, _)| l).collect();
        warnings.extend(lw);
        warnings.extend(std::mem::take(&mut mb.nb.warnings));
    }
    scene.network = net;
    scene.materials = mats;
    scene.material_names = names;
    scene.bake_attributes = attrs;
    // A default light when there are none and the globals ask for one, as the reference's own default light. Glowing surfaces
    // don't count: they are lights only to the renderer.
    let no_lights = scene.lights.is_empty();
    lights::emissive(&mut scene);
    tr.camera_lights = no_lights && !req.no_default_light && default_light_on(&mut s.graph);
    if tr.camera_lights {
        let cam = scene.camera.xforms[0];
        scene.lights.extend(default_lights(&cam));
        warnings.push("no lights: rendered with the viewport's default lighting".into());
    }
    scene.prepare();
    scene.warnings = warnings;
    Ok((scene, common))
}

/// Looks at a scene already translated through another camera. `camera_lights`: it is lit by the default lights, which
/// follow the camera and are the last of its lights.
pub(crate) fn look_through(scene: &mut Scene, camera: aztek_render::camera::Camera, camera_lights: bool) {
    if camera_lights {
        let lights = default_lights(&camera.xforms[0]);
        scene.lights.truncate(scene.lights.len().saturating_sub(lights.len()));
        scene.lights.extend(lights);
    }
    scene.camera = camera;
}

/// The scene of a render, which is ended; None while something else holds it.
pub(crate) fn take_scene(mut job: aztek_render::render::Render) -> Option<Scene> {
    let scene = job.scene().clone();
    job.cancel();
    drop(job);
    Arc::try_unwrap(scene).ok()
}

/// The viewport's default lighting, which follows the camera: a key and a fill each lighting both ways (the viewport
/// takes the absolute cosine), and a little all round. Unshadowed, as the viewport's.
pub fn default_lights(camera: &Mat4) -> Vec<aztek_render::lights::Light> {
    use aztek_render::lights::{Light, Shape};
    let pi = std::f32::consts::PI;
    let key = camera.transform_vector3(Vec3::new(-0.45, 0.6, 0.65).normalize()).normalize();
    let fill = camera.transform_vector3(Vec3::new(0.6, -0.2, 0.75).normalize()).normalize();
    let mut out = Vec::new();
    for (name, dir, k) in [("defaultKey", key, 0.95 * 0.75), ("defaultKeyBack", -key, 0.95 * 0.75), ("defaultFill", fill, 0.95 * 0.3), ("defaultFillBack", -fill, 0.95 * 0.3)] {
        let mut l = Light::new(name, Shape::Distant { dir, cos_half: 1.0 }, Vec3::splat(pi * k));
        l.cast_shadows = false;
        out.push(l);
    }
    let pos = camera.transform_point3(Vec3::ZERO);
    out.push(Light::new("defaultAmbient", Shape::Ambient { pos, shade: 0.0 }, Vec3::splat(pi * 0.12)));
    out
}

fn default_light_on(g: &mut Graph) -> bool {
    g.find(settings::GLOBALS).ok().flatten().is_none_or(|r| get_b(g, r, "enableDefaultLight", true))
}

fn mats_view<'a>(mb: &'a materials::MatBuilder) -> &'a [Material] {
    mb.materials
}

/// Whether a material is solid everywhere and lets no light through: then shadow rays need not shade it. A shape's
/// opaque setting plays no part: the reference's renderer no longer reads it, and lets shadow rays through a
/// transmissive or cut out material whatever it says.
fn material_opaque(mats: &[Material], m: u32) -> bool {
    match mats.get(m as usize) {
        Some(Material::Standard(s)) => {
            let solid = matches!(s.opacity, Input::Const(v) if v.min_element() >= 1.0);
            let no_transmission = matches!(s.transmission, Input::Const(v) if v.max_element() <= 0.0) || matches!(s.metalness, Input::Const(v) if v.min_element() >= 1.0);
            solid && no_transmission
        }
        Some(Material::Flat { opacity, .. }) => matches!(opacity, Input::Const(v) if v.min_element() >= 1.0),
        Some(Material::Mix { a, b, .. }) => *a != m && *b != m && material_opaque(mats, *a) && material_opaque(mats, *b),
        Some(Material::ShadowMatte { .. }) => false,
        None => true,
    }
}

/// A stable id for an object, from its path.
pub fn object_id(path: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in path.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h
}
