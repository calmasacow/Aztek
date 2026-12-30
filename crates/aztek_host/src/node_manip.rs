//! The Show Manipulator tool: handles in the view that write a node's own attributes. Which node, what handles it has
//! and what a drag does are worked out here with no GPU, so tests drive them with a Core and a Viewport. A drag previews
//! with silent setAttrs and runs one on release, so the history shows one line and undo takes one step.

use aztek_scene::components::{self, ComponentMode};
use aztek_scene::plug::{NodeId, PlugRef, PlugValue};
use aztek_scene::session::Session;
use glam::{DMat3, DMat4, DVec2, DVec3};
use serde_json::{json, Value};

use crate::core::Core;
use crate::viewport::{gather, Viewport};

const RED: [u8; 4] = [230, 40, 40, 255];
const GREEN: [u8; 4] = [40, 230, 40, 255];
const BLUE: [u8; 4] = [40, 80, 255, 255];
const CYAN: [u8; 4] = [90, 200, 230, 255];
const ACTIVE: [u8; 4] = [255, 255, 0, 255];
const AXES: [[u8; 4]; 3] = [RED, GREEN, BLUE];

// The projection widgets' colours, as the approved mock-up: white/grey cage, cyan handles, red U/X, green V/Y, blue Z.
const W_RED: [u8; 4] = [255, 59, 59, 255];
const W_GREEN: [u8; 4] = [74, 226, 80, 255];
const W_BLUE: [u8; 4] = [77, 91, 222, 255];
const W_CYAN: [u8; 4] = [88, 201, 239, 255];
const W_WHITE: [u8; 4] = [231, 237, 242, 255];
const W_DIM: [u8; 4] = [128, 138, 148, 255];
const W_RING: [u8; 4] = [120, 215, 255, 255];
const W_ROLL: [u8; 4] = [255, 230, 60, 255];
const W_AUTO_LIGHT: [u8; 4] = [114, 207, 238, 255];
const W_AUTO_DARK: [u8; 4] = [62, 76, 194, 255];
const W_AXES: [[u8; 4]; 3] = [W_RED, W_GREEN, W_BLUE];

/// Which projection widget mode: the specialised mapping widget or the all-in-one transform manipulator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ProjectionMode {
    #[default]
    Mapping,
    Transform,
}

/// What a click on a handle does without a drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    ToggleMode,
    ShowRings,
    None,
}

/// How a handle with two attributes writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairKind {
    Planar,
    Cylinder,
    Spherical,
}

/// What a handle looks like, in world space.
#[derive(Clone, Debug)]
pub enum Form {
    Arrow { from: DVec3, to: DVec3 },
    Cube { from: DVec3, to: DVec3 },
    /// A rotation ring. View-aligned rings stay whole; object-axis rings show only their camera-facing half.
    Ring { centre: DVec3, axis: DVec3, radius: f64, full_circle: bool },
    Dot { at: DVec3 },
    /// A screen-facing square, side 2 * half.
    Box { at: DVec3, half: f64 },
    /// The red T switch, drawn screen-facing with half height size.
    Toggle { at: DVec3, size: f64 },
}

/// What dragging a handle writes.
#[derive(Clone, Debug)]
pub enum Drive {
    /// start + factor * the world distance dragged along the axis.
    Along { axis: DVec3, start: f64, factor: f64, min: Option<f64>, max: Option<f64> },
    /// start * (1 + the distance dragged along the axis in handle lengths).
    Scale { axis: DVec3, start: f64, len: f64 },
    /// start + factor * the degrees swept round the axis.
    Turn { centre: DVec3, axis: DVec3, start: f64, factor: f64 },
    /// Switches the handles between local and world.
    Space,
    /// A click, not a drag.
    Action(ActionKind),
    /// A rotation about an object-space axis from the grabbed orientation: exact, local and free of Euler jumps.
    Rotate { centre: DVec3, axis: DVec3, axis_obj: DVec3, start_axes: DMat3 },
    /// A planar corner: both sides scale by the pointer's distance from the centre.
    UniformCorner { centre: DVec3, start_w: f64, start_h: f64, kind: PairKind },
    /// A cylinder or sphere corner: horizontal drag changes the sweep, vertical drag the height or vertical sweep.
    CornerPair { start_a: f64, start_b: f64, per_px_a: f64, per_px_b: f64, min_a: f64, max_a: f64, min_b: f64, max_b: f64, kind: PairKind },
    /// Scaling two attributes by the same factor along an axis (the Z cube of a planar projection).
    ScaleUniform { axis: DVec3, start_w: f64, start_h: f64, len: f64, kind: PairKind },
}

