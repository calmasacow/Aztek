//! The Curve Editing Tool and the Surface Editing Tool: a manipulator on one point of a NURBS curve or surface. The square
//! moves the point, the diamond beside it slides the manipulator along the curve or surface, the far end of a tangent aims it,
//! the near end on the other side makes it longer or shorter, and the dotted lines line it up with an axis when clicked.

use aztek_geo::nurbs::{NurbsCurve, NurbsSurface};
use aztek_scene::graph::Graph;
use aztek_scene::plug::NodeId;
use aztek_scene::{curves, surfaces};
use glam::{DVec2, DVec3};
use serde_json::json;

use crate::core::Core;
use crate::view::View;
use crate::viewport::{DrawItem, Viewport};

const POINT: [u8; 4] = [255, 255, 60, 255];
const SLIDE: [u8; 4] = [90, 200, 255, 255];
const TANGENT: [u8; 4] = [255, 130, 40, 255];
const SECOND: [u8; 4] = [190, 120, 255, 255];
const AXES: [(DVec3, [u8; 4]); 3] = [(DVec3::X, [230, 60, 60, 255]), (DVec3::Y, [80, 220, 80, 255]), (DVec3::Z, [80, 120, 255, 255])];

/// The point the manipulator is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NurbsPick {
    pub shape: NodeId,
    pub u: f64,
    /// A surface's; a curve has none.
    pub v: Option<f64>,
    /// The tangent the axis lines turn: 0 along U, 1 along V.
    pub along: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Point,
    Slide,
    Aim(usize),
    Size(usize),
    Axis(usize),
}

enum Shape {
    Curve(NurbsCurve),
    Surface(NurbsSurface),
}

pub struct NurbsDrag {
    pick: NurbsPick,
    part: Part,
    /// The shape at the press, world space.
    from: Shape,
    /// Where the handle was, less where the pointer was, so nothing jumps.
    offset: DVec3,
    applied: bool,
}

/// The point and tangents of a pick, world space, and the length of a screen unit there.
#[derive(Clone, Copy, Debug)]
pub struct Handles {
    pub at: DVec3,
    pub tangents: [Option<DVec3>; 2],
    /// How much of a tangent is drawn: a third of a span, which is where a Bezier handle would be.
    reach: [f64; 2],
    slide: DVec3,
    axis: f64,
}

impl Handles {
    fn end(&self, i: usize) -> Option<DVec3> {
        self.tangents[i].map(|t| self.at + t * self.reach[i])
    }
    fn tail(&self, i: usize) -> Option<DVec3> {
        self.tangents[i].map(|t| self.at - t * self.reach[i])
    }
}

fn shape_at(g: &Graph, shape: NodeId) -> Option<Shape> {
    let n = g.node(shape)?;
    curves::drawn_curve(n).cloned().map(Shape::Curve).or_else(|| surfaces::drawn_surface(n).cloned().map(Shape::Surface))
}

/// The middle of a shape, for a manipulator nobody has placed yet.
fn middle(shape: NodeId, s: &Shape) -> NurbsPick {
    let mid = |d: (f64, f64)| (d.0 + d.1) * 0.5;
    match s {
        Shape::Curve(c) => NurbsPick { shape, u: mid(c.domain()), v: None, along: 0 },
        Shape::Surface(s) => NurbsPick { shape, u: mid(s.domain_u()), v: Some(mid(s.domain_v())), along: 0 },
    }
}

impl Viewport {
    /// The point under edit while its curve or surface is selected; otherwise the middle of the last one selected.
    pub fn nurbs_current(&self, g: &Graph, surface: bool) -> Option<NurbsPick> {
        let shapes: Vec<NodeId> = g.selection().iter().filter_map(|&i| if surface { surfaces::as_surface(g, i) } else { curves::as_curve(g, i) }).collect();
        if let Some(p) = self.nurbs_pick.filter(|p| shapes.contains(&p.shape) && p.v.is_some() == surface) {
            return Some(p);
        }
        let last = *shapes.last()?;
        Some(middle(last, &shape_at(g, last)?))
    }

