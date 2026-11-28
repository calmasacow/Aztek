//! What a stage draws, worked out with no reference to the GPU: geometry shared between prims with the same data, and one
//! instance per place it appears.
//!
//! The stage is read through Moho, a scene index in the model of Hydra 2.0: UsdImaging's standard chain (instancing,
//! extents, material binding resolution) and a flattening pass over it give every prim its world transform, visibility,
//! purpose and bound material. Moho's notices say which prims were added, removed or changed, and changing the time
//! dirties only what varies with it, so an edit or a scrub reads only the prims it touched. The work is done in slices
//! so opening a big stage doesn't stall the UI; the viewport draws what is ready and asks again.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use glam::{DMat4, DQuat, DVec3, Vec3};
use moho::data_source::{locate, ContainerHandle};
use moho::filter::FlatteningSceneIndex;
use moho::locator::Locator;
use moho::scene_index::{Added, Dirtied, Observer, Removed, Renamed, SceneIndex, SceneIndexHandle};
use moho::schema::{member_container, member_value, MeshSchema, PrimvarsSchema, PurposeSchema, VisibilitySchema, XformSchema};
use moho::stage::StageSceneIndex;
use openusd::gf;
use openusd::sdf;
use openusd::tf::Token;
use openusd::usd::{Prim, Stage, TimeCode};
use openusd::vt::Value;
use openusd_schemas::geom::XformQuery;

use crate::mesh_read::get_vec;
use crate::stages::Changes;
use crate::util::*;

/// One corner of a triangle list: 40 bytes, what the viewport's pipeline reads.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[allow(dead_code)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    pub uv: [f32; 2],
    pub color: [u8; 4],
    pub _pad: [f32; 1],
}

/// Triangles ready for the GPU, shared by every prim with the same data.
pub struct Geom {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
    /// Vertices carry their own colour: the instance's colour doesn't tint them.
    pub vertex_colors: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub color: [f32; 3],
    pub opacity: f32,
    pub texture: Option<String>,
    /// The texture's colour space as the file says (`sourceColorSpace`); empty for `auto`.
    pub texture_space: String,
    pub roughness: f32,
    pub metallic: f32,
}

impl Default for Look {
    /// UsdPreviewSurface's defaults, but for the viewport's grey.
    fn default() -> Self {
        Look { color: [0.5, 0.5, 0.5], opacity: 1.0, texture: None, texture_space: String::new(), roughness: 0.5, metallic: 0.0 }
    }
}

