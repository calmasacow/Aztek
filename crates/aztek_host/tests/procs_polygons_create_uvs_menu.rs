//! The UV editor's Create UVs menu: the projection entries, the UV-set entries and the creator variant.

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
            (f.len() >= 4 && f[3] == "PolygonsCreateUVsMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsCreateUVsMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_create_uv_menu_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsCreateUVsMenu;");
    ok(&mut c, "window createUVWin; columnLayout createUVLayout; menu createUVMenu;");
    ok(&mut c, "PolygonsCreateUVsMenu(\"createUVMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems createUVMenu;").as_i64().unwrap() >= 12);
    for item in ["planarMappingItem", "cylindricMappingItem", "sphericMappingItem", "cameraProjectionItem", "contourMappingItem", "createUVSetItem", "copyCurrentUVSet", "setCurrentUVSet", "renameCurrentUVSet", "deleteCurrentUVSet", "toggleCreateShaderItem"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {item};")), json!(true), "{item}");
    }
    let before = ok(&mut c, "menu -query -numberOfItems createUVMenu;");
    ok(&mut c, "PolygonsCreateUVsMenu(\"createUVMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems createUVMenu;"), before);

    ok(&mut c, "deleteUI createUVMenu; menu creatorUVMenu;");
    ok(&mut c, "PolygonsCreateTextureMenu(\"creatorUVMenu\", 1, \"ls -selection\");");
    assert!(ok(&mut c, "menu -query -numberOfItems creatorUVMenu;").as_i64().unwrap() >= 10);
}