    pub fn nurbs_handles(&self, g: &Graph, p: &NurbsPick) -> Option<Handles> {
        let s = shape_at(g, p.shape)?;
        let (at, tangents, spans) = match (&s, p.v) {
            (Shape::Curve(c), _) => (c.eval(p.u), [Some(c.derivative(p.u)), None], [(c.domain().1 - c.domain().0) / c.spans().max(1) as f64, 0.0]),
            (Shape::Surface(s), Some(v)) => {
                let (at, u, w) = s.eval_ders(p.u, v);
                let ((u0, u1), (v0, v1)) = (s.domain_u(), s.domain_v());
                (at, [Some(u), Some(w)], [(u1 - u0) / s.spans_u().max(1) as f64, (v1 - v0) / s.spans_v().max(1) as f64])
            }
            _ => return None,
        };
        let px = self.units_per_px(at);
        // The slide handle sits off to one side of the tangent as the screen shows it.
        let eye = self.cam.dir_to_eye();
        let side = eye.cross(tangents[0].unwrap_or(DVec3::X)).normalize_or_zero();
        let side = if side == DVec3::ZERO { eye.any_orthonormal_vector() } else { side };
        Some(Handles { at, tangents, reach: spans.map(|s| s / 3.0 * self.nurbs_tangent_size), slide: at + side * px * 34.0, axis: px * 70.0 })
    }

    /// The manipulator as the tool's lines and points.
    pub(crate) fn nurbs_overlay(&mut self, g: &Graph) {
        self.tool_lines.clear();
        self.tool_points.clear();
        let Some(p) = self.nurbs_pick else { return };
        let Some(h) = self.nurbs_handles(g, &p) else { return };
        for (axis, color) in AXES {
            for k in (0..14).step_by(2) {
                for sign in [-1.0, 1.0] {
                    let step = |i: i32| h.at + axis * (h.axis * sign * i as f64 / 14.0);
                    self.tool_lines.push((step(k), step(k + 1), color));
                }
            }
        }
        for (i, color) in [TANGENT, SECOND].into_iter().enumerate() {
            if let (Some(a), Some(b)) = (h.tail(i), h.end(i)) {
                self.tool_lines.push((a, b, color));
                self.tool_points.push((a, color));
                self.tool_points.push((b, color));
            }
        }
        self.tool_lines.push((h.at, h.slide, SLIDE));
        self.tool_points.push((h.slide, SLIDE));
        self.tool_points.push((h.at, POINT));
    }