/// One thing to draw: geometry, where, and how it looks.
#[derive(Clone)]
pub struct Item {
    pub geom: usize,
    pub look: usize,
    pub world: DMat4,
    /// The prim, for picking and selection: the instance root for anything inside an instance.
    pub prim: Rc<str>,
    pub depends_on_time: bool,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purposes {
    pub render: bool,
    pub proxy: bool,
    pub guide: bool,
}

impl Default for Purposes {
    fn default() -> Self {
        Purposes { render: false, proxy: true, guide: false }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Filter {
    pub root: String,
    pub exclude: Vec<String>,
    pub purposes: Purposes,
}


fn world_of_ops(prim: &Prim, t: f64) -> (DMat4, bool, bool) {
    let Ok(q) = XformQuery::for_prim(prim) else { return (DMat4::IDENTITY, false, false) };
    let m = q.local_transform(TimeCode::new(t)).map(|m| from_gf(&m)).unwrap_or(DMat4::IDENTITY);
    (m, q.resets_xform_stack(), q.transform_might_be_time_varying().unwrap_or(false))
}

fn v(p: &gf::Vec3f) -> Vec3 {
    Vec3::new(p.x, p.y, p.z)
}

fn hash_geom(pts: &[gf::Vec3f], counts: &[i32], fvi: &[i32], uv: &[[f32; 2]], col: &[[u8; 4]], normals: &[gf::Vec3f]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in pts {
        (p.x.to_bits(), p.y.to_bits(), p.z.to_bits()).hash(&mut h);
    }
    counts.hash(&mut h);
    fvi.hash(&mut h);
    for u in uv {
        (u[0].to_bits(), u[1].to_bits()).hash(&mut h);
    }
    col.hash(&mut h);
    for n in normals {
        (n.x.to_bits(), n.y.to_bits(), n.z.to_bits()).hash(&mut h);
    }
    h.finish()
}


/// The nearest skeleton a prim is bound to, inherited down namespace.
fn bound_skeleton(prim: &Prim) -> Option<sdf::Path> {
    let mut p = Some(prim.clone());
    while let Some(q) = p {
        if let Some(first) = q.relationship("skel:skeleton").targets().ok().and_then(|t| t.first().cloned()) {
            return Some(first);
        }
        p = q.parent();
    }
    None
}

fn tokens(prim: &Prim, name: &str) -> Vec<String> {
    prim.attribute(name).get::<Vec<Token>>().ok().flatten().map(|v| v.iter().map(|x| x.as_str().to_string()).collect()).unwrap_or_default()
}

fn stack_world(stage: &Stage, path: &sdf::Path, t: f64) -> DMat4 {
    let mut chain: Vec<sdf::Path> = path.ancestors_below_root().collect();
    chain.reverse();
    let mut m = DMat4::IDENTITY;
    for a in chain {
        if let Ok(p) = stage.prim(a) {
            let (l, reset, _) = world_of_ops(&p, t);
            m = if reset { l } else { m * l };
        }
    }
    m
}

/// A mesh's points posed by its skeleton and blend shapes, with where they then stand: UsdSkel's points are in the skeleton's
/// space. None when nothing poses it.
fn pose(stage: &Stage, prim: &Prim, rest: &[gf::Vec3f], t: f64) -> Option<(Vec<gf::Vec3f>, DMat4, bool)> {
    let skel_path = bound_skeleton(prim)?;
    let skel = stage.prim(skel_path.clone()).ok()?;
    let anim = skel.relationship("skel:animationSource").targets().ok().and_then(|x| x.first().cloned()).and_then(|a| stage.prim(a).ok());
    let tc = Some(t);
    let mut varying = false;
    let mut pts: Vec<Vec3> = rest.iter().map(v).collect();

    // Blend shapes first: offsets weighted by the animation's channels.
    let shapes = tokens(prim, "skel:blendShapes");
    let targets = prim.relationship("skel:blendShapeTargets").targets().unwrap_or_default();
    if let (Some(a), false) = (&anim, shapes.is_empty()) {
        let order = tokens(a, "blendShapes");
        let wa = a.attribute("blendShapeWeights");
        varying |= wa.might_be_time_varying().unwrap_or(false);
        let weights = get_vec::<f32>(&wa, tc).unwrap_or_default();
        for (name, target) in shapes.iter().zip(&targets) {
            let Some(w) = order.iter().position(|x| x == name).and_then(|k| weights.get(k).copied()) else { continue };
            if w == 0.0 {
                continue;
            }
            let Ok(tp) = stage.prim(target.clone()) else { continue };
            let off = get_vec::<gf::Vec3f>(&tp.attribute("offsets"), None).unwrap_or_default();
            let ids = get_vec::<i32>(&tp.attribute("pointIndices"), None);
            for (k, o) in off.iter().enumerate() {
                let at = ids.as_ref().map_or(k, |l| l.get(k).copied().unwrap_or(-1) as usize);
                if let Some(q) = pts.get_mut(at) {
                    *q += v(o) * w;
                }
            }
        }
    }

    let joints = tokens(&skel, "joints");
    let ji_attr = prim.attribute("primvars:skel:jointIndices");
    let weights = (get_vec::<i32>(&ji_attr, None), get_vec::<f32>(&prim.attribute("primvars:skel:jointWeights"), None));
    let skel_world = stack_world(stage, &skel_path, t);
    let (Some(ji), Some(jw)) = weights else {
        // No skin: blended points stand where the prim does.
        if shapes.is_empty() {
            return None;
        }
        let out: Vec<gf::Vec3f> = pts.iter().map(|p| gf::vec3f(p.x, p.y, p.z)).collect();
        return Some((out, stack_world(stage, prim.path(), t), varying));
    };
    if joints.is_empty() {
        return None;
    }
    let bind: Vec<DMat4> = get_vec::<gf::Mat4d>(&skel.attribute("bindTransforms"), None)?.iter().map(from_gf).collect();
    let rest_local: Vec<DMat4> = get_vec::<gf::Mat4d>(&skel.attribute("restTransforms"), None).map(|m| m.iter().map(from_gf).collect()).unwrap_or_default();

    // Each joint's local matrix: the animation's where it has one, else the rest pose.
    let mut local: Vec<DMat4> = (0..joints.len()).map(|k| rest_local.get(k).copied().unwrap_or(DMat4::IDENTITY)).collect();
    if let Some(a) = &anim {
        let order = tokens(a, "joints");
        let (ta, ra, sa) = (a.attribute("translations"), a.attribute("rotations"), a.attribute("scales"));
        varying |= ta.might_be_time_varying().unwrap_or(false) || ra.might_be_time_varying().unwrap_or(false) || sa.might_be_time_varying().unwrap_or(false);
        let (tr, ro, sc) = (get_vec::<gf::Vec3f>(&ta, tc).unwrap_or_default(), get_vec::<gf::Quatf>(&ra, tc).unwrap_or_default(), get_vec::<gf::Vec3h>(&sa, tc).unwrap_or_default());
        for (k, name) in order.iter().enumerate() {
            let Some(j) = joints.iter().position(|x| x == name) else { continue };
            if let (Some(p), Some(q)) = (tr.get(k), ro.get(k)) {
                let s = sc.get(k).map_or(DVec3::ONE, |s| DVec3::new(s.x.to_f64(), s.y.to_f64(), s.z.to_f64()));
                let q = glam::DQuat::from_xyzw(q.x as f64, q.y as f64, q.z as f64, q.w as f64).normalize();
                local[j] = DMat4::from_scale_rotation_translation(s, q, DVec3::new(p.x as f64, p.y as f64, p.z as f64));
            }
        }
    }
    // Joints in the skeleton's space, parents first as the token paths order them.
    let mut world = vec![DMat4::IDENTITY; joints.len()];
    for k in 0..joints.len() {
        let up = joints[k].rsplit_once('/').and_then(|(u, _)| joints.iter().position(|x| x == u));
        world[k] = up.map_or(local[k], |u| world[u] * local[k]);
    }
    let skin: Vec<DMat4> = world.iter().enumerate().map(|(k, w)| *w * bind.get(k).copied().unwrap_or(DMat4::IDENTITY).inverse()).collect();

    let own = tokens(prim, "skel:joints");
    let order: Vec<usize> = if own.is_empty() { (0..joints.len()).collect() } else { own.iter().filter_map(|n| joints.iter().position(|x| x == n)).collect() };
    let width = ji_attr.metadata::<i32>("elementSize").ok().flatten().unwrap_or(1).max(1) as usize;
    let rigid = ji_attr.metadata::<Token>("interpolation").ok().flatten().is_some_and(|x| x.as_str() == "constant");
    let geom = prim.attribute("primvars:skel:geomBindTransform").get::<gf::Mat4d>().ok().flatten().map_or(DMat4::IDENTITY, |m| from_gf(&m));
    let mut out = Vec::with_capacity(pts.len());
    for (i, p) in pts.iter().enumerate() {
        let base = if rigid { 0 } else { i * width };
        let bound = geom.transform_point3(p.as_dvec3());
        let mut sum = DVec3::ZERO;
        let mut total = 0.0;
        for w in 0..width {
            let (Some(&ix), Some(&wt)) = (ji.get(base + w), jw.get(base + w)) else { continue };
            if wt <= 0.0 {
                continue;
            }
            let Some(m) = order.get(ix.max(0) as usize).and_then(|k| skin.get(*k)) else { continue };
            sum += m.transform_point3(bound) * wt as f64;
            total += wt as f64;
        }
        let q = if total > 0.0 { sum / total } else { bound };
        out.push(v3f(q));
    }
    Some((out, skel_world, varying))
}

fn srgb8(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Triangles for a set of faces of a mesh, or all of them.
#[allow(clippy::too_many_arguments)]
fn triangles(pts: &[gf::Vec3f], counts: &[i32], fvi: &[i32], uv: &[[f32; 2]], col: &[[u8; 4]], normals: Option<&[gf::Vec3f]>, left: bool, only: Option<&HashSet<u32>>) -> Geom {
    // Smooth vertex normals unless the file gives its own.
    let mut smooth = vec![Vec3::ZERO; pts.len()];
    if normals.is_none() {
        let mut s = 0usize;
        for &c in counts {
            let c = c.max(0) as usize;
            if s + c > fvi.len() {
                break;
            }
            let f = &fvi[s..s + c];
            let mut n = Vec3::ZERO;
            for i in 0..c {
                let (Some(a), Some(b)) = (pts.get(f[i] as usize), pts.get(f[(i + 1) % c] as usize)) else { continue };
                n += v(a).cross(v(b));
            }
            if left {
                n = -n;
            }
            for &i in f {
                if let Some(x) = smooth.get_mut(i as usize) {
                    *x += n;
                }
            }
            s += c;
        }
        for n in &mut smooth {
            *n = n.normalize_or_zero();
        }
    }
    let mut g = Geom { vertices: Vec::new(), indices: Vec::new(), lo: Vec3::splat(f32::MAX), hi: Vec3::splat(f32::MIN), vertex_colors: !col.is_empty() };
    let mut start = 0usize;
    for (fi, &c) in counts.iter().enumerate() {
        let c = c.max(0) as usize;
        if start + c > fvi.len() {
            break;
        }
        if c >= 3 && only.is_none_or(|o| o.contains(&(fi as u32))) {
            let base = g.vertices.len() as u32;
            for k in 0..c {
                let corner = start + k;
                let Some(p) = pts.get(fvi[corner] as usize) else { continue };
                let pos = v(p);
                let nrm = match normals {
                    Some(n) => n.get(corner).map_or(Vec3::Y, v),
                    None => smooth[fvi[corner] as usize],
                };
                g.lo = g.lo.min(pos);
                g.hi = g.hi.max(pos);
                g.vertices.push(Vertex { pos: pos.to_array(), nrm: nrm.to_array(), uv: uv.get(corner).copied().unwrap_or([0.0, 0.0]), color: col.get(corner).copied().unwrap_or([255, 255, 255, 255]), _pad: [0.0] });
            }
            if g.vertices.len() as u32 == base + c as u32 {
                for k in 1..c as u32 - 1 {
                    if left {
                        g.indices.extend_from_slice(&[base, base + k + 1, base + k]);
                    } else {
                        g.indices.extend_from_slice(&[base, base + k, base + k + 1]);
                    }
                }
            }
        }
        start += c;
    }
    if g.vertices.is_empty() {
        g.lo = Vec3::ZERO;
        g.hi = Vec3::ZERO;
    }
    g
}



/// What Moho's last index said since it was last asked.
#[derive(Default)]
struct Log {
    added: RefCell<Vec<sdf::Path>>,
    removed: RefCell<Vec<sdf::Path>>,
    dirtied: RefCell<Vec<sdf::Path>>,
}

impl Observer for Log {
    fn added(&self, _: &dyn SceneIndex, entries: &[Added]) {
        self.added.borrow_mut().extend(entries.iter().map(|e| e.path.clone()));
    }
    fn removed(&self, _: &dyn SceneIndex, entries: &[Removed]) {
        self.removed.borrow_mut().extend(entries.iter().map(|e| e.path.clone()));
    }
    fn dirtied(&self, _: &dyn SceneIndex, entries: &[Dirtied]) {
        self.dirtied.borrow_mut().extend(entries.iter().map(|e| e.path.clone()));
    }
    fn renamed(&self, sender: &dyn SceneIndex, entries: &[Renamed]) {
        moho::scene_index::renamed_as_removed_and_added(self, sender, entries);
    }
}

impl Log {
    fn clear(&self) {
        self.added.borrow_mut().clear();
        self.removed.borrow_mut().clear();
        self.dirtied.borrow_mut().clear();
    }
}

/// A stage as Moho reads it: the stage scene index, the chain over it, and what its last index has said.
struct Reader {
    stage: Rc<StageSceneIndex>,
    index: SceneIndexHandle,
    log: Rc<Log>,
}

impl Reader {
    fn new(stage: &Stage, t: f64) -> Reader {
        let si = StageSceneIndex::new();
        let index: SceneIndexHandle = FlatteningSceneIndex::new(moho::chain::standard(si.clone()));
        let log = Rc::new(Log::default());
        let weak: Weak<dyn Observer> = Rc::downgrade(&(log.clone() as Rc<dyn Observer>));
        index.add_observer(weak);
        si.set_stage(stage.clone());
        si.set_time(TimeCode::new(t));
        si.apply_pending_updates();
        // The first pass reads everything: what was announced on the way adds nothing.
        log.clear();
        Reader { stage: si, index, log }
    }
}

struct Task {
    path: sdf::Path,
    /// Read the prim's subtree too: a pass over everything, or a prim (re)added.
    recurse: bool,
}

/// A stage's drawing state, updated in slices.
pub struct Scene {
    pub geoms: Vec<Geom>,
    pub looks: Vec<Look>,
    pub items: Vec<Item>,
    reader: Option<Reader>,
    /// What each prim of Moho's index draws, by its path there.
    by_prim: BTreeMap<String, Vec<Item>>,
    /// The prims to read again when a prim they draw through changes: an instancer, a material, a skeleton.
    deps: HashMap<String, HashSet<String>>,
    /// Prims posed by a skeleton whose animation varies: Moho doesn't know they follow the time.
    timed: HashSet<String>,
    geom_by_hash: HashMap<u64, usize>,
    look_by_path: HashMap<String, usize>,
    look_by_value: HashMap<String, usize>,
    queue: Vec<Task>,
    /// A pass over everything is running: what shows stays until it is done, unless nothing showed.
    full: bool,
    show_partial: bool,
    items_dirty: bool,
    /// Vertices held, to bound what animated points leave behind.
    stored_vertices: usize,
    /// Bumped when geoms were thrown away: the GPU's copies go too.
    pub generation: u64,
    /// Bumped whenever geoms or looks gain entries the GPU hasn't seen.
    pub geom_version: u64,
    /// Bumped whenever items change.
    pub item_version: u64,
    filter: Filter,
    time: f64,
    pub has_varying: bool,
    pub prims_visited: usize,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            geoms: Vec::new(),
            looks: vec![Look::default()],
            items: Vec::new(),
            reader: None,
            by_prim: BTreeMap::new(),
            deps: HashMap::new(),
            timed: HashSet::new(),
            geom_by_hash: HashMap::new(),
            look_by_path: HashMap::new(),
            look_by_value: HashMap::new(),
            queue: Vec::new(),
            full: false,
            show_partial: false,
            items_dirty: false,
            stored_vertices: 0,
            generation: 0,
            geom_version: 0,
            item_version: 0,
            filter: Filter::default(),
            time: f64::NAN,
            has_varying: false,
            prims_visited: 0,
        }
    }
}

fn value_at(c: &ContainerHandle, locator: &str) -> Option<Value> {
    locate(c, &Locator::parse(locator))?.value()
}

fn paths(v: Option<Value>) -> Vec<sdf::Path> {
    match v {
        Some(Value::PathVec(p)) => p,
        Some(Value::Path(p)) => vec![p],
        _ => Vec::new(),
    }
}

fn text(v: Option<Value>) -> Option<String> {
    match v? {
        Value::Token(t) => Some(t.as_str().to_string()),
        Value::String(s) => Some(s),
        Value::Path(p) => Some(p.as_str().to_string()),
        _ => None,
    }
}

fn number(v: Option<Value>) -> Option<f64> {
    match v? {
        Value::Double(x) => Some(x),
        Value::Float(x) => Some(x as f64),
        Value::Half(x) => Some(x.to_f64()),
        Value::Int(x) => Some(x as f64),
        _ => None,
    }
}

fn color(v: Option<Value>) -> Option<[f32; 3]> {
    match v? {
        Value::Vec3f(c) => Some([c.x, c.y, c.z]),
        Value::Vec3d(c) => Some([c.x as f32, c.y as f32, c.z as f32]),
        Value::Vec3fVec(c) => c.first().map(|c| [c.x, c.y, c.z]),
        _ => None,
    }
}

fn vec3fs(v: Value) -> Option<Vec<gf::Vec3f>> {
    match v {
        Value::Vec3fVec(p) => Some(p),
        Value::Vec3dVec(p) => Some(p.iter().map(|p| gf::vec3f(p.x as f32, p.y as f32, p.z as f32)).collect()),
        Value::Vec3hVec(p) => Some(p.iter().map(|p| gf::vec3f(p.x.to_f32(), p.y.to_f32(), p.z.to_f32())).collect()),
        _ => None,
    }
}

fn container(c: &ContainerHandle, names: &[&str]) -> Option<ContainerHandle> {
    let mut at = c.clone();
    for n in names {
        at = member_container(&at, n)?;
    }
    Some(at)
}

/// A prim's world transform, and whether it may vary over time.
fn world_of(c: &ContainerHandle) -> (DMat4, bool) {
    let Some(x) = XformSchema::get(c) else { return (DMat4::IDENTITY, false) };
    let m = x.matrix_value().map_or(DMat4::IDENTITY, |m| from_gf(&m));
    (m, x.matrix().is_some_and(|s| varies(&*s)))
}

fn varies(s: &dyn moho::data_source::Sampled) -> bool {
    s.sample_times(-1.0e6, 1.0e6).is_some_and(|t| t.len() > 1)
}

/// A primvar's values with its indices applied, and its interpolation.
fn primvar(c: &ContainerHandle, name: &str) -> Option<(Value, String, bool)> {
    let p = PrimvarsSchema::get(c)?.primvar(name)?;
    let interp = p.interpolation().map_or_else(|| "constant".to_string(), |t| t.as_str().to_string());
    let varying = p.primvar_value().or_else(|| p.indexed_primvar_value()).is_some_and(|s| varies(&*s));
    Some((p.flattened_value(0.0)?, interp, varying))
}

/// One value per face-vertex, from values already gathered through their indices.
fn per_corner<T: Clone>(values: &[T], interp: &str, fvi: &[i32], counts: &[i32]) -> Option<Vec<T>> {
    match interp {
        "faceVarying" => (values.len() >= fvi.len()).then(|| values[..fvi.len()].to_vec()),
        "vertex" | "varying" => fvi.iter().map(|&p| values.get(p.max(0) as usize).cloned()).collect(),
        "uniform" => {
            let mut out = Vec::with_capacity(fvi.len());
            for (f, &c) in counts.iter().enumerate() {
                let x = values.get(f)?;
                out.extend(std::iter::repeat_n(x.clone(), c.max(0) as usize));
            }
            Some(out)
        }
        _ => values.first().map(|x| vec![x.clone(); fvi.len()]),
    }
}

/// Each instance's matrix of an instancer: translate, rotate, scale, then its own transform, as Hydra composes them.
fn instance_matrices(c: &ContainerHandle, count: usize) -> Vec<DMat4> {
    let get = |name: &str| primvar(c, name).map(|x| x.0);
    let xf: Vec<DMat4> = match get(moho::tokens::instancing::INSTANCE_TRANSFORMS) {
        Some(Value::Matrix4dVec(m)) => m.iter().map(from_gf).collect(),
        _ => Vec::new(),
    };
    let tr = get(moho::tokens::instancing::INSTANCE_TRANSLATIONS).and_then(vec3fs).unwrap_or_default();
    let sc = get(moho::tokens::instancing::INSTANCE_SCALES).and_then(vec3fs).unwrap_or_default();
    let ro: Vec<DQuat> = match get(moho::tokens::instancing::INSTANCE_ROTATIONS) {
        Some(Value::QuathVec(q)) => q.iter().map(|q| DQuat::from_xyzw(q.x.to_f64(), q.y.to_f64(), q.z.to_f64(), q.w.to_f64())).collect(),
        Some(Value::QuatfVec(q)) => q.iter().map(|q| DQuat::from_xyzw(q.x as f64, q.y as f64, q.z as f64, q.w as f64)).collect(),
        Some(Value::QuatdVec(q)) => q.iter().map(|q| DQuat::from_xyzw(q.x, q.y, q.z, q.w)).collect(),
        _ => Vec::new(),
    };
    (0..count)
        .map(|i| {
            let t = tr.get(i).map_or(DVec3::ZERO, |p| DVec3::new(p.x as f64, p.y as f64, p.z as f64));
            let r = ro.get(i).map_or(DQuat::IDENTITY, |q| q.normalize());
            let s = sc.get(i).map_or(DVec3::ONE, |s| DVec3::new(s.x as f64, s.y as f64, s.z as f64));
            DMat4::from_scale_rotation_translation(s, r, t) * xf.get(i).copied().unwrap_or(DMat4::IDENTITY)
        })
        .collect()
}

/// Hydra's implicit shape types, by their USD type name.
fn implicit_type(ty: &str) -> Option<&'static str> {
    Some(match ty {
        "cube" => "Cube",
        "sphere" => "Sphere",
        "cylinder" => "Cylinder",
        "cone" => "Cone",
        "capsule" => "Capsule",
        "plane" => "Plane",
        _ => return None,
    })
}

fn is_light(ty: &str) -> bool {
    matches!(ty, "sphereLight" | "rectLight" | "diskLight" | "cylinderLight" | "distantLight" | "domeLight" | "light")
}

fn under(p: &str, root: &str) -> bool {
    p == root || (p.starts_with(root) && (root.ends_with('/') || p.as_bytes().get(root.len()) == Some(&b'/')))
}

impl Scene {
    fn add_geom(&mut self, hash: u64, make: impl FnOnce() -> Geom) -> usize {
        if let Some(&i) = self.geom_by_hash.get(&hash) {
            return i;
        }
        let g = make();
        self.stored_vertices += g.vertices.len();
        self.geoms.push(g);
        self.geom_version += 1;
        let i = self.geoms.len() - 1;
        self.geom_by_hash.insert(hash, i);
        i
    }

