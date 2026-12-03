//! The Cut View: its pipeline clip and step state, the shot start time, the menus, the AIC buttons, the playblast
//! window and the version chooser, as cutView.mel defines them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/cut_view.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source cutView;");
    for name in [
        "aicButtonPressed",
        "aicContextHasChangedCutView",
        "changePipelineStepDialog",
        "clearLoadedContext",
        "configUpdateNoContextLayout",
        "createCutViewClipMenu",
        "createLoadContextMenu",
        "createPlayblastCutViewMenu",
        "createRecentPlayblastMenu",
        "cutViewChangePipelineClip",
        "cutViewChangePipelineStep",
        "cutViewSetShotStartTime",
        "cutViewSetShotStartTimeDialog",
        "cutViewSetShotStartTimeUI",
        "cutViewToggleLiveEdit",
        "cutViewToggleShotHandles",
        "cutViewVisibilityStateChange",
        "loadPlayblastCutView",
        "setMuteAicState",
        "showCutViewDemoDlg",
        "showPlayblastCutView",
        "showShotVersionSelection",
        "updateAicLiveEditButton",
        "updateLoadContextAicButton",
        "updateMuteAicButton",
        "updateNoContextLayout",
        "updatePlayblastAicButton",
        "updateStepSelectorAicButton",
        "updateZoomAicButton",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_pipeline_and_shot_state_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source cutView;");
    ok(&mut c, "cutViewChangePipelineStep(\"modeling\", 3, 2, 4);");
    assert_eq!(
        ok(&mut c, "optionVar -query cutViewPipelineStep;"),
        json!("modeling")
    );
    assert_eq!(ok(&mut c, "optionVar -query cutViewClip;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -query cutViewTrack;"), json!(2));
    assert_eq!(
        ok(&mut c, "optionVar -query cutViewTrackCurrentVersion;"),
        json!(4)
    );

    ok(&mut c, "cutViewChangePipelineClip(5, 6, 7);");
    assert_eq!(ok(&mut c, "optionVar -query cutViewClip;"), json!(5));
    assert_eq!(
        ok(&mut c, "optionVar -query cutViewTrackCurrentVersion;"),
        json!(7)
    );

    ok(&mut c, "cutViewSetShotStartTime(42);");
    assert_eq!(
        ok(&mut c, "optionVar -query cutViewShotStartTime;"),
        json!(42)
    );

    ok(&mut c, "cutViewToggleLiveEdit(\"cutLiveCheck\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query cutViewLiveEdit;"), json!(1));
    ok(&mut c, "cutViewToggleShotHandles();");
    assert_eq!(ok(&mut c, "optionVar -query cutViewShotHandles;"), json!(0));
    ok(&mut c, "cutViewToggleShotHandles();");
    assert_eq!(ok(&mut c, "optionVar -query cutViewShotHandles;"), json!(1));

    ok(&mut c, "setMuteAicState(1);");
    assert_eq!(ok(&mut c, "optionVar -query cutViewMuteAic;"), json!(1));
    ok(&mut c, "aicButtonPressed();");
    assert_eq!(ok(&mut c, "optionVar -query cutViewMuteAic;"), json!(0));
}

#[test]
fn the_clip_load_and_recent_menus_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source cutView;");
    ok(&mut c, "window cutMenuWin; columnLayout cutMenuLayout; menu cutClipMenu; menu cutLoadMenu; menu cutPlayblastMenu; menu cutViewRecentPlayblastMenu;");
    ok(&mut c, "createCutViewClipMenu(\"cutClipMenu\", 2);");
    assert!(
        ok(&mut c, "menu -query -numberOfItems cutClipMenu;")
            .as_i64()
            .unwrap()
            >= 6
    );
    ok(
        &mut c,
        "cutViewChangePipelineClip(2, 1, 2); createCutViewClipMenu(\"cutClipMenu\", 2);",
    );

    ok(
        &mut c,
        "optionVar -stringValue cutViewRecentPlayblasts \"/tmp/a.png|/tmp/b.png\";",
    );
    ok(&mut c, "createLoadContextMenu(\"cutLoadMenu\");");
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems cutLoadMenu;"),
        json!(4)
    );
    ok(&mut c, "createPlayblastCutViewMenu(\"cutPlayblastMenu\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems cutPlayblastMenu;")
            .as_i64()
            .unwrap()
            >= 5
    );
    ok(&mut c, "createRecentPlayblastMenu();");
    assert_eq!(
        ok(
            &mut c,
            "menu -query -numberOfItems cutPlayblastMenuRecentMenu;"
        ),
        json!(2)
    );
}

