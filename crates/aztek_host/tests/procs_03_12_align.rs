//! Curves > Align and Surfaces > Align: performAlign with its option box, the two tool scripts and alignPreset.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

const VARS: &[&str] = &[
    "Attach",
    "KeepMultipleKnots",
    "Continuity",
    "ModifyPosition",
    "ModifyBoundary",
    "ModifyTangent",
    "TangentScale1",
    "TangentScale2",
    "CurvatureScale1",
    "CurvatureScale2",
    "KeepOriginal",
];

fn reset(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove align{v};"));
    }
}

#[test]
fn perform_align_curves_and_option_box() {
    let mut c = Core::new();
    reset(&mut c);
    let cmd = ok(&mut c, "performAlign 2 curve \"\";");
    assert_eq!(
        cmd,
        json!("alignCurve -constructionHistory 1 -replaceOriginal 1 -attach 0 -keepMultipleKnots 1 -positionalContinuity 1 -positionalContinuityType 1 -tangentContinuity 1 -tangentContinuityType 1 -curvatureContinuity 0 -tangentScale1 1 -tangentScale2 1 -curvatureScale1 0 -curvatureScale2 0")
    );
    // performAlignCurve comes with the tool script that defines it.
    assert_eq!(ok(&mut c, "source alignCurveToolScript; performAlignCurve 2 \"\";"), cmd);
    assert!(c.mel_checked("select -cl; performAlign 0 curve \"\";").is_err());

    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 1 0 -p 3 0 0 -n ac1;");
    ok(&mut c, "curve -d 3 -p 5 0 0 -p 6 -1 0 -p 7 -1 0 -p 8 0 0 -n ac2;");
    ok(&mut c, "select -r ac1 ac2; performAlign 0 curve \"\";");
    let end = nums(&ok(&mut c, "pointOnCurve -pr 1 ac1;"));
    assert!((end[0] - 5.0).abs() < 1e-6 && end[1].abs() < 1e-6, "{end:?}");
    assert!(ok(&mut c, "listHistory ac1;").to_string().contains("alignCurve"));

    // The option box: move the second, curvature, keep the originals.
    ok(&mut c, "performAlign 1 curve \"\";");
    ok(&mut c, "radioButtonGrp -e -sl 2 alignModifyPositionControl; radioButtonGrp -e -sl 3 alignContinuityControl;");
    ok(&mut c, "checkBoxGrp -e -v1 1 alignKeepOriginalControl; floatFieldGrp -e -v2 2.5 alignTangentScaleControl;");
    ok(&mut c, "alignCurveCallback alignOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performAlign 2 curve \"\";"),
        json!("alignCurve -constructionHistory 1 -replaceOriginal 0 -attach 0 -keepMultipleKnots 1 -positionalContinuity 1 -positionalContinuityType 2 -tangentContinuity 1 -tangentContinuityType 1 -curvatureContinuity 1 -tangentScale1 1 -tangentScale2 2.5 -curvatureScale1 0 -curvatureScale2 0")
    );
    // Modify boundary changes the end instead of moving.
    ok(&mut c, "checkBoxGrp -e -v1 1 alignModifyBoundaryControl; alignCallback alignOptions 0 \"\";");
    assert!(ok(&mut c, "performAlign 2 curve \"\";").as_str().unwrap().contains("-positionalContinuityType 5"));
    // Reset puts the factory settings back in the box.
    ok(&mut c, "alignCurveSetup alignOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl alignModifyPositionControl;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 alignKeepOriginalControl;"), json!(false));
    reset(&mut c);
}

#[test]
fn perform_align_surfaces() {
    let mut c = Core::new();
    reset(&mut c);
    assert!(ok(&mut c, "performAlign 2 surface \"\";").as_str().unwrap().starts_with("alignSurface -constructionHistory 1"));
    assert_eq!(ok(&mut c, "source alignSurfaceToolScript; performAlignSurface 2 \"\";"), ok(&mut c, "performAlign 2 surface \"\";"));
    ok(&mut c, "nurbsPlane -n as1 -ax 0 1 0; nurbsPlane -n as2 -ax 0 1 0; move 3 0 0 as2;");
    ok(&mut c, "select -r as1 as2;");
    // With nothing said, the selection picks surfaces.
    ok(&mut c, "performAlign 0 \"\" \"\";");
    assert!(ok(&mut c, "listHistory as1;").to_string().contains("alignSurface"));
    ok(&mut c, "performAlign 1 surface \"\"; alignSurfaceCallback alignOptions 0 \"\"; alignSurfaceSetup alignOptions 0 \"\";");
    reset(&mut c);
}

#[test]
fn align_tool_scripts_and_preset() {
    let mut c = Core::new();
    reset(&mut c);
    for kind in ["Curve", "Surface"] {
        ok(&mut c, &format!("optionVar -iv modelWithToolAlign{kind} 0;"));
        let cmd = ok(&mut c, &format!("align{kind}ToolScript 2;"));
        assert!(cmd.as_str().unwrap().starts_with(&format!("align{kind} ")), "{cmd}");
        ok(&mut c, &format!("optionVar -iv modelWithToolAlign{kind} 1;"));
        ok(&mut c, &format!("align{kind}ToolScript 4;"));
        assert_eq!(ok(&mut c, "currentCtx;"), json!(format!("align{kind}Context")));
        assert_eq!(ok(&mut c, &format!("scriptCtx -q -title align{kind}Context;")), json!(format!("Align {kind}s Tool")));
        ok(&mut c, &format!("align{kind}ToolSetup 1 align{kind}Context; align{kind}Properties; align{kind}Values align{kind}Context;"));
        ok(&mut c, &format!("optionVar -remove modelWithToolAlign{kind}; optionVar -remove align{kind}Euc; optionVar -remove align{kind}Lac;"));
    }

    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 1 0 -p 3 0 0 -n pc1;");
    ok(&mut c, "curve -d 3 -p 5 0 0 -p 6 -1 0 -p 7 -1 0 -p 8 0 0 -n pc2;");
    ok(&mut c, "select -r pc1 pc2; alignPreset 0 1 0 1 2 1 1 0 1 1 0 0;");
    let start = nums(&ok(&mut c, "pointOnCurve -pr 0 pc2;"));
    assert!((start[0] - 3.0).abs() < 1e-6 && start[1].abs() < 1e-6, "{start:?}");
    assert!(!ok(&mut c, "listHistory pc2;").to_string().contains("alignCurve"));
    assert!(c.mel_checked("select -r pc1; alignPreset 1 1 0 1 1 1 1 0 1 1 0 0;").is_err());
    reset(&mut c);
}
