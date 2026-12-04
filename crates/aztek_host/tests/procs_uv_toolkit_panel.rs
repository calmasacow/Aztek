//! The UV Toolkit panel: its frames and menus, the component-mode buttons, frame drag/drop and reset state.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source UVToolkitPanel;");
    ok(c, "window uvWin; columnLayout uvCol;");
    ok(c, "UVToolkitPanel();");
}

#[test]
fn the_panel_and_frames_are_built() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "control -exists uvToolkit;"), json!(true));
    ok(&mut c, "UVToolkitBuildPanel(1);");
    assert_eq!(ok(&mut c, "frameLayout -exists uvTkFrameTransform;"), json!(true));
    assert_eq!(ok(&mut c, "button -exists uvTkVertexButton;"), json!(true));
    ok(&mut c, "UVToolkitBuildMenus();");
    ok(&mut c, "uvTkTurnAllFrames(1);");
    assert_eq!(ok(&mut c, "optionVar -q uvTkFrameTransform_collapse;"), json!(1));
    ok(&mut c, "uvTkTurnAllFrames(0); uvTkResetLayout();");
    assert_eq!(ok(&mut c, "optionVar -q uvTkFrameTransform_collapse;"), json!(0));
    ok(&mut c, "uvTkResetAllSettings();");
}

#[test]
fn every_mode_and_deselect_callback_runs() {
    let mut c = Core::new();
    setup(&mut c);
    let modes = [
        ("UVToolkitVertexModeCB", "vertex"),
        ("UVToolkitEdgeModeCB", "edge"),
        ("UVToolkitFaceModeCB", "face"),
        ("UVToolkitUVsModeCB", "uv"),
        ("UVToolkitUVShellModeCB", "shell"),
    ];
    for (callback, mode) in modes {
        ok(&mut c, &format!("{callback}();"));
        assert_eq!(ok(&mut c, "optionVar -q uvToolkitLastMode;"), json!(mode));
    }
    ok(&mut c, "UVToolkitDeselectVertexCB();");
    assert_eq!(ok(&mut c, "optionVar -q uvToolkitLastMode;"), json!("vertex"));
    ok(&mut c, "UVToolkitDeselectEdgeCB(); UVToolkitDeselectFaceCB(); UVToolkitDeselectUVsCB();");
}

#[test]
fn frame_drag_drop_and_modifier_state_work() {
    let mut c = Core::new();
    setup(&mut c);
    let drag = ok(&mut c, "uvTkDragFrameCB(\"uvTkFrameTransform\", 10, 20, 0);");
    assert_eq!(drag.as_array().unwrap()[0], json!("uvTkFrameTransform"));
    ok(&mut c, "uvTkDropFrameCB(\"uvTkFrameSelect\", \"uvTkFrameProject\", {}, 10, 20, 0);");
    assert!(ok(&mut c, "optionVar -q uvToolkitFrameOrder;").as_str().unwrap().contains("uvTkFrameSelect"));
    assert!(ok(&mut c, "uvTkIsCtrlHeld();").is_number());
    assert!(ok(&mut c, "uvTkIsShiftHeld();").is_number());
    ok(&mut c, "uvTkPanelSeparatorMoved();");
    assert!(ok(&mut c, "optionVar -q uvToolkitSeparator;").as_i64().unwrap() >= 1);
}

#[test]
fn the_frame_menu_and_dock_controls_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "uvTkBuildFrameRMBMenu(\"uvTkRMBMenu\");");
    assert_eq!(ok(&mut c, "menu -exists uvTkRMBMenu;"), json!(true));
    assert!(ok(&mut c, "menu -q -numberOfItems uvTkRMBMenu;").as_i64().unwrap() >= 3);
    ok(&mut c, "createUVToolkitDockControl();");
    assert_eq!(ok(&mut c, "control -exists uvToolkit;"), json!(true));
}
