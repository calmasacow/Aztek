//! Issue 2111: the NURBS surface marking menu's component modes and lower-list actions. headless checks.

use aztek_host::camera::CamKind;
use aztek_host::viewport::{gather, Viewport};
use aztek_host::Core;
use glam::{DVec2, DVec3};
use serde_json::{json, Value};

fn mel(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn surface_components_switch_and_pick_in_a_view() {
    let mut c = Core::new();
    mel(&mut c, "nurbsPlane -n surf -p 0 0 0 -ax 0 1 0 -w 4 -lr 1 -d 3 -u 1 -v 1; select -r surf;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 800.0, 800.0];
    vp.cam.coi = DVec3::new(0.0, 0.0, 0.0);
    vp.cam.yaw = 0.0;
    vp.cam.pitch = 89.9;
    vp.cam.distance = 12.0;
    let center = mel(&mut c, "pointOnSurface -u 0.5 -v 0.5 -p surf;");
    let center = DVec3::new(center[0].as_f64().unwrap(), center[1].as_f64().unwrap(), center[2].as_f64().unwrap());
    let items = gather(&mut c.s.graph);
    let at = |vp: &Viewport, p: DVec3| -> DVec2 { vp.screen().project(p).unwrap() };

    mel(&mut c, "selectType -allComponents false; selectType -isoparm true;");
    let picked = vp.pick(&c.s, &items, at(&vp, center));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.u["), "{picked:?}");

    mel(&mut c, "selectType -allComponents false; selectType -surfaceFace true;");
    let picked = vp.pick(&c.s, &items, at(&vp, center));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.sf["), "{picked:?}");

    mel(&mut c, "selectType -allComponents false; selectType -surfaceParameterPoint true;");
    let picked = vp.pick(&c.s, &items, at(&vp, center));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.uv["), "{picked:?}");
    mel(&mut c, &format!("select -r {};", picked[0]));
    assert_eq!(mel(&mut c, "ls -sl;"), json!([picked[0]]));

    mel(&mut c, "selectType -allComponents false; selectType -surfaceUV true;");
    let picked = vp.pick(&c.s, &items, at(&vp, center));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.uv["), "{picked:?}");

    // Control Vertex and Hull pick the surface's CVs, as selected component names.
    let cv = mel(&mut c, "xform -q -ws -t surf.cv[1][1];");
    let cv = DVec3::new(cv[0].as_f64().unwrap(), cv[1].as_f64().unwrap(), cv[2].as_f64().unwrap());
    mel(&mut c, "selectType -allComponents false; selectType -controlVertex true;");
    let picked = vp.pick(&c.s, &items, at(&vp, cv));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.cv["), "{picked:?}");
    mel(&mut c, "selectType -allComponents false; selectType -hull true;");
    let picked = vp.pick(&c.s, &items, at(&vp, cv));
    assert!(picked.len() == 4 && picked.iter().any(|s| s == "surf.cv[1][1]"), "{picked:?}");

    // Object Mode returns to object selection cleanly.
    mel(&mut c, "selectMode -object;");
    assert_eq!(mel(&mut c, "selectMode -q;"), json!("object"));
    assert_eq!(mel(&mut c, "selectType -q -hull;"), json!(false));
}

#[test]
fn select_similar_and_make_live_cover_the_menus_lower_list() {
    let mut c = Core::new();
    mel(&mut c, "nurbsPlane -n a; nurbsPlane -n b; polyCube -n box; select -r a;");
    assert_eq!(mel(&mut c, "selectSimilar;"), json!(["a", "b"]));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["a", "b"]));
    mel(&mut c, "select -r a box;");
    assert_eq!(mel(&mut c, "selectSimilar -allSelected 0;"), json!(["box"]));
    assert_eq!(mel(&mut c, "select -r a box; selectSimilar -allSelected 1;"), json!(["a", "b", "box"]));

    mel(&mut c, "select -r a; makeLive a;");
    let live = mel(&mut c, "makeLive -q;");
    assert!(live.as_array().unwrap().iter().any(|v| v.as_str().is_some_and(|s| s.starts_with("aShape"))), "{live}");
    mel(&mut c, "makeLive -none;");

    // Deselect All, Invert Selection and Select Hierarchy are the commands the lower-list items call.
    mel(&mut c, "select -r a; selectHierarchy; select -clear;");
    assert_eq!(mel(&mut c, "ls -sl;"), json!([]));
}

#[test]
fn select_similar_uses_every_selected_object_type() {
    let mut c = Core::new();
    mel(&mut c, "nurbsPlane -n p1; nurbsPlane -n p2; polyCube -n c1; polyCube -n c2; select -r c1 p1;");
    assert_eq!(mel(&mut c, "selectSimilar -allSelected 1;"), json!(["c1", "c2", "p1", "p2"]));
    mel(&mut c, "select -r c1 p2;");
    assert_eq!(mel(&mut c, "selectSimilar -allSelected 0;"), json!(["p1", "p2"]));
}

#[test]
fn surface_modes_report_the_same_flag_as_the_reference() {
    let mut c = Core::new();
    c.mel("nurbsPlane -n surf; select -r surf;");
    for flag in ["hull", "isoparm", "surfaceFace", "surfaceParameterPoint", "surfaceUV"] {
        let src = format!("selectType -allComponents false; selectType -{flag} true;");
        c.mel(&src);
        assert_eq!(c.mel(&format!("selectType -q -{flag};")), json!(true), "{flag}");
        assert_eq!(c.mel(&format!("selectType -q -controlVertex;")), json!(false), "{flag} keeps cv off");
    }
    c.mel("selectType -allComponents false; selectType -controlVertex true;");
    assert_eq!(c.mel("selectType -q -controlVertex;"), json!(true));
}

#[test]
fn surface_point_ids_keep_the_domain_and_picks_keep_the_mask() {
    let mut c = Core::new();
    mel(&mut c, "nurbsPlane -n surf -p 0 0 0 -ax 0 1 0 -w 4 -u 24 -v 2;");
    assert_eq!(mel(&mut c, "getAttr surf.maxValueU;"), json!(24.0));

    // Parameters beyond the old 14-bit thousandths range do not wrap or collide.
    mel(&mut c, "select -r surf; selectType -surfaceParameterPoint true;");
    let direct = (
        aztek_scene::nurbs_components::surface_point_id(0.0, 0.5),
        aztek_scene::nurbs_components::surface_point_id(16.384, 0.5),
    );
    assert_ne!(direct.0, direct.1, "absolute surface point ids stay apart across 16.384");
    mel(&mut c, "select -r surf.uv[17][0.5];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["surf.uv[17][0.5]"]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceParameterPoint;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));

    mel(&mut c, "select -r surf.uv[0][0.5];");
    let low = mel(&mut c, "ls -sl;");
    mel(&mut c, "select -r surf.uv[16.384][0.5];");
    let high = mel(&mut c, "ls -sl;");
    assert_ne!(low, high, "points 16.384 apart keep distinct ids: {low} {high}");
    assert_eq!(high, json!(["surf.uv[16.384][0.5]"]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceParameterPoint;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));

    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 800.0, 800.0];
    vp.cam.coi = DVec3::ZERO;
    vp.cam.yaw = 0.0;
    vp.cam.pitch = 89.9;
    vp.cam.distance = 12.0;
    let items = gather(&mut c.s.graph);
    let at = |vp: &Viewport, p: DVec3| -> DVec2 { vp.screen().project(p).unwrap() };
    let point = mel(&mut c, "pointOnSurface -u 0.5 -v 0.5 -p surf;");
    let point = DVec3::new(point[0].as_f64().unwrap(), point[1].as_f64().unwrap(), point[2].as_f64().unwrap());
    let picked = vp.pick(&c.s, &items, at(&vp, point));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.uv["), "{picked:?}");
    mel(&mut c, &format!("select -r {};", picked[0]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceParameterPoint;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));
    mel(&mut c, "select -clear;");
    assert_eq!(mel(&mut c, "selectType -q -surfaceParameterPoint;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));
    mel(&mut c, "select -r surf;");

    // Surface UV keeps its mode through a pick and a second pick.
    mel(&mut c, "selectType -surfaceUV true;");
    mel(&mut c, "select -r surf.uv[17][0.5];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["surf.uv[17][0.5]"]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceUV;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));
    let picked = vp.pick(&c.s, &items, at(&vp, point));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.uv["), "{picked:?}");
    mel(&mut c, &format!("select -r {};", picked[0]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceUV;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));

    // Surface Patch keeps its mode through a pick and a second pick.
    mel(&mut c, "selectType -surfaceFace true;");
    mel(&mut c, "select -r surf.sf[0][0];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["surf.sf[0][0]"]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceFace;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));
    let picked = vp.pick(&c.s, &items, at(&vp, point));
    assert!(picked.len() == 1 && picked[0].starts_with("surf.sf["), "{picked:?}");
    mel(&mut c, &format!("select -r {};", picked[0]));
    assert_eq!(mel(&mut c, "selectType -q -surfaceFace;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));

    // Curve edit-point mode still survives selecting an edit point.
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select -r crv; selectType -editPoint true; select -r crv.ep[1];");
    assert_eq!(mel(&mut c, "selectType -q -editPoint;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -controlVertex;"), json!(false));
}

#[test]
fn hull_segments_pick_their_cv_rows_and_columns() {
    let mut c = Core::new();
    mel(&mut c, "nurbsPlane -n surf -p 0 0 0 -ax 0 1 0 -w 4 -lr 1 -d 3 -u 1 -v 1; select -r surf;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 800.0, 800.0];
    vp.cam.coi = DVec3::ZERO;
    vp.cam.yaw = 0.0;
    vp.cam.pitch = 89.9;
    vp.cam.distance = 12.0;
    let items = gather(&mut c.s.graph);
    let at = |vp: &Viewport, p: DVec3| -> DVec2 { vp.screen().project(p).unwrap() };
    let cv = |c: &mut Core, u: usize, v: usize| -> DVec3 {
        let p = mel(c, &format!("xform -q -ws -t surf.cv[{u}][{v}];"));
        DVec3::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap())
    };
    let (u11, u21, u12) = (cv(&mut c, 1, 1), cv(&mut c, 2, 1), cv(&mut c, 1, 2));
    let mid_u = (u11 + u21) * 0.5;
    let mid_v = (u11 + u12) * 0.5;

    mel(&mut c, "selectType -allComponents false; selectType -hull true;");
    let row = vp.pick(&c.s, &items, at(&vp, mid_u));
    let expected_u = vec![
        "surf.cv[0][1]".to_string(),
        "surf.cv[1][1]".to_string(),
        "surf.cv[2][1]".to_string(),
        "surf.cv[3][1]".to_string(),
    ];
    assert_eq!(row, expected_u, "U hull midpoint picks its fixed-V row");

    let column = vp.pick(&c.s, &items, at(&vp, mid_v));
    let expected_v = vec![
        "surf.cv[1][0]".to_string(),
        "surf.cv[1][1]".to_string(),
        "surf.cv[1][2]".to_string(),
        "surf.cv[1][3]".to_string(),
    ];
    assert_eq!(column, expected_v, "V hull midpoint picks its fixed-U column");

    // Control Vertex still picks the nearest single CV at an endpoint.
    let picked = vp.pick(&c.s, &items, at(&vp, u11));
    assert!(picked.len() == 4 && picked.iter().any(|s| s == "surf.cv[1][1]"), "hull endpoint still picks its hull: {picked:?}");
    let (a, b) = (at(&vp, u11), at(&vp, u21));
    let dir = (b - a).normalize();
    let off = at(&vp, (u11 + u21) * 0.5) + DVec2::new(-dir.y, dir.x) * 15.0;
    assert!(vp.pick(&c.s, &items, off).is_empty(), "a point 15 px off the hull misses");
    mel(&mut c, "selectType -controlVertex true;");
    let picked = vp.pick(&c.s, &items, at(&vp, u11));
    assert_eq!(picked, vec!["surf.cv[1][1]".to_string()], "Control Vertex picks one CV");
}

#[test]
fn periodic_hull_edge_picks_the_wrapped_column() {
    let mut c = Core::new();
    mel(&mut c, "sphere -n ball -r 1 -d 3 -s 8 -nsp 4 -ssw 0 -esw 360 -ut 0 -tol 0.01; select -r ball;");
    assert_eq!(mel(&mut c, "getAttr ball.formV;"), json!(2));
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 800.0, 800.0];
    vp.cam.coi = DVec3::ZERO;
    vp.cam.yaw = 0.0;
    vp.cam.pitch = 89.9;
    vp.cam.distance = 12.0;
    let items = gather(&mut c.s.graph);
    let at = |vp: &Viewport, p: DVec3| -> DVec2 { vp.screen().project(p).unwrap() };
    let cv = |c: &mut Core, u: usize, v: usize| -> DVec3 {
        let p = mel(c, &format!("xform -q -ws -t ball.cv[{u}][{v}];"));
        DVec3::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap())
    };
    let mid = (cv(&mut c, 3, 7) + cv(&mut c, 3, 0)) * 0.5;
    mel(&mut c, "selectType -allComponents false; selectType -hull true;");
    let picked = vp.pick(&c.s, &items, at(&vp, mid));
    let expected: Vec<String> = (0..8).map(|v| format!("ball.cv[3][{v}]")).collect();
    assert_eq!(picked, expected, "periodic V hull wrap picks its fixed-U column");
}