    fn look_value(&mut self, l: Look) -> usize {
        let key = format!("{:?}", l);
        if let Some(&i) = self.look_by_value.get(&key) {
            return i;
        }
        self.looks.push(l);
        self.geom_version += 1;
        let i = self.looks.len() - 1;
        self.look_by_value.insert(key, i);
        i
    }

    fn depend(&mut self, on: &str, who: &str) {
        self.deps.entry(on.to_string()).or_default().insert(who.to_string());
    }

    fn push(&mut self, path: sdf::Path, recurse: bool) {
        self.queue.push(Task { path, recurse });
    }

    /// A material's look in the viewport: its UsdPreviewSurface's diffuse colour or texture, and opacity.
    fn material_look(&mut self, ix: &dyn SceneIndex, m: &sdf::Path) -> Option<usize> {
        let key = m.as_str().to_string();
        if let Some(&i) = self.look_by_path.get(&key) {
            return Some(i);
        }
        let data = ix.prim(m).data?;
        let mat = member_container(&data, moho::tokens::material::MATERIAL)?;
        // The universal context, else any but the one holding every shader.
        let net = member_container(&mat, "").or_else(|| mat.names().iter().find(|n| n.as_str() != moho::tokens::material::ALL).and_then(|n| member_container(&mat, n.as_str())))?;
        let nodes = member_container(&net, moho::tokens::material::NODES)?;
        let surface = text(container(&net, &[moho::tokens::material::TERMINALS, moho::tokens::material::SURFACE]).and_then(|t| member_value(&t, moho::tokens::material::UPSTREAM_NODE_PATH)))?;
        let node = member_container(&nodes, &surface)?;
        let param = |node: &ContainerHandle, name: &str| container(node, &[moho::tokens::material::PARAMETERS, name]).and_then(|p| member_value(&p, moho::tokens::material::VALUE));
        let upstream = |node: &ContainerHandle, name: &str| -> Option<ContainerHandle> {
            let conns = container(node, &[moho::tokens::material::INPUT_CONNECTIONS])?.get(&Token::from(name))?;
            let first = conns.as_vector()?.get(0)?;
            let up = text(member_value(first.as_container()?, moho::tokens::material::UPSTREAM_NODE_PATH))?;
            member_container(&nodes, &up)
        };
        let mut l = Look::default();
        if let Some(c) = color(param(&node, "diffuseColor")) {
            l.color = c;
        }
        if let Some(tex) = upstream(&node, "diffuseColor") {
            let file = match param(&tex, "file") {
                Some(Value::AssetPath(a)) => a.resolved_path().map(str::to_string).or_else(|| (!a.authored_path.is_empty()).then(|| a.authored_path.clone())),
                Some(Value::String(s)) => Some(s),
                _ => None,
            };
            if let Some(f) = file {
                l.texture = Some(crate::mesh_read::asset_on_disk(&f));
                l.color = [1.0, 1.0, 1.0];
                let space = container(&tex, &[moho::tokens::material::PARAMETERS, "file"]).and_then(|p| text(member_value(&p, moho::tokens::material::COLOR_SPACE)));
                l.texture_space = space.filter(|x| x != "auto").unwrap_or_default();
            }
        }
        if let Some(o) = number(param(&node, "opacity")) {
            l.opacity = o as f32;
        }
        if let Some(r) = number(param(&node, "roughness")) {
            l.roughness = r as f32;
        }
        if let Some(m) = number(param(&node, "metallic")) {
            l.metallic = m as f32;
        }
        let i = self.look_value(l);
        self.look_by_path.insert(key, i);
        Some(i)
    }

