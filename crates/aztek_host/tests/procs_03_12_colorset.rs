//! createEmptyColorSet with its Setup and Callback, onto performCreateColorSet.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn empty_color_set() {
    let mut c = Core::new();
    for v in ["createColorSetName", "createColorSetClamped", "createColorSetRepresentation"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "polyCube -n cs; select -r cs; createEmptyColorSet 0;");
    assert_eq!(ok(&mut c, "polyColorSet -q -allColorSets cs;"), json!(["colorSet1"]));
    ok(&mut c, "createEmptyColorSet 1; textFieldGrp -e -text dirt createColorSetNameField; createEmptyColorSetCallback createColorSetOptions;");
    assert_eq!(ok(&mut c, "polyColorSet -q -allColorSets cs;"), json!(["colorSet1", "dirt"]));
    ok(&mut c, "createEmptyColorSetSetup createColorSetOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text createColorSetNameField;"), json!("colorSet1"));
    for v in ["createColorSetName", "createColorSetClamped", "createColorSetRepresentation"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
