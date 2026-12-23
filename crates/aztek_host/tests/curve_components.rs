//! Curve Edit Point and Curve Point modes: selectType -ep and -cpp, picking `curve1.ep[i]` and `curve1.u[t]` in a view,
//! a box taking edit points, and moving an edit point.

use aztek_host::camera::CamKind;
use aztek_host::viewport::{gather, Tool, Viewport};
use aztek_host::Core;
use glam::{DVec2, DVec3};
use serde_json::json;

fn mel(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn edit_points_and_curve_points_pick_in_a_view() {
    let mut c = Core::new();
    // A straight degree 3 curve along X through 0, 2, 4, 6: four edit points.
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select crv;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 800.0, 800.0];
    vp.cam.coi = DVec3::new(3.0, 0.0, 0.0);
    vp.cam.yaw = 0.0;
    vp.cam.pitch = 89.9;
    vp.cam.distance = 12.0;
    let items = gather(&mut c.s.graph);
    let at = |vp: &Viewport, p: DVec3| -> DVec2 { vp.screen().project(p).unwrap() };

    mel(&mut c, "selectMode vertex; selectType -ep true;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(vp.pick(&c.s, &items, at(&vp, DVec3::new(4.05, 0.0, 0.0))), vec!["crv.ep[2]".to_string()]);
    // A box over the first two.
    let boxed = vp.pick_rect(&c.s, &items, at(&vp, DVec3::new(-0.5, 0.0, -0.5)), at(&vp, DVec3::new(2.5, 0.0, 0.5)));
    assert_eq!(boxed, vec!["crv.ep[0]".to_string(), "crv.ep[1]".to_string()]);

    // Picking an edit point keeps Edit Point active for display and the manipulator.
    vp.tool = Tool::Move;
    mel(&mut c, "select -r crv.ep[1];");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.ep[1]"]));
    let pivot = vp.manip_pivot(&mut c.s, &items).expect("edit point pivot");
    assert!((pivot - DVec3::new(2.0, 0.0, 0.0)).length() < 1e-6, "{pivot}");

    // Switching to Curve Point clears the edit point selection and leaves no stale manipulator.
    mel(&mut c, "selectType -cpp true;");
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    assert!(vp.manip_pivot(&mut c.s, &items).is_none());
    // Curve Point: a click on the curve at x = 3 is half way along.
    let picked = vp.pick(&c.s, &items, at(&vp, DVec3::new(3.0, 0.0, 0.0)));
    assert_eq!(picked.len(), 1, "{picked:?}");
    let u: f64 = picked[0].trim_start_matches("crv.u[").trim_end_matches(']').parse().unwrap();
    let (lo, hi) = (mel(&mut c, "getAttr crv.minValue;").as_f64().unwrap(), mel(&mut c, "getAttr crv.maxValue;").as_f64().unwrap());
    assert!((u - (lo + hi) / 2.0).abs() < 0.02, "{u} in {lo}..{hi}");
    mel(&mut c, &format!("select -r {};", picked[0]));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!([picked[0]]));
    let p = mel(&mut c, &format!("pointPosition {};", picked[0]));
    let expect = DVec3::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap());
    let pivot = vp.manip_pivot(&mut c.s, &items).expect("curve point pivot");
    assert!((pivot - expect).length() < 1e-6, "{pivot} vs {expect}");

    // Back to CVs: F9 and the marking menu's Control Vertex, clearing the curve point selection.
    mel(&mut c, "selectType -cv true;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    assert!(vp.manip_pivot(&mut c.s, &items).is_none());
    assert!(vp.pick(&c.s, &items, at(&vp, DVec3::new(0.0, 0.0, 0.0)))[0].starts_with("crv.cv["));

    // Moving an edit point: the curve passes through its new place, and Edit Point stays active.
    mel(&mut c, "selectType -ep true; select -r crv.ep[1]; move -r 0 0 1;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.ep[1]"]));
    let p = mel(&mut c, "pointPosition crv.ep[1];");
    assert!((p[2].as_f64().unwrap() - 1.0).abs() < 1e-3, "{p}");
}

#[test]
fn leaving_curve_edit_points_for_object_mode_clears_them() {
    let mut c = Core::new();
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select crv;");
    mel(&mut c, "selectMode vertex; selectType -ep true; select -r crv.ep[0:1];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.ep[0]", "crv.ep[1]"]));
    // F9/selectMode vertex is an explicit return to Control Vertex: it clears the edit points.
    mel(&mut c, "selectMode vertex;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    mel(&mut c, "selectType -ep true; select -r crv.ep[0:1];");
    mel(&mut c, "selectMode object;");
    assert_eq!(mel(&mut c, "selectMode;"), json!("object"));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    // Coming back to vertices starts on CVs with the old edit points gone.
    mel(&mut c, "selectMode vertex;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    // A CV selection does not carry into Edit Point mode either.
    mel(&mut c, "select -r crv.cv[1];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.cv[1]"]));
    mel(&mut c, "selectType -ep true;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
}

#[test]
fn undo_and_redo_restore_curve_kind_with_selection() {
    // Edit Point -> Control Vertex: undo brings the edit point back with its type, redo clears it in CV mode.
    let mut c = Core::new();
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select crv;");
    mel(&mut c, "selectMode vertex; selectType -ep true; select -r crv.ep[1];");
    mel(&mut c, "selectType -cv true;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    mel(&mut c, "undo;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.ep[1]"]));
    mel(&mut c, "redo;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));

    // Control Vertex -> Edit Point: undo brings the CV back with Control Vertex, redo clears it in EP mode.
    let mut c = Core::new();
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select crv;");
    mel(&mut c, "selectMode vertex; selectType -cv true; select -r crv.cv[1];");
    mel(&mut c, "selectType -ep true;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    mel(&mut c, "undo;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.cv[1]"]));
    mel(&mut c, "redo;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
}

#[test]
fn undo_restores_curve_point_and_object_transitions() {
    let mut c = Core::new();
    mel(&mut c, "curve -n crv -d 3 -ep 0 0 0 -ep 2 0 0 -ep 4 0 0 -ep 6 0 0; select crv;");
    // Edit Point -> Curve Point keeps the old edit point in undo, with EP kind and selection together.
    mel(&mut c, "selectMode vertex; selectType -ep true; select -r crv.ep[1];");
    mel(&mut c, "selectType -cpp true;");
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    mel(&mut c, "undo;");
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.ep[1]"]));
    mel(&mut c, "redo;");
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -ep;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));

    // Curve Point -> Control Vertex undo restores the curve point selection and kind.
    mel(&mut c, "select -r crv.u[0.5];");
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.u[0.5]"]));
    mel(&mut c, "selectType -cv true;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
    mel(&mut c, "undo;");
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.u[0.5]"]));
    mel(&mut c, "redo;");
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(true));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));

    // Curve Point -> Object Mode undo restores Vertex mode, Curve Point kind and the picked point.
    mel(&mut c, "selectType -cpp true; select -r crv.u[0.5];");
    mel(&mut c, "selectMode object;");
    assert_eq!(mel(&mut c, "selectMode;"), json!("object"));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(false));
    mel(&mut c, "undo;");
    assert_eq!(mel(&mut c, "selectMode;"), json!("vertex"));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(true));
    assert_eq!(mel(&mut c, "selectType -q -cv;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv.u[0.5]"]));
    mel(&mut c, "redo;");
    assert_eq!(mel(&mut c, "selectMode;"), json!("object"));
    assert_eq!(mel(&mut c, "selectType -q -cpp;"), json!(false));
    assert_eq!(mel(&mut c, "ls -sl;"), json!(["crv"]));
}
