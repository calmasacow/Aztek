//! Mesh > Transfer Shading Sets (`transferShadingSets`): the first mesh named or selected is the source; each of the
//! others has every face put in the shading group of the source face nearest it. -sampleSpace says where faces are
//! compared (0 world, 1 each object's own space); -searchMethod how the nearest source face is found (0 along the
//! target face's normal, falling back to the closest point when the normal meets nothing; 1 the closest point).

use std::cell::Cell;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat4, DVec3};
use serde_json::{json, Value};

use crate::components::ComponentMode;
use crate::graph::Graph;
use crate::object_sets::Member;
use crate::plug::NodeId;
use crate::session::Session;

thread_local! {
    /// The values -edit keeps and -query gives, used when a run names none.
    static SETTINGS: Cell<(i64, i64)> = const { Cell::new((0, 0)) };
}

/// A source triangle in the space faces are compared in, with the face it came from.
struct Tri {
    a: DVec3,
    b: DVec3,
    c: DVec3,
    face: u32,
}

fn closest_on_triangle(p: DVec3, a: DVec3, b: DVec3, c: DVec3) -> DVec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// Where a line through `o` along `d` meets the triangle, as the distance along `d` (either way), if it does.
fn line_hit(o: DVec3, d: DVec3, t: &Tri) -> Option<f64> {
    let e1 = t.b - t.a;
    let e2 = t.c - t.a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - t.a;
    let u = s.dot(p) * inv;
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < -1e-9 || u + v > 1.0 + 1e-9 {
        return None;
    }
    Some(e2.dot(q) * inv)
}

fn nearest_face(tris: &[Tri], centre: DVec3, normal: DVec3, along_normal: bool) -> Option<u32> {
    if along_normal && normal.length_squared() > 0.0 {
        let hit = tris.iter().filter_map(|t| line_hit(centre, normal, t).map(|d| (d.abs(), t.face))).min_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((_, f)) = hit {
            return Some(f);
        }
    }
    tris.iter()
        .map(|t| (closest_on_triangle(centre, t.a, t.b, t.c).distance_squared(centre), t.face))
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, f)| f)
}

fn space(g: &mut Graph, shape: NodeId, world: bool) -> DMat4 {
    if world {
        crate::rig::world(g, crate::dag::transform_of(g, shape))
    } else {
        DMat4::IDENTITY
    }
}

