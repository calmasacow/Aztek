//! The Visor panel: tabs, content callbacks, the root folder, stamps, menus and the create and rename tab actions.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/visor_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source visorPanel;");
    for name in [
        "addVisorPanel",
        "callRegisteredVisorContentCallback",
        "createVisorPanel",
        "deleteVisorPanel",
        "initVisorPanel",
        "registerVisorContentCallback",
        "removeActiveTab",
        "removeVisorPanel",
        "revertToDefaultTabs",
        "saveStateVisorPanel",
        "useSelectedStamp",
        "useSelectedStampForMode",
        "visorPanel",
        "visorPanelBrushPressCallback",
        "visorPanelBuildContextHelpItems",
        "visorPanelBuildTabOptionsMenu",
        "visorPanelCreateNewTabFinish",
        "visorPanelDiskTabPopupMenu",
        "visorPanelFrameAll",
        "visorPanelFrameSelected",
        "visorPanelMenuCommand",
        "visorPanelName",
        "visorPanelPaintEffectsTabPopupMenu",
        "visorPanelRefreshCreateNewTabWindow",
        "visorPanelRefreshFilteredTabs",
        "visorPanelRefreshRootDirectoryBrowseField",
        "visorPanelRenameTabFinish",
        "visorPanelRootDirectoryBrowse",
        "visorPanelSceneTabPopupMenu",
        "visorPanelSculptStampsPressCallback",
        "visorPanelSculptStampsTabPopupMenu",
        "visorPanelTabs_melToUI",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_panel_tabs_and_state_work() {
    let mut c = Core::new();
    ok(&mut c, "source visorPanel;");
    ok(&mut c, "createVisorPanel(\"visorTestPanel\");");
    assert_eq!(ok(&mut c, "window -exists visorTestPanel;"), json!(true));
    assert_eq!(
        ok(&mut c, "tabLayout -exists visorTestPanelTabLayout;"),
        json!(true)
    );
    assert!(ok(&mut c, "optionVar -query visorTabs_visorTestPanel;")
        .as_str()
        .unwrap()
        .contains("scene"));
    ok(
        &mut c,
        "registerVisorContentCallback(\"scene\", \"visorPanelName\");",
    );
    assert_eq!(
        ok(&mut c, "callRegisteredVisorContentCallback(\"scene\");"),
        json!("Visor")
    );
    assert_eq!(ok(&mut c, "visorPanelName();"), json!("Visor"));
    ok(&mut c, "useSelectedStamp(\"/tmp/stamp.iff\");");
    assert_eq!(
        ok(&mut c, "optionVar -query visorSelectedStamp;"),
        json!("/tmp/stamp.iff")
    );
    ok(
        &mut c,
        "useSelectedStampForMode(\"/tmp/stamp2.iff\", \"sculpt\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query visorSelectedStampMode;"),
        json!("sculpt")
    );
    ok(
        &mut c,
        "visorPanelBrushPressCallback(\"\", \"/tmp/brush.iff\");",
    );
    ok(
        &mut c,
        "visorPanelSculptStampsPressCallback(\"\", \"/tmp/sculpt.iff\");",
    );
    let state = ok(&mut c, "saveStateVisorPanel(\"visorTestPanel\");");
    assert!(state.as_str().unwrap().contains("visorTestPanel"));
}

