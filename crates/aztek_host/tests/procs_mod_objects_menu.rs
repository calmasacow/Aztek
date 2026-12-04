//! The Modify > Objects menu: the transform tools, the live-object entry, the IK toggle and the update pass.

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
            (f.len() >= 4 && f[3] == "ModObjectsMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source ModObjectsMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_menu_and_update_pass_work() {
    let mut c = Core::new();
    ok(&mut c, "source ModObjectsMenu;");
    ok(&mut c, "window modObjWin; columnLayout modObjLayout; menu modObjectsMenu;");
    ok(&mut c, "ModObjectsMenu(\"modObjectsMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems modObjectsMenu;").as_i64().unwrap() >= 12);
    for item in ["liveItem", "iksolverOnOff", "TypeManipulatorMenuItem", "modObjectsTransformMenu", "modObjectsDefaultManipMenu"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {item};")), json!(true), "{item}");
    }

    ok(&mut c, "polyCube -n modObjCube; select modObjCube;");
    ok(&mut c, "updateModObjectsMenu(\"modObjectsMenu\");");
    assert_eq!(ok(&mut c, "menuItem -query -label liveItem;"), json!("Make Live"));

    ok(&mut c, "makeLive modObjCube; select -clear;");
    ok(&mut c, "updateModObjectsMenu(\"modObjectsMenu\");");
    assert_eq!(ok(&mut c, "menuItem -query -label liveItem;"), json!("Make Not Live"));

    let before = ok(&mut c, "menu -query -numberOfItems modObjectsMenu;");
    ok(&mut c, "ModObjectsMenu(\"modObjectsMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems modObjectsMenu;"), before);
}
