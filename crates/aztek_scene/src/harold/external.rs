//! Surfaces from outside the dependency graph that Harold renders beside the scene's own shapes: what the USD stages
//! proxy shapes hold. A source registers once and is asked for its surfaces at every translation.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use aztek_render::geom::MeshData;
use glam::{DMat4, Vec2, Vec3};

use crate::plug::NodeId;
use crate::session::Session;

/// Triangles in their own space, shared by every surface drawing them.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub tris: Vec<[u32; 3]>,
}

/// How a surface looks: a UsdPreviewSurface's colour or texture, roughness, metalness and opacity.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub color: Vec3,
    pub opacity: f32,
    pub roughness: f32,
    pub metallic: f32,
    /// The texture file and its colour space as the file says; an empty space is `auto`.
    pub texture: Option<(String, String)>,
}

/// One placement of a geometry.
pub struct Surface {
    /// The node it belongs to: its visibility and light links are that node's.
    pub shape: NodeId,
    pub name: String,
    pub geometry: Arc<Geometry>,
    pub world: DMat4,
    pub look: Look,
}

pub type Source = fn(&mut Session) -> Vec<Surface>;

fn sources() -> &'static Mutex<Vec<(&'static str, Source)>> {
    static S: Mutex<Vec<(&'static str, Source)>> = Mutex::new(Vec::new());
    &S
}

/// Registers a source of surfaces by name; a second registration under the same name replaces the first.
pub fn register(name: &'static str, f: Source) {
    let mut s = sources().lock().unwrap();
    s.retain(|(n, _)| *n != name);
    s.push((name, f));
}

/// Every registered source's surfaces now.
pub fn gather(s: &mut Session) -> Vec<Surface> {
    let list: Vec<Source> = sources().lock().unwrap().iter().map(|(_, f)| *f).collect();
    list.into_iter().flat_map(|f| f(s)).collect()
}

/// The renderer's meshes for geometries, kept while their geometry lives.
#[derive(Default)]
pub struct Meshes(HashMap<usize, (Weak<Geometry>, Arc<MeshData>)>);

impl Meshes {
    pub fn get(&mut self, name: &str, g: &Arc<Geometry>) -> Arc<MeshData> {
        self.0.retain(|_, (w, _)| w.strong_count() > 0);
        let key = Arc::as_ptr(g) as usize;
        if let Some((w, d)) = self.0.get(&key) {
            if w.upgrade().is_some_and(|x| Arc::ptr_eq(&x, g)) {
                return d.clone();
            }
        }
        let n = g.tris.len();
        let d = Arc::new(MeshData::new(name, g.positions.clone(), g.normals.clone(), g.uvs.clone(), g.tris.clone(), vec![0; n]));
        self.0.insert(key, (Arc::downgrade(g), d.clone()));
        d
    }
}
