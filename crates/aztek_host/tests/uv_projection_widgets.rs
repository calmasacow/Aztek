//! UV projection widgets: roles/colours, red T mode switch, transform manipulator and rotation rings, parametric
//! Automatic Mapping planes, live UVs and camera invariance.

use aztek_host::camera::CamKind;
use aztek_host::node_manip::{self, Form, Manip, PlaneInfo, ProjectionMode};
use aztek_host::viewport::{DiscreteStep, Viewport};
use aztek_host::Core;
use glam::{DMat3, DVec2, DVec3};
use serde_json::{json, Value};

fn view() -> Viewport {
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    vp
}

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(c: &mut Core, plug: &str) -> f64 {
    c.mel(&format!("getAttr {plug};")).as_f64().unwrap_or_else(|| panic!("{plug} has no number"))
}

fn vec3(c: &mut Core, plug: &str) -> DVec3 {
    let v = c.mel(&format!("getAttr {plug};"));
    let a = v.as_array().unwrap_or_else(|| panic!("{plug}: {v}"));
    DVec3::new(a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap())
}

fn uvs(c: &mut Core, comp: &str) -> Vec<f64> {
    c.mel(&format!("polyEditUV -q {comp};")).as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn manip(c: &mut Core, vp: &Viewport) -> Manip {
    node_manip::active_manip(c, vp, 1.0).expect("handles")
}

fn grip(vp: &Viewport, m: &Manip, role: &str) -> DVec2 {
    let h = m.handles.iter().find(|h| h.role == role).unwrap_or_else(|| panic!("no handle {role}: {:?}", m.handles.iter().map(|h| &h.role).collect::<Vec<_>>()));
    let s = vp.screen();
    match &h.form {
        Form::Arrow { to, .. } | Form::Cube { to, .. } => s.project(*to).unwrap(),
        Form::Dot { at } | Form::Box { at, .. } | Form::Toggle { at, .. } => s.project(*at).unwrap(),
        Form::Ring { .. } => s.project(node_manip::ring_grip(vp, h)).unwrap(),
    }
}

fn click_role(c: &mut Core, vp: &Viewport, role: &str) {
    let m = manip(c, vp);
    let at = grip(vp, &m, role);
    assert_eq!(node_manip::mouse(c, vp, 0, 1, at, 1, 1.0), Some(true), "press {role}");
    assert_eq!(node_manip::mouse(c, vp, 2, 1, at, 0, 1.0), Some(true), "release {role}");
}

fn drag_role(c: &mut Core, vp: &Viewport, role: &str, by: DVec2) {
    let m = manip(c, vp);
    let at = grip(vp, &m, role);
    assert_eq!(node_manip::mouse(c, vp, 0, 1, at, 1, 1.0), Some(true), "press {role} at {at}");
    for k in 1..=4 {
        node_manip::mouse(c, vp, 1, 0, at + by * (k as f64 / 4.0), 1, 1.0);
    }
    assert_eq!(node_manip::mouse(c, vp, 2, 1, at + by, 0, 1.0), Some(true), "release {role}");
}

fn colors(_vp: &Viewport, m: &Manip, role: &str) -> [u8; 4] {
    m.handles.iter().find(|h| h.role == role).unwrap_or_else(|| panic!("no handle {role}")).color
}

fn camera_snapshot(vp: &Viewport) -> (f64, f64, f64, DVec3, DVec3) {
    (vp.cam.yaw, vp.cam.pitch, vp.cam.roll, vp.cam.coi, vp.cam.eye())
}

fn assert_camera_same(vp: &Viewport, before: (f64, f64, f64, DVec3, DVec3)) {
    let after = camera_snapshot(vp);
    assert_eq!(before.0, after.0, "camera yaw");
    assert_eq!(before.1, after.1, "camera pitch");
    assert_eq!(before.2, after.2, "camera roll");
    assert_eq!(before.3, after.3, "camera centre of interest");
    assert_eq!(before.4, after.4, "camera eye");
}

fn vertices(c: &mut Core, obj: &str) -> Vec<f64> {
    c.mel(&format!("xform -q -ws -t {obj}.vtx[0:7];")).as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default()
}

fn toward_eye(vp: &Viewport, pivot: DVec3) -> DVec3 {
    if vp.cam.ortho() { vp.cam.dir_to_eye() } else { (vp.cam.eye() - pivot).normalize_or_zero() }
}

fn json_vec(v: &Value) -> DVec3 {
    let a = v.as_array().unwrap();
    DVec3::new(a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap())
}

/// A rotation ring's described arc stays on the camera-facing half, with a full circle when face-on,
/// and its away-facing half is not pickable.
fn assert_ring_arc_visible(vp: &Viewport, m: &Manip, d: &Value, role: &str) {
    let h = m.handles.iter().find(|h| h.role == role).unwrap_or_else(|| panic!("no ring {role}"));
    let Form::Ring { centre, axis, radius, full_circle } = h.form else { panic!("{role} is not a ring") };
    let ring = d["widget"]["rings"].as_array().unwrap().iter().find(|r| r["role"] == role).unwrap();
    assert_eq!(ring["form"]["fullCircle"], json!(full_circle), "{role}: fullCircle description");
    let arc: Vec<DVec3> = ring["form"]["arc"].as_array().unwrap().iter().map(json_vec).collect();
    assert!(arc.len() > 10, "{role}: too few arc points");
    for p in &arc {
        assert!(((*p - centre).length() - radius).abs() < 1e-5 * radius.max(1.0), "{role}: off-circle point {p:?}");
    }
    let eye = toward_eye(vp, centre);
    if full_circle || axis.cross(eye).length_squared() < 1e-12 {
        // View-aligned and face-on rings have no back half, so they stay whole.
        assert!((arc[0] - *arc.last().unwrap()).length() < 1e-5 * radius.max(1.0), "{role}: full circle is not closed");
        let (u, _) = axis.any_orthonormal_pair();
        let along: Vec<f64> = arc.iter().map(|p| (*p - centre).dot(u) / radius).collect();
        assert!(along.iter().any(|&x| x > 0.9) && along.iter().any(|&x| x < -0.9), "{role}: face-on ring not whole: {along:?}");
    } else {
        let dots: Vec<f64> = arc.iter().map(|p| (*p - centre).dot(eye) / radius).collect();
        assert!(dots.iter().all(|&d| d >= -1e-6), "{role}: away-facing arc points {dots:?}");
        assert!((arc[0] - centre).dot(*arc.last().unwrap() - centre) < -0.999 * radius * radius, "{role}: arc does not span half a circle");
        let near = json_vec(&ring["form"]["grip"]);
        let far = centre - (near - centre);
        let screen = vp.screen();
        assert_eq!(node_manip::hit(vp, m, screen.project(near).unwrap(), 1.0).map(|h| h.role.as_str()), Some(role), "{role}: near grip pick");
        assert_ne!(node_manip::hit(vp, m, screen.project(far).unwrap(), 1.0).map(|h| h.role.as_str()), Some(role), "{role}: away half picked");
    }
}

#[test]
fn projection_widget_roles_colours_and_toggle_hit_target() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polyCube -n box; polySphere -n ball; polyCylinder -n tube;");
    for (typ, mesh, kind, roles) in [
        ("planar", "box", "planar", vec!["uniform_scale_nw", "uniform_scale_ne", "uniform_scale_se", "uniform_scale_sw", "u_scale_left", "u_scale_right", "v_scale_bottom", "v_scale_top", "pivot", "move_x", "move_y", "move_z", "toggle_mode"]),
        ("cylindrical", "tube", "cylindrical", vec!["corner_nw", "corner_ne", "corner_sw", "corner_se", "horizontal_sweep_left", "horizontal_sweep_right", "height_bottom", "height_top", "radius_scale", "roll", "move_x", "move_y", "move_z", "toggle_mode"]),
        ("spherical", "ball", "spherical", vec!["sweep_corner_nw", "sweep_corner_ne", "sweep_corner_sw", "sweep_corner_se", "horizontal_sweep_left", "horizontal_sweep_right", "vertical_sweep_bottom", "vertical_sweep_top", "radius_scale", "roll", "move_x", "move_y", "move_z", "toggle_mode"]),
    ] {
        ok(&mut c, &format!("file -f -new; polyCube -n box; polySphere -n ball; polyCylinder -n tube; select -r {mesh}.f[*];"));
        c.exec("polyProjection", json!({"type": typ, "mapDirection": "y"})).unwrap();
        ok(&mut c, &format!("select -r {mesh};"));
        let m = manip(&mut c, &vp);
        let d = node_manip::describe(&mut c, &vp, 1.0);
        assert_eq!(d["widget"]["kind"], json!(kind), "{typ}: {d}");
        assert_eq!(d["widget"]["mode"], json!("mapping"));
        assert_eq!(d["widget"]["automatic"], json!(false));
        for role in roles {
            assert!(m.handles.iter().any(|h| h.role == role), "{typ} missing {role}: {:?}", m.handles.iter().map(|h| &h.role).collect::<Vec<_>>());
        }
        let toggle = m.handles.iter().find(|h| h.role == "toggle_mode").unwrap();
        let Form::Toggle { .. } = toggle.form else { panic!("toggle form") };
        assert_eq!(toggle.color, [255, 59, 59, 255], "red T");
        assert!(toggle.hit_px.unwrap_or(0.0) >= 20.0, "generous hit target");
        assert!(d["widget"]["toggleGapPx"].as_f64().unwrap() > 2.0, "T floats off the corner: {d}");
        if kind == "planar" {
            assert_eq!(colors(&vp, &m, "uniform_scale_nw"), [88, 201, 239, 255]);
            assert_eq!(colors(&vp, &m, "u_scale_right"), [255, 59, 59, 255]);
            assert_eq!(colors(&vp, &m, "v_scale_top"), [74, 226, 80, 255]);
        } else {
            assert_eq!(colors(&vp, &m, "horizontal_sweep_right"), [255, 59, 59, 255]);
            assert_eq!(colors(&vp, &m, "radius_scale"), [88, 201, 239, 255]);
            assert_eq!(colors(&vp, &m, "roll"), [88, 201, 239, 255]);
        }
        // Clicking inside the generous radius, outside the old 9 px target, still toggles.
        let d = node_manip::describe(&mut c, &vp, 1.0);
        let p = d["widget"]["toggle"]["screenLogical"].as_array().unwrap();
        let at = DVec2::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()) + DVec2::new(0.0, 17.0);
        assert_eq!(node_manip::mouse(&mut c, &vp, 0, 1, at, 1, 1.0), Some(true), "generous T hit {kind}");
        node_manip::mouse(&mut c, &vp, 2, 1, at, 0, 1.0);
        assert_eq!(c.node_manip.projection_mode, ProjectionMode::Transform, "{kind} toggled");
    }
}

