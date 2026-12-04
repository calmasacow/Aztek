//! The Part tool marking menu: its toggles, choices and built menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "contextXGenPartToolMM.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenPartToolMM;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_tools_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenPartToolMM;");
    ok(&mut c, "xgmTogglePartEnableCollide();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartEnableCollide;"), json!(1));
    ok(&mut c, "xgmTogglePartEnableRootToTipFalloff();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartEnableRootToTipFalloff;"), json!(1));
    ok(&mut c, "xgmTogglePartFalloffColor();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartFalloffColor;"), json!(1));
    ok(&mut c, "xgmTogglePartFilterBackfaces();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartFilterBackfaces;"), json!(1));
    ok(&mut c, "xgmTogglePartInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartInvertFrozenEffect;"), json!(1));
    ok(&mut c, "xgmTogglePartPreselectionHighlight();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartPreselectionHighlight;"), json!(1));
    ok(&mut c, "xgmTogglePartShowFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmTogglePartShowFrozen;"), json!(1));
    ok(&mut c, "xgmSwitchPartAxis(1);");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchPartAxis;"), json!(1));
    ok(&mut c, "xgmSwitchPartFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchPartFallOffType;"), json!("screen"));
    ok(&mut c, "window partWin; columnLayout partLayout;");
    ok(&mut c, "contextXGenPartToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmPartToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmPartToolMM;").as_i64().unwrap() >= 9);
    ok(&mut c, "contextXGenPartToolMM();");
}
