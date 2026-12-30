//! Cameras: the camera shape with the reference's attributes and the camera command. The four default cameras (persp, top, front,
//! side) and the default sets belong to the application's scene, made by `make_defaults`.

use std::any::Any;
use std::sync::Arc;

use aztek_ops::{fail, ArgType, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat3, DVec3};
use serde_json::{json, Value};

use crate::attr_defs::{bool_attr, float_attr_short};
use crate::graph::{Graph, SelectMode};
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, NodeId, PlugValue, NO_NODE};
use crate::rig::plug;
use crate::session::Session;
use crate::transform::{DagNode, Shape, Transform};

pub const TYPE: &str = "camera";
/// Camera bookmarks.
pub const VIEW_TYPE: &str = "cameraView";
pub const FOCAL_LENGTH: usize = Shape::COUNT;
pub const H_APERTURE: usize = Shape::COUNT + 1;
pub const V_APERTURE: usize = Shape::COUNT + 2;
pub const NEAR_CLIP: usize = Shape::COUNT + 3;
pub const FAR_CLIP: usize = Shape::COUNT + 4;
pub const ORTHOGRAPHIC: usize = Shape::COUNT + 5;
pub const ORTHO_WIDTH: usize = Shape::COUNT + 6;
pub const COI: usize = Shape::COUNT + 7;
pub const LENS_SQUEEZE: usize = Shape::COUNT + 8;
pub const RENDERABLE: usize = Shape::COUNT + 9;
pub const IMAGE_NAME: usize = Shape::COUNT + 10;
pub const DEPTH_NAME: usize = Shape::COUNT + 11;
pub const MASK_NAME: usize = Shape::COUNT + 12;
pub const HOME_COMMAND: usize = Shape::COUNT + 13;
/// Past the ones named here, up to this flag, are plain stored values.
pub const STARTUP: usize = Shape::COUNT + 72;

fn short_bool(name: &str, short: &str, value: bool) -> crate::plug::AttrDef {
    crate::plug::AttrDef { short_name: short.into(), flags: flags::INPUT | flags::STORABLE, ..bool_attr(name, value, "") }
}

fn short_text(name: &str, short: &str) -> crate::plug::AttrDef {
    crate::plug::AttrDef { name: name.into(), short_name: short.into(), ty: crate::plug::PlugType::String, default_value: PlugValue::String(String::new()), flags: flags::INPUT | flags::STORABLE, ..Default::default() }
}

/// Whether a camera is a startup camera, which can't be deleted until `camera -e -startupCamera off` says so.
pub fn is_startup(g: &Graph, id: NodeId) -> bool {
    shape_of(g, id).and_then(|sh| g.node(sh)).is_some_and(|n| n.bool(STARTUP))
}

/// The attributes beyond the view's own, for files: (attribute index, short name).
pub fn plain_attrs(g: &Graph, shape: NodeId) -> Vec<(usize, String)> {
    let Some(n) = g.node(shape) else { return Vec::new() };
    (RENDERABLE..STARTUP).map(|i| (i, n.ty().attrs[i].short_name.clone())).collect()
}

struct CameraShape;

