//! The property panel: the two-page root, one tab per node, the node-type control pages, the toolbar, the preset
//! button, the pop-out windows, and the delete and name-change callbacks.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

const SETUP: &str = r#"
window -title "Property" ppTestWindow;
formLayout ppTestParent;
polyCube -n ppBox;
global proc string ppTestSelection() { return {"ppBox"}; }
global proc ppTestActive(string $node) { optionVar -stringValue ppTestActiveNode $node; }
global proc ppTestDelete(string $node) { optionVar -stringValue ppTestDeletedNode $node; }
global proc ppTestRename(string $newName, string $oldName) { optionVar -stringValue ppTestRenamePair ($oldName + ">" + $newName); }
"#;

fn panel(c: &mut Core) -> String {
    ok(c, "source propertyPanel;");
    ok(c, SETUP);
    text(c, "createPropertyPanel(\"ppTestParent\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\");")
}

#[test]
fn root_tabs_controls_and_toolbar() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let root = panel(&mut c);

    assert_eq!(ok(&mut c, &format!("formLayout -exists \"{root}\";")), json!(true));
    assert_eq!(ok(&mut c, &format!("tabLayout -exists \"{root}|ppDoSelection\";")), json!(true));
    assert_eq!(ok(&mut c, "control -exists ppTearOff;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists ppToggleView;"), json!(true));

    ok(&mut c, &format!("doUpdatePropertyPanel(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);"));
    assert_eq!(text(&mut c, "optionVar -query ppTestActiveNode;"), "ppBox");
    assert_eq!(text(&mut c, &format!("string $labels[] = `tabLayout -query -tabLabel \"{root}|ppDoSelection|ppSelected|ppTabs\"`; stringArrayToString($labels, \",\");")), "ppBox");
    assert_eq!(int(&mut c, &format!("tabLayout -query -selectTabIndex \"{root}|ppDoSelection\";")), 2);
    assert_eq!(ok(&mut c, &format!("formLayout -exists \"{root}|ppDoSelection|ppSelected|ppControls|transformFormLayout\";")), json!(true));
    assert_eq!(text(&mut c, &format!("text -query -label \"{root}|ppDoSelection|ppSelected|ppSelectedToolbar|ppNodeTypeLabel\";")), "transform:");
    assert_eq!(text(&mut c, &format!("nameField -query -object \"{root}|ppDoSelection|ppSelected|ppSelectedToolbar|ppNodeNameField\";")), "ppBox");

    ok(&mut c, &format!("buildTabsForPropertyPanel(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", {{\"ppBox\"}});"));
    ok(&mut c, &format!("buildControlsForSelectedTab(\"{root}\", \"ppTestActive\", 0);"));
    assert_eq!(text(&mut c, "optionVar -query ppTestActiveNode;"), "ppBox");

    ok(&mut c, &format!("updatePropertyPanel(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0); 1;"));
    assert_eq!(text(&mut c, "optionVar -query ppTestActiveNode;"), "ppBox");
}

#[test]
fn preset_attribute_control_and_view_toggle() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let root = panel(&mut c);
    ok(&mut c, &format!("doUpdatePropertyPanel(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);"));

    ok(&mut c, "PPattrNavigationControlGrp(\"ppBox.tx\", \"Translate X\", \"The X translation\");");
    assert_eq!(ok(&mut c, "control -exists ppBox_tx;"), json!(true));

    ok(&mut c, &format!("PPpresetButton(\"ppBox\", \"{root}\");"));
    let button = format!("{root}|ppDoSelection|ppSelected|ppSelectedToolbar|ppPresetButton");
    assert!(text(&mut c, &format!("button -query -label \"{button}\";")).starts_with("Presets"));

    ok(&mut c, "optionVar -intValue propertyPanelUseCustomView 1;");
    ok(&mut c, &format!("propertyPanelToggleView(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\");"));
    assert_eq!(int(&mut c, "optionVar -query propertyPanelUseCustomView;"), 0);
}

#[test]
fn pop_out_windows_and_callbacks() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let root = panel(&mut c);
    ok(&mut c, &format!("doUpdatePropertyPanel(\"{root}\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);"));

    ok(&mut c, "createPropertyPanelWindow(\"ppTestWindow\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\");");
    assert_eq!(int(&mut c, "global string $gPropertyPanelPopOutWindows[]; size($gPropertyPanelPopOutWindows);"), 1);
    assert_eq!(text(&mut c, "stringArrayToString(propertyPanelGetNodesInWindow(0), \",\");"), "ppBox");
    assert_eq!(ok(&mut c, "propertyPanelGetNodesInWindow(9);"), json!([]));

    ok(&mut c, "propertyPanelOnNodeNameChange(\"ppBoxNew\", \"ppBox\");");
    assert_eq!(text(&mut c, "stringArrayToString(propertyPanelGetNodesInWindow(0), \",\");"), "ppBoxNew");

    ok(&mut c, "nameField -edit -object \"ppBoxNew\" ppTabNameField0; propertyPanelNodeNameChangeCB(\"ppTabNameField0\", \"ppBoxNew\", \"ppTestParent|ppRoot\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);");
    assert_eq!(text(&mut c, "optionVar -query ppTestRenamePair;"), "ppBoxNew>ppBoxNew");

    ok(&mut c, "propertyPanelOnNodeDeleteCB(\"ppBoxNew\", \"ppTestParent|ppRoot\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);");
    assert_eq!(text(&mut c, "optionVar -query ppTestDeletedNode;"), "ppBoxNew");

    ok(&mut c, "propertyPanelToggleTearOff(\"ppTestWindow\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\");");
    assert_eq!(int(&mut c, "global string $gPropertyPanelPopOutWindows[]; size($gPropertyPanelPopOutWindows);"), 2);

    ok(&mut c, "window -title \"Popout\" ppCloseWindow;");
    ok(&mut c, "global string $gPropertyPanelPopOutWindows[]; propertyPanelOnWindowClose(\"ppCloseWindow\", $gPropertyPanelPopOutWindows[0], \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\", 0);");
    assert_eq!(int(&mut c, "global string $gPropertyPanelPopOutWindows[]; size($gPropertyPanelPopOutWindows);"), 1);

    ok(&mut c, "propertyPanelOnNodeDeleted(\"ppBox\");");
    assert_eq!(ok(&mut c, "propertyPanelGetNodesInWindow(0);"), json!([]));
    assert_eq!(int(&mut c, "global string $gPropertyPanelPopOutWindows[]; size($gPropertyPanelPopOutWindows);"), 0);

    ok(&mut c, "resetPropertyPanel(\"ppTestParent\", \"ppTestSelection\", \"ppTestActive\", \"ppTestDelete\", \"ppTestRename\");");
    assert_eq!(ok(&mut c, "formLayout -exists \"ppTestParent|ppRoot\";"), json!(true));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/property_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
