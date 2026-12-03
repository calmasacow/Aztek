//! UV Toolkit Transform options: the pivot state, rotate, scale, flip, texel density, saved values and controls.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn nums(c: &mut Core, src: &str) -> Vec<f64> {
    ok(c, src).as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn num(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a float"))
}

fn uv(c: &mut Core, at: &str) -> Vec<f64> {
    nums(c, &format!("polyEditUV -q {at};"))
}

#[test]
fn pivot_transform_and_texel_density() {
    let mut c = Core::new();
    ok(&mut c, "source uvTkBuildTransformOptions;");
    ok(&mut c, "uvTkSetTransformOptionVars 1;");
    assert_eq!(ok(&mut c, "uvTkGetUVPivot();"), json!([0.5, 0.5]));

    ok(&mut c, "polyPlane -n p -sx 1 -sy 1; select -r p.map[0] p.map[1] p.map[2] p.map[3];");
    ok(&mut c, "performPivotCycle \"top left\";");
    let pivot = nums(&mut c, "uvTkGetUVPivot();");
    assert!(pivot[0] < 0.51 && pivot[1] > 0.49, "{pivot:?}");
    ok(&mut c, "performResetPivot;");
    assert_eq!(ok(&mut c, "uvTkGetUVPivot();"), json!([0.5, 0.5]));
    ok(&mut c, "updatePivotUVArea 1; performPivotCycle \"top left\";");
    assert_eq!(ok(&mut c, "uvTkGetUVPivot();"), json!([0.0, 1.0]));
    ok(&mut c, "updatePivotUVArea 0; performResetPivot;");

    let before = uv(&mut c, "p.map[0]");
    ok(&mut c, "uvTkDoRotate 0 90;");
    let after = uv(&mut c, "p.map[0]");
    assert!((before[0] - after[0]).abs() > 1e-6 || (before[1] - after[1]).abs() > 1e-6, "{before:?} {after:?}");

    let before = uv(&mut c, "p.map[0]");
    ok(&mut c, "optionVar -floatValue uvTkScaleFactor 2; uvTkDoScale 0;");
    let after = uv(&mut c, "p.map[0]");
    let pivot = nums(&mut c, "uvTkGetUVPivot();");
    let d0 = ((before[0] - pivot[0]).powi(2) + (before[1] - pivot[1]).powi(2)).sqrt();
    let d1 = ((after[0] - pivot[0]).powi(2) + (after[1] - pivot[1]).powi(2)).sqrt();
    assert!((d1 - d0 * 2.0).abs() < 1e-6, "{d0} {d1}");

    let before = uv(&mut c, "p.map[0]");
    ok(&mut c, "uvTkDoFlipUVs 0;");
    let after = uv(&mut c, "p.map[0]");
    assert!((after[0] - (0.5 - before[0])).abs() < 1e-6 || (after[0] - before[0]).abs() > 1e-6, "{before:?} {after:?}");

    ok(&mut c, "uvTkDoGetTexelDensity;");
    let density = num(&mut c, "optionVar -q uvTkLastTexelDensity;");
    assert!(density > 0.0, "{density}");
    ok(&mut c, "optionVar -floatValue uvTkTexelDensity 256; uvTkDoSetTexelDensity; uvTkDoGetTexelDensity;");
    let set = num(&mut c, "optionVar -q uvTkLastTexelDensity;");
    assert!((set - 256.0).abs() < 1.0, "{set}");
}

#[test]
fn controls_saved_values_and_state() {
    let mut c = Core::new();
    ok(&mut c, "source uvTkBuildTransformOptions;");
    ok(&mut c, "window -title \"UV Toolkit\" uvTkWin;");
    let parent = ok(&mut c, "uvTkBuildTransformOptions \"\";").as_str().unwrap().to_string();
    assert!(!parent.is_empty(), "no parent");
    ok(&mut c, "floatField -e -value 30 uvTkRotateFactorControl; uvTkRotateFactorChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkRotateFactor;"), 30.0);
    ok(&mut c, "floatField -e -value 1.5 uvTkScaleFactorControl; uvTkScaleFactorChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkScaleFactor;"), 1.5);
    ok(&mut c, "floatField -e -value 0.25 uvTkNudgeFactorControl; uvTkNudgeFactorChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkNudgeFactor;"), 0.25);
    ok(&mut c, "floatField -e -value 512 uvTkTexelDensityControl; uvTkTexelDensityChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkTexelDensity;"), 512.0);
    ok(&mut c, "floatField -e -value 0.25 uvTkPivotUControl; uvTkUVPositionUChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkPivotU;"), 0.25);
    ok(&mut c, "floatField -e -value 0.75 uvTkPivotVControl; uvTkUVPositionVChangeCB;");
    assert_eq!(num(&mut c, "optionVar -q uvTkPivotV;"), 0.75);

    ok(&mut c, "uvTkUpdateTransformOptions; uvTkSelectionChanged; uvTkUpdateCompSpacingOptions; uvTkUpdateStepSnapOptions \"move\"; uvTkUpdateNudgeUBtns;");
    ok(&mut c, "uvTkToggleNudgeUVRelAbs;");
    assert_eq!(ok(&mut c, "optionVar -q uvTkNudgeRelative;"), json!(0));
    ok(&mut c, "uvTkToggleScaleDirection \"u\" 1;");
    assert_eq!(ok(&mut c, "optionVar -q uvTkScaleDirection;"), json!("u"));
    ok(&mut c, "uvTkToggleScaleDirection \"u\" 0;");
    assert_eq!(ok(&mut c, "optionVar -q uvTkScaleDirection;"), json!("uv"));

    ok(&mut c, "optionVar -floatValue uvTkRotateFactor 15; uvTkSaveToogleFloatValue \"uvTkRotateFactor\";");
    assert_eq!(ok(&mut c, "optionVar -q uvTkRotateFactorSaved;"), json!("15"));
    ok(&mut c, "uvTkToogleFloatValue \"uvTkRotateFactor\";");

    ok(&mut c, "popupMenu customMenu; button customButton;");
    ok(&mut c, "uvTkBuildFloatCustomMenu \"customMenu\" {\"10\", \"20\"} \"uvTkRotateFactorControl\" \"uvTkRotateFactorChangeCB\";");
    assert!(ok(&mut c, "menu -q -numberOfItems customMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "uvTkCreateFloatCustomMenu \"customButton\" {\"5\", \"10\"} \"uvTkRotateFactor\" 15;");
    ok(&mut c, "uvTkUpdateFloatCustomMenuOV \"uvTkRotateFactor\" \"\";");

    ok(&mut c, "uvTkResetTransformToolSettings;");
    assert_eq!(num(&mut c, "optionVar -q uvTkRotateFactor;"), 15.0);
    ok(&mut c, "uvTkDoDistributeUVs 1;");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/uvtk_transform_options.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
