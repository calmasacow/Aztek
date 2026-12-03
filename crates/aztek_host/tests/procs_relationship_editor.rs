//! The Relationship Editor panel: tasks, two lists, membership sets, menus and the specialised task editors.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn panel(c: &mut Core) {
    ok(c, "source relationshipEditor; window relWin; columnLayout relParent;");
    ok(c, "polyCube -n relA; polyCube -n relB; createRelationshipPanel(\"relPanel\"); initRelationshipPanel(\"relPanel\");");
}

#[test]
fn tasks_memberships_and_menus_work() {
    let mut c = Core::new();
    panel(&mut c);
    ok(&mut c, "select -r relA; relationshipEditor(\"Light Linking\", {\"relA\"}, {\"relB\"});");
    ok(&mut c, "relationshipEditorBeginTask(\"relPanel\", \"Light Linking\");");
    ok(&mut c, "relationshipEditorMakeRelationship(\"relPanel\", \"Light Linking\", {\"relA\", \"relB\"});");
    assert_eq!(ok(&mut c, "size(`sets -q relEd_Light_Linking`);"), json!(2));
    ok(&mut c, "relationshipEditorBreakRelationship(\"relPanel\", \"Light Linking\", {\"relA\"});");
    assert_eq!(ok(&mut c, "size(`sets -q relEd_Light_Linking`);"), json!(1));
    ok(&mut c, "relationshipEditorSelectKey(\"relPanel\", \"Light Linking\", {}); relationshipEditorDeselectKey(\"relPanel\", \"Light Linking\", {});");
    ok(&mut c, "relationshipEditorDisallowSelectItem(\"relPanel\", \"Light Linking\", {\"relB\"});");
    ok(&mut c, "relationshipEditorLeftExplicitFilters(\"relPanel\", \"Light Linking\"); relationshipEditorRightExplicitFilters(\"relPanel\", \"Light Linking\");");
    ok(&mut c, "relationshipEditorMenuCommand(\"relPanel\", \"Light Linking\", \"optionVar -intValue relMenuRan 1\");");
    ok(&mut c, "createRelEdTaskMenuItems(\"relPanel\"); relationshipEditorRefreshMenu(\"relPanel\", \"Light Linking\", \"relPanelTaskMenu\");");
    ok(&mut c, "createRelEdTaskMenuItem(\"Custom\", \"A custom task\", \"customItem\", \"optionVar -intValue relCustom 1\");");
    ok(&mut c, "relationshipEditorRelationshipsChanged(\"relPanel\", \"Light Linking\"); switchTask(\"relPanel\");");
    assert!(ok(&mut c, "optionVar -q relationshipCurrentTask;").is_string());
    ok(&mut c, "editIconCommands(\"relPanel\", \"Light Linking\"); setRelationshipsChangedScript(\"relPanel\", \"Light Linking\"); disableRelationshipsChangedScript(\"relPanel\", \"Light Linking\");");
    ok(&mut c, "window relHelpWin; menu relHelpMenu; buildREContextHelpItems \"rel\" \"relHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems relHelpMenu;"), json!(1));
    let state = ok(&mut c, "saveStateRelationshipPanel(\"relPanel\");");
    assert!(state.as_str().unwrap().contains("relationshipEditorBeginTask"), "{state}");
}

#[test]
fn every_task_editor_opens_its_task() {
    let mut c = Core::new();
    panel(&mut c);
    let calls = [
        "actionCentricInteractionEditor()", "animLayerEditor()", "cameraSetEditor()", "deformerSetEditor()",
        "displayLayerEditor()", "eventCentricInteractionEditor()", "furUVLinkingEditor()", "hairFurLinkingEditor()",
        "hairUVLinkingEditor()", "lightLinkingEditor()", "objectLightLinkingEditor()", "partitionEditor()",
        "pfxUVLinkingEditor()", "renderLayerEditor()", "renderPassSetEditor()", "setMembershipEditor()",
        "shadingGroupsEditor()", "textureCentricUvLinkingEditor()", "touchSensorAssociationEditor()", "uvCentricUvLinkingEditor()"
    ];
    for call in calls {
        ok(&mut c, &format!("{call};"));
    }
    ok(&mut c, "actionCentricSingleNodeRelationship(\"action\", \"event\");");
    ok(&mut c, "eventCentricSingleNodeRelationship(\"event\", \"action\");");
    assert_eq!(ok(&mut c, "characterEditor(1);"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q relationshipHighlightCurrent;"), json!(1));
    ok(&mut c, "addRelationshipPanel(\"relPanel2\"); removeRelationshipPanel(\"relPanel2\"); addRelationshipPanel(\"relPanel3\"); deleteRelationshipPanel(\"relPanel3\");");
}