    /// The material a prim is bound to for the viewport: its preview binding, else its binding for all purposes.
    fn bound_look(&mut self, ix: &dyn SceneIndex, who: &str, c: &ContainerHandle) -> Option<usize> {
        let mb = member_container(c, moho::tokens::material_bindings::MATERIAL_BINDINGS)?;
        let m = ["preview", ""].iter().find_map(|p| paths(member_container(&mb, p).and_then(|b| member_value(&b, moho::tokens::material_bindings::PATH))).into_iter().next())?;
        self.depend(m.as_str(), who);
        self.material_look(ix, &m)
    }

    /// The look of a prim: its material, else its display colour.
    fn prim_look(&mut self, ix: &dyn SceneIndex, who: &str, c: &ContainerHandle) -> usize {
        if let Some(i) = self.bound_look(ix, who, c) {
            return i;
        }
        if let Some((v, interp, _)) = primvar(c, "displayColor") {
            if interp == "constant" {
                if let Some(col) = color(Some(v)) {
                    return self.look_value(Look { color: col, ..Default::default() });
                }
            }
        }
        0
    }

    /// Where a prim draws: its world transform, repeated at every instance of each instancer it is a prototype of, nested
    /// instancers included. Each place names what it picks as: the instance for a native instance, the instancer for a point
    /// instancer; None is the prim itself.
    fn places(&mut self, ix: &dyn SceneIndex, path: &sdf::Path, c: &ContainerHandle, depth: u32) -> (Vec<(DMat4, Option<Rc<str>>)>, bool) {
        let (w, mut varying) = world_of(c);
        let by = paths(value_at(c, "instancedBy/paths"));
        if by.is_empty() || depth > 16 {
            return (vec![(w, None)], varying);
        }
        let roots = paths(value_at(c, "instancedBy/prototypeRoots"));
        let mut out = Vec::new();
        for (k, inst) in by.iter().enumerate() {
            self.depend(inst.as_str(), path.as_str());
            let Some(ic) = ix.prim(inst).data else { continue };
            let protos = paths(value_at(&ic, "instancerTopology/prototypes"));
            let root = roots.get(k).filter(|r| protos.contains(r)).cloned().or_else(|| protos.iter().find(|p| path.has_prefix(p)).cloned());
            let Some(pi) = root.and_then(|r| protos.iter().position(|p| *p == r)) else { continue };
            let Some(indices) = locate(&ic, &Locator::parse("instancerTopology/instanceIndices")).and_then(|v| v.as_vector()?.get(pi)).and_then(|v| v.value()).and_then(moho::schema::as_ints) else { continue };
            let mask = match value_at(&ic, "instancerTopology/mask") {
                Some(Value::BoolVec(m)) => m,
                _ => Vec::new(),
            };
            let locations = paths(value_at(&ic, "instancerTopology/instanceLocations"));
            let count = indices.iter().map(|&i| i.max(0) as usize + 1).max().unwrap_or(0);
            let mats = instance_matrices(&ic, count);
            varying |= ["hydra:instanceTransforms", "hydra:instanceTranslations", "hydra:instanceRotations", "hydra:instanceScales"].iter().any(|n| primvar(&ic, n).is_some_and(|p| p.2));
            let (outer, v) = self.places(ix, inst, &ic, depth + 1);
            varying |= v;
            let own: Rc<str> = Rc::from(inst.as_str());
            for &i in &indices {
                let i = i.max(0) as usize;
                if mask.get(i) == Some(&false) {
                    continue;
                }
                let here: Rc<str> = locations.get(i).map_or_else(|| own.clone(), |l| Rc::from(l.as_str()));
                for (ow, name) in &outer {
                    out.push((*ow * mats[i] * w, Some(name.clone().unwrap_or_else(|| here.clone()))));
                }
            }
        }
        (out, varying)
    }

