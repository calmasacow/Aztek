//! The Move, Rotate and Scale tool options: mode numbers, what a drag's command becomes under each option, the custom
//! axes and soft select's falloff modes.

use aztek_host::axis_orient;
use aztek_host::camera::CamKind;
use aztek_host::ctx_cmds::axis_name;
use aztek_host::viewport::{Drag, Handle, Tool, Viewport};
use aztek_host::Core;
use glam::{DVec2, DVec3};
use serde_json::{json, Value};

fn view(tool: Tool) -> Viewport {
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    vp.tool = tool;
    vp
}

fn drag(handle: Handle, components: bool, pivot: DVec3, targets: &[&str]) -> Drag {
    Drag {
        handle,
        start: DVec2::new(500.0, 400.0),
        pivot,
        applied: false,
        components,
        choose_axis: false,
        targets: targets.iter().map(|s| s.to_string()).collect(),
        snap_points: Vec::new(),
        snap_curves: Vec::new(),
        start_rotate: None,
        start_scale: None,
    }
}

/// The modes as the 2024 command reference numbers them.
#[test]
fn mode_numbers_follow_the_reference() {
    for (m, name) in [(0, "object"), (1, "parent"), (2, "world"), (3, "normal"), (4, "rotationAxis"), (5, "liveObject"), (6, "custom"), (10, "component")] {
        assert_eq!(axis_name("manipMoveContext", m), name);
        assert_eq!(axis_name("manipScaleContext", m), name);
    }
    for (m, name) in [(0, "object"), (1, "world"), (2, "gimbal"), (3, "custom"), (10, "component")] {
        assert_eq!(axis_name("manipRotateContext", m), name);
    }
}

#[test]
fn context_flags_take_the_references_short_names() {
    let mut c = Core::new();
    for (flag, v) in [("pcp", "1"), ("twk", "1"), ("spp", "1"), ("spo", "1"), ("pin", "1"), ("xn", "1"), ("vis", "1")] {
        c.mel_checked(&format!("manipMoveContext -e -{flag} {v} Move;")).unwrap_or_else(|e| panic!("{flag}: {e}"));
    }
    c.mel_checked("manipScaleContext -e -pns 0 -ump 1 Scale;").unwrap();
    c.mel_checked("manipRotateContext -e -ucp 1 -mt 1 Rotate;").unwrap();
}

#[test]
fn normal_orientation_moves_each_point_along_its_own_normal() {
    let mut c = Core::new();
    c.mel("polySphere -sa 8 -sh 8; select pSphere1.vtx[0:7];");
    let mut vp = view(Tool::Move);
    vp.axis_mode = "normal".into();
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(2), true, DVec3::ZERO, &[]);
    let px = d.start + DVec2::new(0.0, -50.0);
    let (cmd, call) = vp.drag_call(&d, px, 1.0).unwrap();
    assert_eq!(cmd, "moveComponents");
    let uvn = call["uvn"].as_array().expect("uvn");
    let n = uvn[2].as_f64().unwrap();
    assert!(n.abs() > 1e-3, "{call}");
    assert!(uvn[0].as_f64().unwrap().abs() < 1e-9 && uvn[1].as_f64().unwrap().abs() < 1e-9, "only N: {call}");
    // They go apart: the ring opens or shrinks, which one offset for all could not do.
    let p = |c: &mut Core, i: i32| {
        let v = c.mel(&format!("xform -q -ws -t pSphere1.vtx[{i}];"));
        DVec3::new(v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap())
    };
    let (a0, b0) = (p(&mut c, 0), p(&mut c, 4));
    c.exec("moveComponents", json!({"uvn": [0.0, 0.0, 0.5]})).unwrap();
    let (a1, b1) = (p(&mut c, 0), p(&mut c, 4));
    assert!((a1 - b1).length() > (a0 - b0).length() + 0.1);
}

#[test]
fn move_normal_commands_run() {
    let mut c = Core::new();
    c.mel("polyCube; select pCube1.f[1];");
    c.mel_checked("polyMoveFacet -ltz 0.5 pCube1.f[1];").unwrap();
    c.mel_checked("moveVertexAlongDirection -n 0.25 pCube1.vtx[2];").unwrap();
    let v = c.mel("xform -q -ws -t pCube1.vtx[2];");
    assert!(v[1].as_f64().unwrap() > 1.0, "{v}");
}