    /// The handle under a pixel.
    pub fn nurbs_part(&self, g: &Graph, p: &NurbsPick, px: DVec2) -> Option<Part> {
        let h = self.nurbs_handles(g, p)?;
        let screen = self.screen();
        let mut spots = vec![(Part::Point, h.at), (Part::Slide, h.slide)];
        for i in 0..2 {
            spots.extend(h.end(i).map(|e| (Part::Aim(i), e)));
            spots.extend(h.tail(i).map(|e| (Part::Size(i), e)));
        }
        let near = spots.into_iter().filter_map(|(part, w)| Some((part, (screen.project(w)? - px).length()))).filter(|x| x.1 < 9.0).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((part, _)) = near {
            return Some(part);
        }
        // An axis line, away from the middle where they all meet; one seen end on can't be clicked.
        let c = screen.project(h.at)?;
        (0..3)
            .filter_map(|i| {
                let e = screen.project(h.at + AXES[i].0 * h.axis)? - c;
                let along = (px - c).dot(e) / e.length_squared().max(1e-9);
                let off = (px - c - e * along).length();
                (e.length() > 12.0 && (0.2..=1.05).contains(&along.abs()) && off < 5.0).then_some((Part::Axis(i), off))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }

    /// The parameter of a curve nearest a pixel on screen, and how far off it is.
    fn curve_at(&self, c: &NurbsCurve, px: DVec2) -> Option<(f64, f64)> {
        let screen = self.screen();
        let (lo, hi) = c.domain();
        let n = (c.spans() * 32).max(32);
        let off = |u: f64| screen.project(c.eval(u)).map(|q| (q - px).length());
        let (mut best, mut u) = (f64::MAX, None);
        for i in 0..=n {
            let t = lo + (hi - lo) * i as f64 / n as f64;
            if let Some(d) = off(t).filter(|d| *d < best) {
                (best, u) = (d, Some(t));
            }
        }
        let (mut u, mut step) = (u?, (hi - lo) / n as f64);
        for _ in 0..30 {
            step *= 0.6;
            for t in [(u - step).max(lo), (u + step).min(hi)] {
                if let Some(d) = off(t).filter(|d| *d < best) {
                    (best, u) = (d, t);
                }
            }
        }
        Some((u, best))
    }
}

impl View {
    /// What a pixel is on: the pick there, among the selected shapes first and then any.
    fn nurbs_under(&mut self, g: &Graph, px: DVec2, items: &[DrawItem]) -> Option<NurbsPick> {
        if self.ts.nurbs_surface {
            let on: Vec<DrawItem> = items.iter().filter(|i| surfaces::is_surface(g, i.shape)).map(|i| DrawItem { shape: i.shape, xf: i.xf, world: i.world, mesh: i.mesh.clone(), smooth: 0 }).collect();
            let (i, _, at) = self.vp.raycast(&on, px)?;
            let Some(Shape::Surface(s)) = shape_at(g, on[i].shape) else { return None };
            let (u, v) = s.closest_point(at);
            return Some(NurbsPick { shape: on[i].shape, u, v: Some(v), along: 0 });
        }
        let mut best: Option<(bool, f64, NurbsPick)> = None;
        for shape in g.nodes() {
            if g.node(shape).is_none_or(|n| n.ty().name != "nurbsCurve") {
                continue;
            }
            let xf = aztek_scene::dag::transform_of(g, shape);
            if !self.vp.node_shown(g, xf) {
                continue;
            }
            let Some(Shape::Curve(c)) = shape_at(g, shape) else { continue };
            let Some((u, off)) = self.vp.curve_at(&c, px).filter(|x| x.1 < 10.0) else { continue };
            let picked = g.is_selected(xf) || g.is_selected(shape);
            if best.as_ref().is_none_or(|b| (picked && !b.0) || (picked == b.0 && off < b.1)) {
                best = Some((picked, off, NurbsPick { shape, u, v: None, along: 0 }));
            }
        }
        best.map(|b| b.2)
    }

    pub(crate) fn nurbs_edit_tool(&mut self, core: &mut Core, kind: i32, button: i32, px: DVec2, items: &[DrawItem]) -> bool {
        core.s.graph.evaluate();
        let was = self.vp.nurbs_pick;
        if self.ts.nurbs_drag.is_none() {
            self.vp.nurbs_pick = self.vp.nurbs_current(&core.s.graph, self.ts.nurbs_surface);
        }
        match kind {
            0 if button == 1 => {
                if let Some(p) = self.vp.nurbs_pick {
                    if let Some(part) = self.vp.nurbs_part(&core.s.graph, &p, px) {
                        self.nurbs_grab(core, p, part, px);
                        return true;
                    }
                }
                let Some(p) = self.nurbs_under(&core.s.graph, px, items) else { return true };
                let xf = aztek_scene::dag::transform_of(&core.s.graph, p.shape);
                if !core.s.graph.is_selected(xf) && !core.s.graph.is_selected(p.shape) {
                    let _ = core.exec("select", json!({"args": [core.s.graph.path(xf)], "replace": true}));
                }
                self.vp.nurbs_pick = Some(p);
                core.version += 1;
                // The same press can go on to slide it.
                self.nurbs_grab(core, p, Part::Slide, px);
                true
            }
            1 if self.ts.nurbs_drag.is_some() => {
                self.nurbs_drag_to(core, px, items);
                true
            }
            2 if button == 1 => {
                let had = self.ts.nurbs_drag.take().is_some();
                core.version += u64::from(had);
                had
            }
            _ => was != self.vp.nurbs_pick,
        }
    }

    fn nurbs_grab(&mut self, core: &mut Core, mut pick: NurbsPick, part: Part, px: DVec2) {
        let Some(h) = self.vp.nurbs_handles(&core.s.graph, &pick) else { return };
        let Some(from) = shape_at(&core.s.graph, pick.shape) else { return };
        let handle = match part {
            Part::Point | Part::Axis(_) | Part::Slide => h.at,
            Part::Aim(i) => h.end(i).unwrap_or(h.at),
            Part::Size(i) => h.tail(i).unwrap_or(h.at),
        };
        if let Part::Aim(i) | Part::Size(i) = part {
            pick.along = i;
            self.vp.nurbs_pick = Some(pick);
        }
        let offset = self.vp.grab_hit(px, handle).map_or(DVec3::ZERO, |(q, _)| handle - q);
        let mut d = NurbsDrag { pick, part, from, offset, applied: false };
        if let Part::Axis(i) = part {
            // A click is the whole of it: the tangent lies along the axis, the way it already leans, as long as it was.
            let t = h.tangents[pick.along].unwrap_or(DVec3::ZERO);
            let axis = AXES[i].0;
            let to = axis * t.length() * if t.dot(axis) < 0.0 { -1.0 } else { 1.0 };
            self.nurbs_apply(core, &mut d, h.at, pick.along, to);
            return;
        }
        self.ts.nurbs_drag = Some(d);
    }

    fn nurbs_drag_to(&mut self, core: &mut Core, px: DVec2, items: &[DrawItem]) {
        let Some(mut d) = self.ts.nurbs_drag.take() else { return };
        let (at, ders, reach) = match (&d.from, d.pick.v) {
            (Shape::Curve(c), _) => (c.eval(d.pick.u), [c.derivative(d.pick.u), DVec3::ZERO], [(c.domain().1 - c.domain().0) / c.spans().max(1) as f64, 0.0]),
            (Shape::Surface(s), v) => {
                let (p, a, b) = s.eval_ders(d.pick.u, v.unwrap_or(0.0));
                let ((u0, u1), (v0, v1)) = (s.domain_u(), s.domain_v());
                (p, [a, b], [(u1 - u0) / s.spans_u().max(1) as f64, (v1 - v0) / s.spans_v().max(1) as f64])
            }
        };
        let reach = reach.map(|r| r / 3.0 * self.vp.nurbs_tangent_size);
        match d.part {
            Part::Slide => {
                let to = match &d.from {
                    Shape::Curve(c) => self.vp.curve_at(c, px).map(|x| NurbsPick { u: x.0, ..d.pick }),
                    Shape::Surface(_) => {
                        let one: Vec<DrawItem> = items.iter().filter(|i| i.shape == d.pick.shape).map(|i| DrawItem { shape: i.shape, xf: i.xf, world: i.world, mesh: i.mesh.clone(), smooth: 0 }).collect();
                        self.nurbs_under(&core.s.graph, px, &one).map(|p| NurbsPick { along: d.pick.along, ..p })
                    }
                };
                if let Some(p) = to {
                    d.pick = p;
                    self.vp.nurbs_pick = Some(p);
                }
            }
            Part::Point => {
                if let Some((q, _)) = self.vp.grab_hit(px, at) {
                    let t = ders[d.pick.along];
                    let along = d.pick.along;
                    let to = q + d.offset;
                    self.nurbs_apply(core, &mut d, to, along, t);
                }
            }
            Part::Aim(i) | Part::Size(i) => {
                let sign = if matches!(d.part, Part::Aim(_)) { 1.0 } else { -1.0 };
                let end = at + ders[i] * (reach[i] * sign);
                let Some((q, _)) = self.vp.grab_hit(px, end) else {
                    self.ts.nurbs_drag = Some(d);
                    return;
                };
                let to = (q + d.offset - at) * sign;
                let len = ders[i].length();
                let t = if sign > 0.0 {
                    // Turned, not stretched. One of no length yet takes what the drag gives it.
                    if len > 1e-9 { to.normalize_or_zero() * len } else { to / reach[i].max(1e-9) }
                } else {
                    ders[i] * (to.dot(ders[i]) / (len * len * reach[i]).max(1e-12)).max(0.0)
                };
                if t != DVec3::ZERO || sign < 0.0 {
                    self.nurbs_apply(core, &mut d, at, i, t);
                }
            }
            Part::Axis(_) => {}
        }
        self.ts.nurbs_drag = Some(d);
    }

    /// The shape at the press with its point at `at` and one tangent as given, in place of what the drag did before.
    fn nurbs_apply(&mut self, core: &mut Core, d: &mut NurbsDrag, at: DVec3, along: usize, tangent: DVec3) {
        if d.applied {
            core.s.undo();
        }
        let shape = d.pick.shape;
        let before = core.s.graph.undo_stack().newest_id();
        match &d.from {
            Shape::Curve(c) => curves::set_world_cvs(&mut core.s.graph, shape, &c.reshaped(d.pick.u, at, tangent)),
            Shape::Surface(s) => {
                let v = d.pick.v.unwrap_or(0.0);
                let (_, mut a, mut b) = s.eval_ders(d.pick.u, v);
                *(if along == 0 { &mut a } else { &mut b }) = tangent;
                surfaces::set_world_cvs(&mut core.s.graph, shape, &s.reshaped(d.pick.u, v, at, a, b));
            }
        }
        // Back where it started there is nothing to take back.
        d.applied = core.s.graph.undo_stack().newest_id() != before;
        core.version += 1;
    }
}
