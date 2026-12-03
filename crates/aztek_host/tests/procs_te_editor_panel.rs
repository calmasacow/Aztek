//! The Time Editor panel: creation and removal, the toolbar, mute/ripple/snap/keep-transition/real-time state, clip
//! edit mode, framing and the Help item.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/te_editor_panel.mel"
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
    ok(&mut c, "source teEditorPanel;");
    for name in [
        "addTimeEditor",
        "createTimeEditor",
        "deleteTimeEditor",
        "onTEMutedChanged",
        "onTERippleChanged",
        "onTESnapToClipChanged",
        "removeTimeEditor",
        "saveStateTimeEditor",
        "teBuildEdHelpMenuItem",
        "teChangeClipEditMode",
        "teClearGlobalVariables",
        "teClipEditModeChanged",
        "teCreateToolBar",
        "teFramePlaybackRange",
        "teGetKeepTransitionsMode",
        "teGetRippleStatus",
        "teGetRootClipId",
        "teIseRealTimeRefreshing",
        "teRefreshEditorMuteButton",
        "teRefreshKeepTransitionsBtn",
        "teRefreshRippleBtn",
        "teRefreshSnappingBtn",
        "teSetKeepTransitionsMode",
        "teToggleEditorMute",
        "teToggleRealTimeRefresh",
        "teToggleRipple",
        "teToggleSnapping",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_panel_and_toolbar_are_made() {
    let mut c = Core::new();
    ok(&mut c, "source teEditorPanel;");
    ok(&mut c, "createTimeEditor(\"teTestPanel\");");
    assert_eq!(ok(&mut c, "window -exists teTestPanel;"), json!(true));
    assert_eq!(
        ok(&mut c, "iconTextCheckBox -exists teRippleButton;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "iconTextCheckBox -exists teSnapButton;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "iconTextCheckBox -exists teMuteButton;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "iconTextCheckBox -exists teKeepTransitionsButton;"),
        json!(true)
    );
    ok(&mut c, "addTimeEditor(\"teAddPanel\");");
    assert_eq!(ok(&mut c, "window -exists teAddPanel;"), json!(true));
    ok(&mut c, "teCreateToolBar(\"\", 1);");
    ok(&mut c, "saveStateTimeEditor(\"teTestPanel\");");
}

#[test]
fn the_toggles_set_and_refresh_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source teEditorPanel;");
    ok(&mut c, "createTimeEditor(\"teTogglePanel\");");
    ok(&mut c, "teToggleRipple(1);");
    assert_eq!(ok(&mut c, "teGetRippleStatus();"), json!(1));
    ok(
        &mut c,
        "teToggleSnapping(1); teToggleEditorMute(1); teToggleRealTimeRefresh(1);",
    );
    assert_eq!(ok(&mut c, "teIseRealTimeRefreshing();"), json!(1));
    ok(&mut c, "teSetKeepTransitionsMode(0);");
    assert_eq!(ok(&mut c, "teGetKeepTransitionsMode();"), json!(0));
    ok(
        &mut c,
        "onTERippleChanged(); onTESnapToClipChanged(); onTEMutedChanged();",
    );
    ok(&mut c, "teRefreshRippleBtn(0); teRefreshSnappingBtn(0); teRefreshEditorMuteButton(0); teRefreshKeepTransitionsBtn(1);");
    assert_eq!(
        ok(&mut c, "iconTextCheckBox -query -value teRippleButton;"),
        json!(false)
    );
    ok(
        &mut c,
        "teToggleRipple(0); teToggleSnapping(0); teToggleEditorMute(0);",
    );
}

#[test]
fn clip_mode_framing_and_help_answer() {
    let mut c = Core::new();
    ok(&mut c, "source teEditorPanel;");
    ok(&mut c, "createTimeEditor(\"teModePanel\");");
    ok(&mut c, "teChangeClipEditMode(\"trim\");");
    assert_eq!(
        ok(&mut c, "optionVar -query teEditorClipMode;"),
        json!("trim")
    );
    ok(&mut c, "teClipEditModeChanged();");
    ok(&mut c, "teFramePlaybackRange(\"\");");
    assert_eq!(ok(&mut c, "teGetRootClipId();"), json!(-1));
    ok(
        &mut c,
        "window teHelpWin; columnLayout teHelpLayout; menu teHelpMenu;",
    );
    ok(&mut c, "teBuildEdHelpMenuItem(\"teHelp\", \"teHelpMenu\");");
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems teHelpMenu;"),
        json!(1)
    );
    ok(&mut c, "removeTimeEditor(\"teModePanel\"); deleteTimeEditor(\"teModePanel\"); teClearGlobalVariables();");
}