fn transfer(s: &mut Session, a: &Args) -> CmdResult {
    let (mut spa, mut sm) = SETTINGS.with(Cell::get);
    if let Some(v) = a.get("sampleSpace").and_then(Value::as_i64) {
        spa = v;
    }
    if let Some(v) = a.get("searchMethod").and_then(Value::as_i64) {
        sm = v;
    }
    if !(0..=1).contains(&spa) {
        fail!("transferShadingSets: -sampleSpace is 0 (world) or 1 (object)");
    }
    if !(0..=1).contains(&sm) {
        fail!("transferShadingSets: -searchMethod is 0 (along the normal) or 1 (closest point)");
    }
    if a.bool("query") {
        if a.bool("searchMethod") || a.get("queried").and_then(Value::as_array).is_some_and(|q| q.iter().any(|x| x == "searchMethod")) {
            return Ok(json!(sm));
        }
        return Ok(json!(spa));
    }
    if a.bool("edit") {
        SETTINGS.with(|c| c.set((spa, sm)));
        return Ok(Value::Null);
    }

    let g = &mut s.graph;
    let names = a.named();
    let nodes: Vec<NodeId> = if names.is_empty() {
        g.selection().to_vec()
    } else {
        let mut out = Vec::new();
        for n in &names {
            match g.find(n)? {
                Some(id) => out.push(id),
                None => fail!("transferShadingSets: No object matches name: {n}"),
            }
        }
        out
    };
    let mut meshes: Vec<NodeId> = Vec::new();
    for id in nodes {
        if let Some(m) = crate::components::as_mesh(g, id) {
            if !meshes.contains(&m) {
                meshes.push(m);
            }
        }
    }
    if meshes.len() < 2 {
        fail!("transferShadingSets: select the mesh to copy shading from, then the meshes to give it to");
    }
    let source = meshes[0];
    let groups = crate::shading::membership_of(g, source);
    if groups.is_empty() {
        fail!("transferShadingSets: {} has no shading to copy", crate::components::display_path(g, source));
    }
    let world = spa == 0;
    let m_src = space(g, source, world);
    let Some(src_mesh) = crate::components::mesh_of(g, source) else { fail!("transferShadingSets: the source has no mesh") };
    let src_groups = crate::shading::face_groups(&src_mesh, &groups);
    let mut tris = Vec::new();
    for f in 0..src_mesh.face_capacity() {
        if !src_mesh.face_valid(f) {
            continue;
        }
        let pts: Vec<DVec3> = src_mesh.face_points(f).into_iter().map(|p| m_src.transform_point3(src_mesh.position(p))).collect();
        for k in 1..pts.len().saturating_sub(1) {
            tris.push(Tri { a: pts[0], b: pts[k], c: pts[k + 1], face: f });
        }
    }
    if tris.is_empty() {
        fail!("transferShadingSets: the source has no faces");
    }

    for &target in &meshes[1..] {
        let m_dst = space(g, target, world);
        let Some(mesh) = crate::components::mesh_of(g, target) else { continue };
        let mut by_group: Vec<Vec<u32>> = vec![Vec::new(); groups.len()];
        let mut count = 0;
        for f in 0..mesh.face_capacity() {
            if !mesh.face_valid(f) {
                continue;
            }
            count += 1;
            let pts: Vec<DVec3> = mesh.face_points(f).into_iter().map(|p| m_dst.transform_point3(mesh.position(p))).collect();
            let centre = pts.iter().copied().sum::<DVec3>() / pts.len().max(1) as f64;
            let mut normal = DVec3::ZERO;
            for k in 0..pts.len() {
                normal += pts[k].cross(pts[(k + 1) % pts.len()]);
            }
            let normal = normal.normalize_or_zero();
            let Some(sf) = nearest_face(&tris, centre, normal, sm == 0) else { continue };
            if let Some(&k) = src_groups.get(sf as usize) {
                if k < groups.len() {
                    by_group[k].push(f);
                }
            }
        }
        let used: Vec<usize> = (0..groups.len()).filter(|&k| !by_group[k].is_empty()).collect();
        for &k in &used {
            let sg = groups[k].0;
            let member = if used.len() == 1 && by_group[k].len() == count {
                Member::object(target)
            } else {
                Member { node: target, kind: ComponentMode::Face, ids: std::mem::take(&mut by_group[k]), plug: None }
            };
            crate::shading::assign(g, sg, &[member])?;
        }
    }
    Ok(Value::Null)
}

pub fn register(c: &mut Commands<Session>) {
    c.register(
        CommandDef::<Session>::new(
            "transferShadingSets",
            "Mesh > Transfer Shading Sets: the first mesh is the source; every face of the others goes into the shading \
             group of the source face nearest it. -sampleSpace 0 compares in world space, 1 in each object's own; \
             -searchMethod 0 looks along each face's normal (the closest point where that meets nothing), 1 takes the \
             closest point. -edit keeps the values given for later runs, -query gives them.",
            transfer,
        )
        .positional("source then targets")
        .flag(FlagDef::new("sampleSpace", "spa", ArgType::Int, Value::Null, "0 world space, 1 object space."))
        .flag(FlagDef::new("searchMethod", "sm", ArgType::Int, Value::Null, "0 along the face normal, 1 closest point."))
        .flag(FlagDef::new("query", "q", ArgType::Bool, Value::Null, "Query."))
        .flag(FlagDef::new("edit", "e", ArgType::Bool, Value::Null, "Edit."))
        .flag(FlagDef::new("queried", "", ArgType::List, Value::Null, "What -query asks for.")),
    );
}
