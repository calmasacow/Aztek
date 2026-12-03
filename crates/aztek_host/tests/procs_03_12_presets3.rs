//! NURBS presets: each runs its command on the selection with the settings given as arguments.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn has(c: &mut Core, src: &str, what: &str) -> bool {
    ok(c, src).to_string().contains(what)
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn detach_harden_and_smooth_presets() {
    let mut c = Core::new();
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -n dc;");
    assert!(c.mel_checked("select -cl; performDetachPreset 1 1;").is_err());
    ok(&mut c, "select -r dc.u[0.5]; performDetachPreset 1 1;");
    assert_eq!(count(&mut c, "detachCurve"), 1);
    assert!(ok(&mut c, "ls -type nurbsCurve;").as_array().unwrap().len() >= 2);

    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -n hc;");
    assert!(c.mel_checked("select -cl; performHardenPointCurvePreset 1 1 -1;").is_err());
    ok(&mut c, "select -r hc.cv[2]; performHardenPointCurvePreset 1 1 -1;");
    assert!(has(&mut c, "listHistory hc;", "hardenPoint"));

    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -p 5 1 0 -n sc;");
    ok(&mut c, "select -r sc; performSmoothCurvePreset 0 1 5;");
    assert!(!has(&mut c, "listHistory sc;", "smoothCurve"));
    let y = ok(&mut c, "getAttr sc.cv[2];");
    assert!(y[1].as_f64().unwrap() > 0.0, "{y}");
    ok(&mut c, "select -r sc.cv[1] sc.cv[2]; performSmoothCurvePreset 1 1 2;");
    assert!(has(&mut c, "listHistory sc;", "smoothCurve"));
    assert!(c.mel_checked("select -cl; performSmoothCurvePreset 1 1 2;").is_err());
}

#[test]
fn surface_from_curves_presets() {
    let mut c = Core::new();
    ok(&mut c, "circle -nr 0 1 0 -n pc;");
    ok(&mut c, "select -r pc; performPlanarTrimPreset 1 3 0 0.01 0 0;");
    assert_eq!(count(&mut c, "planarTrim"), 1);
    assert!(c.mel_checked("select -cl; performPlanarTrimPreset 1 3 0 0.01 0 0;").is_err());

    ok(&mut c, "curve -d 1 -p 0 0 0 -p 2 0 0 -n b1; curve -d 1 -p 2 0 0 -p 2 0 2 -n b2;");
    ok(&mut c, "curve -d 1 -p 2 0 2 -p 0 0 2 -n b3; curve -d 1 -p 0 0 2 -p 0 0 0 -n b4;");
    ok(&mut c, "select -r b1 b2 b3 b4; performBoundaryPreset 1 1 0 0 0 1 0.01 0.1;");
    assert_eq!(count(&mut c, "boundary"), 1);
    ok(&mut c, "select -r b1 b2 b3 b4; squareSrfPreset 1 1 5 0 0 0 0 0 0 0.01 0.2;");
    assert_eq!(count(&mut c, "squareSrf"), 1);
    assert!(c.mel_checked("select -r b1; squareSrfPreset 1 1 5 0 0 0 0 0 1 0.01 0.1;").is_err());

    ok(&mut c, "select -cl; nurbsSquarePreset 1 2 3 1 0 0 0 4 2 2 1 1;");
    let sel = ok(&mut c, "ls -sl;");
    assert_eq!(sel.as_array().unwrap().len(), 1);
    assert_eq!(count(&mut c, "makeNurbsSquare"), 1);
    assert_eq!(ok(&mut c, "getAttr makeNurbsSquare1.normal;")[0].as_f64().unwrap(), 1.0);
    assert_eq!(ok(&mut c, "getAttr makeNurbsSquare1.sideLength1;").as_f64().unwrap(), 4.0);
    assert_eq!(ok(&mut c, "getAttr makeNurbsSquare1.degree;").as_i64().unwrap(), 1);
    ok(&mut c, "nurbsSquarePreset 0 0 0 5 0.0 0.0 1.0 1 1 1 3 1;");
    assert_eq!(ok(&mut c, "getAttr makeNurbsSquare2.normal;")[2].as_f64().unwrap(), 1.0);
}

