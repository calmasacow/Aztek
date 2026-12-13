//! The model panel menu helpers: looking along an axis, clearing the Show menus, the isolate-select auto-add list and
//! the playblast Show menu check states.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn looking_along_an_axis_moves_the_camera() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu;");
    let panel = ok(&mut c, "getPanel -type \"modelPanel\";").as_array().unwrap()[0].as_str().unwrap().to_string();
    let camera = ok(&mut c, &format!("getCamerafromViewport(\"{panel}\");"));
    assert_ne!(camera, json!(""));
    let before = ok(&mut c, &format!("camera -q -rotation {camera};"));
    ok(&mut c, &format!("viewAlongAxis(\"{panel}\", \"X\");"));
    let after = ok(&mut c, &format!("camera -q -rotation {camera};"));
    assert_ne!(before, after);
}

#[test]
fn the_show_menus_are_cleared() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu; window cpmWin; menu cpmShow; menuItem -label \"One\";");
    ok(&mut c, "global string $gModelPanelShowMenus[]; $gModelPanelShowMenus = {\"cpmShow\"};");
    ok(&mut c, "rebuildShowMenu();");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems cpmShow;"), json!(0));
}

#[test]
fn the_isolate_select_auto_add_setting_is_kept_per_editor() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu;");
    assert_eq!(ok(&mut c, "isolateSelectAutoAdd(\"cpmPanelA\");"), json!(1));
    assert_eq!(ok(&mut c, "isolateSelectAutoAdd(\"cpmPanelB\");"), json!(1));
    ok(&mut c, "setIsolateSelectAutoAdd(\"cpmPanelA\", 0);");
    assert_eq!(ok(&mut c, "isolateSelectAutoAdd(\"cpmPanelA\");"), json!(0));
    assert_eq!(ok(&mut c, "isolateSelectAutoAdd(\"cpmPanelB\");"), json!(1));
}

#[test]
fn the_playblast_defaults_are_installed() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu;");
    ok(&mut c, "optionVar -remove playblastShowControllers; optionVar -remove playblastOverrideViewport;");
    ok(&mut c, "initPlayblastDisplaySettings();");
    assert_eq!(ok(&mut c, "optionVar -q playblastShowControllers;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q playblastOverrideViewport;"), json!(0));
}

#[test]
fn showing_all_playblast_objects_sets_the_options_and_menus() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu; window pbWin; menu pbMenu; menuItem -label \"Controllers\" showControllersItemPB; menuItem -label \"Curves\" showNurbsCurvesItemPB; menuItem -label \"Surfaces\" showNurbsSurfacesItemPB; menuItem -label \"CVs\" showNurbsCVsItemPB; menuItem -label \"Hulls\" showNurbsHullsItemPB; menuItem -label \"Polymeshes\" showPolymeshesItemPB; menuItem -label \"Hold Outs\" showHoldOutsItemPB; menuItem -label \"Selection\" showSelectionItemPB;");
    ok(&mut c, "global string $gPbDisplayMenus[]; $gPbDisplayMenus = {\"pbMenu\"};");
    ok(&mut c, "optionVar -intValue playblastShowControllers 1;");
    ok(&mut c, "showAllPlayblastObjects(0);");
    assert_eq!(ok(&mut c, "optionVar -q playblastShowControllers;"), json!(0));
    assert_eq!(ok(&mut c, "menuItem -q -checkBox (\"pbMenu|showControllersItemPB\");"), json!(false));
}

#[test]
fn the_override_toggle_checks_the_first_item_and_enables_the_rest() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu; window pbToggleWin; menu pbToggleMenu; menuItem -label \"Override\" pbOverrideItem; menuItem -label \"Controllers\" pbControllersItem;");
    ok(&mut c, "global string $gPbDisplayMenus[]; $gPbDisplayMenus = {\"pbToggleMenu\"};");
    ok(&mut c, "optionVar -intValue playblastOverrideViewport 1;");
    ok(&mut c, "playblastOverrideToggledUpdate();");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox (\"pbToggleMenu|pbOverrideItem\");"), json!(true));
    assert_eq!(ok(&mut c, "menuItem -q -enable (\"pbToggleMenu|pbControllersItem\");"), json!(true));

    ok(&mut c, "optionVar -intValue playblastOverrideViewport 0; playblastOverrideToggledUpdate();");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox (\"pbToggleMenu|pbOverrideItem\");"), json!(false));
    assert_eq!(ok(&mut c, "menuItem -q -enable (\"pbToggleMenu|pbControllersItem\");"), json!(false));
}

