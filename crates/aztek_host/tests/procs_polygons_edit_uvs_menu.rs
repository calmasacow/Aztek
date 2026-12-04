//! The UV editor's Edit UVs menu: the repeatable entries, option boxes, cut/sew group and creator variant.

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
            (f.len() >= 4 && f[3] == "PolygonsEditUVsMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsEditUVsMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_edit_uv_menu_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsEditUVsMenu;");
    ok(&mut c, "window editUVWin; columnLayout editUVLayout; menu editUVMenu;");
    ok(&mut c, "PolygonsEditUVsMenu(\"editUVMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems editUVMenu;").as_i64().unwrap() >= 25);
    for item in ["normalizePolyUVsItem", "unitizePolyUVsItem", "flipUVItem", "rotatePolyUVsUVItem", "mapUVBorderItem", "optimizeUVsItem", "layoutUVsItem", "cutPolyUVsTextureItem", "sewPolyUVsTextureItem", "mergeUVItem", "delPolyUVsTextureItem"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {item};")), json!(true), "{item}");
    }
    let before = ok(&mut c, "menu -query -numberOfItems editUVMenu;");
    ok(&mut c, "PolygonsEditUVsMenu(\"editUVMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems editUVMenu;"), before);
}
