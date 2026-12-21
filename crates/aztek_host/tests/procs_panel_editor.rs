//! The Panel Editor: its window and tabs, the panel list, saved layouts, layout contents and the
//! edit callbacks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn open(c: &mut Core) {
    ok(c, r#"source "panelEditor.mel";"#);
    ok(c, r#"panelEditor("Layouts");"#);
}

#[test]
fn window_and_tabs_open() {
    let mut c = Core::new();
    open(&mut c);
    assert_eq!(ok(&mut c, "window -exists panelArrangementWin;"), json!(true));
    for control in [
        "PanelEditorPanelsScrollList",
        "PanelEditorPanelsTextFieldGrp",
        "PanelEditorNewPanelScrollList",
        "PanelEditorLayoutsScrollList",
        "PanelEditorLayoutsTextFieldGrp",
        "PanelEditorConfigurationOptionMenu",
        "PanelEditorConfigurationPanes",
        "PanelEditorConfigurationArrangementLabel",
        "PanelEditorContentsSceneRadioButtonGrp",
        "PanelEditorContentsSelectLabel",
        "PanelEditorContentsOptionMenu0",
        "PanelEditorContentsStateCheckBox0",
        "PanelEditorContentsUpdateButton0",
        "PanelEditorHistoryDepthField",
        "PanelEditorHistoryWrapGrp",
    ] {
        assert_eq!(ok(&mut c, &format!("control -exists {control};")), json!(true), "{control}");
    }
    assert_eq!(ok(&mut c, "textScrollList -query -numberOfItems PanelEditorNewPanelScrollList;").as_i64().unwrap() > 0, true);
    let layouts: Vec<String> = serde_json::from_value(ok(&mut c, "textScrollList -query -allItems PanelEditorLayoutsScrollList;")).unwrap();
    assert!(layouts.contains(&"Current Layout".to_string()), "{layouts:?}");
    let panels: Vec<String> = serde_json::from_value(ok(&mut c, "textScrollList -query -allItems PanelEditorPanelsScrollList;")).unwrap();
    assert!(!panels.is_empty());
    ok(&mut c, "panelEd_UpdatePanelTab; panelEd_UpdateLayoutTab; panelEd_UpdateLayoutTextField;");
    ok(&mut c, "panelEd_GenerateLayoutTypes; panelEd_UpdateOptMenuPanelItems;");
}

#[test]
fn save_rename_and_apply_layouts() {
    let mut c = Core::new();
    open(&mut c);
    let before = ok(&mut c, "textScrollList -query -numberOfItems PanelEditorLayoutsScrollList;").as_i64().unwrap();
    ok(&mut c, "saveCurrentAsNamedLayout;");
    assert_eq!(
        ok(&mut c, "textScrollList -query -numberOfItems PanelEditorLayoutsScrollList;").as_i64().unwrap(),
        before + 1
    );
    let label = ok(&mut c, "textScrollList -query -selectItem PanelEditorLayoutsScrollList;")
        .as_array()
        .unwrap()[0]
        .as_str()
        .unwrap()
        .to_string();

    ok(&mut c, &format!("textFieldGrp -edit -text \"Renamed Layout\" PanelEditorLayoutsTextFieldGrp; panelEd_LayoutNameChanged;"));
    let labels: Vec<String> = serde_json::from_value(ok(&mut c, "textScrollList -query -allItems PanelEditorLayoutsScrollList;")).unwrap();
    assert!(labels.contains(&"Renamed Layout".to_string()), "{labels:?}");
    assert!(!labels.contains(&label));

    ok(&mut c, "applyNamedPanelLayout; panelEd_LayoutSelectionChanged;");
    ok(&mut c, "optionMenu -edit -value \"Single Pane\" PanelEditorConfigurationOptionMenu; panelEd_ConfigChange;");
    assert_eq!(ok(&mut c, "optionMenu -query -value PanelEditorConfigurationOptionMenu;"), json!("Single Pane"));
    assert_eq!(ok(&mut c, "panelConfig_melToUI(\"quad\");"), json!("Four Panes"));
}

#[test]
fn layout_contents_callbacks() {
    let mut c = Core::new();
    open(&mut c);
    ok(&mut c, "panelEd_UpdateLayoutEditTab;");
    ok(&mut c, "radioButtonGrp -edit -select 1 PanelEditorContentsSceneRadioButtonGrp; panelEd_LayoutDependenceChange(0);");
    ok(&mut c, "string $cfg = `getPanel -cwl \"Current Layout\"`;");
    assert_eq!(ok(&mut c, "panelConfiguration -query -sceneConfig $cfg;"), json!(false));
    ok(&mut c, "panelEd_LayoutDependenceChange(1);");
    assert_eq!(ok(&mut c, "panelConfiguration -query -sceneConfig $cfg;"), json!(true));

    ok(&mut c, "checkBox -edit -value true PanelEditorContentsStateCheckBox0; panelEd_LayoutEditFixedChange(0);");
    ok(&mut c, "string $cfg2 = `getPanel -cwl \"Current Layout\"`;");
    let fixed: Vec<bool> = serde_json::from_value(ok(&mut c, "panelConfiguration -query -isFixedState $cfg2;")).unwrap();
    if !fixed.is_empty() {
        assert!(fixed[0]);
    }
    ok(&mut c, "panelEd_LayoutEditUpdateBtnAction(0); panelEd_LayoutDependenceUpdate(\"\", 0);");
    ok(&mut c, "panelEd_PaneSeparatorChanged;");
}

#[test]
fn panel_list_and_choice() {
    let mut c = Core::new();
    open(&mut c);
    let panels: Vec<String> = serde_json::from_value(ok(&mut c, "textScrollList -query -allItems PanelEditorPanelsScrollList;")).unwrap();
    assert!(!panels.is_empty());
    ok(&mut c, &format!("textScrollList -edit -selectItem \"{}\" PanelEditorPanelsScrollList; panelEd_PanelSelectionChanged;", panels[0]));
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text PanelEditorPanelsTextFieldGrp;"),
        json!(panels[0])
    );
    let named = ok(&mut c, &format!("getPanel -withLabel \"{}\";", panels[0]));
    assert_eq!(ok(&mut c, &format!("panel -query -label \"{}\";", named.as_str().unwrap())), json!(panels[0]));
    // Only scene-dependent layouts list existing panels by label.
    ok(&mut c, "panelEd_LayoutDependenceChange(1);");
    ok(&mut c, &format!("optionMenu -edit -value \"{}\" PanelEditorContentsOptionMenu0; panelEd_PanelOptMenuChanged(0);", panels[0]));
    ok(&mut c, "panelEd_UpdateOptMenuPanelItems; panelEd_UpdateLayoutEditTab;");
}

#[test]
fn history_controls() {
    let mut c = Core::new();
    open(&mut c);
    ok(&mut c, "intFieldGrp -edit -value1 7 PanelEditorHistoryDepthField; panelEd_HistoryDepth;");
    assert_eq!(ok(&mut c, "optionVar -query peHistoryDepth;"), json!(7));
    ok(&mut c, "checkBoxGrp -edit -value1 false PanelEditorHistoryWrapGrp; panelEd_HistoryWrap;");
    assert_eq!(ok(&mut c, "optionVar -query peHistoryWrap;"), json!(0));
    ok(&mut c, "panelEd_HistoryClear; panelEd_HistoryBack; panelEd_HistoryForward;");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/panel_editor.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
