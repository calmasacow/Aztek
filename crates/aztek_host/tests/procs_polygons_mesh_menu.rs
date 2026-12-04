//! The Modeling > Mesh menu: the Boolean, remesh, transfer, cleanup and proxy groups.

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
            (f.len() >= 4 && f[3] == "PolygonsMeshMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsMeshMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_mesh_menu_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source PolygonsMeshMenu;");
    ok(&mut c, "window meshMenuWin; columnLayout meshMenuLayout; menu meshMenu;");
    ok(&mut c, "PolygonsMeshMenu(\"meshMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems meshMenu;").as_i64().unwrap() >= 35);
    for item in ["booleanUnionItem", "combineItem", "separateItem", "reductionItem", "remeshItem", "triangulateItem", "mirrorItem", "polygonCopyItem", "transferAttributesItem", "transferVertexOrderMenuItem", "cleanupItem", "smoothProxyItem"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {item};")), json!(true), "{item}");
    }
    let before = ok(&mut c, "menu -query -numberOfItems meshMenu;");
    ok(&mut c, "PolygonsMeshMenu(\"meshMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems meshMenu;"), before);
}
