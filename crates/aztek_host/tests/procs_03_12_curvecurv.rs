//! Curves > Straighten and Curves > Scale Curvature with their option boxes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn y(c: &mut Core, cv: &str) -> f64 {
    ok(c, &format!("pointPosition -w {cv};"))[1].as_f64().unwrap()
}

#[test]
fn straighten_curves() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove straightenCurvesStraightness; optionVar -remove straightenCurvesPreserveLength;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 -1 0 -p 3 0 0 -n st;");
    assert!(c.mel_checked("select -cl; performStraighten 0;").is_err());
    ok(&mut c, "select -r st; performStraighten 0;");
    assert!(y(&mut c, "st.cv[1]").abs() < 1e-9 && y(&mut c, "st.cv[2]").abs() < 1e-9);
    // Half way, picked by a CV, and keeping its length.
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 2 0 -p 2 2 0 -p 3 0 0 -n sh;");
    let before = ok(&mut c, "arclen sh;").as_f64().unwrap();
    ok(&mut c, "performStraighten 1; floatSliderGrp -e -v 0.5 straightenCurvesStraightnessControl;");
    ok(&mut c, "checkBoxGrp -e -v1 1 straightenCurvesPreserveControl; select -r sh.cv[1];");
    ok(&mut c, "performStraightenCallback straightenCurvesOptions 1;");
    assert!((y(&mut c, "sh.cv[1]") - 1.0).abs() < 1e-9);
    let after = ok(&mut c, "arclen sh;").as_f64().unwrap();
    assert!((after - before).abs() / before < 0.05, "{before} {after}");
    ok(&mut c, "performStraightenSetup straightenCurvesOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v straightenCurvesStraightnessControl;"), json!(1.0));
    ok(&mut c, "optionVar -remove straightenCurvesStraightness; optionVar -remove straightenCurvesPreserveLength;");
}

#[test]
fn scale_curvature() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove scaleCurvatureScale; optionVar -remove scaleCurvatureMaxCurvature;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 3 1 0 -p 4 0 0 -n sk;");
    ok(&mut c, "performScaleCurvature 1; floatSliderGrp -e -v 2 scaleCurvatureScaleControl;");
    ok(&mut c, "select -r sk; performScaleCurvatureCallback scaleCurvatureOptions 1;");
    assert!((y(&mut c, "sk.cv[1]") - 2.0).abs() < 1e-9);
    // The maximum curvature caps how far off the line a CV goes: 0.25 of a line of 4.
    ok(&mut c, "floatSliderGrp -e -v 0.25 scaleCurvatureMaxControl; select -r sk; performScaleCurvatureCallback scaleCurvatureOptions 1;");
    assert!((y(&mut c, "sk.cv[2]") - 1.0).abs() < 1e-9);
    ok(&mut c, "optionVar -fv scaleCurvatureScale 0; select -r sk; performScaleCurvature 0;");
    assert!(y(&mut c, "sk.cv[1]").abs() < 1e-9);
    assert!(c.mel_checked("select -cl; performScaleCurvature 0;").is_err());
    ok(&mut c, "performScaleCurvatureSetup scaleCurvatureOptions 1;");
    ok(&mut c, "optionVar -remove scaleCurvatureScale; optionVar -remove scaleCurvatureMaxCurvature;");
}
