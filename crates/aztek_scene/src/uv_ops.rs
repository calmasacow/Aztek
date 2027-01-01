//! UV editing as the reference does it: projections, unfold, layout, cut and sew, moving UVs, normalize and flip. Each edit is a
//! history node (polyPlanarProj1, polyMapCut1, polyTweakUV1...) holding the UVs and seams it changed, or goes straight
//! into the mesh when history is off.
//!
//! UVs live per corner in "uv0". A map (the reference's UV, `pCube1.map[3]`) is the corners around one point that share a UV:
//! joined across edges that are not seams and whose UVs agree. A shell is the faces joined the same way.

use std::any::Any;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use aztek_geo::{Index, Mesh, INVALID};
use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use aztek_uv::chart::{build_charts, mark_seams_from_uvs, write_charts, Chart, ChartOptions, IslandSource};
use aztek_uv::layout::{fit_chart, min_area_rect_angle, orient_chart, transform_chart, OrientMode};
use aztek_uv::project::{project, ProjectAxis, ProjectFrame, ProjectOptions, Projection};
use aztek_uv::unwrap::{unwrap_charts, UnwrapOptions};
use glam::{DVec2, DVec3};
use std::f64::consts::FRAC_PI_2;
use serde_json::{json, Value};

use crate::attr_defs::mesh_attr;
use crate::components::{self, ComponentMode};
use crate::graph::Graph;
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::session::Session;

pub const UV: &str = "uv0";
const SEAM: &str = "seam";
/// Per-corner pin weight: 0 unpinned, 0 to 1 pinned (partial weights paint a gradient).
pub const PIN: &str = "uvPin";


// ---------------------------------------------------------------------------------------------------------------------
// Maps and shells

struct Uf(Vec<u32>);

impl Uf {
    fn new(n: usize) -> Uf {
        Uf((0..n as u32).collect())
    }
    fn find(&mut self, mut a: u32) -> u32 {
        while self.0[a as usize] != a {
            self.0[a as usize] = self.0[self.0[a as usize] as usize];
            a = self.0[a as usize];
        }
        a
    }
    fn join(&mut self, a: u32, b: u32) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b) as usize] = a.min(b);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UvTopo {
    /// Map id per corner (INVALID for dead corners).
    pub corner_map: Vec<Index>,
    /// Corners per map, maps ordered by their first corner.
    pub maps: Vec<Vec<Index>>,
    /// Shell id per face (INVALID for dead faces).
    pub face_shell: Vec<Index>,
    pub shells: Vec<Vec<Index>>,
    /// Per edge: the UVs split here (a seam, a border, or the two sides disagree).
    pub split: Vec<bool>,
}

fn uv_of(uv: &[[f32; 2]], c: Index) -> DVec2 {
    uv.get(c as usize).map_or(DVec2::ZERO, |u| DVec2::new(u[0] as f64, u[1] as f64))
}

fn same(a: DVec2, b: DVec2) -> bool {
    (a - b).length_squared() < 1e-12
}

/// The corner of face(r) at point p, where r lies on an edge through p.
fn corner_at(m: &Mesh, r: Index, p: Index) -> Index {
    if m.corner_point(r) == p {
        r
    } else {
        m.corner_next(r)
    }
}

pub fn topo(m: &Mesh) -> UvTopo {
    let nc = m.corner_capacity() as usize;
    let uv = m.corner_attrs().get::<[f32; 2]>(UV);
    let seam = m.edge_attrs().get::<bool>(SEAM);
    let mut split = vec![true; m.edge_capacity() as usize];
    let mut corners = Uf::new(nc);
    let mut faces = Uf::new(m.face_capacity() as usize);
    for c in 0..nc as Index {
        if !m.corner_valid(c) || !m.face_valid(m.corner_face(c)) {
            continue;
        }
        let r = m.corner_radial(c);
        if r == c || r == INVALID {
            continue;
        }
        // Only edges with exactly two faces join.
        if m.corner_radial(r) != c {
            continue;
        }
        let e = m.corner_edge(c);
        let (p, q) = (m.corner_point(c), m.corner_next_point(c));
        let (cp, cq) = (c, m.corner_next(c));
        let (rp, rq) = (corner_at(m, r, p), corner_at(m, r, q));
        let joined = !seam.get(e as usize).copied().unwrap_or(false)
            && same(uv_of(uv, cp), uv_of(uv, rp))
            && same(uv_of(uv, cq), uv_of(uv, rq));
        split[e as usize] = !joined;
        if joined {
            corners.join(cp, rp);
            corners.join(cq, rq);
            faces.join(m.corner_face(c), m.corner_face(r));
        }
    }
    let mut corner_map = vec![INVALID; nc];
    let mut maps: Vec<Vec<Index>> = Vec::new();
    // Roots are corner ids: a slot per corner rather than a tree, which on a dense mesh was most of the time here.
    let mut root_map = vec![INVALID; nc];
    for c in 0..nc as Index {
        if !m.corner_valid(c) || !m.face_valid(m.corner_face(c)) {
            continue;
        }
        let root = corners.find(c);
        let slot = &mut root_map[root as usize];
        if *slot == INVALID {
            maps.push(Vec::new());
            *slot = (maps.len() - 1) as Index;
        }
        let id = *slot;
        maps[id as usize].push(c);
        corner_map[c as usize] = id;
    }
    let mut face_shell = vec![INVALID; m.face_capacity() as usize];
    let mut shells: Vec<Vec<Index>> = Vec::new();
    let mut root_shell = vec![INVALID; m.face_capacity() as usize];
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let root = faces.find(f);
        let slot = &mut root_shell[root as usize];
        if *slot == INVALID {
            shells.push(Vec::new());
            *slot = (shells.len() - 1) as Index;
        }
        let id = *slot;
        shells[id as usize].push(f);
        face_shell[f as usize] = id;
    }
    UvTopo { corner_map, maps, face_shell, shells, split }
}

/// The shells (as face lists) touching any of the faces.
pub(crate) fn shells_of(t: &UvTopo, faces: &[Index]) -> Vec<Vec<Index>> {
    let mut ids: Vec<Index> = faces.iter().filter_map(|&f| t.face_shell.get(f as usize).copied()).filter(|&s| s != INVALID).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter().map(|s| t.shells[s as usize].clone()).collect()
}

pub(crate) fn all_faces(m: &Mesh) -> Vec<Index> {
    (0..m.face_capacity()).filter(|&f| m.face_valid(f)).collect()
}

fn charts_for(m: &Mesh, faces: &[Index]) -> Vec<Chart> {
    let t = topo(m);
    let opts = ChartOptions { source: IslandSource::Seams, uv_set: UV, extra_seams: &t.split, use_seam_attr: true, pin_attr: "uvPin" };
    build_charts(m, faces, &opts)
}

// ---------------------------------------------------------------------------------------------------------------------
// The edits

/// Marks the edges as UV seams: their two sides become separate UVs.
pub fn cut(m: &mut Mesh, edges: &[Index]) {
    let s = m.edge_attrs_mut().get_or_add::<bool>(SEAM);
    for &e in edges {
        if let Some(x) = s.get_mut(e as usize) {
            *x = true;
        }
    }
}

/// Joins the edges' two sides: each end goes to the average of the two UVs there, and the seam goes.
pub fn sew(m: &mut Mesh, edges: &[Index]) {
    let t = topo(m);
    for &e in edges {
        if !m.edge_valid(e) {
            continue;
        }
        let c = m.edge_corner(e);
        if c == INVALID {
            continue;
        }
        let r = m.corner_radial(c);
        if r == c || m.corner_radial(r) != c {
            continue;
        }
        let uv = m.corner_attrs().get::<[f32; 2]>(UV).to_vec();
        let mut writes: Vec<(Index, DVec2)> = Vec::new();
        for p in [m.corner_point(c), m.corner_next_point(c)] {
            let (a, b) = (corner_at(m, c, p), corner_at(m, r, p));
            let avg = (uv_of(&uv, a) + uv_of(&uv, b)) * 0.5;
            for x in [a, b] {
                let map = t.corner_map[x as usize];
                for &k in &t.maps[map as usize] {
                    writes.push((k, avg));
                }
            }
        }
        let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
        for (k, v) in writes {
            layer[k as usize] = [v.x as f32, v.y as f32];
        }
        if let Some(s) = m.edge_attrs_mut().get_or_add::<bool>(SEAM).get_mut(e as usize) {
            *s = false;
        }
    }
}