impl NodeBehavior for CameraShape {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        Shape::compute_matrices(d);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        types::register_builtins();
        let shape = types::find("shape").expect("shape");
        let stored = |d: crate::plug::AttrDef| crate::plug::AttrDef { flags: flags::INPUT | flags::STORABLE, ..d };
        types::register_type(NodeType {
            name: TYPE.into(),
            base: Some(shape),
            dag: true,
            icon: "camera".into(),
            doc: "A camera: what a view looks through.".into(),
            own_attrs: vec![
                float_attr_short("focalLength", "fl", 35.0, "Focal length, mm.", Some(2.5), Some(100000.0)),
                stored(float_attr_short("horizontalFilmAperture", "hfa", 1.41732, "Film width, inches.", Some(0.0001), None)),
                stored(float_attr_short("verticalFilmAperture", "vfa", 0.94488, "Film height, inches.", Some(0.0001), None)),
                stored(float_attr_short("nearClipPlane", "ncp", 0.1, "Near clip distance.", Some(0.0), None)),
                stored(float_attr_short("farClipPlane", "fcp", 10000.0, "Far clip distance.", Some(0.0), None)),
                stored(crate::plug::AttrDef { short_name: "o".into(), ..bool_attr("orthographic", false, "No perspective.") }),
                stored(float_attr_short("orthographicWidth", "ow", 30.0, "View width when orthographic.", Some(1e-6), None)),
                stored(float_attr_short("centerOfInterest", "coi", 5.0, "Distance to what the camera tumbles about.", Some(1e-6), None)),
                stored(float_attr_short("lensSqueezeRatio", "lsr", 1.0, "Lens squeeze.", Some(0.0), None)),
                // Kept for scripts and files; the views read the ones above.
                short_bool("renderable", "rnd", true),
                short_text("imageName", "imn"),
                short_text("depthName", "den"),
                short_text("maskName", "man"),
                short_text("homeCommand", "hc"),
                short_bool("image", "img", true),
                short_bool("mask", "ma", true),
                short_bool("depth", "dep", false),
                short_bool("displayFilmGate", "dfg", false),
                short_bool("displayResolution", "dr", false),
                short_bool("displayGateMask", "dgm", true),
                short_bool("displaySafeAction", "dsa", false),
                short_bool("displaySafeTitle", "dst", false),
                short_bool("displayFieldChart", "dfc", false),
                short_bool("displayFilmOrigin", "dfo", false),
                short_bool("displayFilmPivot", "dfp", false),
                short_bool("displayCameraNearClip", "cnc", false),
                short_bool("displayCameraFarClip", "cfp", false),
                short_bool("displayCameraFrustum", "dcf", false),
                short_bool("depthOfField", "dof", false),
                short_bool("motionBlur", "mb", false),
                short_bool("journalCommand", "jc", false),
                short_bool("panZoomEnabled", "pze", false),
                short_bool("renderPanZoom", "rpz", false),
                short_bool("shakeEnabled", "se", false),
                short_bool("bestFitClippingPlanes", "bfc", true),
                short_bool("clippingPlanes", "cp", true),
                stored(float_attr_short("filmFit", "ff", 1.0, "Film fit.", None, None)),
                stored(float_attr_short("filmFitOffset", "ffo", 0.0, "Film fit offset.", None, None)),
                stored(float_attr_short("horizontalFilmOffset", "hfo", 0.0, "Film offset across.", None, None)),
                stored(float_attr_short("verticalFilmOffset", "vfo", 0.0, "Film offset up.", None, None)),
                stored(float_attr_short("fStop", "fs", 5.6, "Lens f-stop.", None, None)),
                stored(float_attr_short("focusDistance", "fd", 5.0, "Focus distance.", None, None)),
                stored(float_attr_short("focusRegionScale", "frs", 1.0, "Focus region scale.", None, None)),
                // =============================================================
                // Harold
                // Camera depth-of-field attributes, as the reference's renderer has them.
                // Independent of Aztek's native camera controls above.
                // =============================================================
                stored(float_attr_short(
                    "ai_focus_distance",
                    "ai_focus_distance",
                    5.0,
                    "Harold: Focus distance, in scene world units.",
                    Some(0.0),
                    None,
                )),
                stored(float_attr_short(
                    "ai_aperture_size",
                    "ai_aperture_size",
                    0.0,
                    "Harold: Aperture size, in scene world units.",
                    Some(0.0),
                    None,
                )),
                stored(crate::plug::AttrDef {
                    name: "ai_aperture_blades".into(),
                    short_name: "ai_aperture_blades".into(),
                    ty: crate::plug::PlugType::Int,
                    default_value: PlugValue::Int(0),
                    doc: "Harold: Aperture blade count. Zero produces circular bokeh.".into(),
                    ..Default::default()
                }),
				// Harold: camera settings, as the reference's renderer has them.
				stored(crate::plug::AttrDef {
					name: "ai_edof".into(),
					short_name: "ai_edof".into(),
					ty: crate::plug::PlugType::Bool,
					default_value: PlugValue::Bool(false),
					doc: "Harold: Enable extended depth of field.".into(),
					..Default::default()
				}),
				stored(crate::plug::AttrDef {
					name: "ai_translator".into(),
					short_name: "ai_translator".into(),
					ty: crate::plug::PlugType::String,
					default_value: PlugValue::String("perspective".into()),
					doc: "Harold: Camera projection translator.".into(),
					..Default::default()
				}),
                stored(float_attr_short("shutterAngle", "sa", 144.0, "Shutter angle, degrees.", None, None)),
                stored(float_attr_short("cameraScale", "cs", 1.0, "Camera scale.", None, None)),
                stored(float_attr_short("locatorScale", "lls", 1.0, "Icon scale.", None, None)),
                stored(float_attr_short("overscan", "ovr", 1.0, "How much past the gate a view shows.", None, None)),
                stored(float_attr_short("preScale", "psc", 1.0, "Pre scale.", None, None)),
                stored(float_attr_short("postScale", "ptsc", 1.0, "Post scale.", None, None)),
                stored(float_attr_short("horizontalPan", "hpn", 0.0, "Pan across.", None, None)),
                stored(float_attr_short("verticalPan", "vpn", 0.0, "Pan up.", None, None)),
                stored(float_attr_short("zoom", "zom", 1.0, "Pan and zoom's zoom.", None, None)),
                stored(float_attr_short("horizontalShake", "hs", 0.0, "Shake across.", None, None)),
                stored(float_attr_short("verticalShake", "vs", 0.0, "Shake up.", None, None)),
                stored(float_attr_short("threshold", "tthd", 0.9, "Depth threshold.", None, None)),
                // Film roll and translate, shake overscan and stereo image translate: kept for scripts and files; the
                // views don't read them yet.
                stored(crate::plug::AttrDef { short_name: "fro".into(), flags: flags::INPUT | flags::STORABLE, ..crate::attr_defs::enum_attr("filmRollOrder", &["Rotate-Translate", "Translate-Rotate"], 0, "Film roll order.") }),
                stored(float_attr_short("filmRollValue", "frv", 0.0, "Film roll, degrees.", None, None)),
                stored(float_attr_short("filmTranslateH", "fth", 0.0, "Film translate across.", None, None)),
                stored(float_attr_short("filmTranslateV", "ftv", 0.0, "Film translate up.", None, None)),
                stored(float_attr_short("horizontalRollPivot", "hrp", 0.0, "Film roll pivot across, inches.", None, None)),
                stored(float_attr_short("verticalRollPivot", "vrp", 0.0, "Film roll pivot up, inches.", None, None)),
                stored(float_attr_short("shakeOverscan", "sos", 1.0, "Overscan for the shake.", None, None)),
                short_bool("shakeOverscanEnabled", "soe", false),
                stored(float_attr_short("stereoHorizontalImageTranslate", "hit", 0.0, "Stereo image translate across.", None, None)),
                short_bool("stereoHorizontalImageTranslateEnabled", "hte", false),
                // The gate mask: what the view shows outside the gate, in this colour at this opacity.
                stored(float_attr_short("displayGateMaskOpacity", "dgo", 0.7, "How opaque the gate mask is.", Some(0.0), Some(1.0))),
                crate::harold_nodes::c("displayGateMaskColor", "dgc", [0.5, 0.5, 0.5], flags::INPUT | flags::STORABLE),
                // Not an attribute of the reference's: its startup flag is internal. Hidden, cleared by camera -e -sc off.
                crate::plug::AttrDef { flags: flags::INPUT | flags::HIDDEN | flags::UNIQUE, ..short_bool("aztekStartupCamera", "azsc", false) },
                // The image planes attached to it: each one's message.
                crate::plug::AttrDef {
                    name: "imagePlane".into(),
                    short_name: "ip".into(),
                    ty: crate::plug::PlugType::Int,
                    default_value: crate::plug::PlugValue::Int(0),
                    flags: flags::INPUT | flags::ARRAY | flags::MESSAGE | flags::HIDDEN,
                    doc: "Image planes attached to the camera.".into(),
                    ..Default::default()
                },
                // Its bookmarks: each cameraView's message.
                crate::plug::AttrDef {
                    name: "bookmarks".into(),
                    short_name: "b".into(),
                    ty: crate::plug::PlugType::Int,
                    default_value: crate::plug::PlugValue::Int(0),
                    flags: flags::INPUT | flags::ARRAY | flags::MESSAGE | flags::HIDDEN,
                    doc: "The camera's bookmarks: cameraView nodes.".into(),
                    ..Default::default()
                },
            ],
            create: Some(Arc::new(|| Box::new(CameraShape))),
            ..Default::default()
        })
        .expect(TYPE);
        // A camera bookmark: where a camera was and what it looked at (3D), or its pan and zoom (2D).
        let point = |n: &str, sh: &str, d: DVec3, doc: &str| stored(crate::node::vec3_attr(n, sh, d, flags::INPUT | flags::STORABLE, doc));
        types::register_type(NodeType {
            name: VIEW_TYPE.into(),
            icon: "camera".into(),
            doc: "A camera bookmark: the eye point, centre of interest and up direction, or the 2D pan and zoom, that cameraView puts back.".into(),
            own_attrs: vec![
                stored(crate::plug::AttrDef { short_name: "vt".into(), ..crate::attr_defs::enum_attr("viewType", &["3D", "2D"], 0, "Which a bookmark keeps: the view (3D) or the pan and zoom (2D).") }),
                point("eye", "e", DVec3::new(0.0, 0.0, 10.0), "Where the camera is."),
                point("centerOfInterest", "coi", DVec3::ZERO, "What it looks at."),
                point("up", "up", DVec3::Y, "Its up direction."),
                stored(float_attr_short("focalLength", "fl", 35.0, "Focal length, mm.", None, None)),
                stored(crate::plug::AttrDef { short_name: "o".into(), ..bool_attr("orthographic", false, "No perspective.") }),
                stored(float_attr_short("orthographicWidth", "ow", 30.0, "View width when orthographic.", None, None)),
                stored(float_attr_short("horizontalPan", "hp", 0.0, "2D pan across.", None, None)),
                stored(float_attr_short("verticalPan", "vp", 0.0, "2D pan up.", None, None)),
                stored(float_attr_short("zoom", "z", 1.0, "2D zoom.", None, None)),
            ],
            create: Some(Arc::new(|| Box::new(crate::node::Plain))),
            ..Default::default()
        })
        .expect(VIEW_TYPE);
        // A camera set: the camera layers a render passes through, each with its own scene data.
        let arr = |name: &str, short: &str, ty: crate::plug::PlugType, value: PlugValue, extra: u32, doc: &str| {
            crate::plug::AttrDef { name: name.into(), short_name: short.into(), ty, default_value: value, flags: flags::INPUT | flags::STORABLE | flags::ARRAY | extra, doc: doc.into(), ..Default::default() }
        };
        types::register_type(NodeType {
            name: "cameraSet".into(),
            icon: "camera".into(),
            doc: "A camera set: an ordered list of camera layers, each a camera with the scene data it renders.".into(),
            own_attrs: vec![
                arr("cameraLayer.camera", "clc", crate::plug::PlugType::Int, PlugValue::Int(0), flags::HIDDEN | flags::MESSAGE, "Each layer's camera."),
                arr("cameraLayer.sceneData", "clsd", crate::plug::PlugType::Int, PlugValue::Int(0), flags::HIDDEN | flags::MESSAGE, "Each layer's set of objects to render."),
                arr("cameraLayer.active", "cla", crate::plug::PlugType::Bool, PlugValue::Bool(false), 0, "Whether the layer renders."),
                arr("cameraLayer.order", "clo", crate::plug::PlugType::Int, PlugValue::Int(0), 0, "The order the layers render in."),
                arr("cameraLayer.clearDepth", "clcd", crate::plug::PlugType::Bool, PlugValue::Bool(false), 0, "Whether the layer clears its depth buffer."),
            ],
            create: Some(Arc::new(|| Box::new(crate::node::Plain))),
            ..Default::default()
        })
        .expect("cameraSet");
    });
}

