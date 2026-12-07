//! The object set Attribute Editor page: the member colour, the Outliner switch and the layout.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "AEobjectSetNoScroll.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEobjectSetNoScroll;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_member_colour_is_read_and_written() {
    let mut c = Core::new();
    ok(&mut c, "source AEobjectSetNoScroll;");
    ok(&mut c, "addAttr -ln memberWireframeColor -at long defaultObjectSet; setAttr defaultObjectSet.memberWireframeColor -1;");
    ok(&mut c, "window setWin; columnLayout setCol;");
    ok(&mut c, "AEsetColorNew(\"defaultObjectSet.memberWireframeColor\");");
    assert_eq!(ok(&mut c, "intField -exists AEobjectSetColorField;"), json!(true));
    assert_eq!(ok(&mut c, "checkBox -exists AEobjectSetColorCheck;"), json!(true));
    ok(&mut c, "intField -edit -value 7 AEobjectSetColorField;");
    ok(&mut c, "changeSetColor(\"defaultObjectSet.memberWireframeColor\");");
    assert_eq!(ok(&mut c, "getAttr defaultObjectSet.memberWireframeColor;"), json!(7));
    assert_eq!(ok(&mut c, "checkSetCheckBox(\"defaultObjectSet.memberWireframeColor\");"), json!(1));
    ok(&mut c, "AEsetColorReplace(\"defaultObjectSet.memberWireframeColor\");");
    ok(&mut c, "setAttr defaultObjectSet.memberWireframeColor -1; updateSetWireframeColor(\"defaultObjectSet.memberWireframeColor\");");
    assert_eq!(ok(&mut c, "checkSetCheckBox(\"defaultObjectSet.memberWireframeColor\");"), json!(0));
}

#[test]
fn the_outliner_switch_is_kept() {
    let mut c = Core::new();
    ok(&mut c, "source AEobjectSetNoScroll;");
    ok(&mut c, "window setWin2; columnLayout setCol2;");
    ok(&mut c, "AEobjectSetHiddenInOutlinerNew(\"defaultObjectSet\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEobjectSetHiddenCheck;"), json!(true));
    ok(&mut c, "checkBox -edit -value true AEobjectSetHiddenCheck;");
    ok(&mut c, "AEobjectSetHiddenInOutlinerReplace(\"defaultObjectSet\");");
    assert_eq!(ok(&mut c, "optionVar -query AEobjectSetHidden_defaultObjectSet;"), json!(1));
    ok(&mut c, "AEobjectSetCommonRefreshOutliners();");
}

#[test]
fn the_page_is_laid_out_without_a_scroll() {
    let mut c = Core::new();
    ok(&mut c, "source AEobjectSetNoScroll;");
    ok(&mut c, "window setWin3; columnLayout setCol3; AEobjectSetNoScroll(\"defaultObjectSet\");");
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Object Set Attributes"), "{titles:?}");
}
