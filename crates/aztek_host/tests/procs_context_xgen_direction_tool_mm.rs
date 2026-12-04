//! The direction brush marking menu: its toggles, choices and built menu.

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
            (f.len() >= 4 && f[3] == "contextXGenDirectionToolMM.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenDirectionToolMM;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_toggles_and_menu_work() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenDirectionToolMM;");
    ok(&mut c, "xgmToggleDirectionInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionInvertFrozen;"), json!(1));
    ok(&mut c, "xgmToggleDirectionInvertFrozenEffect();");
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionInvertFrozen;"), json!(0));
    for (cmd, var) in [
        ("xgmToggleDirectionFalloffColor", "xgmDirectionFalloffColor"),
        ("xgmToggleDirectionPreselectionHighlight", "xgmDirectionPreselection"),
        ("xgmToggleDirectionShowFrozen", "xgmDirectionShowFrozen"),
        ("xgmToggleDirectionAlignToSurface", "xgmDirectionAlignToSurface"),
        ("xgmToggleDirectionEnableRootToTipFalloff", "xgmDirectionRootToTip"),
        ("xgmToggleDirectionFilterBackfaces", "xgmDirectionFilterBackfaces"),
    ] {
        ok(&mut c, &format!("{cmd}();"));
        assert_eq!(ok(&mut c, &format!("optionVar -query {var};")), json!(1));
    }
    ok(&mut c, "xgmSwitchDirectionBrushMode(1); xgmSwitchDirectionSelectMode(0); xgmSwitchDirectionFloodMode(2); xgmSwitchDirectionFallOffType(\"screen\");");
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionBrushMode;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionSelectMode;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionFloodMode;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -query xgmDirectionFalloffType;"), json!("screen"));

    ok(&mut c, "window xgmDirectionWin; columnLayout xgmDirectionLayout;");
    ok(&mut c, "contextXGenDirectionToolMM();");
    assert_eq!(ok(&mut c, "popupMenu -exists xgmDirectionToolMM;"), json!(true));
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmDirectionToolMM;").as_i64().unwrap() >= 12);
    ok(&mut c, "contextXGenDirectionToolMM();");
    assert!(ok(&mut c, "popupMenu -query -numberOfItems xgmDirectionToolMM;").as_i64().unwrap() >= 12);
}
