//! The dynamic-attribute rename window: fields, callbacks and rename state.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "dynRenameAttrWin.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source dynRenameAttrWin;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_rename_window_keeps_its_state() {
    let mut c = Core::new(); ok(&mut c, "source dynRenameAttrWin;");
    assert_eq!(ok(&mut c, "dynRenameAttrWin({\"obj1\", \"obj2\"});"), json!(1));
    assert_eq!(ok(&mut c, "window -exists dynRenameAttrWindow;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -query dynRenameObjects;"), json!("obj1 obj2"));
    ok(&mut c, "dynRenameMinCheckChanged(1, \"min\"); dynRenameMaxCheckChanged(1, \"max\");");
    assert_eq!(ok(&mut c, "optionVar -query dynRenameMinAttr;"), json!("min"));
    ok(&mut c, "dynRenameUpdateMinMax(\"value\");");
    assert_eq!(ok(&mut c, "optionVar -query dynRenameMaxAttr;"), json!("valueMax"));
    ok(&mut c, "listSelectionDRA(); textField -edit -text \"newName\" dynRenameNameField; renameDRA(); renameNiceDRA(); updateRenameUI(); resetDRA(); confirmCloseDRA();");
    assert_eq!(ok(&mut c, "optionVar -query dynRenameNewName;"), json!(""));
    assert_eq!(ok(&mut c, "optionVar -query dynRenameNiceName;"), json!("newName"));
    assert_eq!(ok(&mut c, "optionVar -query dynRenameWindowOpen;"), json!(0));
}
