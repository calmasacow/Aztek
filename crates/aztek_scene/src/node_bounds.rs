
use aztek_geo::mesh::Bounds;
use glam::DVec3;

use crate::components;
use crate::graph::Graph;
use crate::mesh_nodes::MeshNode;
use crate::plug::NodeId;
use crate::transform::Transform;

/// Object-space bounds of a node's own geometry: a mesh's points, or a point provider's components (a curve's points
/// and handles). A transform has its shapes' bounds. Invalid for nodes with none, such as groups and locators. Reads
/// evaluated values.
pub fn object_bounds(g: &mut Graph, id: NodeId) -> Bounds {
    let mut b = Bounds::default();
    if crate::dag::is_transform(g, id) {
        for sh in crate::dag::shapes(g, id, false) {
            let s = object_bounds(g, sh);
            if s.valid() {
                b.extend(s.min);
                b.extend(s.max);
            }
        }
        return b;
    }
    let Some(n) = g.node(id) else { return b };
    // A plug-in's shape says its own bounds.
    if crate::scripted::is_plugin_shape(&n.ty().name) {
        use crate::transform::DagNode;
        let at = |a: usize| crate::plug::PlugRef::new(id, a as i32);
        let (lo, hi) = (g.value(&at(DagNode::BOUNDING_BOX_MIN)).map(|v| v.as_vec3()), g.value(&at(DagNode::BOUNDING_BOX_MAX)).map(|v| v.as_vec3()));
        if let (Ok(lo), Ok(hi)) = (lo, hi) {
            if lo.cmple(hi).all() && lo != hi {
                b.extend(lo);
                b.extend(hi);
            }
        }
        return b;
    }
    if let Some(points) = components::point_provider(n).and_then(|pp| pp.points) {
        for (_, p) in points(g, id) {
            b.extend(p);
        }
        return b;
    }
    // A hair description: its splines' points.
    if n.ty().is_a(crate::xjen::DESCRIPTION) {
        g.evaluate();
        if let Some(d) = crate::xjen::render_splines(g, id) {
            for p in d.splines.iter().flat_map(|s| s.points.iter()) {
                b.extend(*p);
            }
        }
        return b;
    }
    if n.ty().is_a("mesh") {
        if let Some(m) = n.data().mesh(MeshNode::OUT_MESH) {
            if m.num_points() > 0 {
                b = m.bounds();
            }
        }
    }
    b
}

/// The eight corners of `local` through `m`.
pub fn transformed(local: &Bounds, m: &glam::DMat4) -> Bounds {
    let mut out = Bounds::default();
    if !local.valid() {
        return out;
    }
    for c in 0..8 {
        let corner = DVec3::new(
            if c & 1 != 0 { local.max.x } else { local.min.x },
            if c & 2 != 0 { local.max.y } else { local.min.y },
            if c & 4 != 0 { local.max.z } else { local.min.z },
        );
        out.extend(m.transform_point3(corner));
    }
    out
}

/// A node's world bounds: exact transformed mesh points, or the transformed local box for other shapes.
pub fn world_bounds(g: &mut Graph, id: NodeId) -> Bounds {
    if let Some(n) = g.node(id) {
        if n.ty().is_a("mesh") {
            if let Some(m) = n.data().mesh(MeshNode::OUT_MESH) {
                let w = n.matrix(Transform::WORLD_MATRIX);
                let mut out = Bounds::default();
                for p in 0..m.point_capacity() {
                    if m.point_valid(p) {
                        out.extend(w.transform_point3(m.position(p)));
                    }
                }
                if out.valid() {
                    return out;
                }
            }
        }
    }
    let local = object_bounds(g, id);
    if !local.valid() {
        return Bounds::default();
    }
    let w = g.node(id).unwrap().matrix(Transform::WORLD_MATRIX);
    transformed(&local, &w)
}
