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
