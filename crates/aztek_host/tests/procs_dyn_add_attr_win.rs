//! The add-attribute window: the name, type and default, adding the attribute and the window rows.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "dynAddAttrWin.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source dynAddAttrWin;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_default_value_is_corrected_for_its_type() {
    let mut c = Core::new();
    ok(&mut c, "source dynAddAttrWin;");
    ok(&mut c, "optionVar -stringValue dynAddAttr_type \"int\"; optionVar -stringValue dynAddAttr_defaultValue \"3.9\";");
    ok(&mut c, "correctDefVal();");
    assert_eq!(
        ok(&mut c, "optionVar -query dynAddAttr_defaultValue;"),
        json!("3")
    );
    ok(&mut c, "optionVar -stringValue dynAddAttr_type \"bool\"; optionVar -stringValue dynAddAttr_defaultValue \"7\"; correctDefVal();");
    assert_eq!(
        ok(&mut c, "optionVar -query dynAddAttr_defaultValue;"),
        json!("0")
    );
}

#[test]
fn adding_an_attribute_adds_it_to_the_selection() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source dynAddAttrWin; polyCube -n daaBox; select -r daaBox;",
    );
    ok(&mut c, "optionVar -stringValue dynAddAttr_longName \"customSize\"; optionVar -stringValue dynAddAttr_niceName \"Custom Size\"; optionVar -stringValue dynAddAttr_type \"float\"; optionVar -stringValue dynAddAttr_defaultValue \"2.5\";");
    assert_eq!(ok(&mut c, "addDAA();"), json!(1));
    assert_eq!(ok(&mut c, "getAttr daaBox.customSize;"), json!(2.5));
    assert_eq!(
        ok(&mut c, "size(getAttrListDAA());").as_i64().unwrap_or(0) > 0,
        true
    );
    ok(
        &mut c,
        "setNodeKeysDAA(\"customSize\", \"daaBox\"); setBlendKeysDAA(\"customSize\", \"daaBox\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query dynAddAttr_nodeKey;"),
        json!("daaBox.customSize")
    );
    ok(&mut c, "resetDAA();");
    assert_eq!(
        ok(&mut c, "optionVar -exists dynAddAttr_longName;"),
        json!(false)
    );
}

#[test]
fn the_window_builds_and_reports() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source dynAddAttrWin; polyCube -n daaBox2; select -r daaBox2;",
    );
    assert_eq!(
        ok(
            &mut c,
            "string $objs[] = {\"daaBox2\"}; dynAddAttrWin($objs);"
        ),
        json!(1)
    );
    assert_eq!(ok(&mut c, "window -exists dynAddAttrWin;"), json!(true));
    ok(
        &mut c,
        "updateNiceOverrideDAA(); updateNiceOverridePoseDAA(); setMinMaxModeDAA(1);",
    );
    ok(&mut c, "textFieldGrp -edit -text \"fromWindow\" daaLongName; optionMenuGrp -edit -value \"bool\" daaTypeMenu; textFieldGrp -edit -text \"1\" daaDefault; okayDAA();");
    assert_eq!(ok(&mut c, "getAttr daaBox2.fromWindow;"), json!(true));
    assert_eq!(ok(&mut c, "window -exists dynAddAttrWin;"), json!(false));
}
