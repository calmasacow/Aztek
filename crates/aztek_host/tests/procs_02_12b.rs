//! Global procedures over the polygon selection and edit commands and the transform tools' settings: polySelectEdges,
//! the Convert Selection items, polyDeleteVertex, manipMoveOrient and its neighbours, the setTRS procedures,
//! setXformConstraint, findStartUpCamera, isValidUiName, textToShelf and setProject.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(v: &serde_json::Value) -> usize {
    v.as_array().map_or(0, |a| a.len())
}

#[test]
fn edge_loops_rings_and_shells() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n pl -sx 4 -sy 4;");
    // What polySelect gives for one edge's loop and ring.
    ok(&mut c, "select -r pl.e[1];");
    let loop_ = ok(&mut c, "polySelect -q -edgeLoop 1 pl;");
    ok(&mut c, "polySelectEdges edgeLoop;");
    assert_eq!(count(&ok(&mut c, "filterExpand -sm 32 -ex true;")), count(&loop_));
    ok(&mut c, "select -r pl.e[1];");
    let ring = ok(&mut c, "polySelect -q -edgeRing 1 pl;");
    ok(&mut c, "polySelectEdges edgeRing;");
    assert_eq!(count(&ok(&mut c, "filterExpand -sm 32 -ex true;")), count(&ring));
    ok(&mut c, "select -r pl.e[1];");
    ok(&mut c, "polySelectEdgesEveryN edgeRing 2;");
    let every = count(&ok(&mut c, "filterExpand -sm 32 -ex true;"));
    assert!(every < count(&ring) && every > 0, "{every}");

    // Two cubes in one mesh: one face's shell is its own cube.
    ok(&mut c, "polyCube -n c1; polyCube -n c2; move 3 0 0 c2; polyUnite -n both c1 c2; select -r both.f[0];");
    ok(&mut c, "polyConvertToShell;");
    assert_eq!(count(&ok(&mut c, "filterExpand -sm 34 -ex true;")), 6);
    // A plane's shell border is its rim.
    ok(&mut c, "polyPlane -n rim -sx 2 -sy 2; select -r rim.f[0];");
    ok(&mut c, "polyConvertToShellBorder;");
    assert_eq!(count(&ok(&mut c, "filterExpand -sm 32 -ex true;")), 8);
}

#[test]
fn convert_and_edit_items() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n p1 -sx 4 -sy 4;");
    let before = ok(&mut c, "polyEvaluate -face p1;").as_i64().unwrap();
    // An inner edge's ring split adds a row of faces.
    let inner = ok(&mut c, "polySelect -q -edgeRing 1 p1;");
    assert!(count(&inner) > 1);
    ok(&mut c, "select -r p1.e[1]; polyConvertToRingAndSplit;");
    assert!(ok(&mut c, "polyEvaluate -face p1;").as_i64().unwrap() > before);

    ok(&mut c, "polyPlane -n p2 -sx 4 -sy 4;");
    let before = ok(&mut c, "polyEvaluate -face p2;").as_i64().unwrap();
    // A loop through the middle deleted merges its two rows of faces.
    ok(&mut c, "select -r p2.e[1]; polyConvertToLoopAndDelete;");
    assert!(ok(&mut c, "polyEvaluate -face p2;").as_i64().unwrap() < before);

    ok(&mut c, "polyPlane -n p3 -sx 4 -sy 4;");
    let before = ok(&mut c, "polyEvaluate -vertex p3;").as_i64().unwrap();
    ok(&mut c, "select -r p3.e[1]; polyConvertToRingAndCollapse;");
    assert!(ok(&mut c, "polyEvaluate -vertex p3;").as_i64().unwrap() < before);

    ok(&mut c, "polyPlane -n p4 -sx 4 -sy 4;");
    let before = ok(&mut c, "polyEvaluate -edge p4;").as_i64().unwrap();
    ok(&mut c, "select -r p4.e[1]; polyConvertToLoopAndDuplicate;");
    assert!(ok(&mut c, "polyEvaluate -edge p4;").as_i64().unwrap() > before);

    // A vertex in the middle of an edge goes.
    ok(&mut c, "polyCube -n vc; polySubdivideEdge -divisions 1 vc.e[0];");
    let before = ok(&mut c, "polyEvaluate -vertex vc;").as_i64().unwrap();
    ok(&mut c, "select -r vc.vtx[8]; polyDeleteVertex;");
    assert_eq!(ok(&mut c, "polyEvaluate -vertex vc;").as_i64().unwrap(), before - 1);
}

#[test]
fn transform_tool_settings() {
    let mut c = Core::new();
    ok(&mut c, "manipMoveOrient 2;");
    assert_eq!(ok(&mut c, "manipMoveContext -q -mode Move;"), json!(2));
    ok(&mut c, "manipRotateOrient 1;");
    assert_eq!(ok(&mut c, "manipRotateContext -q -mode Rotate;"), json!(1));
    ok(&mut c, "manipScaleOrient 0;");
    assert_eq!(ok(&mut c, "manipScaleContext -q -mode Scale;"), json!(0));
    ok(&mut c, "setTRSPreserveUVs 1;");
    for (cmd, ctx) in [("manipMoveContext", "Move"), ("manipRotateContext", "Rotate"), ("manipScaleContext", "Scale")] {
        assert_eq!(ok(&mut c, &format!("{cmd} -q -preserveUV {ctx};")), json!(true), "{cmd}");
    }
    ok(&mut c, "setTRSPreserveChildPosition 1;");
    assert_eq!(ok(&mut c, "manipMoveContext -q -preserveChildPosition Move;"), json!(true));
    ok(&mut c, "setTRSPreserveChildPosition 0;");
    assert_eq!(ok(&mut c, "manipScaleContext -q -preserveChildPosition Scale;"), json!(false));
    ok(&mut c, "setTRSSnapPivotPos 1; setTRSSnapPivotOri 1; setTRSBakePivotOri 0; setTRSPivotOriHandle 1; setTRSPinPivot 0;");
    assert_eq!(ok(&mut c, "manipRotateContext -q -snapPivotPos Rotate;"), json!(true));
    ok(&mut c, "setXformConstraint edge;");
    assert_eq!(ok(&mut c, "xformConstraint -q -type;"), json!("edge"));
    ok(&mut c, "setXformConstraintAlongNormal 1;");
    assert_eq!(ok(&mut c, "xformConstraint -q -alongNormal;"), json!(1));
    ok(&mut c, "setXformConstraint none;");
}

#[test]
fn names_cameras_shelves_and_projects() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "isValidUiName myWindow_2;"), json!(1));
    assert_eq!(ok(&mut c, "isValidUiName \"2bad\";"), json!(0));
    assert_eq!(ok(&mut c, "isValidUiName \"has space\";"), json!(0));
    assert_eq!(ok(&mut c, "isValidUiName \"\";"), json!(0));
    for cam in ["persp", "top", "front", "side"] {
        assert_eq!(ok(&mut c, &format!("findStartUpCamera {cam};")), json!(cam));
    }

    ok(&mut c, "textToShelf \"Hi\" \"print 1\";");

    let dir = std::env::temp_dir().join(format!("aztek_setproject_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("setProject \"{path}\";"));
    let root = ok(&mut c, "workspace -q -rootDirectory;");
    assert!(root.as_str().unwrap().trim_end_matches('/').ends_with(dir.file_name().unwrap().to_str().unwrap()), "{root}");
    let _ = std::fs::remove_dir_all(&dir);
}