/// Moves the shell on one side of the first edge onto the other side (turned and scaled to match), then sews.
pub fn move_and_sew(m: &mut Mesh, edges: &[Index]) {
    let t = topo(m);
    let Some(&e) = edges.iter().find(|&&e| m.edge_valid(e) && t.split[e as usize]) else { return };
    let c = m.edge_corner(e);
    let r = m.corner_radial(c);
    if r == c || r == INVALID {
        return;
    }
    let (sa, sb) = (t.face_shell[m.corner_face(c) as usize], t.face_shell[m.corner_face(r) as usize]);
    let uv = m.corner_attrs().get::<[f32; 2]>(UV).to_vec();
    if sa != sb {
        // The smaller shell moves.
        let (_fixed, moving, fc, mc) =
            if t.shells[sa as usize].len() >= t.shells[sb as usize].len() { (sa, sb, c, r) } else { (sb, sa, r, c) };
        let (p, q) = (m.corner_point(fc), m.corner_next_point(fc));
        let (a0, a1) = (uv_of(&uv, corner_at(m, fc, p)), uv_of(&uv, corner_at(m, fc, q)));
        let (b0, b1) = (uv_of(&uv, corner_at(m, mc, p)), uv_of(&uv, corner_at(m, mc, q)));
        let (da, db) = (a1 - a0, b1 - b0);
        if db.length_squared() > 1e-18 {
            let s = da.length() / db.length();
            let ang = da.y.atan2(da.x) - db.y.atan2(db.x);
            let (cs, sn) = (ang.cos(), ang.sin());
            let corners: Vec<Index> = t.shells[moving as usize].iter().flat_map(|&f| m.face_corners(f)).collect();
            let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
            for k in corners {
                let v = uv_of(layer, k) - b0;
                let v = DVec2::new(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s + a0;
                layer[k as usize] = [v.x as f32, v.y as f32];
            }
        }
    }
    sew(m, edges);
}

/// Projects the faces' UVs through a plane, cylinder or sphere fitted to them (or along an axis), cutting seams.
pub fn project_faces(m: &mut Mesh, faces: &[Index], ty: Projection, axis: ProjectAxis) {
    let opts = ProjectOptions { ty, axis, normalize: true, mark_seams: true, keep_seams: false, ..Default::default() };
    project(m, faces, UV, &opts);
}

/// The UV change that keeps a texture on the surface as points went from `was` to `now`: at each corner of a moved point, the
/// move in the terms of the corner's two edges, then the same in UV. Corners of a point that shared one UV still share
/// one after: each face answers a little differently when the move leaves its plane or the faces are mapped at different
/// scales, and taking each face's own answer cut the UVs apart there. They take the mean of their faces' answers.
pub fn follow_surface(m: &mut Mesh, was: &[glam::DVec3], now: &[glam::DVec3]) {
    let uv: Vec<[f32; 2]> = m.corner_attrs().get::<[f32; 2]>(UV).to_vec();
    if uv.is_empty() {
        return;
    }
    let mut edit = UvEdit::default();
    let n = was.len().min(now.len());
    // Corners by the point and the UV they had: a UV point, as the UV editor shows one.
    let mut shared: BTreeMap<(usize, [u32; 2]), (Vec<Index>, [f64; 2], u32)> = BTreeMap::new();
    for c in 0..m.corner_capacity() {
        if !m.corner_valid(c) {
            continue;
        }
        let p = m.corner_point(c) as usize;
        if p >= n || (now[p] - was[p]).length_squared() < 1e-18 {
            continue;
        }
        let key = (p, [uv[c as usize][0].to_bits(), uv[c as usize][1].to_bits()]);
        shared.entry(key).or_insert_with(|| (Vec::new(), [0.0; 2], 0)).0.push(c);
        let (next, prev) = (m.corner_next(c), m.corner_prev(c));
        let (Some(pn), Some(pp)) = (was.get(m.corner_point(next) as usize), was.get(m.corner_point(prev) as usize)) else { continue };
        let (e1, e2) = (*pn - was[p], *pp - was[p]);
        let d = now[p] - was[p];
        let (a11, a12, a22) = (e1.dot(e1), e1.dot(e2), e2.dot(e2));
        let det = a11 * a22 - a12 * a12;
        if det.abs() < 1e-18 {
            continue;
        }
        let (b1, b2) = (d.dot(e1), d.dot(e2));
        let (s, t) = ((a22 * b1 - a12 * b2) / det, (a11 * b2 - a12 * b1) / det);
        let u = uv[c as usize];
        let (un, up) = (uv[next as usize], uv[prev as usize]);
        let at = [u[0] as f64 + s * (un[0] - u[0]) as f64 + t * (up[0] - u[0]) as f64, u[1] as f64 + s * (un[1] - u[1]) as f64 + t * (up[1] - u[1]) as f64];
        let group = shared.get_mut(&key).unwrap();
        group.1 = [group.1[0] + at[0], group.1[1] + at[1]];
        group.2 += 1;
    }
    for (corners, sum, count) in shared.into_values() {
        if count == 0 {
            continue;
        }
        let at = [(sum[0] / count as f64) as f32, (sum[1] / count as f64) as f32];
        for c in corners {
            edit.uvs.insert(c, at);
        }
    }
    edit.apply(m);
}

/// Flattens the shells of the faces with least distortion, keeping each where it was and its size.
pub fn unfold(m: &mut Mesh, faces: &[Index]) {
    unfold_with(m, faces, &UnfoldOpts::default());
}

/// How an unfold goes: the solver, its iterations, and the UVs held where they are.
#[derive(Clone, Debug)]
pub struct UnfoldOpts {
    pub method: aztek_uv::unwrap::UnwrapMethod,
    /// SLIM iterations: the reference's Unfold iterations times twelve.
    pub iterations: i32,
    /// Face corners whose UVs stay put (pinned UVs, the selection with Pin Selected).
    pub pinned: HashSet<Index>,
    /// The shells' borders stay put.
    pub pin_border: bool,
    /// When set, the UV coordinate to move (0 U, 1 V): the other stays as it was and the moved one keeps its span.
    pub axis: Option<usize>,
}

impl Default for UnfoldOpts {
    fn default() -> Self {
        Self { method: aztek_uv::unwrap::UnwrapMethod::Slim, iterations: 12, pinned: Default::default(), pin_border: false, axis: None }
    }
}

/// Unfolds the shells of the faces with the least stretch. Each shell keeps its place and size, unless two or more of
/// its UVs are pinned: then they hold it.
pub fn unfold_with(m: &mut Mesh, faces: &[Index], o: &UnfoldOpts) {
    let saved_pins = pin_snapshot(m);
    let mut charts = charts_for(m, faces);
    let original: Vec<Vec<DVec2>> = charts.iter().map(|c| c.uv.clone()).collect();
    for ch in charts.iter_mut() {
        for (i, &c) in ch.corners.iter().enumerate() {
            if o.pinned.contains(&c) {
                let v = ch.corner_vertex[i] as usize;
                ch.pinned[v] = true;
            }
        }
        if o.pin_border {
            for l in ch.boundary_loops() {
                for v in l {
                    ch.pinned[v as usize] = true;
                }
            }
        }
    }
    let before: Vec<(DVec2, f64, bool)> = charts.iter().map(|c| (c.uv_centroid(), c.area_uv().abs(), c.pinned.iter().filter(|&&p| p).count() >= 2)).collect();
    let anchored: Vec<bool> = before.iter().map(|&(_, _, held)| held).collect();
    unwrap_charts(&mut charts, &UnwrapOptions { method: o.method, iterations: o.iterations.max(1), use_pins: true });
    for (ch, (c, a, held)) in charts.iter_mut().zip(before) {
        if held {
            continue;
        }
        let area = if a > 1e-12 { a } else { ch.area_3d() };
        fit_chart(ch, c, area);
    }
    if let Some(k) = o.axis {
        let k = k.min(1);
        for (ci, ch) in charts.iter_mut().enumerate() {
            let anchored = anchored[ci];
            let was = &original[ci];
            let mut orig_v = vec![DVec2::ZERO; ch.vertex_count() as usize];
            let mut seen = vec![false; ch.vertex_count() as usize];
            for &v in &ch.corner_vertex {
                let v = v as usize;
                if !seen[v] {
                    orig_v[v] = was[v];
                    seen[v] = true;
                }
            }
            let (mut lo0, mut hi0, mut lo1, mut hi1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            let mut any = false;
            for &v in &ch.corner_vertex {
                let v = v as usize;
                if ch.pinned[v] || !seen[v] {
                    continue;
                }
                let now = ch.uv[v][k];
                lo0 = lo0.min(orig_v[v][k]);
                hi0 = hi0.max(orig_v[v][k]);
                lo1 = lo1.min(now);
                hi1 = hi1.max(now);
                any = true;
            }
            if !any {
                continue;
            }
            // Two or more pins already anchor the chart's scale and placement, so the solved free
            // coordinates are in the pinned frame: keep them on the allowed axis instead of rescaling
            // the free span back to the original one. Without anchors, keep the original free span when
            // both ranges are positive; a zero span (a single free UV) also keeps the solved coordinate
            // instead of collapsing to lo0.
            let (span0, span1) = (hi0 - lo0, hi1 - lo1);
            let rescale = !anchored && span0 > 1e-12 && span1 > 1e-12;
            let sc = if rescale { span0 / span1 } else { 1.0 };
            for v in 0..ch.vertex_count() as usize {
                if ch.pinned[v] || !seen[v] {
                    continue;
                }
                let now = ch.uv[v][k];
                let mut out = orig_v[v];
                out[k] = if rescale { lo0 + (now - lo1) * sc } else { now };
                ch.uv[v] = out;
            }
        }
    }
    write_charts(m, &charts, UV);
    restore_pins(m, &saved_pins);
}

/// The corners of UV ids (map ids) on a mesh.
fn corners_of_maps(tp: &UvTopo, maps: &[Index]) -> HashSet<Index> {
    maps.iter().filter_map(|&u| tp.maps.get(u as usize)).flatten().copied().collect()
}

/// The UV corners of the target's selected components: the corners of its faces and of the faces round its edges, its
/// named UVs, or every corner when the whole mesh is the target.
pub(crate) fn selected_corners(m: &Mesh, t: &Target, tp: &UvTopo) -> HashSet<Index> {
    let mut out = HashSet::new();
    if t.whole {
        for f in all_faces(m) {
            out.extend(m.face_corners(f));
        }
        return out;
    }
    let mut faces = t.faces.clone();
    for &e in &t.edges {
        if m.edge_valid(e) {
            m.for_each_edge_corner(e, |c| faces.push(m.corner_face(c)));
        }
    }
    for f in faces {
        if m.face_valid(f) {
            out.extend(m.face_corners(f));
        }
    }
    out.extend(corners_of_maps(tp, &t.maps));
    out
}

/// The whole UV shells holding the target's selected components, and the corners in them that are not selected.
pub(crate) fn shell_selection(m: &Mesh, t: &Target, tp: &UvTopo) -> (Vec<Index>, HashSet<Index>) {
    let faces: Vec<Index> = shells_of(tp, &target_faces(m, t, tp)).concat();
    let selected = selected_corners(m, t, tp);
    let unselected = faces.iter().flat_map(|&f| m.face_corners(f)).filter(|c| !selected.contains(c)).collect();
    (faces, unselected)
}

fn unfold_method(a: &Args) -> aztek_uv::unwrap::UnwrapMethod {
    use aztek_uv::unwrap::UnwrapMethod as M;
    match a.string("method", "minimumStretch").as_str() {
        "conformal" | "angleBased" => M::Conformal,
        "boundaryFirst" => M::Bff,
        _ => M::Slim,
    }
}

/// Packs the shells of the faces into 0-1: scaled to their 3D size, turned to their smallest rectangle, in rows.
pub fn layout(m: &mut Mesh, faces: &[Index], spacing: f64, rotate: bool) {
    // As it always packed: shells at their 3D sizes, turned to fit, into 0 to 1 with the spacing as a share of the
    // layout and the same again as a margin.
    layout_with(m, faces, &Pack { spacing, margin: spacing, relative: true, rotate, ..Pack::default() });
}

/// How Layout packs, as u3dLayout's flags set it.
#[derive(Clone, Debug)]
pub struct Pack {
    /// Space between shells, in UV units (a share of the layout's size when `relative`).
    pub spacing: f64,
    /// Space between the shells and the region's edges, in UV units.
    pub margin: f64,
    pub relative: bool,
    /// The region in the first tile: (u min, v min), (u max, v max).
    pub region: (DVec2, DVec2),
    /// Tiles across and up, each a UV unit on from the last (UDIMs).
    pub tiles: (u32, u32),
    /// 0 shells shared out over the tiles by area, 1 each shell into the tile its centre is in.
    pub assign: i64,
    /// After packing: 0 no scaling, 1 uniform to fill the region, 2 U and V each to fill it.
    pub scale: i64,
    /// Before packing: 0 off, 1 to their 3D sizes, 2 preserving their UV ratios.
    pub pre_scale: i64,
    pub rotate: bool,
    pub translate: bool,
    /// Legacy (the older row packer) or Unfold3D (the grid-guided search).
    pub legacy: bool,
    /// Packing grid resolution: how finely the packer searches widths and scale.
    pub resolution: i64,
    pub iterations: i64,
    /// Before packing: 0 off, 1 horizontal, 2 vertical, 3/4/5 X/Y/Z to V.
    pub pre_rotate: i64,
    pub rotate_min: f64,
    pub rotate_max: f64,
    pub rotate_step: f64,
    pub stack_similar: bool,
    pub fix_non_manifold: bool,
    /// Pack several selected objects one by one, overlapping, instead of as one set.
    pub separate_objects: bool,
}

impl Default for Pack {
    fn default() -> Self {
        Pack {
            spacing: 0.0039,
            margin: 0.0039,
            relative: false,
            region: (DVec2::ZERO, DVec2::ONE),
            tiles: (1, 1),
            assign: 0,
            scale: 1,
            pre_scale: 1,
            rotate: true,
            translate: true,
            legacy: false,
            resolution: 256,
            iterations: 1,
            pre_rotate: 0,
            rotate_min: 0.0,
            rotate_max: 360.0,
            rotate_step: 90.0,
            stack_similar: false,
            fix_non_manifold: false,
            separate_objects: false,
        }
    }
}

/// Packs a set of charts into a region: rows tried at several widths, the one that fills the region best kept.
fn pack_charts_relative(charts: &mut [&mut aztek_uv::chart::Chart], lo: DVec2, hi: DVec2, p: &Pack) {
    if charts.is_empty() || !p.translate {
        return;
    }
    let avail = ((hi - lo) - DVec2::splat(2.0 * p.margin)).max(DVec2::splat(1e-9));
    let boxes: Vec<(DVec2, DVec2)> = charts.iter().map(|c| (c.uv_min(), c.uv_max())).collect();
    let total: f64 = boxes.iter().map(|(a, b)| (b.x - a.x) * (b.y - a.y)).sum();
    let mut order: Vec<usize> = (0..charts.len()).collect();
    order.sort_by(|&a, &b| (boxes[b].1.y - boxes[b].0.y).total_cmp(&(boxes[a].1.y - boxes[a].0.y)));
    let pack = |width: f64, pad: f64| -> (Vec<DVec2>, f64, f64) {
        let mut at = vec![DVec2::ZERO; boxes.len()];
        let (mut x, mut y, mut row_h, mut used_w) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for &i in &order {
            let size = boxes[i].1 - boxes[i].0;
            if x > 0.0 && x + size.x > width {
                y += row_h + pad;
                x = 0.0;
                row_h = 0.0;
            }
            at[i] = DVec2::new(x, y);
            x += size.x + pad;
            used_w = used_w.max(x - pad);
            row_h = row_h.max(size.y);
        }
        (at, used_w, y + row_h)
    };
    let widest = boxes.iter().map(|(a, b)| b.x - a.x).fold(0.0, f64::max);
    let aspect = avail.x / avail.y;
    let best_for = |pad: f64| -> (f64, f64, f64, Vec<DVec2>) {
        let mut best: Option<(f64, f64, f64, Vec<DVec2>)> = None;
        for k in 0..60 {
            let w = widest.max((total * aspect).sqrt() * (0.5 + k as f64 * 0.04));
            let (at, uw, h) = pack(w, pad);
            // How much the layout must shrink to fit: the larger of its two ratios to the region.
            let fill = (uw / avail.x).max(h / avail.y);
            if best.as_ref().is_none_or(|b| fill < b.0) {
                best = Some((fill, uw, h, at));
            }
        }
        best.unwrap()
    };
    // The spacing is in final units: pack once without it to find the scale, then with it at that scale.
    let (fill0, ..) = best_for(0.0);
    let s0 = if p.scale == 0 { 1.0 } else { 1.0 / fill0.max(1e-12) };
    let pad = if p.relative { p.spacing * total.sqrt() } else { p.spacing / s0 };
    let mut best = best_for(pad);
    // Narrow shells can fit side by side even when their padding alone exceeds
    // every area-based trial width. Try the full width at the initial scale too.
    if !p.relative && pad > 0.0 {
        let (at, uw, h) = pack(avail.x / s0, pad);
        let fill = (uw / avail.x).max(h / avail.y);
        if fill < best.0 {
            best = (fill, uw, h, at);
        }
    }
    let (fill, uw, h, at) = best;
    let (sx, sy) = match p.scale {
        0 => (1.0, 1.0),
        2 => (avail.x / uw.max(1e-12), avail.y / h.max(1e-12)),
        _ => (1.0 / fill.max(1e-12), 1.0 / fill.max(1e-12)),
    };
    // The trial padding chooses row breaks. For absolute spacing, reserve the gaps in
    // final UV units before fitting the shells. Each row can have a different width.
    let mut scale = DVec2::new(sx, sy);
    let mut offsets = at;
    if !p.relative && p.scale != 0 && p.spacing > 0.0 {
        let mut gaps = vec![DVec2::ZERO; boxes.len()];
        let mut count = DVec2::ZERO;
        let mut fit = DVec2::splat(f64::INFINITY);
        for &i in &order {
            if offsets[i].x == 0.0 && count.x > 0.0 {
                count.x = 0.0;
                count.y += 1.0;
            }
            gaps[i] = count;
            let extent = offsets[i] - count * pad + (boxes[i].1 - boxes[i].0);
            fit = fit.min((avail - count * p.spacing) / extent.max(DVec2::splat(1e-12)));
            count.x += 1.0;
        }
        // If the gaps alone exceed the region, keep the scaled padding that fits.
        if fit.min_element() > 0.0 {
            scale = if p.scale == 2 { fit } else { DVec2::splat(fit.min_element()) };
            for (offset, count) in offsets.iter_mut().zip(gaps) {
                *offset += count * (DVec2::splat(p.spacing) / scale - DVec2::splat(pad));
            }
        }
    }
    let origin = lo + DVec2::splat(p.margin);
    for (i, ch) in charts.iter_mut().enumerate() {
        let off = offsets[i] - boxes[i].0;
        for q in ch.uv.iter_mut() {
            *q = origin + (*q + off) * scale;
        }
    }
}

/// Layout with relative spacing: shells pre-scaled and turned, shared out over the tiles, packed into each tile's
/// region. Used by the projection commands and the older layout helper.
fn layout_with_relative(m: &mut Mesh, faces: &[Index], p: &Pack) {
    let saved_pins = pin_snapshot(m);
    let mut charts = charts_for(m, faces);
    if charts.is_empty() {
        return;
    }
    let centres: Vec<DVec2> = charts.iter().map(|c| (c.uv_min() + c.uv_max()) * 0.5).collect();
    for ch in charts.iter_mut() {
        if p.pre_scale == 1 {
            let c = ch.uv_centroid();
            let a3 = ch.area_3d();
            fit_chart(ch, c, a3);
        }
        if p.rotate {
            orient_chart(ch, OrientMode::BoundingBox);
        }
    }
    let (tu, tv) = (p.tiles.0.max(1) as usize, p.tiles.1.max(1) as usize);
    let n_tiles = tu * tv;
    let mut tile_of = vec![0usize; charts.len()];
    if n_tiles > 1 {
        if p.assign == 1 {
            for (i, c) in centres.iter().enumerate() {
                let iu = ((c.x - p.region.0.x.floor()).floor().max(0.0) as usize).min(tu - 1);
                let iv = ((c.y - p.region.0.y.floor()).floor().max(0.0) as usize).min(tv - 1);
                tile_of[i] = iv * tu + iu;
            }
        } else {
            let areas: Vec<f64> = charts.iter().map(|c| (c.uv_max() - c.uv_min()).x * (c.uv_max() - c.uv_min()).y).collect();
            let mut order: Vec<usize> = (0..charts.len()).collect();
            order.sort_by(|&a, &b| areas[b].total_cmp(&areas[a]));
            let mut load = vec![0.0f64; n_tiles];
            for i in order {
                let t = (0..n_tiles).min_by(|&a, &b| load[a].total_cmp(&load[b])).unwrap_or(0);
                tile_of[i] = t;
                load[t] += areas[i];
            }
        }
    }
    for t in 0..n_tiles {
        let off = DVec2::new((t % tu) as f64, (t / tu) as f64);
        let mut group: Vec<&mut aztek_uv::chart::Chart> = charts.iter_mut().enumerate().filter(|(i, _)| tile_of[*i] == t).map(|(_, c)| c).collect();
        pack_charts_relative(&mut group, p.region.0 + off, p.region.1 + off, p);
    }
    write_charts(m, &charts, UV);
    restore_pins(m, &saved_pins);
}


// ---------------------------------------------------------------------------------------------------------------------
// Unit layout: pre-transform, stacking, tiles and a shelf packer with rotation steps

#[derive(Clone, Copy, Debug)]
struct Orient {
    angle: f64,
    min: DVec2,
    width: f64,
    height: f64,
}

#[derive(Clone, Debug)]
struct Piece {
    /// Chart indices sharing this shell's transform: the representative first, then stacked duplicates.
    charts: Vec<usize>,
    pivot: DVec2,
    orients: Vec<Orient>,
}

#[derive(Clone, Debug)]
struct Arrangement {
    pos: Vec<DVec2>,
    size: Vec<DVec2>,
    orient: Vec<usize>,
    col: Vec<usize>,
    row: Vec<usize>,
}

fn rot2(v: DVec2, angle: f64) -> DVec2 {
    let (c, s) = (angle.cos(), angle.sin());
    DVec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// Align a chart's world X, Y or Z direction to +V in UV space before packing.
fn align_chart_axis_to_v(ch: &mut aztek_uv::chart::Chart, axis: usize) {
    let want = match axis {
        0 => DVec3::X,
        1 => DVec3::Y,
        _ => DVec3::Z,
    };
    let mut sum = DVec2::ZERO;
    for t in &ch.tris {
        let (p0, p1, p2) = (ch.pos[t[0] as usize], ch.pos[t[1] as usize], ch.pos[t[2] as usize]);
        let (e1, e2) = (p1 - p0, p2 - p0);
        let (a11, a12, a22) = (e1.dot(e1), e1.dot(e2), e2.dot(e2));
        let det = a11 * a22 - a12 * a12;
        if det.abs() < 1e-18 {
            continue;
        }
        let (b1, b2) = (want.dot(e1), want.dot(e2));
        let ca = (a22 * b1 - a12 * b2) / det;
        let cb = (a11 * b2 - a12 * b1) / det;
        let (u0, u1, u2) = (ch.uv[t[0] as usize], ch.uv[t[1] as usize], ch.uv[t[2] as usize]);
        let mapped = (u1 - u0) * ca + (u2 - u0) * cb;
        let area = 0.5 * (p1 - p0).cross(p2 - p0).length();
        sum += mapped * area;
    }
    if sum.length_squared() < 1e-20 {
        return;
    }
    let angle = FRAC_PI_2 - sum.y.atan2(sum.x);
    let c = ch.uv_centroid();
    transform_chart(ch, c, angle, DVec2::ONE, DVec2::ZERO);
}

fn pre_transform_absolute(charts: &mut [aztek_uv::chart::Chart], p: &Pack) {
    for ch in charts.iter_mut() {
        if p.pre_scale == 1 {
            let c = ch.uv_centroid();
            let a3 = ch.area_3d();
            if a3 > 0.0 {
                fit_chart(ch, c, a3);
            }
        }
        match p.pre_rotate {
            1 => orient_chart(ch, OrientMode::BoundingBox),
            2 => {
                let c = ch.uv_centroid();
                let (a, _) = min_area_rect_angle(&ch.uv);
                transform_chart(ch, c, a + FRAC_PI_2, DVec2::ONE, DVec2::ZERO);
            }
            3..=5 => align_chart_axis_to_v(ch, (p.pre_rotate - 3) as usize),
            _ => {}
        }
    }
}

fn rotation_angles_degrees(p: &Pack) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    if p.rotate && p.rotate_step > 0.0 {
        let lo = p.rotate_min.min(p.rotate_max);
        let hi = p.rotate_min.max(p.rotate_max);
        let mut d = lo;
        let mut guard = 0;
        while d <= hi + 1e-9 && guard < 720 {
            let n = d.rem_euclid(360.0);
            if !out.iter().any(|&x| (x - n).abs() < 1e-6 || ((x - n).abs() - 360.0).abs() < 1e-6) {
                out.push(n);
            }
            d += p.rotate_step;
            guard += 1;
        }
    }
    if out.is_empty() {
        out.push(0.0);
    }
    out
}

fn chart_signature(ch: &aztek_uv::chart::Chart) -> Option<Vec<i64>> {
    let area = ch.area_uv().abs();
    if area <= 1e-12 || ch.tris.is_empty() {
        return None;
    }
    let inv = 1.0 / area.sqrt();
    let rounded = |l: &mut [f64; 3]| -> [i64; 3] {
        l.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        [(l[0] * 1000.0).round() as i64, (l[1] * 1000.0).round() as i64, (l[2] * 1000.0).round() as i64]
    };
    let mut tris: Vec<[i64; 6]> = Vec::with_capacity(ch.tris.len());
    for t in &ch.tris {
        let (i0, i1, i2) = (t[0] as usize, t[1] as usize, t[2] as usize);
        let (p0, p1, p2) = (ch.pos[i0], ch.pos[i1], ch.pos[i2]);
        let mut world = [(p1 - p0).length() * inv, (p2 - p1).length() * inv, (p0 - p2).length() * inv];
        let (u0, u1, u2) = (ch.uv[i0], ch.uv[i1], ch.uv[i2]);
        let mut uv = [(u1 - u0).length() * inv, (u2 - u1).length() * inv, (u0 - u2).length() * inv];
        let w = rounded(&mut world);
        let u = rounded(&mut uv);
        tris.push([w[0], w[1], w[2], u[0], u[1], u[2]]);
    }
    tris.sort_unstable();
    let mut sig = Vec::with_capacity(tris.len() * 6 + 2);
    sig.push(ch.tris.len() as i64);
    sig.push(ch.boundary_loops().len() as i64);
    for t in tris {
        sig.extend_from_slice(&t);
    }
    Some(sig)
}

fn normalized_uv_points(ch: &aztek_uv::chart::Chart) -> Vec<DVec2> {
    let area = ch.area_uv().abs();
    if area <= 1e-12 {
        return Vec::new();
    }
    let center = ch.uv_centroid();
    let inv = 1.0 / area.sqrt();
    ch.uv.iter().map(|p| (*p - center) * inv).collect()
}

fn aligned_uv_shapes_match(rep: &aztek_uv::chart::Chart, dup: &aztek_uv::chart::Chart) -> bool {
    const TOL: f64 = 1e-3;
    let a = normalized_uv_points(rep);
    let b = normalized_uv_points(dup);
    if a.is_empty() || a.len() != b.len() {
        return false;
    }
    let cell = |p: DVec2| ((p.x / TOL).floor() as i64, (p.y / TOL).floor() as i64);
    let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in b.iter().enumerate() {
        buckets.entry(cell(*p)).or_default().push(i);
    }
    let mut used = vec![false; b.len()];
    for p in &a {
        let (cx, cy) = cell(*p);
        let mut found = None;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(indices) = buckets.get(&(cx + dx, cy + dy)) else { continue };
                for &i in indices {
                    if !used[i] && (*p - b[i]).length() <= TOL {
                        found = Some(i);
                        break 'search;
                    }
                }
            }
        }
        let Some(i) = found else { return false };
        used[i] = true;
    }
    true
}

fn align_similar_chart(dup: &mut aztek_uv::chart::Chart, rep: &aztek_uv::chart::Chart) {
    let dup_area = dup.area_uv().abs();
    let rep_area = rep.area_uv().abs();
    if dup_area <= 1e-12 || rep_area <= 1e-12 || dup.uv.is_empty() {
        return;
    }
    let dup_c = dup.uv_centroid();
    let rep_c = rep.uv_centroid();
    let (dup_a, _) = min_area_rect_angle(&dup.uv);
    let (rep_a, _) = min_area_rect_angle(&rep.uv);
    let delta = dup_a - rep_a;
    let scale = (rep_area / dup_area).sqrt();
    for p in dup.uv.iter_mut() {
        *p = rep_c + rot2(*p - dup_c, delta) * scale;
    }
}

fn make_orients(ch: &aztek_uv::chart::Chart, pivot: DVec2, p: &Pack) -> Vec<Orient> {
    let angles = if p.rotate { rotation_angles_degrees(p) } else { vec![0.0] };
    let mut out = Vec::new();
    for deg in angles {
        let angle = deg.to_radians();
        let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
        for &u in &ch.uv {
            let r = rot2(u - pivot, angle);
            lo = lo.min(r);
            hi = hi.max(r);
        }
        if lo.x > hi.x {
            lo = DVec2::ZERO;
            hi = DVec2::splat(1e-9);
        }
        out.push(Orient { angle, min: lo, width: (hi.x - lo.x).max(1e-9), height: (hi.y - lo.y).max(1e-9) });
    }
    out
}

fn build_pieces(charts: &mut [aztek_uv::chart::Chart], p: &Pack) -> Vec<Piece> {
    let n = charts.len();
    let sigs: Vec<Option<Vec<i64>>> = if p.stack_similar { charts.iter().map(chart_signature).collect() } else { no_signatures(n) };
    let areas: Vec<f64> = charts.iter().map(|c| c.area_uv().abs()).collect();
    let mut taken = vec![false; n];
    let mut pieces = Vec::new();
    for i in 0..n {
        if taken[i] || charts[i].uv.is_empty() {
            continue;
        }
        taken[i] = true;
        let mut members = vec![i];
        if p.stack_similar {
            let rep = charts[i].clone();
            let sig = &sigs[i];
            let rep_area = areas[i];
            for j in (i + 1)..n {
                if taken[j] || charts[j].uv.is_empty() || sig.is_none() || sigs[j] != *sig {
                    continue;
                }
                let a = areas[j];
                if rep_area <= 1e-12 || a <= 1e-12 || (a - rep_area).abs() > rep_area * 0.01 {
                    continue;
                }
                let mut aligned = charts[j].clone();
                align_similar_chart(&mut aligned, &rep);
                if !aligned_uv_shapes_match(&rep, &aligned) {
                    continue;
                }
                charts[j] = aligned;
                taken[j] = true;
                members.push(j);
            }
        }
        let pivot = charts[i].uv_centroid();
        let orients = make_orients(&charts[i], pivot, p);
        pieces.push(Piece { charts: members, pivot, orients });
    }
    pieces
}

fn no_signatures(n: usize) -> Vec<Option<Vec<i64>>> {
    (0..n).map(|_| None).collect()
}

fn shelf_pack_active(pieces: &[Piece], active: &[usize], order: &[usize], width: f64, rot_strategy: usize) -> Arrangement {
    let n = active.len();
    let mut arr = Arrangement {
        pos: vec![DVec2::ZERO; n],
        size: vec![DVec2::ZERO; n],
        orient: vec![0; n],
        col: vec![0; n],
        row: vec![0; n],
    };
    let (mut x, mut y, mut row_h) = (0.0f64, 0.0f64, 0.0f64);
    let (mut col, mut row) = (0usize, 0usize);
    for &li in order {
        let piece = &pieces[active[li]];
        let remaining = (width - x).max(0.0);
        let mut fits: Vec<usize> = Vec::new();
        if x > 0.0 {
            for (oi, o) in piece.orients.iter().enumerate() {
                if o.width <= remaining + 1e-9 {
                    fits.push(oi);
                }
            }
        }
        let new_row = x > 0.0 && fits.is_empty();
        if new_row {
            y += row_h;
            x = 0.0;
            row_h = 0.0;
            col = 0;
            row += 1;
        }
        let candidate: Vec<usize> = if x == 0.0 || fits.is_empty() { (0..piece.orients.len()).collect() } else { fits };
        let mut best_oi = candidate[0];
        let mut best_key = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for &oi in &candidate {
            let o = piece.orients[oi];
            let key = match rot_strategy % 4 {
                0 => (o.height, o.width, oi as f64),
                1 => (o.width, o.height, oi as f64),
                2 => ((o.width - remaining).abs(), o.height, oi as f64),
                _ => (-o.width, o.height, oi as f64),
            };
            if key < best_key {
                best_key = key;
                best_oi = oi;
            }
        }
        let o = piece.orients[best_oi];
        if x > 0.0 && x + o.width > width + 1e-9 {
            y += row_h;
            x = 0.0;
            row_h = 0.0;
            col = 0;
            row += 1;
        }
        arr.pos[li] = DVec2::new(x, y);
        arr.size[li] = DVec2::new(o.width, o.height);
        arr.orient[li] = best_oi;
        arr.col[li] = col;
        arr.row[li] = row;
        x += o.width;
        col += 1;
        row_h = row_h.max(o.height);
    }
    arr
}

fn evaluate_arrangement(arr: &Arrangement, avail: DVec2, p: &Pack) -> Option<(DVec2, f64, f64)> {
    let n = arr.pos.len();
    if n == 0 {
        return Some((DVec2::ONE, 1.0, p.spacing.max(0.0)));
    }
    let max_col = arr.col.iter().copied().max().unwrap_or(0) as f64;
    let max_row = arr.row.iter().copied().max().unwrap_or(0) as f64;
    let mut s = p.spacing.max(0.0);
    if (max_col > 0.0 && avail.x <= max_col * s + 1e-12) || (max_row > 0.0 && avail.y <= max_row * s + 1e-12) {
        let cap_x = if max_col > 0.0 { avail.x / (max_col + 1.0) } else { f64::INFINITY };
        let cap_y = if max_row > 0.0 { avail.y / (max_row + 1.0) } else { f64::INFINITY };
        s = (cap_x.min(cap_y) * 0.5).max(0.0).min(s);
    }
    let (mut fx, mut fy) = (f64::INFINITY, f64::INFINITY);
    let mut extent_x = 0.0f64;
    let mut extent_y = 0.0f64;
    for i in 0..n {
        let col = arr.col[i] as f64;
        let row = arr.row[i] as f64;
        let ex = arr.pos[i].x + arr.size[i].x;
        let ey = arr.pos[i].y + arr.size[i].y;
        extent_x = extent_x.max(ex + col * s);
        extent_y = extent_y.max(ey + row * s);
        if p.scale != 0 {
            let rem_x = avail.x - col * s;
            let rem_y = avail.y - row * s;
            if ex > 1e-12 {
                if rem_x <= 1e-12 {
                    return None;
                }
                fx = fx.min(rem_x / ex);
            }
            if ey > 1e-12 {
                if rem_y <= 1e-12 {
                    return None;
                }
                fy = fy.min(rem_y / ey);
            }
        }
    }
    if p.scale == 0 {
        let fill = (extent_x / avail.x.max(1e-12)).max(extent_y / avail.y.max(1e-12));
        return Some((DVec2::ONE, -fill, s));
    }
    let fx = if fx.is_finite() && fx > 0.0 { fx } else { 1e-9 };
    let fy = if fy.is_finite() && fy > 0.0 { fy } else { 1e-9 };
    let (scale, score) = match p.scale {
        2 => (DVec2::new(fx, fy), fx.min(fy)),
        _ => {
            let u = fx.min(fy);
            (DVec2::splat(u), u)
        }
    };
    Some((scale, score, s))
}

