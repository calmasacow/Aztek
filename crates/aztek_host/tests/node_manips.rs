//! The Show Manipulator tool: real presses, moves and releases through its mouse function, checking the attribute, the
//! mesh, the history line and the undo step.

use aztek_host::camera::CamKind;
use aztek_host::node_manip::{self, Form, Manip};
use aztek_host::viewport::Viewport;
use aztek_host::Core;
use glam::{DVec2, DVec3};
use serde_json::json;

fn view() -> Viewport {
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    vp
}

fn manip(c: &mut Core, vp: &Viewport) -> Manip {
    node_manip::active_manip(c, vp, 1.0).expect("handles")
}

fn click_role(c: &mut Core, vp: &Viewport, role: &str) {
    let m = manip(c, vp);
    let h = m.handles.iter().find(|h| h.role == role).unwrap_or_else(|| panic!("no handle {role}: {:?}", m.handles.iter().map(|h| &h.role).collect::<Vec<_>>()));
    // Use the handle's own role when several share an attr.
    let at = match &h.form {
        Form::Arrow { to, .. } | Form::Cube { to, .. } => vp.screen().project(*to).unwrap(),
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => vp.screen().project(*at).unwrap(),
        Form::Ring { .. } => vp.screen().project(node_manip::ring_grip(vp, h)).unwrap(),
    };
    assert_eq!(node_manip::mouse(c, vp, 0, 1, at, 1, 1.0), Some(true), "press {role}");
    node_manip::mouse(c, vp, 2, 1, at, 0, 1.0);
}

fn grip_by_role(vp: &Viewport, m: &Manip, role: &str) -> DVec2 {
    let h = m.handles.iter().find(|h| h.role == role).unwrap_or_else(|| panic!("no handle {role}: {:?}", m.handles.iter().map(|h| &h.role).collect::<Vec<_>>()));
    let s = vp.screen();
    match &h.form {
        Form::Arrow { to, .. } | Form::Cube { to, .. } => s.project(*to).unwrap(),
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => s.project(*at).unwrap(),
        Form::Ring { .. } => s.project(node_manip::ring_grip(vp, h)).unwrap(),
    }
}

fn drag_role(c: &mut Core, vp: &Viewport, role: &str, by: DVec2) {
    let m = manip(c, vp);
    let at = grip_by_role(vp, &m, role);
    assert_eq!(node_manip::mouse(c, vp, 0, 1, at, 1, 1.0), Some(true), "press {role} at {at}");
    for k in 1..=3 {
        node_manip::mouse(c, vp, 1, 0, at + by * (k as f64 / 3.0), 1, 1.0);
    }
    node_manip::mouse(c, vp, 2, 1, at + by, 0, 1.0);
}

fn grip(vp: &Viewport, m: &Manip, attr: &str) -> DVec2 {
    let h = m.handles.iter().find(|h| h.attr == attr).unwrap_or_else(|| panic!("no handle for {attr}: {:?}", m.handles.iter().map(|h| &h.attr).collect::<Vec<_>>()));
    let s = vp.screen();
    match &h.form {
        Form::Arrow { to, .. } | Form::Cube { to, .. } => s.project(*to).unwrap(),
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => s.project(*at).unwrap(),
        Form::Ring { .. } => s.project(node_manip::ring_grip(vp, h)).unwrap(),
    }
}

/// Drags a handle by an offset in pixels, in three steps as a mouse does.
fn drag(c: &mut Core, vp: &Viewport, attr: &str, by: DVec2) {
    let m = manip(c, vp);
    let at = grip(vp, &m, attr);
    assert_eq!(node_manip::mouse(c, vp, 0, 1, at, 1, 1.0), Some(true), "press on {attr} at {at}");
    for k in 1..=3 {
        node_manip::mouse(c, vp, 1, 0, at + by * (k as f64 / 3.0), 1, 1.0);
    }
    node_manip::mouse(c, vp, 2, 1, at + by, 0, 1.0);
}

fn num(c: &mut Core, plug: &str) -> f64 {
    c.mel(&format!("getAttr {plug};")).as_f64().unwrap_or_else(|| panic!("{plug} has no number"))
}

