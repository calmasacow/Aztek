//! The rendering relationship panel: its editor pair, the Mode, Edit and List menus, the menu bar switch, the fallback
//! light list when the host has no rendering relation editor, and the saved state string.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn truthy(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool() == Some(true) || v.as_i64() == Some(1)
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source rendRelPanel;");
    ok(&mut c, "global string $gMainPane;");
    ok(&mut c, "window -widthHeight 500 400 -title \"RRP Test\"; columnLayout -adjustableColumn true; $gMainPane = `paneLayout`;");
    c
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/rend_rel_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"rendRelPanel.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn the_panel_pairs_an_outliner_and_a_list() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "rendRelPanel(\"rrPanel1\");");
    assert!(truthy(&mut c, "scriptedPanel -q -exists rrPanel1;"));
    assert_eq!(text(&mut c, "scriptedPanel -q -type rrPanel1;"), "rendRelPanel");
    ok(&mut c, "string $bar = `scriptedPanel -q -control rrPanel1`;");
    // The fallback list carries a light when one exists.
    ok(&mut c, "if (!`objExists keyLight1`) pointLight -name keyLight1;");
    // The panel type's create callback has already made the editors.
    assert!(truthy(&mut c, "outlinerEditor -exists rrPanel1OutlineEd;"));
    ok(&mut c, "addRendRelPanel(\"rrPanel1\");");
    assert!(truthy(&mut c, "textScrollList -exists rrPanel1RendRelEdList;"));
    assert!(truthy(&mut c, "frameLayout -exists rreFrameLayout;"));
    assert!(truthy(&mut c, "paneLayout -exists rrePaneLayout;"));
}

#[test]
fn the_menus_choose_the_mode_and_the_list() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $ed = \"rrMenuRendRelEd\";");
    ok(&mut c, "menu -label \"Mode\" -tearOff true rrModeMenu;");
    ok(&mut c, "menu -label \"Edit\" rrEditMenu;");
    ok(&mut c, "menu -label \"List\" rrListMenu;");
    ok(&mut c, "buildRRPmodeMenu($ed, \"rrModeMenu\");");
    ok(&mut c, "buildRRPeditMenu($ed, \"rrEditMenu\");");
    ok(&mut c, "buildRRPlistMenu($ed, \"rrListMenu\");");
    assert_eq!(int(&mut c, "menu -q -numberOfItems rrModeMenu;"), 2);
    assert_eq!(int(&mut c, "menu -q -numberOfItems rrEditMenu;"), 4);
    assert_eq!(int(&mut c, "menu -q -numberOfItems rrListMenu;"), 4);
    // Building again does not add a second copy of the items.
    ok(&mut c, "buildRRPmodeMenu($ed, \"rrModeMenu\"); buildRRPeditMenu($ed, \"rrEditMenu\"); buildRRPlistMenu($ed, \"rrListMenu\");");
    assert_eq!(int(&mut c, "menu -q -numberOfItems rrModeMenu;"), 2);
    // The mode command keeps the fallback state and the radios follow it.
    ok(&mut c, "menuItem -edit -radioButton false ($ed + \"lightListsItem\");");
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"shadingListsItem\")`);");
    assert_eq!(text(&mut c, "optionVar -query rendRelPanelMode;"), "shadingLists");
    ok(&mut c, "buildRRPmodeMenu($ed, \"rrModeMenu\");");
    assert!(truthy(&mut c, &format!("menuItem -q -radioButton ($ed + \"shadingListsItem\");")));
    // Multiple selection and all shading groups flip their checks.
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"multiSelectionItem\")`);");
    assert_eq!(int(&mut c, "optionVar -query rendRelPanelSingleSelection;"), 0);
    ok(&mut c, "buildRRPlistMenu($ed, \"rrListMenu\");");
    assert!(truthy(&mut c, "menuItem -q -radioButton ($ed + \"multiSelectionItem\");"));
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"allShadingGroupsItem\")`);");
    assert_eq!(int(&mut c, "optionVar -query rendRelPanelAllShadingGroups;"), 1);
}

#[test]
fn the_edit_menu_makes_a_shading_group() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $ed = \"rrEditRendRelEd\"; menu -label \"Edit\" rrEdit2;");
    ok(&mut c, "buildRRPeditMenu($ed, \"rrEdit2\");");
    let before = int(&mut c, "size(`ls -type shadingEngine`);");
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"createSGitem\")`);");
    assert!(int(&mut c, "size(`ls -type shadingEngine`);") > before);
    // The add and remove items record the fallback action instead of calling the missing editor.
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"addItem\")`);");
    assert_eq!(text(&mut c, "optionVar -query rendRelPanelLastEdit;"), "add");
    ok(&mut c, "eval(`menuItem -q -command ($ed + \"removeItem\")`);");
    assert_eq!(text(&mut c, "optionVar -query rendRelPanelLastEdit;"), "remove");
}

#[test]
fn the_menu_bar_and_saved_state_follow_the_panel() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $bar = `menuBarLayout`;");
    ok(&mut c, "showRendRelPanelMenu(0, $bar);");
    assert_eq!(int(&mut c, "optionVar -query showRendRelPanelMenu;"), 0);
    ok(&mut c, "showRendRelPanelMenu(1, $bar);");
    assert_eq!(int(&mut c, "optionVar -query showRendRelPanelMenu;"), 1);
    // The state string names both editors and keeps the mode choices.
    ok(&mut c, "string $ed = \"rrStateRendRelEd\";");
    ok(&mut c, "buildRRPmodeMenu($ed, `menu -label \"M\" rrStateMenu`);");
    let state = text(&mut c, "saveStateRendRelPanel(\"rrState\");");
    assert!(state.contains("OutlineEd"), "{state}");
    assert!(state.contains("RendRelEd"), "{state}");
    assert!(state.contains("rendRelPanelMode"), "{state}");
}

#[test]
fn the_panel_removes_and_deletes_its_editors() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "createRendRelPanel(\"rrGone\"); addRendRelPanel(\"rrGone\");");
    ok(&mut c, "removeRendRelPanel(\"rrGone\");");
    ok(&mut c, "deleteRendRelPanel(\"rrGone\");");
    assert!(!truthy(&mut c, "outlinerEditor -exists rrGoneOutlineEd;"));
    assert!(!truthy(&mut c, "textScrollList -exists rrGoneRendRelEdList;"));
    // The plain layout form makes the same pair.
    ok(&mut c, "addToRREpanel(\"rrPlain\");");
    assert!(truthy(&mut c, "textScrollList -exists renderingRelEditor;"));
}

#[test]
fn batch_run() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    run_batch_script();
}
