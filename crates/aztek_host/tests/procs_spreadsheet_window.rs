//! The Attribute Spread Sheet window: its dock control, the editor and tabs, saved layouts, the
//! filter field and the connection state.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, r#"source "SpreadSheetWindow.mel";"#);
    ok(c, "createSpreadSheetControl(1, 0); initSpreadSheetWindow;");
}

#[test]
fn control_editor_tabs_and_filter() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "workspaceControl -exists SSEwindow;"), json!(true));
    assert_eq!(ok(&mut c, "spreadSheetEditor -exists SSEd;"), json!(true));
    assert_eq!(ok(&mut c, "tabLayout -exists SSEtabs;"), json!(true));
    assert_eq!(ok(&mut c, "selectionConnection -exists SSEcon;"), json!(true));
    assert_eq!(ok(&mut c, "textFieldGrp -exists SSEfilterField;"), json!(true));
    let labels: Vec<String> = serde_json::from_value(ok(&mut c, "tabLayout -query -tabLabel SSEtabs;")).unwrap();
    assert_eq!(labels.len(), 10);

    ok(&mut c, "textFieldGrp -edit -text \"translate*\" SSEfilterField; SSEFilterFieldCB(\"SSEd\", \"SSEfilterField\");");
    ok(&mut c, "SSEswitch;");
    ok(&mut c, "tabLayout -edit -selectTab transformSwitch SSEtabs; SSEswitch;");
    assert_eq!(ok(&mut c, "tabLayout -query -selectTab SSEtabs;"), json!("transformSwitch"));
}

#[test]
fn saved_layouts_round_trip() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $cube[] = `polyCube -n sseCube`; select -r sseCube;");
    ok(&mut c, "SSERemember(\"SSEd\", \"SSEtabs\", \"Mine\");");
    let labels: Vec<String> = serde_json::from_value(ok(&mut c, "tabLayout -query -tabLabel SSEtabs;")).unwrap();
    assert_eq!(labels.len(), 11);
    assert_eq!(ok(&mut c, "optionVar -query SSEitem1;"), json!(["Mine"]));
    let labels: Vec<String> = serde_json::from_value(ok(&mut c, "tabLayout -query -tabLabel SSEtabs;")).unwrap();
    assert!(labels.contains(&"Mine".to_string()));
    assert!(!ok(&mut c, "tabLayout -query -selectTab SSEtabs;").as_str().unwrap().is_empty());

    ok(&mut c, "SSERemove(\"SSEtabs\");");
    let labels: Vec<String> = serde_json::from_value(ok(&mut c, "tabLayout -query -tabLabel SSEtabs;")).unwrap();
    assert_eq!(labels.len(), 10);
    assert_eq!(ok(&mut c, "optionVar -query SSEitem1;"), json!([]));
}

#[test]
fn connection_state() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "SSEWatchActiveList; SSESetInputConnection(\"SSEcon\");");
    ok(&mut c, "SSELockUpdates; SSEUnlockUpdates; SSEUpdateContents;");
    ok(&mut c, "SSESetInputConnection(\"noSuchConnection\");");
}

#[test]
fn selected_columns_and_window_entry_points() {
    let mut c = Core::new();
    setup(&mut c);
    // With no columns picked, the menu command reports it.
    assert!(c.mel_checked("SpreadSheetWindow_showSelCol(\"SSEd\");").is_err());

    ok(&mut c, "SpreadSheetWindow;");
    ok(&mut c, "buildSpreadsheetContextHelpItems(\"SSEwindow\", \"SSEwindow\");");
    ok(&mut c, "SSERememberWindow(\"SSEd\", \"SSEtabs\");");
    assert_eq!(ok(&mut c, "window -exists SSErememberWnd;"), json!(true));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/spreadsheet_window.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
