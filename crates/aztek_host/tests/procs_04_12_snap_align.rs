//! Modify > Snap Align's point snapping: snapPointToPoint, snap2PointsTo2Points, snap3PointsTo3Points, the list forms
//! snapPointToPointGiven and snap2to2, and their perform procedures.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn near(v: &Value, want: &[f64]) {
    let got: Vec<f64> = v.as_array().unwrap_or_else(|| panic!("{v}")).iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(got.len(), want.len(), "{v}");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-4, "{got:?} vs {want:?}");
    }
}

fn locator(c: &mut Core, name: &str, p: [f64; 3]) {
    ok(c, &format!("spaceLocator -n {name}; move -a {} {} {} {name};", p[0], p[1], p[2]));
}

#[test]
fn one_point_moves_the_object() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; move -a 1 0 0 box;");
    locator(&mut c, "target", [5.0, 5.0, 5.0]);
    // Vertex 0 of a unit cube sits at (-0.5, -0.5, 0.5) before the move.
    ok(&mut c, "select -r box.vtx[0]; select -add target; snapPointToPoint 0;");
    near(&ok(&mut c, "pointPosition -w box.vtx[0];"), &[5.0, 5.0, 5.0]);
    near(&ok(&mut c, "getAttr box.translate;"), &[5.5, 5.5, 4.5]);
    // The list form, with the top parent moving.
    ok(&mut c, "group -n grp0 box; snapPointToPointGiven {\"box.vtx[1]\", \"target\"} 1;");
    near(&ok(&mut c, "pointPosition -w box.vtx[1];"), &[5.0, 5.0, 5.0]);
    near(&ok(&mut c, "getAttr box.translate;"), &[5.5, 5.5, 4.5]);
    near(&ok(&mut c, "getAttr grp0.translate;"), &[-1.0, 0.0, 0.0]);
}

#[test]
fn two_points_turn_the_line() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box;");
    locator(&mut c, "a", [0.0, 0.0, 0.0]);
    locator(&mut c, "b", [0.0, 3.0, 0.0]);
    // Edge vtx[0] to vtx[1] runs along +x; it should stand up along +y from the origin.
    ok(&mut c, "select -r box.vtx[0] box.vtx[1] a b; snap2PointsTo2Points 0 0;");
    near(&ok(&mut c, "pointPosition -w box.vtx[0];"), &[0.0, 0.0, 0.0]);
    near(&ok(&mut c, "pointPosition -w box.vtx[1];"), &[0.0, 1.0, 0.0]);
    ok(&mut c, "snap2to2 {\"box.vtx[1]\", \"box.vtx[0]\", \"a\", \"b\"};");
    near(&ok(&mut c, "pointPosition -w box.vtx[1];"), &[0.0, 0.0, 0.0]);
    near(&ok(&mut c, "pointPosition -w box.vtx[0];"), &[0.0, 1.0, 0.0]);
}

#[test]
fn three_points_match_the_plane() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box;");
    locator(&mut c, "a", [10.0, 0.0, 0.0]);
    locator(&mut c, "b", [10.0, 0.0, -1.0]);
    locator(&mut c, "d", [11.0, 0.0, 0.0]);
    // vtx 0 to 1 runs along +x and vtx 2 lies off it in the cube's front face, z = 0.5.
    let p0 = ok(&mut c, "pointPosition -w box.vtx[0];");
    let p2 = ok(&mut c, "pointPosition -w box.vtx[2];");
    let (a, b) = (p2[0].as_f64().unwrap() - p0[0].as_f64().unwrap(), p2[1].as_f64().unwrap() - p0[1].as_f64().unwrap());
    assert!(b > 0.5, "{p2}");
    ok(&mut c, "select -r box.vtx[0] box.vtx[1] box.vtx[2] a b d; snap3PointsTo3Points 0;");
    near(&ok(&mut c, "pointPosition -w box.vtx[0];"), &[10.0, 0.0, 0.0]);
    near(&ok(&mut c, "pointPosition -w box.vtx[1];"), &[10.0, 0.0, -1.0]);
    // Source x along +x, y along +y; target x along -z, y along +x.
    near(&ok(&mut c, "pointPosition -w box.vtx[2];"), &[10.0 + b, 0.0, -a]);
    assert!(c.mel_checked("select -r box.vtx[0] a; snap3PointsTo3Points 0;").is_err());
}

#[test]
fn perform_procedures() {
    let mut c = Core::new();
    for v in ["snapPointToPoint", "snap2PointsTo2Points", "snap3PointsTo3Points"] {
        ok(&mut c, &format!("optionVar -remove {v}MoveParent;"));
    }
    assert_eq!(ok(&mut c, "performSnapPtToPt 2;"), json!("snapPointToPoint 0"));
    ok(&mut c, "optionVar -iv snap2PointsTo2PointsMoveParent 1;");
    assert_eq!(ok(&mut c, "performSnap2PtTo2Pt 2;"), json!("snap2PointsTo2Points 1 0"));
    assert_eq!(ok(&mut c, "performSnap3PtTo3Pt 2;"), json!("snap3PointsTo3Points 0"));
    ok(&mut c, "performSnap3PtTo3Pt 1; checkBoxGrp -e -v1 1 snap3PtTo3PtMoveParent; performSnap3PtTo3PtCallback performSnap3PtTo3PtOptions 0;");
    assert_eq!(ok(&mut c, "performSnap3PtTo3Pt 2;"), json!("snap3PointsTo3Points 1"));
    ok(&mut c, "hideOptionBox;");
    ok(&mut c, "polyCube -n box;");
    locator(&mut c, "t", [0.0, 4.0, 0.0]);
    ok(&mut c, "select -r box t; performSnapPtToPt 0;");
    near(&ok(&mut c, "getAttr box.translate;"), &[0.0, 4.0, 0.0]);
    for p in ["performSnapPtToPt", "performSnap2PtTo2Pt", "performSnap3PtTo3Pt"] {
        ok(&mut c, &format!("{p} 1;"));
        ok(&mut c, &format!("{p}Setup {p}Options 1; {p}Callback {p}Options 0; hideOptionBox;"));
    }
}