#[test]
fn step_snap_relative_and_absolute() {
    let mut c = Core::new();
    c.mel("polyCube;");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    vp.step_move = 1.0;
    let pivot = DVec3::new(0.3, 0.0, 0.0);
    let d = drag(Handle::Axis(0), false, pivot, &["pCube1"]);
    let s = vp.screen();
    let dir = (s.project(pivot + DVec3::X).unwrap() - s.project(pivot).unwrap()).normalize();
    let upp = vp.cam.units_per_px_at(pivot, 800.0, vp.aspect());
    let px = d.start + dir * (1.2 / upp);
    let by = |vp: &Viewport| vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    let rel = by(&vp);
    assert!((rel - rel.round()).abs() < 1e-9, "whole steps of the offset: {rel}");
    vp.snap_relative = false;
    let abs = by(&vp);
    assert!(((abs + 0.3) - (abs + 0.3).round()).abs() < 1e-9, "lands on a whole step: {abs}");
}

#[test]
fn curve_snap_keeps_the_move_on_the_curve_far_from_the_cursor() {
    // #280: moving away from the curve with C held still snaps to it.
    let mut vp = view(Tool::Move);
    vp.snap = 3;
    let mut d = drag(Handle::Center, false, DVec3::ZERO, &["pCube1"]);
    let a = DVec3::new(-2.0, 1.0, 0.0);
    let b = DVec3::new(2.0, 1.0, 0.0);
    d.snap_curves.push((a, b));
    let screen = vp.screen();
    let pa = screen.project(a).unwrap();
    let pb = screen.project(b).unwrap();
    let normal = (pb - pa).normalize().perp();
    for distance in [10.0, 150.0] {
        let cursor = (pa + pb) * 0.5 + normal * distance;
        let (cmd, call) = vp.drag_call(&d, cursor, 1.0).unwrap();
        assert_eq!(cmd, "move");
        let by = call["by"].as_array().unwrap();
        for (actual, expected) in by.iter().zip([0.0, 1.0, 0.0]) {
            assert!((actual.as_f64().unwrap() - expected).abs() < 1e-9, "{call}");
        }
    }
}