/// The shape under a transform, or the shape itself.
pub fn shape_of(g: &Graph, id: NodeId) -> Option<NodeId> {
    crate::dag::shape_of_type(g, id, TYPE)
}

pub fn create(g: &mut Graph, name: &str, parent: NodeId) -> CmdResult<(NodeId, NodeId)> {
    let (tr, sh) = crate::dag::create_with_shape(g, TYPE, name, parent)?;
    Ok((tr, sh))
}

/// A camera's rotate for a view direction: Euler XYZ with no roll, looking down -Z.
pub fn rotate_for(yaw: f64, pitch: f64) -> DVec3 {
    DVec3::new(-pitch, yaw, 0.0)
}

/// Where a default camera sits for a new scene, and `viewSet -home` puts it: (translate, rotate in radians, centre of
/// interest). The values the reference's own scene files hold, turned with the world when Z is up. Other names get the
/// perspective camera's.
pub fn home(name: &str) -> (DVec3, DVec3, f64) {
    home_for(name, crate::world::up_z())
}

/// `home` for a given up axis: a scene file's defaults are the ones of the axis it was saved in.
pub fn home_for(name: &str, z_up: bool) -> (DVec3, DVec3, f64) {
    let short = name.rsplit('|').next().unwrap_or(name);
    let (t, r, coi) = match short {
        "top" => (DVec3::new(0.0, 1000.1, 0.0), DVec3::new(-std::f64::consts::FRAC_PI_2, 0.0, 0.0), 1000.1),
        "front" => (DVec3::new(0.0, 0.0, 1000.1), DVec3::ZERO, 1000.1),
        "side" => (DVec3::new(1000.1, 0.0, 0.0), DVec3::new(0.0, std::f64::consts::FRAC_PI_2, 0.0), 1000.1),
        _ => (DVec3::new(28.0, 21.0, 28.0), DVec3::new((-27.938352729602379_f64).to_radians(), 45_f64.to_radians(), 0.0), 44.82186966202994),
    };
    if !z_up {
        return (t, r, coi);
    }
    (DVec3::new(t.x, -t.z, t.y), turn_rotation(r), coi)
}