    fn purpose_shown(&self, purpose: &str) -> bool {
        match purpose {
            "render" => self.filter.purposes.render,
            "proxy" => self.filter.purposes.proxy,
            "guide" => self.filter.purposes.guide,
            _ => true,
        }
    }

    fn shown(&self, name: &str) -> bool {
        (self.filter.root.is_empty() || under(name, &self.filter.root)) && !self.filter.exclude.iter().any(|e| under(name, e))
    }

    /// Reads one prim of Moho's index again: what it draws, nothing else.
    fn step(&mut self, ix: &dyn SceneIndex, stage: &Stage, task: Task) {
        self.prims_visited += 1;
        let key = task.path.as_str().to_string();
        if self.by_prim.remove(&key).is_some() {
            self.items_dirty = true;
        }
        self.timed.remove(&key);
        if task.recurse {
            for k in ix.children(&task.path).into_iter().rev() {
                self.push(k, true);
            }
        }
        // What draws through this prim follows it.
        if !self.full {
            if let Some(who) = self.deps.remove(&key) {
                for w in who {
                    if let Ok(p) = sdf::Path::new(&w) {
                        self.push(p, false);
                    }
                }
            }
        }
        let prim = ix.prim(&task.path);
        let Some(c) = prim.data else { return };
        let ty = prim.ty.as_str().to_string();
        match ty.as_str() {
            "material" => {
                self.look_by_path.remove(&key);
                return;
            }
            // A subset edit doesn't dirty its mesh.
            "geomSubset" => {
                if !self.full {
                    if let Some(parent) = task.path.parent() {
                        self.push(parent, false);
                    }
                }
                return;
            }
            "mesh" | "camera" => {}
            x if implicit_type(x).is_some() || is_light(x) => {}
            _ => return,
        }
        if VisibilitySchema::get(&c).and_then(|v| v.visibility()) == Some(false) {
            return;
        }
        let purpose = PurposeSchema::get(&c).and_then(|p| p.purpose()).map_or_else(|| "default".to_string(), |p| p.as_str().to_string());
        if !self.purpose_shown(&purpose) {
            return;
        }
        let (places, mut varying) = self.places(ix, &task.path, &c, 0);
        let own: Rc<str> = Rc::from(key.as_str());
        let places: Vec<(DMat4, Rc<str>)> = places.into_iter().map(|(w, n)| (w, n.unwrap_or_else(|| own.clone()))).filter(|(_, n)| self.shown(n)).collect();
        if places.is_empty() {
            return;
        }
        let instanced = value_at(&c, "instancedBy/paths").is_some_and(|v| !paths(Some(v)).is_empty());
        let mut posed_at = None;
        let found = match ty.as_str() {
            "mesh" => {
                let look = self.prim_look(ix, &key, &c);
                let (found, posed, v) = self.mesh_items(ix, stage, &task.path, &c, look, instanced);
                posed_at = posed;
                varying |= v;
                found
            }
            "camera" => self.glyph([0.45, 0.6, 0.8], 0.4),
            x if is_light(x) => self.glyph(color(value_at(&c, "light/color")).unwrap_or([1.0, 0.95, 0.7]), 0.25),
            x => {
                let look = self.prim_look(ix, &key, &c);
                self.gprim_items(&c, x, look)
            }
        };
        if found.is_empty() {
            return;
        }
        let mut list = Vec::with_capacity(found.len() * places.len());
        for (w, name) in &places {
            let world = posed_at.unwrap_or(*w);
            for &(g, l) in &found {
                list.push(Item { geom: g, look: l, world, prim: name.clone(), depends_on_time: varying });
            }
        }
        self.by_prim.insert(key, list);
        self.items_dirty = true;
    }

