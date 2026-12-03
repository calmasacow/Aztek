//! Curves > Reverse Direction as an action and as a tool: performReverse with reverseCurveToolScript.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

#[test]
fn reverse_curve_procedures() {
    let mut c = Core::new();
    remove(&mut c, &["reverseCurveKeepOriginal", "reverseCurveEuc", "reverseCurveLac", "modelWithToolReverseCurve"]);
    assert_eq!(ok(&mut c, "performReverse 2 \"\";"), json!("reverseCurve -constructionHistory 1 -replaceOriginal 1"));
    assert_eq!(ok(&mut c, "reverseCurveToolScript 2;"), json!("reverseCurve -constructionHistory 1 -replaceOriginal 1"));

    ok(&mut c, "curve -n rv -d 1 -p 0 0 0 -p 4 0 0; select -r rv; reverseCurveToolScript 0;");
    assert_eq!(ok(&mut c, "pointPosition rv.cv[0];"), json!([4.0, 0.0, 0.0]));
    assert_eq!(ok(&mut c, "size(`ls -type reverseCurve`);"), json!(1));

    // Keep originals: a reversed copy, the original untouched.
    ok(&mut c, "performReverse 1 \"\"; checkBoxGrp -e -v1 1 reverseCurveKeepBox; reverseCurveCallback reverseCurveOptions 0 \"\";");
    assert_eq!(ok(&mut c, "performReverse 2 \"\";"), json!("reverseCurve -constructionHistory 1 -replaceOriginal 0"));
    ok(&mut c, "curve -n rk -d 1 -p 0 0 0 -p 2 0 0; select -r rk; performReverse 0 \"\";");
    assert_eq!(ok(&mut c, "pointPosition rk.cv[0];"), json!([0.0, 0.0, 0.0]));
    ok(&mut c, "reverseCurveSetup reverseCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 reverseCurveKeepBox;"), json!(false));

    // As a tool: the preference turns modes 3 and 4 into the tool's option box and the tool.
    ok(&mut c, "optionVar -iv modelWithToolReverseCurve 1; reverseCurveToolScript 4;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("reverseCurveContext"));
    assert_eq!(ok(&mut c, "scriptCtx -q -fcs reverseCurveContext;"), json!("reverseCurveToolScript 0"));
    ok(&mut c, "reverseCurveToolScript 3;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -ex scriptToolExtraWidget;"), json!(true));
    assert!(c.mel_checked("select -cl; performReverse 0 \"\";").is_err());
    remove(&mut c, &["reverseCurveKeepOriginal", "reverseCurveEuc", "reverseCurveLac", "modelWithToolReverseCurve"]);
}