/// A rotate (XYZ, radians) set up for Y up, turned with the world.
pub fn world_rotation(r: DVec3) -> DVec3 {
    if crate::world::up_z() {
        turn_rotation(r)
    } else {
        r
    }
}

/// A rotate (XYZ, radians) turned a quarter about X, from Y up to Z up.
fn turn_rotation(r: DVec3) -> DVec3 {
    let m = DMat3::from_rotation_x(std::f64::consts::FRAC_PI_2) * DMat3::from_euler(glam::EulerRot::ZYX, r.z, r.y, r.x);
    let (rz, ry, rx) = m.to_euler(glam::EulerRot::ZYX);
    let tidy = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
    DVec3::new(tidy(rx), tidy(ry), tidy(rz))
}

/// Makes persp, top, front and side, hidden as the reference's are, plus the default sets. None of it goes on the undo stack.
pub fn make_defaults(g: &mut Graph) {
    // Making what every scene has does not change a scene nothing has changed yet (dgmodified).
    let clean = g.modified_nodes().is_empty();
    make_defaults_now(g);
    if clean {
        g.clear_modified();
    }
}

fn make_defaults_now(g: &mut Graph) {
    crate::shading::make_defaults(g);
    if g.find("persp").ok().flatten().is_some() {
        crate::defaults::make(g);
        return;
    }
    g.without_undo(|g| {
        let mut made = |name: &str, t: DVec3, r: DVec3, ortho: bool, coi: f64, home: &str| {
            if let Ok((tr, sh)) = create(g, name, NO_NODE) {
                let _ = g.set_value(plug(tr, Transform::TRANSLATE), PlugValue::Vec3(t));
                let _ = g.set_value(plug(tr, Transform::ROTATE), PlugValue::Vec3(r));
                let _ = g.set_value(plug(tr, DagNode::VISIBILITY), PlugValue::Bool(false));
                let _ = g.set_value(plug(sh, ORTHOGRAPHIC), PlugValue::Bool(ortho));
                let _ = g.set_value(plug(sh, COI), PlugValue::Float(coi));
                let _ = g.set_value(plug(sh, STARTUP), PlugValue::Bool(true));
                if ortho {
                    let _ = g.set_value(plug(sh, RENDERABLE), PlugValue::Bool(false));
                }
                for (attr, text) in [(IMAGE_NAME, name.to_string()), (DEPTH_NAME, format!("{name}_depth")), (MASK_NAME, format!("{name}_mask")), (HOME_COMMAND, format!("viewSet {home} %camera"))] {
                    let _ = g.set_value(plug(sh, attr), PlugValue::String(text));
                }
            }
        };
        for (name, ortho, flag) in [("persp", false, "-p"), ("top", true, "-t"), ("front", true, "-f"), ("side", true, "-s")] {
            let (t, r, coi) = home(name);
            made(name, t, r, ortho, coi, flag);
        }
        for set in ["defaultLightSet", "defaultObjectSet"] {
            let _ = crate::object_sets::create(g, set, &[], false);
        }
        g.select(&[], SelectMode::Replace);
    });
    crate::defaults::make(g);
}