/// The pixels that drag a handle's own axis outward.
fn outward(vp: &Viewport, m: &Manip, attr: &str, px: f64) -> DVec2 {
    let h = m.handles.iter().find(|h| h.attr == attr).unwrap();
    let s = vp.screen();
    let (a, b) = match &h.form {
        Form::Arrow { from, to } | Form::Cube { from, to } => (s.project(*from).unwrap(), s.project(*to).unwrap()),
        _ => panic!("{attr} has no axis"),
    };
    (b - a).normalize() * px
}

fn echoes(c: &mut Core) -> Vec<String> {
    c.take_log().as_array().unwrap().iter().filter(|l| l["kind"] == 0).map(|l| l["text"].as_str().unwrap().to_string()).collect()
}

fn extruded(c: &mut Core) {
    c.mel("polyCube;");
    let r = c.mel("select pCube1.f[1]; polyExtrudeFacet;");
    assert_eq!(r, json!(["polyExtrudeFace1"]));
    assert!(node_manip::after_action(c, &r));
}

#[test]
fn extrude_arrow_writes_local_translate_in_one_line_and_one_undo() {
    let mut c = Core::new();
    let vp = view();
    extruded(&mut c);
    let m = manip(&mut c, &vp);
    assert_eq!(m.node, "polyExtrudeFace1");
    let by = outward(&vp, &m, "localTranslateZ", 60.0);
    c.take_log();
    drag(&mut c, &vp, "localTranslateZ", by);
    let v = num(&mut c, "polyExtrudeFace1.localTranslateZ");
    assert!(v > 0.05, "moved outward: {v}");
    let lines = echoes(&mut c);
    assert_eq!(lines.iter().filter(|l| l.starts_with("setAttr")).count(), 1, "{lines:?}");
    assert!(lines[0].contains("polyExtrudeFace1.localTranslateZ"), "{lines:?}");
    c.mel("undo;");
    assert_eq!(num(&mut c, "polyExtrudeFace1.localTranslateZ"), 0.0);
}

#[test]
fn extrude_arrow_moves_the_mesh_along_its_drawn_axis() {
    for attr in ["localTranslateX", "localTranslateY", "localTranslateZ"] {
        let mut c = Core::new();
        let vp = view();
        extruded(&mut c);
        let m = manip(&mut c, &vp);
        let h = m.handles.iter().find(|h| h.attr == attr).unwrap();
        let Form::Arrow { from, to } = h.form else { panic!() };
        let axis = (to - from).normalize();
        let before = c.mel("xform -q -ws -t pCube1.vtx[8];");
        let by = outward(&vp, &m, attr, 50.0);
        drag(&mut c, &vp, attr, by);
        let after = c.mel("xform -q -ws -t pCube1.vtx[8];");
        let p = |v: &serde_json::Value| DVec3::new(v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap());
        let moved = p(&after) - p(&before);
        assert!(moved.length() > 0.02, "{attr} moved nothing");
        assert!(moved.normalize().dot(axis) > 0.99, "{attr}: moved {moved} against axis {axis}");
    }
}

#[test]
fn extrude_scale_and_rotate_handles_write_their_channels() {
    let mut c = Core::new();
    let vp = view();
    extruded(&mut c);
    let m = manip(&mut c, &vp);
    let by = outward(&vp, &m, "localScaleX", 40.0);
    drag(&mut c, &vp, "localScaleX", by);
    assert!(num(&mut c, "polyExtrudeFace1.localScaleX") > 1.01);
    drag(&mut c, &vp, "localRotateZ", DVec2::new(30.0, 30.0));
    assert!(num(&mut c, "polyExtrudeFace1.localRotateZ").abs() > 0.1);
}

#[test]
fn extrude_toggle_swaps_local_and_world_handles() {
    let mut c = Core::new();
    let vp = view();
    extruded(&mut c);
    let m = manip(&mut c, &vp);
    let at = grip(&vp, &m, "world");
    node_manip::mouse(&mut c, &vp, 0, 1, at, 1, 1.0);
    node_manip::mouse(&mut c, &vp, 2, 1, at, 0, 1.0);
    let m = manip(&mut c, &vp);
    assert!(m.handles.iter().any(|h| h.attr == "translateX"));
    let by = outward(&vp, &m, "translateX", 50.0);
    drag(&mut c, &vp, "translateX", by);
    assert!(num(&mut c, "polyExtrudeFace1.translateX") > 0.02);
}

