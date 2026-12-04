//! The Clump tool marking menu: its toggles, choices and built menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "contextXGenClumpToolMM.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenClumpToolMM;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_tools_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenClumpToolMM;");
    ok(&mut c, "xgmToggleClumpEnableCollide();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpEnableCollide;"), json!(1));
    ok(&mut c, "xgmToggleClumpFalloffColor();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpFalloffColor;"), json!(1));
    ok(&mut c, "xgmToggleClumpFilterBackfaces();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpFilterBackfaces;"), json!(1));
    ok(&mut c, "xgmToggleClumpInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpInvertFrozenEffect;"), json!(1));
    ok(&mut c, "xgmToggleClumpPreselectionHighlight();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpPreselectionHighlight;"), json!(1));
    ok(&mut c, "xgmToggleClumpPreserveLength();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpPreserveLength;"), json!(1));
    ok(&mut c, "xgmToggleClumpShowFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleClumpShowFrozen;"), json!(1));
    ok(&mut c, "xgmSwitchClumpFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchClumpFallOffType;"), json!("screen"));
    ok(&mut c, "xgmSwitchClumpSelectionMode(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchClumpSelectionMode;"), json!(1));
    ok(&mut c, "window clumpWin; columnLayout clumpLayout;");
    ok(&mut c, "contextXGenClumpToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmClumpToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmClumpToolMM;").as_i64().unwrap() >= 9);
    ok(&mut c, "contextXGenClumpToolMM();");
}