/// Whether a node is one of the four default cameras (or a shape of one).
pub fn is_default_camera(g: &Graph, id: NodeId) -> bool {
    let tr = crate::dag::transform_of(g, id);
    g.node(tr).is_some_and(|n| matches!(n.name.as_str(), "persp" | "top" | "front" | "side")) && shape_of(g, tr).is_some()
}

type Cmd = CommandDef<Session>;

fn f(name: &str, short: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, doc)
}

fn asked(a: &aztek_ops::Args, name: &str) -> bool {
    a.bool(name) || a.get("queried").and_then(Value::as_array).is_some_and(|q| q.iter().any(|x| x == name))
}

const NUMS: &[(&str, usize)] = &[
    ("focalLength", FOCAL_LENGTH),
    ("horizontalFilmAperture", H_APERTURE),
    ("verticalFilmAperture", V_APERTURE),
    ("nearClipPlane", NEAR_CLIP),
    ("farClipPlane", FAR_CLIP),
    ("orthographicWidth", ORTHO_WIDTH),
    ("centerOfInterest", COI),
    ("lensSqueezeRatio", LENS_SQUEEZE),
];

/// Flags that read and set one of the camera's attributes of the same name: (flag, short name, kind).
/// Kinds: 'b' on or off, 'f' a number, 's' text.
const ATTR_FLAGS: &[(&str, &str, char)] = &[
    ("cameraScale", "cs", 'f'),
    ("clippingPlanes", "cp", 'b'),
    ("depthOfField", "dof", 'b'),
    ("displayFieldChart", "dfc", 'b'),
    ("displayFilmGate", "dfg", 'b'),
    ("displayFilmOrigin", "dfo", 'b'),
    ("displayFilmPivot", "dfp", 'b'),
    ("displayGateMask", "dgm", 'b'),
    ("displayResolution", "dr", 'b'),
    ("displaySafeAction", "dsa", 'b'),
    ("displaySafeTitle", "dst", 'b'),
    ("fStop", "fs", 'f'),
    ("filmFitOffset", "ffo", 'f'),
    ("filmRollValue", "frv", 'f'),
    ("filmTranslateH", "fth", 'f'),
    ("filmTranslateV", "ftv", 'f'),
    ("focusDistance", "fd", 'f'),
    ("homeCommand", "hc", 's'),
    ("horizontalFilmOffset", "hfo", 'f'),
    ("horizontalPan", "hpn", 'f'),
    ("horizontalRollPivot", "hrp", 'f'),
    ("horizontalShake", "hs", 'f'),
    ("journalCommand", "jc", 'b'),
    ("motionBlur", "mb", 'b'),
    ("overscan", "ovr", 'f'),
    ("panZoomEnabled", "pze", 'b'),
    ("postScale", "pts", 'f'),
    ("preScale", "prs", 'f'),
    ("renderPanZoom", "rpz", 'b'),
    ("shakeEnabled", "se", 'b'),
    ("shakeOverscan", "so", 'f'),
    ("shakeOverscanEnabled", "soe", 'b'),
    ("shutterAngle", "sa", 'f'),
    ("stereoHorizontalImageTranslate", "hit", 'f'),
    ("stereoHorizontalImageTranslateEnabled", "she", 'b'),
    ("verticalFilmOffset", "vfo", 'f'),
    ("verticalPan", "vpn", 'f'),
    ("verticalRollPivot", "vrp", 'f'),
    ("verticalShake", "vs", 'f'),
    ("zoom", "zom", 'f'),
];

