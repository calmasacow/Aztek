//! The Time Editor's create-container options: selection refresh, the options UI, start and end modes, container and
//! pose creation, imports, isolate and restore, and the attribute and duration refreshes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/te_create_container.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source teCreateContainer;");
    for name in [
        "selectionChangedCB",
        "selectionChangedCBBase",
        "selectionChangedCBPose",
        "teCreateAddAnimOptionsUI",
        "teCreateAnimSourceOnlyCB",
        "teCreateAudioContainer",
        "teCreateContainer",
        "teCreateContainerAction",
        "teCreateContainerAt",
        "teCreateContainerOptionVars",
        "teCreateContainerResetOptions",
        "teCreateContainerSaveOptions",
        "teCreatePoseClip",
        "teEndSetToAnimEnd",
        "teEndSetToCurrent",
        "teEndSetToSceneEnd",
        "teImportAnimationClip",
        "teImportAnimationSource",
        "teIsolateSelection",
        "teLastEmptyAnimationTrack",
        "teOpenContentBrowser",
        "teOriginalTimeAndDurationCB",
        "teRefreshAttributesOptions",
        "teRefreshCreateContainerNumAttr",
        "teRefreshOptionsUI",
        "teRefreshSetSelectionOption",
        "teRestoreSelection",
        "teShowOptionsOnEveryAddCB",
        "teStartSetToAnimStart",
        "teStartSetToCurrent",
        "teStartSetToSceneStart",
        "teUpdateDurationCB",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_options_ui_and_selection_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source teCreateContainer;");
    ok(&mut c, "window teTestWin; columnLayout teTestLayout;");
    ok(&mut c, "textScrollList teCreateObjectList; textFieldGrp teCreateStartTimeField; textFieldGrp teCreateTrackField; textFieldGrp teCreateDurationField;");
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" teCreateUseStartTimeCheck;",
    );
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" teCreateNewTrackCheck;",
    );
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" teCreatePoseOnlyCheck;",
    );
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" teCreateShowOptionsCheck;",
    );
    ok(&mut c, "polyCube -n teCube; select -r teCube;");
    ok(&mut c, "selectionChangedCB();");
    assert_eq!(
        ok(&mut c, "optionVar -query teCreateSelectedObjects;"),
        json!("teCube")
    );
    ok(
        &mut c,
        "selectionChangedCBBase(1); selectionChangedCBPose();",
    );
    ok(
        &mut c,
        "teCreateAddAnimOptionsUI(\"\", 1, 1, 5.5, 0, \"track1\", \"teCube\", 0);",
    );
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text teCreateStartTimeField;"),
        json!("5.5")
    );
    ok(&mut c, "teCreateContainerSaveOptions(0);");
    assert_eq!(
        ok(&mut c, "optionVar -query teCreateStartTime;"),
        json!(5.5)
    );
}

#[test]
fn start_and_end_modes_and_container_actions_answer() {
    let mut c = Core::new();
    ok(&mut c, "source teCreateContainer;");
    ok(
        &mut c,
        "teStartSetToAnimStart(); teStartSetToCurrent(); teStartSetToSceneStart();",
    );
    assert_eq!(ok(&mut c, "optionVar -query teCreateStartMode;"), json!(0));
    ok(
        &mut c,
        "teEndSetToAnimEnd(); teEndSetToCurrent(); teEndSetToSceneEnd();",
    );
    assert_eq!(ok(&mut c, "optionVar -query teCreateEndMode;"), json!(0));
    assert_eq!(ok(&mut c, "teCreateContainer(1, 0, \"track1\");"), json!(1));
    assert_eq!(
        ok(
            &mut c,
            "teCreateContainerAt(1, 3.0, 1, \"track2\", \"teCube\");"
        ),
        json!(1)
    );
    ok(
        &mut c,
        "teCreateContainerAction(1, 4.0, 0, \"track1\", \"teCube\", 0);",
    );
    assert_eq!(
        ok(&mut c, "teCreateAudioContainer(\"track1\");"),
        json!("track1")
    );
    assert_eq!(ok(&mut c, "teCreatePoseClip(1, \"track1\");"), json!(1));
    ok(&mut c, "teCreateContainerOptionVars(1, 0); teCreateContainerResetOptions(1, \"teCube\", 1, 2.0, 0);");
    assert_eq!(
        ok(&mut c, "optionVar -query teCreateStartTime;"),
        json!(2.0)
    );
    assert_eq!(ok(&mut c, "teLastEmptyAnimationTrack(0);"), json!(-1));
}

#[test]
fn imports_isolate_and_refreshes_answer() {
    let mut c = Core::new();
    ok(&mut c, "source teCreateContainer;");
    ok(&mut c, "polyCube -n teObj;");
    ok(&mut c, "teCreateAnimSourceOnlyCB(1);");
    ok(&mut c, "teShowOptionsOnEveryAddCB(1, 0);");
    ok(
        &mut c,
        "teOriginalTimeAndDurationCB(); teUpdateDurationCB();",
    );
    ok(
        &mut c,
        "teImportAnimationClip(\"track1\"); teImportAnimationSource(); teOpenContentBrowser();",
    );
    ok(&mut c, "teIsolateSelection({\"teObj\"}, {1, 2}, {0, 1});");
    assert_eq!(
        ok(&mut c, "optionVar -query teCreateIsolateSelection;"),
        json!("teObj")
    );
    ok(&mut c, "teRestoreSelection({\"teObj\"}, {1, 2}, {0, 1});");
    ok(&mut c, "teRefreshAttributesOptions(\"teObj\", 1, 1.0, 0);");
    ok(&mut c, "teRefreshCreateContainerNumAttr(\"teObj\", 1); teRefreshSetSelectionOption(1, \"teObj\", 0);");
    ok(&mut c, "teRefreshOptionsUI(1, \"teObj\", 1, 1.0, 0);");
}
