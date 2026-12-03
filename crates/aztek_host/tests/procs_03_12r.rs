//! Curves > Duplicate Surface Curves, Offset and Open/Close, Surfaces > Revolve and Planar: performDuplicateCurve,
//! performOffsetCurve, performCloseCurve, performRevolve and performPlanarTrim with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if ["duplicateCurve", "offsetCurve", "closeCurve", "revolve", "planarTrim"].iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn commands_from_the_defaults() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performOffsetCurve 2 \"\";"),
        json!("offsetCurve -constructionHistory 1 -range 0 -distance 1 -connectBreaks 2 -stitch 1 -cutLoop 0 -cutRadius 0 -subdivisionDensity 5 -tolerance 0.01")
    );
    assert_eq!(
        ok(&mut c, "performRevolve 2 \"\";"),
        json!("revolve -constructionHistory 1 -range 0 -useLocalPivot 1 -axisX 0 -axisY 1 -axisZ 0 -startSweep 0 -endSweep 360 -degree 3 -sections 8 -polygon 0")
    );
    assert_eq!(ok(&mut c, "performDuplicateCurve 2 \"\";"), json!("duplicateCurve -constructionHistory 1 -range 0 -local 0"));
    assert_eq!(
        ok(&mut c, "performPlanarTrim 2 \"\";"),
        json!("planarSrf -constructionHistory 1 -range 0 -keepOutside 0 -degree 3 -tolerance 0.01 -polygon 0")
    );
    assert_eq!(
        ok(&mut c, "performCloseCurve 2 \"\";"),
        json!("closeCurve -constructionHistory 1 -replaceOriginal 1 -preserveShape 1 -blendBias 0.5 -blendKnotInsertion 0 -parameter 0.1")
    );
    for p in ["performOffsetCurve", "performRevolve", "performDuplicateCurve", "performPlanarTrim", "performCloseCurve"] {
        assert!(c.mel_checked(&format!("select -cl; {p} 0 \"\";")).is_err(), "{p} with nothing selected");
    }
    clear(&mut c);
}

#[test]
fn curves_run() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "curve -n cv1 -d 3 -p 0 0 0 -p 1 0 2 -p 2 0 -1 -p 3 0 3 -p 4 0 0;");
    let before = count(&mut c, "nurbsCurve");
    ok(&mut c, "select -r cv1; performOffsetCurve 0 \"\";");
    assert_eq!(count(&mut c, "nurbsCurve"), before + 1);

    ok(&mut c, "select -r cv1; performRevolve 0 \"\";");
    assert_eq!(count(&mut c, "nurbsSurface"), 1);

    ok(&mut c, "select -r cv1; performCloseCurve 0 \"\";");
    assert_eq!(ok(&mut c, "getAttr cv1.form;"), json!(2));

    ok(&mut c, "circle -n cc -nr 0 1 0; select -r cc; performPlanarTrim 0 \"\";");
    assert_eq!(count(&mut c, "nurbsSurface"), 2);

    ok(&mut c, "sphere -n ss; select -r ss.v[0.5]; performDuplicateCurve 0 \"\";");
    assert!(count(&mut c, "nurbsCurve") > before + 1);
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "performOffsetCurve 1 \"\"; floatFieldGrp -e -v1 2.5 offsetCurveDistanceControl; offsetCurveCallback offsetCurveOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q offsetCurveDistance;"), json!(2.5));
    ok(&mut c, "offsetCurveSetup offsetCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 offsetCurveDistanceControl;"), json!(1.0));

    ok(&mut c, "performRevolve 1 \"\"; intFieldGrp -e -v1 4 revolveSectionsControl; revolveCallback revolveOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q revolveSections;"), json!(4));

    ok(&mut c, "performCloseCurve 1 \"\"; closeCurveVisibility closeCurveOptions 1 0;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable closeCurveBlendBiasControl;"), json!(false));
    ok(&mut c, "closeCurveVisibility closeCurveOptions 2 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable closeCurveParameterControl;"), json!(true));

    for (p, l) in [("DuplicateCurve", "duplicateCurve"), ("PlanarTrim", "planarTrim")] {
        ok(&mut c, &format!("perform{p} 1 \"\"; {l}Callback {l}Options 0 \"\"; {l}Setup {l}Options 1 \"\";"));
    }
    clear(&mut c);
}
