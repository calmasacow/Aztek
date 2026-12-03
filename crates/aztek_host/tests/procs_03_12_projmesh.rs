//! Mesh Tools > Project Curve on Mesh and Split Mesh with Projected Curve with their option boxes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reset(c: &mut Core) {
    for v in ["Direction", "EdgesOnly", "Auto", "Samples", "Tolerance"] {
        ok(c, &format!("optionVar -remove projectCurveOnMesh{v};"));
    }
    ok(c, "optionVar -remove splitMeshWithProjectedCurveDetach;");
}

#[test]
fn project_then_split() {
    let mut c = Core::new();
    reset(&mut c);
    assert_eq!(ok(&mut c, "performProjectCurveOnMesh 2;"), json!("doProjectCurveOnMesh 1 0 0 1 50 0.001"));
    ok(&mut c, "polyPlane -n pm -w 4 -h 4 -sx 4 -sy 4; circle -nr 0 1 0 -r 1 -n pc; move 0 2 0 pc;");
    assert!(c.mel_checked("select -r pc; doProjectCurveOnMesh 1 2 0 1 50 0.01;").is_err());
    ok(&mut c, "select -r pc pm; doProjectCurveOnMesh 1 2 0 1 50 0.01;");
    assert_eq!(ok(&mut c, "ls -type polyProjectCurve;").as_array().unwrap().len(), 1);
    let made = ok(&mut c, "ls -sl;");
    let curve = made[0].as_str().unwrap().to_string();

    ok(&mut c, "performProjectCurveOnMesh 1; radioButtonGrp -e -sl 3 projectCurveOnMeshDirectionControl;");
    ok(&mut c, "performProjectCurveOnMeshCallback projectCurveOnMeshOptions 0;");
    assert_eq!(ok(&mut c, "performProjectCurveOnMesh 2;"), json!("doProjectCurveOnMesh 1 2 0 1 50 0.001"));
    ok(&mut c, "select -r pc pm; performProjectCurveOnMesh 0;");
    assert_eq!(ok(&mut c, "ls -type polyProjectCurve;").as_array().unwrap().len(), 2);
    ok(&mut c, "performProjectCurveOnMeshSetup projectCurveOnMeshOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl projectCurveOnMeshDirectionControl;"), json!(1));

    assert_eq!(ok(&mut c, "performSplitMeshWithProjectedCurve 2;"), json!("polySplit -constructionHistory 1 -detachEdges 0"));
    let before = ok(&mut c, "polyEvaluate -f pm;").as_i64().unwrap();
    ok(&mut c, &format!("select -r pm {curve}; performSplitMeshWithProjectedCurve 0;"));
    assert!(ok(&mut c, "polyEvaluate -f pm;").as_i64().unwrap() > before);
    assert!(c.mel_checked("select -r pm; performSplitMeshWithProjectedCurve 0;").is_err());
    ok(&mut c, "performSplitMeshWithProjectedCurve 1; radioButtonGrp -e -sl 2 splitMeshWithProjectedCurveControl;");
    ok(&mut c, "performSplitMeshWithProjectedCurveCallback splitMeshWithProjectedCurveOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performSplitMeshWithProjectedCurve 2;"), json!("polySplit -constructionHistory 1 -detachEdges 1"));
    ok(&mut c, "performSplitMeshWithProjectedCurveSetup splitMeshWithProjectedCurveOptionsLayout 1;");
    reset(&mut c);
}
