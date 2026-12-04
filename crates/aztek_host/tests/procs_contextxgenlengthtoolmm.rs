//! The Length tool marking menu: its toggles, choices and built menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "contextXGenLengthToolMM.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenLengthToolMM;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_tools_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenLengthToolMM;");
    ok(&mut c, "xgmToggleLengthEnableRootToTipFalloff();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthEnableRootToTipFalloff;"), json!(1));
    ok(&mut c, "xgmToggleLengthFalloffColor();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthFalloffColor;"), json!(1));
    ok(&mut c, "xgmToggleLengthFilterBackfaces();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthFilterBackfaces;"), json!(1));
    ok(&mut c, "xgmToggleLengthInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthInvertFrozenEffect;"), json!(1));
    ok(&mut c, "xgmToggleLengthPreselectionHighlight();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthPreselectionHighlight;"), json!(1));
    ok(&mut c, "xgmToggleLengthShowFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleLengthShowFrozen;"), json!(1));
    ok(&mut c, "xgmSwitchLengthFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchLengthFallOffType;"), json!("screen"));
    ok(&mut c, "xgmSwitchLengthOperation(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchLengthOperation;"), json!(1));
    ok(&mut c, "xgmSwitchLengthSelectionMode(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchLengthSelectionMode;"), json!(1));
    ok(&mut c, "window lengthWin; columnLayout lengthLayout;");
    ok(&mut c, "contextXGenLengthToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmLengthToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmLengthToolMM;").as_i64().unwrap() >= 9);
    ok(&mut c, "contextXGenLengthToolMM();");
}
