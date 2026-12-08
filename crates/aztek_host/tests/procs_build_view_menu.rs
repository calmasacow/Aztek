//! The view menu: workspace lists, actions, output and z-order menus.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "buildViewMenu.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source buildViewMenu;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_view_menu_and_workspace_lists_work() {
    let mut c = Core::new(); ok(&mut c, "source buildViewMenu;");
    ok(&mut c, "optionVar -stringValue viewWorkspaceNames \"Layout A|Layout B\";");
    ok(&mut c, "window viewWin; menu viewMenu; buildViewMenu(\"viewMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems viewMenu;").as_i64().unwrap() >= 4);
    assert_eq!(ok(&mut c, "optionVar -query viewOutputMenuBuilt;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query viewZorderMenuBuilt;"), json!(1));
    ok(&mut c, "menu viewWorkspaces; optionVar -stringValue viewWorkspaceMenu viewWorkspaces;");
    assert_eq!(ok(&mut c, "buildWorkspaceMenuItems({\"A\", \"B\"}, \"A\", 0);"), json!(2));
    assert_eq!(ok(&mut c, "menu -query -numberOfItems viewWorkspaces;"), json!(2));
    ok(&mut c, "menu viewActions; rebuildWorkspaceActionsList(\"viewActions\", 1, 1);");
    assert!(ok(&mut c, "menu -query -numberOfItems viewActions;").as_i64().unwrap() >= 4);
    ok(&mut c, "menu viewList; rebuildWorkspaceList(\"viewList\", 1, 1);");
    assert!(ok(&mut c, "menu -query -numberOfItems viewList;").as_i64().unwrap() >= 2);
    ok(&mut c, "optionVar -stringValue viewWorkspaceNames \"\";");
    assert_eq!(ok(&mut c, "_viewWorkspaces();"), json!(["Maya Classic"]), "the stored layout keeps the reference name");
    assert_eq!(ok(&mut c, "_viewWorkspaceLabel(\"Maya Classic\");"), json!("Aztek Classic"), "the menu shows the product name");
    assert_eq!(ok(&mut c, "_viewWorkspaceLabel(\"Layout A\");"), json!("Layout A"));
    ok(&mut c, "optionVar -stringValue viewWorkspaceNames \"Layout A|Layout B\";");
    ok(&mut c, "updateWorkspaceDeleteMenu(); updateWorkspaceResetMenu(1);");
    assert_eq!(ok(&mut c, "optionVar -query viewWorkspaceResetUpdates;"), json!(1));
}