/// -filmFit's words, in the order of the attribute's values.
const FILM_FIT: &[&str] = &["fill", "horizontal", "vertical", "overscan"];
const ROLL_ORDER: &[&str] = &["Rotate-Translate", "Translate-Rotate"];

fn attr_of(g: &Graph, sh: NodeId, name: &str) -> CmdResult<usize> {
    match g.node(sh).and_then(|n| n.ty().attr_index(name)) {
        Some(i) => Ok(i),
        None => fail!("camera: no {name} attribute"),
    }
}

/// The field of view across (or up), degrees, from the focal length and the film aperture.
fn field_of_view(g: &Graph, sh: NodeId, vertical: bool) -> f64 {
    let d = g.node(sh).unwrap().data();
    let aperture = d.float(if vertical { V_APERTURE } else { H_APERTURE });
    let fl = d.float(FOCAL_LENGTH).max(1e-9);
    2.0 * (aperture * 25.4 * 0.5 / fl).atan().to_degrees()
}

/// What a query of one of the attribute flags, -filmFit, -filmRollOrder, -aspectRatio or a field of view gives.
fn query_extra(g: &mut Graph, a: &aztek_ops::Args, sh: NodeId) -> CmdResult<Option<Value>> {
    for &(flag, _, _) in ATTR_FLAGS {
        if asked(a, flag) {
            let at = attr_of(g, sh, flag)?;
            return Ok(Some(crate::plug::to_json(&g.node(sh).unwrap().value(at).clone())));
        }
    }
    if asked(a, "filmFit") {
        let v = g.node(sh).unwrap().data().float(attr_of(g, sh, "filmFit")?).round() as usize;
        return Ok(Some(json!(FILM_FIT.get(v).copied().unwrap_or("horizontal"))));
    }
    if asked(a, "filmRollOrder") {
        let v = match g.node(sh).unwrap().value(attr_of(g, sh, "filmRollOrder")?) {
            PlugValue::Int(i) => *i as usize,
            _ => 0,
        };
        return Ok(Some(json!(ROLL_ORDER.get(v).copied().unwrap_or(ROLL_ORDER[0]))));
    }
    if asked(a, "aspectRatio") {
        let d = g.node(sh).unwrap().data();
        return Ok(Some(json!(d.float(H_APERTURE) / d.float(V_APERTURE).max(1e-12))));
    }
    if asked(a, "horizontalFieldOfView") {
        return Ok(Some(json!(field_of_view(g, sh, false))));
    }
    if asked(a, "verticalFieldOfView") {
        return Ok(Some(json!(field_of_view(g, sh, true))));
    }
    Ok(None)
}