#[test]
fn j_held_steps_with_no_step_set() {
    let mut c = Core::new();
    c.mel("polyCube;");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    vp.discrete_hold = true;
    let d = drag(Handle::Axis(0), false, DVec3::ZERO, &["pCube1"]);
    let v = vp.drag_call(&d, d.start + DVec2::new(170.0, 40.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!((v - v.round()).abs() < 1e-9, "{v}");
}

#[test]
fn preserve_children_goes_on_the_command() {
    let mut c = Core::new();
    c.mel("polyCube; polySphere; parent pSphere1 pCube1;");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    vp.preserve_children = true;
    let d = drag(Handle::Axis(0), false, DVec3::ZERO, &["pCube1"]);
    let (cmd, call) = vp.drag_call(&d, d.start + DVec2::new(60.0, 0.0), 1.0).unwrap();
    assert_eq!(cmd, "move");
    assert_eq!(call["preserveChildPosition"], json!(true));
    c.exec(&cmd, call).unwrap();
    let w: Value = c.mel("xform -q -ws -t pCube1|pSphere1;");
    assert!(w[0].as_f64().unwrap().abs() < 1e-9, "the child stayed: {w}");
}

#[test]
fn prevent_negative_scale() {
    let mut vp = view(Tool::Scale);
    let d = drag(Handle::Center, false, DVec3::ZERO, &["a"]);
    let px = d.start + DVec2::new(-300.0, 0.0);
    let f = |vp: &Viewport| vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(f(&vp) > 0.0);
    vp.prevent_negative = false;
    assert!(f(&vp) < 0.0);
}

#[test]
fn shift_middle_drag_takes_the_axis_it_runs_along() {
    let mut c = Core::new();
    c.mel("polyCube;");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    let s = vp.screen();
    let o = s.project(DVec3::ZERO).unwrap();
    for i in 0..3 {
        let mut a = DVec3::ZERO;
        a[i] = 1.0;
        let delta = s.project(a).unwrap() - o;
        assert_eq!(vp.axis_along(DVec3::ZERO, delta), Handle::Axis(i));
    }
}

#[test]
fn custom_axes_from_a_face_an_edge_and_angles() {
    let mut c = Core::new();
    c.mel("polyCube; select pCube1.f[1];");
    let e = axis_orient::from_selection(&mut c.s, "face").unwrap();
    let f = axis_orient::frame_from_radians(e);
    assert!(f.z_axis.dot(DVec3::Y) > 0.999, "{f}");
    c.mel("select pCube1.e[0];");
    let f = axis_orient::frame_from_radians(axis_orient::from_selection(&mut c.s, "edge").unwrap());
    assert!(f.x_axis.dot(DVec3::X).abs() > 0.999, "{f}");
    let mut vp = view(Tool::Move);
    vp.axis_mode = "custom".into();
    vp.custom_frame = axis_orient::frame_from_radians([0.0, 0.0, std::f64::consts::FRAC_PI_2]);
    vp.update_frame(&mut c.s);
    assert!(vp.frame.x_axis.dot(DVec3::Y) > 0.999);
}

#[test]
fn rotation_axis_orientation_reads_the_rotate_axis() {
    let mut c = Core::new();
    c.mel("polyCube; setAttr pCube1.rotateAxisZ 90;");
    let mut vp = view(Tool::Move);
    vp.axis_mode = "rotationAxis".into();
    vp.update_frame(&mut c.s);
    assert!(vp.frame.x_axis.dot(DVec3::Y) > 0.999, "{}", vp.frame);
}

#[test]
fn soft_select_falloff_modes_are_kept() {
    let mut c = Core::new();
    for (i, name) in ["volume", "surface", "global", "object"].into_iter().enumerate() {
        c.mel(&format!("softSelect -e -ssf {i};"));
        assert_eq!(c.mel("softSelect -q -ssf;"), json!(i), "{name}");
        assert_eq!(c.s.run("softSelectCurve", json!({})).unwrap()["falloffMode"], name);
    }
    c.mel("softSelect -e -ssf 0;");
}

fn all_uvs(c: &mut Core) -> Vec<Value> {
    (0..16).map(|i| c.mel(&format!("polyEditUV -q m.map[{i}];"))).collect()
}

#[test]
fn preserve_uvs_keeps_the_texture_on_the_surface() {
    let mut c = Core::new();
    c.mel("polyPlane -n m -w 2 -h 2 -sx 2 -sy 2;");
    let start = all_uvs(&mut c);
    c.mel("manipMoveContext -e -puv 1 Move;");
    c.mel("select m.vtx[4];");
    c.exec("moveComponents", json!({"by": [0.5, 0.0, 0.0]})).unwrap();
    let moved = all_uvs(&mut c);
    // The middle point's UV goes a quarter of the way across: half a unit of two.
    let changed: Vec<(&Value, &Value)> = start.iter().zip(&moved).filter(|(a, b)| a != b).collect();
    assert!(!changed.is_empty(), "something moved");
    for (a, b) in changed {
        let d = (b[0].as_f64().unwrap() - a[0].as_f64().unwrap()).abs() + (b[1].as_f64().unwrap() - a[1].as_f64().unwrap()).abs();
        assert!((d - 0.25).abs() < 1e-3, "{a} to {b}");
    }
    c.mel("undo;");
    assert_eq!(all_uvs(&mut c), start, "one undo");
    c.mel("manipMoveContext -e -puv 0 Move;");
    c.exec("moveComponents", json!({"by": [0.5, 0.0, 0.0]})).unwrap();
    assert_eq!(all_uvs(&mut c), start, "off: UVs stay");
}

#[test]
fn preserve_uvs_does_not_cut_the_uvs_open() {
    let mut c = Core::new();
    // A cube's corner sits on three faces mapped in three directions, and a bent plane's faces leave their plane.
    c.mel("polyPlane -n m -w 2 -h 2 -sx 2 -sy 2; polyCube -n box;");
    let (plane_uvs, box_uvs) = (c.mel("polyEvaluate -uv m;"), c.mel("polyEvaluate -uv box;"));
    c.mel("manipMoveContext -e -puv 1 Move;");
    c.mel("select m.vtx[4];");
    c.exec("moveComponents", json!({"by": [0.3, 0.7, 0.2]})).unwrap();
    c.exec("moveComponents", json!({"by": [-0.1, 0.2, 0.4]})).unwrap();
    assert_eq!(c.mel("polyEvaluate -uv m;"), plane_uvs, "the plane's UV points are still shared");
    c.mel("select m.e[0:3];");
    c.exec("moveComponents", json!({"by": [0.1, 0.5, 0.3]})).unwrap();
    assert_eq!(c.mel("polyEvaluate -uv m;"), plane_uvs, "after moving edges");
    c.mel("select box.vtx[0] box.vtx[3];");
    c.exec("moveComponents", json!({"by": [0.2, 0.1, -0.15]})).unwrap();
    assert_eq!(c.mel("polyEvaluate -uv box;"), box_uvs, "the cube's UV points are still shared");
    c.mel("manipMoveContext -e -puv 0 Move;");
}

#[test]
fn keep_spacing_off_lands_each_point_on_the_grid() {
    let mut c = Core::new();
    c.mel("polyPlane -n m -w 1.5 -h 1.5 -sx 1 -sy 1; select m.vtx[0:1];");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    vp.snap = 1;
    vp.grid_spacing = 1.0;
    vp.keep_spacing = false;
    let d = drag(Handle::Axis(0), true, DVec3::ZERO, &[]);
    let (cmd, call) = vp.drag_call(&d, d.start + DVec2::new(30.0, 0.0), 1.0).unwrap();
    assert_eq!(call["snapEach"], json!(1.0));
    c.exec(&cmd, call).unwrap();
    for i in 0..2 {
        let v = c.mel(&format!("xform -q -ws -t m.vtx[{i}];"));
        let x = v[0].as_f64().unwrap();
        assert!((x - x.round()).abs() < 1e-9, "vtx {i} at {x}");
    }
}

#[test]
fn use_manipulator_pivot_goes_on_the_call() {
    let mut vp = view(Tool::Rotate);
    vp.use_manip_pivot = true;
    let d = drag(Handle::Trackball, false, DVec3::new(3.0, 0.0, 0.0), &["a"]);
    let (_, call) = vp.drag_call(&d, d.start + DVec2::new(20.0, 0.0), 1.0).unwrap();
    assert_eq!(call["pivot"], json!([3.0, 0.0, 0.0]));
}

#[test]
fn edge_and_surface_constraints_hold_points_on_the_mesh() {
    // A folded plane: pulling a corner straight up leaves the surface unless constrained.
    let mut c = Core::new();
    c.mel("polyPlane -n m -w 2 -h 2 -sx 2 -sy 2;");
    c.mel("xformConstraint -type surface;");
    c.mel("select m.vtx[4];");
    c.exec("moveComponents", json!({"by": [0.3, 1.0, 0.0]})).unwrap();
    let v = c.mel("xform -q -ws -t m.vtx[4];");
    assert!(v[1].as_f64().unwrap().abs() < 1e-9, "stayed on the flat surface: {v}");
    assert!((v[0].as_f64().unwrap() - 0.3).abs() < 1e-9, "slid across it: {v}");

    let mut c = Core::new();
    c.mel("polyPlane -n m -w 2 -h 2 -sx 2 -sy 2;");
    c.mel("xformConstraint -type edge;");
    c.mel("select m.vtx[4];");
    c.exec("moveComponents", json!({"by": [0.3, 0.0, 0.2]})).unwrap();
    let v = c.mel("xform -q -ws -t m.vtx[4];");
    assert!((v[0].as_f64().unwrap() - 0.3).abs() < 1e-9 && v[2].as_f64().unwrap().abs() < 1e-9, "along the x edge: {v}");
    c.mel("xformConstraint -type none;");
}

#[test]
fn preserve_seam_holds_or_frees_points_on_the_plane() {
    let seam_x = |seam: i32| {
        let mut c = Core::new();
        c.mel("polyPlane -n m -w 2 -h 2 -sx 2 -sy 2;");
        c.mel("symmetricModelling -e -s 1 -ax x -a object;");
        c.mel(&format!("symmetricModelling -e -ps {seam};"));
        c.mel("select m.vtx[4];");
        c.exec("moveComponents", json!({"by": [0.4, 0.0, 0.0]})).unwrap();
        c.mel("xform -q -ws -t m.vtx[4];")[0].as_f64().unwrap()
    };
    assert!(seam_x(1).abs() < 1e-9, "held on the plane");
    assert!((seam_x(0) - 0.4).abs() < 1e-9, "free to leave");
}

/// Absolute step snap: the channel lands on a whole step (in Gimbal for rotate), relative snaps the change.
#[test]
fn absolute_step_snap_lands_channels_on_whole_steps() {
    let mut c = Core::new();
    c.mel("polyCube -n box; setAttr box.ry 7; setAttr box.sx 1.3; select box;");
    let mut vp = view(Tool::Rotate);
    vp.axis_mode = "gimbal".into();
    vp.step_rotate = 15.0;
    vp.update_frame(&mut c.s);
    let mut d = drag(Handle::Axis(1), false, DVec3::ZERO, &["box"]);
    d.start_rotate = Some(DVec3::new(0.0, 7.0, 0.0));
    d.start_scale = Some(DVec3::new(1.3, 1.0, 1.0));
    // Any sweep: relative gives a multiple of 15, absolute gives 7 + it on a multiple of 15.
    let px = d.start + DVec2::new(130.0, 60.0);
    let ry = |call: &Value| call["by"][1].as_f64().unwrap().to_degrees();
    vp.snap_relative = true;
    let (_, rel) = vp.drag_call(&d, px, 1.0).unwrap();
    assert!((ry(&rel) / 15.0 - (ry(&rel) / 15.0).round()).abs() < 1e-6, "{rel}");
    vp.snap_relative = false;
    let (_, abs) = vp.drag_call(&d, px, 1.0).unwrap();
    let end = 7.0 + ry(&abs);
    assert!((end / 15.0 - (end / 15.0).round()).abs() < 1e-6, "{abs}");
    // Scale: 1.3 times the factor lands on a whole step of 0.5.
    let mut vp = view(Tool::Scale);
    vp.step_scale = 0.5;
    vp.snap_relative = false;
    let mut d = drag(Handle::Axis(0), false, DVec3::ZERO, &["box"]);
    d.start_scale = Some(DVec3::new(1.3, 1.0, 1.0));
    let (_, call) = vp.drag_call(&d, d.start + DVec2::new(90.0, 0.0), 1.0).unwrap();
    let sx = 1.3 * call["by"][0].as_f64().unwrap();
    assert!((sx / 0.5 - (sx / 0.5).round()).abs() < 1e-6, "{call}");
}

/// #128: the handle a tool has active is the one a middle drag off the manipulator takes. -ah sets it per tool and a
/// query reads it back, and a V-snapped drag of an axis moves along that axis only.
#[test]
fn the_active_handle_is_per_tool_and_a_snapped_axis_drag_keeps_to_it() {
    use aztek_host::viewport::{active_handle, handle_from_number, handle_number, set_active_handle};
    let mut c = Core::new();
    c.mel("manipMoveContext -e -ah 0 Move; manipScaleContext -e -ah 2 Scale;");
    assert_eq!(active_handle(Tool::Move), Some(Handle::Axis(0)));
    assert_eq!(active_handle(Tool::Scale), Some(Handle::Axis(2)));
    assert_eq!(active_handle(Tool::Rotate), None);
    // A click on the manipulator sets it the same way, and the context's query follows.
    set_active_handle(Tool::Move, Some(Handle::Axis(1)));
    assert_eq!(c.mel("manipMoveContext -q -ah Move;"), json!(1));
    set_active_handle(Tool::Move, Some(Handle::Plane(2)));
    assert_eq!(c.mel("manipMoveContext -q -ah Move;"), json!(4));
    for n in 0..7 {
        assert_eq!(handle_number(handle_from_number(n)), n);
    }
    set_active_handle(Tool::Move, None);
    set_active_handle(Tool::Scale, None);

    // Vertex snap with X active: the point lands under the target's X, its Y and Z unchanged.
    c.mel("polyCube; select pCube1.vtx[0];");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    vp.snap = 2;
    let pivot = DVec3::new(-0.5, -0.5, 0.5);
    let target = DVec3::new(2.0, 3.0, -4.0);
    let mut d = drag(Handle::Axis(0), true, pivot, &["pCube1.vtx[0]"]);
    d.start = vp.screen().project(pivot).unwrap();
    d.snap_points = vec![target];
    let px = vp.screen().project(target).unwrap();
    let (_, args) = vp.drag_call(&d, px, 1.0).unwrap();
    let by: Vec<f64> = args["by"].as_array().or(args["args"].as_array()).unwrap().iter().filter_map(Value::as_f64).collect();
    assert!((by[0] - 2.5).abs() < 1e-6 && by[1].abs() < 1e-9 && by[2].abs() < 1e-9, "{args}");
}

#[test]
fn object_axis_drag_bends_each_joint_in_its_own_frame() {
    let mut c = Core::new();
    c.mel_checked("joint -n a; joint -n aTip -p 2 0 0; select -cl;
        joint -n b; joint -n bTip -p 2 0 0; setAttr b.jointOrientZ 60;
        select -r a aTip b bTip;").unwrap();
    let mut vp = view(Tool::Rotate);
    vp.axis_mode = "object".into();
    vp.update_frame(&mut c.s);
    let joints = ["a", "aTip", "b", "bTip"];
    let mut d = drag(Handle::Axis(1), false, DVec3::ZERO, &joints);
    d.start = DVec2::new(600.0, 400.0);
    aztek_host::viewport::set_channel_tool("rotateY");
    vp.update_frame(&mut c.s);
    let (_, channel) = vp.drag_call(&d, DVec2::new(600.0, 350.0), 1.0).unwrap();
    aztek_host::viewport::set_channel_tool("");
    assert!(channel.get("space").is_none());
    vp.update_frame(&mut c.s);
    let (cmd, call) = vp.drag_call(&d, DVec2::new(600.0, 350.0), 1.0).unwrap();
    aztek_ops::units::stored(|| c.exec_silent(&cmd, call)).unwrap();
    let angle = c.mel_checked("getAttr bTip.ry;").unwrap().as_f64().unwrap();
    assert!((angle.abs() - 0.5_f64.atan().to_degrees()).abs() < 1e-6, "{angle}");
    for joint in joints {
        for (axis, expected) in [("rx", 0.0), ("ry", angle), ("rz", 0.0)] {
            let actual = c.mel_checked(&format!("getAttr {joint}.{axis};")).unwrap().as_f64().unwrap();
            assert!((actual - expected).abs() < 1e-6, "{joint}.{axis}: {actual}, expected {expected}");
        }
    }
}

#[test]
fn multiple_meshes_follow_the_displayed_pivot_ring() {
    let mut c = Core::new();
    c.mel_checked("polyCube -n a; polyCube -n b; setAttr b.pivotOrientZ 60; select -r a b;").unwrap();
    let mut vp = view(Tool::Rotate);
    vp.axis_mode = "object".into();
    vp.update_frame(&mut c.s);
    assert!(vp.frame.y_axis.x.abs() > 0.8);
    let sweep = |targets: &[&str]| {
        let mut d = drag(Handle::Axis(1), false, DVec3::ZERO, targets);
        d.start = DVec2::new(600.0, 400.0);
        vp.drag_call(&d, DVec2::new(600.0, 350.0), 1.0).unwrap().1
    };
    let single = sweep(&["b"]);
    let multi = sweep(&["a", "b"]);
    assert_eq!(multi["space"], single["space"]);
    assert_eq!(multi["by"], single["by"]);
}

#[test]
fn joint_axis_drag_respects_child_and_shared_pivot_options() {
    let mut c = Core::new();
    c.mel_checked("joint -n a; joint -n tip -p 2 0 0; setAttr a.rotateOrder 5; setAttr a.ry 15;
        select -cl; joint -n b; setAttr b.jointOrientZ 60; select -r a b;").unwrap();
    let before = c.mel_checked("xform -q -ws -t tip;").unwrap();
    let mut vp = view(Tool::Rotate);
    vp.axis_mode = "object".into();
    vp.preserve_children = true;
    vp.update_frame(&mut c.s);
    let mut d = drag(Handle::Axis(1), false, DVec3::ZERO, &["a", "b"]);
    d.start = DVec2::new(600.0, 400.0);
    let end = DVec2::new(600.0, 350.0);
    vp.use_manip_pivot = true;
    let (_, shared) = vp.drag_call(&d, end, 1.0).unwrap();
    assert!(shared.get("space").is_none());
    assert_eq!(shared["pivot"], json!([0.0, 0.0, 0.0]));
    vp.use_manip_pivot = false;
    let (cmd, call) = vp.drag_call(&d, end, 1.0).unwrap();
    aztek_ops::units::stored(|| c.exec_silent(&cmd, call)).unwrap();
    let angle = c.mel_checked("getAttr b.ry;").unwrap().as_f64().unwrap();
    let y = c.mel_checked("getAttr a.ry;").unwrap().as_f64().unwrap();
    assert!(angle.abs() > 1.0 && (y - 15.0 - angle).abs() < 1e-6, "{y}, {angle}");
    let after = c.mel_checked("xform -q -ws -t tip;").unwrap();
    for i in 0..3 {
        assert!((before[i].as_f64().unwrap() - after[i].as_f64().unwrap()).abs() < 1e-6, "{before} {after}");
    }
}