#[derive(Clone, Debug)]
pub struct Handle {
    /// The attribute it writes, without the node. Virtual handles name the role.
    pub attr: String,
    pub form: Form,
    pub color: [u8; 4],
    pub drive: Drive,
    /// Stable role used by tests and the widget description.
    pub role: String,
    /// Human-readable label.
    pub label: String,
    /// Hit radius in logical pixels; None uses the default 9 * dpr.
    pub hit_px: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct PlaneInfo {
    pub normal: DVec3,
    pub centre: DVec3,
    pub u: DVec3,
    pub v: DVec3,
    pub color: [u8; 4],
    pub facing: &'static str,
    pub half_u: f64,
    pub half_v: f64,
}

#[derive(Clone, Debug, Default)]
pub struct WidgetInfo {
    pub kind: String,
    pub mode: ProjectionMode,
    pub automatic: bool,
    pub plane_count: usize,
    pub planes: Vec<PlaneInfo>,
    pub rotation_deg: DVec3,
    pub centre: DVec3,
    pub toggle: Option<(DVec3, f64)>,
    pub toggle_corner: Option<DVec3>,
    pub rotation_circle: Option<(DVec3, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Manip {
    pub node: String,
    pub handles: Vec<Handle>,
    /// Lines that are not handles: a falloff's outline, a mirror plane.
    pub lines: Vec<(DVec3, DVec3, [u8; 4])>,
    /// Translucent filled quads, world space, drawn under the lines: Automatic Mapping's projection planes.
    pub fills: Vec<([DVec3; 4], [u8; 4])>,
    pub widget: Option<WidgetInfo>,
}

#[derive(Clone, Debug)]
enum Write {
    Attr { node: String, attr: String, value: f64 },
    Vec3 { node: String, attr: String, value: DVec3 },
    Command { name: String, call: Value },
}

#[derive(Clone, Debug)]
struct RotGrab {
    v0: Option<DVec3>,
}

struct Grab {
    handle: Handle,
    node: String,
    start: DVec2,
    applied: bool,
    last: Option<Write>,
    rot: Option<RotGrab>,
}

/// The tool's state, one for all views.
#[derive(Default)]
pub struct State {
    /// The node asked for, and the selection it was asked for under: a new selection forgets it.
    target: Option<(NodeId, Value)>,
    /// The extrude family's handles in world rather than local axes.
    pub world: bool,
    /// The channel highlighted: a middle drag anywhere takes its handle.
    pub active_attr: Option<String>,
    pub(crate) hover: Option<String>,
    grab: Option<Grab>,
    /// The projection node whose widget mode is remembered, and the mode and rotation-ring state.
    pub projection_node: Option<NodeId>,
    pub projection_mode: ProjectionMode,
    pub rotation_open: bool,
    /// A press that only clicked a switch consumed the release too.
    action_press: bool,
}

fn get(s: &mut Session, node: &str, attr: &str) -> f64 {
    // Handles work in stored units (centimetres, radians), including when the view draws them outside a stored call.
    let v = aztek_ops::units::stored(|| s.run("getAttr", json!({"args": [format!("{node}.{attr}")]})));
    match v {
        Ok(Value::Bool(b)) => b as i32 as f64,
        Ok(v) => v.as_f64().or_else(|| v.get(0).and_then(Value::as_f64)).unwrap_or(0.0),
        Err(_) => 0.0,
    }
}

/// A node's type, or for a nonLinear its kind (bend, twist...), which says its handles and fields.
fn type_of(s: &Session, id: NodeId) -> String {
    if let Some(kind) = aztek_scene::deform::nonlinear_kind(&s.graph, id) {
        return kind.to_string();
    }
    s.graph.node(id).map(|n| n.ty().name.to_string()).unwrap_or_default()
}

/// Node types that take the extrude family's combined handles.
fn is_move_family(ty: &str) -> bool {
    matches!(ty, "polyExtrudeFace" | "polyExtrudeEdge" | "polyChipOff" | "polyMoveFace" | "polyMoveEdge" | "polyMoveVertex")
}

fn is_primitive(ty: &str) -> bool {
    matches!(ty, "polyCube" | "polySphere" | "polyCylinder" | "polyCone" | "polyTorus" | "polyPlane")
}

fn is_nonlinear(ty: &str) -> bool {
    matches!(ty, "bend" | "flare" | "sine" | "squash" | "twist" | "wave")
}

fn is_projection(ty: &str) -> bool {
    matches!(ty, "polyPlanarProj" | "polyCylProj" | "polySphProj")
}

fn is_auto_projection(ty: &str) -> bool {
    ty == "polyAutoProj"
}

/// Whether a node has handles or fields of its own, so a history walk stops at it.
pub fn has_manip(ty: &str) -> bool {
    is_move_family(ty) || is_primitive(ty) || is_nonlinear(ty) || is_projection(ty) || is_auto_projection(ty) || matches!(ty, "polyPoke" | "polyMirror" | "polyWedgeFace" | "polyExtrudeVertex" | "softMod" | "sculpt" | "polyCut") || !fields_of(ty).is_empty()
}

/// The in-view editor's rows for a node type, in order: (attribute, label, kind, min, max). Kind is f, i or b.
pub fn fields_of(ty: &str) -> &'static [(&'static str, &'static str, char, f64, f64)] {
    match ty {
        "polyExtrudeFace" => &[("thickness", "Thickness", 'f', -10.0, 10.0), ("offset", "Offset", 'f', -10.0, 10.0), ("divisions", "Divisions", 'i', 1.0, 20.0), ("keepFacesTogether", "Keep Faces Together", 'b', 0.0, 1.0)],
        "polyExtrudeEdge" => &[("thickness", "Thickness", 'f', -10.0, 10.0), ("offset", "Offset", 'f', -10.0, 10.0), ("divisions", "Divisions", 'i', 1.0, 20.0)],
        "polyExtrudeVertex" => &[("length", "Length", 'f', 0.0, 10.0), ("width", "Width", 'f', 0.0, 1.0), ("divisions", "Divisions", 'i', 1.0, 20.0)],
        "polyBevel3" => &[("fraction", "Fraction", 'f', 0.0, 1.0), ("segments", "Segments", 'i', 1.0, 20.0), ("depth", "Depth", 'f', -1.0, 1.0)],
        "polyBevelFace" => &[("offset", "Offset", 'f', 0.0, 10.0), ("segments", "Segments", 'i', 1.0, 20.0)],
        "bend" => &[("curvature", "Curvature", 'f', -3.0, 3.0), ("lowBound", "Low Bound", 'f', -10.0, 0.0), ("highBound", "High Bound", 'f', 0.0, 10.0)],
        "twist" => &[("startAngle", "Start Angle", 'f', -360.0, 360.0), ("endAngle", "End Angle", 'f', -360.0, 360.0), ("lowBound", "Low Bound", 'f', -10.0, 0.0), ("highBound", "High Bound", 'f', 0.0, 10.0)],
        "squash" => &[("factor", "Factor", 'f', -2.0, 2.0), ("expand", "Expand", 'f', 0.0, 5.0), ("lowBound", "Low Bound", 'f', -10.0, 0.0), ("highBound", "High Bound", 'f', 0.0, 10.0)],
        "flare" => &[("startFlareX", "Start Flare X", 'f', 0.0, 5.0), ("startFlareZ", "Start Flare Z", 'f', 0.0, 5.0), ("endFlareX", "End Flare X", 'f', 0.0, 5.0), ("endFlareZ", "End Flare Z", 'f', 0.0, 5.0), ("curve", "Curve", 'f', -5.0, 5.0)],
        "sine" => &[("amplitude", "Amplitude", 'f', -5.0, 5.0), ("wavelength", "Wavelength", 'f', 0.1, 10.0), ("offset", "Offset", 'f', -10.0, 10.0)],
        "wave" => &[("amplitude", "Amplitude", 'f', -5.0, 5.0), ("wavelength", "Wavelength", 'f', 0.1, 10.0), ("offset", "Offset", 'f', -10.0, 10.0), ("minRadius", "Min Radius", 'f', 0.0, 10.0), ("maxRadius", "Max Radius", 'f', 0.0, 10.0)],
        "softMod" => &[("falloffRadius", "Falloff Radius", 'f', 0.0, 20.0), ("envelope", "Envelope", 'f', 0.0, 1.0)],
        "sculpt" => &[("maximumDisplacement", "Maximum Displacement", 'f', 0.0, 5.0), ("dropoffDistance", "Dropoff Distance", 'f', 0.0, 10.0), ("envelope", "Envelope", 'f', 0.0, 1.0)],
        "deltaMush" | "tension" | "jiggle" | "wrap" | "wire" | "textureDeformer" | "blendShape" | "cluster" | "ffd" => &[("envelope", "Envelope", 'f', 0.0, 1.0)],
        "polyPlanarProj" => &[("projectionWidth", "Width", 'f', 0.0, 20.0), ("projectionHeight", "Height", 'f', 0.0, 20.0)],
        "polyCylProj" => &[("projectionHeight", "Height", 'f', 0.0, 20.0), ("projectionHorizontalSweep", "Horizontal Sweep", 'f', 0.0, 360.0)],
        "polySphProj" => &[("projectionHorizontalSweep", "Horizontal Sweep", 'f', 0.0, 360.0)],
        "polyBridgeEdge" => &[("divisions", "Divisions", 'i', 0.0, 20.0), ("twist", "Twist", 'f', -180.0, 180.0), ("taper", "Taper", 'f', 0.0, 2.0)],
        "polyWedgeFace" => &[("wedgeAngle", "Wedge Angle", 'f', 0.0, 360.0), ("divisions", "Divisions", 'i', 1.0, 64.0)],
        "polySplitRing" => &[("weight", "Weight", 'f', 0.0, 1.0), ("divisions", "Divisions", 'i', 1.0, 20.0)],
        "polyDuplicateEdge" => &[("offset", "Offset", 'f', 0.0, 1.0)],
        "polySmoothFace" => &[("divisions", "Divisions", 'i', 0.0, 4.0)],
        "polyReduce" => &[("percentage", "Percentage", 'f', 0.0, 100.0)],
        "polyQuad" => &[("angle", "Angle", 'f', 0.0, 180.0)],
        "polyAverageVertex" => &[("iterations", "Iterations", 'i', 1.0, 20.0)],
        "polyMirror" => &[("mirrorPosition", "Position", 'f', -100.0, 100.0), ("mergeThreshold", "Threshold", 'f', 0.0, 1.0)],
        _ => &[],
    }
}

/// The in-view editor's description of the current node, for the panel.
pub fn fields_json(core: &mut Core) -> Value {
    let Some(id) = target(core) else { return Value::Null };
    let ty = type_of(&core.s, id);
    let name = core.s.graph.path(id);
    // A bevel made with a width rather than a fraction shows its width.
    let by_width = ty == "polyBevel3" && get(&mut core.s, &name, "offsetAsFraction") == 0.0;
    let rows: Vec<Value> = fields_of(&ty)
        .iter()
        .map(|&(attr, label, kind, min, max)| {
            let (attr, label, max) = if by_width && attr == "fraction" { ("offset", "Offset", 10.0) } else { (attr, label, max) };
            let value = get(&mut core.s, &name, attr);
            json!({"plug": format!("{name}.{attr}"), "label": label, "kind": kind.to_string(), "min": min, "max": max, "value": value})
        })
        .collect();
    json!({"node": name, "type": ty, "fields": rows})
}

fn selection_now(core: &mut Core) -> Value {
    core.s.run("ls", json!({"selection": true})).unwrap_or(Value::Null)
}

/// Asks for a node's handles under the present selection.
pub fn show_node(core: &mut Core, name: &str) {
    let sel = selection_now(core);
    core.node_manip.target = core.s.graph.find(name).ok().flatten().map(|id| (id, sel));
    core.node_manip.active_attr = None;
}

/// After an edit run from a menu or hotkey: its node's handles, straight away, as the reference shows them. Returns whether it did.
pub fn after_action(core: &mut Core, result: &Value) -> bool {
    let first = result.as_str().map(str::to_string).or_else(|| result.as_array().and_then(|a| a.iter().rev().find_map(|v| v.as_str().map(str::to_string))));
    let Some(name) = first else { return false };
    let Ok(Some(id)) = core.s.graph.find(&name) else { return false };
    let ty = type_of(&core.s, id);
    // A primitive made from a menu leaves the tool alone; T brings its handles up.
    if !ty.starts_with("poly") || is_primitive(&ty) || !has_manip(&ty) {
        return false;
    }
    show_node(core, &name);
    crate::core::push_ui_request("setTool|showManip".to_string());
    true
}

/// The node the tool shows: the one asked for while the selection stands, else the newest with handles in the history of
/// what is selected, else what is selected.
pub fn target(core: &mut Core) -> Option<NodeId> {
    if core.node_manip.target.is_some() {
        let now = selection_now(core);
        if let Some((id, sel)) = &core.node_manip.target {
            if *sel == now && core.s.graph.node(*id).is_some() {
                return Some(*id);
            }
        }
        core.node_manip.target = None;
        core.node_manip.active_attr = None;
    }
    let g = &core.s.graph;
    let lead = *g.selection().last()?;
    // A deformer's handle shows the deformer's handles.
    if let Some(d) = aztek_scene::deform::driven_deformers(g, lead).into_iter().find(|&d| has_manip(&type_of(&core.s, d))) {
        return Some(d);
    }
    let shapes = if g.node(lead)?.ty().is_a("transform") { aztek_scene::dag::shapes(g, lead, false) } else { vec![lead] };
    for sh in shapes {
        if g.node(sh).is_some_and(|n| n.ty().is_a("mesh")) {
            for h in aztek_scene::history::history_of(g, sh) {
                if has_manip(&type_of(&core.s, h)) {
                    return Some(h);
                }
            }
        }
    }
    Some(lead)
}

/// The handles the current selection and widget mode show, for tests and tools.
pub fn active_manip(core: &mut Core, vp: &Viewport, dpr: f64) -> Option<Manip> {
    pick(core, vp, dpr)
}

fn pick(core: &mut Core, vp: &Viewport, dpr: f64) -> Option<Manip> {
    let id = target(core)?;
    let ty = type_of(&core.s, id);
    let auto = is_auto_projection(&ty);
    if core.node_manip.projection_node != Some(id) {
        core.node_manip.projection_node = if is_projection(&ty) || auto { Some(id) } else { None };
        core.node_manip.projection_mode = if auto { ProjectionMode::Transform } else { ProjectionMode::Mapping };
        core.node_manip.rotation_open = false;
    }
    let mode = if auto { ProjectionMode::Transform } else { core.node_manip.projection_mode };
    let rings = core.node_manip.rotation_open;
    build_mode(&mut core.s, vp, id, core.node_manip.world, dpr, mode, rings)
}

fn owner(s: &mut Session, node: NodeId) -> Option<(NodeId, DMat4)> {
    let items = gather(&mut s.graph);
    items.iter().find(|it| aztek_scene::history::history_of(&s.graph, it.shape).contains(&node)).map(|it| (it.shape, it.world))
}

struct Frame {
    centre: DVec3,
    x: DVec3,
    y: DVec3,
    z: DVec3,
}

/// The components' centre and axes, the ones the edit's local values are in: z the normal, x along the first edge.
fn frame_of(m: &aztek_geo::Mesh, kind: ComponentMode, ids: &[u32]) -> Frame {
    if kind == ComponentMode::Face {
        let g = aztek_geo::ops::face_group(m, ids);
        let x = (g.tangent - g.normal * g.tangent.dot(g.normal)).normalize_or_zero();
        return Frame { centre: g.center, x, y: g.normal.cross(x), z: g.normal };
    }
    let pts = components::convert(m, kind, ids, ComponentMode::Vertex, false);
    let valid: Vec<u32> = pts.into_iter().filter(|&p| m.point_valid(p)).collect();
    let centre = valid.iter().map(|&p| m.position(p)).sum::<DVec3>() / valid.len().max(1) as f64;
    let n = valid.iter().flat_map(|&p| m.point_faces(p)).map(|f| m.face_area_vector(f)).sum::<DVec3>().normalize_or_zero();
    let n = if n == DVec3::ZERO { DVec3::Z } else { n };
    let (x, y) = n.any_orthonormal_pair();
    Frame { centre, x, y, z: n }
}

/// The history node's input mesh and components, in its kind.
fn input_of(s: &mut Session, node: NodeId, ty: &str) -> Option<(std::sync::Arc<aztek_geo::Mesh>, ComponentMode, Vec<u32>)> {
    let op = aztek_scene::history::op(ty)?;
    let v = s.graph.value(&PlugRef::new(node, aztek_scene::history::INPUT_POLYMESH as i32)).ok()?;
    let PlugValue::Mesh(Some(mesh)) = v else { return None };
    let text = s.graph.node(node)?.data().string(aztek_scene::history::INPUT_COMPONENTS).to_string();
    let mut ids = aztek_scene::history::parse_components(&text);
    if ids.is_empty() {
        ids = components::all_ids(&mesh, op.kind);
    }
    Some((mesh, op.kind, ids))
}

/// Puts a local axis in world: its direction, and attribute units per world unit along it.
fn out_axis(world: &DMat4, axis: DVec3) -> (DVec3, f64) {
    let v = DMat3::from_mat4(*world) * axis;
    let l = v.length().max(1e-9);
    (v / l, 1.0 / l)
}

fn handle(attr: &str, form: Form, color: [u8; 4], drive: Drive) -> Handle {
    Handle { attr: attr.into(), form, color, drive, role: attr.into(), label: attr.into(), hit_px: None }
}

fn arrow(m: &mut Manip, s: &mut Session, attr: &str, from: DVec3, axis: DVec3, per_world: f64, len: f64, color: [u8; 4], min: Option<f64>, max: Option<f64>) {
    let start = get(s, &m.node, attr);
    m.handles.push(handle(attr, Form::Arrow { from, to: from + axis * len }, color, Drive::Along { axis, start, factor: per_world, min, max }));
}

fn cube(m: &mut Manip, s: &mut Session, attr: &str, from: DVec3, axis: DVec3, len: f64, color: [u8; 4]) {
    let start = get(s, &m.node, attr);
    m.handles.push(handle(attr, Form::Cube { from, to: from + axis * len }, color, Drive::Scale { axis, start, len }));
}

fn ring(m: &mut Manip, s: &mut Session, attr: &str, centre: DVec3, axis: DVec3, radius: f64, color: [u8; 4]) {
    let start = get(s, &m.node, attr);
    m.handles.push(handle(attr, Form::Ring { centre, axis, radius, full_circle: false }, color, Drive::Turn { centre, axis, start, factor: 1.0 }));
}

/// A handle sitting out on a size: dragging it writes the attribute, whose world length is attr / per_world * share.
fn size(m: &mut Manip, s: &mut Session, attr: &str, centre: DVec3, axis: DVec3, per_world: f64, share: f64, color: [u8; 4]) {
    let start = get(s, &m.node, attr);
    let at = centre + axis * (start * share / per_world);
    m.handles.push(handle(attr, Form::Dot { at }, color, Drive::Along { axis, start, factor: per_world / share, min: Some(0.0), max: None }));
    m.lines.push((centre, at, color));
}

/// A node's handles, or None when it has none in this scene.
pub fn build(s: &mut Session, vp: &Viewport, node: NodeId, world_axes: bool, dpr: f64) -> Option<Manip> {
    let ty = type_of(s, node);
    let mode = if is_auto_projection(&ty) { ProjectionMode::Transform } else { ProjectionMode::Mapping };
    build_mode(s, vp, node, world_axes, dpr, mode, false)
}

/// A node's handles in a projection widget mode, and whether the rotation rings are open.
pub fn build_mode(s: &mut Session, vp: &Viewport, node: NodeId, world_axes: bool, dpr: f64, mode: ProjectionMode, rotation_open: bool) -> Option<Manip> {
    let ty = type_of(s, node);
    let mut m = Manip { node: s.graph.path(node), ..Default::default() };
    if is_move_family(&ty) {
        move_family(s, vp, node, &ty, world_axes, dpr, &mut m)?;
    } else if ty == "polyExtrudeVertex" {
        let (shape_world, (mesh, kind, ids)) = (owner(s, node)?.1, input_of(s, node, &ty)?);
        let f = frame_of(&mesh, kind, &ids);
        let at = shape_world.transform_point3(f.centre);
        let (n, per) = out_axis(&shape_world, f.z);
        let len = vp.handle_len(at, dpr);
        arrow(&mut m, s, "length", at, n, per, len, BLUE, Some(0.0), None);
    } else if ty == "polyPoke" {
        let (shape_world, (mesh, kind, ids)) = (owner(s, node)?.1, input_of(s, node, &ty)?);
        let f = frame_of(&mesh, kind, &ids);
        let lt = DVec3::new(get(s, &m.node, "localTranslateX"), get(s, &m.node, "localTranslateY"), get(s, &m.node, "localTranslateZ"));
        let at = shape_world.transform_point3(f.centre + f.x * lt.x + f.y * lt.y + f.z * lt.z);
        let len = vp.handle_len(at, dpr);
        for (i, (axis, attr)) in [(f.x, "localTranslateX"), (f.y, "localTranslateY"), (f.z, "localTranslateZ")].into_iter().enumerate() {
            let (a, per) = out_axis(&shape_world, axis);
            arrow(&mut m, s, attr, at, a, per, len, AXES[i], None, None);
        }
    } else if ty == "polyMirror" {
        mirror(s, vp, node, dpr, &mut m)?;
    } else if ty == "polyCut" {
        cut_plane(s, vp, dpr, &mut m);
    } else if ty == "polyWedgeFace" {
        let (shape_world, (mesh, kind, ids)) = (owner(s, node)?.1, input_of(s, node, &ty)?);
        let f = frame_of(&mesh, kind, &ids);
        let at = shape_world.transform_point3(f.centre);
        let (n, _) = out_axis(&shape_world, f.y);
        let len = vp.handle_len(at, dpr);
        ring(&mut m, s, "wedgeAngle", at, n, len, CYAN);
    } else if is_primitive(&ty) {
        primitive(s, node, &ty, &mut m)?;
    } else if is_nonlinear(&ty) {
        let h = deformer_handle(s, node)?;
        nonlinear(s, vp, h, &ty, dpr, &mut m);
    } else if ty == "softMod" {
        soft_mod(s, vp, dpr, &mut m);
    } else if is_projection(&ty) {
        projection_widget(s, vp, node, &ty, dpr, mode, rotation_open, &mut m)?;
    } else if is_auto_projection(&ty) {
        automatic_widget(s, vp, node, dpr, rotation_open, &mut m)?;
    } else if ty == "sculpt" {
        let h = aztek_scene::deform::driver_of(&s.graph, node)?;
        let w = aztek_scene::rig::world(&mut s.graph, h);
        let at = w.w_axis.truncate();
        let r = DMat3::from_mat4(w).x_axis.length();
        let len = vp.handle_len(at, dpr) * 0.7;
        arrow(&mut m, s, "maximumDisplacement", at + DVec3::Y * r, DVec3::Y, 1.0, len, CYAN, Some(0.0), None);
        arrow(&mut m, s, "dropoffDistance", at + DVec3::X * r, DVec3::X, 1.0, len, CYAN, Some(0.0), None);
    } else if s.graph.node(node)?.ty().is_a("ikHandle") {
        ik_handle(s, vp, node, dpr, &mut m);
    } else if let Some(cam) = camera_shape(s, node) {
        camera(s, vp, node, cam, dpr, &mut m);
    } else if s.graph.node(node)?.ty().is_a("transform") {
        // A plain object: its translate, as a transform's default manipulator.
        let w = aztek_scene::rig::world(&mut s.graph, node);
        let at = w.w_axis.truncate();
        let len = vp.handle_len(at, dpr);
        for (i, attr) in ["translateX", "translateY", "translateZ"].into_iter().enumerate() {
            let axis = DMat3::from_mat4(w).col(i).normalize_or_zero();
            arrow(&mut m, s, attr, at, axis, 1.0, len, AXES[i], None, None);
        }
    } else {
        return None;
    }
    (!m.handles.is_empty()).then_some(m)
}

fn move_family(s: &mut Session, vp: &Viewport, node: NodeId, ty: &str, world_axes: bool, dpr: f64, m: &mut Manip) -> Option<()> {
    let (shape, shape_world) = owner(s, node)?;
    let (mesh, kind, ids) = input_of(s, node, ty)?;
    let away = aztek_scene::components::mirrored_side(&s.graph, shape, kind, &ids);
    let near: Vec<u32> = ids.iter().copied().filter(|i| !away.contains(i)).collect();
    let f = frame_of(&mesh, kind, if near.is_empty() { &ids } else { &near });
    let n = m.node.clone();
    let lt = DVec3::new(get(s, &n, "localTranslateX"), get(s, &n, "localTranslateY"), get(s, &n, "localTranslateZ"));
    let thick = get(s, &n, "thickness");
    let t = DVec3::new(get(s, &n, "translateX"), get(s, &n, "translateY"), get(s, &n, "translateZ"));
    let at = shape_world.transform_point3(f.centre + f.x * lt.x + f.y * lt.y + f.z * (lt.z + thick)) + t;
    let len = vp.handle_len(at, dpr);
    let (prefixes, axes): ([&str; 3], [(DVec3, f64); 3]) = if world_axes {
        (["translate", "rotate", "scale"], [(DVec3::X, 1.0), (DVec3::Y, 1.0), (DVec3::Z, 1.0)])
    } else {
        (["localTranslate", "localRotate", "localScale"], [out_axis(&shape_world, f.x), out_axis(&shape_world, f.y), out_axis(&shape_world, f.z)])
    };
    for (i, c) in ["X", "Y", "Z"].into_iter().enumerate() {
        let (a, per) = axes[i];
        arrow(m, s, &format!("{}{c}", prefixes[0]), at, a, per, len, AXES[i], None, None);
        cube(m, s, &format!("{}{c}", prefixes[2]), at, a, len * 0.7, AXES[i]);
        ring(m, s, &format!("{}{c}", prefixes[1]), at, a, len * 1.15, AXES[i]);
    }
    // The small box beside the handles that swaps local and world.
    let view = vp.cam.view();
    let right = DVec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
    m.handles.push(Handle { attr: "world".into(), form: Form::Dot { at: at + right * len * 1.4 }, color: if world_axes { ACTIVE } else { CYAN }, drive: Drive::Space, role: "world_space".into(), label: "Local / world handles".into(), hit_px: None });
    Some(())
}

fn mirror(s: &mut Session, vp: &Viewport, node: NodeId, dpr: f64, m: &mut Manip) -> Option<()> {
    let (_, w) = owner(s, node)?;
    let axis = match get(s, &m.node, "axis") as i64 {
        0 => DVec3::X,
        1 => DVec3::Y,
        _ => DVec3::Z,
    };
    let pos = get(s, &m.node, "mirrorPosition");
    let at = w.w_axis.truncate() + axis * pos;
    let len = vp.handle_len(at, dpr);
    arrow(m, s, "mirrorPosition", at, axis, 1.0, len, if axis == DVec3::X { RED } else if axis == DVec3::Y { GREEN } else { BLUE }, None, None);
    let (u, v) = axis.any_orthonormal_pair();
    let k = len * 1.5;
    let q = [at + (u + v) * k, at + (v - u) * k, at - (u + v) * k, at + (u - v) * k];
    for i in 0..4 {
        m.lines.push((q[i], q[(i + 1) % 4], CYAN));
    }
    Some(())
}

/// A cut's plane: arrows to move its centre, rings to turn it, and its outline (#140).
fn cut_plane(s: &mut Session, vp: &Viewport, dpr: f64, m: &mut Manip) {
    let n = m.node.clone();
    let at = DVec3::new(get(s, &n, "cutPlaneCenterX"), get(s, &n, "cutPlaneCenterY"), get(s, &n, "cutPlaneCenterZ"));
    let r = DVec3::new(get(s, &n, "cutPlaneRotateX"), get(s, &n, "cutPlaneRotateY"), get(s, &n, "cutPlaneRotateZ")) * (std::f64::consts::PI / 180.0);
    let axes = DMat3::from_euler(glam::EulerRot::ZYX, r.z, r.y, r.x);
    let len = vp.handle_len(at, dpr);
    for (i, attr) in ["cutPlaneCenterX", "cutPlaneCenterY", "cutPlaneCenterZ"].into_iter().enumerate() {
        arrow(m, s, attr, at, DVec3::AXES[i], 1.0, len, AXES[i], None, None);
    }
    for (i, attr) in ["cutPlaneRotateX", "cutPlaneRotateY", "cutPlaneRotateZ"].into_iter().enumerate() {
        ring(m, s, attr, at, DVec3::AXES[i], len * 1.2, AXES[i]);
    }
    let (u, v) = (axes.x_axis * len * 1.4, axes.y_axis * len * 1.4);
    let q = [at + u + v, at - u + v, at - u - v, at + u - v];
    for i in 0..4 {
        m.lines.push((q[i], q[(i + 1) % 4], CYAN));
    }
    m.lines.push((at, at + axes.z_axis * len, CYAN));
}

fn primitive(s: &mut Session, node: NodeId, ty: &str, m: &mut Manip) -> Option<()> {
    let (_, w) = owner(s, node)?;
    let at = w.w_axis.truncate();
    let l = DMat3::from_mat4(w);
    let side = |i: usize| (l.col(i).normalize_or_zero(), 1.0 / l.col(i).length().max(1e-9));
    let (x, px) = side(0);
    let (y, py) = side(1);
    let (z, pz) = side(2);
    match ty {
        "polyCube" => {
            size(m, s, "width", at, x, px, 0.5, RED);
            size(m, s, "height", at, y, py, 0.5, GREEN);
            size(m, s, "depth", at, z, pz, 0.5, BLUE);
        }
        "polyPlane" => {
            size(m, s, "width", at, x, px, 0.5, RED);
            size(m, s, "height", at, z, pz, 0.5, BLUE);
        }
        "polySphere" => size(m, s, "radius", at, x, px, 1.0, RED),
        "polyCylinder" | "polyCone" => {
            size(m, s, "radius", at, x, px, 1.0, RED);
            size(m, s, "height", at, y, py, 0.5, GREEN);
        }
        "polyTorus" => {
            size(m, s, "radius", at, x, px, 1.0, RED);
            let r = get(s, &m.node, "radius");
            size(m, s, "sectionRadius", at + x * (r / px), y, py, 1.0, GREEN);
        }
        _ => {}
    }
    Some(())
}

fn deformer_handle(s: &Session, node: NodeId) -> Option<NodeId> {
    let n = s.graph.node(node)?;
    let i = n.ty().attr_index("handleMatrix")?;
    let src = s.graph.source(&PlugRef::new(node, i as i32))?;
    Some(aztek_scene::dag::transform_of(&s.graph, src.node))
}

fn nonlinear(s: &mut Session, vp: &Viewport, h: NodeId, ty: &str, dpr: f64, m: &mut Manip) {
    let w = aztek_scene::rig::world(&mut s.graph, h);
    let at = w.w_axis.truncate();
    let l = DMat3::from_mat4(w);
    let (x, px) = (l.x_axis.normalize_or_zero(), 1.0 / l.x_axis.length().max(1e-9));
    let (y, py) = (l.y_axis.normalize_or_zero(), 1.0 / l.y_axis.length().max(1e-9));
    let (z, pz) = (l.z_axis.normalize_or_zero(), 1.0 / l.z_axis.length().max(1e-9));
    let len = vp.handle_len(at, dpr) * 0.6;
    let on_y = |v: f64| at + y * (v / py);
    if ty == "wave" {
        let (lo, hi) = (get(s, &m.node, "minRadius"), get(s, &m.node, "maxRadius"));
        arrow(m, s, "minRadius", at + x * (lo / px), x, px, len, RED, Some(0.0), None);
        arrow(m, s, "maxRadius", at + x * (hi / px), x, px, len, RED, Some(0.0), None);
        arrow(m, s, "amplitude", at, y, py, len, GREEN, None, None);
        arrow(m, s, "wavelength", at, z, pz, len, BLUE, Some(0.0), None);
        return;
    }
    let (lo, hi) = (get(s, &m.node, "lowBound"), get(s, &m.node, "highBound"));
    arrow(m, s, "lowBound", on_y(lo), -y, -py, len, GREEN, None, Some(0.0));
    arrow(m, s, "highBound", on_y(hi), y, py, len, GREEN, Some(0.0), None);
    match ty {
        "bend" => arrow(m, s, "curvature", at, x, px, len, RED, None, None),
        "twist" => {
            ring(m, s, "startAngle", on_y(lo), y, len * 1.5, RED);
            ring(m, s, "endAngle", on_y(hi), y, len * 1.5, BLUE);
        }
        "squash" => {
            arrow(m, s, "factor", at + z * len * 0.5, y, py, len, RED, None, None);
            arrow(m, s, "expand", at, x, px, len, BLUE, Some(0.0), None);
        }
        "flare" => {
            arrow(m, s, "startFlareX", on_y(lo), x, px, len, RED, Some(0.0), None);
            arrow(m, s, "startFlareZ", on_y(lo), z, pz, len, BLUE, Some(0.0), None);
            arrow(m, s, "endFlareX", on_y(hi), x, px, len, RED, Some(0.0), None);
            arrow(m, s, "endFlareZ", on_y(hi), z, pz, len, BLUE, Some(0.0), None);
        }
        "sine" => {
            arrow(m, s, "amplitude", at, x, px, len, RED, None, None);
            arrow(m, s, "wavelength", at, z, pz, len, BLUE, Some(0.0), None);
        }
        _ => {}
    }
}

fn local_axes(rot: DVec3) -> DMat3 {
    DMat3::from_rotation_x(rot.x) * DMat3::from_rotation_y(rot.y) * DMat3::from_rotation_z(rot.z)
}

fn tidy_zero(v: f64) -> f64 {
    if v.abs() < 1e-9 { 0.0 } else { v }
}

fn rotation_deg(rot: DVec3) -> DVec3 {
    let d = rot * (180.0 / std::f64::consts::PI);
    DVec3::new(tidy_zero(d.x), tidy_zero(d.y), tidy_zero(d.z))
}

fn axes_euler_rad(axes: &DMat3) -> DVec3 {
    let m = |c: usize, r: usize| axes.col(c)[r];
    let t1 = m(2, 1).atan2(m(2, 2));
    let c2 = (m(0, 0) * m(0, 0) + m(1, 0) * m(1, 0)).sqrt();
    let t2 = (-m(2, 0)).atan2(c2);
    let (s1, c1) = (t1.sin(), t1.cos());
    let t3 = (s1 * m(0, 2) - c1 * m(0, 1)).atan2(c1 * m(1, 1) - s1 * m(1, 2));
    DVec3::new(tidy_zero(-t1), tidy_zero(-t2), tidy_zero(-t3))
}

fn view_basis(vp: &Viewport) -> (DVec3, DVec3, DVec3) {
    let view = vp.cam.view();
    let right = DVec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
    let up = DVec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
    let toward = DVec3::new(view.x_axis.z, view.y_axis.z, view.z_axis.z);
    (right.normalize_or_zero(), up.normalize_or_zero(), toward.normalize_or_zero())
}

fn push_named(m: &mut Manip, attr: &str, role: &str, label: &str, form: Form, color: [u8; 4], drive: Drive, hit_px: Option<f64>) {
    m.handles.push(Handle { attr: attr.into(), form, color, drive, role: role.into(), label: label.into(), hit_px });
}

fn dashed_segment(m: &mut Manip, vp: &Viewport, dpr: f64, a: DVec3, b: DVec3, c: [u8; 4]) {
    let d = b - a;
    let len = d.length();
    let dash = (vp.handle_len(a, dpr) * 0.045).max(1e-6);
    if len <= dash * 1.5 {
        m.lines.push((a, b, c));
        return;
    }
    let n = ((len / (dash * 2.0)).ceil() as usize).max(1);
    let step = d / n as f64;
    for k in 0..n {
        let p0 = a + step * (k as f64 + 0.05);
        let p1 = a + step * (k as f64 + 0.55);
        m.lines.push((p0, p1, c));
    }
}

fn push_geom_seg(m: &mut Manip, vp: &Viewport, dpr: f64, a: DVec3, b: DVec3, c: [u8; 4], dashed: bool) {
    if dashed {
        dashed_segment(m, vp, dpr, a, b, c);
    } else {
        m.lines.push((a, b, c));
    }
}

fn push_polyline(m: &mut Manip, vp: &Viewport, dpr: f64, pts: &[DVec3], c: [u8; 4], closed: bool, dashed: bool) {
    if pts.len() < 2 {
        return;
    }
    for w in pts.windows(2) {
        push_geom_seg(m, vp, dpr, w[0], w[1], c, dashed);
    }
    if closed {
        push_geom_seg(m, vp, dpr, *pts.last().unwrap(), pts[0], c, dashed);
    }
}

fn push_center_arrows(m: &mut Manip, s: &mut Session, n: &str, centre: DVec3, world: &DMat4, len: f64, role_prefix: &str, label_prefix: &str) {
    for (i, (attr, role, axis)) in [
        ("projectionCenterX", "x", DVec3::X),
        ("projectionCenterY", "y", DVec3::Y),
        ("projectionCenterZ", "z", DVec3::Z),
    ]
    .into_iter()
    .enumerate()
    {
        let (a, per) = out_axis(world, axis);
        let start = get(s, n, attr);
        let label = format!("{label_prefix} {role}");
        push_named(
            m,
            attr,
            &format!("{role_prefix}_{role}"),
            &label,
            Form::Arrow { from: centre, to: centre + a * len },
            W_AXES[i],
            Drive::Along { axis: a, start, factor: per, min: None, max: None },
            None,
        );
    }
}

fn push_rotation_controls(
    m: &mut Manip,
    centre: DVec3,
    axes: DMat3,
    world: &DMat4,
    vp: &Viewport,
    dpr: f64,
    open: bool,
    winfo: &mut WidgetInfo,
) {
    let len = vp.handle_len(centre, dpr);
    let (_, _, toward) = view_basis(vp);
    let axis_cam = if toward.length_squared() > 1e-9 { toward } else { DVec3::Z };
    let radius = len * 1.12;
    push_named(
        m,
        "__rotation_circle",
        "rotation_circle",
        "Click for rotation rings",
        Form::Ring { centre, axis: axis_cam, radius, full_circle: true },
        W_RING,
        Drive::Action(ActionKind::ShowRings),
        Some(12.0),
    );
    winfo.rotation_circle = Some((centre, radius));
    if !open {
        return;
    }
    let names = ["x", "y", "z"];
    for (i, name) in names.into_iter().enumerate() {
        let axis_obj = axes.col(i).normalize_or_zero();
        if axis_obj.length_squared() < 1e-9 {
            continue;
        }
        let (axis_w, _) = out_axis(world, axis_obj);
        push_named(
            m,
            &format!("rotate{}", name.to_uppercase()),
            &format!("rotate_{name}"),
            &format!("Rotate local {name}"),
            Form::Ring { centre, axis: axis_w, radius: len * 1.28, full_circle: false },
            W_AXES[i],
            Drive::Rotate { centre, axis: axis_w, axis_obj, start_axes: axes },
            None,
        );
    }
    let inv = DMat3::from_mat4(*world).inverse();
    let mut axis_obj = (inv * axis_cam).normalize_or_zero();
    if axis_obj.length_squared() < 1e-9 {
        axis_obj = axes.z_axis;
    }
    push_named(
        m,
        "rotate",
        "screen_roll",
        "Rotate in the view plane",
        Form::Ring { centre, axis: axis_cam, radius: len * 1.43, full_circle: true },
        W_ROLL,
        Drive::Rotate { centre, axis: axis_cam, axis_obj, start_axes: axes },
        None,
    );
}

fn push_toggle(m: &mut Manip, winfo: &mut WidgetInfo, at: DVec3, len: f64) {
    let size = len * 0.11;
    push_named(
        m,
        "__toggle",
        "toggle_mode",
        "Projection widget / transform manipulator switch",
        Form::Toggle { at, size },
        W_RED,
        Drive::Action(ActionKind::ToggleMode),
        Some(24.0),
    );
    winfo.toggle = Some((at, 24.0));
}

fn add_transform_toggle_handles(
    m: &mut Manip,
    s: &mut Session,
    n: &str,
    ty: &str,
    centre: DVec3,
    axes: DMat3,
    world: &DMat4,
    vp: &Viewport,
    dpr: f64,
    rotation_open: bool,
    winfo: &mut WidgetInfo,
) {
    let len = vp.handle_len(centre, dpr);
    push_center_arrows(m, s, n, centre, world, len * 0.85, "move", "Move projection");
    let lx = out_axis(world, axes.x_axis).0;
    let ly = out_axis(world, axes.y_axis).0;
    let lz = out_axis(world, axes.z_axis).0;
    let cube_len = len * 0.56;
    let width = get(s, n, "projectionWidth").max(1e-6);
    let height = get(s, n, "projectionHeight").max(1e-6);
    if ty == "polyPlanarProj" {
        push_named(
            m,
            "projectionWidth",
            "scale_x",
            "Scale plane width",
            Form::Cube { from: centre, to: centre + lx * cube_len },
            W_RED,
            Drive::Scale { axis: lx, start: width, len: cube_len },
            None,
        );
        push_named(
            m,
            "projectionHeight",
            "scale_y",
            "Scale plane height",
            Form::Cube { from: centre, to: centre + ly * cube_len },
            W_GREEN,
            Drive::Scale { axis: ly, start: height, len: cube_len },
            None,
        );
        push_named(
            m,
            "projectionWidth",
            "scale_z",
            "Scale plane uniformly",
            Form::Cube { from: centre, to: centre + lz * cube_len },
            W_BLUE,
            Drive::ScaleUniform { axis: lz, start_w: width, start_h: height, len: cube_len, kind: PairKind::Planar },
            None,
        );
    } else if ty == "polyCylProj" {
        push_named(
            m,
            "projectionWidth",
            "scale_x",
            "Scale cylinder radius on X",
            Form::Cube { from: centre, to: centre + lx * cube_len },
            W_RED,
            Drive::Scale { axis: lx, start: width, len: cube_len },
            None,
        );
        push_named(
            m,
            "projectionWidth",
            "scale_y",
            "Scale cylinder radius on Y",
            Form::Cube { from: centre, to: centre + ly * cube_len },
            W_GREEN,
            Drive::Scale { axis: ly, start: width, len: cube_len },
            None,
        );
        push_named(
            m,
            "projectionHeight",
            "scale_z",
            "Scale cylinder height",
            Form::Cube { from: centre, to: centre + lz * cube_len },
            W_BLUE,
            Drive::Scale { axis: lz, start: height, len: cube_len },
            None,
        );
    } else {
        for (axis, name, color) in [(lx, "x", W_RED), (ly, "y", W_GREEN), (lz, "z", W_BLUE)] {
            let start = get(s, n, "projectionWidth").max(1e-6);
            push_named(
                m,
                "projectionWidth",
                &format!("scale_{name}"),
                &format!("Scale sphere radius on {name}"),
                Form::Cube { from: centre, to: centre + axis * cube_len },
                color,
                Drive::Scale { axis, start, len: cube_len },
                None,
            );
        }
    }
    push_named(
        m,
        "__pivot",
        "pivot",
        "Projection centre pivot",
        Form::Box { at: centre, half: len * 0.07 },
        W_CYAN,
        Drive::Action(ActionKind::None),
        Some(10.0),
    );
    push_rotation_controls(m, centre, axes, world, vp, dpr, rotation_open, winfo);
}

fn projection_widget(
    s: &mut Session,
    vp: &Viewport,
    node: NodeId,
    ty: &str,
    dpr: f64,
    mode: ProjectionMode,
    rotation_open: bool,
    m: &mut Manip,
) -> Option<()> {
    let (_, world) = owner(s, node)?;
    let n = m.node.clone();
    let c = DVec3::new(get(s, &n, "projectionCenterX"), get(s, &n, "projectionCenterY"), get(s, &n, "projectionCenterZ"));
    let rot = DVec3::new(get(s, &n, "rotateX"), get(s, &n, "rotateY"), get(s, &n, "rotateZ"));
    let axes = local_axes(rot);
    let centre = world.transform_point3(c);
    let len = vp.handle_len(centre, dpr);
    let (right, up, _) = view_basis(vp);
    let kind = match ty {
        "polyPlanarProj" => "planar",
        "polyCylProj" => "cylindrical",
        _ => "spherical",
    };
    let mut winfo = WidgetInfo {
        kind: kind.into(),
        mode,
        automatic: false,
        plane_count: 0,
        planes: Vec::new(),
        rotation_deg: rotation_deg(rot),
        centre,
        toggle: None,
        toggle_corner: None,
        rotation_circle: None,
    };
    let width = get(s, &n, "projectionWidth").abs().max(1e-6);
    let height = get(s, &n, "projectionHeight").abs().max(1e-6);
    let (ax, px) = out_axis(&world, axes.x_axis);
    let (ay, py) = out_axis(&world, axes.y_axis);
    let (az, pz) = out_axis(&world, axes.z_axis);
    let p = |off: DVec3| world.transform_point3(c + off);
    let dashed = mode == ProjectionMode::Transform;
    let line_col = if dashed { W_DIM } else { W_WHITE };

    if ty == "polyPlanarProj" {
        let hw = width * 0.5;
        let hh = height * 0.5;
        let corners = [
            c + axes.x_axis * hw + axes.y_axis * hh,
            c - axes.x_axis * hw + axes.y_axis * hh,
            c - axes.x_axis * hw - axes.y_axis * hh,
            c + axes.x_axis * hw - axes.y_axis * hh,
        ];
        let pts: Vec<DVec3> = corners.iter().map(|&q| world.transform_point3(q)).collect();
        push_polyline(m, vp, dpr, &pts, line_col, true, dashed);
        if mode == ProjectionMode::Mapping {
            let corner_roles = ["uniform_scale_nw", "uniform_scale_ne", "uniform_scale_se", "uniform_scale_sw"];
            for (i, &q) in pts.iter().enumerate() {
                push_named(
                    m,
                    "__uniform_scale",
                    corner_roles[i],
                    "Uniform plane scale",
                    Form::Box { at: q, half: len * 0.075 },
                    W_CYAN,
                    Drive::UniformCorner { centre, start_w: width, start_h: height, kind: PairKind::Planar },
                    Some(11.0),
                );
            }
            for (side, role) in [(-1.0, "u_scale_left"), (1.0, "u_scale_right")] {
                let at = p(axes.x_axis * hw * side);
                let axis = ax * side;
                push_named(
                    m,
                    "projectionWidth",
                    role,
                    "Horizontal U scale",
                    Form::Dot { at },
                    W_RED,
                    Drive::Along { axis, start: width, factor: px / 0.5, min: Some(1e-4), max: None },
                    None,
                );
            }
            for (side, role) in [(-1.0, "v_scale_bottom"), (1.0, "v_scale_top")] {
                let at = p(axes.y_axis * hh * side);
                let axis = ay * side;
                push_named(
                    m,
                    "projectionHeight",
                    role,
                    "Vertical V scale",
                    Form::Dot { at },
                    W_GREEN,
                    Drive::Along { axis, start: height, factor: py / 0.5, min: Some(1e-4), max: None },
                    None,
                );
            }
            push_named(
                m,
                "__pivot",
                "pivot",
                "Projection centre pivot",
                Form::Box { at: centre, half: len * 0.075 },
                W_CYAN,
                Drive::Action(ActionKind::None),
                Some(10.0),
            );
            push_center_arrows(m, s, &n, centre, &world, len * 0.85, "move", "Move projection");
        } else {
            add_transform_toggle_handles(m, s, &n, ty, centre, axes, &world, vp, dpr, rotation_open, &mut winfo);
        }
        let screen = vp.screen();
        let ci = (0..4)
            .max_by(|&a, &b| {
                let pa = screen.project(pts[a]).map(|q| q.x - q.y).unwrap_or(-1e9);
                let pb = screen.project(pts[b]).map(|q| q.x - q.y).unwrap_or(-1e9);
                pa.total_cmp(&pb)
            })
            .unwrap_or(0);
        let corner = pts[ci];
        let diag = (corner - centre).normalize_or_zero();
        let toggle = corner + diag * len * 0.22;
        winfo.toggle_corner = Some(corner);
        push_toggle(m, &mut winfo, toggle, len);
    } else if ty == "polyCylProj" {
        let radius = width * 0.5;
        let h = height;
        let sweep_raw = get(s, &n, "projectionHorizontalSweep").abs();
        let sweep = if sweep_raw > 1e-4 { sweep_raw.min(std::f64::consts::TAU) } else { std::f64::consts::TAU };
        let full = (sweep - std::f64::consts::TAU).abs() < 1e-6;
        let segs = ((sweep / std::f64::consts::TAU) * 48.0).ceil().max(12.0) as usize;
        for zsign in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for k in 0..=segs {
                let a = sweep * k as f64 / segs as f64;
                pts.push(p(axes.x_axis * (radius * a.cos()) + axes.y_axis * (radius * a.sin()) + axes.z_axis * (h * 0.5 * zsign)));
            }
            push_polyline(m, vp, dpr, &pts, line_col, full, dashed);
        }
        for a in if full { vec![0.0] } else { vec![0.0, sweep] } {
            let base = axes.x_axis * (radius * a.cos()) + axes.y_axis * (radius * a.sin());
            push_geom_seg(m, vp, dpr, p(base - axes.z_axis * (h * 0.5)), p(base + axes.z_axis * (h * 0.5)), line_col, dashed);
        }
        if mode == ProjectionMode::Mapping {
            let roles = ["corner_nw", "corner_ne", "corner_sw", "corner_se"];
            let a_vals = [0.0, std::f64::consts::PI];
            let z_vals = [1.0, -1.0];
            let mut k = 0;
            for &za in &a_vals {
                for &zs in &z_vals {
                    let at = p(axes.x_axis * (radius * za.cos()) + axes.y_axis * (radius * za.sin()) + axes.z_axis * (h * 0.5 * zs));
                    let per_px_b = (vp.handle_len(at, 1.0) / 100.0).max(1e-6);
                    push_named(
                        m,
                        "__sweep_height",
                        roles[k % 4],
                        "Height and horizontal sweep",
                        Form::Box { at, half: len * 0.065 },
                        W_CYAN,
                        Drive::CornerPair {
                            start_a: sweep,
                            start_b: h,
                            per_px_a: 1.0 / (150.0 * dpr),
                            per_px_b,
                            min_a: 0.05,
                            max_a: std::f64::consts::TAU,
                            min_b: 1e-4,
                            max_b: 1.0e6,
                            kind: PairKind::Cylinder,
                        },
                        Some(11.0),
                    );
                    k += 1;
                }
            }
            let hlen = vp.handle_len(centre, 1.0).max(1e-6);
            for (side, role) in [(-1.0, "horizontal_sweep_left"), (1.0, "horizontal_sweep_right")] {
                let at = p(axes.x_axis * (radius * side));
                push_named(
                    m,
                    "projectionHorizontalSweep",
                    role,
                    "Horizontal sweep",
                    Form::Dot { at },
                    W_RED,
                    Drive::Along { axis: right * side, start: sweep, factor: 1.0 / hlen, min: Some(0.05), max: Some(std::f64::consts::TAU) },
                    None,
                );
            }
            for (side, role) in [(-1.0, "height_bottom"), (1.0, "height_top")] {
                let at = p(axes.z_axis * (h * 0.5 * side));
                push_named(
                    m,
                    "projectionHeight",
                    role,
                    "Vertical height",
                    Form::Dot { at },
                    W_GREEN,
                    Drive::Along { axis: az * side, start: h, factor: pz / 0.5, min: Some(1e-4), max: None },
                    None,
                );
            }
            push_named(
                m,
                "projectionWidth",
                "radius_scale",
                "Scale radius",
                Form::Box { at: centre, half: len * 0.075 },
                W_CYAN,
                Drive::Along { axis: ax, start: width, factor: px, min: Some(1e-4), max: None },
                Some(10.0),
            );
            push_named(
                m,
                "rotate",
                "roll",
                "Roll / seam orientation",
                Form::Box { at: p(axes.x_axis * radius + axes.z_axis * (h * 0.28)), half: len * 0.105 },
                W_CYAN,
                Drive::Rotate { centre, axis: az, axis_obj: axes.z_axis, start_axes: axes },
                Some(13.0),
            );
            push_center_arrows(m, s, &n, centre, &world, len * 0.85, "move", "Move projection");
            let anchor = p(-axes.x_axis * (radius * 0.95) - axes.z_axis * (h * 0.5));
            let outward = (-ax - az).normalize_or_zero();
            winfo.toggle_corner = Some(anchor);
            push_toggle(m, &mut winfo, anchor + outward * len * 0.20, len);
        } else {
            add_transform_toggle_handles(m, s, &n, ty, centre, axes, &world, vp, dpr, rotation_open, &mut winfo);
            let anchor = p(-axes.x_axis * (radius * 0.95) - axes.z_axis * (h * 0.5));
            let outward = (-ax - az).normalize_or_zero();
            winfo.toggle_corner = Some(anchor);
            push_toggle(m, &mut winfo, anchor + outward * len * 0.20, len);
        }
    } else {
        let radius = width * 0.5;
        let sweep_raw = get(s, &n, "projectionHorizontalSweep").abs();
        let sweep = if sweep_raw > 1e-4 { sweep_raw.min(std::f64::consts::TAU) } else { std::f64::consts::TAU };
        let full = (sweep - std::f64::consts::TAU).abs() < 1e-6;
        let half_v = get(s, &n, "projectionScaleV").abs().clamp(0.05, std::f64::consts::FRAC_PI_2);
        let segs = ((sweep / std::f64::consts::TAU) * 48.0).ceil().max(12.0) as usize;
        let lat_vals: Vec<f64> = if (half_v - std::f64::consts::FRAC_PI_2).abs() < 1e-4 {
            vec![-half_v, -half_v * 0.5, 0.0, half_v * 0.5, half_v]
        } else {
            vec![-half_v, 0.0, half_v]
        };
        for lat in lat_vals {
            let mut pts = Vec::new();
            for k in 0..=segs {
                let a = sweep * k as f64 / segs as f64;
                let q = axes.x_axis * (lat.cos() * a.cos()) + axes.y_axis * (lat.cos() * a.sin()) + axes.z_axis * lat.sin();
                pts.push(p(q * radius));
            }
            push_polyline(m, vp, dpr, &pts, line_col, full, dashed);
        }
        let longs: Vec<f64> = if full {
            vec![0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2]
        } else {
            let mut v = vec![0.0];
            for l in [std::f64::consts::FRAC_PI_2, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2] {
                if l < sweep {
                    v.push(l);
                }
            }
            if sweep > 1e-3 {
                v.push(sweep);
            }
            v
        };
        for a in longs {
            let mut pts = Vec::new();
            for k in 0..=24 {
                let lat = -half_v + 2.0 * half_v * k as f64 / 24.0;
                let q = axes.x_axis * (lat.cos() * a.cos()) + axes.y_axis * (lat.cos() * a.sin()) + axes.z_axis * lat.sin();
                pts.push(p(q * radius));
            }
            push_polyline(m, vp, dpr, &pts, line_col, false, dashed);
        }
        let sphere_pt = |a: f64, lat: f64| p((axes.x_axis * (lat.cos() * a.cos()) + axes.y_axis * (lat.cos() * a.sin()) + axes.z_axis * lat.sin()) * radius);
        if mode == ProjectionMode::Mapping {
            let roles = ["sweep_corner_nw", "sweep_corner_ne", "sweep_corner_sw", "sweep_corner_se"];
            let pts = [
                sphere_pt(0.0, half_v * 0.7),
                sphere_pt(std::f64::consts::PI, half_v * 0.7),
                sphere_pt(0.0, -half_v * 0.7),
                sphere_pt(std::f64::consts::PI, -half_v * 0.7),
            ];
            for (i, at) in pts.into_iter().enumerate() {
                push_named(
                    m,
                    "__sweep",
                    roles[i],
                    "Horizontal and vertical sweep",
                    Form::Box { at, half: len * 0.065 },
                    W_CYAN,
                    Drive::CornerPair {
                        start_a: sweep,
                        start_b: half_v,
                        per_px_a: 1.0 / (150.0 * dpr),
                        per_px_b: 1.0 / (150.0 * dpr),
                        min_a: 0.05,
                        max_a: std::f64::consts::TAU,
                        min_b: 0.05,
                        max_b: std::f64::consts::FRAC_PI_2,
                        kind: PairKind::Spherical,
                    },
                    Some(11.0),
                );
            }
            let hlen = vp.handle_len(centre, 1.0).max(1e-6);
            for (side, role) in [(-1.0, "horizontal_sweep_left"), (1.0, "horizontal_sweep_right")] {
                let at = sphere_pt(if side > 0.0 { 0.0 } else { std::f64::consts::PI }, 0.0);
                push_named(
                    m,
                    "projectionHorizontalSweep",
                    role,
                    "Horizontal sweep",
                    Form::Dot { at },
                    W_RED,
                    Drive::Along { axis: right * side, start: sweep, factor: 1.0 / hlen, min: Some(0.05), max: Some(std::f64::consts::TAU) },
                    None,
                );
            }
            for (side, role) in [(-1.0, "vertical_sweep_bottom"), (1.0, "vertical_sweep_top")] {
                let at = p(axes.z_axis * (radius * side));
                push_named(
                    m,
                    "projectionScaleV",
                    role,
                    "Vertical sweep",
                    Form::Dot { at },
                    W_GREEN,
                    Drive::Along { axis: az * side, start: half_v, factor: 1.0 / hlen, min: Some(0.05), max: Some(std::f64::consts::FRAC_PI_2) },
                    None,
                );
            }
            push_named(
                m,
                "projectionWidth",
                "radius_scale",
                "Scale radius",
                Form::Box { at: centre, half: len * 0.075 },
                W_CYAN,
                Drive::Along { axis: ax, start: width, factor: px, min: Some(1e-4), max: None },
                Some(10.0),
            );
            push_named(
                m,
                "rotate",
                "roll",
                "Roll / seam orientation",
                Form::Box { at: sphere_pt(0.0, half_v * 0.28), half: len * 0.105 },
                W_CYAN,
                Drive::Rotate { centre, axis: az, axis_obj: axes.z_axis, start_axes: axes },
                Some(13.0),
            );
            push_center_arrows(m, s, &n, centre, &world, len * 0.85, "move", "Move projection");
            let anchor = sphere_pt(std::f64::consts::FRAC_PI_2, -half_v * 0.55);
            let outward = (-ax - up - az).normalize_or_zero();
            winfo.toggle_corner = Some(anchor);
            push_toggle(m, &mut winfo, anchor + outward * len * 0.20, len);
        } else {
            add_transform_toggle_handles(m, s, &n, ty, centre, axes, &world, vp, dpr, rotation_open, &mut winfo);
            let anchor = sphere_pt(std::f64::consts::FRAC_PI_2, -half_v * 0.55);
            let outward = (-ax - up - az).normalize_or_zero();
            winfo.toggle_corner = Some(anchor);
            push_toggle(m, &mut winfo, anchor + outward * len * 0.20, len);
        }
    }
    m.widget = Some(winfo);
    Some(())
}

fn automatic_widget(
    s: &mut Session,
    vp: &Viewport,
    node: NodeId,
    dpr: f64,
    rotation_open: bool,
    m: &mut Manip,
) -> Option<()> {
    let items = gather(&mut s.graph);
    let item = items.iter().find(|it| aztek_scene::history::history_of(&s.graph, it.shape).contains(&node))?;
    let world = item.world;
    let mesh = item.mesh.clone();
    let n = m.node.clone();
    let planes = get(s, &n, "planes").round() as i64;
    let planes = if matches!(planes, 3 | 4 | 5 | 6 | 8 | 12) { planes } else { 6 };
    let rot = DVec3::new(get(s, &n, "rotateX"), get(s, &n, "rotateY"), get(s, &n, "rotateZ"));
    let turn = local_axes(rot);
    let pivot = DVec3::new(get(s, &n, "pivotX"), get(s, &n, "pivotY"), get(s, &n, "pivotZ"));
    let translate = DVec3::new(get(s, &n, "translateX"), get(s, &n, "translateY"), get(s, &n, "translateZ"));
    let scale = DVec3::new(get(s, &n, "scaleX"), get(s, &n, "scaleY"), get(s, &n, "scaleZ"));
    let centre_obj = pivot + translate;
    let centre = world.transform_point3(centre_obj);
    let len = vp.handle_len(centre, dpr);
    let bounds = mesh.bounds();
    let (bmin, bmax) = if bounds.valid() { (bounds.min, bounds.max) } else { (DVec3::ZERO, DVec3::ZERO) };
    let bounds_center = (bmin + bmax) * 0.5;
    let size = bmax - bmin;
    let max_extent = size.x.max(size.y).max(size.z).max(1e-4);
    let base_half = max_extent * 0.62;
    let gap = max_extent * 0.16;
    let safe = |v: f64| if !v.is_finite() || v.abs() < 1e-9 { if v.is_sign_negative() { -1e-9 } else { 1e-9 } } else { v };
    let scale = DVec3::new(safe(scale.x), safe(scale.y), safe(scale.z));
    let frames = aztek_scene::uv_ops::auto_plane_frames(planes);
    let world_lin = DMat3::from_mat4(world);
    // The base assembly is built once in the unrotated frame; the widget transform moves, turns and scales it as one.
    let forward = |p: DVec3| -> DVec3 {
        let d = p - pivot;
        let scaled = DVec3::new(d.x * scale.x, d.y * scale.y, d.z * scale.z);
        pivot + translate + turn * scaled
    };
    let axis_dir = |a: DVec3| -> DVec3 { (world_lin * (turn * a)).normalize_or_zero() };
    let mut winfo = WidgetInfo {
        kind: "automatic".into(),
        mode: ProjectionMode::Transform,
        automatic: true,
        plane_count: frames.len(),
        planes: Vec::new(),
        rotation_deg: rotation_deg(rot),
        centre,
        toggle: None,
        toggle_corner: None,
        rotation_circle: None,
    };
    let eye = vp.cam.eye();
    for fr in &frames {
        let d = fr.normal;
        let mut support = 0.0f64;
        for i in 0..8 {
            let corner = DVec3::new(
                if i & 1 == 0 { bmin.x } else { bmax.x },
                if i & 2 == 0 { bmin.y } else { bmax.y },
                if i & 4 == 0 { bmin.z } else { bmax.z },
            );
            support = support.max((corner - bounds_center).dot(d));
        }
        if support.abs() < 1e-4 {
            support = max_extent * 0.5;
        }
        let base_center = bounds_center + d * (support + gap);
        let base_corner = |su: f64, sv: f64| base_center + fr.u * (base_half * su) + fr.v * (base_half * sv);
        let q = [base_corner(-1.0, -1.0), base_corner(1.0, -1.0), base_corner(1.0, 1.0), base_corner(-1.0, 1.0)]
            .map(|p| world.transform_point3(forward(p)));
        let u_vec = (q[1] - q[0]) * 0.5;
        let v_vec = (q[3] - q[0]) * 0.5;
        let half_u = u_vec.length();
        let half_v = v_vec.length();
        let mut ud = if half_u > 1e-12 { u_vec / half_u } else { axis_dir(fr.u) };
        let mut vd = if half_v > 1e-12 { v_vec / half_v } else { axis_dir(fr.v) };
        let mut nd = u_vec.cross(v_vec).normalize_or_zero();
        if nd.length_squared() < 1e-9 {
            let fallback = axis_dir(d);
            nd = if fallback.length_squared() > 1e-9 { fallback } else { DVec3::Z };
        }
        if ud.length_squared() < 1e-9 {
            ud = nd.any_orthonormal_pair().0;
        }
        if vd.length_squared() < 1e-9 {
            vd = nd.any_orthonormal_pair().1;
        }
        let center_w = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        let outward = nd.dot((eye - center_w).normalize_or_zero()) >= 0.0;
        let color = if outward { W_AUTO_LIGHT } else { W_AUTO_DARK };
        let facing = if outward { "away" } else { "toward" };
        let alpha = if outward { 72 } else { 97 };
        m.fills.push((q, [color[0], color[1], color[2], alpha]));
        push_polyline(m, vp, dpr, &q, color, true, false);
        // The U and V axes run along two edges from the same corner, as in the approved mock-up.
        push_geom_seg(m, vp, dpr, q[0], q[1], W_RED, false);
        push_geom_seg(m, vp, dpr, q[0], q[3], W_GREEN, false);
        winfo.planes.push(PlaneInfo {
            normal: nd,
            centre: center_w,
            u: ud,
            v: vd,
            color,
            facing,
            half_u,
            half_v,
        });
    }
    let names = ["x", "y", "z"];
    for i in 0..3 {
        let attr = format!("translate{}", ["X", "Y", "Z"][i]);
        let (axis, per) = out_axis(&world, DVec3::AXES[i]);
        let start = get(s, &n, &attr);
        push_named(
            m,
            &attr,
            &format!("move_{}", names[i]),
            &format!("Move projection {}", names[i]),
            Form::Arrow { from: centre, to: centre + axis * len * 0.85 },
            W_AXES[i],
            Drive::Along { axis, start, factor: per, min: None, max: None },
            None,
        );
    }
    let cube_len = len * 0.56;
    for i in 0..3 {
        let axis_local = turn * DVec3::AXES[i];
        let (axis, _) = out_axis(&world, axis_local);
        let attr_s = format!("scale{}", ["X", "Y", "Z"][i]);
        let start = get(s, &n, &attr_s);
        push_named(
            m,
            &attr_s,
            &format!("scale_{}", names[i]),
            &format!("Scale projection {}", names[i]),
            Form::Cube { from: centre, to: centre + axis * cube_len },
            W_AXES[i],
            Drive::Scale { axis, start, len: cube_len },
            None,
        );
    }
    push_named(
        m,
        "__pivot",
        "pivot",
        "Projection centre pivot",
        Form::Box { at: centre, half: len * 0.07 },
        W_CYAN,
        Drive::Action(ActionKind::None),
        Some(10.0),
    );
    push_rotation_controls(m, centre, turn, &world, vp, dpr, rotation_open, &mut winfo);
    m.widget = Some(winfo);
    Some(())
}

/// The handle's pole vector, from its start joint, and its twist.
fn ik_handle(s: &mut Session, vp: &Viewport, node: NodeId, dpr: f64, m: &mut Manip) {
    let w = aztek_scene::rig::world(&mut s.graph, node);
    let at = w.w_axis.truncate();
    let len = vp.handle_len(at, dpr);
    for (i, attr) in ["poleVectorX", "poleVectorY", "poleVectorZ"].into_iter().enumerate() {
        arrow(m, s, attr, at, DVec3::AXES[i], 1.0, len, AXES[i], None, None);
    }
    let n = m.node.clone();
    let pole = DVec3::new(get(s, &n, "poleVectorX"), get(s, &n, "poleVectorY"), get(s, &n, "poleVectorZ"));
    m.lines.push((at, at + pole.normalize_or_zero() * len * 1.5, CYAN));
    ring(m, s, "twist", at, DVec3::Y, len * 1.3, CYAN);
}

fn camera_shape(s: &Session, node: NodeId) -> Option<NodeId> {
    let g = &s.graph;
    if g.node(node)?.ty().is_a("camera") {
        return Some(node);
    }
    aztek_scene::dag::shapes(g, node, false).into_iter().find(|&c| g.node(c).is_some_and(|n| n.ty().is_a("camera")))
}

/// The eye's translate, and the centre of interest out along the view.
fn camera(s: &mut Session, _vp: &Viewport, node: NodeId, shape: NodeId, _dpr: f64, m: &mut Manip) {
    let xf = aztek_scene::dag::transform_of(&s.graph, node);
    let w = aztek_scene::rig::world(&mut s.graph, xf);
    let at = w.w_axis.truncate();
    let forward = -w.z_axis.truncate().normalize_or_zero();
    let shape_name = s.graph.path(shape);
    let coi = get(s, &shape_name, "centerOfInterest");
    let mark = at + forward * coi;
    m.node = shape_name;
    m.lines.push((at, mark, CYAN));
    m.handles.push(Handle { attr: "centerOfInterest".into(), form: Form::Dot { at: mark }, color: CYAN, drive: Drive::Along { axis: forward, start: coi, factor: 1.0, min: Some(0.001), max: None }, role: "center_of_interest".into(), label: "Centre of interest".into(), hit_px: None });
}

fn soft_mod(s: &mut Session, vp: &Viewport, dpr: f64, m: &mut Manip) {
    let n = m.node.clone();
    let c = DVec3::new(get(s, &n, "falloffCenterX"), get(s, &n, "falloffCenterY"), get(s, &n, "falloffCenterZ"));
    let r = get(s, &n, "falloffRadius");
    let len = vp.handle_len(c, dpr);
    for (i, (axis, attr)) in [(DVec3::X, "falloffCenterX"), (DVec3::Y, "falloffCenterY"), (DVec3::Z, "falloffCenterZ")].into_iter().enumerate() {
        arrow(m, s, attr, c, axis, 1.0, len, AXES[i], None, None);
    }
    let view = vp.cam.view();
    let right = DVec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
    let up = DVec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
    size(m, s, "falloffRadius", c, right, 1.0, 1.0, CYAN);
    for k in 0..48 {
        let (a, b) = (k as f64 / 48.0 * std::f64::consts::TAU, (k + 1) as f64 / 48.0 * std::f64::consts::TAU);
        m.lines.push((c + (right * a.cos() + up * a.sin()) * r, c + (right * b.cos() + up * b.sin()) * r, CYAN));
    }
}

/// The visible arc of a rotation ring: the camera-facing half for object-axis rings, or a whole circle for
/// view-aligned rings and axes that point at the eye.
fn ring_arc(vp: &Viewport, form: &Form, n: usize) -> Vec<DVec3> {
    let Form::Ring { centre, axis, radius, full_circle } = *form else { return Vec::new() };
    let segs: Vec<(DVec3, DVec3)> = if full_circle {
        let axis = axis.normalize_or_zero();
        if axis == DVec3::ZERO {
            Vec::new()
        } else {
            let (u, v) = axis.any_orthonormal_pair();
            let point = |k| {
                let a = k as f64 / n as f64 * std::f64::consts::TAU;
                centre + (u * a.cos() + v * a.sin()) * radius
            };
            (0..n).map(|k| (point(k), point(k + 1))).collect()
        }
    } else {
        crate::viewport::camera_facing_arc(&vp.cam, axis, centre, radius, n)
    };
    let mut pts = Vec::with_capacity(segs.len() + 1);
    if let Some((first, _)) = segs.first() {
        pts.push(*first);
    }
    pts.extend(segs.iter().map(|(_, b)| *b));
    pts
}

/// A point on the visible arc of a rotation ring, for the handle's grip and its hit/draw description.
pub fn ring_grip(vp: &Viewport, h: &Handle) -> DVec3 {
    let Form::Ring { centre, .. } = h.form else { return DVec3::ZERO };
    let arc = ring_arc(vp, &h.form, 48);
    arc.get(arc.len() / 2).copied().unwrap_or(centre)
}

/// How far a pixel is from a handle, in pixels; None when it can't be seen.
fn distance(vp: &Viewport, h: &Handle, px: DVec2) -> Option<f64> {
    let screen = vp.screen();
    let seg = |a: DVec2, b: DVec2| {
        let ab = b - a;
        let t = if ab.length_squared() < 1e-9 { 0.0 } else { ((px - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
        (a + ab * t - px).length()
    };
    match &h.form {
        // Only the tips: the middle is crowded where handles share a centre, and a scale box sits inside its arrow.
        Form::Arrow { from, to } => {
            let (a, b) = screen.project_segment(*from, *to)?;
            Some(seg(a.lerp(b, 0.8), b))
        }
        Form::Cube { from, to } => {
            let (a, b) = screen.project_segment(*from, *to)?;
            Some(seg(a.lerp(b, 0.85), b.lerp(a, -0.15)))
        }
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => Some((screen.project(*at)? - px).length()),
        Form::Ring { .. } => {
            let pts = ring_arc(vp, &h.form, 48);
            pts.windows(2).filter_map(|w| screen.project_segment(w[0], w[1])).map(|(a, b)| seg(a, b)).reduce(f64::min)
        }
    }
}

/// The handle under a pixel. Dots and tips before rings, as they are the smaller targets.
pub fn hit<'a>(vp: &Viewport, m: &'a Manip, px: DVec2, dpr: f64) -> Option<&'a Handle> {
    let mut best: Option<(f64, &Handle)> = None;
    for h in &m.handles {
        let Some(d) = distance(vp, h, px) else { continue };
        let d = if matches!(h.form, Form::Ring { .. }) { d + 3.0 * dpr } else { d };
        let limit = h.hit_px.map_or(9.0, |p| p) * dpr;
        if d < limit && best.is_none_or(|b| d < b.0) {
            best = Some((d, h));
        }
    }
    best.map(|b| b.1)
}

fn ray_plane(vp: &Viewport, px: DVec2, centre: DVec3, normal: DVec3) -> Option<DVec3> {
    let n = normal.normalize_or_zero();
    if n.length_squared() < 1e-12 {
        return None;
    }
    let (o, d) = vp.cam.ray(px, vp.size());
    let denom = d.dot(n);
    if denom.abs() < 1e-5 {
        return None;
    }
    let t = (centre - o).dot(n) / denom;
    if !t.is_finite() {
        return None;
    }
    let p = o + d * t;
    Some(p)
}

fn rotation_angle(vp: &Viewport, g: &Grab, px: DVec2, centre: DVec3, axis: DVec3) -> Option<f64> {
    if let Some(rot) = &g.rot {
        if let Some(v0) = rot.v0 {
            if let Some(p) = ray_plane(vp, px, centre, axis) {
                let v = (p - centre).normalize_or_zero();
                if v.length_squared() > 1e-9 {
                    let a = axis.dot(v0.cross(v)).atan2(v0.dot(v));
                    if a.is_finite() {
                        return Some(a);
                    }
                }
            }
        }
    }
    // Edge-on rings fall back to the on-screen sweep, so a drag never spikes near the centre.
    let c = vp.screen().project(centre)?;
    let mut a = (px - c).to_angle() - (g.start - c).to_angle();
    if a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    } else if a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    let sign = -(vp.cam.eye() - centre).dot(axis).signum();
    Some(a * sign)
}

fn handle_from(h: &Handle) -> DVec3 {
    match &h.form {
        Form::Arrow { from, .. } | Form::Cube { from, .. } => *from,
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => *at,
        Form::Ring { centre, .. } => *centre,
    }
}

/// Command calls carry stored units (centimetres and radians), as the viewport tool works in them.
fn pair_write(node: &str, kind: PairKind, a: f64, b: f64) -> Write {
    match kind {
        PairKind::Planar => Write::Command {
            name: "polyPlanarProjection".into(),
            call: json!({"edit": true, "args": [node], "projectionScale": [a, b]}),
        },
        PairKind::Cylinder => Write::Command {
            name: "polyCylindricalProjection".into(),
            call: json!({"edit": true, "args": [node], "projectionScale": [a, b]}),
        },
        // The spherical command's projectionScale is [half the horizontal sweep, the vertical half-aperture].
        PairKind::Spherical => Write::Command {
            name: "polySphericalProjection".into(),
            call: json!({"edit": true, "args": [node], "projectionScale": [a * 0.5, b]}),
        },
    }
}

/// Which of the Show Manipulator tool's discrete settings a handle follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKind {
    Move,
    Rotate,
    Scale,
}

