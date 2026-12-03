//! Curves > Rebuild and Surfaces > Rebuild: performRebuildCurve and performRebuildSurface with their option boxes,
//! presets and the Set procedures that take every setting, and the Rebuild Curve option box's parts
//! (rebuildCurveSetOptionVars, rebuildCurveAddOptions, rebuildCurveSetup, rebuildCurveVisibility, rebuildCurveCallback).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if v.starts_with("rebuildCurve") || v.starts_with("rebuildSurface") {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

#[test]
fn rebuild_curve() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performRebuildCurve 2 \"\";"),
        json!("rebuildCurve -constructionHistory 1 -replaceOriginal 1 -rebuildType 0 -endKnots 0 -keepRange 1 -keepControlPoints 0 -keepEndPoints 1 -keepTangents 0 -spans 4 -degree 3 -tolerance 0.01")
    );
    ok(&mut c, "curve -n rc -d 3 -p 0 0 0 -p 1 0 1 -p 2 0 -1 -p 3 0 0; select -r rc; performRebuildCurve 0 \"\";");
    assert_eq!(ok(&mut c, "getAttr rc.spans;"), json!(4));

    // Every setting given: 8 spans, degree 1.
    ok(&mut c, "select -r rc; performRebuildCurveSet 1 1 0 0.01 8 1 0 1 0 1 0 1 0.01;");
    assert_eq!(ok(&mut c, "getAttr rc.spans;"), json!(8));
    assert_eq!(ok(&mut c, "getAttr rc.degree;"), json!(1));
    assert!(c.mel_checked("select -cl; performRebuildCurvePreset;").is_err());

    // The option box: 6 spans, then the preset uses it.
    ok(&mut c, "performRebuildCurve 1 \"\"; intSliderGrp -e -v 6 rebuildCurveSpansSlider; rebuildCurveCallback rebuildCurveOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q rebuildCurveSpans;"), json!(6));
    ok(&mut c, "select -r rc; performRebuildCurvePreset;");
    assert_eq!(ok(&mut c, "getAttr rc.spans;"), json!(6));

    // Reduce: no spans, the tolerance field without the global one.
    ok(&mut c, "rebuildCurveVisibility rebuildCurveOptions 0 1 0 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -enable rebuildCurveSpansSlider;"), json!(false));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable rebuildCurveToleranceField;"), json!(true));
    ok(&mut c, "rebuildCurveVisibility rebuildCurveOptions 1 0 1 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -enable rebuildCurveSpansSlider;"), json!(false));

    ok(&mut c, "rebuildCurveSetupLocal rebuildCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v rebuildCurveSpansSlider;"), json!(4));
    ok(&mut c, "rebuildCurveSetup rebuildCurveOptions 0; rebuildCurveSetOptionVars 1;");

    // The parts build an option box of their own anywhere.
    ok(&mut c, "window rcw; columnLayout rcCol; rebuildCurveAddOptions rcCol 0;");
    assert_eq!(ok(&mut c, "columnLayout -q -numberOfChildren rcCol;"), json!(10));
    ok(&mut c, "window rcw2; columnLayout rcCol2; rebuildCurveAddOptions rcCol2 1;");
    assert_eq!(ok(&mut c, "columnLayout -q -numberOfChildren rcCol2;"), json!(11));
    clear(&mut c);
}

#[test]
fn rebuild_surface() {
    let mut c = Core::new();
    clear(&mut c);
    assert!(ok(&mut c, "performRebuildSurface 2 \"\";").as_str().unwrap().starts_with(
        "rebuildSurface -constructionHistory 1 -replaceOriginal 1 -rebuildType 0 -endKnots 0 -keepRange 1 -keepControlPoints 0 -keepCorners 0 -spansU 4 -degreeU 3 -spansV 4 -degreeV 3 "
    ));
    ok(&mut c, "nurbsPlane -n rs -u 2 -v 2; select -r rs; performRebuildSurface 0 \"\";");
    assert_eq!(ok(&mut c, "getAttr rs.spansU;"), json!(4));
    ok(&mut c, "select -r rs; performRebuildSurfaceSet 1 1 0 0.01 3 5 3 3 0 1 0 0 2 1 0.01 0 0;");
    assert_eq!(ok(&mut c, "getAttr rs.spansU;"), json!(3));
    assert_eq!(ok(&mut c, "getAttr rs.spansV;"), json!(5));

    ok(&mut c, "performRebuildSurface 1 \"\"; intFieldGrp -e -v1 6 -v2 2 rebuildSurfaceSpansFields; rebuildSurfaceCallback rebuildSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "getAttr rs.spansU;"), json!(6));
    assert_eq!(ok(&mut c, "getAttr rs.spansV;"), json!(2));
    ok(&mut c, "rebuildSurfaceVisibility rebuildSurfaceOptions 1 2 0 0;");
    assert_eq!(ok(&mut c, "intFieldGrp -q -enable rebuildSurfaceSpansFields;"), json!(false));
    ok(&mut c, "rebuildSurfaceSetup rebuildSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intFieldGrp -q -v1 rebuildSurfaceSpansFields;"), json!(4));
    ok(&mut c, "select -r rs; performRebuildSurfacePreset;");
    assert!(c.mel_checked("select -cl; performRebuildSurfacePreset;").is_err());
    clear(&mut c);
}

#[test]
fn filter_expand_finds_surfaces() {
    let mut c = Core::new();
    ok(&mut c, "nurbsPlane -n fs; polyCube -n fm; group -n fg fs; select -r fg fm;");
    assert_eq!(ok(&mut c, "filterExpand -sm 10;"), json!(["fs"]));
    ok(&mut c, "select -r fs;");
    assert_eq!(ok(&mut c, "filterExpand -sm 10;"), json!(["fs"]));
    assert_eq!(ok(&mut c, "filterExpand -sm 12;"), json!([]));
}