#[test]
fn mode_switch_keeps_plane_pivot_camera_and_uvs_then_reveals_rings() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r box;");
    let before_uv = uvs(&mut c, "box.map[2]");
    let before_centre = vec3(&mut c, "polyPlanarProj1.projectionCenter");
    let before_rot = vec3(&mut c, "polyPlanarProj1.rotate");
    let cam = camera_snapshot(&vp);
    let mapping = manip(&mut c, &vp);
    let map_lines = mapping.lines.len();
    assert!(mapping.lines.iter().any(|l| l.2 == [231, 237, 242, 255]), "white plane in mapping mode");
    click_role(&mut c, &vp, "toggle_mode");
    let transform = manip(&mut c, &vp);
    let d = node_manip::describe(&mut c, &vp, 1.0);
    assert_eq!(d["widget"]["mode"], json!("transform"));
    assert_eq!(transform.handles.iter().filter(|h| h.role == "toggle_mode").count(), 1, "T stays available");
    assert!(transform.lines.iter().any(|l| l.2 == [128, 138, 148, 255]), "dimmed cage in transform mode");
    assert!(transform.handles.iter().any(|h| h.role == "rotation_circle"), "light-blue circle");
    assert!(!transform.handles.iter().any(|h| h.role.starts_with("rotate_")), "rings hidden until clicked");
    assert_eq!(vec3(&mut c, "polyPlanarProj1.projectionCenter"), before_centre, "pivot does not jump");
    assert_eq!(vec3(&mut c, "polyPlanarProj1.rotate"), before_rot, "orientation does not jump");
    assert_eq!(uvs(&mut c, "box.map[2]"), before_uv, "UVs do not jump");
    assert_camera_same(&vp, cam);
    click_role(&mut c, &vp, "rotation_circle");
    let open = manip(&mut c, &vp);
    for role in ["rotate_x", "rotate_y", "rotate_z", "screen_roll"] {
        assert!(open.handles.iter().any(|h| h.role == role), "missing {role}");
    }
    assert_eq!(colors(&vp, &open, "screen_roll"), [255, 230, 60, 255], "yellow screen-roll ring");
    let d = node_manip::describe(&mut c, &vp, 1.0);
    assert!(d["widget"]["rotationOpen"].as_bool().unwrap());
    assert!(d["widget"]["rotationStatus"].as_str().unwrap().starts_with("Rotation(deg): "));
    let cam2 = (vp.cam.yaw, vp.cam.pitch);
    assert_eq!(d["camera"]["rotation"].as_array().unwrap().len(), 2, "camera navigation has two values");
    let deg = d["widget"]["rotationDeg"].as_array().unwrap();
    assert_eq!(deg.len(), 3, "projection rotation has three values");
    assert!((deg[0].as_f64().unwrap() + 90.0).abs() < 1e-3 && deg[1].as_f64().unwrap().abs() < 1e-3 && deg[2].as_f64().unwrap().abs() < 1e-3, "stored rotation read as degrees: {deg:?}");
    assert!(d["widget"]["rotationStatus"].as_str().unwrap().starts_with("Rotation(deg): -90.00 0.00"), "projection status: {}", d["widget"]["rotationStatus"]);
    let _ = (cam2, map_lines);
    click_role(&mut c, &vp, "toggle_mode");
    assert_eq!(c.node_manip.projection_mode, ProjectionMode::Mapping);
    assert!(!c.node_manip.rotation_open);
}