    /// A mesh's triangles, one set per subset bound to its own material. With them, where a skeleton poses it, if it does,
    /// and whether it varies over time.
    #[allow(clippy::type_complexity)]
    fn mesh_items(&mut self, ix: &dyn SceneIndex, stage: &Stage, path: &sdf::Path, c: &ContainerHandle, look: usize, instanced: bool) -> (Vec<(usize, usize)>, Option<DMat4>, bool) {
        let Some((pv, _, mut varying)) = primvar(c, "points") else { return (Vec::new(), None, false) };
        let Some(mut points) = vec3fs(pv) else { return (Vec::new(), None, false) };
        let mesh = MeshSchema::get(c);
        let topo = mesh.as_ref().and_then(|m| m.topology());
        let counts = topo.as_ref().and_then(|t| t.face_vertex_counts()).unwrap_or_default();
        let fvi = topo.as_ref().and_then(|t| t.face_vertex_indices()).unwrap_or_default();
        let left = topo.as_ref().and_then(|t| t.orientation()).is_some_and(|o| o.as_str() == "leftHanded");
        // Moho has no skeleton imaging: a skinned mesh is posed from the stage, in the skeleton's space.
        let mut posed_at = None;
        if !instanced {
            if let Ok(prim) = stage.prim(path.clone()) {
                if let Some(skel) = bound_skeleton(&prim) {
                    self.depend(skel.as_str(), path.as_str());
                    if let Some((posed, at, v)) = pose(stage, &prim, &points, self.time) {
                        points = posed;
                        posed_at = Some(at);
                        varying |= v;
                        if v {
                            self.timed.insert(path.as_str().to_string());
                        }
                    }
                }
            }
        }
        // st, or the first set of coordinates.
        let mut uv: Vec<[f32; 2]> = Vec::new();
        for name in ["st", "st0", "UVMap", "uv", "map1"] {
            if let Some((Value::Vec2fVec(vals), interp, _)) = primvar(c, name) {
                let list: Vec<[f32; 2]> = vals.iter().map(|x| [x.x, x.y]).collect();
                if let Some(c) = per_corner(&list, &interp, &fvi, &counts) {
                    uv = c;
                    break;
                }
            }
        }
        let mut col: Vec<[u8; 4]> = Vec::new();
        if let Some((v, interp, _)) = primvar(c, "displayColor") {
            if interp != "constant" {
                if let Some(vals) = vec3fs(v) {
                    let list: Vec<[u8; 4]> = vals.iter().map(|c| [srgb8(c.x), srgb8(c.y), srgb8(c.z), 255]).collect();
                    col = per_corner(&list, &interp, &fvi, &counts).unwrap_or_default();
                }
            }
        }
        let normals_owned: Option<Vec<gf::Vec3f>> = primvar(c, "normals").and_then(|(v, interp, _)| {
            let n = vec3fs(v)?;
            match interp.as_str() {
                "faceVarying" if n.len() == fvi.len() => Some(n),
                "vertex" | "varying" if n.len() == points.len() => Some(fvi.iter().map(|&i| n[i.max(0) as usize]).collect()),
                _ => None,
            }
        });
        let normals = normals_owned.as_deref();
        let base_hash = hash_geom(&points, &counts, &fvi, &uv, &col, normals.unwrap_or(&[]));

        // Subsets bound to their own material each get their own triangles.
        let mut parts: Vec<(HashSet<u32>, usize, u64)> = Vec::new();
        let mut covered: HashSet<u32> = HashSet::new();
        for k in ix.children(path) {
            let sub = ix.prim(&k);
            if sub.ty.as_str() != moho::tokens::prim_type::GEOM_SUBSET {
                continue;
            }
            let Some(sc) = sub.data else { continue };
            if text(value_at(&sc, "geomSubset/type")).is_some_and(|t| t != "typeFaceSet") {
                continue;
            }
            let Some(mlook) = self.bound_look(ix, path.as_str(), &sc) else { continue };
            let ids = value_at(&sc, "geomSubset/indices").and_then(moho::schema::as_ints).unwrap_or_default();
            let set: HashSet<u32> = ids.iter().map(|&i| i as u32).collect();
            let mut h = std::collections::hash_map::DefaultHasher::new();
            base_hash.hash(&mut h);
            ids.hash(&mut h);
            covered.extend(set.iter().copied());
            parts.push((set, mlook, h.finish()));
        }
        let mut out = Vec::new();
        if parts.is_empty() {
            let i = self.add_geom(base_hash, || triangles(&points, &counts, &fvi, &uv, &col, normals, left, None));
            out.push((i, look));
            return (out, posed_at, varying);
        }
        for (set, mlook, hash) in parts {
            let i = self.add_geom(hash, || triangles(&points, &counts, &fvi, &uv, &col, normals, left, Some(&set)));
            out.push((i, mlook));
        }
        let rest: HashSet<u32> = (0..counts.len() as u32).filter(|f| !covered.contains(f)).collect();
        if !rest.is_empty() {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            base_hash.hash(&mut h);
            0xfeed_u32.hash(&mut h);
            let i = self.add_geom(h.finish(), || triangles(&points, &counts, &fvi, &uv, &col, normals, left, Some(&rest)));
            out.push((i, look));
        }
        (out, posed_at, varying)
    }

