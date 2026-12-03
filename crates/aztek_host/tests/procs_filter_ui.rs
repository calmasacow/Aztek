//! The object and attribute filter UI: fields, menus, saved filters, status controls and the save/delete windows.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source filterUI; window filterWin; columnLayout filterParent;");
    ok(c, "itemFilter -byType \"mesh\" meshFilter; itemFilterAttr -byName \"tx\" txFilter;");
    ok(c, "filterUICreateField(\"view\", \"filterParent\"); filterUICreateMenu(\"view\", \"filterParent\");");
    ok(c, "checkBox viewFilterStatus;");
}

#[test]
fn fields_menus_and_selection_are_handled() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "filterUIAttachField(\"view\", \"viewFilterField\");"), json!(1));
    ok(&mut c, "textField -e -text \"cube*\" viewFilterField;");
    assert_eq!(ok(&mut c, "filterUIHandleField(\"view\", \"viewFilterField\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUIGetMenu(\"view\");"), json!("viewFilterMenu"));
    assert_eq!(ok(&mut c, "filterUIGetObjectMenu(\"viewFilterMenu\");"), json!("viewFilterMenuObject"));
    assert_eq!(ok(&mut c, "filterUIGetPopupMenu(\"view\");"), json!("viewFilterPopup"));
    assert_eq!(ok(&mut c, "filterUIAttachFilterStatusControl(\"view\", \"viewFilterStatus\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUIHandleObjectFilterMenuItem(\"view\", \"viewFilterMenu\", \"meshFilter\", \"\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUIHandleAttributeFilterMenuItem(\"view\", \"viewFilterMenu\", \"txFilter\", \"\");"), json!(1));
    assert!(ok(&mut c, "filterUIHandleSelectAllObjectFilters(\"view\", \"viewFilterMenu\", \"all\", 1);").as_i64().unwrap() >= 1);
    assert!(ok(&mut c, "filterUIHandleSelectAllAttributeFilters(\"view\", \"viewFilterMenu\", \"all\", 1);").as_i64().unwrap() >= 1);
    assert_eq!(ok(&mut c, "filterUIInvertFilter(\"view\", \"meshFilter\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUISetImplicitFilterNoApply(\"view\", \"meshFilter\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUISetImplicitFilter(\"view\", \"meshFilter\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUISetRelatedFiltersProcedure(\"view\", \"aProc\");"), json!(1));
    assert_eq!(ok(&mut c, "filterUISetRelatedAttrFiltersProcedure(\"view\", \"bProc\");"), json!(1));
    ok(&mut c, "filterUIShowFilterMenu(\"view\", \"viewFilterMenu\"); filterUIShowObjectFilterMenu(\"view\", \"viewFilterMenu\"); filterUIShowAttributeFilterMenu(\"view\", \"viewFilterMenu\");");
    ok(&mut c, "polyCube -n filtCube; select -r filtCube; filterUIFilterSelection(\"view\", \"saveItem\"); filterUIUpdateFilterSelection(\"view\", {\"filtCube\"}, {\"tx\"});");
    ok(&mut c, "filterUISetDefaultOptions(\"view\", \"viewFilterMenu\", {\"one\", \"two\"});");
    ok(&mut c, "filterUIClearField(\"view\"); filterUIClearFilter(\"view\"); filterUIClearNonMenuFilter(\"view\"); filterUIClearFilterStatusControl(\"view\"); filterUIClearMenu(\"view\"); filterUIClearPopupMenu(\"view\");");
    ok(&mut c, "filterUIDeleteFilterMenu();");
}

#[test]
fn save_and_delete_windows_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "filterUIShowSaveFilterWindow(\"view\", \"saveItem\");");
    ok(&mut c, "textFieldGrp -e -text \"myObjectFilter\" filterUIObjectNameField; textFieldGrp -e -text \"myAttributeFilter\" filterUIAttributeNameField;");
    ok(&mut c, "checkBoxGrp -e -v1 1 filterUIObjectSaveCheckBox; checkBoxGrp -e -v1 1 filterUIAttributeSaveCheckBox;");
    ok(&mut c, "filterUISaveFilter(\"view\", \"filterUISaveWindow\", \"filterUISaveButton\", \"filterUIObjectSaveCheckBox\", \"filterUIObjectNameField\", \"filterUIAttributeSaveCheckBox\", \"filterUIAttributeNameField\");");
    assert_eq!(ok(&mut c, "size(`optionVar -q filterUISavedFilters`);"), json!(2));

    ok(&mut c, "filterUIShowDeleteFilterWindow(\"deleteItem\");");
    ok(&mut c, "filterUIUpdateDeleteFilterWindow(\"filterUIDeleteButton\", \"tabs\", \"filterUIDeleteList\", \"filterUIDeleteList\");");
    ok(&mut c, "filterUIOnDeleteCB(\"myObjectFilter\");");
    ok(&mut c, "filterUIDeleteFilter(\"tabs\", \"filterUIDeleteList\", \"filterUIDeleteList\"); filterUIRestoreSavedSettings(\"view\", \"viewFilterMenu\"); filterUIRestoreAllSavedSettings();");
}

#[test]
fn attributes_status_and_views_are_updated() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n attrCube; select -r attrCube; channelBox -edit -select attrCube.tx mainChannelBox;");
    ok(&mut c, "filterUISelectAttributes(\"view\"); filterUISelectAttributesCheckbox(\"tx\", 1, \"view\"); filterUIUpdateSelectAttributesCheckboxes(\"view\");");
    assert_eq!(ok(&mut c, "filterUIUpdateFilterStatus(\"view\", 1);"), json!(1));
    ok(&mut c, "filterUIRefreshView(\"view\"); filterUIRemoveView(\"view\"); filterUIRestoreAllSavedSettings();");
    assert_eq!(ok(&mut c, "isADefaultRenderLayerFilter(\"renderable\");"), json!(1));
    assert_eq!(ok(&mut c, "isADefaultRenderLayerFilter(\"mine\");"), json!(0));
    ok(&mut c, "window filterTabWin; tabLayout filterTabs; columnLayout filterTabOne; setParent ..; tabLayout -edit -tt filterTabOne \"One\" filterTabs;");
    ok(&mut c, "refreshHyperShadePaneFrontTab(\"filterTabs\", 1);");
}