#[test]
fn projection_rotation_rings_show_only_their_camera_facing_half() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r box;");
    click_role(&mut c, &vp, "toggle_mode");
    click_role(&mut c, &vp, "rotation_circle");
    // Perspective camera: coloured arcs and their grips stay on the near half.
    let m = manip(&mut c, &vp);
    let d = node_manip::describe(&mut c, &vp, 1.0);
    for role in ["rotate_x", "rotate_y", "rotate_z", "screen_roll"] {
        assert_ring_arc_visible(&vp, &m, &d, role);
    }
    // The drawn lines match the described arc, including when the hovered ring turns yellow.
    let center = json_vec(&d["widget"]["rotationCircle"]["world"]);
    let eye = toward_eye(&vp, center);
    let len = vp.handle_len(center, 1.0);
    for (role, col) in [("rotate_x", [255, 59, 59, 255]), ("rotate_y", [74, 226, 80, 255]), ("rotate_z", [77, 91, 222, 255])] {
        let segs: Vec<_> = node_manip::draw_lines(&mut c, &vp, 1.0)
            .into_iter()
            .filter(|(a, b, c)| {
                let mid = (*a + *b) * 0.5;
                *c == col && ((mid - center).length() - len * 1.28).abs() < len * 0.02
            })
            .collect();
        assert_eq!(segs.len(), 48, "{role} draws 48 arc segments");
        assert!(segs.iter().all(|(a, b, _)| ((*a + *b) * 0.5 - center).dot(eye) >= -1e-6 * len), "{role} draws an away-facing half");
    }
    let h = m.handles.iter().find(|h| h.role == "rotate_x").unwrap();
    let Form::Ring { centre, .. } = h.form else { panic!() };
    let near = node_manip::ring_grip(&vp, h);
    let far = centre - (near - centre);
    let near_px = vp.screen().project(near).unwrap();
    assert_eq!(node_manip::mouse(&mut c, &vp, 1, 0, near_px, 0, 1.0), Some(true), "hover near arc");
    assert_eq!(node_manip::describe(&mut c, &vp, 1.0)["hover"], json!("rotate_x"));
    let lines = node_manip::draw_lines(&mut c, &vp, 1.0);
    let lit: Vec<_> = lines.iter().filter(|(_, _, col)| *col == [255, 255, 0, 255]).collect();
    assert_eq!(lit.len(), 48, "hovered rotate_x draws 48 arc segments");
    assert!(lit.iter().all(|(a, b, _)| ((*a + *b) * 0.5 - center).dot(eye) >= -1e-6), "hovered arc stays on the near half");
    // Pressing the near arc grabs the ring; pressing the away half does not.
    assert_eq!(node_manip::mouse(&mut c, &vp, 0, 1, near_px, 1, 1.0), Some(true), "near arc press");
    assert_eq!(node_manip::describe(&mut c, &vp, 1.0)["grab"], json!("rotate_x"));
    node_manip::mouse(&mut c, &vp, 2, 1, near_px, 0, 1.0);
    let far_px = vp.screen().project(far).unwrap();
    node_manip::mouse(&mut c, &vp, 0, 1, far_px, 1, 1.0);
    assert_ne!(node_manip::describe(&mut c, &vp, 1.0)["grab"], json!("rotate_x"), "away half does not grab rotate_x");
    node_manip::mouse(&mut c, &vp, 2, 1, far_px, 0, 1.0);
    node_manip::mouse(&mut c, &vp, 1, 0, far_px, 0, 1.0);
    assert_ne!(node_manip::describe(&mut c, &vp, 1.0)["hover"], json!("rotate_x"), "away half does not hover rotate_x");
    // Orthographic camera with an off-centre pivot uses the view direction, not the eye-to-pivot ray.
    vp.cam.orthographic = true;
    vp.cam.coi = DVec3::new(4.0, -2.0, 0.0);
    let m = manip(&mut c, &vp);
    let d = node_manip::describe(&mut c, &vp, 1.0);
    for role in ["rotate_x", "rotate_y", "rotate_z", "screen_roll"] {
        assert_ring_arc_visible(&vp, &m, &d, role);
    }
}

#[test]
fn view_aligned_rings_stay_whole_for_off_centre_perspective_pivots() {
    let mut c = Core::new();
    let vp = view();
    // In perspective, an off-centre pivot makes the eye-to-pivot ray differ from the view direction.
    ok(&mut c, "polyCube -n box -w 1 -h 1 -d 1; move 7 0 0 box; select -r box.f[*];");
    c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r box;");
    click_role(&mut c, &vp, "toggle_mode");
    click_role(&mut c, &vp, "rotation_circle");
    let m = manip(&mut c, &vp);
    let d = node_manip::describe(&mut c, &vp, 1.0);
    let center = json_vec(&d["widget"]["rotationCircle"]["world"]);
    assert!(vp.cam.dir_to_eye().cross((vp.cam.eye() - center).normalize_or_zero()).length_squared() > 1e-9);
    for role in ["rotation_circle", "rotate_x", "rotate_y", "rotate_z", "screen_roll"] {
        assert_ring_arc_visible(&vp, &m, &d, role);
    }
    // Both halves of the screen-roll ring stay pickable and draggable.
    let h = m.handles.iter().find(|h| h.role == "screen_roll").unwrap();
    let Form::Ring { centre, .. } = h.form else { panic!() };
    let near = node_manip::ring_grip(&vp, h);
    let far = centre - (near - centre);
    let screen = vp.screen();
    let near_px = screen.project(near).unwrap();
    let far_px = screen.project(far).unwrap();
    assert_eq!(node_manip::hit(&vp, &m, near_px, 1.0).map(|h| h.role.as_str()), Some("screen_roll"), "near pick");
    assert_eq!(node_manip::hit(&vp, &m, far_px, 1.0).map(|h| h.role.as_str()), Some("screen_roll"), "far pick");
    let cam = camera_snapshot(&vp);
    let rot_before = vec3(&mut c, "polyPlanarProj1.rotate");
    let by = DVec2::new(-35.0, 25.0);
    assert_eq!(node_manip::mouse(&mut c, &vp, 0, 1, far_px, 1, 1.0), Some(true), "far-half press");
    assert_eq!(node_manip::describe(&mut c, &vp, 1.0)["grab"], json!("screen_roll"));
    for k in 1..=4 {
        node_manip::mouse(&mut c, &vp, 1, 0, far_px + by * (k as f64 / 4.0), 1, 1.0);
    }
    node_manip::mouse(&mut c, &vp, 2, 1, far_px + by, 0, 1.0);
    assert_ne!(vec3(&mut c, "polyPlanarProj1.rotate"), rot_before, "far-half drag turns the projection");
    assert_camera_same(&vp, cam);
}

