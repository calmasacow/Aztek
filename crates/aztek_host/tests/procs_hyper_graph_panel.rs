//! The HyperGraph panel: the panel callbacks, traversal depth, heat map display and saved state.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "hyperGraphPanel.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hyperGraphPanel;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_depth_controls_change_the_editor_depth() {
    let mut c = Core::new();
    ok(&mut c, "source hyperGraphPanel;");
    ok(&mut c, "window hgWin; createHyperGraphPanel(\"hgTest\"); initHyperGraphPanel(\"hgTest\"); addHyperGraphPanel(\"hgTest\");");
    assert_eq!(ok(&mut c, "textField -exists hgDepthText;"), json!(true));
    ok(&mut c, "hyperGraphDepthSet(\"hgTestHyperGraphEd\", 3);");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(3));
    ok(&mut c, "dropDepth(\"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(2));
    ok(&mut c, "raiseDepth(\"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(3));
    ok(&mut c, "unlimitedDepth(\"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(-1));
    ok(&mut c, "zeroDepth(\"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(0));
    ok(&mut c, "textField -edit -text 5 hgDepthText; setHGDepth(\"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgDepth_hgTestHyperGraphEd;"), json!(5));
    ok(&mut c, "removeHyperGraphPanel(\"hgTest\"); deleteHyperGraphPanel(\"hgTest\"); deleteUI -window hgWin;");
}

#[test]
fn the_heat_map_and_state_follow_the_editors() {
    let mut c = Core::new();
    ok(&mut c, "source hyperGraphPanel;");
    ok(&mut c, "window hgWin; createHyperGraphPanel(\"hgTest\"); addHyperGraphPanel(\"hgTest\");");
    assert_eq!(ok(&mut c, "size(`hyperGraphs 1`);"), json!(1));
    ok(&mut c, "updateHeatMapDisplay(1, \"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgHeat_hgTestHyperGraphEd;"), json!(1));
    assert_eq!(ok(&mut c, "size(`hyperGraphs 0`);"), json!(1));
    ok(&mut c, "doHeatMapUpdate(0); terminateHeatMapAutoUpdateCheck();");
    ok(&mut c, "updateHeatMapDisplay(0, \"hgTestHyperGraphEd\");");
    assert_eq!(ok(&mut c, "optionVar -query azHgHeat_hgTestHyperGraphEd;"), json!(0));
    assert_eq!(ok(&mut c, "size(`hyperGraphs 0`);"), json!(0));
    let state = ok(&mut c, "saveStateHyperGraphPanel(\"hgTest\");");
    assert!(state.as_str().unwrap().contains("HyperGraph panel"));
    assert!(ok(&mut c, "isEvalModeDG();").is_i64());
    ok(&mut c, "removeHyperGraphPanel(\"hgTest\"); deleteHyperGraphPanel(\"hgTest\"); deleteUI -window hgWin;");
    assert_eq!(ok(&mut c, "size(`hyperGraphs 1`);"), json!(0));
}

#[test]
fn the_panel_type_and_help_menu_are_made() {
    let mut c = Core::new();
    ok(&mut c, "source hyperGraphPanel;");
    ok(&mut c, "hyperGraphPanel(\"hgPanelTest\");");
    assert_eq!(ok(&mut c, "scriptedPanelType -exists hyperGraphPanel;"), json!(true));
    ok(&mut c, "window hgHelpWin; menu hgHelpMenu; buildHyperGraphContextHelpItems(\"hg\", \"hgHelpMenu\");");
    assert_eq!(ok(&mut c, "menuItem -exists hgHelp;"), json!(true));
    assert_eq!(ok(&mut c, "hyperGraphFilterCategories();"), json!(["Modeling", "Camera", "Animating", "Lighting"]));
    ok(&mut c, "deleteUI -window hgHelpWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/hyper_graph_panel.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