impl StepKind {
    fn index(self) -> usize {
        match self {
            StepKind::Move => 0,
            StepKind::Rotate => 1,
            StepKind::Scale => 2,
        }
    }
}

/// J held with no step configured: one current linear unit for linear handles, 15 degrees for angular ones.
fn fallback_step(angular: bool) -> f64 {
    if angular { 15.0 } else { 1.0 }
}

fn step_kind(h: &Handle) -> StepKind {
    match &h.drive {
        Drive::Rotate { .. } | Drive::Turn { .. } => StepKind::Rotate,
        Drive::Scale { .. } | Drive::ScaleUniform { .. } | Drive::UniformCorner { .. } | Drive::CornerPair { .. } => StepKind::Scale,
        Drive::Along { .. } => {
            if angular_attr(&h.attr) {
                StepKind::Rotate
            } else if h.role.starts_with("move_")
                || h.attr.starts_with("projectionCenter")
                || h.attr.starts_with("translate")
                || h.attr.starts_with("localTranslate")
                || h.attr.starts_with("poleVector")
                || h.attr.starts_with("falloffCenter")
                || h.attr.starts_with("cutPlaneCenter")
                || matches!(h.attr.as_str(), "mirrorPosition" | "centerOfInterest" | "handleTranslate")
            {
                StepKind::Move
            } else {
                // Sizes, lengths and radii: width, height, depth, radius, falloffRadius, length,
                // maximumDisplacement, dropoffDistance, projectionWidth, projectionHeight and the like.
                StepKind::Scale
            }
        }
        _ => StepKind::Move,
    }
}