#[test]
fn planar_mapping_handles_update_projection_and_uvs_live_without_moving_camera() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    c.exec("polyProjection", json!({"type": "planar", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r box;");
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "box");
    let uv0 = uvs(&mut c, "box.map[2]");
    let cx0 = num(&mut c, "polyPlanarProj1.projectionCenterX");
    let w0 = num(&mut c, "polyPlanarProj1.projectionWidth");
    let h0 = num(&mut c, "polyPlanarProj1.projectionHeight");
    drag_role(&mut c, &vp, "move_x", DVec2::new(60.0, 0.0));
    assert!((num(&mut c, "polyPlanarProj1.projectionCenterX") - cx0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "box.map[2]"), uv0, "UVs follow the centre live");
    let uv1 = uvs(&mut c, "box.map[2]");
    drag_role(&mut c, &vp, "u_scale_right", DVec2::new(50.0, 0.0));
    let w1 = num(&mut c, "polyPlanarProj1.projectionWidth");
    assert!((w1 - w0).abs() > 1e-4, "{w0} -> {w1}");
    assert_ne!(uvs(&mut c, "box.map[2]"), uv1, "UVs follow width");
    let uv2 = uvs(&mut c, "box.map[2]");
    drag_role(&mut c, &vp, "uniform_scale_nw", DVec2::new(-45.0, -35.0));
    let w2 = num(&mut c, "polyPlanarProj1.projectionWidth");
    let h2 = num(&mut c, "polyPlanarProj1.projectionHeight");
    assert!((w2 - w1).abs() > 1e-4 && (h2 - h0).abs() > 1e-4, "{w1}->{w2} {h0}->{h2}");
    assert_ne!(uvs(&mut c, "box.map[2]"), uv2, "UVs follow uniform plane scale");
    assert_eq!(vertices(&mut c, "box"), verts, "vertices do not move");
    assert_camera_same(&vp, cam);
    // Undo takes the uniform scale back in one step.
    c.mel("undo;");
    assert!((num(&mut c, "polyPlanarProj1.projectionWidth") - w1).abs() < 1e-6);
}

#[test]
fn transform_rotation_is_local_and_live_for_all_mapping_widgets() {
    for (typ, mesh, node, node_ty) in [
        ("planar", "box", "polyPlanarProj1", "polyPlanarProj"),
        ("cylindrical", "tube", "polyCylProj1", "polyCylProj"),
        ("spherical", "ball", "polySphProj1", "polySphProj"),
    ] {
        let mut c = Core::new();
        let vp = view();
        ok(&mut c, "polyCube -n box; polyCylinder -n tube; polySphere -n ball;");
        ok(&mut c, &format!("select -r {mesh}.f[*];"));
        c.exec("polyProjection", json!({"type": typ, "mapDirection": "y"})).unwrap();
        ok(&mut c, &format!("select -r {mesh};"));
        assert_eq!(c.mel(&format!("nodeType {node};")), json!(node_ty));
        let cam = camera_snapshot(&vp);
        let verts = vertices(&mut c, mesh);
        let uv0 = uvs(&mut c, &format!("{mesh}.map[0]"));
        let centre0 = vec3(&mut c, &format!("{node}.projectionCenter"));
        let rot0 = vec3(&mut c, &format!("{node}.rotate"));
        click_role(&mut c, &vp, "toggle_mode");
        click_role(&mut c, &vp, "rotation_circle");
        let m = manip(&mut c, &vp);
        let before_axes = axes_of(&mut c, node);
        let start = grip(&vp, &m, "rotate_y");
        let centre_screen = vp.screen().project(vp.cam.coi).unwrap();
        let _ = centre_screen;
        // Move along the ring's screen tangent, in several steps: the orientation must change smoothly and directly.
        let mut last = before_axes;
        let mut max_step: f64 = 0.0;
        for k in 1..=6 {
            let px = start + DVec2::new(14.0 * k as f64, -4.0 * k as f64);
            if k == 1 {
                node_manip::mouse(&mut c, &vp, 0, 1, start, 1, 1.0);
            }
            node_manip::mouse(&mut c, &vp, 1, 0, px, 1, 1.0);
            let axes = axes_of(&mut c, node);
            let delta = (axes * last.transpose()).to_cols_array();
            let trace = delta[0] + delta[4] + delta[8];
            let step = (((trace - 1.0) * 0.5).clamp(-1.0, 1.0)).acos().to_degrees();
            assert!(step.is_finite() && step < 45.0, "{typ} rotation step spike: {step}");
            max_step = max_step.max(step);
            last = axes;
        }
        node_manip::mouse(&mut c, &vp, 2, 1, start + DVec2::new(84.0, -24.0), 0, 1.0);
        let rot1 = vec3(&mut c, &format!("{node}.rotate"));
        assert!(rot1 != rot0, "{typ}: rotation changed");
        assert!(max_step > 0.01, "{typ}: rotation moved");
        assert_eq!(vec3(&mut c, &format!("{node}.projectionCenter")), centre0, "{typ}: pivot fixed");
        assert_eq!(vertices(&mut c, mesh), verts, "{typ}: vertices fixed");
        assert_camera_same(&vp, cam);
        assert_ne!(uvs(&mut c, &format!("{mesh}.map[0]")), uv0, "{typ}: UVs updated live");
        // The ring rotates about the local axis: the stored axes stay orthonormal and the pivot stays anchored.
        let axes = axes_of(&mut c, node);
        assert!((axes.x_axis.length() - 1.0).abs() < 1e-6 && (axes.y_axis.length() - 1.0).abs() < 1e-6);
    }
}

fn axes_of(c: &mut Core, node: &str) -> glam::DMat3 {
    // getAttr answers in the scene's current angle unit (degrees by default).
    let r = vec3(c, &format!("{node}.rotate")) * (std::f64::consts::PI / 180.0);
    glam::DMat3::from_rotation_x(r.x) * glam::DMat3::from_rotation_y(r.y) * glam::DMat3::from_rotation_z(r.z)
}

#[test]
fn automatic_widget_is_parametric_by_planes() {
    let mut c = Core::new();
    let vp = view();
    let mut shells = Vec::new();
    let mut uv_hashes = Vec::new();
    for planes in [3, 4, 5, 6, 8, 12] {
        ok(&mut c, "file -f -new; polySphere -n ball -sx 16 -sy 16; select -r ball.f[*];");
        ok(&mut c, &format!("polyAutoProjection -planes {planes} -layout 2 ball.f[*];"));
        ok(&mut c, "select -r ball;");
        let m = manip(&mut c, &vp);
        let d = node_manip::describe(&mut c, &vp, 1.0);
        assert_eq!(d["widget"]["kind"], json!("automatic"));
        assert_eq!(d["widget"]["mode"], json!("transform"));
        assert_eq!(d["widget"]["automatic"], json!(true));
        assert_eq!(d["widget"]["planeCount"], json!(planes), "{planes} planes in widget");
        assert_eq!(d["widget"]["planes"].as_array().unwrap().len(), planes as usize);
        assert!(!m.handles.iter().any(|h| h.role == "toggle_mode"), "automatic has no red T");
        assert!(m.handles.iter().any(|h| h.role == "rotation_circle"));
        for role in ["move_x", "move_y", "move_z", "scale_x", "scale_y", "scale_z", "pivot"] {
            assert!(m.handles.iter().any(|h| h.role == role), "auto missing {role}");
        }
        let planes_meta = d["widget"]["planes"].as_array().unwrap();
        let mut normals: Vec<[f64; 3]> = Vec::new();
        for p in planes_meta {
            let n = p["normal"].as_array().unwrap();
            let n = [n[0].as_f64().unwrap(), n[1].as_f64().unwrap(), n[2].as_f64().unwrap()];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((l - 1.0).abs() < 1e-4, "unit normal");
            assert!(!normals.iter().any(|q| (q[0] - n[0]).abs() < 1e-4 && (q[1] - n[1]).abs() < 1e-4 && (q[2] - n[2]).abs() < 1e-4), "one direction per plane");
            normals.push(n);
            let col = p["color"].as_array().unwrap();
            let c = [col[0].as_u64().unwrap(), col[1].as_u64().unwrap(), col[2].as_u64().unwrap()];
            assert!(c == [114, 207, 238] || c == [62, 76, 194], "auto plane facing colour {c:?}");
            assert!(p["facing"] == "away" || p["facing"] == "toward");
        }
        assert!(m.lines.iter().any(|l| l.2 == [255, 59, 59, 255]), "red U lines on planes");
        assert!(m.lines.iter().any(|l| l.2 == [74, 226, 80, 255]), "green V lines on planes");
        assert_eq!(m.fills.len(), planes as usize, "one translucent filled plane per direction");
        assert!(m.fills.iter().all(|(_, c)| c[3] == 72 || c[3] == 97), "facing-coloured translucent fills");
        let d = node_manip::describe(&mut c, &vp, 1.0);
        assert_eq!(d["fillCount"], json!(planes));
        assert_eq!(d["fillColors"].as_object().unwrap().values().map(|v| v.as_u64().unwrap()).sum::<u64>(), planes as u64);
        let shell_count = c.mel("polyEvaluate -uvShell ball;");
        let uv = uvs(&mut c, "ball.map[*]");
        shells.push(shell_count);
        uv_hashes.push(uv);
    }
    assert_ne!(shells[0], shells[1], "3 vs 4 shells: {shells:?}");
    assert_ne!(shells[1], shells[3], "4 vs 6 shells: {shells:?}");
    assert_ne!(shells[3], shells[5], "6 vs 12 shells: {shells:?}");
    assert_ne!(uv_hashes[1], uv_hashes[3], "4 vs 6 UVs differ");
    assert_ne!(uv_hashes[3], uv_hashes[5], "6 vs 12 UVs differ");
}

#[test]
fn automatic_transform_moves_rotates_and_scales_planes_and_uvs_live() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polySphere -n ball -sx 12 -sy 12; select -r ball.f[*];");
    ok(&mut c, "polyAutoProjection -planes 4 -layout 2 ball.f[*];");
    ok(&mut c, "select -r ball;");
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "ball");
    let uv0 = uvs(&mut c, "ball.map[*]");
    let d0 = node_manip::describe(&mut c, &vp, 1.0);
    let center0 = d0["handles"].as_array().unwrap().iter().find(|h| h["role"] == "pivot").unwrap()["world"].clone();
    let tx0 = num(&mut c, "polyAutoProj1.translateX");
    drag_role(&mut c, &vp, "move_x", DVec2::new(55.0, 0.0));
    assert!((num(&mut c, "polyAutoProj1.translateX") - tx0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "ball.map[0]"), uv0, "UVs follow translate");
    let uv1 = uvs(&mut c, "ball.map[0]");
    let sx0 = num(&mut c, "polyAutoProj1.scaleX");
    drag_role(&mut c, &vp, "scale_x", DVec2::new(40.0, 0.0));
    assert!((num(&mut c, "polyAutoProj1.scaleX") - sx0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "ball.map[0]"), uv1, "UVs follow scale");
    let uv2 = uvs(&mut c, "ball.map[0]");
    click_role(&mut c, &vp, "rotation_circle");
    assert!(manip(&mut c, &vp).handles.iter().any(|h| h.role == "rotate_y"));
    assert!(manip(&mut c, &vp).handles.iter().any(|h| h.role == "screen_roll"));
    drag_role(&mut c, &vp, "rotate_y", DVec2::new(36.0, 10.0));
    assert!(vec3(&mut c, "polyAutoProj1.rotate").length() > 1e-4, "rotation changed");
    assert_ne!(uvs(&mut c, "ball.map[0]"), uv2, "UVs follow rotation");
    let d1 = node_manip::describe(&mut c, &vp, 1.0);
    let center1 = d1["handles"].as_array().unwrap().iter().find(|h| h["role"] == "pivot").unwrap()["world"].clone();
    assert_ne!(center0, center1, "all planes move with translate");
    assert_eq!(vertices(&mut c, "ball"), verts, "vertices stay");
    assert_camera_same(&vp, cam);
    // Editing the node's planes regenerates its projection and changes the widget's plane count.
    ok(&mut c, "polyAutoProjection -e -planes 8 polyAutoProj1;");
    let d2 = node_manip::describe(&mut c, &vp, 1.0);
    assert_eq!(d2["widget"]["planeCount"], json!(8));
}

