//! The Dope Sheet editor's right-click menu: the popup, its key commands and its Edit, View, Channels and Keys submenus.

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
            (f.len() >= 4 && f[3] == "DopeSheetEdMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source DopeSheetEdMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_popup_and_its_submenus_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source DopeSheetEdMenu;");
    ok(&mut c, "window dopeMenuWin; columnLayout dopeMenuLayout; dopeSheetEditor -stk 1 de;");
    ok(&mut c, "DopeSheetEdMenu(\"de\");");
    assert_eq!(ok(&mut c, "popupMenu -exists dePopup;"), json!(true));

    ok(&mut c, "DopeSheetEdPopulateMenu(\"de\", \"dePopup\");");
    assert!(
        ok(&mut c, "popupMenu -query -numberOfItems dePopup;")
            .as_i64()
            .unwrap()
            >= 12
    );
    for name in ["dopeSheetEditMenu", "dopeSheetViewMenu", "dopeSheetChannelsMenu", "dopeSheetKeysMenu"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {name};")), json!(true), "{name}");
    }

    // The post-menu callback rebuilds the same menu rather than adding a second copy.
    let before = ok(&mut c, "popupMenu -query -numberOfItems dePopup;");
    ok(&mut c, "DopeSheetEdPopulateMenu(\"de\", \"dePopup\");");
    assert_eq!(ok(&mut c, "popupMenu -query -numberOfItems dePopup;"), before);
}