fn angular_attr(attr: &str) -> bool {
    matches!(attr, "projectionHorizontalSweep" | "projectionScaleV" | "startAngle" | "endAngle" | "twist" | "wedgeAngle" | "cutPlaneRotateX" | "cutPlaneRotateY" | "cutPlaneRotateZ")
}

/// The active step in stored units (cm for linear attributes, radians for angular ones), or None when snapping is off.
/// The configured step is in the current linear unit or in degrees, as shown in the Tool Settings pane.
fn active_step(vp: &Viewport, kind: StepKind, angular: bool) -> Option<(f64, bool)> {
    let cfg = vp.show_manip_step[kind.index()];
    if !cfg.on && !vp.discrete_hold {
        return None;
    }
    let user_step = if cfg.step > 0.0 { cfg.step } else { fallback_step(angular) };
    let step = if angular { user_step * aztek_ops::units::rad_per_unit() } else { user_step * aztek_ops::units::cm_per_unit() };
    (step > 0.0).then_some((step, cfg.relative))
}

/// Quantize to whole steps either from the drag's start (relative) or of the attribute itself (absolute).
fn quantize(v: f64, start: f64, step: f64, relative: bool) -> f64 {
    if relative {
        start + ((v - start) / step).round() * step
    } else {
        (v / step).round() * step
    }
}