    /// A small shape standing for a prim with no surface: a light or a camera.
    fn glyph(&mut self, color: [f32; 3], size: f32) -> Vec<(usize, usize)> {
        let s = size;
        let pts = [(s, 0.0, 0.0), (-s, 0.0, 0.0), (0.0, s, 0.0), (0.0, -s, 0.0), (0.0, 0.0, s), (0.0, 0.0, -s)].map(|p| gf::vec3f(p.0, p.1, p.2));
        let fvi = [0, 2, 4, 2, 1, 4, 1, 3, 4, 3, 0, 4, 2, 0, 5, 1, 2, 5, 3, 1, 5, 0, 3, 5];
        let counts = [3; 8];
        let hash = hash_geom(&pts, &counts, &fvi, &[], &[], &[]);
        let g = self.add_geom(hash, || triangles(&pts, &counts, &fvi, &[], &[], None, false, None));
        let l = self.look_value(Look { color, ..Default::default() });
        vec![(g, l)]
    }

    /// An implicit shape, from its parameters under its Hydra type's schema.
    fn gprim_items(&mut self, c: &ContainerHandle, ty: &str, look: usize) -> Vec<(usize, usize)> {
        let Some(usd_ty) = implicit_type(ty) else { return Vec::new() };
        let schema = member_container(c, ty);
        let param = |name: &str| schema.as_ref().and_then(|s| number(member_value(s, name)));
        let axis = schema.as_ref().and_then(|s| text(member_value(s, "axis"))).unwrap_or_else(|| "Y".to_string());
        let Some(m) = crate::mesh_read::gprim_mesh(usd_ty, &param, &axis) else { return Vec::new() };
        let pts: Vec<gf::Vec3f> = m.positions().iter().map(|p| v3f(*p)).collect();
        let mut counts = Vec::new();
        let mut fvi = Vec::new();
        for f in 0..m.num_faces() {
            let p = m.face_points(f);
            counts.push(p.len() as i32);
            fvi.extend(p.iter().map(|&i| i as i32));
        }
        // Implicit shapes have their hard edges: a cube's corners don't average.
        let by_corner = aztek_geo::normals::corner_normals(&m, &aztek_geo::normals::CornerNormalOptions::default());
        let mut normals = Vec::with_capacity(fvi.len());
        for f in 0..m.num_faces() {
            for c in m.face_corners(f) {
                let n = by_corner[c as usize];
                normals.push(gf::vec3f(n.x, n.y, n.z));
            }
        }
        let hash = hash_geom(&pts, &counts, &fvi, &[], &[], &normals);
        let i = self.add_geom(hash, || triangles(&pts, &counts, &fvi, &[], &[], Some(&normals), false, None));
        vec![(i, look)]
    }

