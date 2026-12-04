//! The preload reference editor popup: load, unload and the active-proxy submenu.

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
            (f.len() >= 4 && f[3] == "PreloadReferenceEdMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source PreloadReferenceEdMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_popup_and_proxy_menu_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source PreloadReferenceEdMenu;");
    ok(&mut c, "window preloadWin; columnLayout preloadLayout;");
    ok(&mut c, "PreloadReferenceEdMenu(\"preloadEd\");");
    assert_eq!(ok(&mut c, "popupMenu -exists preloadEdPopup;"), json!(true));
    assert_eq!(ok(&mut c, "popupMenu -query -numberOfItems preloadEdPopup;"), json!(4));
    assert_eq!(ok(&mut c, "menuItem -exists preloadReferenceEdLoadItem;"), json!(true));
    assert_eq!(ok(&mut c, "menuItem -exists preloadReferenceEdUnloadItem;"), json!(true));
    assert_eq!(ok(&mut c, "menuItem -exists preloadReferenceEdProxyMenu;"), json!(true));
    ok(&mut c, "PreloadReferenceEdMenuCommand(\"preloadEd\");");
    ok(&mut c, "PreloadReferenceEdMenu(\"preloadEd\");");
    assert_eq!(ok(&mut c, "popupMenu -query -numberOfItems preloadEdPopup;"), json!(4));
}