fn eval_drive(vp: &Viewport, g: &Grab, px: DVec2, dpr: f64) -> Option<Write> {
    let h = &g.handle;
    let screen = vp.screen();
    let delta = px - g.start;
    let along = |axis: DVec3, from: DVec3, scale: f64| -> Option<f64> {
        let c = screen.project(from)?;
        let tip = screen.project(from + axis * scale)?;
        let d = tip - c;
        (d.length_squared() > 1e-6).then(|| delta.dot(d) / d.length_squared() * scale)
    };
    let from = handle_from(h);
    let unit = vp.handle_len(from, 1.0);
    match &h.drive {
        Drive::Along { axis, start: v0, factor, min, max } => {
            let mut v = v0 + factor * along(*axis, from, unit)?;
            if let Some((step, rel)) = active_step(vp, step_kind(h), angular_attr(&h.attr)) {
                v = quantize(v, *v0, step, rel);
            }
            if let Some(lo) = min {
                v = v.max(*lo);
            }
            if let Some(hi) = max {
                v = v.min(*hi);
            }
            Some(Write::Attr { node: g.node.clone(), attr: h.attr.clone(), value: v })
        }
        Drive::Scale { axis, start: v0, len } => {
            let mut v = v0 * (1.0 + along(*axis, from, unit)? / len).max(0.001);
            if let Some((step, rel)) = active_step(vp, StepKind::Scale, false) {
                v = quantize(v, *v0, step, rel).max(0.001);
            }
            Some(Write::Attr { node: g.node.clone(), attr: h.attr.clone(), value: v })
        }
        Drive::Turn { centre, axis, start: v0, factor } => {
            let c = screen.project(*centre)?;
            let mut a = (px - c).to_angle() - (g.start - c).to_angle();
            if a > std::f64::consts::PI {
                a -= std::f64::consts::TAU;
            } else if a < -std::f64::consts::PI {
                a += std::f64::consts::TAU;
            }
            let mut v = v0 + factor * a * -(vp.cam.eye() - *centre).dot(*axis).signum();
            if let Some((step, rel)) = active_step(vp, StepKind::Rotate, true) {
                v = quantize(v, *v0, step, rel);
            }
            Some(Write::Attr { node: g.node.clone(), attr: h.attr.clone(), value: v })
        }
        Drive::Rotate { centre, axis, axis_obj, start_axes } => {
            let mut angle = rotation_angle(vp, g, px, *centre, *axis)?;
            if let Some((step, _)) = active_step(vp, StepKind::Rotate, true) {
                angle = quantize(angle, 0.0, step, true);
            }
            let axis_obj = axis_obj.normalize_or_zero();
            if axis_obj.length_squared() < 1e-12 {
                return None;
            }
            let new_axes = DMat3::from_axis_angle(axis_obj, angle) * *start_axes;
            Some(Write::Vec3 { node: g.node.clone(), attr: "rotate".into(), value: axes_euler_rad(&new_axes) })
        }
        Drive::UniformCorner { centre, start_w, start_h, kind } => {
            let c = screen.project(*centre)?;
            let d0 = (g.start - c).length();
            let mut ratio = if d0 > 6.0 * dpr {
                ((px - c).length() / d0).clamp(0.02, 100.0)
            } else {
                let dir = (g.start - c).normalize_or_zero();
                (1.0 + delta.dot(dir).max(-40.0 * dpr) / (80.0 * dpr)).clamp(0.02, 100.0)
            };
            if let Some((step, rel)) = active_step(vp, StepKind::Scale, false) {
                // One snapped ratio keeps width and height proportional, as an unsnapped corner drag does.
                let step_ratio = step / start_w.max(*start_h).max(1e-6);
                ratio = quantize(ratio, 1.0, step_ratio, rel).max(1e-4 / start_w.max(*start_h).max(1e-6));
            }
            Some(pair_write(&g.node, *kind, start_w * ratio, start_h * ratio))
        }
        Drive::CornerPair { start_a, start_b, per_px_a, per_px_b, min_a, max_a, min_b, max_b, kind } => {
            let mut a = start_a + delta.x * per_px_a;
            if let Some((step, rel)) = active_step(vp, StepKind::Rotate, true) {
                a = quantize(a, *start_a, step, rel);
            }
            let a = a.clamp(*min_a, *max_a);
            let mut b = start_b - delta.y * per_px_b;
            let spherical = *kind == PairKind::Spherical;
            if let Some((step, rel)) = active_step(vp, if spherical { StepKind::Rotate } else { StepKind::Scale }, spherical) {
                b = quantize(b, *start_b, step, rel);
            }
            let b = b.clamp(*min_b, *max_b);
            Some(pair_write(&g.node, *kind, a, b))
        }
        Drive::ScaleUniform { axis, start_w, start_h, len, kind } => {
            let mut f = (1.0 + along(*axis, from, unit)? / len).max(0.001);
            if let Some((step, rel)) = active_step(vp, StepKind::Scale, false) {
                let step_f = step / start_w.max(*start_h).max(1e-6);
                f = quantize(f, 1.0, step_f, rel).max(0.001);
            }
            Some(pair_write(&g.node, *kind, start_w * f, start_h * f))
        }
        Drive::Action(_) | Drive::Space => None,
    }
}