    /// Starts over for a changed stage or filter.
    fn restart(&mut self) {
        // What animated points leave behind is bounded: past this the geometry starts afresh.
        const VERTEX_LIMIT: usize = 20_000_000;
        if self.stored_vertices > VERTEX_LIMIT {
            self.geoms.clear();
            self.geom_by_hash.clear();
            self.stored_vertices = 0;
            self.generation += 1;
            self.items.clear();
            self.item_version += 1;
        }
        // What's showing stays until the new pass has finished, so a filter change on a big stage doesn't flicker.
        self.show_partial = self.items.is_empty();
        self.full = true;
        self.queue.clear();
        self.by_prim.clear();
        self.deps.clear();
        self.timed.clear();
        self.look_by_path.clear();
        self.prims_visited = 0;
        self.push(sdf::Path::abs_root(), true);
    }

    /// What Moho said since it was last asked, as prims to read again.
    fn take_notices(&mut self) {
        let Some(r) = &self.reader else { return };
        let removed = std::mem::take(&mut *r.log.removed.borrow_mut());
        let added = std::mem::take(&mut *r.log.added.borrow_mut());
        let dirtied = std::mem::take(&mut *r.log.dirtied.borrow_mut());
        for p in removed {
            let root = p.as_str().to_string();
            let before = self.by_prim.len();
            self.by_prim.retain(|k, _| !under(k, &root));
            self.items_dirty |= self.by_prim.len() != before;
            self.look_by_path.retain(|k, _| !under(k, &root));
            let hit: Vec<String> = self.deps.keys().filter(|k| under(k, &root)).cloned().collect();
            for k in hit {
                for w in self.deps.remove(&k).unwrap_or_default() {
                    if let Ok(p) = sdf::Path::new(&w) {
                        self.push(p, false);
                    }
                }
            }
        }
        for p in added {
            self.push(p, true);
        }
        for p in dirtied {
            self.push(p, false);
        }
    }

    fn publish(&mut self) {
        if self.items_dirty && (!self.full || self.show_partial) {
            self.items = self.by_prim.values().flatten().cloned().collect();
            self.item_version += 1;
            self.items_dirty = false;
            self.has_varying = !self.timed.is_empty() || self.items.iter().any(|i| i.depends_on_time);
        }
    }

    /// Brings the scene up to date with the stage, working for at most `budget`. Returns true when finished.
    pub fn update(&mut self, stage: &Stage, _stage_version: u64, _changes: &Changes, filter: &Filter, t: f64, budget: Duration) -> bool {
        if self.reader.is_none() {
            self.reader = Some(Reader::new(stage, t));
            self.time = t;
            self.filter = filter.clone();
            self.restart();
        }
        if *filter != self.filter {
            self.filter = filter.clone();
            self.restart();
        }
        if t != self.time {
            self.time = t;
            if let Some(r) = &self.reader {
                r.stage.set_time(TimeCode::new(t));
            }
            for k in std::mem::take(&mut self.timed) {
                if let Ok(p) = sdf::Path::new(&k) {
                    self.push(p, false);
                }
            }
        }
        if let Some(r) = &self.reader {
            r.stage.apply_pending_updates();
        }
        self.take_notices();
        let Some(ix) = self.reader.as_ref().map(|r| r.index.clone()) else { return true };
        let start = Instant::now();
        let mut n = 0u32;
        let mut seen: HashSet<(String, bool)> = HashSet::new();
        while let Some(task) = self.queue.pop() {
            // The same prim twice in one batch reads once.
            if !self.full && !seen.insert((task.path.as_str().to_string(), task.recurse)) {
                continue;
            }
            self.step(&*ix, stage, task);
            n += 1;
            if n % 16 == 0 && start.elapsed() >= budget {
                self.publish();
                return false;
            }
        }
        self.full = false;
        self.publish();
        true
    }

    /// The nearest item a world-space ray hits: (prim path, distance along the ray, world point).
    pub fn raycast(&self, origin: DVec3, dir: DVec3) -> Option<(Rc<str>, f64, DVec3)> {
        let mut best: Option<(Rc<str>, f64, DVec3)> = None;
        for it in &self.items {
            let g = &self.geoms[it.geom];
            let inv = it.world.inverse();
            let (o, d) = (inv.transform_point3(origin), inv.transform_vector3(dir));
            if !ray_box(o, d, g.lo.as_dvec3(), g.hi.as_dvec3()) {
                continue;
            }
            for tri in g.indices.chunks_exact(3) {
                let p = |k: usize| Vec3::from_array(g.vertices[tri[k] as usize].pos).as_dvec3();
                let Some(t) = ray_tri(o, d, p(0), p(1), p(2)) else { continue };
                let hit = it.world.transform_point3(o + d * t);
                let dist = (hit - origin).dot(dir);
                if dist > 0.0 && best.as_ref().is_none_or(|b| dist < b.1) {
                    best = Some((it.prim.clone(), dist, hit));
                }
            }
        }
        best
    }

    /// The world bounds of everything at or under a prim, or of the whole scene with no prim.
    pub fn bounds(&self, under: Option<&str>) -> Option<(DVec3, DVec3)> {
        let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
        let mut any = false;
        for it in &self.items {
            if let Some(u) = under {
                let p: &str = &it.prim;
                if !(p == u || p.starts_with(u) && p.as_bytes().get(u.len()) == Some(&b'/')) {
                    continue;
                }
            }
            let g = &self.geoms[it.geom];
            for c in 0..8 {
                let x = if c & 1 == 0 { g.lo.x } else { g.hi.x } as f64;
                let y = if c & 2 == 0 { g.lo.y } else { g.hi.y } as f64;
                let z = if c & 4 == 0 { g.lo.z } else { g.hi.z } as f64;
                let w = it.world.transform_point3(DVec3::new(x, y, z));
                lo = lo.min(w);
                hi = hi.max(w);
            }
            any = true;
        }
        any.then_some((lo, hi))
    }
}

fn ray_box(o: DVec3, d: DVec3, lo: DVec3, hi: DVec3) -> bool {
    let (mut t0, mut t1) = (f64::MIN, f64::MAX);
    for i in 0..3 {
        if d[i].abs() < 1e-12 {
            if o[i] < lo[i] || o[i] > hi[i] {
                return false;
            }
        } else {
            let (a, b) = ((lo[i] - o[i]) / d[i], (hi[i] - o[i]) / d[i]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    t1 >= t0 && t1 >= 0.0
}

fn ray_tri(o: DVec3, d: DVec3, a: DVec3, b: DVec3, c: DVec3) -> Option<f64> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-14 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let w = d.dot(q) * inv;
    if w < 0.0 || u + w > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t > 0.0).then_some(t)
}