#[test]
fn surface_curve_presets() {
    let mut c = Core::new();
    ok(&mut c, "nurbsPlane -n ps -ax 0 1 0 -w 4;");
    ok(&mut c, "select -r ps.u[0.5]; duplicateCurvePreset 1 0 0;");
    assert_eq!(count(&mut c, "curveFromSurfaceIso"), 1);
    assert!(c.mel_checked("select -cl; duplicateCurvePreset 1 0 0;").is_err());

    ok(&mut c, "circle -nr 0 1 0 -r 0.5 -n pcc; move 0 2 0 pcc;");
    ok(&mut c, "select -r pcc ps; projectCurvePreset 1 0 0 0.01;");
    assert_eq!(count(&mut c, "projectCurve"), 1);
    assert_eq!(ok(&mut c, "getAttr projectCurve1.useNormal;"), Value::Bool(true));
    ok(&mut c, "select -r pcc ps; projectCurvePreset 1 0 1 0.01;");
    assert_eq!(ok(&mut c, "getAttr projectCurve2.useNormal;"), Value::Bool(false));
    assert!(c.mel_checked("select -r ps; projectCurvePreset 1 0 0 0.01;").is_err());

    let cos: Vec<String> = ok(&mut c, "filterExpand -sm 11 -ex 1 `ls -dag`;")
        .as_array()
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default();
    if let Some(first) = cos.first() {
        ok(&mut c, &format!("select -r {first}; offsetCosPreset 1 0 1 1 0 0.1 0.01 5;"));
        assert_eq!(count(&mut c, "offsetCos"), 1);
    }
    assert!(c.mel_checked("select -cl; offsetCosPreset 1 0 1 1 0 0.1 0.01 5;").is_err());

    ok(&mut c, "nurbsPlane -n fa -ax 0 1 0; nurbsPlane -n fb -ax 0 1 0; move 3 1 0 fb;");
    ok(&mut c, "select -r fa.u[1] fb.u[0]; freeFormFilletPreset 1 0 0.5 0.5 0.1 0.1;");
    assert_eq!(count(&mut c, "ffFilletSrf"), 1);
    assert!(c.mel_checked("select -r fa; freeFormFilletPreset 1 0 0.5 0.5 0.1 0.1;").is_err());
}

#[test]
fn stitch_surface_points_preset() {
    let mut c = Core::new();
    ok(&mut c, "nurbsPlane -n sa -ax 0 1 0; nurbsPlane -n sb -ax 0 1 0; move 1.2 0 0 sb;");
    ok(&mut c, "select -r sa.cv[3][0] sb.cv[0][0]; stitchSurfacePointsPreset 1 1 1 0;");
    // One node on each surface.
    assert_eq!(count(&mut c, "stitchSrf"), 2);
    assert!(c.mel_checked("select -r sa.cv[3][0]; stitchSurfacePointsPreset 1 1 1 0;").is_err());
}

#[test]
fn fillet_set_option_vars() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -fv circularFilletRadius 3.5; circularFilletSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q circularFilletRadius;").as_f64().unwrap(), 3.5);
    ok(&mut c, "circularFilletSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q circularFilletRadius;").as_f64().unwrap(), 1.0);
    assert!(ok(&mut c, "performCircularFillet 2 \"\";").as_str().unwrap().contains("-primaryRadius 1"));
    ok(&mut c, "optionVar -fv freeFormFilletDepth 0.9; freeFormFilletSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q freeFormFilletDepth;").as_f64().unwrap(), 0.5);
    assert!(ok(&mut c, "performFreeFormFillet 2 \"\";").as_str().unwrap().contains("-depth 0.5"));
    for v in ["CurveOnSurface", "Radius", "UseGlobalTol", "PositionTolerance", "TangentTolerance"] {
        ok(&mut c, &format!("optionVar -remove circularFillet{v};"));
    }
    for v in ["Bias", "Depth", "Polygon", "UseGlobalTol", "PositionTolerance", "TangentTolerance"] {
        ok(&mut c, &format!("optionVar -remove freeFormFillet{v};"));
    }
}
