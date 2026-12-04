//! The hotbox south menu: its eight panel entries and the panel switch that keeps its choice.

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
            (f.len() >= 4 && f[3] == "HotboxSouthMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source HotboxSouthMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_south_entries_and_switch_work() {
    let mut c = Core::new();
    ok(&mut c, "source HotboxSouthMenu;");
    ok(&mut c, "window southWin; columnLayout southLayout; menu southMenu;");
    ok(&mut c, "HotboxSouthMenu(\"southMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems southMenu;"), json!(8));
    assert_eq!(ok(&mut c, "menuItem -query -label hotboxSouthOutlinerItem;"), json!("Outliner"));
    ok(&mut c, "HotboxSouthMenu(\"southMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems southMenu;"), json!(8));

    ok(&mut c, "optionVar -remove hotboxPanelType;");
    ok(&mut c, "switchPanelToType(\"GraphEditor\");");
    assert_eq!(ok(&mut c, "optionVar -query hotboxPanelType;"), json!("GraphEditor"));
    ok(&mut c, "switchPanelToType(\"\");");
    assert_eq!(ok(&mut c, "optionVar -query hotboxPanelType;"), json!("GraphEditor"));
}
