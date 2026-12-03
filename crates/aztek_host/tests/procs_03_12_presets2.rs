//! offsetCurvePreset, offsetSurfacePreset, projectTangentPreset, pointCurveConstraintPreset, nurbsToPolyPreset, the
//! SetOptionVars procedures of Project Tangent, Project Curve and Curve Points Constraint, nurbsRatioConvert,
//! plugMultiAttrs and nurbsToPolyVisibility.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().unwrap().len()
}

#[test]
fn presets() {
    let mut c = Core::new();
    ok(&mut c, "circle -n oc; select -r oc; offsetCurvePreset 1 0 2 1 0 0 1.0 0.01 5 0;");
    assert_eq!(count(&mut c, "offsetCurve"), 1);
    assert!(c.mel_checked("select -cl; offsetCurvePreset 1 0 2 1 0 0 1.0 0.01 5 0;").is_err());
    ok(&mut c, "nurbsPlane -n os; select -r os; offsetSurfacePreset 1 0 0.5;");
    assert_eq!(count(&mut c, "offsetSurface"), 1);
    ok(&mut c, "curve -n pc -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0; select -r pc.ep[1]; pointCurveConstraintPreset 1 0 1.0;");
    assert_eq!(count(&mut c, "pointCurveConstraint"), 1);
    assert!(c.mel_checked("select -r pc; pointCurveConstraintPreset 1 0 1.0;").is_err());
    ok(&mut c, "curve -n ta -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0; curve -n tb -d 3 -p 3 1 0 -p 4 3 0 -p 5 1 0 -p 6 2 0; select -r tb ta; projectTangentPreset 1 0 0 0 1 1.0 0.0 0.0 0;");
    assert_eq!(count(&mut c, "projectTangent"), 1);
    ok(&mut c, "nurbsPlane -n na; nurbsPlane -n nb; move 2 0 0 nb; select -r na nb; nurbsToPolyPreset 1 2 1 0 1 200 0.1 0.01 0.001 0.1 1 3 1 3 0 0 1 0;");
    assert_eq!(count(&mut c, "nurbsTessellate"), 2);
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 1);
}

#[test]
fn option_vars_and_helpers() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -fv projectTangentScale 3.0; projectTangentSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q projectTangentScale;"), json!(3.0));
    ok(&mut c, "projectTangentSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q projectTangentScale;"), json!(1.0));
    ok(&mut c, "optionVar -remove projectCurveTolerance; projectCurveSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q projectCurveTolerance;"), json!(0.01));
    ok(&mut c, "optionVar -fv pointCurveConstraintWeight 0.5; pointCurveConstraintSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q pointCurveConstraintWeight;"), json!(1.0));
    // The perform procedures read the same settings.
    ok(&mut c, "optionVar -fv projectTangentScale 2.0;");
    assert!(ok(&mut c, "performProjectTangent(2, \"\");").as_str().unwrap().contains("-tangentScale 2"));
    ok(&mut c, "projectTangentSetOptionVars 1;");

    assert_eq!(ok(&mut c, "nurbsRatioConvert 2.0 3.0 0;"), json!(6.0));
    assert_eq!(ok(&mut c, "nurbsRatioConvert 2.0 3.0 1;"), json!(1.5));
    assert_eq!(ok(&mut c, "nurbsRatioConvert 0.0 3.0 1;"), json!(0.0));

    ok(&mut c, "createNode plusMinusAverage -n pma; setAttr pma.input1D[0] 1; setAttr pma.input1D[4] 2;");
    assert_eq!(ok(&mut c, "plugMultiAttrs pma.input1D;"), json!(["pma.input1D[0]", "pma.input1D[4]"]));
    assert_eq!(ok(&mut c, "plugMultiAttrs pma.operation;"), json!([]));
    assert_eq!(ok(&mut c, "plugMultiAttrs nothing.at;"), json!([]));

    ok(&mut c, "performnurbsToPoly 1; nurbsToPolyVisibility nurbsToPolyOptions 0;");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTab formatTabs;"), json!("tabCount"));
    ok(&mut c, "nurbsToPolyVisibility nurbsToPolyOptions 3;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable type;"), json!(false));
    ok(&mut c, "nurbsToPolyVisibility nurbsToPolyOptions 1;");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTab formatTabs;"), json!("tabStandard"));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable type;"), json!(true));
}

#[test]
fn nurbs_to_poly_callback_converts() {
    let mut c = Core::new();
    ok(&mut c, "nurbsPlane -n cv1; select -r cv1; performnurbsToPoly 1; nurbsToPolyCallback nurbsToPolyOptions 1;");
    assert_eq!(count(&mut c, "nurbsTessellate"), 1);
}