#[test]
fn one_playblast_option_updates_its_menu_check() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu; window pbOneWin; menu pbOneMenu; menuItem -label \"Controllers\" pbOneControllers;");
    ok(&mut c, "global string $gPbDisplayMenus[]; $gPbDisplayMenus = {\"pbOneMenu\"};");
    ok(&mut c, "optionVar -intValue playblastShowControllers 1; updatePlayblastMenus(\"playblastShowControllers\", \"pbOneControllers\");");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox (\"pbOneMenu|pbOneControllers\");"), json!(true));
    ok(&mut c, "optionVar -intValue playblastShowControllers 0; updatePlayblastMenus(\"playblastShowControllers\", \"pbOneControllers\");");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox (\"pbOneMenu|pbOneControllers\");"), json!(false));
}

#[test]
fn the_model_panel_menus_build_their_items() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu; window cmpWin; columnLayout cmpCol; menu cmpRenderer; menu cmpShading; menu cmpShow; menu cmpLighting; menu cmpCamera; menu cmpIsolate; menu cmpExtra;");
    ok(&mut c, "buildRendererMenu(\"cmpRenderer\", \"modelPanel4\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems cmpRenderer;"), json!(2));
    ok(&mut c, "updateShadingMenu(\"cmpShading\", \"modelPanel4\");");
    assert!(ok(&mut c, "menu -q -numberOfItems cmpShading;").as_i64().unwrap() >= 6);
    ok(&mut c, "updateShowMenu(\"cmpShow\", \"modelPanel4\", \"modelPanel4\", \"\");");
    assert!(ok(&mut c, "menu -q -numberOfItems cmpShow;").as_i64().unwrap() >= 10);
    ok(&mut c, "updateLightingMenu(\"cmpLighting\", \"modelPanel4\");");
    assert!(ok(&mut c, "menu -q -numberOfItems cmpLighting;").as_i64().unwrap() >= 6);
    ok(&mut c, "updateCameraMenu(\"cmpCamera\", \"modelPanel4\", \"\", 0);");
    assert!(ok(&mut c, "menu -q -numberOfItems cmpCamera;").as_i64().unwrap() >= 1);
    ok(&mut c, "updateIsolateMenu(\"cmpIsolate\", \"modelPanel4\", \"modelPanel4\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems cmpIsolate;"), json!(4));
    ok(&mut c, "createModelPanelMenu(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "optionVar -q modelPanelMenuCreated_modelPanel4;"), json!(1));
    ok(&mut c, "createModelPanelMenuDoIt(\"cmpExtra\", \"\", {\"One\", \"Two\"}, {\"Three\"}, {\"print \\\"three\\\";\"});");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems cmpExtra;"), json!(3));
}

