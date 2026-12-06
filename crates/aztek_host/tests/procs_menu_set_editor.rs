//! The Menu Set Editor: the set and menu lists, adding and removing menus, and the list state.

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
            (f.len() >= 4 && f[3] == "menuSetEditor.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn scene(c: &mut Core) -> String {
    ok(c, "window msMain; menu -label \"AlphaMenu\" msAlpha; menuItem -label \"One\"; menu -label \"BetaMenu\" msBeta; menuItem -label \"Two\";");
    ok(c, "global string $gMainWindow; $gMainWindow = \"msMain\";");
    let set = ok(c, "menuSet -label \"TestSetA\";").as_str().unwrap().to_string();
    ok(c, "menuSet -label \"TestSetB\";");
    set
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source menuSetEditor;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_editor_lists_sets_and_menus_and_moves_one() {
    let mut c = Core::new();
    ok(&mut c, "source menuSetEditor;");
    let set = scene(&mut c);
    ok(&mut c, "menuSetEditor();");
    assert_eq!(ok(&mut c, "window -exists menuSetEditorWindow;"), json!(true));
    let sets = ok(&mut c, "textScrollList -query -allItems tslMenuSets;");
    assert!(sets.as_array().unwrap().iter().any(|v| v == "TestSetA"), "{sets}");
    ok(&mut c, "textScrollList -edit -selectItem \"TestSetA\" tslMenuSets; rebuildMenusList();");
    let menus = ok(&mut c, "textScrollList -query -allItems tslAllMenus;");
    assert!(menus.as_array().unwrap().iter().any(|v| v == "AlphaMenu"), "{menus}");
    ok(&mut c, "textScrollList -edit -selectItem \"AlphaMenu\" tslAllMenus; addMenusToMenuSet();");
    assert_eq!(
        ok(&mut c, &format!("menuSet -query -menuArray {set};")),
        json!(["msMain|msAlpha"])
    );
    ok(&mut c, "textScrollList -edit -selectItem \"TestSetA\" tslMenuSets; textScrollList -edit -selectItem \"AlphaMenu\" tslMenus; removeMenusFromMenuSet();");
    assert_eq!(
        ok(&mut c, &format!("menuSet -query -menuArray {set};")),
        json!([])
    );
    ok(&mut c, "updateCurrentWorkingMode(); updateMenuSetsMenuItems(); updateMenusMenuItems(); updateAllMenusMenuItems();");
    assert!(ok(&mut c, "isLastMenuInAllMenuSets(\"TestSetA\");").is_i64());
    ok(&mut c, "revertToDefaultMenuSets(); deleteUI -window menuSetEditorWindow; deleteUI -window msMain;");
}

#[test]
fn the_drag_callbacks_answer() {
    let mut c = Core::new();
    ok(&mut c, "source menuSetEditor;");
    scene(&mut c);
    ok(&mut c, "menuSetEditor();");
    assert_eq!(
        ok(&mut c, "menuSetEditorDragCB(\"tslAllMenus\", 0, 0, 0);"),
        json!([])
    );
    assert_eq!(
        ok(&mut c, "menuSetEditorDropRectCB(\"tslMenus\", 0, 0);"),
        json!([0, 0, 100, 20])
    );
    ok(&mut c, "menuSetEditorDropCB(\"tslAllMenus\", \"tslMenus\", {\"AlphaMenu\"}, 0, 0, 1);");
    ok(&mut c, "deleteUI -window menuSetEditorWindow; deleteUI -window msMain;");
}

#[test]
fn the_help_and_name_checks_work() {
    let mut c = Core::new();
    ok(&mut c, "source menuSetEditor;");
    scene(&mut c);
    ok(&mut c, "window msHelpWin; menu msHelpMenu; buildMenuSetsEditorContextHelpItems(\"ms\", \"msHelpMenu\");");
    assert_eq!(ok(&mut c, "menuItem -exists msHelp;"), json!(true));
    assert!(ok(&mut c, "isLastMenuInAllMenuSets(\"TestSetA\");").is_i64());
    ok(&mut c, "deleteUI -window msHelpWin; deleteUI -window msMain;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/menu_set_editor.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
