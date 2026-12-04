//! The Freeze tool marking menu: its toggles, choices and built menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "contextXGenFreezeToolMM.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenFreezeToolMM;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_tools_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenFreezeToolMM;");
    ok(&mut c, "xgmInvertFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmInvertFrozen;"), json!(1));
    ok(&mut c, "xgmToggleFreezeFilterBackfaces();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleFreezeFilterBackfaces;"), json!(1));
    ok(&mut c, "xgmToggleFreezePreselectionHighlight();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleFreezePreselectionHighlight;"), json!(1));
    ok(&mut c, "xgmToggleFreezeShowFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleFreezeShowFrozen;"), json!(1));
    ok(&mut c, "xgmToggleFreezeUnfreeze();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleFreezeUnfreeze;"), json!(1));
    ok(&mut c, "xgmUnfreezeAll();");
    assert_eq!(ok(&mut c, "optionVar -query xgmUnfreezeAll;"), json!(1));
    ok(&mut c, "xgmSwitchFreezeBrushMode(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchFreezeBrushMode;"), json!(1));
    ok(&mut c, "xgmSwitchFreezeFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchFreezeFallOffType;"), json!("screen"));
    ok(&mut c, "xgmSwitchFreezeOperation(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchFreezeOperation;"), json!(1));
    ok(&mut c, "window freezeWin; columnLayout freezeLayout;");
    ok(&mut c, "contextXGenFreezeToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmFreezeToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmFreezeToolMM;").as_i64().unwrap() >= 9);
    ok(&mut c, "contextXGenFreezeToolMM();");
}