/// Sets what the attribute flags, -filmFit, -filmRollOrder, -aspectRatio and the fields of view give.
fn apply_extra(g: &mut Graph, a: &aztek_ops::Args, sh: NodeId) -> CmdResult<()> {
    for &(flag, _, kind) in ATTR_FLAGS {
        if !a.has(flag) {
            continue;
        }
        let at = attr_of(g, sh, flag)?;
        let v = match kind {
            'b' => PlugValue::Bool(a.bool(flag)),
            'f' => PlugValue::Float(a.float(flag, 0.0)),
            _ => PlugValue::String(a.string(flag, "")),
        };
        g.set_value(plug(sh, at), v)?;
    }
    if a.has("filmFit") {
        let word = a.string("filmFit", "");
        let Some(i) = FILM_FIT.iter().position(|w| w.eq_ignore_ascii_case(&word)) else {
            fail!("camera: -filmFit is one of fill, horizontal, vertical or overscan, not {word}")
        };
        let at = attr_of(g, sh, "filmFit")?;
        g.set_value(plug(sh, at), PlugValue::Float(i as f64))?;
    }
    if a.has("filmRollOrder") {
        let word = a.string("filmRollOrder", "");
        let Some(i) = ROLL_ORDER.iter().position(|w| w.eq_ignore_ascii_case(&word)) else {
            fail!("camera: -filmRollOrder is Rotate-Translate or Translate-Rotate, not {word}")
        };
        let at = attr_of(g, sh, "filmRollOrder")?;
        g.set_value(plug(sh, at), PlugValue::Int(i as i64))?;
    }
    // The aspect ratio keeps the film's width and sets its height.
    if let Some(r) = a.get("aspectRatio").and_then(Value::as_f64) {
        if r <= 0.0 {
            fail!("camera: -aspectRatio must be above 0");
        }
        let w = g.node(sh).unwrap().data().float(H_APERTURE);
        g.set_value(plug(sh, V_APERTURE), PlugValue::Float(w / r))?;
    }
    // A field of view sets the focal length for the film it has.
    for (flag, at) in [("horizontalFieldOfView", H_APERTURE), ("verticalFieldOfView", V_APERTURE)] {
        if let Some(fov) = a.get(flag).and_then(Value::as_f64) {
            if !(fov > 0.0 && fov < 180.0) {
                fail!("camera: -{flag} must be between 0 and 180 degrees");
            }
            let aperture = g.node(sh).unwrap().data().float(at);
            let fl = aperture * 25.4 * 0.5 / (fov.to_radians() * 0.5).tan();
            g.set_value(plug(sh, FOCAL_LENGTH), PlugValue::Float(fl.clamp(2.5, 100000.0)))?;
        }
    }
    Ok(())
}

pub fn register(c: &mut Commands<Session>) {
    register_types();
    c.register(with_attr_flags(
        Cmd::new(
            "camera",
            "Create a camera, or query and edit one: -fl focal length, -hfa -vfa film, -ncp -fcp clips, -o orthographic, -ow width, \
             -coi, -p position, -rot rotation, -wci world centre of interest. Returns [camera1, cameraShape1].",
            |s, a| {
                let names = a.named();
                let g = &mut s.graph;
                if asked(a, "startupCamera") || a.get("startupCamera").is_some() {
                    let Some(sh) = names.first().and_then(|n| g.find(n).ok().flatten()).and_then(|id| shape_of(g, id)) else { fail!("camera: name a camera") };
                    if a.bool("query") {
                        return Ok(json!(g.node(sh).unwrap().bool(STARTUP)));
                    }
                    if a.bool("edit") {
                        let on = a.bool("startupCamera");
                        g.without_undo(|g| g.set_value(plug(sh, STARTUP), PlugValue::Bool(on))).map_err(|e| aztek_ops::CommandError::new(e.to_string()))?;
                        return Ok(Value::Null);
                    }
                }
                if a.bool("query") || a.bool("edit") {
                    let n = match names.first() {
                        Some(n) => n.clone(),
                        None => match g.selection().last() {
                            Some(&i) => g.path(i),
                            None => fail!("camera: name a camera"),
                        },
                    };
                    let id = crate::rig::find(g, &n, "camera")?;
                    let Some(sh) = shape_of(g, id) else { fail!("camera: {n} is not a camera") };
                    let tr = crate::dag::transform_of(g, sh);
                    if a.bool("query") {
                        for &(flag, at) in NUMS {
                            if asked(a, flag) {
                                return Ok(json!(g.node(sh).unwrap().data().float(at)));
                            }
                        }
                        if asked(a, "orthographic") {
                            return Ok(json!(g.node(sh).unwrap().data().bool(ORTHOGRAPHIC)));
                        }
                        if let Some(v) = query_extra(g, a, sh)? {
                            return Ok(v);
                        }
                        g.evaluate();
                        let w = crate::rig::world(g, tr);
                        if asked(a, "position") {
                            let p = w.w_axis.truncate();
                            return Ok(json!([p.x, p.y, p.z]));
                        }
                        if asked(a, "rotation") {
                            let r = g.node(tr).unwrap().data().vec3(Transform::ROTATE);
                            return Ok(json!([r.x, r.y, r.z]));
                        }
                        if asked(a, "worldCenterOfInterest") {
                            let d = g.node(sh).unwrap().data().float(COI);
                            let p = w.w_axis.truncate() - w.z_axis.truncate().normalize_or_zero() * d;
                            return Ok(json!([p.x, p.y, p.z]));
                        }
                        return Ok(Value::Null);
                    }
                    return apply(g, a, tr, sh).map(|_| Value::Null);
                }
                g.open_chunk("Camera");
                let r = (|| -> CmdResult<(NodeId, NodeId)> {
                    let (tr, sh) = create(g, &a.string("name", "camera1"), NO_NODE)?;
                    apply(g, a, tr, sh)?;
                    Ok((tr, sh))
                })();
                g.close_chunk();
                let (tr, sh) = r?;
                g.select(&[tr], SelectMode::Replace);
                Ok(json!([g.path(tr), g.path(sh)]))
            },
        )
        .positional("a camera, with -q and -e")
        .flag(f("focalLength", "fl", ArgType::Float, "Focal length, mm."))
        .flag(f("horizontalFilmAperture", "hfa", ArgType::Float, "Film width, inches."))
        .flag(f("verticalFilmAperture", "vfa", ArgType::Float, "Film height, inches."))
        .flag(f("nearClipPlane", "ncp", ArgType::Float, "Near clip."))
        .flag(f("farClipPlane", "fcp", ArgType::Float, "Far clip."))
        .flag(f("orthographic", "o", ArgType::Bool, "No perspective."))
        .flag(f("startupCamera", "sc", ArgType::Bool, "Query or edit: a startup camera, which can't be deleted."))
        .flag(f("orthographicWidth", "ow", ArgType::Float, "View width when orthographic."))
        .flag(f("centerOfInterest", "coi", ArgType::Float, "Distance to what it tumbles about."))
        .flag(f("lensSqueezeRatio", "lsr", ArgType::Float, "Lens squeeze."))
        .flag(f("position", "p", ArgType::Vec3, "World position."))
        .flag(f("rotation", "rot", ArgType::Vec3, "Rotation, degrees."))
        .flag(f("worldCenterOfInterest", "wci", ArgType::Vec3, "The point it looks at."))
        .flag(f("worldUp", "wup", ArgType::Vec3, "Accepted for existing scripts."))
        .flag(f("name", "n", ArgType::String, "Name."))
        .flag(f("filmFit", "ff", ArgType::String, "How the film fits the resolution: fill, horizontal, vertical or overscan."))
        .flag(f("filmRollOrder", "fro", ArgType::String, "Rotate-Translate or Translate-Rotate."))
        .flag(f("aspectRatio", "ar", ArgType::Float, "The film's width over its height; setting it keeps the width."))
        .flag(f("horizontalFieldOfView", "hfv", ArgType::Float, "Degrees across; setting it sets the focal length."))
        .flag(f("verticalFieldOfView", "vfv", ArgType::Float, "Degrees up; setting it sets the focal length."))
        .flag(f("query", "q", ArgType::Bool, "Query mode."))
        .flag(f("edit", "e", ArgType::Bool, "Edit mode."))
        .flag(f("queried", "", ArgType::List, "Flags asked about in query mode.")),
    ));
}