fn apply_write(core: &mut Core, w: &Write, silent: bool) -> bool {
    // The viewport tool and its handles work in stored units, even when a test or another caller drives them directly.
    aztek_ops::units::stored(|| {
        let mut call = |name: &str, call: Value| -> bool {
            if silent {
                core.exec_silent(name, call).is_ok()
            } else {
                core.exec(name, call).is_ok()
            }
        };
        match w {
            Write::Attr { node, attr, value } => {
                let plug = format!("{node}.{attr}");
                call("setAttr", json!({"args": [plug, value]}))
            }
            Write::Vec3 { node, attr, value } => {
                let plug = format!("{node}.{attr}");
                call("setAttr", json!({"args": [plug, value.x, value.y, value.z]}))
            }
            Write::Command { name, call: c } => call(name, c.clone()),
        }
    })
}

/// The value a scalar drag from start to px gives.
pub fn value_at(vp: &Viewport, h: &Handle, start: DVec2, px: DVec2) -> Option<f64> {
    let screen = vp.screen();
    let delta = px - start;
    let along = |axis: DVec3, from: DVec3, scale: f64| -> Option<f64> {
        let c = screen.project(from)?;
        let tip = screen.project(from + axis * scale)?;
        let d = tip - c;
        (d.length_squared() > 1e-6).then(|| delta.dot(d) / d.length_squared() * scale)
    };
    let from = handle_from(h);
    let unit = vp.handle_len(from, 1.0);
    match &h.drive {
        Drive::Along { axis, start: v0, factor, min, max } => {
            let mut v = v0 + factor * along(*axis, from, unit)?;
            if let Some(lo) = min {
                v = v.max(*lo);
            }
            if let Some(hi) = max {
                v = v.min(*hi);
            }
            Some(v)
        }
        Drive::Scale { axis, start: v0, len } => Some(v0 * (1.0 + along(*axis, from, unit)? / len).max(0.001)),
        Drive::Turn { centre, axis, start: v0, factor } => {
            let c = screen.project(*centre)?;
            let mut a = (px - c).to_angle() - (start - c).to_angle();
            if a > std::f64::consts::PI {
                a -= std::f64::consts::TAU;
            } else if a < -std::f64::consts::PI {
                a += std::f64::consts::TAU;
            }
            Some(v0 + factor * a * -(vp.cam.eye() - *centre).dot(*axis).signum())
        }
        _ => None,
    }
}

