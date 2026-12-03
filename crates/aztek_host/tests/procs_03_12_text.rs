//! Create > Type as curves: performtextCurves with its option box.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn text_curves() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove textCurvesText; optionVar -remove textCurvesFont;");
    assert_eq!(ok(&mut c, "performtextCurves 2;"), json!("textCurves -font \"Times New Roman\" -text \"Aztek\""));
    ok(&mut c, "performtextCurves 0;");
    assert_eq!(ok(&mut c, "ls -type makeTextCurves;").as_array().unwrap().len(), 1);

    ok(&mut c, "performtextCurves 1; textFieldGrp -e -text \"A \\\"b\\\"\" textCurvesTextControl; textCurvesCallback textCurvesOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q textCurvesText;"), json!("A \"b\""));
    assert_eq!(ok(&mut c, "performtextCurves 2;"), json!("textCurves -font \"Times New Roman\" -text \"A \\\"b\\\"\""));
    ok(&mut c, "performtextCurves 0;");
    ok(&mut c, "textCurvesSetup textCurvesOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text textCurvesTextControl;"), json!("Aztek"));
    ok(&mut c, "optionVar -remove textCurvesText; optionVar -remove textCurvesFont;");
}
