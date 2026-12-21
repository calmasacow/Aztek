//! UV Editor soft selection: UV-space falloff weights and the helpers that map UV selections to weights.
//!
//! Soft selection has one switch and one falloff curve with the 3D viewport (the UV Toolkit's Soft Selection controls),
//! but its own radius in UV units (`softSelect -sud`, `/softSelect/uvRadius`) so sizing the UV falloff never moves the
//! viewport's world-space falloff (and the other way round). Distances are measured in UV space: straight in UV for
//! Volume/Object/Global, and along the UV maps' edges for Surface, so disconnected shells never pull each other.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use aztek_core::PrefStore;
use aztek_geo::{Index, Mesh};
use glam::DVec2;

use crate::soft_select::{self, Curve};
use crate::uv_ops::{UvTopo, UV};

/// Whether soft selection is on (shared with the viewport).
pub fn enabled() -> bool {
    PrefStore::get().bool("general", soft_select::ENABLED, false)
}

/// The soft-selection falloff radius in UV units, separate from the viewport's world-space radius.
pub fn uv_radius() -> f64 {
    PrefStore::get().f64("general", soft_select::UV_RADIUS, 0.5).max(0.0)
}

/// The active falloff mode's name.
pub fn falloff_mode() -> String {
    soft_select::falloff_name()
}

/// The UV-space position of a map (all its corners share it).
pub fn map_uv(m: &Mesh, uv: &[[f32; 2]], tp: &UvTopo, map: Index) -> DVec2 {
    let _ = m;
    let Some(&c) = tp.maps.get(map as usize).and_then(|cs| cs.first()) else { return DVec2::ZERO };
    uv.get(c as usize).map_or(DVec2::ZERO, |p| DVec2::new(p[0] as f64, p[1] as f64))
}

