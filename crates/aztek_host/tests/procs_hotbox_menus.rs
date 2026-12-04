//! The hotbox region menus: the five regions, their entries and rebuilding without leaving old menus behind.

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
            (f.len() >= 4 && f[3] == "HotboxMenus.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source HotboxMenus;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_five_region_menus_are_built_and_rebuilt() {
    let mut c = Core::new();
    ok(&mut c, "source HotboxMenus;");
    ok(&mut c, "window hotboxWin; columnLayout hotboxLayout; global string $gMainWindow = \"hotboxWin\";");
    ok(&mut c, "buildHotboxMenus();");
    for name in ["HotboxNorth1", "HotboxSouth1", "HotboxEast1", "HotboxWest1", "HotboxCenter1"] {
        assert_eq!(ok(&mut c, &format!("menu -exists {name};")), json!(true), "{name}");
        assert!(ok(&mut c, &format!("menu -query -numberOfItems {name};")).as_i64().unwrap() >= 3, "{name}");
    }
    let before = ok(&mut c, "menu -query -numberOfItems HotboxNorth1;");
    ok(&mut c, "buildHotboxMenus();");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems HotboxNorth1;"), before);

    ok(&mut c, "menu hotboxExtraMenu;");
    ok(&mut c, "buildDefaultHotBoxMenu(\"C\", \"hotboxExtraMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems hotboxExtraMenu;").as_i64().unwrap() >= 3);
    let built = ok(&mut c, "menu -query -numberOfItems hotboxExtraMenu;");
    ok(&mut c, "buildDefaultHotBoxMenu(\"C\", \"hotboxExtraMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems hotboxExtraMenu;"), built);
}
