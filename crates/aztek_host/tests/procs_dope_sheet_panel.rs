//! The Dope Sheet panel: editor creation, menus, hierarchy state and saved panel state.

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
            (f.len() >= 4 && f[3] == "dopeSheetPanel.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source dopeSheetPanel;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_panel_editors_and_menus_work() {
    let mut c = Core::new();
    ok(&mut c, "source dopeSheetPanel;");
    ok(&mut c, "window dspWin; columnLayout dspLayout;");
    ok(&mut c, "createDopeSheetPanel(\"dsp\");");
    assert_eq!(ok(&mut c, "dopeSheetEditor -exists dspDopeSheetEd;"), json!(true));
    ok(&mut c, "addDopeSheetPanel(\"dsp\");");
    assert_eq!(ok(&mut c, "optionVar -query dopeSheetPanelName;"), json!("dsp"));

    ok(&mut c, "menu dspView; buildDopeSheetEdViewMenu(\"dspDopeSheetEd\", \"dspView\");");
    assert!(ok(&mut c, "menu -query -numberOfItems dspView;").as_i64().unwrap() >= 5);
    ok(&mut c, "menu dspKeys; buildDopeSheetEdKeysMenu(\"dspOutlineEd\", \"dspDopeSheetEd\", \"dspKeys\");");
    assert!(ok(&mut c, "menu -query -numberOfItems dspKeys;").as_i64().unwrap() >= 8);
    ok(&mut c, "menu dspHelp; buildDopeSheetContextHelpItems(\"dsp\", \"dspHelp\");");
    assert_eq!(ok(&mut c, "menuItem -exists dspHelpItem;"), json!(true));

    ok(&mut c, "setHierarchyBelow(1, \"dspDopeSheetEd\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query dopeSheetHierarchyBelow;"), json!(1));
    let state = ok(&mut c, "saveStateDopeSheetPanel(\"dsp\");");
    assert!(state.as_str().unwrap().contains("dsp"));
    ok(&mut c, "dopeSheetUpdateToolButtons(\"\", \"\", \"\", \"\", \"\");");
    ok(&mut c, "setDopeSheetOutlinerPaneSize(\"dspLayout\");");
    ok(&mut c, "removeDopeSheetPanel(\"dsp\"); deleteDopeSheetPanel(\"dsp\");");
    assert_eq!(ok(&mut c, "dopeSheetEditor -exists dspDopeSheetEd;"), json!(false));
}
