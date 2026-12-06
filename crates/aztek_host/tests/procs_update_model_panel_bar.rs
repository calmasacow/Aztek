//! The model panel toolbar: shading, camera, decorations, isolate and X-ray buttons and their popups.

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
            (f.len() >= 4 && f[3] == "updateModelPanelBar.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn bar(c: &mut Core) {
    ok(c, "window mpbWin; columnLayout mpbLayout; modelPanel mpbPanel;");
    ok(
        c,
        "iconTextCheckBox WireframeBtn; iconTextCheckBox ShadedBtn; iconTextCheckBox ShadowsBtn; iconTextCheckBox WireframeOnShadedBtn; iconTextCheckBox TexturedBtn; iconTextCheckBox UseDefaultMaterialBtn; iconTextCheckBox DOFBtn; iconTextCheckBox LightBtn; iconTextCheckBox IsolateSelectedBtn; iconTextCheckBox XRayBtn; iconTextCheckBox XRayActiveComponentsBtn; iconTextCheckBox XRayJointsBtn; iconTextCheckBox ResolutionGateBtn; iconTextCheckBox FilmGateBtn; iconTextCheckBox GateMaskBtn; iconTextCheckBox FieldChartBtn; iconTextCheckBox SafeTitleBtn; iconTextCheckBox SafeActionBtn; iconTextCheckBox GridBtn; iconTextButton ImageplaneBtn; iconTextCheckBox PanZoomBtn; iconTextCheckBox LockCameraBtn; iconTextCheckBox BluePencilBtn;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source updateModelPanelBar;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_shading_buttons_follow_the_editor() {
    let mut c = Core::new();
    ok(&mut c, "source updateModelPanelBar;");
    bar(&mut c);
    ok(&mut c, "modelEditor -edit -displayAppearance smoothShaded -displayLights all mpbPanel;");
    ok(&mut c, "updateModelPanelBar(\"mpbPanel\");");
    assert_eq!(ok(&mut c, "iconTextCheckBox -query -value ShadedBtn;"), json!(true));
    assert_eq!(ok(&mut c, "iconTextCheckBox -query -value LightBtn;"), json!(true));
    let parent = ok(&mut c, "setParent -query;").as_str().unwrap().to_string();
    ok(&mut c, "iconTextCheckBox -edit -value 1 WireframeBtn;");
    ok(
        &mut c,
        &format!("modelPanelBarShadingCallback(\"WireframeBtn\", \"mpbPanel\", \"{parent}\");"),
    );
    assert_eq!(
        ok(&mut c, "modelEditor -query -displayAppearance mpbPanel;"),
        json!("wireframe")
    );
    ok(&mut c, &format!("modelPanelBarShadingOptionsCallback(\"SSAOBtn\", \"mpbPanel\", \"{parent}\");"));
    ok(&mut c, "deleteUI -window mpbWin;");
}

#[test]
fn the_camera_decorations_isolate_and_xray_buttons_work() {
    let mut c = Core::new();
    ok(&mut c, "source updateModelPanelBar;");
    bar(&mut c);
    let parent = ok(&mut c, "setParent -query;").as_str().unwrap().to_string();
    ok(&mut c, "updateCameraGroup(\"mpbPanel\"); updateDecorationsGroup(\"mpbPanel\"); cleanupModelPanelBar(\"mpbPanel\");");
    ok(&mut c, "iconTextCheckBox -edit -value 1 GridBtn;");
    ok(&mut c, &format!("modelPanelBarDecorationsCallback(\"GridBtn\", \"mpbPanel\", \"{parent}\");"));
    ok(&mut c, "iconTextCheckBox -edit -value 1 XRayBtn;");
    ok(&mut c, &format!("modelPanelBarXRayCallback(\"XRayBtn\", \"mpbPanel\", \"{parent}\");"));
    assert_eq!(ok(&mut c, "modelEditor -query -xray mpbPanel;"), json!(true));
    ok(&mut c, "iconTextCheckBox -edit -value 1 IsolateSelectedBtn;");
    ok(&mut c, &format!("modelPanelBarIsolateSelectCallback(\"IsolateSelectedBtn\", \"mpbPanel\", \"{parent}\");"));
    ok(&mut c, &format!("modelPanelBarCameraCallback(\"PanZoomBtn\", \"mpbPanel\", \"{parent}\");"));
    ok(&mut c, "deleteUI -window mpbWin;");
}

#[test]
fn the_popups_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source updateModelPanelBar;");
    bar(&mut c);
    ok(&mut c, "menu mpbMenu; popupMenu mpbPopup;");
    ok(&mut c, "modelPanelBarCreate3DBookmarkPopup(\"mpbPopup\", \"mpbPanel\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems mpbPopup;")
            .as_i64()
            .unwrap()
            >= 2
    );
    ok(&mut c, "modelPanelBarCreateCameraPopup(\"mpbPopup\", \"mpbPanel\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems mpbPopup;")
            .as_i64()
            .unwrap()
            >= 3
    );
    ok(&mut c, "modelPanelBarCreateImagePlanePopup(\"mpbPopup\", \"mpbPanel\");");
    ok(&mut c, "modelPanelBarIsolateSelectPopup(\"mpbPopup\", \"mpbPanel\");");
    ok(&mut c, "modelPanelBarHighQualityOptionsPopup(\"mpbPopup\", \"mpbPanel\");");
    ok(&mut c, "modelPanelBarGridOptionsPopup(\"mpbPopup\", \"mpbPanel\");");
    ok(&mut c, "modelPanelBarCreate2DBookmarkPopup(\"mpbPopup\", \"mpbPanel\");");
    ok(&mut c, "deleteUI -window mpbWin;");
}

#[test]
fn the_toggle_and_shared_settings_walk_the_panels() {
    let mut c = Core::new();
    ok(&mut c, "source updateModelPanelBar;");
    bar(&mut c);
    ok(&mut c, "flowLayout mpbFlow; iconTextButton mpbToggle; columnLayout mpbBody;");
    ok(&mut c, "modelPanelBarToggleButtonCallback(\"mpbFlow\", 0);");
    ok(&mut c, "updateModelPanelBarV2Settings();");
    ok(&mut c, "deleteUI -window mpbWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/update_model_panel_bar.mel"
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