#[test]
fn tabs_are_added_renamed_removed_and_reset() {
    let mut c = Core::new();
    ok(&mut c, "source visorPanel;");
    ok(&mut c, "createVisorPanel(\"visorTabPanel\");");
    ok(
        &mut c,
        "window visorCreateTabWindow; textField visorNewTabNameField;",
    );
    ok(
        &mut c,
        "textField -edit -text \"myTab\" visorNewTabNameField;",
    );
    ok(
        &mut c,
        "visorPanelCreateNewTabFinish(\"visorTabPanel\", 1);",
    );
    assert!(ok(&mut c, "optionVar -query visorTabs_visorTabPanel;")
        .as_str()
        .unwrap()
        .contains("myTab"));
    ok(
        &mut c,
        "window visorRenameTabWindow; textField visorRenameTabField;",
    );
    ok(
        &mut c,
        "textField -edit -text \"renamed\" visorRenameTabField;",
    );
    ok(&mut c, "visorPanelRenameTabFinish(\"visorTabPanel\");");
    assert!(ok(&mut c, "optionVar -query visorTabs_visorTabPanel;")
        .as_str()
        .unwrap()
        .contains("renamed"));
    ok(&mut c, "removeActiveTab(\"visorTabPanel\");");
    ok(&mut c, "revertToDefaultTabs(\"visorTabPanel\");");
    assert!(ok(&mut c, "optionVar -query visorTabs_visorTabPanel;")
        .as_str()
        .unwrap()
        .contains("scene"));
    ok(
        &mut c,
        "visorPanelRefreshFilteredTabs(\"visorTabPanel\", \"disk\");",
    );
    ok(
        &mut c,
        "removeVisorPanel(\"visorTabPanel\"); deleteVisorPanel(\"visorTabPanel\");",
    );
}

#[test]
fn the_menus_browse_and_frame_actions_answer() {
    let mut c = Core::new();
    ok(&mut c, "source visorPanel;");
    ok(&mut c, "createVisorPanel(\"visorMenuPanel\");");
    ok(&mut c, "window visorMenuWin; columnLayout visorMenuLayout;");
    for menu in [
        "visorOptionsMenu",
        "visorDiskMenu",
        "visorPaintMenu",
        "visorSceneMenu",
        "visorSculptMenu",
        "visorHelpMenu",
    ] {
        ok(&mut c, &format!("menu {menu};"));
    }
    ok(
        &mut c,
        "visorPanelBuildTabOptionsMenu(\"visorMenuPanel\", \"visorOptionsMenu\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems visorOptionsMenu;")
            .as_i64()
            .unwrap()
            >= 4
    );
    ok(
        &mut c,
        "visorPanelDiskTabPopupMenu(\"visorMenuPanel\", \"\", \"visorDiskMenu\");",
    );
    ok(
        &mut c,
        "visorPanelPaintEffectsTabPopupMenu(\"visorMenuPanel\", \"\", \"visorPaintMenu\");",
    );
    ok(
        &mut c,
        "visorPanelSceneTabPopupMenu(\"visorMenuPanel\", \"\", \"visorSceneMenu\");",
    );
    ok(
        &mut c,
        "visorPanelSculptStampsTabPopupMenu(\"visorMenuPanel\", \"\", \"visorSculptMenu\");",
    );
    ok(
        &mut c,
        "visorPanelBuildContextHelpItems(\"visorHelp\", \"visorHelpMenu\");",
    );
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems visorHelpMenu;"),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "visorPanelRefreshRootDirectoryBrowseField(\"/tmp\", \"folder\");"
        ),
        json!(1)
    );
    ok(
        &mut c,
        "visorPanelMenuCommand(\"visorMenuPanel\", \"defaults\");",
    );
    ok(
        &mut c,
        "visorPanelMenuCommand(\"visorMenuPanel\", \"removeTab\");",
    );
    ok(
        &mut c,
        "visorPanelMenuCommand(\"visorMenuPanel\", \"newTab\");",
    );
    ok(
        &mut c,
        "visorPanelMenuCommand(\"visorMenuPanel\", \"frameAll\");",
    );
    ok(
        &mut c,
        "visorPanelMenuCommand(\"visorMenuPanel\", \"frameSelected\");",
    );
    ok(
        &mut c,
        "visorPanelFrameAll(\"visorMenuPanel\"); visorPanelFrameSelected(\"visorMenuPanel\");",
    );
    ok(&mut c, "visorPanelRefreshCreateNewTabWindow();");
    assert_eq!(
        ok(&mut c, "visorPanelTabs_melToUI(\"paintEffects\");"),
        json!("Paint Effects")
    );
    ok(
        &mut c,
        "visorPanel(\"visorMenuPanel\"); initVisorPanel(\"visorMenuPanel\");",
    );
}
