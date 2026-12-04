//! The shelf tabs: names, selection, direction, tab visibility and menu.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "shelf.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source shelf;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_shelf_state_and_menu_work() {
    let mut c = Core::new(); ok(&mut c, "source shelf;");
    ok(&mut c, "buildShelves();");
    assert_eq!(ok(&mut c, "optionVar -query shelfCount;"), json!(6));
    ok(&mut c, "loadShelf(2); shelfTabChange();");
    assert_eq!(ok(&mut c, "optionVar -query shelfSelected;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -query shelfCurrentName;"), json!("Surfaces"));
    ok(&mut c, "jumpToNamedShelf(\"Animation\");");
    assert_eq!(ok(&mut c, "optionVar -query shelfCurrentName;"), json!("Animation"));
    ok(&mut c, "incrementSelectedShelf(1);");
    assert_eq!(ok(&mut c, "optionVar -query shelfSelected;"), json!(5));
    ok(&mut c, "incrementSelectedShelf(1);");
    assert_eq!(ok(&mut c, "optionVar -query shelfSelected;"), json!(0));
    ok(&mut c, "toggleShelfTabs();");
    assert_eq!(ok(&mut c, "optionVar -query shelfShowTabs;"), json!(0));
    ok(&mut c, "updateShelfLayoutDirection(1);");
    assert_eq!(ok(&mut c, "optionVar -query shelfHorizontal;"), json!(1));
    ok(&mut c, "addShelfSeparator(); shelfTabRefresh();");
    assert_eq!(ok(&mut c, "optionVar -query shelfSeparatorCount;"), json!(1));
    ok(&mut c, "window shelfWin; columnLayout shelfLayout; menu shelfMenu; buildShelfMenu(\"shelfMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems shelfMenu;").as_i64().unwrap() >= 6);
}
