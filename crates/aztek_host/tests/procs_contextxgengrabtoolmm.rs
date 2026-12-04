//! The Grab tool marking menu: its toggles, choices and built menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "contextXGenGrabToolMM.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenGrabToolMM;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_tools_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenGrabToolMM;");
    ok(&mut c, "xgmToggleGrabEnableCollide();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabEnableCollide;"), json!(1));
    ok(&mut c, "xgmToggleGrabEnableRootToTipFalloff();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabEnableRootToTipFalloff;"), json!(1));
    ok(&mut c, "xgmToggleGrabFalloffColor();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabFalloffColor;"), json!(1));
    ok(&mut c, "xgmToggleGrabFilterBackfaces();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabFilterBackfaces;"), json!(1));
    ok(&mut c, "xgmToggleGrabInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabInvertFrozenEffect;"), json!(1));
    ok(&mut c, "xgmToggleGrabLockLength();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabLockLength;"), json!(1));
    ok(&mut c, "xgmToggleGrabPreselectionHighlight();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabPreselectionHighlight;"), json!(1));
    ok(&mut c, "xgmToggleGrabShowFrozen();");
    assert_eq!(ok(&mut c, "optionVar -query xgmToggleGrabShowFrozen;"), json!(1));
    ok(&mut c, "xgmSwitchGrabFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmSwitchGrabFallOffType;"), json!("screen"));
    ok(&mut c, "window grabWin; columnLayout grabLayout;");
    ok(&mut c, "contextXGenGrabToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmGrabToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmGrabToolMM;").as_i64().unwrap() >= 9);
    ok(&mut c, "contextXGenGrabToolMM();");
}
