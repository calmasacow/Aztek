//! Curves > Insert Knot and Detach, Surfaces > Insert Isoparms and Detach: performInsertKnot and performDetach with
//! their curve and surface option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if v.starts_with("insertKnot") || v.starts_with("detachCurve") || v.starts_with("detachSurface") {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn insert_knot() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performInsertKnot 2 curve \"\";"),
        json!("insertKnotCurve -constructionHistory 1 -insertBetween 0 -addKnots 1 -numberOfKnots 1 -replaceOriginal 1")
    );
    ok(&mut c, "curve -n ca -d 3 -p 0 0 0 -p 1 0 0 -p 2 0 1 -p 3 0 0; select -r ca.u[0.5]; performInsertKnot 0 curve \"\";");
    assert_eq!(ok(&mut c, "getAttr ca.spans;"), json!(2));
    ok(&mut c, "sphere -n sp; select -r sp.u[1.5]; performInsertKnot 0 surface \"\";");
    assert_eq!(ok(&mut c, "getAttr sp.spansU;"), json!(5));
    assert!(c.mel_checked("select -r ca; performInsertKnot 0 curve \"\";").is_err());

    // The surface option box keeps its own settings.
    ok(&mut c, "performInsertKnot 1 surface \"\"; intFieldGrp -e -v1 2 insertKnotNumberField; insertKnotCallback insertKnotOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q insertKnotSurfaceNumber;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -q insertKnotCurveNumber;"), json!(1));
    ok(&mut c, "insertKnotSetup insertKnotOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intFieldGrp -q -v1 insertKnotNumberField;"), json!(1));
    ok(&mut c, "performInsertKnot 1 curve \"\"; insertKnotCurveCallback insertKnotOptions 0 \"\"; insertKnotCurveSetup insertKnotOptions 1 \"\";");
    ok(&mut c, "insertKnotSurfaceCallback insertKnotOptions 0 \"\"; insertKnotSurfaceSetup insertKnotOptions 1 \"\";");
    clear(&mut c);
}

#[test]
fn detach() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performDetach 2 surface \"\";"),
        json!("detachSurface -constructionHistory 1 -replaceOriginal 1 -keep 1")
    );
    ok(&mut c, "curve -n ca -d 3 -p 0 0 0 -p 1 0 0 -p 2 0 1 -p 3 0 0; select -r ca.u[0.25]; performDetach 0 curve \"\";");
    assert_eq!(count(&mut c, "nurbsCurve"), 2);
    ok(&mut c, "sphere -n sp; select -r sp.v[2]; performDetach 0 surface \"\";");
    assert_eq!(count(&mut c, "nurbsSurface"), 2);

    ok(&mut c, "performDetach 1 curve \"\"; checkBoxGrp -e -v1 1 detachKeepOriginalBox; detachCallback detachOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q detachCurveKeepOriginal;"), json!(1));
    assert_eq!(ok(&mut c, "performDetach 2 curve \"\";"), json!("detachCurve -constructionHistory 1 -replaceOriginal 0 -keep 1"));
    ok(&mut c, "detachSetup detachOptions 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 detachKeepOriginalBox;"), json!(false));
    ok(&mut c, "detachCurveCallback detachOptions 0 \"\"; detachCurveSetup detachOptions 1 \"\";");
    ok(&mut c, "detachSurfaceCallback detachOptions 0 \"\"; detachSurfaceSetup detachOptions 1 \"\";");
    clear(&mut c);
}