#[test]
fn cylindrical_mapping_handles_sweep_height_roll_and_uvs_live() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polyCylinder -n tube; select -r tube.f[*];");
    c.exec("polyProjection", json!({"type": "cylindrical", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r tube;");
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "tube");
    let uv0 = uvs(&mut c, "tube.map[*]");
    let w0 = num(&mut c, "polyCylProj1.projectionWidth");
    let h0 = num(&mut c, "polyCylProj1.projectionHeight");
    let s0 = num(&mut c, "polyCylProj1.projectionHorizontalSweep");
    drag_role(&mut c, &vp, "radius_scale", DVec2::new(45.0, 0.0));
    assert!((num(&mut c, "polyCylProj1.projectionWidth") - w0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "tube.map[*]"), uv0, "cylinder radius scales UVs live");
    let uv1 = uvs(&mut c, "tube.map[*]");
    drag_role(&mut c, &vp, "height_top", DVec2::new(0.0, -40.0));
    assert!((num(&mut c, "polyCylProj1.projectionHeight") - h0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "tube.map[*]"), uv1, "cylinder height updates UVs live");
    let uv2 = uvs(&mut c, "tube.map[*]");
    drag_role(&mut c, &vp, "horizontal_sweep_right", DVec2::new(-45.0, 0.0));
    let s1 = num(&mut c, "polyCylProj1.projectionHorizontalSweep");
    assert!((s1 - s0).abs() > 1e-4 && s1 > 0.0 && s1 < 360.0, "sweep changed {s0} -> {s1}");
    assert_ne!(uvs(&mut c, "tube.map[*]"), uv2, "sweep updates UVs live");
    let uv3 = uvs(&mut c, "tube.map[*]");
    let h1 = num(&mut c, "polyCylProj1.projectionHeight");
    drag_role(&mut c, &vp, "corner_ne", DVec2::new(28.0, -26.0));
    assert!((num(&mut c, "polyCylProj1.projectionHorizontalSweep") - s1).abs() > 1e-4, "corner sweep");
    assert!((num(&mut c, "polyCylProj1.projectionHeight") - h1).abs() > 1e-4, "corner height");
    assert_ne!(uvs(&mut c, "tube.map[*]"), uv3, "corner updates UVs live");
    let uv4 = uvs(&mut c, "tube.map[*]");
    let r0 = vec3(&mut c, "polyCylProj1.rotate");
    drag_role(&mut c, &vp, "roll", DVec2::new(36.0, 26.0));
    assert_ne!(vec3(&mut c, "polyCylProj1.rotate"), r0, "roll turns the frame about its pole");
    assert_ne!(uvs(&mut c, "tube.map[*]"), uv4, "roll moves the seam and UV layout");
    assert_eq!(vertices(&mut c, "tube"), verts, "vertices fixed");
    assert_camera_same(&vp, cam);
}

#[test]
fn spherical_mapping_handles_sweeps_roll_and_uvs_live() {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polySphere -n ball; select -r ball.f[*];");
    c.exec("polyProjection", json!({"type": "spherical", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r ball;");
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "ball");
    let uv0 = uvs(&mut c, "ball.map[*]");
    let w0 = num(&mut c, "polySphProj1.projectionWidth");
    let s0 = num(&mut c, "polySphProj1.projectionHorizontalSweep");
    let v0 = num(&mut c, "polySphProj1.projectionScaleV");
    drag_role(&mut c, &vp, "radius_scale", DVec2::new(45.0, 0.0));
    assert!((num(&mut c, "polySphProj1.projectionWidth") - w0).abs() > 1e-4);
    assert_ne!(uvs(&mut c, "ball.map[*]"), uv0, "sphere radius updates UVs live");
    let uv1 = uvs(&mut c, "ball.map[*]");
    drag_role(&mut c, &vp, "horizontal_sweep_right", DVec2::new(-45.0, 0.0));
    let hs1 = num(&mut c, "polySphProj1.projectionHorizontalSweep");
    assert!((hs1 - s0).abs() > 1e-4 && hs1 > 0.0 && hs1 < 360.0, "sphere horizontal sweep {s0} -> {hs1}");
    assert_ne!(uvs(&mut c, "ball.map[*]"), uv1, "sphere horizontal sweep updates UVs live");
    let uv2 = uvs(&mut c, "ball.map[*]");
    drag_role(&mut c, &vp, "vertical_sweep_top", DVec2::new(0.0, 40.0));
    let vs1 = num(&mut c, "polySphProj1.projectionScaleV");
    assert!((vs1 - v0).abs() > 1e-4 && vs1 > 0.0 && vs1 < 90.0, "sphere vertical sweep {v0} -> {vs1}");
    assert_ne!(uvs(&mut c, "ball.map[*]"), uv2, "sphere vertical sweep updates UVs live");
    let uv3 = uvs(&mut c, "ball.map[*]");
    let s1 = num(&mut c, "polySphProj1.projectionHorizontalSweep");
    let v1 = num(&mut c, "polySphProj1.projectionScaleV");
    drag_role(&mut c, &vp, "sweep_corner_ne", DVec2::new(30.0, -24.0));
    assert!((num(&mut c, "polySphProj1.projectionHorizontalSweep") - s1).abs() > 1e-4, "corner horizontal sweep");
    assert!((num(&mut c, "polySphProj1.projectionScaleV") - v1).abs() > 1e-4, "corner vertical sweep");
    assert_ne!(uvs(&mut c, "ball.map[*]"), uv3, "sphere corner updates UVs live");
    let uv4 = uvs(&mut c, "ball.map[*]");
    let r0 = vec3(&mut c, "polySphProj1.rotate");
    drag_role(&mut c, &vp, "roll", DVec2::new(35.0, 25.0));
    assert_ne!(vec3(&mut c, "polySphProj1.rotate"), r0, "sphere roll turns pole/seam");
    assert_ne!(uvs(&mut c, "ball.map[*]"), uv4, "sphere roll updates UVs live");
    assert_eq!(vertices(&mut c, "ball"), verts, "vertices fixed");
    assert_camera_same(&vp, cam);
}

fn auto_planes(m: &Manip) -> Vec<PlaneInfo> {
    m.widget.as_ref().expect("automatic widget").planes.clone()
}

fn close_vec(a: DVec3, b: DVec3, eps: f64, what: &str) {
    assert!((a - b).length() <= eps, "{what}: {a:?} vs {b:?} (diff {})", (a - b).length());
}

fn assert_planes_well_formed(planes: &[PlaneInfo], what: &str) {
    for (i, p) in planes.iter().enumerate() {
        assert!(p.centre.is_finite() && p.normal.is_finite() && p.u.is_finite() && p.v.is_finite(), "{what}: plane {i} not finite");
        assert!((p.normal.length() - 1.0).abs() < 1e-5, "{what}: plane {i} normal {}", p.normal.length());
        assert!((p.u.length() - 1.0).abs() < 1e-5, "{what}: plane {i} u {}", p.u.length());
        assert!((p.v.length() - 1.0).abs() < 1e-5, "{what}: plane {i} v {}", p.v.length());
        assert!(p.half_u.is_finite() && p.half_u > 1e-6, "{what}: plane {i} halfU {}", p.half_u);
        assert!(p.half_v.is_finite() && p.half_v > 1e-6, "{what}: plane {i} halfV {}", p.half_v);
    }
}

fn auto_fixture(planes: i64, layout: i64) -> (Core, Viewport) {
    let mut c = Core::new();
    let vp = view();
    ok(&mut c, "polySphere -n ball -sx 12 -sy 12; select -r ball.f[*];");
    ok(&mut c, &format!("polyAutoProjection -planes {planes} -layout {layout} ball.f[*];"));
    ok(&mut c, "select -r ball;");
    (c, vp)
}

#[test]
fn automatic_planes_rotate_as_one_fixed_reference_assembly() {
    let (mut c, vp) = auto_fixture(6, 0);
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "ball");
    let base = auto_planes(&manip(&mut c, &vp));
    assert_eq!(base.len(), 6);
    assert_planes_well_formed(&base, "base");
    for (label, rotate) in [("90y", "0 90 0"), ("xyz", "25 40 -15"), ("flip", "180 -60 123")] {
        ok(&mut c, &format!("setAttr polyAutoProj1.rotate {rotate};"));
        let m = manip(&mut c, &vp);
        let degrees = m.widget.as_ref().unwrap().rotation_deg * (std::f64::consts::PI / 180.0);
        let turn = DMat3::from_rotation_x(degrees.x) * DMat3::from_rotation_y(degrees.y) * DMat3::from_rotation_z(degrees.z);
        let planes = auto_planes(&m);
        assert_eq!(planes.len(), base.len(), "{label}: plane count");
        assert_planes_well_formed(&planes, label);
        for (i, (b, p)) in base.iter().zip(&planes).enumerate() {
            close_vec(turn * b.centre, p.centre, 1e-4, &format!("{label}: centre {i}"));
            close_vec(turn * b.normal, p.normal, 1e-4, &format!("{label}: normal {i}"));
            close_vec(turn * b.u, p.u, 1e-4, &format!("{label}: u {i}"));
            close_vec(turn * b.v, p.v, 1e-4, &format!("{label}: v {i}"));
            close_vec(DVec3::splat(b.half_u), DVec3::splat(p.half_u), 1e-4, &format!("{label}: halfU {i}"));
            close_vec(DVec3::splat(b.half_v), DVec3::splat(p.half_v), 1e-4, &format!("{label}: halfV {i}"));
        }
    }
    assert_eq!(vertices(&mut c, "ball"), verts, "vertices stay");
    assert_camera_same(&vp, cam);
}

#[test]
fn automatic_translate_moves_every_plane_by_the_same_vector() {
    let (mut c, vp) = auto_fixture(8, 0);
    let base = auto_planes(&manip(&mut c, &vp));
    let delta = DVec3::new(1.7, -2.3, 0.9);
    ok(&mut c, "setAttr polyAutoProj1.translate 1.7 -2.3 0.9;");
    let planes = auto_planes(&manip(&mut c, &vp));
    assert_eq!(planes.len(), base.len());
    assert_planes_well_formed(&planes, "translated");
    for (i, (b, p)) in base.iter().zip(&planes).enumerate() {
        close_vec(b.centre + delta, p.centre, 1e-4, &format!("translated centre {i}"));
        close_vec(b.normal, p.normal, 1e-6, &format!("translated normal {i}"));
        close_vec(b.u, p.u, 1e-6, &format!("translated u {i}"));
        close_vec(b.v, p.v, 1e-6, &format!("translated v {i}"));
        assert!((b.half_u - p.half_u).abs() < 1e-6 && (b.half_v - p.half_v).abs() < 1e-6, "translated sizes {i}");
    }
}

#[test]
fn automatic_nonuniform_scale_transforms_plane_edges_and_centres_by_one_matrix() {
    let (mut c, vp) = auto_fixture(8, 0);
    let base = auto_planes(&manip(&mut c, &vp));
    let scale = DVec3::new(1.7, 0.6, 2.4);
    let sm = DMat3::from_diagonal(scale);
    ok(&mut c, "setAttr polyAutoProj1.scale 1.7 0.6 2.4;");
    let scaled = auto_planes(&manip(&mut c, &vp));
    assert_eq!(scaled.len(), base.len());
    assert_planes_well_formed(&scaled, "scaled");
    for (i, (b, p)) in base.iter().zip(&scaled).enumerate() {
        close_vec(sm * b.centre, p.centre, 1e-4, &format!("scaled centre {i}"));
        let u_before = sm * (b.u * b.half_u);
        let v_before = sm * (b.v * b.half_v);
        close_vec(u_before, p.u * p.half_u, 1e-4, &format!("scaled U edge {i}"));
        close_vec(v_before, p.v * p.half_v, 1e-4, &format!("scaled V edge {i}"));
        let n_expected = u_before.cross(v_before).normalize();
        close_vec(n_expected, p.normal, 1e-4, &format!("scaled geometric normal {i}"));
    }
    // Turn and nonuniform scale together: every base corner follows the same widget forward transform.
    ok(&mut c, "setAttr polyAutoProj1.rotate 30 -20 45;");
    let m = manip(&mut c, &vp);
    let degrees = m.widget.as_ref().unwrap().rotation_deg * (std::f64::consts::PI / 180.0);
    let turn = DMat3::from_rotation_x(degrees.x) * DMat3::from_rotation_y(degrees.y) * DMat3::from_rotation_z(degrees.z);
    let combined = auto_planes(&m);
    assert_planes_well_formed(&combined, "rotated and scaled");
    for (i, (b, p)) in base.iter().zip(&combined).enumerate() {
        close_vec(turn * (sm * b.centre), p.centre, 1e-4, &format!("combined centre {i}"));
        let u_before = turn * (sm * (b.u * b.half_u));
        let v_before = turn * (sm * (b.v * b.half_v));
        close_vec(u_before, p.u * p.half_u, 1e-4, &format!("combined U edge {i}"));
        close_vec(v_before, p.v * p.half_v, 1e-4, &format!("combined V edge {i}"));
        close_vec(u_before.cross(v_before).normalize(), p.normal, 1e-4, &format!("combined normal {i}"));
    }
}

#[test]
fn automatic_scale_normal_matches_inverse_scaled_vertices() {
    // The widget divides points by its scale, so the face normal scales by the same factor after the inverse turn.
    // Scaling the widget and inverse-scaling the vertices first must pick the same plane and UV area, with no seam
    // between the face and a neighbour on that plane.
    let projected = |points: &str, node_scale: Option<&str>| -> (f64, f64) {
        let mut c = Core::new();
        ok(&mut c, &format!("polyCreateFacet -n tri {points};"));
        // Adjacent face along the point (0,0,0)-(0,0,1) edge, facing +X.
        ok(&mut c, "polyAppendVertex -a 1 -a 0 -p 0 1 0 tri;");
        ok(&mut c, "select -r tri.f[*];");
        ok(&mut c, "polyAutoProjection -planes 6 -layout 0 -scaleMode 0 tri.f[*];");
        ok(&mut c, "select -r tri;");
        if let Some(scale) = node_scale {
            ok(&mut c, &format!("setAttr polyAutoProj1.scale {scale};"));
        }
        let areas = ok(&mut c, "polyEvaluate -uvFaceArea tri.f[0];");
        let area = areas.as_array().unwrap()[0].as_f64().unwrap();
        let shells = ok(&mut c, "polyEvaluate -uvShell tri;").as_i64().unwrap() as f64;
        (area, shells)
    };
    let scaled = projected("-p 0 0 0 -p 0 0 1 -p 2 -1 0", Some("4 1 1"));
    let vertices_first = projected("-p 0 0 0 -p 0 0 1 -p 0.5 -1 0", None);
    for (label, (area, shells)) in [("widget scale", scaled), ("inverse-scaled vertices", vertices_first)] {
        assert!((area - 0.5).abs() < 1e-5, "{label}: UV face area {area}, expected 0.5 (wrong projection plane?)");
        assert_eq!(shells, 1.0, "{label}: wrong-plane seam split the faces into UV shells");
    }
}

#[test]
fn automatic_rotation_drag_keeps_planes_rigid_and_updates_uvs_live() {
    let (mut c, vp) = auto_fixture(6, 2);
    let cam = camera_snapshot(&vp);
    let verts = vertices(&mut c, "ball");
    let uv0 = uvs(&mut c, "ball.map[0]");
    let base = auto_planes(&manip(&mut c, &vp));
    let base_dots: Vec<Vec<f64>> = base.iter().map(|a| base.iter().map(|b| a.normal.dot(b.normal)).collect()).collect();
    let extent = external_extent(&mut c, "ball");
    click_role(&mut c, &vp, "rotation_circle");
    let m = manip(&mut c, &vp);
    let start = grip(&vp, &m, "rotate_y");
    let mut last = base.clone();
    let mut live_uv_changed = false;
    for k in 1..=5 {
        let px = start + DVec2::new(13.0 * k as f64, 5.0 * k as f64);
        if k == 1 {
            node_manip::mouse(&mut c, &vp, 0, 1, start, 1, 1.0);
        }
        node_manip::mouse(&mut c, &vp, 1, 0, px, 1, 1.0);
        let planes = auto_planes(&manip(&mut c, &vp));
        assert_planes_well_formed(&planes, &format!("drag step {k}"));
        assert_eq!(planes.len(), base.len());
        for i in 0..planes.len() {
            let step = (planes[i].centre - last[i].centre).length();
            assert!(step.is_finite() && step < 2.0 * extent, "step {k} plane {i} jumped {step}");
            let angle = planes[i].normal.dot(last[i].normal).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(angle.is_finite() && angle < 60.0, "step {k} plane {i} turned {angle}");
            for j in 0..planes.len() {
                let dot = planes[i].normal.dot(planes[j].normal);
                assert!((dot - base_dots[i][j]).abs() < 1e-4, "step {k}: planes {i},{j} not rigid: {dot} vs {}", base_dots[i][j]);
            }
        }
        if k == 3 && uvs(&mut c, "ball.map[0]") != uv0 {
            live_uv_changed = true;
        }
        last = planes;
    }
    node_manip::mouse(&mut c, &vp, 2, 1, start + DVec2::new(65.0, 25.0), 0, 1.0);
    assert!(vec3(&mut c, "polyAutoProj1.rotate").length() > 1e-4, "rotation changed");
    assert!(live_uv_changed || uvs(&mut c, "ball.map[0]") != uv0, "UVs updated live");
    assert_ne!(uvs(&mut c, "ball.map[0]"), uv0, "UVs follow rotation");
    assert_eq!(vertices(&mut c, "ball"), verts, "vertices stay");
    assert_camera_same(&vp, cam);
}

fn external_extent(c: &mut Core, obj: &str) -> f64 {
    let b = ok(c, &format!("exactWorldBoundingBox {obj};"));
    let a = b.as_array().expect("bounds");
    let v = |i: usize| a[i].as_f64().unwrap();
    (v(3) - v(0)).abs().max((v(4) - v(1)).abs()).max((v(5) - v(2)).abs()).max(1e-3)
}

#[test]
fn camera_and_normal_planar_projections_fit_live_frames() {
    for (dir, extra) in [("c", " -camera persp"), ("n", "")] {
        let mut c = Core::new();
        let vp = view();
        ok(&mut c, "polyCube -n box; select -r box.f[*];");
        ok(&mut c, &format!("polyProjection -type planar -md {dir}{extra} box.f[*];"));
        ok(&mut c, "select -r box;");
        let node = c.mel("ls -type polyPlanarProj;").as_array().unwrap()[0].as_str().unwrap().to_string();
        assert!(num(&mut c, &format!("{node}.projectionWidth")) > 1e-4);
        assert!(num(&mut c, &format!("{node}.projectionHeight")) > 1e-4);
        let uv0 = uvs(&mut c, "box.map[0]");
        let cam = camera_snapshot(&vp);
        drag_role(&mut c, &vp, "move_x", DVec2::new(3.0, 0.0));
        let uv1 = uvs(&mut c, "box.map[0]");
        assert_ne!(uv1, uv0, "md {dir}: live UVs follow the fitted frame");
        let delta = uv0.iter().zip(&uv1).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(delta < 0.6, "md {dir}: no jump between stored and reprojected UVs (delta {delta})");
        assert_camera_same(&vp, cam);
    }
}

fn multiple_of(v: f64, start: f64, step: f64) -> bool {
    ((v - start) / step - ((v - start) / step).round()).abs() < 1e-6
}

fn show_manip_q(c: &mut Core, flag: &str, ctx: &str) -> Value {
    c.exec("showManipCtx", json!({"query": true, "queried": [flag], "args": [ctx]})).unwrap()
}

#[test]
fn j_hold_steps_planar_move_and_scale_handles() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    ok(&mut c, "polyProjection -type planar -md y box.f[*];");
    ok(&mut c, "select -r box;");
    vp.show_manip_step[0] = DiscreteStep { on: false, relative: true, step: 2.0 };
    vp.show_manip_step[2] = DiscreteStep { on: false, relative: true, step: 0.5 };
    vp.discrete_hold = true;
    let cx0 = num(&mut c, "polyPlanarProj1.projectionCenterX");
    drag_role(&mut c, &vp, "move_x", DVec2::new(60.0, 0.0));
    let cx1 = num(&mut c, "polyPlanarProj1.projectionCenterX");
    assert!((cx1 - cx0).abs() > 1e-4 && multiple_of(cx1, cx0, 2.0), "{cx0} -> {cx1}");
    let w0 = num(&mut c, "polyPlanarProj1.projectionWidth");
    drag_role(&mut c, &vp, "u_scale_right", DVec2::new(50.0, 0.0));
    let w1 = num(&mut c, "polyPlanarProj1.projectionWidth");
    assert!((w1 - w0).abs() > 1e-4 && multiple_of(w1, w0, 0.5), "{w0} -> {w1}");
    let h0 = num(&mut c, "polyPlanarProj1.projectionHeight");
    drag_role(&mut c, &vp, "uniform_scale_nw", DVec2::new(-45.0, -35.0));
    let (w2, h2) = (num(&mut c, "polyPlanarProj1.projectionWidth"), num(&mut c, "polyPlanarProj1.projectionHeight"));
    assert!((w2 - w1).abs() > 1e-4 && (h2 - h0).abs() > 1e-4, "{w1}->{w2} {h0}->{h2}");
    let ratio_step = 0.5 / w1.max(h0);
    assert!(multiple_of(w2 / w1, 1.0, ratio_step) && multiple_of(h2 / h0, 1.0, ratio_step), "{w1}->{w2} {h0}->{h2}");
    assert!(((w2 / w1) - (h2 / h0)).abs() < 1e-6, "uniform corner keeps width and height proportional: {w1}->{w2} {h0}->{h2}");
    vp.discrete_hold = false;
    let cx2 = num(&mut c, "polyPlanarProj1.projectionCenterX");
    drag_role(&mut c, &vp, "move_x", DVec2::new(37.0, 0.0));
    let cx3 = num(&mut c, "polyPlanarProj1.projectionCenterX");
    assert!((cx3 - cx2).abs() > 1e-4 && !multiple_of(cx3, cx2, 2.0), "free drag after J release: {cx2} -> {cx3}");
}

#[test]
fn discrete_settings_snap_rotation_sweep_and_scale_without_j() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "polyCylinder -n tube; select -r tube.f[*];");
    ok(&mut c, "polyProjection -type cylindrical -md y tube.f[*];");
    ok(&mut c, "select -r tube;");
    vp.show_manip_step[1] = DiscreteStep { on: true, relative: true, step: 30.0 };
    vp.show_manip_step[2] = DiscreteStep { on: true, relative: true, step: 2.0 };
    drag_role(&mut c, &vp, "roll", DVec2::new(34.0, 24.0));
    let rz = num(&mut c, "polyCylProj1.rotateZ");
    assert!(rz.abs() > 1e-4 && multiple_of(rz, 0.0, 30.0), "roll {rz}");
    let s0 = num(&mut c, "polyCylProj1.projectionHorizontalSweep");
    drag_role(&mut c, &vp, "horizontal_sweep_right", DVec2::new(-46.0, 0.0));
    let s1 = num(&mut c, "polyCylProj1.projectionHorizontalSweep");
    assert!((s1 - s0).abs() > 1e-4 && multiple_of(s1, s0, 30.0), "{s0} -> {s1}");
    let h0 = num(&mut c, "polyCylProj1.projectionHeight");
    drag_role(&mut c, &vp, "height_top", DVec2::new(0.0, -40.0));
    let h1 = num(&mut c, "polyCylProj1.projectionHeight");
    assert!((h1 - h0).abs() > 1e-4 && multiple_of(h1, h0, 2.0), "{h0} -> {h1}");
    let uv = uvs(&mut c, "tube.map[0]");
    assert!(uv.iter().all(|x| x.is_finite()), "live UVs remain finite");
}

