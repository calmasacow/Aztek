//! Surfaces > Square: performSquareSrf with its option box and squareSrfVisibility.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if v.starts_with("squareSurface") {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

#[test]
fn square_surface() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performSquareSrf 2 \"\";"),
        json!("squareSurface -constructionHistory 1 -continuityType1 2 -continuityType2 2 -continuityType3 2 -continuityType4 2 -curveFitCheckpoints 5 -rebuildCurve1 0 -rebuildCurve2 0 -rebuildCurve3 0 -rebuildCurve4 0 -endPointTolerance 0.1 -polygon 0")
    );
    ok(&mut c, "curve -n s1 -d 1 -p 0 0 0 -p 2 0 0; curve -n s2 -d 1 -p 2 0 0 -p 2 0 2; curve -n s3 -d 1 -p 2 0 2 -p 0 0 2; curve -n s4 -d 1 -p 0 0 2 -p 0 0 0;");
    ok(&mut c, "select -r s1 s2 s3 s4; performSquareSrf 0 \"\";");
    assert_eq!(ok(&mut c, "ls -type nurbsSurface;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r s1 s2; performSquareSrf 0 \"\";").is_err());

    ok(&mut c, "performSquareSrf 1 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable squareSurfaceEndPointToleranceControl;"), json!(false));
    ok(&mut c, "squareSrfVisibility squareSurfaceOptions 0 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable squareSurfaceEndPointToleranceControl;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 1 squareSurfaceRebuildControl; squareSurfaceCallback squareSurfaceOptions 0 \"\";");
    assert!(ok(&mut c, "performSquareSrf 2 \"\";").as_str().unwrap().contains("-rebuildCurve4 1"));
    ok(&mut c, "squareSurfaceSetup squareSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 squareSurfaceRebuildControl;"), json!(false));
    clear(&mut c);
}