#[test]
fn a_press_off_the_handles_leaves_the_view_to_select() {
    let mut c = Core::new();
    let vp = view();
    extruded(&mut c);
    assert_eq!(node_manip::mouse(&mut c, &vp, 0, 1, DVec2::new(2.0, 2.0), 1, 1.0), None);
}

#[test]
fn a_middle_drag_anywhere_takes_the_highlighted_channel() {
    let mut c = Core::new();
    let vp = view();
    extruded(&mut c);
    c.node_manip.active_attr = Some("localTranslateZ".into());
    let at = DVec2::new(3.0, 3.0);
    assert_eq!(node_manip::mouse(&mut c, &vp, 0, 2, at, 2, 1.0), Some(true));
    node_manip::mouse(&mut c, &vp, 1, 0, at + DVec2::new(40.0, -40.0), 2, 1.0);
    node_manip::mouse(&mut c, &vp, 2, 2, at + DVec2::new(40.0, -40.0), 0, 1.0);
    assert!(num(&mut c, "polyExtrudeFace1.localTranslateZ").abs() > 1e-3);
}

#[test]
fn t_finds_the_newest_node_with_handles_and_a_new_selection_forgets_the_asked_one() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; select pCube1.f[1]; polyExtrudeFacet; select pCube1.f[2]; polyPoke;");
    c.mel("select pCube1;");
    assert_eq!(manip(&mut c, &vp).node, "polyPoke1");
    node_manip::show_node(&mut c, "polyExtrudeFace1");
    assert_eq!(manip(&mut c, &vp).node, "polyExtrudeFace1");
    c.mel("select -cl; select pCube1.f[0];");
    assert_eq!(manip(&mut c, &vp).node, "polyPoke1");
}

#[test]
fn deleted_history_manipulator_does_not_follow_a_reused_name() {
    let mut c = Core::new();
    c.mel_checked("polyCube; select pCube1.f[1]; polyExtrudeFacet; select pCube1;").unwrap();
    node_manip::show_node(&mut c, "polyExtrudeFace1");
    assert_eq!(node_manip::fields_json(&mut c)["node"], "polyExtrudeFace1");

    c.mel_checked("DeleteHistory pCube1; polyCube -n other; select other.f[1]; polyExtrudeFacet; select pCube1;").unwrap();
    let info = node_manip::fields_json(&mut c);
    assert_eq!(info["node"], "pCube1");
    assert_eq!(info["fields"], json!([]));
}

#[test]
fn primitives_have_size_handles() {
    let mut c = Core::new();
    let vp = view();
    for (make, node, attrs) in [
        ("polyCube;", "polyCube1", vec!["width", "height", "depth"]),
        ("polySphere;", "polySphere1", vec!["radius"]),
        ("polyCylinder;", "polyCylinder1", vec!["radius", "height"]),
        ("polyCone;", "polyCone1", vec!["radius", "height"]),
        ("polyTorus;", "polyTorus1", vec!["radius", "sectionRadius"]),
        ("polyPlane;", "polyPlane1", vec!["width", "height"]),
    ] {
        c.mel("file -f -new;");
        c.mel(make);
        for attr in attrs {
            let before = num(&mut c, &format!("{node}.{attr}"));
            let m = manip(&mut c, &vp);
            let h = m.handles.iter().find(|h| h.attr == attr).expect(attr);
            let Form::Dot { at } = h.form else { panic!() };
            let aztek_host::node_manip::Drive::Along { axis, .. } = h.drive else { panic!() };
            let s = vp.screen();
            let by = (s.project(at + axis).unwrap() - s.project(at).unwrap()).normalize() * 40.0;
            drag(&mut c, &vp, attr, by);
            let after = num(&mut c, &format!("{node}.{attr}"));
            assert!(after > before, "{node}.{attr}: {before} to {after}");
        }
    }
}