#[test]
fn the_buttons_and_layouts_follow_the_state() {
    let mut c = Core::new();
    ok(&mut c, "source cutView;");
    ok(&mut c, "window cutButtonWin; columnLayout cutButtonLayout; checkBox cutLiveCheck; checkBox cutMuteCheck; button cutLoadButton; button cutPlayblastButton; optionMenu cutStepMenu; menuItem -label \"modeling\";");
    ok(
        &mut c,
        "cutViewToggleLiveEdit(\"cutLiveCheck\", 1); updateAicLiveEditButton(\"cutLiveCheck\");",
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value cutLiveCheck;"),
        json!(true)
    );
    ok(
        &mut c,
        "setMuteAicState(1); updateMuteAicButton(\"cutMuteCheck\");",
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value cutMuteCheck;"),
        json!(true)
    );
    ok(&mut c, "optionVar -stringValue cutViewContext \"shotA\"; updateLoadContextAicButton(\"cutLoadButton\");");
    assert_eq!(
        ok(&mut c, "button -query -enable cutLoadButton;"),
        json!(true)
    );
    ok(&mut c, "updatePlayblastAicButton(\"cutPlayblastButton\");");
    assert_eq!(
        ok(&mut c, "button -query -enable cutPlayblastButton;"),
        json!(true)
    );
    ok(&mut c, "cutViewChangePipelineStep(\"modeling\", 1, 1, 1); updateStepSelectorAicButton(\"cutStepMenu\");");
    assert_eq!(
        ok(&mut c, "optionMenu -query -value cutStepMenu;"),
        json!("modeling")
    );
    ok(&mut c, "updateZoomAicButton(\"cutLiveCheck\");");

    ok(
        &mut c,
        "window cutLayoutWin; columnLayout cutSliderLayout; columnLayout cutNoContextLayout;",
    );
    ok(
        &mut c,
        "optionVar -stringValue cutViewContext \"\"; updateNoContextLayout();",
    );
    assert_eq!(
        ok(&mut c, "control -query -visible cutNoContextLayout;"),
        json!(true)
    );
    ok(&mut c, "optionVar -stringValue cutViewContext \"shotA\"; aicContextHasChangedCutView(\"cutSliderLayout\", \"cutNoContextLayout\");");
    assert_eq!(
        ok(&mut c, "control -query -visible cutSliderLayout;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "control -query -visible cutNoContextLayout;"),
        json!(false)
    );
    ok(&mut c, "configUpdateNoContextLayout(\"\");");
    ok(
        &mut c,
        "cutViewVisibilityStateChange(0, \"cutSliderLayout\");",
    );
    assert_eq!(
        ok(&mut c, "control -query -visible cutSliderLayout;"),
        json!(false)
    );
    ok(&mut c, "clearLoadedContext();");
    assert_eq!(ok(&mut c, "optionVar -query cutViewContext;"), json!(""));
}

#[test]
fn the_windows_open_and_take_their_values() {
    let mut c = Core::new();
    ok(&mut c, "source cutView;");
    ok(&mut c, "showPlayblastCutView(\"/tmp/does-not-exist.png\");");
    assert_eq!(
        ok(&mut c, "window -exists cutViewPlayblastWindow;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query cutViewLastPlayblast;"),
        json!("/tmp/does-not-exist.png")
    );
    ok(&mut c, "deleteUI -window cutViewPlayblastWindow;");

    ok(&mut c, "changePipelineStepDialog();");
    assert_eq!(ok(&mut c, "window -exists cutViewStepWindow;"), json!(true));
    ok(&mut c, "deleteUI -window cutViewStepWindow;");
    ok(&mut c, "cutViewSetShotStartTimeUI();");
    assert_eq!(
        ok(&mut c, "window -exists cutViewShotStartWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window cutViewShotStartWindow;");
    ok(&mut c, "cutViewSetShotStartTimeDialog();");
    assert_eq!(ok(&mut c, "window -exists cutViewShotDialog;"), json!(true));
    ok(&mut c, "deleteUI -window cutViewShotDialog;");
    ok(&mut c, "showCutViewDemoDlg();");
    assert_eq!(ok(&mut c, "window -exists cutViewDemoWindow;"), json!(true));
    ok(&mut c, "deleteUI -window cutViewDemoWindow;");
    ok(
        &mut c,
        "showShotVersionSelection(4, 1, 2, \"trackA\", {\"1\", \"2\"});",
    );
    assert_eq!(
        ok(&mut c, "window -exists cutViewVersionWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window cutViewVersionWindow;");

    ok(
        &mut c,
        "optionVar -stringValue cutViewPlayblastFile \"/tmp/also-missing.png\";",
    );
    ok(&mut c, "loadPlayblastCutView();");
    assert_eq!(
        ok(&mut c, "window -exists cutViewPlayblastWindow;"),
        json!(true)
    );
}