#[test]
fn the_model_panel_switches_and_boxes_work() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu;");
    let before = ok(&mut c, "modelEditor -q -da modelPanel4;");
    ok(&mut c, "switchDisplayMode();");
    assert_ne!(ok(&mut c, "modelEditor -q -da modelPanel4;"), before);

    assert_eq!(ok(&mut c, "isCameraLocked(\"modelPanel4\");"), json!(0));
    ok(&mut c, "changeCameraLockStatus(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "isCameraLocked(\"modelPanel4\");"), json!(1));
    ok(&mut c, "changeCameraLockStatus(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "isCameraLocked(\"modelPanel4\");"), json!(0));

    ok(&mut c, "postModelEditorSelectCamera(\"persp\", \"modelPanel4\", 0); postModelEditorViewMenuCmd(\"\", \"modelPanel4\", \"Shape\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q modelPanelView_modelPanel4;"), json!("Shape"));
    ok(&mut c, "postModelEditorViewMenuCmd_Old(\"\", \"modelPanel4\", \"Object\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q modelPanelView_modelPanel4;"), json!("Object"));

    ok(&mut c, "setLineWidth(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "optionVar -exists modelPanelLineWidth_modelPanel4;"), json!(true));
    ok(&mut c, "lineWidthReset(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "abs(`optionVar -q modelPanelLineWidth` - 1.0) < 0.001;"), json!(1));
    ok(&mut c, "displayLineWidthOptionBox(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "window -exists modelPanelLineWidthWindow;"), json!(true));
    ok(&mut c, "displayTexturedOptionBox(\"modelPanel4\");");
    assert_eq!(ok(&mut c, "window -exists modelPanelTexturedWindow;"), json!(true));
    ok(&mut c, "deleteUI -window modelPanelLineWidthWindow; deleteUI -window modelPanelTexturedWindow;");

    ok(&mut c, "toggleInteractiveShading(1, \"modelPanel4\");");
    assert_eq!(ok(&mut c, "optionVar -q modelPanelInteractiveShading_modelPanel4;"), json!(1));
    ok(&mut c, "togglePrimTransparencySorting(1, \"modelPanel4\");");
    assert_eq!(ok(&mut c, "optionVar -q modelPanelSortTransparency_modelPanel4;"), json!(1));
    ok(&mut c, "togglePlayblastMenuItem(\"PluginObjects\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q playblastMenu_PluginObjects;"), json!(1));

    ok(&mut c, "global string $gPbDisplayMenus[]; $gPbDisplayMenus = {\"pbMenus\"}; window pbWin; menu pbMenus; updatePlayblastPluginMenus();");
    assert_eq!(ok(&mut c, "optionVar -q playblastPluginMenusUpdated;"), json!(1));

    ok(&mut c, "updateAllModelEditorsToShadingSetting(\"\", \"modelPanel4\");");
    assert_ne!(ok(&mut c, "optionVar -q modelPanelShading;"), json!(""));
    ok(&mut c, "refreshModelPanelMenu(\"persp\");");
    assert!(ok(&mut c, "optionVar -q modelPanelMenusRefreshed;").as_i64().unwrap() >= 1);

    ok(&mut c, "polyCube -n cmpBox; select -r cmpBox; isolateSelectAutoAdd(\"modelPanel4\"); modelEditor -e -viewSelected true modelPanel4; isolateSelectAddObject(\"cmpBox\"); isolateSelectAutoAddCallback();");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/create_model_panel_menu.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_auto_add_job_watches_a_live_isolated_view() {
    let mut c = Core::new();
    ok(&mut c, "source createModelPanelMenu;");
    ok(&mut c, "global int $gIsolateSelectAutoAddScriptJob; $gIsolateSelectAutoAddScriptJob = -1;");
    ok(&mut c, "setIsolateSelectAutoAdd(\"modelPanel4\", 1); modelEditor -e -viewSelected true modelPanel4;");
    ok(&mut c, "updateIsolateSelectAutoAddScriptJob();");
    let job = ok(&mut c, "global int $gIsolateSelectAutoAddScriptJob; $gIsolateSelectAutoAddScriptJob;");
    assert!(job.as_i64().unwrap() > 0, "the job is created with a live isolated view: {job:?}");

    ok(&mut c, "polyCube -n cmpLive; select -r cmpLive;");
    ok(&mut c, "isolateSelectAddObject(\"cmpLive\"); isolateSelectAutoAddCallback();");
    assert_eq!(ok(&mut c, "modelEditor -q -viewSelected modelPanel4;"), json!(true));

    ok(&mut c, "setIsolateSelectAutoAdd(\"modelPanel4\", 0); updateIsolateSelectAutoAddScriptJob();");
    let job = ok(&mut c, "global int $gIsolateSelectAutoAddScriptJob; $gIsolateSelectAutoAddScriptJob;");
    assert!(job.as_i64().unwrap() < 0, "the job is gone once no view wants it: {job:?}");
}