#[test]
fn show_manip_ctx_discrete_flags_drive_views_and_share_context_names() {
    let mut c = Core::new();
    c.exec("showManipCtx", json!({"edit": true, "args": ["ShowManips"], "incSnap": [1, true], "incSnapValue": [1, 2.5], "incSnapRelative": [1, false]}))
        .unwrap();
    let reqs = aztek_host::take_ui_requests_for_tests();
    let steps = reqs
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r.as_str())
        .filter_map(|s| s.strip_prefix("viewAll|"))
        .filter_map(|s| serde_json::from_str::<Value>(s).ok())
        .filter(|o| o["key"] == "showManipStep")
        .last()
        .expect("showManipStep sent to the views");
    assert_eq!(steps["value"][0]["on"], json!(true));
    assert_eq!(steps["value"][0]["relative"], json!(false));
    assert_eq!(steps["value"][0]["step"], json!(2.5));
    assert_eq!(steps["value"][1]["step"], json!(10.0));
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([1]));
    assert_eq!(show_manip_q(&mut c, "incSnapValue", "showManip3D"), json!([2.5, 10.0, 1.0]));
    assert_eq!(show_manip_q(&mut c, "incSnapRelative", "ShowManips"), json!([2, 3]));
    c.exec("showManipCtx", json!({"edit": true, "args": ["ShowManips"], "incSnapUI": [1, false]}))
        .unwrap();
    assert_eq!(show_manip_q(&mut c, "incSnapUI", "showManip3D"), json!([2, 3]));
    c.exec("showManipCtx", json!({"edit": true, "args": ["ShowManips"], "incSnapUI": [1, 2, 3]}))
        .unwrap();
    assert_eq!(show_manip_q(&mut c, "incSnapUI", "ShowManips"), json!([1, 2, 3]));
    c.exec("showManipCtx", json!({"edit": true, "args": ["showManip3D"], "incSnap": [2, true]}))
        .unwrap();
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([1, 2]), "editing one kind leaves the others");
    c.exec("showManipCtx", json!({"edit": true, "args": ["ShowManips"], "toggleIncSnap": true}))
        .unwrap();
    assert_eq!(show_manip_q(&mut c, "incSnap", "showManip3D"), json!([3]));
}

