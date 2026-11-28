//! What Harold renders of the USD stages proxy shapes hold: each stage read through Moho as the viewport reads it, for
//! the render purpose rather than the proxy one, as a renderer reads a stage.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use aztek_scene::harold::external::{Geometry, Look, Surface};
use aztek_scene::plug::NodeId;
use aztek_scene::session::Session;
use aztek_scene::transform::DagNode;
use glam::{DMat4, Vec2, Vec3};

use crate::draw::{Filter, Purposes, Scene};
use crate::stages;
use crate::util::get_str;

#[derive(Default)]
struct Read {
    entry_id: i64,
    scene: Scene,
    generation: u64,
    geometries: Vec<Option<Arc<Geometry>>>,
}

thread_local! {
    static READS: RefCell<HashMap<NodeId, Read>> = RefCell::new(HashMap::new());
}

fn geometry(g: &crate::draw::Geom) -> Geometry {
    Geometry {
        positions: g.vertices.iter().map(|v| Vec3::from_array(v.pos)).collect(),
        normals: g.vertices.iter().map(|v| Vec3::from_array(v.nrm)).collect(),
        uvs: g.vertices.iter().map(|v| Vec2::from_array(v.uv)).collect(),
        tris: g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
    }
}

/// Every proxy shape's prims to render now.
pub fn surfaces(s: &mut Session) -> Vec<Surface> {
    let g = &mut s.graph;
    crate::translate::drive_prims(g);
    let shapes = stages::all_proxies(g);
    let mut out = Vec::new();
    READS.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|k, _| shapes.contains(k));
        for &shape in &shapes {
            let Ok(entry) = stages::entry_of(g, shape) else { continue };
            let exclude = get_str(g, shape, "excludePrimPaths").unwrap_or_default().split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            let filter = Filter { root: get_str(g, shape, "primPath").unwrap_or_default(), exclude, purposes: Purposes { render: true, proxy: false, guide: false } };
            let time = stages::time_of(g, shape);
            let world: DMat4 = g.node(shape).map_or(DMat4::IDENTITY, |n| n.matrix(DagNode::WORLD_MATRIX));
            let name = g.path(shape);
            let d = r.entry(shape).or_default();
            if d.entry_id != entry.id {
                *d = Read { entry_id: entry.id, ..Default::default() };
            }
            d.scene.update(&entry.stage, entry.version.get(), &entry.changes.borrow(), &filter, time, Duration::from_secs(3600));
            if d.generation != d.scene.generation {
                d.generation = d.scene.generation;
                d.geometries.clear();
            }
            d.geometries.resize(d.scene.geoms.len(), None);
            for it in &d.scene.items {
                let geom = d.geometries[it.geom].get_or_insert_with(|| Arc::new(geometry(&d.scene.geoms[it.geom]))).clone();
                let l = &d.scene.looks[it.look];
                let look = Look { color: Vec3::from_array(l.color), opacity: l.opacity, roughness: l.roughness, metallic: l.metallic, texture: l.texture.clone().map(|t| (t, l.texture_space.clone())) };
                out.push(Surface { shape, name: format!("{name},{}", it.prim), geometry: geom, world: world * it.world, look });
            }
        }
    });
    out
}
