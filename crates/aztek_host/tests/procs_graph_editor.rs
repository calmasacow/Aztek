//! The Graph Editor panel: editor creation, toolbars, menus, view state, snapping, buffering and retiming.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn panel(c: &mut Core) -> String {
    ok(c, "source graphEditorPanel; window graphWin; columnLayout graphPanelLayout;");
    ok(c, "createGraphEditor(\"graphPanelLayout\");");
    "graphPanelLayout".to_string()
}

#[test]
fn editors_are_created_initialised_and_removed() {
    let mut c = Core::new();
    let panel = panel(&mut c);
    let ed = panel.clone() + "GraphEd";
    let out = panel.clone() + "OutlineEd";
    assert_eq!(ok(&mut c, &format!("control -exists {ed};")), json!(true));
    assert_eq!(ok(&mut c, &format!("control -exists {out};")), json!(true));
    ok(&mut c, &format!("initGraphEditor(\"{ed}\", \"{out}\");"));
    ok(&mut c, &format!("addGraphEditor(\"{panel}\");"));
    ok(&mut c, &format!("removeGraphEditor(\"{panel}\");"));
    assert_eq!(ok(&mut c, &format!("control -exists {ed};")), json!(false));
    ok(&mut c, &format!("deleteGraphEditor(\"{panel}\");"));

    ok(&mut c, "graphEditorPanel(\"graphPanelName\");");
    assert_eq!(ok(&mut c, "window -exists graphPanelName;"), json!(true));
}

#[test]
fn themes_and_menus_are_built() {
    let mut c = Core::new();
    let panel = panel(&mut c);
    let ed = panel.clone() + "GraphEd";
    ok(&mut c, &format!("applyTheme(\"{ed}\", \"Dark\");"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorTheme;"), json!("Dark"));
    ok(&mut c, "exportCurrentTheme();");
    assert_eq!(ok(&mut c, "optionVar -q graphEditorThemeExport;"), json!("Dark"));

    ok(&mut c, "window graphMenuWin; menu graphPopup; menu graphPopupGeneral; menu graphKeysMenu; menu graphViewMenu; menu graphSelectMenu; menu graphHelpMenu;");
    ok(&mut c, "buildGraphEditorPopupMenu(\"graphPanelLayout\", {\"Cut\", \"Copy\"}, \"graphPopup\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems graphPopup;"), json!(2));
    ok(&mut c, "buildGraphEditorPopupMenuGeneral(\"graphPanelLayout\", {\"Cut\"}, \"graphPopupGeneral\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems graphPopupGeneral;"), json!(4));
    ok(&mut c, &format!("defineGraphEditorPopupMenu(\"{panel}\", {{\"A\"}});"));
    ok(&mut c, &format!("buildGraphEdKeysMenu(\"{ed}\", \"{ed}\", \"graphKeysMenu\");"));
    assert_eq!(ok(&mut c, "menu -q -numberOfItems graphKeysMenu;"), json!(5));
    ok(&mut c, &format!("buildGraphEdSelectMenu(\"{ed}\");"));
    ok(&mut c, &format!("buildGraphEdViewMenu(\"{panel}\", \"graphViewMenu\", {{\"A\"}});"));
    assert_eq!(ok(&mut c, "menu -q -numberOfItems graphViewMenu;"), json!(3));
    ok(&mut c, &format!("updateGraphEdSelectMenu(\"{ed}\", \"graphSelectMenu\");"));
    ok(&mut c, "buildGraphEditorContextHelpItems \"graph\" \"graphHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems graphHelpMenu;"), json!(1));
    ok(&mut c, "optionMenuGrp graphDefaultTanMenu; menuItem -label \"Auto\"; menuItem -label \"Spline\"; updateDefaultInOutTangentsPopupMenu(1);");
}

#[test]
fn toolbars_and_state_controls_are_built() {
    let mut c = Core::new();
    let panel = panel(&mut c);
    let ed = panel.clone() + "GraphEd";
    ok(&mut c, &format!("graphEditorCreateToolbar(\"{panel}\", \"{panel}Flow\", \"{panel}Form\");"));
    ok(&mut c, &format!("graphEditorCreateClassicToolbar(\"{panel}\");"));
    ok(&mut c, &format!("graphEditorCreateSuitesToolbar(\"{panel}\");"));
    ok(&mut c, &format!("graphEditorCreateKeyframeStats(\"{panel}\");"));
    let editors = ok(&mut c, &format!("graphEditorCreateEditorsToolbarOptions(\"{panel}\");"));
    assert_eq!(editors.as_array().unwrap().len(), 3);
    assert_eq!(ok(&mut c, "control -exists graphEditorSculptKeyToolGroup;"), json!(true));

    ok(&mut c, &format!("graphEditorSetViewMode(\"{ed}\", 2);"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorViewMode;"), json!(2));
    ok(&mut c, &format!("graphSnap(\"on\", \"{ed}\");"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorSnapTime;"), json!(1));
    ok(&mut c, &format!("doBuffer(\"show\", \"{ed}\");"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorBuffer;"), json!(1));
    ok(&mut c, &format!("setConstrainedDragState(\"{ed}\", 1);"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorConstrainedDrag;"), json!(1));
    ok(&mut c, &format!("switchConstrainedDragState(\"{ed}\");"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorConstrainedDrag;"), json!(0));

    ok(&mut c, "window graphPaneWin; paneLayout graphPane;");
    ok(&mut c, "setGraphEditorOutlinerPaneSize(\"graphPane\");");
    ok(&mut c, "showToolbarGroup(\"Keys\", 0);");
    ok(&mut c, "optionVar -q graphEditorShowKeys;");
    ok(&mut c, &format!("graphEditorSetToolbarType(1, \"{ed}\");"));
    assert_eq!(ok(&mut c, "optionVar -q graphEditorToolbarSimple;"), json!(1));
    ok(&mut c, "graphEditorSculptKeyToolButtonOnCommand(1);");
    assert_eq!(ok(&mut c, "optionVar -q graphEditorSculptKeyMode;"), json!(1));
    ok(&mut c, "graphEditorUpdateSelectedSculptKeyToolButton(); graphEditorUpdateToolButtons();");

    ok(&mut c, "polyCube -n graphCube; setKeyframe -at tx -time 5 -value 1 graphCube;");
    ok(&mut c, "retimeMoveByFrame(2);");
    assert_eq!(ok(&mut c, "optionVar -q graphEditorRetimeOffset;"), json!(2));
    ok(&mut c, "retimeInsertKeys(\"graphPanelLayout\", 8);");
    let state = ok(&mut c, &format!("saveStateGraphEditor(\"{panel}\");"));
    assert!(state.as_str().unwrap().contains("graphEditorSetViewMode"), "{state}");
}