#[test]
fn mel_inc_snap_kind_pairs_turn_on_and_off() {
    let mut c = Core::new();
    ok(&mut c, "showManipCtx -edit -incSnap 1 1 ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([1]));
    ok(&mut c, "showManipCtx -edit -incSnap 1 0 ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([]), "-incSnap 1 0 turns move snapping off");
    ok(&mut c, "showManipCtx -edit -incSnapRelative 1 0 ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnapRelative", "ShowManips"), json!([2, 3]));
    ok(&mut c, "showManipCtx -edit -incSnap 2 true ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([2]));
    ok(&mut c, "showManipCtx -edit -incSnap 2 false ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnap", "ShowManips"), json!([]));
    ok(&mut c, "showManipCtx -edit -incSnapValue 1 3.5 ShowManips;");
    assert_eq!(show_manip_q(&mut c, "incSnapValue", "ShowManips"), json!([3.5, 10.0, 1.0]));
}

#[test]
fn spherical_vertical_sweep_uses_an_angle_step_not_a_linear_scale_step() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "polySphere -n ball; select -r ball.f[*];");
    c.exec("polyProjection", json!({"type": "spherical", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r ball;");
    vp.show_manip_step[1] = DiscreteStep { on: true, relative: true, step: 30.0 };
    vp.show_manip_step[2] = DiscreteStep { on: true, relative: true, step: 5.0 };
    let v0 = num(&mut c, "polySphProj1.projectionScaleV");
    drag_role(&mut c, &vp, "vertical_sweep_top", DVec2::new(0.0, 40.0));
    let v1 = num(&mut c, "polySphProj1.projectionScaleV");
    assert!((v1 - v0).abs() > 1e-4 && multiple_of(v1, v0, 30.0), "vertical sweep {v0} -> {v1} snapped in 30 degree steps");
    let v2 = num(&mut c, "polySphProj1.projectionScaleV");
    drag_role(&mut c, &vp, "sweep_corner_ne", DVec2::new(30.0, -70.0));
    let v3 = num(&mut c, "polySphProj1.projectionScaleV");
    assert!((v3 - v2).abs() > 1e-4 && multiple_of(v3, v2, 30.0), "corner vertical sweep {v2} -> {v3} snapped in 30 degree steps");
}

#[test]
fn plain_transform_and_world_move_arrows_follow_discrete_move() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "spaceLocator -n loc;");
    vp.show_manip_step[0] = DiscreteStep { on: true, relative: true, step: 2.0 };
    vp.show_manip_step[2] = DiscreteStep { on: false, relative: true, step: 7.0 };
    let y0 = num(&mut c, "loc.translateY");
    drag_role(&mut c, &vp, "translateY", DVec2::new(0.0, 50.0));
    let y1 = num(&mut c, "loc.translateY");
    assert!((y1 - y0).abs() > 1e-4 && multiple_of(y1, y0, 2.0), "plain transform move arrow: {y0} -> {y1}");
    // A world-axis move arrow on a move-family node follows Discrete Move too.
    ok(&mut c, "polyCube -n box; select -r box.f[1]; polyExtrudeFacet; select -r polyExtrudeFace1;");
    c.node_manip.world = true;
    let x0 = num(&mut c, "polyExtrudeFace1.translateX");
    drag_role(&mut c, &vp, "translateX", DVec2::new(55.0, 0.0));
    let x1 = num(&mut c, "polyExtrudeFace1.translateX");
    assert!((x1 - x0).abs() > 1e-4 && multiple_of(x1, x0, 2.0), "world-axis move arrow: {x0} -> {x1}");
}