fn with_attr_flags(cmd: Cmd) -> Cmd {
    ATTR_FLAGS.iter().fold(cmd, |cmd, &(flag, short, kind)| {
        let ty = match kind {
            'b' => ArgType::Bool,
            'f' => ArgType::Float,
            _ => ArgType::String,
        };
        cmd.flag(f(flag, short, ty, "The camera's attribute of that name."))
    })
}

fn apply(g: &mut Graph, a: &aztek_ops::Args, tr: NodeId, sh: NodeId) -> CmdResult<()> {
    for &(flag, at) in NUMS {
        if let Some(v) = a.get(flag).and_then(Value::as_f64) {
            g.set_value(plug(sh, at), PlugValue::Float(v))?;
        }
    }
    if a.has("orthographic") {
        g.set_value(plug(sh, ORTHOGRAPHIC), PlugValue::Bool(a.bool("orthographic")))?;
    }
    if let Some(p) = a.vec3("position") {
        g.set_value(plug(tr, Transform::TRANSLATE), PlugValue::Vec3(DVec3::from_array(p)))?;
    }
    if let Some(r) = a.vec3("rotation") {
        g.set_value(plug(tr, Transform::ROTATE), PlugValue::Vec3(DVec3::from_array(r)))?;
    }
    if let Some(t) = a.vec3("worldCenterOfInterest") {
        g.evaluate();
        let eye = crate::rig::world(g, tr).w_axis.truncate();
        let d = eye - DVec3::from_array(t);
        let len = d.length();
        if len > 1e-9 {
            let z = d / len;
            let yaw = z.x.atan2(z.z);
            let pitch = z.y.clamp(-1.0, 1.0).asin();
            g.set_value(plug(tr, Transform::ROTATE), PlugValue::Vec3(rotate_for(yaw, pitch)))?;
            g.set_value(plug(sh, COI), PlugValue::Float(len))?;
        }
    }
    apply_extra(g, a, sh)?;
    let _ = DMat3::IDENTITY;
    Ok(())
}
