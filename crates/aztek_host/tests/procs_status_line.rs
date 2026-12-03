//! The status line's buttons, masks, make-live menu, quick fields, toggles and refresh procedures.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source statusLine; window statusWin; columnLayout statusForm; menu statusLiveMenu; menu statusMaskPopup; menu statusMakeLiveMenu;");
}

#[test]
fn the_buttons_masks_and_workspace_controls_are_built() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "addCloseButton(\"statusWin\", \"statusForm\", \"statusForm\");");
    assert_eq!(ok(&mut c, "control -exists statusLineCloseButton;"), json!(true));
    ok(&mut c, "addMakeLiveEntries(\"statusLiveMenu\", {\"one\", \"two\"}, 0, 0);");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems statusLiveMenu;"), json!(2));
    ok(&mut c, "createMakeLiveAddRemoveMenu(\"statusMakeLiveMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems statusMakeLiveMenu;"), json!(2));
    ok(&mut c, "createMaskPopup(\"statusMaskPopup\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems statusMaskPopup;"), json!(5));
    ok(&mut c, "onSetCurrentLayout(\"LayoutOne\"); onWorkspaceSelection();");
    assert_eq!(ok(&mut c, "optionVar -q statusLineCurrentLayout;"), json!("LayoutOne"));
}

#[test]
fn quick_fields_modes_and_make_live_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n quickCube; select -r quickCube; textField statusLineInputField;");
    ok(&mut c, "textField -e -text \"quickCube\" statusLineInputField; quickWildcardSelect();");
    ok(&mut c, "quickRename();");
    ok(&mut c, "setQuickFieldMode(\"Select\");");
    assert_eq!(ok(&mut c, "optionVar -q statusLineQuickFieldMode;"), json!("Select"));
    ok(&mut c, "setHierSelectMode(\"object\");");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));
    ok(&mut c, "statusLineSetMakeLive();");
    assert_eq!(ok(&mut c, "size(`makeLive -q`);"), json!(1));
    ok(&mut c, "select -r quickCube; statusLineAddSelToLive(); statusLineRemoveSelFromLive(); statusLineToggleLive();");
    ok(&mut c, "statusLineUpdateMakeLive(); statusLineUpdateInputField(); statusLineUpdateVPPaused();");
    assert_eq!(ok(&mut c, "statusLineVisibilityStateChange(0, \"statusForm\");"), json!(0));
    ok(&mut c, "setEditMode(); symModelingOptionsChangedCB();");
    ok(&mut c, "changeSelectMode(\"-component\");");
    assert_eq!(ok(&mut c, "selectMode -q -component;"), json!(true));
}

#[test]
fn icons_and_masks_refresh() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "checkBox statusLineFileIcons; checkBox statusLineHighlightSelect; checkBox statusLineHistoryIcons; checkBox statusLineInputField;");
    ok(&mut c, "checkBox statusLineIPMButton; checkBox statusLineRenderIcons; checkBox statusLineSelectionSetIcons; checkBox statusLineSelectMaskIcons;");
    ok(&mut c, "checkBox statusLineSelectModeIcons; checkBox statusLineSnapIcons; checkBox statusLineSymmetryIcons; checkBox statusLineChannelsLayersButton;");
    ok(&mut c, "toggleFileIcons(1); toggleHighlightSelectIcon(); toggleHistoryIcons(1); toggleInputField(1); toggleIPMButton(1); toggleRenderIcons(1);");
    ok(&mut c, "toggleSelectionSetIcons(1); toggleSelectMaskIcons(1); toggleSelectModeIcons(1); toggleSnapIcons(1); toggleSymmetryIcons(1); toggleChannelsLayersButtons();");
    ok(&mut c, "updateComponentSelectionMasks(); updateConstructionHistory(); updateHighlightSelectIcon(); updateLockSelectionIcon(); updateMenuMode();");
    ok(&mut c, "updateObjectSelectionMasks(); updateSelectionIcons(\"object\"); updateSelectionModeIcons(); updateSnapMasks(); updateStatusLineRendererSpecificUI(); updateWorkspacesList();");
    ok(&mut c, "menuItem -label \"Mask\" statusLineMask_component_vertex; updateSelectTypeItemState(\"component\", \"vertex\");");
    ok(&mut c, "updateObjectSelectionMasks(); workingMode(\"Modeling\");");
    assert_eq!(ok(&mut c, "optionVar -q statusLineWorkingMenuSet;"), json!("Modeling"));
}