#[test]
fn nonlinear_handles_write_their_own_attributes() {
    for (kind, attrs) in [
        ("bend", vec!["curvature", "highBound"]),
        ("twist", vec!["highBound"]),
        ("squash", vec!["factor", "expand", "lowBound"]),
        ("flare", vec!["startFlareX", "endFlareZ"]),
        ("sine", vec!["amplitude", "wavelength"]),
        ("wave", vec!["amplitude", "maxRadius"]),
    ] {
        let mut c = Core::new();
        let vp = view();
        c.mel("polyCube -sy 4; ");
        c.mel(&format!("nonLinear -type {kind};"));
        let node = format!("{kind}1");
        for attr in attrs {
            let plug = format!("{node}.{attr}");
            let before = num(&mut c, &plug);
            let m = manip(&mut c, &vp);
            assert_eq!(m.node, node);
            let by = outward(&vp, &m, attr, 40.0);
            drag(&mut c, &vp, attr, by);
            let after = num(&mut c, &plug);
            assert!((after - before).abs() > 1e-3, "{plug}: {before} to {after}");
        }
    }
}

#[test]
fn twist_rings_write_their_angles() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; nonLinear -type twist;");
    drag(&mut c, &vp, "endAngle", DVec2::new(20.0, 30.0));
    assert!(num(&mut c, "twist1.endAngle").abs() > 0.1);
}

#[test]
fn soft_mod_handles_write_radius_and_centre() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; select pCube1.vtx[0:3]; softMod -fr 2;");
    let m = manip(&mut c, &vp);
    assert_eq!(m.node, "softMod1");
    assert!(!m.lines.is_empty(), "the falloff is drawn");
    let by = outward(&vp, &m, "falloffCenterX", 40.0);
    drag(&mut c, &vp, "falloffCenterX", by);
    assert!(num(&mut c, "softMod1.falloffCenterX").abs() > 1e-3);
}

#[test]
fn mirror_plane_moves_with_its_arrow() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; polyMirrorFace pCube1;");
    let m = manip(&mut c, &vp);
    assert_eq!(m.node, "polyMirror1");
    let by = outward(&vp, &m, "mirrorPosition", 40.0);
    drag(&mut c, &vp, "mirrorPosition", by);
    assert!(num(&mut c, "polyMirror1.mirrorPosition").abs() > 1e-3);
}

#[test]
fn a_plain_object_gets_translate_arrows() {
    let mut c = Core::new();
    let vp = view();
    c.mel("spaceLocator;");
    let m = manip(&mut c, &vp);
    let by = outward(&vp, &m, "translateY", 40.0);
    drag(&mut c, &vp, "translateY", by);
    assert!(num(&mut c, "locator1.translateY") > 1e-3);
}

