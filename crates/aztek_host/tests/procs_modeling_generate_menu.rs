//! The Modeling > Generate menu: its anchor, the Paint Effects entries and the refresh pass.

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
            (f.len() >= 4 && f[3] == "ModelingGenerateMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source ModelingGenerateMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_menu_and_refresh_work() {
    let mut c = Core::new();
    ok(&mut c, "source ModelingGenerateMenu;");
    ok(&mut c, "window generateWin; columnLayout generateLayout; menu generateMenu;");
    ok(&mut c, "ModelingGenerateMenu(\"generateMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems generateMenu;").as_i64().unwrap() >= 3);
    assert_eq!(ok(&mut c, "menuItem -exists mainGenerateXGenAnchor;"), json!(true));

    let before = ok(&mut c, "menu -query -numberOfItems generateMenu;");
    ok(&mut c, "ModelingGenerateMenu(\"generateMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems generateMenu;"), before);

    // The refresh follows the plug-in state: loaded keeps the entries, absent removes a stale one.
    if ok(&mut c, "menuItem -exists XGenEditorMenuItem;") == json!(true) {
        ok(&mut c, "refreshModelingGenerateMenu();");
        assert_eq!(ok(&mut c, "menuItem -exists XGenEditorMenuItem;"), json!(true));
    } else {
        ok(&mut c, "menuItem -label \"XGen\" XGenEditorMenuItem;");
        ok(&mut c, "refreshModelingGenerateMenu();");
        assert_eq!(ok(&mut c, "menuItem -exists XGenEditorMenuItem;"), json!(false));
    }
}
