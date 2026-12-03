//! The Node Editor panel: lifecycle, options, tabs, menus, graph actions and state.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn panel_options_tabs_and_menus() {
    let mut c = Core::new();
    ok(&mut c, "source nodeEditorPanel; nodeEditorPanel \"neTest\";");
    assert_eq!(ok(&mut c, "window -exists neTestWindow;"), json!(true));
    assert_eq!(ok(&mut c, "nodeEditor -exists neTestNodeEditorEd;"), json!(true));
    assert!(!ok(&mut c, "getPrimaryNodeEditor();").as_str().unwrap().is_empty());

    ok(&mut c, "nodeEdIntOption \"neTestNodeEditorEd\" \"traversalDepthLimit\" 3;");
    assert_eq!(int(&mut c, "nodeEditor -q -traversalDepthLimit neTestNodeEditorEd;"), 3);
    ok(&mut c, "nodeEdSetTraversalDepth \"neTestNodeEditorEd\" 2; nodeEdIncreaseTraversalDepth \"neTestNodeEditorEd\"; nodeEdReduceTraversalDepth \"neTestNodeEditorEd\";");
    ok(&mut c, "nodeEdTraversalDepthLimit \"neTestNodeEditorEd\" \"set\" \"5\";");
    assert_eq!(int(&mut c, "nodeEditor -q -traversalDepthLimit neTestNodeEditorEd;"), 5);

    ok(&mut c, "nodeEdShowShapes \"neTestNodeEditorEd\" 1 1;");
    assert_eq!(ok(&mut c, "nodeEditor -q -showShapes neTestNodeEditorEd;"), json!(true));
    ok(&mut c, "nodeEdToggleOption \"neTestNodeEditorEd\" \"showTransforms\";");
    ok(&mut c, "nodeEdToggleTitleMode \"neTestNodeEditorEd\";");
    assert!(ok(&mut c, "nodeEditor -q -nodeTitleMode neTestNodeEditorEd;").as_str().unwrap() != "");
    ok(&mut c, "nodeEdToggleSyncSelection \"neTestNodeEditorEd\"; nodeEdFrameLayout \"neTestNodeEditorEd\"; nodeEdLayout \"neTestNodeEditorEd\";");

    ok(&mut c, "nodeEdCreateTab \"neTestNodeEditorEd\"; nodeEdRenameTab \"neTestNodeEditorEd\";");
    assert_eq!(int(&mut c, "size($gNodeEdTabs);"), 1);
    ok(&mut c, "nodeEdCloseTab \"neTestNodeEditorEd\";");
    assert_eq!(int(&mut c, "size($gNodeEdTabs);"), 0);

    ok(&mut c, "popupMenu neMenu; nodeEdBuildPanelMenus \"neTestNodeEditorEd\";");
    ok(&mut c, "menu -q -numberOfItems neMenu;");
    ok(&mut c, "string $m = `nodeEdCreateDisplayMarkingMenu(\"neTestNodeEditorEd\", \"neDisplay\")`;");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems neDisplay;"), 6);
    assert_eq!(int(&mut c, "nodeEdShowDisplayMarkingMenu \"neTestNodeEditorEd\" \"neDisplay\";"), 1);
    assert!(ok(&mut c, "nodeEdSaveStateCallback(\"neTest\");").as_str().unwrap().starts_with("neTest:"));
    assert!(ok(&mut c, "nodeEdLockImage(\"neTestNodeEditorEd\");").as_str().unwrap().contains("nodeEd"));
    assert!(ok(&mut c, "nodeEdSyncImage(\"neTestNodeEditorEd\");").as_str().unwrap().contains("nodeEd"));

    ok(&mut c, "polyCube -n box; select -r box; nodeEdAddSelected \"neTestNodeEditorEd\"; nodeEdAddOnCreate \"neTestNodeEditorEd\"; nodeEdClearAll \"neTestNodeEditorEd\";");
    ok(&mut c, "nodeEdCopy; nodeEdCut; nodeEdPaste;");
    assert!(ok(&mut c, "nodeEdCreateNodeCommand(\"transform\");").as_str().unwrap().contains("transform"));
    ok(&mut c, "nodeEditorToggleBookmarkIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleDepthTraversalIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleDisplayIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleFilterUI 1 \"neTestNodeEditorEd\"; nodeEditorToggleGridIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleLayoutIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleLodIcons 1 \"neTestNodeEditorEd\"; nodeEditorToggleRegraphIcons 1 \"neTestNodeEditorEd\";");
    ok(&mut c, "nodeEditorToggleCreateNode \"neTest\"; nodeEdToggleCreateNode; nodeEdToggleLockUnlock \"neTestNodeEditorEd\"; nodeEdToggleCreateNode();");
    ok(&mut c, "nodeEdKeyPressCommand \"neTestNodeEditorEd\" \"f\"; nodeEdKeyReleaseCommand \"neTestNodeEditorEd\" \"f\"; nodeEdRenderSwatches \"neTestNodeEditorEd\";");
    ok(&mut c, "nodeEdSyncControls \"neTestNodeEditorEd\"; nodeEdSyncMenu \"neTestNodeEditorEd\" \"neSyncMenu\"; nodeEdSyncShapeMenuState \"neTestNodeEditorEd\"; nodeEdUpdateUIByTab \"neTestNodeEditorEd\" \"neMenu\";");
    ok(&mut c, "popupMenu neHelp; nodeEdBuildContextHelpItems \"ne\" \"neHelp\";");
    ok(&mut c, "nodeEdInitCallback \"neTest\"; nodeEdAddCallback \"neTest\"; nodeEdCreateCallback \"neTest\"; nodeEdSaveStateCallback \"neTest\"; nodeEdRemoveCallback \"neTest\"; nodeEdDeleteCallback \"neTest\";");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/node_editor_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