/// The map ids selected by the given faces, edges, points or maps.
pub fn maps_for_selection(m: &Mesh, tp: &UvTopo, faces: &[Index], edges: &[Index], points: &[Index], maps: &[Index]) -> Vec<Index> {
    let mut out: Vec<Index> = maps.iter().copied().filter(|&mp| (mp as usize) < tp.maps.len()).collect();
    let face_set: std::collections::HashSet<Index> = faces.iter().copied().collect();
    let edge_set: std::collections::HashSet<Index> = edges.iter().copied().collect();
    let point_set: std::collections::HashSet<Index> = points.iter().copied().collect();
    let want_faces = !face_set.is_empty();
    let want_edges = !edge_set.is_empty();
    let want_points = !point_set.is_empty();
    if want_faces || want_edges || want_points {
        for c in 0..m.corner_capacity() {
            if !m.corner_valid(c) || !m.face_valid(m.corner_face(c)) {
                continue;
            }
            let mp = tp.corner_map[c as usize];
            if mp == aztek_geo::INVALID || mp as usize >= tp.maps.len() {
                continue;
            }
            let hit = (want_faces && face_set.contains(&m.corner_face(c)))
                || (want_edges && edge_set.contains(&m.corner_edge(c)))
                || (want_points && point_set.contains(&m.corner_point(c)));
            if hit {
                out.push(mp);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

#[derive(PartialEq)]
struct Dist(f64);
impl PartialOrd for Dist {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Eq for Dist {}
impl Ord for Dist {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0)
    }
}

fn map_neighbours(m: &Mesh, tp: &UvTopo, pos: &[DVec2]) -> Vec<Vec<(usize, f64)>> {
    let mut out: Vec<Vec<(usize, f64)>> = vec![Vec::new(); tp.maps.len()];
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let cs = m.face_corners(f);
        for k in 0..cs.len() {
            let a = tp.corner_map[cs[k] as usize] as usize;
            let b = tp.corner_map[cs[(k + 1) % cs.len()] as usize] as usize;
            if a == b || a >= pos.len() || b >= pos.len() {
                continue;
            }
            let d = (pos[a] - pos[b]).length();
            if !out[a].iter().any(|&(n, _)| n == b) {
                out[a].push((b, d));
            }
            if !out[b].iter().any(|&(n, _)| n == a) {
                out[b].push((a, d));
            }
        }
    }
    out
}

/// Falloff weights for every UV map of one mesh given the selected map ids and optional seeds from other meshes
/// (Global mode).
pub fn weights_maps_with(m: &Mesh, tp: &UvTopo, selected: &[Index], extra_seeds: &[DVec2]) -> Vec<f32> {
    let n = tp.maps.len();
    let mut w = vec![0.0f32; n];
    for &s in selected {
        if (s as usize) < n {
            w[s as usize] = 1.0;
        }
    }
    if !enabled() {
        return w;
    }
    let radius = uv_radius();
    if radius <= 0.0 {
        return w;
    }
    let mode = falloff_mode();
    let uv = m.corner_attrs().get::<[f32; 2]>(UV);
    let mut seeds: Vec<DVec2> = selected
        .iter()
        .filter(|&&s| (s as usize) < n)
        .map(|&s| map_uv(m, uv, tp, s))
        .collect();
    if mode == "global" {
        seeds.extend_from_slice(extra_seeds);
    }
    if seeds.is_empty() {
        return w;
    }
    let curve: Curve = soft_select::current_curve();
    let pos: Vec<DVec2> = (0..n as Index).map(|i| map_uv(m, uv, tp, i)).collect();
    if mode == "surface" {
        // Along the UV maps' edges: disconnected shells stay at zero.
        let adj = map_neighbours(m, tp, &pos);
        let mut dist = vec![f64::INFINITY; n];
        let mut open = BinaryHeap::new();
        for &s in selected {
            if (s as usize) < n {
                dist[s as usize] = 0.0;
                open.push(std::cmp::Reverse((Dist(0.0), s as usize)));
            }
        }
        while let Some(std::cmp::Reverse((Dist(d), a))) = open.pop() {
            if d > dist[a] {
                continue;
            }
            for &(b, len) in &adj[a] {
                let nd = d + len;
                if nd < dist[b] && nd < radius {
                    dist[b] = nd;
                    open.push(std::cmp::Reverse((Dist(nd), b)));
                }
            }
        }
        for i in 0..n {
            if w[i] < 1.0 && dist[i] < radius {
                w[i] = curve.evaluate(dist[i] / radius) as f32;
            }
        }
        return w;
    }
    let r2 = radius * radius;
    for i in 0..n {
        if w[i] >= 1.0 {
            continue;
        }
        let p = pos[i];
        let best = seeds.iter().fold(r2, |b, s| b.min((p - *s).length_squared()));
        if best < r2 {
            w[i] = curve.evaluate(best.sqrt() / radius) as f32;
        }
    }
    w
}

/// Falloff weights with the current preferences, no seeds from other meshes.
pub fn weights_maps(m: &Mesh, tp: &UvTopo, selected: &[Index]) -> Vec<f32> {
    weights_maps_with(m, tp, selected, &[])
}

/// Apply a UV transform weighted per corner: selected corners (weight 1) move fully, affected neighbours by the
/// falloff curve, and untouched corners (weight 0) stay put. Each corner's weight is looked up by its map.
pub fn corner_weights(tp: &UvTopo, map_weights: &[f32]) -> HashMap<Index, f32> {
    let mut out = HashMap::new();
    for (mp, cs) in tp.maps.iter().enumerate() {
        let w = map_weights.get(mp).copied().unwrap_or(0.0);
        if w > 0.0 {
            for &c in cs {
                out.insert(c, w);
            }
        }
    }
    out
}

/// The map uv value helper used by callers with a borrowed UV layer.
pub fn map_position(tp: &UvTopo, uv: &[[f32; 2]], map: Index) -> Option<DVec2> {
    let &c = tp.maps.get(map as usize)?.first()?;
    uv.get(c as usize).map(|p| DVec2::new(p[0] as f64, p[1] as f64))
}