/// The tool's mouse: kind 0 press, 1 move, else release. None leaves it to the view, which selects as usual.
pub fn mouse(core: &mut Core, vp: &Viewport, kind: i32, button: i32, px: DVec2, buttons: i32, dpr: f64) -> Option<bool> {
    match kind {
        0 => {
            let m = pick(core, vp, dpr)?;
            let chosen = match button {
                1 => hit(vp, &m, px, dpr).cloned(),
                // A middle drag takes the handle under the mouse or the highlighted channel's.
                2 => hit(vp, &m, px, dpr).cloned().or_else(|| {
                    let a = core.node_manip.active_attr.clone()?;
                    m.handles.iter().find(|h| h.attr == a).cloned()
                }),
                _ => None,
            }?;
            if matches!(chosen.drive, Drive::Space) {
                core.node_manip.world = !core.node_manip.world;
                core.node_manip.action_press = true;
                core.version += 1;
                return Some(true);
            }
            if let Drive::Action(action) = chosen.drive {
                match action {
                    ActionKind::ToggleMode => {
                        core.node_manip.projection_mode = match core.node_manip.projection_mode {
                            ProjectionMode::Mapping => ProjectionMode::Transform,
                            ProjectionMode::Transform => ProjectionMode::Mapping,
                        };
                        core.node_manip.rotation_open = false;
                    }
                    ActionKind::ShowRings => {
                        core.node_manip.rotation_open = !core.node_manip.rotation_open;
                    }
                    ActionKind::None => {}
                }
                core.node_manip.action_press = true;
                core.version += 1;
                return Some(true);
            }
            let rot = match &chosen.drive {
                Drive::Rotate { centre, axis, .. } => {
                    let v0 = ray_plane(vp, px, *centre, *axis).map(|p| (p - *centre).normalize_or_zero()).filter(|v| v.length_squared() > 1e-9);
                    Some(RotGrab { v0 })
                }
                _ => None,
            };
            core.node_manip.grab = Some(Grab { handle: chosen, node: m.node, start: px, applied: false, last: None, rot });
            Some(true)
        }
        1 => {
            if let Some(mut g) = core.node_manip.grab.take() {
                if let Some(w) = eval_drive(vp, &g, px, dpr) {
                    if g.applied {
                        core.retract_preview();
                    }
                    g.applied = apply_write(core, &w, true);
                    g.last = g.applied.then_some(w);
                }
                core.node_manip.grab = Some(g);
                return Some(true);
            }
            if buttons == 0 {
                let role = pick(core, vp, dpr).and_then(|m| hit(vp, &m, px, dpr).map(|h| h.role.clone()));
                if role != core.node_manip.hover {
                    core.node_manip.hover = role;
                    return Some(true);
                }
            }
            None
        }
        _ => {
            if core.node_manip.action_press {
                core.node_manip.action_press = false;
                return Some(true);
            }
            let g = core.node_manip.grab.take()?;
            if g.applied {
                core.retract_preview();
                if let Some(w) = g.last {
                    let _ = apply_write(core, &w, false);
                }
            }
            Some(true)
        }
    }
}