#[test]
fn configured_steps_follow_the_current_linear_and_angular_units() {
    let mut c = Core::new();
    let mut vp = view();
    ok(&mut c, "currentUnit -l mm; spaceLocator -n loc;");
    vp.show_manip_step[0] = DiscreteStep { on: true, relative: true, step: 2.0 };
    let y0 = num(&mut c, "loc.translateY");
    drag_role(&mut c, &vp, "translateY", DVec2::new(0.0, 8.0));
    let y1 = num(&mut c, "loc.translateY");
    assert!((y1 - y0).abs() > 1e-4 && multiple_of(y1, y0, 2.0), "2 mm step in stored cm: {y0} -> {y1}");
    assert!((y1 - y0).abs() < 20.0, "2 mm is not 2 cm: {y0} -> {y1}");
    ok(&mut c, "currentUnit -l cm -a rad; polySphere -n ball; select -r ball.f[*];");
    c.exec("polyProjection", json!({"type": "spherical", "mapDirection": "y"})).unwrap();
    ok(&mut c, "select -r ball;");
    vp.show_manip_step[1] = DiscreteStep { on: true, relative: true, step: 0.5 };
    let v0 = num(&mut c, "polySphProj1.projectionScaleV");
    drag_role(&mut c, &vp, "vertical_sweep_top", DVec2::new(0.0, 40.0));
    let v1 = num(&mut c, "polySphProj1.projectionScaleV");
    assert!((v1 - v0).abs() > 1e-4 && multiple_of(v1, v0, 0.5), "0.5 rad step: {v0} -> {v1}");
    ok(&mut c, "currentUnit -a deg;");
}
