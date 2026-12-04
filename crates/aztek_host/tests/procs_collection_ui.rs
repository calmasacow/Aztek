//! The collection browser: its list and filter, the sort/reverse/view options, the popup script, the Hypershade
//! mapping and deletion.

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
            (f.len() >= 4 && f[3] == "collectionUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source collectionUI;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_browser_filters_and_lists_sets() {
    let mut c = Core::new();
    ok(&mut c, "source collectionUI;");
    ok(
        &mut c,
        "sets -empty -name collSetAlpha; sets -empty -name collSetBeta; sets -empty -name otherSet;",
    );
    ok(&mut c, "window collWin; formLayout collForm;");
    ok(
        &mut c,
        "string $ui = collectionUI(\"collForm\", \"hyperShadePanel1\");",
    );
    assert_eq!(
        ok(&mut c, "control -exists ($ui + \"List\");"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "collectionUIHypershadeName $ui;"),
        json!("hyperShadePanel1")
    );
    assert_eq!(
        ok(&mut c, "lookupHypershadeName $ui;"),
        json!("hyperShadePanel1")
    );
    assert_eq!(
        ok(&mut c, "hypershadeCollectionUIName \"hyperShadePanel1\";"),
        json!("collectionUI1")
    );
    ok(&mut c, "collectionUISetFilter $ui \"collSet\";");
    assert_eq!(ok(&mut c, "collectionUIFilter $ui;"), json!("collSet"));
    let items = ok(&mut c, "textScrollList -query -allItems ($ui + \"List\");");
    let items = items.as_array().unwrap();
    assert!(items.iter().any(|v| v == "collSetAlpha"));
    assert!(items.iter().any(|v| v == "collSetBeta"));
    assert!(!items.iter().any(|v| v == "otherSet"));
    ok(&mut c, "collectionUIEnableFilter $ui 0;");
    let items = ok(&mut c, "textScrollList -query -allItems ($ui + \"List\");");
    assert!(items.as_array().unwrap().iter().any(|v| v == "otherSet"));
    ok(&mut c, "collectionUIEnableFilter $ui 1;");
}

#[test]
fn the_controls_and_options_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source collectionUI;");
    ok(&mut c, "window collWin2; formLayout collForm2;");
    ok(&mut c, "string $ui = collectionUI(\"collForm2\", \"hs\");");
    let controls = ok(&mut c, "collectionUIFilterControls $ui;");
    assert_eq!(controls.as_array().map(Vec::len), Some(3));
    ok(&mut c, "textField collFilterCustom; button collFilterButtonCustom;");
    ok(
        &mut c,
        "collectionUISetFilterControls $ui \"collFilterCustom\" \"collFilterButtonCustom\";",
    );
    let controls = ok(&mut c, "collectionUIFilterControls $ui;");
    assert_eq!(
        controls,
        json!(["collFilterCustom", "collFilterButtonCustom", "collectionUI1List"])
    );
    ok(
        &mut c,
        "collectionUISetAdvancedFilter $ui \"coll\" 1 {\"collSetAlpha\"};",
    );
    assert_eq!(
        ok(&mut c, "collectionUIAdvancedFilter $ui;"),
        json!("coll")
    );
    assert_eq!(ok(&mut c, "collectionUIIsManaged $ui;"), json!(1));
    ok(&mut c, "collectionUIManage $ui 0;");
    assert_eq!(ok(&mut c, "collectionUIIsManaged $ui;"), json!(0));
    ok(&mut c, "collectionUISetPopupMenuScript $ui \"collPopup\";");
    assert_eq!(
        ok(&mut c, "collectionUIPopupMenuScript $ui;"),
        json!("collPopup")
    );
    ok(&mut c, "registerReverseOption $ui \"reverse\";");
    assert_eq!(
        ok(&mut c, "collectionUIReverseOption $ui;"),
        json!("reverse")
    );
    ok(&mut c, "registerSortOption $ui \"name\";");
    assert_eq!(ok(&mut c, "collectionUISortOption $ui;"), json!("name"));
    ok(&mut c, "registerViewOption $ui \"list\";");
    assert_eq!(ok(&mut c, "collectionUIViewOption $ui;"), json!("list"));
    ok(&mut c, "collectionUIDelete $ui 0;");
    assert_eq!(
        ok(&mut c, "control -exists ($ui + \"List\");"),
        json!(false)
    );
    assert_eq!(
        ok(&mut c, "hypershadeCollectionUIName \"hs\";"),
        json!("")
    );
}