fn push_billboard(out: &mut Vec<(DVec3, DVec3, [u8; 4])>, vp: &Viewport, at: DVec3, half: f64, c: [u8; 4]) {
    let view = vp.cam.view();
    let right = DVec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x).normalize_or_zero();
    let up = DVec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y).normalize_or_zero();
    let q = [at - right * half - up * half, at + right * half - up * half, at + right * half + up * half, at - right * half + up * half];
    for i in 0..4 {
        out.push((q[i], q[(i + 1) % 4], c));
    }
}

fn push_toggle_mark(out: &mut Vec<(DVec3, DVec3, [u8; 4])>, vp: &Viewport, at: DVec3, size: f64, c: [u8; 4]) {
    let view = vp.cam.view();
    let right = DVec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x).normalize_or_zero();
    let up = DVec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y).normalize_or_zero();
    let top = at + up * size * 0.75;
    out.push((top - right * size * 0.8, top + right * size * 0.8, c));
    out.push((top, at - up * size * 0.9, c));
}

/// Filled translucent quads under the widget's lines, such as Automatic Mapping's projection planes.
pub fn draw_fills(core: &mut Core, vp: &Viewport, dpr: f64) -> Vec<([DVec3; 4], [u8; 4])> {
    pick(core, vp, dpr).map(|m| m.fills).unwrap_or_default()
}

/// The lines to draw, world space, with the hovered or dragged handle and the highlighted channel in yellow.
pub fn draw_lines(core: &mut Core, vp: &Viewport, dpr: f64) -> Vec<(DVec3, DVec3, [u8; 4])> {
    let Some(m) = pick(core, vp, dpr) else { return Vec::new() };
    let st = &core.node_manip;
    let lit = st.grab.as_ref().map(|g| g.handle.role.clone()).or_else(|| st.hover.clone()).or_else(|| st.active_attr.clone());
    let mut out = m.lines.clone();
    for h in &m.handles {
        let c = if lit.as_deref() == Some(h.role.as_str()) || lit.as_deref() == Some(h.attr.as_str()) { ACTIVE } else { h.color };
        match &h.form {
            Form::Arrow { from, to } => {
                out.push((*from, *to, c));
                let d = *to - *from;
                let (u, v) = d.normalize_or_zero().any_orthonormal_pair();
                let k = d.length() * 0.08;
                let base = *to - d * 0.2;
                for w in [u, -u, v, -v] {
                    out.push((*to, base + w * k, c));
                }
            }
            Form::Cube { from, to } => {
                out.push((*from, *to, c));
                push_box(&mut out, *to, (*to - *from).length() * 0.08, c);
            }
            Form::Ring { .. } => {
                for w in ring_arc(vp, &h.form, 48).windows(2) {
                    out.push((w[0], w[1], c));
                }
            }
            Form::Dot { at } => push_box(&mut out, *at, vp.handle_len(*at, dpr) * 0.06, c),
            Form::Box { at, half } => push_billboard(&mut out, vp, *at, *half, c),
            Form::Toggle { at, size } => push_toggle_mark(&mut out, vp, *at, *size, c),
        }
    }
    out
}

fn push_box(out: &mut Vec<(DVec3, DVec3, [u8; 4])>, at: DVec3, k: f64, c: [u8; 4]) {
    let corner = |i: usize| at + DVec3::new(if i & 1 == 0 { -k } else { k }, if i & 2 == 0 { -k } else { k }, if i & 4 == 0 { -k } else { k });
    for i in 0..8usize {
        for bit in [1usize, 2, 4] {
            if i & bit == 0 {
                out.push((corner(i), corner(i | bit), c));
            }
        }
    }
}

fn vec_json(v: DVec3) -> Value {
    json!([v.x, v.y, v.z])
}

fn color_json(c: [u8; 4]) -> Value {
    json!(c)
}

/// The active projection widget's live description, for UI checks and diagnostics: handles, roles, screen positions,
/// plane facing, rotation status and the camera it leaves untouched.
pub fn describe(core: &mut Core, vp: &Viewport, dpr: f64) -> Value {
    let (yaw, pitch, roll, coi, eye, ortho, dir_to_eye) = {
        let c = &vp.cam;
        (c.yaw, c.pitch, c.roll, c.coi, c.eye(), c.ortho(), c.dir_to_eye())
    };
    let camera = json!({
        "yaw": yaw, "pitch": pitch, "roll": roll,
        "coi": vec_json(coi), "eye": vec_json(eye),
        "ortho": ortho, "dirToEye": vec_json(dir_to_eye),
        "rotation": [yaw, pitch],
        "status": format!("Rotation: {:.2} {:.2}", yaw, pitch),
    });
    let Some(m) = pick(core, vp, dpr) else {
        return json!({"active": false, "camera": camera});
    };
    let screen = vp.screen();
    let handles: Vec<Value> = m
        .handles
        .iter()
        .map(|h| {
            let (grip, form) = match &h.form {
                Form::Arrow { from, to } => (*to, json!({"type": "arrow", "from": vec_json(*from), "to": vec_json(*to)})),
                Form::Cube { from, to } => (*to, json!({"type": "cube", "from": vec_json(*from), "to": vec_json(*to)})),
                Form::Dot { at } => (*at, json!({"type": "dot", "at": vec_json(*at)})),
                Form::Box { at, half } => (*at, json!({"type": "box", "at": vec_json(*at), "half": half})),
                Form::Toggle { at, size } => (*at, json!({"type": "toggle", "at": vec_json(*at), "size": size})),
                Form::Ring { centre, axis, radius, full_circle } => {
                    let arc = ring_arc(vp, &h.form, 48);
                    let grip = arc.get(arc.len() / 2).copied().unwrap_or(*centre);
                    let points: Vec<Value> = arc.iter().map(|&p| vec_json(p)).collect();
                    (grip, json!({"type": "ring", "centre": vec_json(*centre), "axis": vec_json(*axis), "radius": radius, "fullCircle": full_circle, "grip": vec_json(grip), "arc": points}))
                }
            };
            let p = screen.project(grip);
            let logical = p.map(|q| [q.x / dpr, q.y / dpr]);
            json!({
                "attr": h.attr, "role": h.role, "label": h.label,
                "color": color_json(h.color), "form": form,
                "world": vec_json(grip),
                "screen": p.map(|q| [q.x, q.y]),
                "screenLogical": logical,
                "hitRadiusPx": h.hit_px.unwrap_or(9.0),
            })
        })
        .collect();
    let widget = if let Some(w) = &m.widget {
        let planes: Vec<Value> = w
            .planes
            .iter()
            .map(|p| {
                json!({
                    "normal": vec_json(p.normal), "centre": vec_json(p.centre),
                    "u": vec_json(p.u), "v": vec_json(p.v),
                    "color": color_json(p.color), "facing": p.facing,
                    "halfU": p.half_u, "halfV": p.half_v,
                })
            })
            .collect();
        let rotation_status = format!("Rotation(deg): {:.2} {:.2} {:.2}", w.rotation_deg.x, w.rotation_deg.y, w.rotation_deg.z);
        json!({
            "kind": w.kind,
            "mode": if w.mode == ProjectionMode::Transform { "transform" } else { "mapping" },
            "automatic": w.automatic,
            "planeCount": w.plane_count,
            "planes": planes,
            "rotationDeg": vec_json(w.rotation_deg),
            "rotationStatus": rotation_status,
            "cameraRotationStatus": format!("Rotation: {:.2} {:.2}", yaw, pitch),
            "rotationOpen": core.node_manip.rotation_open,
            "toggle": w.toggle.map(|(at, hit)| {
                let p = screen.project(at);
                json!({
                    "world": vec_json(at),
                    "screen": p.map(|q| [q.x, q.y]),
                    "screenLogical": p.map(|q| [q.x / dpr, q.y / dpr]),
                    "hitRadiusPx": hit,
                })
            }),
            "toggleGapPx": match (w.toggle, w.toggle_corner) {
                (Some((at, _)), Some(corner)) => {
                    match (screen.project(at), screen.project(corner)) {
                        (Some(a), Some(b)) => Some((a - b).length() / dpr),
                        _ => None,
                    }
                }
                _ => None,
            },
            "rotationCircle": w.rotation_circle.map(|(at, radius)| {
                let p = screen.project(at);
                json!({"world": vec_json(at), "radius": radius, "screen": p.map(|q| [q.x, q.y]), "screenLogical": p.map(|q| [q.x / dpr, q.y / dpr])})
            }),
            "rings": handles_collect_rings(&handles),
        })
    } else {
        Value::Null
    };
    let mut line_colors: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for (_, _, c) in &m.lines {
        *line_colors.entry(format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).or_insert(0) += 1;
    }
    let mut fill_colors: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for (_, c) in &m.fills {
        *fill_colors.entry(format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).or_insert(0) += 1;
    }
    json!({
        "active": true,
        "node": m.node,
        "widget": widget,
        "handles": handles,
        "lineCount": m.lines.len(),
        "lineColors": line_colors,
        "fillCount": m.fills.len(),
        "fillColors": fill_colors,
        "hover": core.node_manip.hover,
        "grab": core.node_manip.grab.as_ref().map(|g| g.handle.role.clone()),
        "camera": camera,
    })
}

fn handles_collect_rings(handles: &[Value]) -> Vec<Value> {
    handles
        .iter()
        .filter(|h| h["form"]["type"] == "ring")
        .map(|h| json!({"role": h["role"], "attr": h["attr"], "color": h["color"], "form": h["form"], "screenLogical": h["screenLogical"]}))
        .collect()
}

/// The small readout over the widget while rotation is open or dragged: three projection angles, never camera orbit.
pub fn status_texts(core: &mut Core, vp: &Viewport, dpr: f64) -> Vec<(DVec3, String, [u8; 4])> {
    let Some(m) = pick(core, vp, dpr) else { return Vec::new() };
    let Some(w) = &m.widget else { return Vec::new() };
    let rotating = core.node_manip.rotation_open || core.node_manip.grab.as_ref().is_some_and(|g| matches!(g.handle.drive, Drive::Rotate { .. }));
    if !rotating {
        return Vec::new();
    }
    let (_, up, _) = view_basis(vp);
    let at = w.centre + up * vp.handle_len(w.centre, dpr) * 1.5;
    let text = format!("Rotation(deg): {:.1} {:.1} {:.1}", w.rotation_deg.x, w.rotation_deg.y, w.rotation_deg.z);
    vec![(at, text, [255, 255, 255, 255])]
}
