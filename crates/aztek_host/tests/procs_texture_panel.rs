//! The UV Editor panel procedures: display switches, window create/remove, tool contexts and UV set menus.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source texturePanel; window texTestWin; columnLayout texTestLayout; createTextureWindow(\"texTestLayout\");");
    "texTestLayout".to_string()
}

#[test]
fn display_switches_write_their_state() {
    let mut c = Core::new();
    let panel = setup(&mut c);
    assert_eq!(ok(&mut c, "textureWindowTextureImage(1, 0);"), json!(0));
    assert_eq!(ok(&mut c, "textureWindowDisplayCheckered(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowDisplayGrid(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowDistortion(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowImageDimming(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowImageRatio(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowImageUnfiltered(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowSolidMap(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowTexBorder(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "snapModePixelSnap(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowUVEditorUVPositionHUD(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowUVEditorIsolateSelectHUD(1, 1);"), json!(1));
    assert_eq!(ok(&mut c, "textureWindowUVEditorDisplayUVStatisticsHUD(1, 1);"), json!(1));

    ok(&mut c, &format!("textureWindowToggleTextureImage(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleGrid(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleImageDimming(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleMapOverlay(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleRatio(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleSnap(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleTileLabels(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleUnfiltered(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, &format!("textureWindowToggleUVDistortion(\"{panel}\", \"textureWindow\");"));
    ok(&mut c, "textureWindowToggleTextureImageOn(\"texTestLayout\", \"textureWindow\"); textureWindowToggleTextureImageOff(\"texTestLayout\", \"textureWindow\");");
    ok(&mut c, "textureWindowToggleCheckerMap(\"texTestLayout\", \"textureWindow\");");
    ok(&mut c, "textureWindowToggleToolbar(); textureWindowToggleCustomShelf();");
}

#[test]
fn checkers_selection_and_windows_are_kept() {
    let mut c = Core::new();
    let panel = setup(&mut c);
    ok(&mut c, "textureWindowTurnOnDisplayCheckerMap();");
    assert_eq!(ok(&mut c, "textureWindowIsDisplayCheckerMap();"), json!(1));
    ok(&mut c, "textureWindowTurnOffDisplayCheckerMap();");
    assert_eq!(ok(&mut c, "textureWindowIsDisplayCheckerMap();"), json!(0));
    ok(&mut c, "textureWindowSetCheckerMapApplyOptionsUpdateTexEditor(1);");
    ok(&mut c, "textureWindowSetAutoLoadTextures(1); textureWindowToggleAutoLoadTextures(0);");
    assert_eq!(ok(&mut c, "optionVar -q textureWindowAutoLoadTextures;"), json!(0));
    ok(&mut c, "textureWindowAutoLoadTextures(\"map1\", \"cube\");");
    assert_eq!(ok(&mut c, "optionVar -q textureWindowAutoLoadUVSet;"), json!("map1"));
    ok(&mut c, &format!("textureWindowSelectImage(1, \"{panel}\"); textureWindowSelectTexture(0, \"{panel}\");"));
    ok(&mut c, "textureWindowSelectConvert(1);");
    assert_eq!(ok(&mut c, "optionVar -q textureWindowSelectConvert;"), json!(1));
    ok(&mut c, &format!("textureWindowShaderFacesMode(\"{panel}\", \"textureWindow\", 1); txtWndRelFacesMode(\"{panel}\", \"textureWindow\", 2);"));
    ok(&mut c, "textureWindowIsUVEditorOpen();");

    ok(&mut c, "initSymmetrizeUVContext(); initUnfold3DContext(); setupHotkeyForSymmetrizeUVContext(); setupHotkeyForUnfold3DContext();");
    ok(&mut c, "teardownHotkeyForSymmetrizeUVContext(); teardownHotkeyForUnfold3DContext(); Unfold3DContextHotkeyScriptJob();");
    ok(&mut c, "SetLastUVBrushTool();");
    ok(&mut c, "resetUVEditorUIToDefault();");
    ok(&mut c, "updateTextureWindow(3);");
    ok(&mut c, "removeTextureWindow(\"texTestLayout\");");
    ok(&mut c, "addTextureWindow(\"texTestLayout\");");
    ok(&mut c, "texturePanel(\"appTextureWindow\");");
    assert_eq!(ok(&mut c, "window -exists appTextureWindow;"), json!(true));
}

#[test]
fn the_channel_menu_and_uv_set_menu_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanel; window texMenuWin; menu texUVMenu;");
    ok(&mut c, "polyCube -n texCube; select -r texCube;");
    ok(&mut c, "updateUVSetMenuWithCopyUVsCmd(\"texUVMenu\", \"Copy \", \"\");");
    assert!(ok(&mut c, "menu -q -numberOfItems texUVMenu;").as_i64().unwrap() >= 1);
    ok(&mut c, "textureWindowColorChannel(1, \"alpha\");");
    assert_eq!(ok(&mut c, "optionVar -q textureWindowColorChannel;"), json!("alpha"));
    ok(&mut c, "textureWindowColorChannel(0, \"\");");
    assert_eq!(ok(&mut c, "optionVar -q textureWindowColorChannel;"), json!("rgb"));
    ok(&mut c, "menuItem -label \"NURBS\" texNurbsItem; optionVar -iv textureWindowNurbsEditUVMode 1; updateNurbsEditUVModeMenuItem(\"texNurbsItem\");");
}