fn trial_widths(pieces: &[Piece], active: &[usize], avail: DVec2, p: &Pack) -> Vec<f64> {
    let total: f64 = active
        .iter()
        .map(|&i| {
            let o = pieces[i].orients[0];
            o.width * o.height
        })
        .sum();
    let widest = active
        .iter()
        .flat_map(|&i| pieces[i].orients.iter().map(|o| o.width))
        .fold(0.0f64, f64::max);
    let aspect = (avail.x / avail.y.max(1e-12)).max(1e-9);
    let base = widest.max((total * aspect).sqrt());
    let trials = if p.legacy {
        60usize
    } else {
        ((p.resolution.clamp(1, 8192) as usize + 3) / 4).clamp(16, 512)
    };
    let mut out = Vec::with_capacity(trials);
    for k in 0..trials {
        let f = if trials <= 1 {
            1.0
        } else {
            0.25 + (3.0 - 0.25) * k as f64 / (trials - 1) as f64
        };
        out.push(base * f);
    }
    out
}

fn sort_order(pieces: &[Piece], active: &[usize], kind: usize) -> Vec<usize> {
    let n = active.len();
    let metric = |li: usize| -> f64 {
        let p = &pieces[active[li]];
        match kind % 4 {
            0 => p.orients.iter().map(|o| o.width.max(o.height)).fold(0.0, f64::max),
            1 => p.orients[0].height,
            2 => p.orients[0].width * p.orients[0].height,
            _ => p.orients[0].width,
        }
    };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| metric(b).total_cmp(&metric(a)).then(a.cmp(&b)));
    order
}

/// Packs one tile's pieces into `lo..hi`, returning each piece's orientation, distance scale and final bbox minimum.
fn pack_tile(pieces: &[Piece], active: &[usize], lo: DVec2, hi: DVec2, p: &Pack) -> Vec<(usize, usize, DVec2, DVec2)> {
    if active.is_empty() {
        return Vec::new();
    }
    let avail = ((hi - lo) - DVec2::splat(2.0 * p.margin)).max(DVec2::splat(1e-9));
    let widths = trial_widths(pieces, active, avail, p);
    let iters = if p.legacy { 1usize } else { p.iterations.clamp(1, 64) as usize };
    let mut best: Option<(f64, Arrangement, DVec2, f64)> = None;
    for it in 0..iters {
        let kind = if p.legacy { 1 } else { it % 4 };
        let rot_strategy = if p.legacy { 0 } else { it % 4 };
        let mut order = sort_order(pieces, active, kind);
        // After the four sort criteria, try a different starting shell for each order.
        let start = it / 4;
        if start >= order.len() {
            break;
        }
        order.rotate_left(start);
        for &w in &widths {
            let arr = shelf_pack_active(pieces, active, &order, w, rot_strategy);
            if let Some((scale, score, s)) = evaluate_arrangement(&arr, avail, p) {
                // A larger scale earned by cutting the requested gap is only a fallback.
                if best.as_ref().is_none_or(|(best_score, _, _, gap)| {
                    if p.scale != 0 && (s >= p.spacing) != (*gap >= p.spacing) {
                        s >= p.spacing
                    } else {
                        score > *best_score + 1e-12
                    }
                }) {
                    best = Some((score, arr, scale, s));
                }
            }
        }
    }
    let Some((_, arr, scale, s)) = best else {
        return Vec::new();
    };
    let origin = lo + DVec2::splat(p.margin);
    let mut out = Vec::with_capacity(active.len());
    for li in 0..active.len() {
        let gi = active[li];
        let piece = &pieces[gi];
        let oi = arr.orient[li].min(piece.orients.len().saturating_sub(1));
        let target = origin
            + DVec2::new(
                arr.pos[li].x * scale.x + arr.col[li] as f64 * s,
                arr.pos[li].y * scale.y + arr.row[li] as f64 * s,
            );
        out.push((gi, oi, target, scale));
    }
    out
}

fn apply_piece_transform(
    charts: &mut [aztek_uv::chart::Chart],
    piece: &Piece,
    orient: Orient,
    target_min: DVec2,
    scale: DVec2,
) {
    for &ci in &piece.charts {
        for p in charts[ci].uv.iter_mut() {
            let rel = rot2(*p - piece.pivot, orient.angle) - orient.min;
            *p = target_min + DVec2::new(rel.x * scale.x, rel.y * scale.y);
        }
    }
}

fn pack_charts_absolute(charts: &mut [aztek_uv::chart::Chart], p: &Pack) {
    if charts.is_empty() {
        return;
    }
    pre_transform_absolute(charts, p);
    if !p.translate {
        return;
    }
    let pieces = build_pieces(charts, p);
    if pieces.is_empty() {
        return;
    }
    let centres: Vec<DVec2> = pieces
        .iter()
        .map(|pc| {
            let ch = &charts[pc.charts[0]];
            (ch.uv_min() + ch.uv_max()) * 0.5
        })
        .collect();
    let areas: Vec<f64> = pieces
        .iter()
        .map(|pc| {
            let c = &charts[pc.charts[0]];
            let d = c.uv_max() - c.uv_min();
            d.x * d.y
        })
        .collect();
    let (tu, tv) = (p.tiles.0.max(1) as usize, p.tiles.1.max(1) as usize);
    let n_tiles = tu * tv;
    let mut tile_of = vec![0usize; pieces.len()];
    if n_tiles > 1 {
        if p.assign == 1 {
            for (i, c) in centres.iter().enumerate() {
                let iu = ((c.x - p.region.0.x.floor()).floor().max(0.0) as usize).min(tu - 1);
                let iv = ((c.y - p.region.0.y.floor()).floor().max(0.0) as usize).min(tv - 1);
                tile_of[i] = iv * tu + iu;
            }
        } else {
            let mut order: Vec<usize> = (0..pieces.len()).collect();
            order.sort_by(|&a, &b| areas[b].total_cmp(&areas[a]));
            let mut load = vec![0.0f64; n_tiles];
            for i in order {
                let t = (0..n_tiles).min_by(|&a, &b| load[a].total_cmp(&load[b])).unwrap_or(0);
                tile_of[i] = t;
                load[t] += areas[i];
            }
        }
    }
    for t in 0..n_tiles {
        let active: Vec<usize> = (0..pieces.len()).filter(|&i| tile_of[i] == t).collect();
        if active.is_empty() {
            continue;
        }
        let off = DVec2::new((t % tu) as f64, (t / tu) as f64);
        let placements = pack_tile(&pieces, &active, p.region.0 + off, p.region.1 + off, p);
        for (gi, oi, target, scale) in placements {
            let pc = &pieces[gi];
            let orient = pc.orients[oi];
            apply_piece_transform(charts, pc, orient, target, scale);
        }
    }
}

/// Layout with u3dLayout's settings: shells pre-scaled and turned, shared out over the tiles, packed into each tile's
/// region.
pub fn layout_with(m: &mut Mesh, faces: &[Index], p: &Pack) {
    if p.relative {
        layout_with_relative(m, faces, p);
        return;
    }
    let saved_pins = pin_snapshot(m);
    let mut charts = charts_for(m, faces);
    if charts.is_empty() {
        return;
    }
    pack_charts_absolute(&mut charts, p);
    write_charts(m, &charts, UV);
    restore_pins(m, &saved_pins);
}

fn mesh_has_non_manifold(m: &Mesh) -> bool {
    !crate::mesh_edit::ref_poly::mesh_cmds::non_manifold_edges(m).is_empty()
        || !crate::mesh_edit::ref_poly::mesh_cmds::non_manifold_points(m).is_empty()
}

/// u3dLayout on one or several objects: Pack Together collects every selected object's shells into one packing set,
/// Pack Separately packs each object's shells on its own into the same region (so separate objects overlap).
fn u3d_layout_run(s: &mut Session, a: &Args, p: &Pack) -> CmdResult<Value> {
    if p.fix_non_manifold {
        let names = target_object_names(s, a, "u3dLayout")?;
        if !names.is_empty() {
            let _ = s.run("polyCleanup", json!({"args": names, "nonManifold": true}));
        }
    }
    let targets_map = targets(s, a, "u3dLayout")?;
    if !p.legacy && !p.fix_non_manifold {
        s.graph.evaluate();
        let meshes: Vec<NodeId> = targets_map.keys().copied().collect();
        for mesh in meshes {
            let bad = match crate::modifiers::cage(&mut s.graph, mesh) {
                Some(cage) => mesh_has_non_manifold(&cage),
                None => false,
            };
            if bad {
                log::warn!(
                    "u3dLayout: {} has non-manifold geometry; turn on Fix non-manifold geometry to clean it first",
                    s.graph.path(mesh)
                );
                return Ok(json!([]));
            }
        }
    }
    struct Entry {
        mesh: NodeId,
        charts: Vec<Chart>,
    }
    let mut entries = Vec::new();
    {
        let g = &mut s.graph;
        g.evaluate();
        for (&mesh, t) in &targets_map {
            let Some(cage) = crate::modifiers::cage(g, mesh) else { fail!("u3dLayout: {} is not a mesh", g.path(mesh)) };
            let tp = topo(&cage);
            let faces = target_faces(&cage, t, &tp);
            let shells: Vec<Index> = shells_of(&tp, &faces).concat();
            let charts = charts_for(&cage, &shells);
            entries.push(Entry { mesh, charts });
        }
    }
    let g = &mut s.graph;
    g.open_chunk("Layout");
    let mut made: Vec<Value> = Vec::new();
    let result = (|| -> CmdResult<()> {
        let chart_sets: Vec<Vec<Chart>> = if p.separate_objects {
            let mut sets = Vec::with_capacity(entries.len());
            for e in entries.iter_mut() {
                let mut charts = std::mem::take(&mut e.charts);
                pack_charts_absolute(&mut charts, p);
                sets.push(charts);
            }
            sets
        } else {
            let counts: Vec<usize> = entries.iter().map(|e| e.charts.len()).collect();
            let mut combined: Vec<Chart> = Vec::new();
            for e in entries.iter_mut() {
                combined.append(&mut e.charts);
            }
            pack_charts_absolute(&mut combined, p);
            let mut it = combined.into_iter();
            let mut sets = Vec::with_capacity(counts.len());
            for count in counts {
                sets.push(it.by_ref().take(count).collect());
            }
            sets
        };
        for (entry, charts) in entries.iter().zip(chart_sets.iter()) {
            let r = edit_mesh(g, entry.mesh, "polyLayoutUV", |m| write_charts(m, charts, UV))?;
            if let Some(h) = r {
                made.push(json!(g.path(h)));
            }
        }
        Ok(())
    })();
    g.close_chunk();
    result?;
    Ok(Value::Array(made))
}