#[test]
fn the_in_view_rows_are_the_nodes_own() {
    let mut c = Core::new();
    extruded(&mut c);
    let f = node_manip::fields_json(&mut c);
    assert_eq!(f["node"], "polyExtrudeFace1");
    let labels: Vec<&str> = f["fields"].as_array().unwrap().iter().map(|r| r["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["Thickness", "Offset", "Divisions", "Keep Faces Together"]);
}

fn uv_of(c: &mut Core, comp: &str) -> Vec<f64> {
    c.mel(&format!("polyEditUV -q {comp};")).as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

#[test]
fn planar_projection_handles_move_the_uvs() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; select pCube1.f[*];");
    let r = c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    assert_eq!(r, json!(["polyPlanarProj1"]));
    assert!(node_manip::after_action(&mut c, &r));
    let m = manip(&mut c, &vp);
    assert_eq!(m.node, "polyPlanarProj1");
    assert_eq!(num(&mut c, "polyPlanarProj1.projectionWidth"), 1.0);
    let before = uv_of(&mut c, "pCube1.map[2]");
    let by = outward(&vp, &m, "projectionCenterX", 60.0);
    c.take_log();
    drag(&mut c, &vp, "projectionCenterX", by);
    assert!(num(&mut c, "polyPlanarProj1.projectionCenterX") > 0.01);
    let lines = echoes(&mut c);
    assert_eq!(lines.iter().filter(|l| l.starts_with("setAttr")).count(), 1, "{lines:?}");
    let after = uv_of(&mut c, "pCube1.map[2]");
    assert_ne!(before, after, "the UVs followed");
    c.mel("undo;");
    assert_eq!(uv_of(&mut c, "pCube1.map[2]"), before, "undo restores the projection's own UVs");
}

#[test]
fn projection_width_and_rings_write_attributes() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; select pCube1.f[1];");
    c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    let m = manip(&mut c, &vp);
    let h = m.handles.iter().find(|h| h.attr == "projectionWidth" && h.role == "u_scale_right").unwrap();
    let node_manip::Drive::Along { axis, .. } = h.drive else { panic!() };
    let Form::Dot { at } = h.form else { panic!() };
    let s = vp.screen();
    let by = (s.project(at + axis).unwrap() - s.project(at).unwrap()).normalize() * 40.0;
    drag_role(&mut c, &vp, "u_scale_right", by);
    assert!(num(&mut c, "polyPlanarProj1.projectionWidth") > 1.0);
    // The red T switches to the all-in-one manipulator; click the light-blue circle for local rotation rings.
    click_role(&mut c, &vp, "toggle_mode");
    click_role(&mut c, &vp, "rotation_circle");
    drag(&mut c, &vp, "rotateY", DVec2::new(30.0, 25.0));
    assert!(num(&mut c, "polyPlanarProj1.rotateY").abs() > 0.1);
}

#[test]
fn cylindrical_and_spherical_have_handles() {
    for (ty, node) in [("cylindrical", "polyCylProj1"), ("spherical", "polySphProj1")] {
        let mut c = Core::new();
        let vp = view();
        c.mel("polyCube;");
        c.exec("polyProjection", json!({"args": ["pCube1"], "type": ty})).unwrap();
        c.mel(&format!("select pCube1;"));
        let m = manip(&mut c, &vp);
        assert_eq!(m.node, node);
        let by = outward(&vp, &m, "projectionCenterY", 40.0);
        drag(&mut c, &vp, "projectionCenterY", by);
        assert!(num(&mut c, &format!("{node}.projectionCenterY")).abs() > 1e-3);
    }
}

#[test]
fn sculpt_handles() {
    let mut c = Core::new();
    let vp = view();
    c.mel("polyCube; sculpt;");
    c.mel("select pCube1;");
    let m = manip(&mut c, &vp);
    assert_eq!(m.node, "sculpt1");
    let by = outward(&vp, &m, "dropoffDistance", 40.0);
    drag(&mut c, &vp, "dropoffDistance", by);
    assert!(num(&mut c, "sculpt1.dropoffDistance") > 1.0);
}

#[test]
fn ik_handle_pole_vector_and_twist() {
    let mut c = Core::new();
    let vp = view();
    c.mel("select -cl; joint -p 0 0 0 -n a; joint -p 0 1 0.2 -n b; joint -p 0 2 0 -n d; ikHandle -sj a -ee d -sol ikRPsolver -n hd;");
    c.mel("select hd;");
    let m = manip(&mut c, &vp);
    let before = num(&mut c, "hd.poleVectorX");
    let by = outward(&vp, &m, "poleVectorX", 40.0);
    drag(&mut c, &vp, "poleVectorX", by);
    assert!((num(&mut c, "hd.poleVectorX") - before).abs() > 1e-3);
}

#[test]
fn discrete_steps_follow_move_and_scale_handle_roles() {
    use aztek_host::viewport::DiscreteStep;
    let mut c = Core::new();
    let mut vp = view();
    let near = |a: f64, b: f64, step: f64| ((a - b) / step - ((a - b) / step).round()).abs() < 1e-6;
    vp.show_manip_step[0] = DiscreteStep { on: true, relative: true, step: 2.0 };
    vp.show_manip_step[2] = DiscreteStep { on: true, relative: true, step: 0.5 };
    c.mel("polyCube; select pCube1.vtx[0:3]; softMod -fr 2;");
    let x0 = num(&mut c, "softMod1.falloffCenterX");
    let by = outward(&vp, &manip(&mut c, &vp), "falloffCenterX", 40.0);
    drag(&mut c, &vp, "falloffCenterX", by);
    let x1 = num(&mut c, "softMod1.falloffCenterX");
    assert!((x1 - x0).abs() > 1e-4 && near(x1, x0, 2.0), "falloffCenterX is a Move handle: {x0} -> {x1}");
    let r0 = num(&mut c, "softMod1.falloffRadius");
    drag_role(&mut c, &vp, "falloffRadius", DVec2::new(60.0, 0.0));
    let r1 = num(&mut c, "softMod1.falloffRadius");
    assert!((r1 - r0).abs() > 1e-4 && near(r1, r0, 0.5), "falloffRadius is a Scale handle: {r0} -> {r1}");
    // poleVectorX/Y/Z on an IK handle are Move handles too.
    c.mel("select -cl; joint -p 0 0 0 -n a; joint -p 0 1 0.2 -n b; joint -p 0 2 0 -n d; ikHandle -sj a -ee d -sol ikRPsolver -n hd; select hd;");
    let p0 = num(&mut c, "hd.poleVectorX");
    let by = outward(&vp, &manip(&mut c, &vp), "poleVectorX", 40.0);
    drag(&mut c, &vp, "poleVectorX", by);
    let p1 = num(&mut c, "hd.poleVectorX");
    assert!((p1 - p0).abs() > 1e-4 && near(p1, p0, 2.0), "poleVectorX is a Move handle: {p0} -> {p1}");
}

#[test]
fn camera_centre_of_interest() {
    let mut c = Core::new();
    let vp = view();
    c.mel("camera -n shot; move 0 0 8 shot1;");
    c.mel("select shot1;");
    let m = manip(&mut c, &vp);
    let h = m.handles.iter().find(|h| h.attr == "centerOfInterest").expect("the mark");
    let node_manip::Drive::Along { start, .. } = h.drive else { panic!() };
    let at = grip(&vp, &m, "centerOfInterest");
    node_manip::mouse(&mut c, &vp, 0, 1, at, 1, 1.0);
    node_manip::mouse(&mut c, &vp, 1, 0, at + DVec2::new(0.0, 40.0), 1, 1.0);
    node_manip::mouse(&mut c, &vp, 2, 1, at + DVec2::new(0.0, 40.0), 0, 1.0);
    let v = num(&mut c, &format!("{}.centerOfInterest", m.node));
    assert!((v - start).abs() > 1e-3, "{start} to {v}");
}

/// Rotation rings draw and pick only their camera-facing half, or the whole circle when face-on.
fn assert_ring_arc_visible(vp: &Viewport, m: &Manip, lines: &[(DVec3, DVec3, [u8; 4])], h: &node_manip::Handle) {
    let Form::Ring { centre, axis, radius, full_circle } = h.form else { panic!("{} is not a ring", h.role) };
    assert!(!full_circle, "{} is an object-axis ring", h.role);
    let eye = if vp.cam.ortho() { vp.cam.dir_to_eye() } else { (vp.cam.eye() - centre).normalize_or_zero() };
    let segs: Vec<_> = lines
        .iter()
        .filter(|(a, b, c)| {
            let mid = (*a + *b) * 0.5;
            *c == h.color && ((mid - centre).length() - radius).abs() < radius * 0.02
        })
        .collect();
    assert_eq!(segs.len(), 48, "{} draws 48 arc segments", h.role);
    if axis.cross(eye).length_squared() < 1e-12 {
        let (u, _) = axis.any_orthonormal_pair();
        let along: Vec<f64> = segs.iter().map(|(a, b, _)| ((*a + *b) * 0.5 - centre).dot(u) / radius).collect();
        assert!(along.iter().any(|&x| x > 0.9) && along.iter().any(|&x| x < -0.9), "{} face-on ring is not whole", h.role);
        return;
    }
    assert!(segs.iter().all(|(a, b, _)| ((*a + *b) * 0.5 - centre).dot(eye) >= -1e-6 * radius), "{} draws an away-facing half", h.role);
    let (first, _, _) = segs[0];
    let (_, last, _) = *segs.last().unwrap();
    assert!((first - centre).dot(last - centre) < -0.999 * radius * radius, "{} does not span half a circle", h.role);
    let screen = vp.screen();
    assert!(
        segs.iter()
            .map(|(a, b, _)| (*a + *b) * 0.5)
            .any(|p| screen.project(p).is_some_and(|px| node_manip::hit(vp, m, px, 1.0).is_some_and(|x| x.role == h.role))),
        "{} has no pickable near-side arc point",
        h.role
    );
    let away = segs
        .iter()
        .map(|(a, b, _)| (*a + *b) * 0.5)
        .filter(|&p| (p - centre).dot(eye) > 0.5 * radius)
        .map(|p| centre - (p - centre));
    for p in away {
        assert_ne!(
            node_manip::hit(vp, m, screen.project(p).unwrap(), 1.0).map(|x| x.role.as_str()),
            Some(h.role.as_str()),
            "{} away half picked",
            h.role
        );
    }
}

#[test]
fn node_manip_and_edit_pivot_rings_show_only_their_camera_facing_half() {
    let mut c = Core::new();
    let vp = view();
    // Extrude family: three RGB rotate rings.
    extruded(&mut c);
    let m = manip(&mut c, &vp);
    let lines = node_manip::draw_lines(&mut c, &vp, 1.0);
    let rings: Vec<_> = m.handles.iter().filter(|h| matches!(h.form, Form::Ring { .. })).collect();
    assert_eq!(rings.len(), 3, "extrude has three rotate rings");
    for h in rings {
        assert_ring_arc_visible(&vp, &m, &lines, h);
    }
    // A cut plane's rotate rings.
    c.mel("file -f -new; polyCube -n box -w 2 -h 2 -d 2 -sx 1;");
    c.exec("polyCut", json!({"args": ["box.f[*]"], "cutPlaneCenter": [0.0, 0.0, 0.0], "cutPlaneRotate": aztek_host::tools_quad::cut_rotation(DVec3::X), "worldSpace": true, "deleteFaces": true})).unwrap();
    c.mel("select -r polyCut1;");
    let m = manip(&mut c, &vp);
    let lines = node_manip::draw_lines(&mut c, &vp, 1.0);
    let rings: Vec<_> = m.handles.iter().filter(|h| matches!(h.form, Form::Ring { .. })).collect();
    assert_eq!(rings.len(), 3, "cut plane has three rotate rings");
    for h in rings {
        assert_ring_arc_visible(&vp, &m, &lines, h);
    }
    // A twist deformer's start and end angle rings.
    c.mel("file -f -new; polyCube; nonLinear -type twist;");
    let m = manip(&mut c, &vp);
    let lines = node_manip::draw_lines(&mut c, &vp, 1.0);
    let rings: Vec<_> = m.handles.iter().filter(|h| matches!(h.form, Form::Ring { .. })).collect();
    assert_eq!(rings.len(), 2, "twist has two angle rings");
    for h in rings {
        assert_ring_arc_visible(&vp, &m, &lines, h);
    }
    // Edit Pivot rings share the same arc for drawing and picking.
    c.mel("select -r pCube1;");
    let mut vp = view();
    vp.tool = aztek_host::viewport::Tool::Move;
    vp.pivot_mode = true;
    vp.pivot_rings = true;
    vp.update_frame(&mut c.s);
    let items = aztek_host::viewport::gather(&mut c.s.graph);
    let pivot = vp.manip_pivot(&mut c.s, &items).unwrap();
    let eye = (vp.cam.eye() - pivot).normalize_or_zero();
    let r = vp.handle_len(pivot, 1.0) * 1.22;
    for i in 0..3 {
        let ax = vp.frame.col(i);
        let segs = aztek_host::viewport::camera_facing_arc(&vp.cam, ax, pivot, r, 64);
        assert_eq!(segs.len(), 64);
        if ax.cross(eye).length_squared() < 1e-12 {
            let (u, _) = ax.any_orthonormal_pair();
            let along: Vec<f64> = segs.iter().map(|(a, b)| ((*a + *b) * 0.5 - pivot).dot(u) / r).collect();
            assert!(along.iter().any(|&x| x > 0.9) && along.iter().any(|&x| x < -0.9), "face-on pivot ring {i} is not whole");
            continue;
        }
        assert!(segs.iter().all(|(a, b)| ((*a + *b) * 0.5 - pivot).dot(eye) >= -1e-6 * r), "pivot ring {i} has an away-facing half");
        let near = (segs[32].0 + segs[31].1) * 0.5;
        let far = pivot - (near - pivot);
        assert_eq!(vp.manip_hit(pivot, vp.screen().project(near).unwrap(), 1.0), Some(aztek_host::viewport::Handle::PivotRing(i)), "pivot ring {i} near pick");
        assert_ne!(vp.manip_hit(pivot, vp.screen().project(far).unwrap(), 1.0), Some(aztek_host::viewport::Handle::PivotRing(i)), "pivot ring {i} away pick");
    }
}
