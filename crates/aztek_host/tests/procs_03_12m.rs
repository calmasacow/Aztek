//! UV and colour set perform procedures: performCreateUVSet, performCopyCurrentUVSet and performCreateColorSet with
//! their option boxes, and performDeleteCurrentUVSet.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "createUVSetName", "copyUVSetName", "createColorSetName", "createColorSetClamped", "createColorSetRepresentation",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn uv_set_procedures() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performCreateUVSet(\"1\", {\"2\"}, \"\");"), json!("polyUVSet -create -uvSet \"uvSet1\""));
    assert_eq!(ok(&mut c, "performCreateUVSet(\"1\", {\"2\"}, \"named\");"), json!("polyUVSet -create -uvSet \"named\""));
    assert!(c.mel_checked("select -cl; performCreateUVSet(\"1\", {\"0\"}, \"\");").is_err());

    ok(&mut c, "polyCube -n us; select -r us; performCreateUVSet(\"1\", {\"0\"}, \"\");");
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets us;"), json!(["map1", "uvSet1"]));

    ok(&mut c, "performCopyCurrentUVSet(\"1\", {\"1\"}, \"\"); textFieldGrp -e -tx \"copied\" copyUVSetNameField;");
    ok(&mut c, "select -r us; performCopyCurrentUVSetCallback copyUVSetOptions 1 \"select -cl\";");
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets us;"), json!(["map1", "uvSet1", "copied"]));
    assert_eq!(ok(&mut c, "size(`ls -sl`);"), json!(0));
    ok(&mut c, "performCopyCurrentUVSetSetup copyUVSetOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -tx copyUVSetNameField;"), json!("uvSet1"));

    ok(&mut c, "polyUVSet -currentUVSet -uvSet \"copied\" us; select -r us;");
    assert_eq!(ok(&mut c, "performDeleteCurrentUVSet 0;"), json!("polyUVSet -delete"));
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets us;"), json!(["map1", "uvSet1"]));
    // A mesh's only set stays.
    ok(&mut c, "polyCube -n solo; select -r solo; performDeleteCurrentUVSet 0;");
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets solo;"), json!(["map1"]));
    clear(&mut c);
}

#[test]
fn color_set_procedure() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performCreateColorSet(\"1\", {\"2\"}, \"\");"),
        json!("polyColorSet -create -colorSet \"colorSet1\" -clamped 0 -representation RGBA")
    );
    ok(&mut c, "performCreateColorSet(\"1\", {\"1\"}, \"\"); textFieldGrp -e -tx \"tint\" createColorSetNameField; radioButtonGrp -e -sl 2 createColorSetRepresentationRadio;");
    ok(&mut c, "polyCube -n cs; select -r cs; performCreateColorSetCallback createColorSetOptions 1 \"\";");
    assert_eq!(ok(&mut c, "polyColorSet -q -allColorSets cs;"), json!(["tint"]));
    assert_eq!(
        ok(&mut c, "performCreateColorSet(\"1\", {\"2\"}, \"\");"),
        json!("polyColorSet -create -colorSet \"tint\" -clamped 0 -representation RGB")
    );
    ok(&mut c, "performCreateColorSetSetup createColorSetOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl createColorSetRepresentationRadio;"), json!(3));
    clear(&mut c);
}