/// The corners of the faces, or of the maps.
pub(crate) fn corners_of(m: &Mesh, t: &UvTopo, faces: &[Index], maps: &[Index]) -> Vec<Index> {
    let mut out: Vec<Index> = faces.iter().filter(|&&f| m.face_valid(f)).flat_map(|&f| m.face_corners(f)).collect();
    for &mp in maps {
        if let Some(cs) = t.maps.get(mp as usize) {
            out.extend(cs.iter().copied());
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

pub(crate) fn bounds(uv: &[[f32; 2]], corners: &[Index]) -> (DVec2, DVec2) {
    let mut lo = DVec2::splat(f64::MAX);
    let mut hi = DVec2::splat(f64::MIN);
    for &c in corners {
        let v = uv_of(uv, c);
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi)
}

/// Moves, scales and turns UVs about a pivot: v' = pivot + rotate((v - pivot) * scale) + offset.
pub fn transform(m: &mut Mesh, corners: &[Index], offset: DVec2, scale: DVec2, degrees: f64, pivot: DVec2) {
    transform_weighted(m, corners, None, offset, scale, degrees, pivot);
}

/// The same, with per-corner soft-selection weights: a corner moves from where it is toward its transformed place by
/// its weight, so a weight of 1 is an ordinary edit and 0 leaves it alone.
pub fn transform_weighted(
    m: &mut Mesh,
    corners: &[Index],
    weights: Option<&std::collections::HashMap<Index, f32>>,
    offset: DVec2,
    scale: DVec2,
    degrees: f64,
    pivot: DVec2,
) {
    let (c, s) = (degrees.to_radians().cos(), degrees.to_radians().sin());
    let pinned: Vec<bool> = {
        let pins = m.corner_attrs().get::<f32>(PIN);
        corners.iter().map(|&k| pins.get(k as usize).copied().unwrap_or(0.0) > 0.0).collect()
    };
    let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
    for (i, &k) in corners.iter().enumerate() {
        if pinned[i] {
            continue;
        }
        let from = uv_of(layer, k);
        let v = (from - pivot) * scale;
        let v = pivot + DVec2::new(v.x * c - v.y * s, v.x * s + v.y * c) + offset;
        let w = weights.and_then(|w| w.get(&k).copied()).unwrap_or(1.0).clamp(0.0, 1.0) as f64;
        let out = if w >= 1.0 {
            v
        } else if w <= 0.0 {
            from
        } else {
            from + (v - from) * w
        };
        layer[k as usize] = [out.x as f32, out.y as f32];
    }
}

/// The selected UVs of every target mesh, as global-falloff seeds. Collected before any mesh is mutated so each
/// target measures from all the selections, including coincident UVs on other meshes.
pub(crate) fn global_soft_seeds(g: &mut Graph, targets: &BTreeMap<NodeId, Target>) -> Vec<DVec2> {
    if !crate::uv_soft::enabled() || crate::soft_select::falloff_name() != "global" {
        return Vec::new();
    }
    let mut seeds = Vec::new();
    for (&mesh, t) in targets {
        let Some(m) = crate::modifiers::cage(g, mesh) else { continue };
        let tp = topo(&m);
        let uv = m.corner_attrs().get::<[f32; 2]>(UV);
        let faces = if t.whole { all_faces(&m) } else { t.faces.clone() };
        let corners = corners_of(&m, &tp, &faces, &t.maps);
        let mut maps: Vec<Index> = corners
            .iter()
            .filter_map(|&c| {
                let mp = tp.corner_map.get(c as usize).copied().unwrap_or(INVALID);
                (mp != INVALID).then_some(mp)
            })
            .collect();
        maps.sort_unstable();
        maps.dedup();
        for mp in maps {
            if let Some(p) = crate::uv_soft::map_position(&tp, uv, mp) {
                seeds.push(p);
            }
        }
    }
    seeds
}

/// The corners a soft-selected UV edit should move and their weights: the selected corners and the nearby UVs the
/// falloff curve reaches, looked up per corner by map.
pub(crate) fn soft_corner_weights(
    m: &Mesh,
    tp: &UvTopo,
    corners: &[Index],
    extra_seeds: &[DVec2],
) -> (Vec<Index>, std::collections::HashMap<Index, f32>) {
    let mut selected_maps: Vec<Index> = corners
        .iter()
        .filter_map(|&c| {
            let mp = tp.corner_map.get(c as usize).copied().unwrap_or(INVALID);
            (mp != INVALID && (mp as usize) < tp.maps.len()).then_some(mp)
        })
        .collect();
    selected_maps.sort_unstable();
    selected_maps.dedup();
    let weights = crate::uv_soft::weights_maps_with(m, tp, &selected_maps, extra_seeds);
    let corner_w = crate::uv_soft::corner_weights(tp, &weights);
    let mut affected = corners.to_vec();
    affected.extend(corner_w.keys().copied());
    affected.sort_unstable();
    affected.dedup();
    (affected, corner_w)
}

pub fn set_uv(m: &mut Mesh, corners: &[Index], u: Option<f64>, v: Option<f64>) {
    set_uv_weighted(m, corners, None, u, v);
}

/// Absolute UV values with the same per-corner soft weights as [`transform_weighted`].
pub fn set_uv_weighted(
    m: &mut Mesh,
    corners: &[Index],
    weights: Option<&std::collections::HashMap<Index, f32>>,
    u: Option<f64>,
    v: Option<f64>,
) {
    let pinned: Vec<bool> = {
        let pins = m.corner_attrs().get::<f32>(PIN);
        corners.iter().map(|&k| pins.get(k as usize).copied().unwrap_or(0.0) > 0.0).collect()
    };
    let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
    for (i, &k) in corners.iter().enumerate() {
        if pinned[i] {
            continue;
        }
        let from = uv_of(layer, k);
        let to = DVec2::new(u.unwrap_or(from.x), v.unwrap_or(from.y));
        let w = weights.and_then(|w| w.get(&k).copied()).unwrap_or(1.0).clamp(0.0, 1.0) as f64;
        let out = if w >= 1.0 { to } else if w <= 0.0 { from } else { from + (to - from) * w };
        layer[k as usize] = [out.x as f32, out.y as f32];
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// History nodes

/// UVs and seams a UV edit set, by corner and edge id.
#[derive(Debug, Clone, Default)]
pub struct UvEdit {
    pub uvs: BTreeMap<Index, [f32; 2]>,
    pub seams: BTreeMap<Index, bool>,
}

impl crate::plug::Data for UvEdit {
    fn kind(&self) -> &str {
        "polyUvEdit"
    }
    fn to_json(&self) -> Value {
        let uvs: Vec<Value> = self.uvs.iter().map(|(&c, v)| json!([c, v[0], v[1]])).collect();
        let seams: Vec<Value> = self.seams.iter().map(|(&e, &s)| json!([e, s])).collect();
        json!({"kind": "polyUvEdit", "uvs": uvs, "seams": seams})
    }
    fn bytes(&self) -> usize {
        self.uvs.len() * 16 + self.seams.len() * 8
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl UvEdit {
    pub fn from_json(j: &Value) -> UvEdit {
        let mut e = UvEdit::default();
        for x in j.get("uvs").and_then(Value::as_array).into_iter().flatten() {
            let f = |i: usize| x.get(i).and_then(Value::as_f64).unwrap_or(0.0);
            e.uvs.insert(f(0) as Index, [f(1) as f32, f(2) as f32]);
        }
        for x in j.get("seams").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(i), Some(s)) = (x.get(0).and_then(Value::as_u64), x.get(1).and_then(Value::as_bool)) {
                e.seams.insert(i as Index, s);
            }
        }
        e
    }

    /// What turned before into after.
    pub fn diff(before: &Mesh, after: &Mesh) -> UvEdit {
        let mut e = UvEdit::default();
        let (a, b) = (before.corner_attrs().get::<[f32; 2]>(UV), after.corner_attrs().get::<[f32; 2]>(UV));
        for c in 0..after.corner_capacity() {
            if !after.corner_valid(c) {
                continue;
            }
            let n = b.get(c as usize).copied().unwrap_or([0.0; 2]);
            if a.get(c as usize).copied() != Some(n) {
                e.uvs.insert(c, n);
            }
        }
        let (sa, sb) = (before.edge_attrs().get::<bool>(SEAM), after.edge_attrs().get::<bool>(SEAM));
        for i in 0..after.edge_capacity() {
            let n = sb.get(i as usize).copied().unwrap_or(false);
            if sa.get(i as usize).copied().unwrap_or(false) != n {
                e.seams.insert(i, n);
            }
        }
        e
    }

    pub fn apply(&self, m: &mut Mesh) {
        if !self.uvs.is_empty() {
            let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
            for (&c, v) in &self.uvs {
                if let Some(x) = layer.get_mut(c as usize) {
                    *x = *v;
                }
            }
        }
        if !self.seams.is_empty() {
            let s = m.edge_attrs_mut().get_or_add::<bool>(SEAM);
            for (&e, &v) in &self.seams {
                if let Some(x) = s.get_mut(e as usize) {
                    *x = v;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// polyPinUV's history node

/// One pin operation on a UV target.
#[derive(Debug, Clone, Default)]
pub struct PinOp {
    /// The target components, encoded as `f[...] e[...] map[...]` or `*` for the whole mesh.
    pub target: String,
    pub value: f32,
    /// Invert the pin weights of the target (`value - weight`).
    pub invert: bool,
    /// Clear every pin on the mesh.
    pub clear: bool,
}

impl PinOp {
    fn to_json(&self) -> Value {
        json!({"target": self.target, "value": self.value, "invert": self.invert, "clear": self.clear})
    }
    fn from_json(j: &Value) -> PinOp {
        PinOp {
            target: j.get("target").and_then(Value::as_str).unwrap_or("*").to_string(),
            value: j.get("value").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            invert: j.get("invert").and_then(Value::as_bool).unwrap_or(false),
            clear: j.get("clear").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

/// The operations a polyPinUV node accumulates: one per selection pinned, in order.
#[derive(Debug, Clone, Default)]
pub struct PinEdit {
    pub ops: Vec<PinOp>,
}

impl crate::plug::Data for PinEdit {
    fn kind(&self) -> &str {
        "polyPinUVData"
    }
    fn to_json(&self) -> Value {
        json!({"kind": self.kind(), "ops": self.ops.iter().map(PinOp::to_json).collect::<Vec<_>>()})
    }
    fn bytes(&self) -> usize {
        self.ops.len() * 48
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl PinEdit {
    pub fn from_json(j: &Value) -> PinEdit {
        PinEdit { ops: j.get("ops").and_then(Value::as_array).map(|l| l.iter().map(PinOp::from_json).collect()).unwrap_or_default() }
    }
}

/// The target of a UV pin operation as the component string stored on the node.
pub(crate) fn encode_target(t: &Target) -> String {
    if t.whole {
        return "*".into();
    }
    let mut parts = Vec::new();
    for (kind, ids) in [
        (crate::components::ComponentMode::Face, &t.faces),
        (crate::components::ComponentMode::Edge, &t.edges),
        (crate::components::ComponentMode::Uv, &t.maps),
    ] {
        if !ids.is_empty() {
            parts.push(crate::history::format_components(kind, ids));
        }
    }
    if parts.is_empty() { "*".into() } else { parts.join(" ") }
}

pub(crate) fn decode_target(s: &str) -> Target {
    let mut t = Target::default();
    if s.trim() == "*" || s.trim().is_empty() {
        t.whole = true;
        return t;
    }
    for tok in s.split_whitespace() {
        let ids = crate::history::parse_components(tok);
        if tok.starts_with("f[") {
            t.faces.extend(ids);
        } else if tok.starts_with("e[") {
            t.edges.extend(ids);
        } else if tok.starts_with("map[") {
            t.maps.extend(ids);
        }
    }
    for v in [&mut t.faces, &mut t.edges, &mut t.maps] {
        v.sort_unstable();
        v.dedup();
    }
    t
}

pub(crate) fn union_targets(a: &mut Target, b: &Target) {
    if b.whole {
        a.whole = true;
    }
    a.faces.extend(b.faces.iter().copied());
    a.edges.extend(b.edges.iter().copied());
    a.maps.extend(b.maps.iter().copied());
    for v in [&mut a.faces, &mut a.edges, &mut a.maps] {
        v.sort_unstable();
        v.dedup();
    }
}

/// The UV corners a pin target names: every selected face's corners, an edge's two endpoint corners on each side,
/// each named UV map's corners, or every corner of the mesh when whole.
pub(crate) fn target_corners(m: &Mesh, t: &Target, tp: &UvTopo) -> Vec<Index> {
    let mut out: std::collections::BTreeSet<Index> = Default::default();
    if t.whole {
        for f in 0..m.face_capacity() {
            if m.face_valid(f) {
                out.extend(m.face_corners(f));
            }
        }
    }
    for &f in &t.faces {
        if m.face_valid(f) {
            out.extend(m.face_corners(f));
        }
    }
    for &e in &t.edges {
        if m.edge_valid(e) {
            m.for_each_edge_corner(e, |c| {
                out.insert(c);
                let n = m.corner_next(c);
                if n != INVALID && m.corner_valid(n) {
                    out.insert(n);
                }
            });
        }
    }
    for &mp in &t.maps {
        if let Some(cs) = tp.maps.get(mp as usize) {
            out.extend(cs.iter().copied());
        }
    }
    out.into_iter().filter(|&c| m.corner_valid(c)).collect()
}

/// Pins a corner's weight if it is not already pinned.
pub fn pin_weight(m: &Mesh, c: Index) -> f32 {
    m.corner_attrs().get::<f32>(PIN).get(c as usize).copied().unwrap_or(0.0)
}

/// Whether a UV corner is pinned (any positive weight).
pub fn is_pinned(m: &Mesh, c: Index) -> bool {
    pin_weight(m, c) > 0.0
}

/// The UV positions of pinned corners, to hold them through an edit.
pub fn pin_snapshot(m: &Mesh) -> Vec<(Index, [f32; 2])> {
    let pins = m.corner_attrs().get::<f32>(PIN);
    if pins.is_empty() {
        return Vec::new();
    }
    let uv = m.corner_attrs().get::<[f32; 2]>(UV);
    (0..m.corner_capacity())
        .filter(|&c| m.corner_valid(c) && pins.get(c as usize).copied().unwrap_or(0.0) > 0.0)
        .map(|c| (c, uv.get(c as usize).copied().unwrap_or([0.0; 2])))
        .collect()
}

/// Puts pinned corners back where they were after a UV edit moved them.
pub fn restore_pins(m: &mut Mesh, saved: &[(Index, [f32; 2])]) {
    if saved.is_empty() {
        return;
    }
    let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
    for &(c, p) in saved {
        if let Some(x) = uv.get_mut(c as usize) {
            *x = p;
        }
    }
}

/// Applies pin operations to a mesh's `uvPin` corner weights.
pub fn apply_pin_ops(m: &mut Mesh, ops: &[PinOp]) {
    if ops.is_empty() {
        return;
    }
    let tp = topo(m);
    let sets: Vec<(Vec<Index>, f32, bool, bool)> = ops
        .iter()
        .map(|o| {
            let corners = if o.clear { Vec::new() } else { target_corners(m, &decode_target(&o.target), &tp) };
            (corners, o.value, o.invert, o.clear)
        })
        .collect();
    let layer = m.corner_attrs_mut().get_or_add::<f32>(PIN);
    for (corners, value, invert, clear) in sets {
        if clear {
            for w in layer.iter_mut() {
                *w = 0.0;
            }
        } else if invert {
            let hi = value.abs().max(0.0);
            for c in corners {
                if let Some(w) = layer.get_mut(c as usize) {
                    *w = (value - *w).clamp(0.0, hi);
                }
            }
        } else {
            for c in corners {
                if let Some(w) = layer.get_mut(c as usize) {
                    *w = value;
                }
            }
        }
    }
}

/// polyPinUV's history node: applies the pin operations accumulated on it to its input mesh's uvPin layer.
pub struct PinNode;

impl NodeBehavior for PinNode {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(IN).cloned() else {
            d.set_output(OUT, PlugValue::Mesh(None));
            return;
        };
        let state = d.ty().attr_index("uvState").map(|i| d.string(i).to_string()).unwrap_or_default();
        if crate::history_qe::node_state(d) == 1 {
            if state.trim().is_empty() {
                d.set_output(OUT, PlugValue::Mesh(Some(input)));
            } else {
                let mut m = (*input).clone();
                crate::history::apply_uv_state(&mut m, &state);
                d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
            }
            return;
        }
        let mut m = (*input).clone();
        let ops = d.ty().attr_index("uvEdit").and_then(|i| match d.value(i) {
            PlugValue::Data(Some(t)) => t.as_any().downcast_ref::<PinEdit>().map(|p| p.ops.clone()),
            _ => None,
        });
        let ops = match ops.filter(|o| !o.is_empty()) {
            Some(ops) => ops,
            None => {
                // A node written by another tool: its own attributes describe one operation.
                let target = d.ty().attr_index("inputComponents").map(|i| d.string(i).to_string()).unwrap_or_default();
                let target = if target.trim().is_empty() { "*".to_string() } else { target };
                let value = d.ty().attr_index("value").map(|i| d.float(i) as f32).unwrap_or(1.0);
                let op = d.ty().attr_index("operation").map(|i| d.int(i)).unwrap_or(0);
                let invert = d.ty().attr_index("unpinned").map(|i| d.bool(i)).unwrap_or(false);
                vec![PinOp { target, value, invert, clear: op == 2 }]
            }
        };
        apply_pin_ops(&mut m, &ops);
        if !state.trim().is_empty() {
            crate::history::apply_uv_state(&mut m, &state);
        }
        d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

const IN: usize = 0;
const OUT: usize = 1;
const EDIT: usize = 2;

pub const NODE_TYPES: &[(&str, &str)] = &[
    ("polyTweakUV", "UVs moved, scaled or turned."),
    ("polyMapCut", "UV seams cut along edges."),
    ("polyMapSew", "UV seams sewn together."),
    ("polyMapSewMove", "A UV shell moved onto its neighbour and sewn."),
    ("polyPlanarProj", "UVs projected through a plane."),
    ("polyCylProj", "UVs projected from a cylinder."),
    ("polySphProj", "UVs projected from a sphere."),
    ("polyAutoProj", "UVs projected from several planes and laid out."),
    ("Unfold3DUnfold", "UV shells flattened with least distortion."),
    ("polyLayoutUV", "UV shells packed into 0 to 1."),
    ("polyFlipUV", "UVs mirrored."),
    ("polyNormalizeUV", "UVs fitted into 0 to 1."),
    ("polyMoveUV", "UVs moved, scaled or turned."),
    ("polyMergeUV", "UVs merged where they are close."),
    ("polyCopyUV", "UVs copied from another set."),
    ("polyForceUV", "UVs flipped, fitted or made one per face."),
    ("polyContourProj", "UVs stretched along a run of quads."),
    ("polyTransfer", "UVs copied from a mesh of the same topology."),
    ("polyMapDel", "UVs of faces cleared."),
    ("polyOptUvs", "UVs relaxed."),
    ("polyUVRectangle", "A shell's UVs squared onto its bounding box."),
    ("polyStraightenUVBorder", "Border UVs moved along a line or a gentle curve."),
    ("polyPinUV", "UV pin weights: pins hold UVs still under UV edits and lay out a gradient."),
];

pub struct UvEditNode {
    /// Which projection the node reprojects with once its attributes change.
    pub projection: Option<Projection>,
}

// The projection nodes' attributes, after the shared three.
const PJ_CENTER: usize = 3;
const PJ_ROTATE: usize = 4;
const PJ_WIDTH: usize = 5;
const PJ_HEIGHT: usize = 6;
const PJ_IMAGE_CENTER: usize = 7;
const PJ_IMAGE_SCALE: usize = 8;
const PJ_SWEEP: usize = 9;
/// The attributes as the projection left them: while they match, the stored UVs stand.
const PJ_FITTED: usize = 10;
const PJ_FACES: usize = 11;

fn projection_state(d: &NodeData) -> String {
    let v = |a: usize| d.vec3(a);
    let mut out = format!("{:.6?} {:.6?} {:.6} {:.6} {:.6?} {:.6?} {:.6}", v(PJ_CENTER), v(PJ_ROTATE), d.float(PJ_WIDTH), d.float(PJ_HEIGHT), v(PJ_IMAGE_CENTER), v(PJ_IMAGE_SCALE), d.float(PJ_SWEEP));
    // Only a turned projection says so, so states fitted before this held still match.
    let ra = d.ty.attr_index("rotationAngle").map_or(0.0, |i| d.float(i));
    if ra != 0.0 {
        out.push_str(&format!(" {ra:.6}"));
    }
    let psv = d.ty.attr_index("projectionScaleV").map_or(std::f64::consts::FRAC_PI_2, |i| d.float(i));
    if (psv - std::f64::consts::FRAC_PI_2).abs() > 1e-12 {
        out.push_str(&format!(" v{psv:.6}"));
    }
    out
}

fn wrap_angle(mut a: f64) -> f64 {
    let two = std::f64::consts::TAU;
    while a > std::f64::consts::PI {
        a -= two;
    }
    while a < -std::f64::consts::PI {
        a += two;
    }
    a
}

fn wrap_positive(a: f64) -> f64 {
    let two = std::f64::consts::TAU;
    let a = a % two;
    if a < 0.0 { a + two } else { a }
}

/// The projection frame's rotation, radians: X, then Y, then Z, matching aztek_uv::project::euler_frame.
fn projection_axes(rotate: glam::DVec3) -> glam::DMat3 {
    glam::DMat3::from_rotation_x(rotate.x) * glam::DMat3::from_rotation_y(rotate.y) * glam::DMat3::from_rotation_z(rotate.z)
}

/// Stored rotation angles (radians) for a frame's axes.
fn axes_rotation(axes: &glam::DMat3) -> glam::DVec3 {
    aztek_uv::frame_euler(axes) * (std::f64::consts::PI / 180.0)
}

/// The frame a projection node's attributes stand for. For cylinders and spheres the seam angle is folded into the
/// frame's turn about its pole (rotateZ), so local +X is the seam and turning the node turns the seam with it.
fn node_frame(d: &NodeData, ty: Projection) -> ProjectFrame {
    let w = d.float(PJ_WIDTH).abs().max(1e-9);
    let h = d.float(PJ_HEIGHT).abs().max(1e-9);
    let sweep = d.float(PJ_SWEEP).abs();
    let sweep_u = if ty == Projection::Cylindrical || ty == Projection::Spherical {
        if sweep > 1e-6 { sweep.min(std::f64::consts::TAU) } else { std::f64::consts::TAU }
    } else {
        std::f64::consts::TAU
    };
    let sweep_v = if ty == Projection::Spherical {
        d.ty.attr_index("projectionScaleV").map_or(std::f64::consts::FRAC_PI_2, |i| d.float(i).abs()).max(1e-5)
    } else {
        std::f64::consts::FRAC_PI_2
    };
    ProjectFrame {
        center: d.vec3(PJ_CENTER),
        axes: projection_axes(d.vec3(PJ_ROTATE)),
        width: w,
        height: h,
        depth: w,
        radius: (w * 0.5).max(1e-9),
        seam_angle: 0.0,
        sweep_u,
        sweep_v,
    }
}

/// The UVs the attributes give, for the faces the node holds: the fitted frame moved, scaled, turned or swept, still
/// normalised against the extent it fitted so the handles' changes scale and shift the UVs live.
fn reproject(d: &NodeData, ty: Projection, m: &mut Mesh) {
    let faces: Vec<Index> = crate::history::parse_components(d.string(PJ_FACES)).into_iter().filter(|&f| m.face_valid(f)).collect();
    if faces.is_empty() {
        return;
    }
    let fr = node_frame(d, ty);
    let fit = d.ty.attr_index("projectionFit").map(|i| d.vec3(i)).unwrap_or(DVec3::ZERO);
    let (cur_w, cur_h) = (fr.width, fr.height);
    let (fit_w, fit_h, ext0) = if fit.z > 1e-9 {
        (fit.x.max(1e-9), fit.y.max(1e-9), fit.z.max(1e-9))
    } else {
        let ext = match ty {
            Projection::Planar => cur_w.max(cur_h),
            Projection::Cylindrical => (std::f64::consts::TAU * fr.radius).max(cur_h),
            Projection::Spherical => std::f64::consts::TAU * fr.radius,
            _ => cur_w.max(cur_h),
        };
        (cur_w, cur_h, ext.max(1e-9))
    };
    let inv = fr.axes.transpose();
    let c = fr.center;
    let (ic, is) = (d.vec3(PJ_IMAGE_CENTER), d.vec3(PJ_IMAGE_SCALE));
    let ra = d.ty.attr_index("rotationAngle").map_or(0.0, |i| d.float(i));
    let r = fr.radius.max(1e-9);
    let sweep_u = fr.sweep_u.abs().clamp(1e-5, std::f64::consts::TAU);
    let full_u = (sweep_u - std::f64::consts::TAU).abs() < 1e-9;
    let half_v = fr.sweep_v.abs().clamp(1e-5, std::f64::consts::FRAC_PI_2);
    let mut edits: Vec<(Index, [f32; 2])> = Vec::new();
    for &f in &faces {
        let fc = inv * (m.face_centroid(f) - c);
        let angle_of = |q: DVec3| q.y.atan2(q.x);
        let base = if fc.x.hypot(fc.y) > 1e-9 * r { wrap_positive(angle_of(fc)) } else { 0.0 };
        for corner in m.face_corners(f) {
            let q = inv * (m.position(m.corner_point(corner)) - c);
            let (mut u, mut v) = match ty {
                Projection::Planar => (
                    (q.x / cur_w + 0.5) * (fit_w / ext0),
                    (q.y / cur_h + 0.5) * (fit_h / ext0),
                ),
                Projection::Cylindrical => {
                    let th = if q.x.hypot(q.y) > 1e-9 * r { base + wrap_angle(angle_of(q) - base) } else { base };
                    let u = if full_u {
                        th * r / ext0
                    } else {
                        let w = wrap_positive(th);
                        ((w % sweep_u) / sweep_u) * std::f64::consts::TAU * r / ext0
                    };
                    (u, (q.z / cur_h + 0.5) * (fit_h / ext0))
                }
                Projection::Spherical => {
                    let th = if q.x.hypot(q.y) > 1e-9 * r { base + wrap_angle(angle_of(q) - base) } else { base };
                    let u = if full_u {
                        th * r / ext0
                    } else {
                        let w = wrap_positive(th);
                        ((w % sweep_u) / sweep_u) * std::f64::consts::TAU * r / ext0
                    };
                    let len = q.length();
                    let lat = if len > 0.0 { (q.z / len).clamp(-1.0, 1.0).asin() } else { 0.0 };
                    let t_v = lat.clamp(-half_v, half_v) / (2.0 * half_v) + 0.5;
                    (u, t_v * std::f64::consts::PI * r / ext0)
                }
                _ => (q.x / cur_w + 0.5, q.y / cur_h + 0.5),
            };
            // Scaled about the middle of the 0 to 1 square, turned, then centred on imageCenter.
            let (du, dv) = ((u - 0.5) * is.x, (v - 0.5) * is.y);
            let (su, cu) = ra.sin_cos();
            let (du, dv) = (du * cu - dv * su, du * su + dv * cu);
            u = du + ic.x;
            v = dv + ic.y;
            edits.push((corner, [u as f32, v as f32]));
        }
    }
    let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
    for (corner, uv) in edits {
        layer[corner as usize] = uv;
    }
    // The live projection replaces the previous cuts on its faces; edges outside them are left alone.
    mark_seams_from_uvs(m, &faces, UV);
}

/// Stores a fitted frame on a projection node so its handles start from the projection that was made.
pub fn set_projection_frame(g: &mut Graph, node: NodeId, ty: Projection, mut fr: ProjectFrame, faces: &[Index]) -> CmdResult<()> {
    if ty == Projection::Cylindrical || ty == Projection::Spherical {
        // Fold the fitted seam into a turn about local Z (the pole), so local +X is the seam.
        fr.axes *= glam::DMat3::from_rotation_z(fr.seam_angle);
        fr.seam_angle = 0.0;
    }
    let rotate = axes_rotation(&fr.axes);
    let (width, height) = match ty {
        Projection::Planar => (fr.width, fr.height),
        Projection::Cylindrical => (2.0 * fr.radius, fr.height),
        Projection::Spherical => (2.0 * fr.radius, 2.0 * fr.radius),
        _ => (fr.width, fr.height),
    };
    let sweep = if ty == Projection::Spherical || ty == Projection::Cylindrical { std::f64::consts::TAU } else { 0.0 };
    g.set_value(plug(node, PJ_CENTER), PlugValue::Vec3(fr.center))?;
    g.set_value(plug(node, PJ_ROTATE), PlugValue::Vec3(rotate))?;
    g.set_value(plug(node, PJ_WIDTH), PlugValue::Float(width.max(1e-6)))?;
    g.set_value(plug(node, PJ_HEIGHT), PlugValue::Float(height.max(1e-6)))?;
    g.set_value(plug(node, PJ_SWEEP), PlugValue::Float(sweep))?;
    if ty == Projection::Spherical {
        if let Some(i) = g.node(node).and_then(|n| n.ty().attr_index("projectionScaleV")) {
            g.set_value(plug(node, i), PlugValue::Float(std::f64::consts::FRAC_PI_2))?;
        }
    }
    g.set_value(plug(node, PJ_FACES), PlugValue::String(crate::history::format_components(ComponentMode::Face, faces)))?;
    let ext = match ty {
        Projection::Planar => width.max(height),
        Projection::Cylindrical => (std::f64::consts::TAU * fr.radius).max(height),
        Projection::Spherical => std::f64::consts::TAU * fr.radius,
        _ => width.max(height),
    };
    if let Some(i) = g.node(node).and_then(|n| n.ty().attr_index("projectionFit")) {
        g.set_value(plug(node, i), PlugValue::Vec3(DVec3::new(width.max(1e-6), height.max(1e-6), ext.max(1e-6))))?;
    }
    let state = {
        let n = g.node(node).unwrap();
        projection_state(n.data())
    };
    g.set_value(plug(node, PJ_FITTED), PlugValue::String(state))?;
    Ok(())
}

/// After a projection: the node's attributes hold the frame it fitted, so handles have something to move.
pub fn fit_projection(g: &mut Graph, node: NodeId, m: &Mesh, faces: &[Index], ty: Projection, axis: ProjectAxis) -> CmdResult<()> {
    let opts = ProjectOptions { ty, axis, normalize: true, mark_seams: true, keep_seams: false, ..Default::default() };
    let fr = aztek_uv::fit_projection(m, faces, &opts);
    set_projection_frame(g, node, ty, fr, faces)
}

fn uv_state_of(d: &NodeData) -> String {
    d.ty().attr_index("uvState").map(|i| d.string(i).to_string()).unwrap_or_default()
}

fn finish_uv_output(d: &mut NodeData, mut m: Mesh, state: &str) {
    if !state.trim().is_empty() {
        crate::history::apply_uv_state(&mut m, state);
    }
    d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
}

fn finish_uv_output_ptr(d: &mut NodeData, input: Arc<Mesh>, state: &str) {
    if state.trim().is_empty() {
        d.set_output(OUT, PlugValue::Mesh(Some(input)));
    } else {
        let mut m = (*input).clone();
        crate::history::apply_uv_state(&mut m, state);
        d.set_output(OUT, PlugValue::Mesh(Some(Arc::new(m))));
    }
}

impl NodeBehavior for UvEditNode {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(IN).cloned() else {
            d.set_output(OUT, PlugValue::Mesh(None));
            return;
        };
        let uv_state = uv_state_of(d);
        // HasNoEffect: the mesh passes through.
        if crate::history_qe::node_state(d) == 1 {
            finish_uv_output_ptr(d, input, &uv_state);
            return;
        }
        // polyTransfer: what it copies, taken from the other mesh as it is now.
        if let Some(m) = crate::poly_tail::uv_node_live(d, &input) {
            finish_uv_output(d, m, &uv_state);
            return;
        }
        // Settings changed since the edit was made: made again from them.
        if let Some(m) = crate::poly_model::live_uv(d, &input) {
            finish_uv_output(d, m, &uv_state);
            return;
        }
        // Moved from where the projection fitted: reproject from the attributes.
        if let Some(ty) = self.projection {
            let fitted = d.string(PJ_FITTED);
            if !fitted.is_empty() && fitted != projection_state(d) {
                let mut m = (*input).clone();
                reproject(d, ty, &mut m);
                finish_uv_output(d, m, &uv_state);
                return;
            }
        }
        let edit = match d.value(EDIT) {
            PlugValue::Data(Some(t)) => t.as_any().downcast_ref::<UvEdit>().cloned(),
            _ => None,
        };
        let Some(e) = edit.filter(|e| !e.uvs.is_empty() || !e.seams.is_empty()) else {
            finish_uv_output_ptr(d, input, &uv_state);
            return;
        };
        let mut m = (*input).clone();
        e.apply(&mut m);
        finish_uv_output(d, m, &uv_state);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Automatic projection

/// polyAutoProj's settings, after the shared three: (name, short, default).
const AUTO_SETTINGS: &[(&str, &str, AutoDefault)] = &[
    ("planes", "p", AutoDefault::I(6)),
    ("layout", "l", AutoDefault::I(2)),
    ("layoutMethod", "lm", AutoDefault::I(0)),
    ("optimize", "o", AutoDefault::I(1)),
    ("percentageSpace", "ps", AutoDefault::F(0.2)),
    ("projectBothDirections", "pb", AutoDefault::B(false)),
    ("scaleMode", "sc", AutoDefault::I(1)),
    ("skipIntersect", "si", AutoDefault::B(false)),
    ("worldSpace", "ws", AutoDefault::B(false)),
    ("pivot", "pvt", AutoDefault::V(0.0)),
    ("rotate", "ro", AutoDefault::V(0.0)),
    ("scale", "s", AutoDefault::V(1.0)),
    ("translate", "t", AutoDefault::V(0.0)),
    ("worldMatrix", "wm", AutoDefault::M),
];
const AUTO_FIRST: usize = 3;
const AUTO_FITTED: usize = AUTO_FIRST + 14;
const AUTO_FACES: usize = AUTO_FIRST + 15;

#[derive(Clone, Copy)]
enum AutoDefault {
    I(i64),
    F(f64),
    B(bool),
    V(f64),
    M,
}

fn auto_proj_attrs() -> Vec<AttrDef> {
    let k = flags::INPUT | flags::STORABLE | flags::KEYABLE;
    let mut out = Vec::new();
    for &(name, short, def) in AUTO_SETTINGS {
        let doc = match name {
            "planes" => "How many planes project: 3, 4, 5, 6, 8 or 12.",
            "layout" => "How the pieces are laid out: 0 not at all, 1 along U, 2 into a square.",
            "layoutMethod" => "0 block stacking, 1 shape stacking.",
            "optimize" => "0 each face to its best plane, 1 fewer pieces where the extra distortion is small.",
            "percentageSpace" => "With layout 2: space round each piece, percent of the square (5 at most).",
            "projectBothDirections" => "Opposite faces share a plane, mirrored.",
            "scaleMode" => "After: 0 no scaling, 1 uniform to fit the unit square, 2 each way to fit it.",
            "skipIntersect" => "Don't test the pieces for overlapping themselves.",
            "worldSpace" => "Faces by their world-space normals rather than object space.",
            "pivot" => "The pivot the projection turns and scales about.",
            "rotate" => "How the planes are turned.",
            "scale" => "How the projection is scaled.",
            "translate" => "Where the projection is moved.",
            _ => "The object's world matrix when the projection was made, for worldSpace.",
        };
        out.push(match def {
            AutoDefault::I(v) => AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Int, default_value: PlugValue::Int(v), flags: k, doc: doc.into(), ..Default::default() },
            AutoDefault::F(v) => crate::attr_defs::float_attr_short(name, short, v, doc, None, None),
            AutoDefault::B(v) => AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Bool, default_value: PlugValue::Bool(v), flags: k, doc: doc.into(), ..Default::default() },
            AutoDefault::V(v) => crate::node::vec3_attr(name, short, DVec3::splat(v), k, doc),
            AutoDefault::M => AttrDef { name: name.into(), short_name: short.into(), ty: PlugType::Matrix, default_value: PlugValue::Matrix(glam::DMat4::IDENTITY), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: doc.into(), ..Default::default() },
        });
    }
    for (nm, sh, doc) in [("fittedState", "fts", "The settings as the projection left them: while they match, the stored UVs stand."), ("inputComponents", "ics", "The faces projected.")] {
        out.push(AttrDef { name: nm.into(), short_name: sh.into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: doc.into(), ..Default::default() });
    }
    out
}

/// What automatic projection is asked to do.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoOptions {
    pub planes: i64,
    pub layout: i64,
    pub layout_method: i64,
    pub optimize: i64,
    pub percentage_space: f64,
    pub both: bool,
    pub scale_mode: i64,
    pub skip_intersect: bool,
    pub world: Option<glam::DMat4>,
    pub pivot: DVec3,
    pub rotate: DVec3,
    pub scale: DVec3,
    pub translate: DVec3,
}

impl Default for AutoOptions {
    fn default() -> Self {
        AutoOptions { planes: 6, layout: 2, layout_method: 0, optimize: 1, percentage_space: 0.2, both: false, scale_mode: 1, skip_intersect: false, world: None, pivot: DVec3::ZERO, rotate: DVec3::ZERO, scale: DVec3::ONE, translate: DVec3::ZERO }
    }
}

fn auto_options(d: &NodeData) -> AutoOptions {
    let i = |k: usize| d.int(AUTO_FIRST + k);
    AutoOptions {
        planes: i(0),
        layout: i(1),
        layout_method: i(2),
        optimize: i(3),
        percentage_space: d.float(AUTO_FIRST + 4),
        both: d.bool(AUTO_FIRST + 5),
        scale_mode: i(6),
        skip_intersect: d.bool(AUTO_FIRST + 7),
        world: d.bool(AUTO_FIRST + 8).then(|| d.matrix(AUTO_FIRST + 13)),
        pivot: d.vec3(AUTO_FIRST + 9),
        rotate: d.vec3(AUTO_FIRST + 10),
        scale: d.vec3(AUTO_FIRST + 11),
        translate: d.vec3(AUTO_FIRST + 12),
    }
}

fn auto_state(o: &AutoOptions) -> String {
    format!("{o:?}")
}

/// The projection planes' directions: 3 the positive axes, 4 round the sides, 5 adding the top, 6 a box, 8 an
/// octahedron's faces, 12 a box and the diagonals between its sides. The widget draws one plane per direction.
pub fn auto_plane_directions(planes: i64) -> Vec<DVec3> {
    let box6 = vec![DVec3::X, -DVec3::X, DVec3::Y, -DVec3::Y, DVec3::Z, -DVec3::Z];
    match planes {
        3 => vec![DVec3::X, DVec3::Y, DVec3::Z],
        4 => vec![DVec3::X, -DVec3::X, DVec3::Z, -DVec3::Z],
        5 => vec![DVec3::X, -DVec3::X, DVec3::Y, DVec3::Z, -DVec3::Z],
        8 => {
            let mut v = Vec::new();
            for x in [1.0, -1.0] {
                for y in [1.0, -1.0] {
                    for z in [1.0, -1.0] {
                        v.push(DVec3::new(x, y, z).normalize());
                    }
                }
            }
            v
        }
        12 => {
            let mut v = box6;
            for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                v.push(DVec3::new(x, 0.0, z).normalize());
            }
            v.push(DVec3::new(0.0, 1.0, 1.0).normalize());
            v.push(DVec3::new(0.0, -1.0, -1.0).normalize());
            v
        }
        _ => box6,
    }
}

/// One automatic projection plane's base frame, in the unrotated local frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoPlaneFrame {
    pub normal: DVec3,
    pub u: DVec3,
    pub v: DVec3,
}

/// The automatic projection planes' base frames. Their up axis depends on the unrotated normal only, so a turn of the
/// projection rotates each whole frame and never flips its orientation.
pub fn auto_plane_frames(planes: i64) -> Vec<AutoPlaneFrame> {
    auto_plane_directions(planes)
        .into_iter()
        .map(|d| {
            let normal = d.normalize_or_zero();
            let up = if normal.y.abs() > 0.9 { DVec3::Z } else { DVec3::Y };
            let u = up.cross(normal).normalize_or_zero();
            let v = normal.cross(u).normalize_or_zero();
            AutoPlaneFrame { normal, u, v }
        })
        .collect()
}

/// polyAutoProjection: each face projected through the plane it faces most, the pieces then laid out.
pub fn auto_project(m: &mut Mesh, faces: &[Index], o: &AutoOptions) {
    // The object's extent, used to move laid-out UVs with translate: packing strips whole-shell offsets.
    let extent = {
        let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
        for &f in faces {
            if !m.face_valid(f) {
                continue;
            }
            for p in m.face_points(f) {
                let q = m.position(p);
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
        (hi - lo).max_element().max(1e-6)
    };
    {
        // Radians, as the node keeps its rotate.
        let turn = projection_axes(o.rotate);
        let inv_turn = turn.transpose();
        let frames = auto_plane_frames(o.planes);
        let world = o.world.unwrap_or(glam::DMat4::IDENTITY);
        let normal_m = glam::DMat3::from_mat4(world).inverse().transpose();
        let safe = |v: f64| if !v.is_finite() || v.abs() < 1e-9 { if v.is_sign_negative() { -1e-9 } else { 1e-9 } } else { v };
        let scale = DVec3::new(safe(o.scale.x), safe(o.scale.y), safe(o.scale.z));
        // The base frame's centre in the source space, matching where the widget builds its plane assembly.
        let bounds = m.bounds();
        let base_center = if !bounds.valid() {
            DVec3::ZERO
        } else if o.world.is_none() {
            bounds.center()
        } else {
            let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
            for i in 0..8 {
                let c = DVec3::new(
                    if i & 1 == 0 { bounds.min.x } else { bounds.max.x },
                    if i & 2 == 0 { bounds.min.y } else { bounds.max.y },
                    if i & 4 == 0 { bounds.min.z } else { bounds.max.z },
                );
                let q = world.transform_point3(c);
                lo = lo.min(q);
                hi = hi.max(q);
            }
            (lo + hi) * 0.5
        };
        let mut plane_of: BTreeMap<Index, (usize, bool)> = BTreeMap::new();
        for &f in faces {
            if !m.face_valid(f) {
                continue;
            }
            let n = (normal_m * m.face_normal(f)).normalize_or_zero();
            let n = inv_turn * n;
            let n = (n * scale).normalize_or_zero();
            let mut best = (0usize, false, f64::MIN);
            for (k, fr) in frames.iter().enumerate() {
                let dot = n.dot(fr.normal);
                if dot > best.2 {
                    best = (k, false, dot);
                }
                if o.both && -dot > best.2 {
                    best = (k, true, -dot);
                }
            }
            plane_of.insert(f, (best.0, best.1));
        }
        m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
        let mut writes: Vec<(Index, [f32; 2])> = Vec::new();
        for (&f, &(k, flip)) in &plane_of {
            let fr = frames[k];
            for c in m.face_corners(f) {
                let p = world.transform_point3(m.position(m.corner_point(c)));
                let q = inv_turn * (p - o.translate - o.pivot);
                let q = o.pivot + DVec3::new(q.x / scale.x, q.y / scale.y, q.z / scale.z);
                let q = q - base_center;
                let mut u = q.dot(fr.u);
                let v = q.dot(fr.v);
                if flip {
                    u = -u;
                }
                writes.push((c, [u as f32, v as f32]));
            }
        }
        for (c, uv) in writes {
            if let Some(x) = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV).get_mut(c as usize) {
                *x = uv;
            }
        }
        // A seam where neighbouring faces took different planes. The projection replaces every cut on its faces.
        let mut target_edges: Vec<Index> = Vec::new();
        let mut seams: Vec<Index> = Vec::new();
        for &f in faces {
            if !m.face_valid(f) {
                continue;
            }
            for c in m.face_corners(f) {
                let e = m.corner_edge(c);
                target_edges.push(e);
                let mut others: Vec<Index> = Vec::new();
                m.for_each_edge_corner(e, |k| others.push(m.corner_face(k)));
                if others.iter().any(|g| plane_of.get(g) != plane_of.get(&f)) {
                    seams.push(e);
                }
            }
        }
        target_edges.sort_unstable();
        target_edges.dedup();
        let s = m.edge_attrs_mut().get_or_add::<bool>(SEAM);
        for &e in &target_edges {
            if let Some(x) = s.get_mut(e as usize) {
                *x = false;
            }
        }
        for e in seams {
            if let Some(x) = s.get_mut(e as usize) {
                *x = true;
            }
        }
    }
    let spacing = (o.percentage_space.clamp(0.0, 5.0) / 100.0 * 10.0).clamp(0.0, 0.2);
    match o.layout {
        2 => layout_with(m, faces, &Pack { spacing, margin: spacing, relative: true, rotate: true, scale: o.scale_mode.clamp(0, 2), ..Pack::default() }),
        1 => {
            // Along U: the pieces side by side in a row, then fitted.
            let tp = topo(m);
            let mut x = 0.0f32;
            for shell in shells_of(&tp, faces) {
                let corners: Vec<Index> = shell.iter().flat_map(|&f| m.face_corners(f)).collect();
                let uv = m.corner_attrs().get::<[f32; 2]>(UV).to_vec();
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for &c in &corners {
                    let q = uv[c as usize];
                    lo = [lo[0].min(q[0]), lo[1].min(q[1])];
                    hi = [hi[0].max(q[0]), hi[1].max(q[1])];
                }
                let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
                for &c in &corners {
                    let q = layer[c as usize];
                    layer[c as usize] = [q[0] - lo[0] + x, q[1] - lo[1]];
                }
                x += (hi[0] - lo[0]) + 0.01;
            }
            fit_unit(m, faces, o.scale_mode);
        }
        _ => fit_unit(m, faces, o.scale_mode),
    }
    // Packing strips each shell's offset; keep the translate handle's effect on the laid-out UVs as a whole-layout move,
    // in the widget's own local frame so it follows rotation and scale.
    if o.layout != 0 && o.translate != DVec3::ZERO {
        let safe = |v: f64| if !v.is_finite() || v.abs() < 1e-9 { if v.is_sign_negative() { -1e-9 } else { 1e-9 } } else { v };
        let inv_turn = projection_axes(o.rotate).transpose();
        let local = inv_turn * o.translate;
        let local = DVec3::new(local.x / safe(o.scale.x), local.y / safe(o.scale.y), local.z / safe(o.scale.z));
        let shift = DVec2::new(-local.x - 0.5 * local.z, -local.y - 0.5 * local.z) / extent;
        let corners: Vec<Index> = faces.iter().filter(|&&f| m.face_valid(f)).flat_map(|&f| m.face_corners(f)).collect();
        let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
        for c in corners {
            let q = layer[c as usize];
            layer[c as usize] = [(q[0] as f64 + shift.x) as f32, (q[1] as f64 + shift.y) as f32];
        }
    }
}

/// Scales the faces' UVs into the unit square: 1 the same each way, 2 each way on its own, 0 not at all.
fn fit_unit(m: &mut Mesh, faces: &[Index], mode: i64) {
    if mode == 0 {
        return;
    }
    let corners: Vec<Index> = faces.iter().filter(|&&f| m.face_valid(f)).flat_map(|&f| m.face_corners(f)).collect();
    let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for &c in &corners {
        let q = layer[c as usize];
        lo = [lo[0].min(q[0]), lo[1].min(q[1])];
        hi = [hi[0].max(q[0]), hi[1].max(q[1])];
    }
    let size = [(hi[0] - lo[0]).max(1e-9), (hi[1] - lo[1]).max(1e-9)];
    let (su, sv) = if mode == 1 { let k = size[0].max(size[1]); (k, k) } else { (size[0], size[1]) };
    for &c in &corners {
        let q = layer[c as usize];
        layer[c as usize] = [(q[0] - lo[0]) / su, (q[1] - lo[1]) / sv];
    }
}

/// polyAutoProj: the stored UVs while its settings are as the projection left them; changed, the faces projected
/// again from them.
struct AutoProjNode;

impl NodeBehavior for AutoProjNode {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let Some(input) = d.mesh(IN).cloned() else {
            d.set_output(OUT, PlugValue::Mesh(None));
            return;
        };
        let uv_state = uv_state_of(d);
        if matches!(crate::history_qe::node_state(d), 1 | 4) {
            finish_uv_output_ptr(d, input, &uv_state);
            return;
        }
        if matches!(crate::history_qe::node_state(d), 2 | 5) {
            return;
        }
        let o = auto_options(d);
        let fitted = d.string(AUTO_FITTED).to_string();
        if !fitted.is_empty() && fitted != auto_state(&o) {
            let mut m = (*input).clone();
            let faces: Vec<Index> = crate::history::parse_components(d.string(AUTO_FACES)).into_iter().collect();
            auto_project(&mut m, &faces, &o);
            finish_uv_output(d, m, &uv_state);
            return;
        }
        let edit = match d.value(EDIT) {
            PlugValue::Data(Some(t)) => t.as_any().downcast_ref::<UvEdit>().cloned(),
            _ => None,
        };
        let mut m = (*input).clone();
        if let Some(e) = edit {
            e.apply(&mut m);
        }
        finish_uv_output(d, m, &uv_state);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The options a polyAutoProjection call gives, over the defaults.
fn auto_options_of(a: &Args, world: glam::DMat4) -> AutoOptions {
    let d = AutoOptions::default();
    let v3 = |whole: &str, parts: [&str; 3], def: DVec3| {
        let mut v = a.vec3(whole).map(DVec3::from_array).unwrap_or(def);
        for (i, p) in parts.iter().enumerate() {
            if let Some(x) = a.get(p).and_then(Value::as_f64) {
                v[i] = x;
            }
        }
        v
    };
    AutoOptions {
        planes: a.int("planes", d.planes),
        layout: a.int("layout", d.layout),
        layout_method: a.int("layoutMethod", d.layout_method),
        optimize: a.int("optimize", d.optimize),
        percentage_space: a.float("percentageSpace", d.percentage_space),
        both: a.bool("projectBothDirections"),
        scale_mode: a.int("scaleMode", d.scale_mode),
        skip_intersect: a.bool("skipIntersect"),
        world: a.bool("worldSpace").then_some(world),
        pivot: v3("pivot", ["pivotX", "pivotY", "pivotZ"], DVec3::ZERO),
        // Degrees from a script; kept in radians, as angle attributes are.
        rotate: v3("rotate", ["rotateX", "rotateY", "rotateZ"], DVec3::ZERO) * (std::f64::consts::PI / 180.0),
        scale: v3("scale", ["scaleX", "scaleY", "scaleZ"], DVec3::ONE),
        translate: v3("translate", ["translateX", "translateY", "translateZ"], DVec3::ZERO),
    }
}

/// Writes the options onto a polyAutoProj node, with the faces and the state they fit.
fn set_auto_attrs(g: &mut Graph, node: NodeId, o: &AutoOptions, faces: &[Index]) -> CmdResult<()> {
    let p = |i: usize| plug(node, AUTO_FIRST + i);
    g.set_value(p(0), PlugValue::Int(o.planes))?;
    g.set_value(p(1), PlugValue::Int(o.layout))?;
    g.set_value(p(2), PlugValue::Int(o.layout_method))?;
    g.set_value(p(3), PlugValue::Int(o.optimize))?;
    g.set_value(p(4), PlugValue::Float(o.percentage_space))?;
    g.set_value(p(5), PlugValue::Bool(o.both))?;
    g.set_value(p(6), PlugValue::Int(o.scale_mode))?;
    g.set_value(p(7), PlugValue::Bool(o.skip_intersect))?;
    g.set_value(p(8), PlugValue::Bool(o.world.is_some()))?;
    g.set_value(p(9), PlugValue::Vec3(o.pivot))?;
    g.set_value(p(10), PlugValue::Vec3(o.rotate))?;
    g.set_value(p(11), PlugValue::Vec3(o.scale))?;
    g.set_value(p(12), PlugValue::Vec3(o.translate))?;
    g.set_value(p(13), PlugValue::Matrix(o.world.unwrap_or(glam::DMat4::IDENTITY)))?;
    g.set_value(plug(node, AUTO_FACES), PlugValue::String(crate::history::format_components(ComponentMode::Face, faces)))?;
    g.set_value(plug(node, AUTO_FITTED), PlugValue::String(auto_state(o)))?;
    Ok(())
}

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(register_types_now);
}

fn register_types_now() {
    crate::plug::data::register_kind("polyUvEdit", Arc::new(|j| Ok(Arc::new(UvEdit::from_json(j)) as Arc<dyn crate::plug::Data>)));
    crate::plug::data::register_kind("polyPinUVData", Arc::new(|j| Ok(Arc::new(PinEdit::from_json(j)) as Arc<dyn crate::plug::Data>)));
    for (name, doc) in NODE_TYPES {
        let projection = match *name {
            "polyPlanarProj" => Some(Projection::Planar),
            "polyCylProj" => Some(Projection::Cylindrical),
            "polySphProj" => Some(Projection::Spherical),
            _ => None,
        };
        let t = NodeType {
            name: name.to_string(),
            icon: "texture".into(),
            doc: doc.to_string(),
            own_attrs: {
                let mut own = vec![
                    mesh_attr("inputPolymesh", "ip", flags::INPUT | flags::HIDDEN, "The mesh before the UV edit."),
                    mesh_attr("output", "out", flags::OUTPUT | flags::HIDDEN, "The mesh after the UV edit."),
                ];
                if *name == "polyPinUV" {
                    let k = flags::INPUT | flags::STORABLE;
                    own.push(AttrDef { name: "value".into(), short_name: "v".into(), ty: PlugType::Float, default_value: PlugValue::Float(1.0), flags: k, doc: "The pin weight: 1 pins, 0 unpins, between paints partial weight.".into(), ..Default::default() });
                    own.push(AttrDef { name: "operation".into(), short_name: "op".into(), ty: PlugType::Int, default_value: PlugValue::Int(0), flags: k, doc: "0 pin, 1 add, 2 unpin all.".into(), ..Default::default() });
                    own.push(AttrDef { name: "unpinned".into(), short_name: "unp".into(), ty: PlugType::Bool, default_value: PlugValue::Bool(false), flags: k, doc: "Invert the pin weight of the selected UVs.".into(), ..Default::default() });
                    own.push(AttrDef { name: "uvSetName".into(), short_name: "uvs".into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: k, doc: "The UV set pinning was applied in.".into(), ..Default::default() });
                    own.push(AttrDef { name: "inputComponents".into(), short_name: "ics".into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: "The components pinned.".into(), ..Default::default() });
                    own.push(AttrDef { name: "uvEdit".into(), short_name: "uve".into(), ty: PlugType::Data, default_value: PlugValue::Data(None), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: "The pin operations accumulated on the node.".into(), ..Default::default() });
                    own.push(AttrDef { name: "uvState".into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: "UV set switches, renames and deletes applied after this node's edit.".into(), ..Default::default() });
                    own
                } else {
                own.push(AttrDef {
                    name: "uvEdit".into(),
                    short_name: "uve".into(),
                    ty: PlugType::Data,
                    default_value: PlugValue::Data(None),
                    flags: flags::INPUT | flags::STORABLE | flags::HIDDEN,
                    doc: "The UVs and seams the edit set.".into(),
                    ..Default::default()
                });
                if *name == "polyAutoProj" {
                    own.extend(auto_proj_attrs());
                }
                own.extend(crate::poly_model::live_uv_attrs(name));
                if projection.is_some() {
                    let k = flags::INPUT | flags::STORABLE | flags::KEYABLE;
                    own.push(crate::node::vec3_attr("projectionCenter", "pc", DVec3::ZERO, k, "Where the projection sits, in the object's space."));
                    own.push(crate::node::vec3_attr("rotate", "ro", DVec3::ZERO, k, "How it is turned, degrees."));
                    own.push(crate::attr_defs::float_attr_short("projectionWidth", "pw", 1.0, "Its width.", None, None));
                    own.push(crate::attr_defs::float_attr_short("projectionHeight", "ph", 1.0, "Its height.", None, None));
                    own.push(crate::node::vec3_attr("imageCenter", "ic", DVec3::new(0.5, 0.5, 0.0), k, "Where the middle of the projected UVs goes; the third number is unused."));
                    own.push(crate::node::vec3_attr("imageScale", "is", DVec3::ONE, k, "Scale in UV space about that middle; the third number is unused."));
                    own.push(crate::attr_defs::float_attr_short("projectionHorizontalSweep", "phs", std::f64::consts::TAU, "How far round a cylinder or sphere it wraps.", None, None));
                    for (nm, sh, doc) in [("fittedState", "fts", "The attributes as the projection left them."), ("inputComponents", "ics", "The faces projected.")] {
                        own.push(AttrDef { name: nm.into(), short_name: sh.into(), ty: PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE | flags::HIDDEN, doc: doc.into(), ..Default::default() });
                    }
                    own.push(crate::attr_defs::float_attr_short("rotationAngle", "ra", 0.0, "How far the UVs turn about the image centre, counterclockwise.", None, None));
                    own.push(crate::attr_defs::float_attr_short("radius", "r", 10.0, "The manipulator's radius.", None, None));
                    own.push(crate::node::vec3_attr("projectionFit", "pfit", DVec3::ZERO, flags::INPUT | flags::STORABLE | flags::HIDDEN, "The fitted frame's width, height and extent the live projection normalizes against."));
                    for (nm, sh, doc) in [("seamCorrect", "sc", "Cut the seam where the projection wraps."), ("worldSpace", "ws", "Values in world space rather than the object's.")] {
                        own.push(AttrDef { name: nm.into(), short_name: sh.into(), ty: PlugType::Bool, default_value: PlugValue::Bool(false), flags: flags::INPUT | flags::STORABLE, doc: doc.into(), ..Default::default() });
                    }
                }
                // After the projection's attributes, whose places are fixed.
                own.extend(crate::poly_tail::uv_node_attrs(name));
                own.extend(crate::poly_tail::sph_attrs(name));
                own.push(AttrDef {
                    name: "uvState".into(),
                    ty: PlugType::String,
                    default_value: PlugValue::String(String::new()),
                    flags: flags::INPUT | flags::STORABLE | flags::HIDDEN,
                    doc: "UV set switches, renames, deletes and propagated sets applied after this node's edit.".into(),
                    ..Default::default()
                });
                own
                }
            },
            create: Some(if *name == "polyPinUV" { Arc::new(|| Box::new(PinNode) as Box<dyn NodeBehavior>) } else if *name == "polyAutoProj" { Arc::new(|| Box::new(AutoProjNode) as Box<dyn NodeBehavior>) } else { Arc::new(move || Box::new(UvEditNode { projection }) as Box<dyn NodeBehavior>) }),
            ..Default::default()
        };
        types::register_type(t).expect(name);
    }
}

fn plug(n: NodeId, a: usize) -> PlugRef {
    PlugRef::new(n, a as i32)
}

/// Runs a UV edit on a mesh: as a history node named node_type when history records, else into the mesh itself.
pub fn edit_mesh(g: &mut Graph, mesh: NodeId, node_type: &str, f: impl FnOnce(&mut Mesh)) -> CmdResult<Option<NodeId>> {
    write_uv_edit(g, mesh, node_type, |m| {
        let pins = pin_snapshot(m);
        f(m);
        restore_pins(m, &pins);
    })
}

// Explicit corner assignments replace coordinates even on pinned UVs. Pins constrain transforms.
fn write_uv_edit(g: &mut Graph, mesh: NodeId, node_type: &str, f: impl FnOnce(&mut Mesh)) -> CmdResult<Option<NodeId>> {
    g.evaluate();
    let Some(cage) = crate::modifiers::cage(g, mesh) else { fail!("{}: not a mesh", g.path(mesh)) };
    let before = (*cage).clone();
    let mut after = before.clone();
    f(&mut after);
    let edit = UvEdit::diff(&before, &after);
    // A projection makes its node even where the UVs come out as they were, so its settings can change them.
    if edit.uvs.is_empty() && edit.seams.is_empty() && !matches!(node_type, "polyPlanarProj" | "polyCylProj" | "polySphProj" | "polyAutoProj") {
        return Ok(None);
    }
    record_edit(g, mesh, node_type, edit)
}

/// Puts a UV edit into the mesh's history as a node of `node_type`, or into the mesh itself when it records none.
pub(crate) fn record_edit(g: &mut Graph, mesh: NodeId, node_type: &str, edit: UvEdit) -> CmdResult<Option<NodeId>> {
    if crate::history::can_record(g, mesh) {
        let t = types::find(node_type).unwrap();
        let (base, src) = crate::history::upstream(g, mesh)?;
        let h = g.create_node(&t, "", NO_NODE, true)?;
        g.set_value(plug(h, EDIT), PlugValue::Data(Some(Arc::new(edit))))?;
        g.disconnect(&base);
        g.connect(&src, &plug(h, IN), false)?;
        g.connect(&plug(h, OUT), &base, false)?;
        return Ok(Some(h));
    }
    let base = crate::mesh_edit::base_plug(g, mesh)?;
    let mut m = crate::mesh_edit::base_mesh(g, &base);
    edit.apply(&mut m);
    g.set_value(base, PlugValue::Mesh(Some(Arc::new(m))))?;
    Ok(None)
}

// ---------------------------------------------------------------------------------------------------------------------
// Targets

/// What a UV command works on, per mesh shape: faces, edges and maps named, or the whole mesh.
#[derive(Default, Debug, Clone)]
pub struct Target {
    pub faces: Vec<Index>,
    pub edges: Vec<Index>,
    pub maps: Vec<Index>,
    pub whole: bool,
}

fn parse_ids(s: &str) -> Option<Vec<Index>> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let part = part.trim();
        if part == "*" {
            return None;
        }
        match part.split_once(':') {
            Some((a, b)) => {
                let (a, b) = (a.trim().parse::<Index>().ok()?, b.trim().parse::<Index>().ok()?);
                out.extend(a.min(b)..=a.max(b));
            }
            None => out.push(part.parse().ok()?),
        }
    }
    Some(out)
}

pub fn targets(s: &mut Session, a: &Args, cmd: &str) -> CmdResult<BTreeMap<NodeId, Target>> {
    let g = &mut s.graph;
    let mut out: BTreeMap<NodeId, Target> = BTreeMap::new();
    let named = a.named();
    if named.is_empty() {
        let mode = components::mode(g);
        if mode == ComponentMode::Object {
            for id in g.selection().to_vec() {
                if let Some(m) = components::as_mesh(g, id) {
                    out.entry(m).or_default().whole = true;
                }
            }
        } else {
            for (node, ids) in components::selected_all(g, mode).clone() {
                let Some(m) = components::as_mesh(g, node) else { continue };
                let t = out.entry(m).or_default();
                match mode {
                    ComponentMode::Face => t.faces.extend(ids),
                    ComponentMode::Edge => t.edges.extend(ids),
                    ComponentMode::Uv => t.maps.extend(ids),
                    ComponentMode::VertexFace => {
                        if let Some(cage) = crate::modifiers::cage(g, m) {
                            let tp = topo(&cage);
                            for c in ids {
                                if let Some(mp) = tp.corner_map.get(c as usize).copied() {
                                    if mp != INVALID {
                                        t.maps.push(mp);
                                    }
                                }
                            }
                        }
                    }
                    ComponentMode::Vertex | ComponentMode::Object => {
                        // Vertices: every map at those points.
                        if let Some(cage) = crate::modifiers::cage(g, m) {
                            let tp = topo(&cage);
                            for (c, &mp) in tp.corner_map.iter().enumerate() {
                                if mp != INVALID && ids.contains(&cage.corner_point(c as Index)) {
                                    t.maps.push(mp);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for name in named {
        let (obj, comp) = match name.rfind('.') {
            Some(d) if name.ends_with(']') => (&name[..d], Some(&name[d + 1..])),
            _ => (name.as_str(), None),
        };
        let Some(id) = g.find(obj)? else { fail!("{cmd}: no object named {obj}") };
        let Some(m) = components::as_mesh(g, id) else { fail!("{cmd}: {obj} is not a mesh") };
        let t = out.entry(m).or_default();
        match comp {
            None => t.whole = true,
            Some(c) => {
                let open = c.find('[').unwrap_or(c.len());
                let kind = &c[..open];
                let ids = parse_ids(c[open..].trim_start_matches('[').trim_end_matches(']'));
                let Some(ids) = ids else {
                    t.whole = true;
                    continue;
                };
                match kind {
                    "f" => t.faces.extend(ids),
                    "e" => t.edges.extend(ids),
                    "map" => t.maps.extend(ids),
                    "vtx" => {
                        if let Some(cage) = crate::modifiers::cage(g, m) {
                            let tp = topo(&cage);
                            for (c, &mp) in tp.corner_map.iter().enumerate() {
                                if mp != INVALID && ids.contains(&cage.corner_point(c as Index)) {
                                    t.maps.push(mp);
                                }
                            }
                        }
                    }
                    _ => fail!("{cmd}: can't work on {name}"),
                }
            }
        }
    }
    if out.is_empty() {
        fail!("{cmd}: select meshes, faces, edges or UVs");
    }
    for t in out.values_mut() {
        for v in [&mut t.faces, &mut t.edges, &mut t.maps] {
            v.sort_unstable();
            v.dedup();
        }
    }
    Ok(out)
}

/// The faces a target covers: named faces, faces of named edges and maps, or all.
pub(crate) fn target_faces(m: &Mesh, t: &Target, tp: &UvTopo) -> Vec<Index> {
    if t.whole {
        return all_faces(m);
    }
    let mut f = t.faces.clone();
    for &e in &t.edges {
        if !m.edge_valid(e) {
            continue;
        }
        let c0 = m.edge_corner(e);
        let mut c = c0;
        loop {
            f.push(m.corner_face(c));
            c = m.corner_radial(c);
            if c == c0 || c == INVALID {
                break;
            }
        }
    }
    for &mp in &t.maps {
        for &c in tp.maps.get(mp as usize).map(Vec::as_slice).unwrap_or(&[]) {
            f.push(m.corner_face(c));
        }
    }
    f.sort_unstable();
    f.dedup();
    f
}

/// The edges a target names, the edges with both ends' UVs among its maps, or the edges of its faces.
pub(crate) fn target_edges(m: &Mesh, t: &Target, tp: &UvTopo) -> Vec<Index> {
    if !t.edges.is_empty() {
        return t.edges.clone();
    }
    if !t.maps.is_empty() && t.faces.is_empty() && !t.whole {
        let sel: std::collections::HashSet<Index> = t.maps.iter().copied().collect();
        let mut out: Vec<Index> = (0..m.corner_capacity())
            .filter(|&c| m.corner_valid(c) && m.face_valid(m.corner_face(c)))
            .filter(|&c| sel.contains(&tp.corner_map[c as usize]) && sel.contains(&tp.corner_map[m.corner_next(c) as usize]))
            .map(|c| m.corner_edge(c))
            .collect();
        out.sort_unstable();
        out.dedup();
        return out;
    }
    let faces = if t.whole { all_faces(m) } else { t.faces.clone() };
    let mut e: Vec<Index> = faces.iter().flat_map(|&f| m.face_corners(f)).map(|c| m.corner_edge(c)).collect();
    e.sort_unstable();
    e.dedup();
    e
}

// ---------------------------------------------------------------------------------------------------------------------
// Commands

type Cmd = CommandDef<Session>;

fn f(name: &str, short: &str, ty: ArgType, def: Value, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, def, doc)
}

pub(crate) fn each(s: &mut Session, a: &Args, cmd: &str, label: &str, node_type: &str, mut run: impl FnMut(&mut Mesh, &Target, &UvTopo)) -> CmdResult {
    let targets = targets(s, a, cmd)?;
    let g = &mut s.graph;
    g.open_chunk(label);
    let mut made = Vec::new();
    let r = (|| -> CmdResult<()> {
        for (mesh, t) in targets {
            let r = edit_mesh(g, mesh, node_type, |m| {
                let tp = topo(m);
                run(m, &t, &tp);
            })?;
            if let Some(h) = r {
                made.push(json!(g.path(h)));
            }
        }
        Ok(())
    })();
    g.close_chunk();
    r?;
    Ok(Value::Array(made))
}

/// Like [`each`], with the global soft-selection seeds gathered across every target before any of them is edited.
pub(crate) fn each_with_soft_seeds(
    s: &mut Session,
    a: &Args,
    cmd: &str,
    label: &str,
    node_type: &str,
    mut run: impl FnMut(&mut Mesh, &Target, &UvTopo, &[DVec2]),
) -> CmdResult {
    let targets = targets(s, a, cmd)?;
    let seeds = global_soft_seeds(&mut s.graph, &targets);
    let g = &mut s.graph;
    g.open_chunk(label);
    let mut made = Vec::new();
    let r = (|| -> CmdResult<()> {
        for (mesh, t) in targets {
            let r = edit_mesh(g, mesh, node_type, |m| {
                let tp = topo(m);
                run(m, &t, &tp, &seeds);
            })?;
            if let Some(h) = r {
                made.push(json!(g.path(h)));
            }
        }
        Ok(())
    })();
    g.close_chunk();
    r?;
    Ok(Value::Array(made))
}

/// The meshes polyProjection works on: those named (by their faces or whole), else the selection's.
fn projection_meshes(s: &mut Session, a: &Args) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let names = if a.named().is_empty() { s.run("ls", json!({"selection": true})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|x| x.as_str().map(str::to_string)).collect() } else { a.named() };
    for n in names {
        let obj = n.split('.').next().unwrap_or(&n).to_string();
        if !out.contains(&obj) {
            out.push(obj);
        }
    }
    out
}

/// Object paths for the meshes a command targets, for switching UV sets around the edit.
pub(crate) fn target_object_names(s: &mut Session, a: &Args, cmd: &str) -> CmdResult<Vec<String>> {
    let ids: Vec<NodeId> = targets(s, a, cmd)?.keys().copied().collect();
    let g = &s.graph;
    Ok(ids.into_iter().map(|m| crate::components::display_path(g, crate::dag::transform_of(g, m))).collect())
}

/// Makes the options' uvSetName current on each named mesh, creating it empty with -createNewMap when missing.
/// Returns what to restore afterwards. No uvSetName: nothing changes.
pub(crate) fn enter_named_uv_set(s: &mut Session, a: &Args, cmd: &str, names: &[String]) -> CmdResult<Vec<(String, String)>> {
    let Some(set) = a.get("uvSetName").and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_string) else {
        return Ok(Vec::new());
    };
    let create = a.bool("createNewMap");
    // Check every target before switching any of them, so a missing set cannot leave earlier meshes on a new set.
    let mut states = Vec::with_capacity(names.len());
    for name in names {
        let have = s.run("polyUVSet", json!({"args": [name], "query": true, "queried": ["allUVSets"]})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let has_set = have.iter().any(|h| h.as_str() == Some(set.as_str()));
        if !has_set && !create {
            fail!("{cmd}: {name} has no UV set {set}");
        }
        let cur = s.run("polyUVSet", json!({"args": [name], "query": true, "queried": ["currentUVSet"]})).ok().and_then(|v| v.as_array().and_then(|x| x.first().cloned())).and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        states.push((name.clone(), has_set, cur));
    }
    let mut restore = Vec::new();
    let result = (|| -> CmdResult<()> {
        for (name, has_set, cur) in states {
            if !has_set {
                s.run("polyUVSet", json!({"args": [name], "create": true, "uvSet": set}))?;
            }
            if cur != set {
                s.run("polyUVSet", json!({"args": [name], "currentUVSet": true, "uvSet": set}))?;
                restore.push((name, cur));
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        leave_named_uv_set(s, restore);
        return Err(e);
    }
    Ok(restore)
}

pub(crate) fn leave_named_uv_set(s: &mut Session, restore: Vec<(String, String)>) {
    for (name, cur) in restore {
        let _ = s.run("polyUVSet", json!({"args": [name], "currentUVSet": true, "uvSet": cur}));
    }
}

fn polyprojection_run(s: &mut Session, a: &Args, ty: Projection) -> CmdResult {
    let md = a.string("mapDirection", "b").to_lowercase();
    if ty == Projection::Planar && (md == "c" || md == "n") {
        return project_along(s, a, &md);
    }

                let axis = match md.as_str() {
                    "x" => ProjectAxis::X,
                    "y" => ProjectAxis::Y,
                    "z" => ProjectAxis::Z,
                    _ => ProjectAxis::BestFit,
                };
                let node = match ty {
                    Projection::Cylindrical => "polyCylProj",
                    Projection::Spherical => "polySphProj",
                    _ => "polyPlanarProj",
                };
                let mut fits: Vec<(Vec<Index>, Option<ProjectFrame>)> = Vec::new();
                let made = each(s, a, "polyProjection", "Projection", node, |m, t, tp| {
                    let faces = target_faces(m, t, tp);
                    let opts = ProjectOptions { ty, axis, normalize: true, mark_seams: true, keep_seams: false, ..Default::default() };
                    let fr = project(m, &faces, UV, &opts);
                    fits.push((faces, fr));
                })?;
                for (name, (faces, fr)) in made.as_array().into_iter().flatten().zip(fits) {
                    if let Some(fr) = fr {
                        if let Some(n) = name.as_str().and_then(|n| s.graph.find(n).ok().flatten()) {
                            set_projection_frame(&mut s.graph, n, ty, fr, &faces)?;
                        }
                    }
                }
    Ok(made)
}

/// Planar UVs seen along a direction: the camera's view (-md c), or the faces' mean normal (-md n), the view's right and
/// up (or world up's) as U and V, fitted into 0 to 1 keeping proportions.
fn project_along(s: &mut Session, a: &Args, md: &str) -> CmdResult {
    let targets = targets(s, a, "polyProjection")?;
    let mut frames: Vec<Option<(DVec3, DVec3)>> = Vec::new();
    let cam = if md == "c" {
        let name = a.string("camera", "persp");
        let Some(id) = s.graph.find(&name).ok().flatten() else { fail!("polyProjection: no camera {name}") };
        let t = crate::dag::transform_of(&s.graph, id);
        Some(crate::rig::world(&mut s.graph, t))
    } else {
        None
    };
    for (&mesh, _) in &targets {
        frames.push(cam.map(|cw| {
            // The camera's right and up in the mesh's own space.
            let t = crate::dag::transform_of(&s.graph, mesh);
            let inv = crate::rig::world(&mut s.graph, t).inverse();
            let r = inv.transform_vector3(cw.x_axis.truncate()).normalize_or_zero();
            let u = inv.transform_vector3(cw.y_axis.truncate()).normalize_or_zero();
            (r, u)
        }));
    }
    let mut at = 0;
    let mut fits: Vec<(Vec<Index>, ProjectFrame)> = Vec::new();
    let made = each(s, a, "polyProjection", "Projection", "polyPlanarProj", |m, t, tp| {
        let faces = target_faces(m, t, tp);
        let frame = frames.get(at).copied().flatten();
        at += 1;
        let (right, up) = match frame {
            Some(f) => f,
            None => {
                let mut n = DVec3::ZERO;
                for &f in &faces {
                    n += m.face_area_vector(f);
                }
                let n = n.try_normalize().unwrap_or(DVec3::Y);
                let world_up = if n.y.abs() > 0.99 { DVec3::Z } else { DVec3::Y };
                let r = world_up.cross(n).normalize();
                (r, n.cross(r))
            }
        };
        let corners: Vec<Index> = faces.iter().flat_map(|&f| m.face_corners(f)).collect();
        let pts: Vec<DVec2> = corners.iter().map(|&c| {
            let p = m.position(m.corner_point(c));
            DVec2::new(p.dot(right), p.dot(up))
        }).collect();
        let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
        for p in &pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let span = (hi - lo).max(DVec2::splat(1e-9));
        let size = span.max_element().max(1e-12);
        let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
        for (&c, p) in corners.iter().zip(&pts) {
            let q = (*p - lo) / size;
            layer[c as usize] = [q.x as f32, q.y as f32];
        }
        // The same projection as a frame the handles can move: X right, Y up, Z normal.
        let normal = right.cross(up).try_normalize().unwrap_or(DVec3::Z);
        let center = right * (lo.x + span.x * 0.5) + up * (lo.y + span.y * 0.5);
        let fr = ProjectFrame {
            center,
            axes: glam::DMat3::from_cols(right, up, normal),
            width: span.x,
            height: span.y,
            depth: span.max_element(),
            radius: span.max_element() * 0.5,
            ..Default::default()
        };
        fits.push((faces.clone(), fr));
        // One shell: the faces' inner edges joined, the edges round them cut.
        let inside: std::collections::BTreeSet<Index> = faces.iter().copied().collect();
        let (mut inner, mut outer) = (Vec::new(), Vec::new());
        for &f in &faces {
            for c in m.face_corners(f) {
                let e = m.corner_edge(c);
                let mut all_in = true;
                m.for_each_edge_corner(e, |k| all_in &= inside.contains(&m.corner_face(k)));
                if all_in { inner.push(e) } else { outer.push(e) }
            }
        }
        cut(m, &outer);
        let seam = m.edge_attrs_mut().get_or_add::<bool>(SEAM);
        for e in inner {
            if let Some(x) = seam.get_mut(e as usize) {
                *x = false;
            }
        }
    })?;
    for (name, (faces, fr)) in made.as_array().into_iter().flatten().zip(fits) {
        if let Some(n) = name.as_str().and_then(|n| s.graph.find(n).ok().flatten()) {
            set_projection_frame(&mut s.graph, n, Projection::Planar, fr, &faces)?;
        }
    }
    Ok(made)
}

pub fn register(c: &mut Commands<Session>) {
    register_types();

    c.register(
        Cmd::new(
            "setMeshUVs",
            "Set the UV of every face corner of a mesh at once, face by face in order: -u and -v, one number per corner. One \
             polyTweakUV history node.",
            |s, a| {
                let names = a.named();
                let Some(name) = names.first() else { fail!("setMeshUVs: name a mesh") };
                let g = &mut s.graph;
                let id = crate::rig::find(g, name, "setMeshUVs")?;
                let Some(mesh) = components::as_mesh(g, id) else { fail!("setMeshUVs: {name} is not a mesh") };
                let list = |k: &str| -> Vec<f64> { a.get(k).and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_f64).collect()).unwrap_or_default() };
                let (us, vs) = (list("u"), list("v"));
                if us.len() != vs.len() {
                    fail!("setMeshUVs: {} u values and {} v values", us.len(), vs.len());
                }
                let mut bad = None;
                write_uv_edit(g, mesh, "polyTweakUV", |m| {
                    let corners: Vec<Index> = all_faces(m).into_iter().flat_map(|f| m.face_corners(f)).collect();
                    if corners.len() != us.len() {
                        bad = Some(corners.len());
                        return;
                    }
                    let layer = m.corner_attrs_mut().get_or_add::<[f32; 2]>(UV);
                    for (i, c) in corners.into_iter().enumerate() {
                        layer[c as usize] = [us[i] as f32, vs[i] as f32];
                    }
                })?;
                if let Some(n) = bad {
                    fail!("setMeshUVs: {name} has {n} face corners, got {}", us.len());
                }
                Ok(json!(us.len()))
            },
        )
        .positional("a mesh")
        .flag(f("u", "", ArgType::List, Value::Null, "U per face corner."))
        .flag(f("v", "", ArgType::List, Value::Null, "V per face corner.")),
    );

    c.register(
        Cmd::new(
            "polyProjection",
            "Project UVs of the selected faces (or meshes) through a plane, cylinder or sphere. -md picks the plane's axis \
             (x, y, z) or b for best fit.",
            |s, a| {
                let ty = match a.string("type", "planar").to_lowercase().as_str() {
                    "planar" => Projection::Planar,
                    "cylindrical" => Projection::Cylindrical,
                    "spherical" => Projection::Spherical,
                    t => fail!("polyProjection: type {t} is not planar, cylindrical or spherical"),
                };
                // -uvSetName: the projection goes into that set, made first with -createNewMap when the mesh lacks it;
                // the current set is put back afterwards.
                let names = projection_meshes(s, a);
                let restore = enter_named_uv_set(s, a, "polyProjection", &names)?;
                let result = polyprojection_run(s, a, ty);
                leave_named_uv_set(s, restore);
                let made = result?;
                // The manipulator's place and the UVs' placement, on each node made.
                for node in made.as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
                    for (flag, attr) in [
                        ("projectionCenterX", "projectionCenterX"), ("projectionCenterY", "projectionCenterY"), ("projectionCenterZ", "projectionCenterZ"),
                        ("rotateX", "rotateX"), ("rotateY", "rotateY"), ("rotateZ", "rotateZ"),
                        ("imageCenterX", "imageCenterX"), ("imageCenterY", "imageCenterY"), ("imageScaleU", "imageScaleX"), ("imageScaleV", "imageScaleY"),
                        ("projectionScaleU", "projectionWidth"), ("projectionScaleV", "projectionHeight"), ("rotationAngle", "rotationAngle"),
                    ] {
                        if let Some(v) = a.get(flag).and_then(Value::as_f64) {
                            let plug = format!("{node}.{attr}");
                            if s.graph.plug(&plug).is_ok() {
                                s.run("setAttr", json!({"args": [plug, v]}))?;
                            }
                        }
                    }
                }
                Ok(made)
            },
        )
        .positional("faces or meshes")
        .flag(f("type", "t", ArgType::String, Value::Null, "planar, cylindrical or spherical."))
        .flag(f("mapDirection", "md", ArgType::String, Value::Null, "x, y, z, b (best plane), c (through the camera, -cam) or n (along the faces' normals)."))
        .flag(f("camera", "cam", ArgType::String, Value::Null, "The camera -md c projects through (persp)."))
        .flag(f("constructionHistory", "ch", ArgType::Bool, Value::Null, "Accepted for existing scripts."))
        .flag(f("uvSetName", "uvs", ArgType::String, Value::Null, "The UV set projected into."))
        .flag(f("createNewMap", "cm", ArgType::Bool, Value::Null, "Make the -uvs set when the mesh lacks it."))
        .flag(f("insertBeforeDeformers", "ibd", ArgType::Bool, Value::Null, "Before or after the deformers: accepted; the projection goes where Aztek's history puts it."))
        .flag(f("keepImageRatio", "kir", ArgType::Bool, Value::Null, "Planar: the same scale in U and V, as the fit does."))
        .flag(f("smartFit", "sf", ArgType::Bool, Value::Null, "Cylindrical and spherical: the manipulator fitted to the object, as the fit does."))
        .flag(f("seamCorrect", "sc", ArgType::Bool, Value::Null, "Accepted: the seam is cut where the projection wraps."))
        .flag(f("imageCenterX", "icx", ArgType::Float, Value::Null, "U offset of the projected UVs."))
        .flag(f("imageCenterY", "icy", ArgType::Float, Value::Null, "V offset of the projected UVs."))
        .flag(f("imageScaleU", "isu", ArgType::Float, Value::Null, "U scale of the projected UVs."))
        .flag(f("imageScaleV", "isv", ArgType::Float, Value::Null, "V scale of the projected UVs."))
        .flag(f("projectionCenterX", "pcx", ArgType::Float, Value::Null, "The manipulator's centre."))
        .flag(f("projectionCenterY", "pcy", ArgType::Float, Value::Null, "The manipulator's centre."))
        .flag(f("projectionCenterZ", "pcz", ArgType::Float, Value::Null, "The manipulator's centre."))
        .flag(f("projectionScaleU", "psu", ArgType::Float, Value::Null, "The manipulator's width."))
        .flag(f("projectionScaleV", "psv", ArgType::Float, Value::Null, "The manipulator's height."))
        .flag(f("rotateX", "rx", ArgType::Float, Value::Null, "The manipulator's rotation."))
        .flag(f("rotateY", "ry", ArgType::Float, Value::Null, "The manipulator's rotation."))
        .flag(f("rotateZ", "rz", ArgType::Float, Value::Null, "The manipulator's rotation."))
        .flag(f("rotationAngle", "ra", ArgType::Float, Value::Null, "The UVs' rotation in UV space.")),
    );
    // The reference's commands for each kind: polyProjection of that type, making polyPlanarProj, polyCylProj or polySphProj.
    for (name, ty) in [("polyPlanarProjection", "planar"), ("polyCylindricalProjection", "cylindrical"), ("polySphericalProjection", "spherical")] {
        if let Some(mut cmd) = c.find("polyProjection").cloned() {
            let run = cmd.run.clone();
            cmd.name = name.to_string();
            cmd.doc = format!("Project UVs through a {ty} projection: polyProjection -t {ty}.");
            cmd.flags.retain(|fl| fl.name != "type");
            cmd.run = Arc::new(move |s: &mut Session, a: &Args| {
                let mut b = a.clone();
                b.flags.insert("type".into(), json!(ty));
                run(s, &b)
            });
            c.register(cmd);
        }
    }

    c.register(
        Cmd::new(
            "polyAutoProjection",
            "Project UVs from several planes (3, 4, 5, 6, 8 or 12), each face from the one it faces most, then lay the shells out in 0 to 1.",
            |s, a| {
                if let Some(r) = crate::history_qe::qe(s, a, "polyAutoProjection", &["polyAutoProj"], &[]) {
                    // An edit projects again from the settings: the state no longer matches what was fitted.
                    return r;
                }
                let mut jobs: Vec<(Vec<Index>, AutoOptions)> = Vec::new();
                let meshes: Vec<NodeId> = targets(s, a, "polyAutoProjection")?.keys().copied().collect();
                let names: Vec<String> = {
                    let g = &s.graph;
                    meshes.iter().map(|&m| crate::components::display_path(g, crate::dag::transform_of(g, m))).collect()
                };
                let restore = enter_named_uv_set(s, a, "polyAutoProjection", &names)?;
                let result = (|| -> CmdResult<Value> {
                    let mut worlds: BTreeMap<NodeId, glam::DMat4> = BTreeMap::new();
                    for &m in &meshes {
                        let tr = crate::dag::transform_of(&s.graph, m);
                        worlds.insert(m, crate::rig::world(&mut s.graph, tr));
                    }
                    let mut order = worlds.values().copied().collect::<Vec<_>>().into_iter();
                    let made = each(s, a, "polyAutoProjection", "Automatic Projection", "polyAutoProj", |m, t, tp| {
                        let faces = target_faces(m, t, tp);
                        let o = auto_options_of(a, order.next().unwrap_or(glam::DMat4::IDENTITY));
                        auto_project(m, &faces, &o);
                        jobs.push((faces, o));
                    })?;
                    for (name, (faces, o)) in made.as_array().into_iter().flatten().zip(jobs) {
                        if let Some(n) = name.as_str().and_then(|n| s.graph.find(n).ok().flatten()) {
                            set_auto_attrs(&mut s.graph, n, &o, &faces)?;
                            crate::history_qe::apply_common(&mut s.graph, n, a)?;
                        }
                    }
                    Ok(made)
                })();
                leave_named_uv_set(s, restore);
                result
            },
        )
        .positional("faces or meshes; the polyAutoProj node or the mesh with -q and -e")
        .flag(f("planes", "p", ArgType::Int, Value::Null, "How many planes project: 3, 4, 5, 6 (the default), 8 or 12."))
        .flag(f("layout", "l", ArgType::Int, Value::Null, "How the pieces are laid out: 0 not at all, 1 along U, 2 into a square (the default)."))
        .flag(f("layoutMethod", "lm", ArgType::Int, Value::Null, "0 block stacking, 1 shape stacking."))
        .flag(f("optimize", "o", ArgType::Int, Value::Null, "0 each face to its best plane, 1 fewer pieces (the default)."))
        .flag(f("percentageSpace", "ps", ArgType::Float, Value::Null, "With layout 2: space round each piece, percent of the square, 5 at most (0.2)."))
        .flag(f("projectBothDirections", "pb", ArgType::Bool, Value::Null, "Opposite faces share a plane, mirrored (off)."))
        .flag(f("scaleMode", "sc", ArgType::Int, Value::Null, "After: 0 no scaling, 1 uniform to fit the unit square (the default), 2 each way to fit it."))
        .flag(f("skipIntersect", "si", ArgType::Bool, Value::Null, "Don't test the pieces for overlapping themselves (off)."))
        .flag(f("worldSpace", "ws", ArgType::Bool, Value::Null, "Faces by their world-space normals and places (off: object space)."))
        .flag(f("pivot", "pvt", ArgType::Vec3, Value::Null, "The pivot the projection turns and scales about (0 0 0)."))
        .flag(f("pivotX", "pvx", ArgType::Float, Value::Null, "The pivot's X."))
        .flag(f("pivotY", "pvy", ArgType::Float, Value::Null, "The pivot's Y."))
        .flag(f("pivotZ", "pvz", ArgType::Float, Value::Null, "The pivot's Z."))
        .flag(f("rotate", "ro", ArgType::Vec3, Value::Null, "How the planes are turned, degrees (0 0 0)."))
        .flag(f("rotateX", "rx", ArgType::Float, Value::Null, "Turned about X."))
        .flag(f("rotateY", "ry", ArgType::Float, Value::Null, "Turned about Y."))
        .flag(f("rotateZ", "rz", ArgType::Float, Value::Null, "Turned about Z."))
        .flag(f("scale", "s", ArgType::Vec3, Value::Null, "How the projection is scaled (1 1 1)."))
        .flag(f("scaleX", "sx", ArgType::Float, Value::Null, "Its scale in X."))
        .flag(f("scaleY", "sy", ArgType::Float, Value::Null, "Its scale in Y."))
        .flag(f("scaleZ", "sz", ArgType::Float, Value::Null, "Its scale in Z."))
        .flag(f("translate", "t", ArgType::Vec3, Value::Null, "Where the projection is moved (0 0 0)."))
        .flag(f("translateX", "tx", ArgType::Float, Value::Null, "Moved in X."))
        .flag(f("translateY", "ty", ArgType::Float, Value::Null, "Moved in Y."))
        .flag(f("translateZ", "tz", ArgType::Float, Value::Null, "Moved in Z."))
        .flag(f("insertBeforeDeformers", "ibd", ArgType::Any, Value::Null, "Accepted for existing scripts."))
        .flag(f("createNewMap", "cm", ArgType::Any, Value::Null, "Make the -uvs set when the mesh lacks it."))
        .flag(f("uvSetName", "uvs", ArgType::String, Value::Null, "The UV set projected into."))
        .flag(f("loadProjection", "lp", ArgType::Bool, Value::Null, "Load a projection object's settings (accepted)."))
        .flag(f("projectionObject", "po", ArgType::String, Value::Null, "The projection object to load from."))
        .flag(f("constructionHistory", "ch", ArgType::Any, Value::Null, "Keep the polyAutoProj node (on by default)."))
        .flag(f("caching", "cch", ArgType::Bool, Value::Null, "The node's caching."))
        .flag(f("nodeState", "nds", ArgType::Int, Value::Null, "The node's state: 0 normal, 1 has no effect, 2 blocking."))
        .flag(f("query", "q", ArgType::Bool, Value::Null, "Query mode: answer the flags named from the node."))
        .flag(f("edit", "e", ArgType::Bool, Value::Null, "Edit mode: change the node's settings, projecting again."))
        .flag(f("queried", "", ArgType::List, Value::Null, "Flags asked about in query mode."))
        .flag(f("name", "n", ArgType::String, Value::Null, "Accepted for existing scripts.")),
    );

    c.register(
        Cmd::new(
            "u3dUnfold",
            "Unfold: flatten the UV shells of the selection with the least stretch (SLIM, as Blender's Minimum Stretch), keeping each shell's place and size; pinned UVs hold. -ite more passes, -p packs the shells into 0 to 1 after, -method minimumStretch, conformal (LSCM) or boundaryFirst (BFF). The solver lets no triangle flip.",
            |s, a| {
                let o = UnfoldOpts { method: unfold_method(a), iterations: 12 * a.int("iterations", 1).max(1) as i32, ..Default::default() };
                let pack = a.get("pack").is_some_and(|v| v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0));
                each(s, a, "u3dUnfold", "Unfold", "Unfold3DUnfold", |m, t, tp| {
                    // Flatten the whole shells the selection lies on; the unselected UVs stay pinned so the
                    // selection is not cut off the main shell.
                    let (faces, unselected) = shell_selection(m, t, tp);
                    let mut o = o.clone();
                    o.pinned = unselected;
                    unfold_with(m, &faces, &o);
                    if pack {
                        let tp = topo(m);
                        let shells: Vec<Index> = shells_of(&tp, &faces).concat();
                        layout(m, &shells, 0.0078, true);
                    }
                })
            },
        )
        .positional("faces, UVs or meshes")
        .flag(f("iterations", "ite", ArgType::Int, Value::Null, "More passes of the solver: each is twelve."))
        .flag(f("pack", "p", ArgType::Int, Value::Null, "Pack the shells into 0 to 1 after."))
        .flag(f("method", "m", ArgType::String, Value::Null, "minimumStretch (the default), conformal or boundaryFirst."))
        .flag(f("borderintersection", "bi", ArgType::Int, Value::Null, "Accepted for existing scripts."))
        .flag(f("triangleflip", "tf", ArgType::Int, Value::Null, "Accepted for existing scripts.")),
    );

    c.register(
        Cmd::new(
            "unfold",
            "The reference's legacy Unfold: flatten UV shells, -ps holding the selected UVs where they are, -pub their borders; -i the solver's passes. The rest of its flags are accepted; the solver is Unfold's.",
            |s, a| {
                let pin_selected = a.get("pinSelected").is_some_and(|v| v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0));
                let pin_border = a.get("pinUvBorder").is_some_and(|v| v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0));
                let iterations = 12 * (a.int("iterations", 5000) / 1000).clamp(1, 10) as i32;
                let axis = a.int("optimizeAxis", 0).clamp(0, 2);
                let to_shells = a.get("applyToShell").is_some_and(|v| v.as_bool().unwrap_or(v.as_i64().unwrap_or(0) != 0));
                each(s, a, "unfold", "Unfold", "Unfold3DUnfold", |m, t, tp| {
                    let mut o = UnfoldOpts {
                        iterations,
                        pin_border,
                        axis: match axis {
                            1 => Some(0),
                            2 => Some(1),
                            _ => None,
                        },
                        ..Default::default()
                    };
                    if pin_selected {
                        o.pinned = selected_corners(m, t, tp);
                    }
                    let selected_faces = target_faces(m, t, tp);
                    // Work on the whole shells the selection lies on: a chart clipped to the selection would cut it
                    // off the main shell. -applyToShell also takes the shells with pinned UVs.
                    let mut faces: Vec<Index> = shells_of(tp, &selected_faces).concat();
                    if to_shells {
                        let pin = m.corner_attrs().get::<f32>("uvPin");
                        let pinned: Vec<Index> = (0..m.face_capacity())
                            .filter(|&f| m.face_valid(f) && m.face_corners(f).iter().any(|&c| pin.get(c as usize).is_some_and(|&p| p > 0.5)))
                            .collect();
                        faces.extend(shells_of(tp, &pinned).concat());
                    }
                    faces.sort_unstable();
                    faces.dedup();
                    if !pin_selected && !to_shells {
                        // Only the selected UVs move; the rest of each shell, and so the boundary, holds.
                        let selected = selected_corners(m, t, tp);
                        let fixed: HashSet<Index> = faces.iter().flat_map(|&f| m.face_corners(f)).filter(|c| !selected.contains(c)).collect();
                        o.pinned.extend(fixed);
                    }
                    unfold_with(m, &faces, &o);
                })
            },
        )
        .positional("UVs, faces or meshes")
        .flag(f("iterations", "i", ArgType::Int, Value::Null, "The solver's passes: every thousand is twelve of Aztek's."))
        .flag(f("pinSelected", "ps", ArgType::Any, Value::Null, "The selected UVs stay where they are."))
        .flag(f("pinUvBorder", "pub", ArgType::Any, Value::Null, "Each shell's border stays where it is."))
        .flag(f("applyToShell", "as", ArgType::Bool, Value::Null, "Unfold whole shells: those with something selected or pinned."))
        .flag(f("stoppingThreshold", "ss", ArgType::Float, Value::Null, "Accepted for existing scripts."))
        .flag(f("globalBlend", "gb", ArgType::Float, Value::Null, "Accepted for existing scripts."))
        .flag(f("globalMethodBlend", "gmb", ArgType::Float, Value::Null, "Accepted for existing scripts."))
        .flag(f("areaWeight", "aw", ArgType::Float, Value::Null, "Accepted for existing scripts."))
        .flag(f("optimizeAxis", "oa", ArgType::Int, Value::Null, "0 unfolds along U and V, 1 along U alone, 2 along V alone."))
        .flag(f("useScale", "us", ArgType::Any, Value::Null, "Accepted for existing scripts."))
        .flag(f("scale", "s", ArgType::Float, Value::Null, "Accepted for existing scripts."))
        .flag(f("pinned", "pin", ArgType::Any, Value::Null, "Accepted for existing scripts."))
        .flag(f("constructionHistory", "ch", ArgType::Any, Value::Null, "Accepted for existing scripts.")),
    );

    c.register(
        Cmd::new(
            "u3dLayout",
            "Layout: pack the UV shells of the selection into -packBox (0 to 1 by default), over -tileU by -tileV UDIM \
             tiles when asked, -shellSpacing between shells and -tileMargin from the tile's edges (UV units; the UV \
             Toolkit turns pixels into them by the map size). -method unfold3D uses the packing search, legacy the \
             older row packer. -preScaleMode 1 sizes shells to 3D, 2 preserves their UV ratios, 0 leaves them. \
             -preRotateMode 0 off, 1 horizontal, 2 vertical, 3/4/5 X/Y/Z to V. -rotateStep, -rotateMin and \
             -rotateMax are the turn steps and range; 0 for the step or maximum keeps shells unturned. -translate \
             off keeps shells in place. -multiObject packs each selected object separately, overlapping, instead of \
             packing all selected objects together. -stackSimilar stacks similar shells; -fixNonManifold cleans \
             non-manifold geometry first. -resolution is the packing grid resolution and -mutations the packing \
             iterations. -layoutScaleMode 1 fills the region evenly, 2 in U and V apart, 0 not at all. \
             -tileAssignMode 0 shares shells out by area, 1 keeps each in the tile its centre is in.",
            |s, a| {
                let num = |n: &str| a.get(n).and_then(Value::as_f64);
                let mut p = Pack::default();
                p.spacing = num("shellSpacing").unwrap_or(0.0039).max(0.0);
                p.margin = num("tileMargin").unwrap_or(p.spacing).max(0.0);
                p.legacy = a.string("method", "unfold3D").eq_ignore_ascii_case("legacy");
                p.fix_non_manifold = a.bool("fixNonManifold");
                p.resolution = a.int("resolution", 256).clamp(1, 16384);
                p.iterations = a.int("mutations", 1).clamp(1, 64);
                p.separate_objects = a.bool("multiObject");
                p.stack_similar = a.bool("stackSimilar");
                p.pre_rotate = a.int("preRotateMode", 0).clamp(0, 5);
                p.rotate_step = num("rotateStep").unwrap_or(90.0);
                p.rotate_min = num("rotateMin").unwrap_or(0.0);
                p.rotate_max = num("rotateMax").unwrap_or(360.0);
                p.rotate = p.rotate_step != 0.0 && p.rotate_max != 0.0;
                p.translate = a.get("translate").is_none_or(|v| v.as_bool().unwrap_or(true));
                p.scale = a.int("layoutScaleMode", 1).clamp(0, 2);
                p.pre_scale = a.int("preScaleMode", 1).clamp(0, 2);
                p.assign = a.int("tileAssignMode", 0).clamp(0, 1);
                p.tiles = (a.int("tileU", 1).max(1) as u32, a.int("tileV", 1).max(1) as u32);
                if let Some(b) = a.get("packBox").and_then(Value::as_array) {
                    let n: Vec<f64> = b.iter().filter_map(Value::as_f64).collect();
                    if n.len() == 4 {
                        // Umin Umax Vmin Vmax.
                        p.region = (DVec2::new(n[0].min(n[1]), n[2].min(n[3])), DVec2::new(n[0].max(n[1]), n[2].max(n[3])));
                    }
                }
                u3d_layout_run(s, a, &p)
            },
        )
        .positional("faces, UVs or meshes")
        .flag(f("method", "mth", ArgType::String, Value::Null, "unfold3D (the packing search) or legacy (rows)."))
        .flag(f("fixNonManifold", "fnm", ArgType::Bool, Value::Null, "Clean non-manifold geometry before layout."))
        .flag(f("shellSpacing", "spc", ArgType::Float, Value::Null, "Space between shells, in UV units."))
        .flag(f("tileMargin", "mar", ArgType::Float, Value::Null, "Space from the tile's edges, in UV units."))
        .flag(f("packBox", "box", ArgType::List, Value::Null, "The region in the first tile: Umin Umax Vmin Vmax."))
        .flag(f("tileU", "u", ArgType::Int, Value::Null, "Tiles across."))
        .flag(f("tileV", "v", ArgType::Int, Value::Null, "Tiles up."))
        .flag(f("tileAssignMode", "ta", ArgType::Int, Value::Null, "0 shared out by area, 1 by each shell's centre."))
        .flag(f("layoutScaleMode", "ls", ArgType::Int, Value::Null, "0 off, 1 uniform, 2 non-uniform."))
        .flag(f("preScaleMode", "scl", ArgType::Int, Value::Null, "0 off, 1 to 3D sizes, 2 preserving UV ratios."))
        .flag(f("preRotateMode", "rot", ArgType::Int, Value::Null, "0 off, 1 horizontal, 2 vertical, 3/4/5 X/Y/Z to V."))
        .flag(f("rotateStep", "rst", ArgType::Float, Value::Null, "Turn step in degrees; 0 keeps shells unturned."))
        .flag(f("rotateMin", "rmn", ArgType::Float, Value::Null, "Minimum shell rotation, degrees."))
        .flag(f("rotateMax", "rmx", ArgType::Float, Value::Null, "Maximum shell rotation, degrees; 0 keeps shells unturned."))
        .flag(f("translate", "trs", ArgType::Bool, Value::Null, "Off: shells are not moved."))
        .flag(f("multiObject", "m", ArgType::Bool, Value::Null, "On: pack each selected object separately, overlapping."))
        .flag(f("stackSimilar", "ss", ArgType::Bool, Value::Null, "Stack similar shells on top of each other."))
        .flag(f("mutations", "mut", ArgType::Int, Value::Null, "Packing iterations: trials tried, best kept."))
        .flag(f("resolution", "res", ArgType::Int, Value::Null, "Packing grid resolution.")),
    );

    c.register(
        Cmd::new(
            "polyMapCut",
            "Cut UVs along the selected edges: each side gets its own UVs, splitting shells.",
            |s, a| {
                each(s, a, "polyMapCut", "Cut UV Edges", "polyMapCut", |m, t, tp| {
                    let e = target_edges(m, t, tp);
                    cut(m, &e);
                })
            },
        )
        .positional("edges"),
    );

    c.register(
        Cmd::new(
            "polyMapSew",
            "Sew UVs along the selected edges: the two sides meet halfway.",
            |s, a| {
                each(s, a, "polyMapSew", "Sew UV Edges", "polyMapSew", |m, t, tp| {
                    let e = target_edges(m, t, tp);
                    sew(m, &e);
                })
            },
        )
        .positional("edges"),
    );

    c.register(
        Cmd::new(
            "polyMapSewMove",
            "Move and Sew: the smaller shell moves onto the other along the selected edges, then they're sewn.",
            |s, a| {
                each(s, a, "polyMapSewMove", "Move and Sew UVs", "polyMapSewMove", |m, t, tp| {
                    let e = target_edges(m, t, tp);
                    move_and_sew(m, &e);
                })
            },
        )
        .positional("edges")
        .flag(f("nf", "nf", ArgType::Int, Value::Null, "Accepted for existing scripts."))
        .flag(f("lps", "lps", ArgType::Int, Value::Null, "Accepted for existing scripts.")),
    );

    c.register(
        Cmd::new(
            "polyEditUV",
            "Move (-u -v), scale (-su -sv) or turn (-a degrees) UVs about the pivot (-pu -pv). Relative by default; -r 0 \
             sets -u/-v. -q returns u, v of each UV.",
            |s, a| {
                if a.bool("query") {
                    // -q -u or -q -v: only that half of each UV.
                    let asked = |k: &str| a.get("queried").and_then(Value::as_array).is_some_and(|q| q.iter().any(|x| x == k));
                    let (only_u, only_v) = (asked("uValue") && !asked("vValue"), asked("vValue") && !asked("uValue"));
                    let targets = targets(s, a, "polyEditUV")?;
                    let mut out = Vec::new();
                    for (mesh, t) in targets {
                        let Some(m) = crate::modifiers::cage(&mut s.graph, mesh) else { continue };
                        let tp = topo(&m);
                        let uv = m.corner_attrs().get::<[f32; 2]>(UV);
                        let maps: Vec<Index> = if t.maps.is_empty() {
                            let mut v: Vec<Index> = corners_of(&m, &tp, &target_faces(&m, &t, &tp), &[]).iter().map(|&c| tp.corner_map[c as usize]).collect();
                            v.sort_unstable();
                            v.dedup();
                            v
                        } else {
                            t.maps.clone()
                        };
                        for mp in maps {
                            if let Some(&c) = tp.maps.get(mp as usize).and_then(|v| v.first()) {
                                let p = uv_of(uv, c);
                                if !only_v {
                                    out.push(json!(p.x));
                                }
                                if !only_u {
                                    out.push(json!(p.y));
                                }
                            }
                        }
                    }
                    return Ok(Value::Array(out));
                }
                let rel = a.get("relative").and_then(Value::as_bool).unwrap_or(true);
                let (u, v) = (a.get("uValue").and_then(Value::as_f64), a.get("vValue").and_then(Value::as_f64));
                // -scale and -rotation off leave out the scale and the turn; the turn is the angle by -rotateRatio.
                let use_scale = a.get("scale").and_then(Value::as_bool) != Some(false);
                let use_turn = a.get("rotation").and_then(Value::as_bool) != Some(false);
                let scale = if use_scale { DVec2::new(a.float("scaleU", 1.0), a.float("scaleV", 1.0)) } else { DVec2::ONE };
                let angle = if use_turn { a.float("angle", 0.0) * a.float("rotateRatio", 1.0) } else { 0.0 };
                let pivot = DVec2::new(a.float("pivotU", 0.0), a.float("pivotV", 0.0));
                let targets = targets(s, a, "polyEditUV")?;
                // Global falloff measures from every selected UV in the targets, across meshes.
                let global_seeds = global_soft_seeds(&mut s.graph, &targets);
                // Edit every target as one undo chunk; soft selection weights extend the affected corners around the
                // UV selection by the falloff curve and keep the whole weighted edit in one history node.
                let g = &mut s.graph;
                g.open_chunk("Edit UVs");
                let mut made = Vec::new();
                let r = (|| -> CmdResult<()> {
                    for (mesh, t) in targets {
                        let r = edit_mesh(g, mesh, "polyTweakUV", |m| {
                            let tp = topo(m);
                            let faces = if t.whole { all_faces(m) } else { t.faces.clone() };
                            let corners = corners_of(m, &tp, &faces, &t.maps);
                            let (affected, corner_w) = soft_corner_weights(m, &tp, &corners, &global_seeds);
                            if rel {
                                transform_weighted(m, &affected, Some(&corner_w), DVec2::new(u.unwrap_or(0.0), v.unwrap_or(0.0)), scale, angle, pivot);
                            } else {
                                set_uv_weighted(m, &affected, Some(&corner_w), u, v);
                                if scale != DVec2::ONE || angle != 0.0 {
                                    transform_weighted(m, &affected, Some(&corner_w), DVec2::ZERO, scale, angle, pivot);
                                }
                            }
                        })?;
                        if let Some(h) = r {
                            made.push(json!(g.path(h)));
                        }
                    }
                    Ok(())
                })();
                g.close_chunk();
                r?;
                Ok(Value::Array(made))
            },
        )
        .positional("UVs (pCube1.map[0:3]), faces or meshes")
        .flag(f("uValue", "u", ArgType::Float, Value::Null, "U offset (or value with -r 0)."))
        .flag(f("vValue", "v", ArgType::Float, Value::Null, "V offset (or value with -r 0)."))
        .flag(f("scale", "s", ArgType::Bool, Value::Null, "Use the scale values (on)."))
        .flag(f("rotation", "rot", ArgType::Bool, Value::Null, "Use the turn (on)."))
        .flag(f("rotateRatio", "rr", ArgType::Float, Value::Null, "The turn is -angle times this (1)."))
        .flag(f("uvSetName", "uvs", ArgType::String, Value::Null, "The UV set to edit (the current one)."))
        .flag(f("scaleU", "su", ArgType::Float, Value::Null, "Scale in U about the pivot."))
        .flag(f("scaleV", "sv", ArgType::Float, Value::Null, "Scale in V about the pivot."))
        .flag(f("angle", "a", ArgType::Float, Value::Null, "Turn, degrees, about the pivot."))
        .flag(f("pivotU", "pu", ArgType::Float, Value::Null, "Pivot U."))
        .flag(f("pivotV", "pv", ArgType::Float, Value::Null, "Pivot V."))
        .flag(f("relative", "r", ArgType::Bool, Value::Null, "Offsets (default) or values."))
        .flag(f("query", "q", ArgType::Bool, Value::Null, "Return u, v of each UV."))
        .flag(f("queried", "", ArgType::List, Value::Null, "Flags asked about in query mode.")),
    );

    c.register(
        Cmd::new(
            "polyNormalizeUV",
            "Fit UVs into 0 to 1: all together (-nt 1) or each shell on its own (-nt 0), keeping proportions unless -pa 0.",
            |s, a| {
                let each_shell = a.int("normalizeType", 1) == 0;
                let keep = a.get("preserveAspectRatio").and_then(Value::as_bool).unwrap_or(true);
                let dir = a.int("normalizeDirection", 0);
                each(s, a, "polyNormalizeUV", "Normalize UVs", "polyNormalizeUV", |m, t, tp| {
                    let faces = target_faces(m, t, tp);
                    let groups: Vec<Vec<Index>> = if each_shell { shells_of(tp, &faces) } else { vec![faces] };
                    for fs in groups {
                        let corners = corners_of(m, tp, &fs, &[]);
                        let (lo, hi) = bounds(m.corner_attrs().get::<[f32; 2]>(UV), &corners);
                        let size = hi - lo;
                        if size.x <= 0.0 && size.y <= 0.0 {
                            continue;
                        }
                        let mut sc = DVec2::new(1.0 / size.x.max(1e-12), 1.0 / size.y.max(1e-12));
                        let mut off = -lo;
                        match dir {
                            1 => {
                                sc.y = 1.0;
                                off.y = 0.0;
                            }
                            2 => {
                                sc.x = 1.0;
                                off.x = 0.0;
                            }
                            _ if keep => sc = DVec2::splat(sc.x.min(sc.y)),
                            _ => {}
                        }
                        transform(m, &corners, off, sc, 0.0, lo);
                        // pivot lo: v' = lo + (v - lo) * s - lo = (v - lo) * s
                    }
                })
            },
        )
        .positional("faces or meshes")
        .flag(f("normalizeType", "nt", ArgType::Int, Value::Null, "1 all together, 0 each shell."))
        .flag(f("normalizeDirection", "nd", ArgType::Int, Value::Null, "0 along U and V, 1 along U alone, 2 along V alone."))
        .flag(f("preserveAspectRatio", "pa", ArgType::Bool, Value::Null, "Keep proportions (default on).")),
    );

    c.register(
        Cmd::new(
            "polyFlipUV",
            "Mirror UVs across the middle of their bounds: -ft 0 horizontally (in U), 1 vertically.",
            |s, a| {
                let vertical = a.int("flipType", 0) == 1;
                let local = a.bool("local");
                each(s, a, "polyFlipUV", "Flip UVs", "polyFlipUV", |m, t, tp| {
                    let faces = if t.whole { all_faces(m) } else { t.faces.clone() };
                    let groups: Vec<Vec<Index>> = if local && t.maps.is_empty() { shells_of(tp, &faces) } else { vec![faces] };
                    for fs in groups {
                        let corners = corners_of(m, tp, &fs, &t.maps);
                        let (lo, hi) = bounds(m.corner_attrs().get::<[f32; 2]>(UV), &corners);
                        let c = (lo + hi) * 0.5;
                        let sc = if vertical { DVec2::new(1.0, -1.0) } else { DVec2::new(-1.0, 1.0) };
                        transform(m, &corners, DVec2::ZERO, sc, 0.0, c);
                    }
                })
            },
        )
        .positional("UVs, faces or meshes")
        .flag(f("flipType", "ft", ArgType::Int, Value::Null, "0 horizontal, 1 vertical."))
        .flag(f("local", "l", ArgType::Bool, Value::Null, "Each shell about its own middle.")),
    );

    c.register(
        Cmd::new(
            "polyRotateUVs",
            "Turn UVs about the middle of their bounds, degrees counterclockwise.",
            |s, a| {
                let angle = a.positional.first().and_then(Value::as_f64).unwrap_or(90.0);
                each(s, a, "polyRotateUVs", "Rotate UVs", "polyTweakUV", |m, t, tp| {
                    let faces = if t.whole { all_faces(m) } else { t.faces.clone() };
                    let corners = corners_of(m, tp, &faces, &t.maps);
                    let (lo, hi) = bounds(m.corner_attrs().get::<[f32; 2]>(UV), &corners);
                    transform(m, &corners, DVec2::ZERO, DVec2::ONE, angle, (lo + hi) * 0.5);
                })
            },
        )
        .positional("angle, then UVs, faces or meshes")
        .flag(f("allSelected", "all", ArgType::Bool, Value::Null, "The Rotate UVs option box passes it; the selected UVs are rotated either way.")),
    );
}

/// What the UV editor draws for a mesh: each map's UV, each face's maps, the edges where UVs split, shells.
pub fn editor_data(g: &mut Graph, mesh: NodeId) -> Option<Value> {
    let m = crate::modifiers::cage(g, mesh)?;
    let tp = topo(&m);
    let uv = m.corner_attrs().get::<[f32; 2]>(UV);
    let pin = m.corner_attrs().get::<f32>(PIN);
    let maps: Vec<Value> = tp.maps.iter().map(|cs| {
        let p = uv_of(uv, cs[0]);
        json!([p.x, p.y, m.corner_point(cs[0])])
    }).collect();
    // Pin weight per UV point and per face corner, for the editor's weighted gradient overlay.
    let pins: Vec<f32> = tp.maps.iter().map(|cs| {
        cs.iter().map(|&c| pin.get(c as usize).copied().unwrap_or(0.0)).fold(0.0f32, f32::max)
    }).collect();
    let mut faces = Vec::new();
    for f in 0..m.face_capacity() {
        if !m.face_valid(f) {
            continue;
        }
        let cs = m.face_corners(f);
        let ids: Vec<Index> = cs.iter().map(|&c| tp.corner_map[c as usize]).collect();
        let edges: Vec<Index> = cs.iter().map(|&c| m.corner_edge(c)).collect();
        let weights: Vec<f32> = cs.iter().map(|&c| pin.get(c as usize).copied().unwrap_or(0.0)).collect();
        faces.push(json!([f, tp.face_shell[f as usize], ids, edges, m.face_area(f), weights]));
    }
    let mut borders = Vec::new();
    for c in 0..m.corner_capacity() {
        if !m.corner_valid(c) || !m.face_valid(m.corner_face(c)) {
            continue;
        }
        let e = m.corner_edge(c);
        if tp.split[e as usize] {
            borders.push(json!([tp.corner_map[c as usize], tp.corner_map[m.corner_next(c) as usize], e]));
        }
    }
    Some(json!({"path": components::display_path(g, mesh), "maps": maps, "pins": pins, "faces": faces, "borders": borders, "shells": tp.shells.len(), "hasUVs": m.corner_attrs().has(UV)}))
}

pub fn is_uv_node(type_name: &str) -> bool {
    NODE_TYPES.iter().any(|(n, _)| *n == type_name)
}

/// polyEvaluate's UV questions about one mesh: `flag` is the long name asked, `what` the mesh's name for component lists.
pub(crate) fn evaluate(m: &Mesh, t: &Target, flag: &str, shell: i64, what: &str) -> serde_json::Value {
    use serde_json::json;
    let tp = topo(m);
    let uv = m.corner_attrs().get::<[f32; 2]>(UV);
    let shell_of_map = |map: &Vec<Index>| map.first().and_then(|&c| tp.face_shell.get(m.corner_face(c) as usize).copied());
    match flag {
        "uvShell" => json!(tp.shells.len()),
        "uvComponent" => json!(t.maps.len()),
        "uvShellIds" => json!(t.maps.iter().filter_map(|&i| tp.maps.get(i as usize)).filter_map(shell_of_map).collect::<Vec<_>>()),
        "uvsInShell" => json!(tp
            .maps
            .iter()
            .enumerate()
            .filter(|(_, map)| shell_of_map(map).is_some_and(|s| s as i64 == shell))
            .map(|(i, _)| format!("{what}.map[{i}]"))
            .collect::<Vec<_>>()),
        "activeUVShells" => {
            let mut ids: Vec<Index> = target_faces(m, t, &tp).iter().filter_map(|&f| tp.face_shell.get(f as usize).copied()).filter(|&s| s != INVALID).collect();
            ids.extend(t.maps.iter().filter_map(|&i| tp.maps.get(i as usize)).filter_map(shell_of_map));
            ids.sort_unstable();
            ids.dedup();
            json!(ids)
        }
        "boundingBox2d" | "boundingBoxComponent2d" => {
            let faces = target_faces(m, t, &tp);
            let corners: Vec<Index> = if flag == "boundingBox2d" {
                (0..m.corner_capacity()).filter(|&c| m.corner_valid(c)).collect()
            } else if !t.maps.is_empty() && t.faces.is_empty() {
                // Selected UVs only, not every corner of the faces those UVs lie on.
                let mut cs: Vec<Index> = t.maps.iter().filter_map(|&i| tp.maps.get(i as usize)).flatten().copied().collect();
                cs.sort_unstable();
                cs.dedup();
                cs
            } else {
                corners_of(m, &tp, &faces, &t.maps)
            };
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for c in corners {
                let q = uv_of(uv, c);
                for k in 0..2 {
                    lo[k] = lo[k].min(q[k] as f64);
                    hi[k] = hi[k].max(q[k] as f64);
                }
            }
            json!([[lo[0], hi[0]], [lo[1], hi[1]]])
        }
        _ => json!(null),
    }
}
