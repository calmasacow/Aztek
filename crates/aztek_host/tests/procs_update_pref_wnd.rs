//! The Preferences page refresh procedures and the safety-mode and renderer helpers.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn every_page_refresh_runs() {
    let mut c = Core::new();
    ok(&mut c, "source updatePrefWndUI; window prefsWin; columnLayout prefsParent;");
    let pages = [
        "Advanced", "Anim", "Appearance", "Assets", "BluePencil", "Camera", "ColorManagement",
        "CommandPortDefaults", "Display", "Dyn", "Elements", "ElementsEditors", "ExternalApps", "FileIO",
        "FileReferences", "Fonts", "Hypershade", "Keys", "Kin", "Manips", "Modeling", "Modules", "NodeEditor",
        "NURBS", "OpenMaya", "Polys", "Rendering", "SaveActions", "Search", "Select", "Settings", "Snap",
        "Sound", "SteeringWheel", "Subdivs", "TrustCenter", "ViewCube", "Windows"
    ];
    ok(&mut c, "prefsUpdate();");
    assert_eq!(ok(&mut c, "optionVar -q prefsUpdatedAll;"), json!(1));
    for page in pages {
        ok(&mut c, &format!("prefsUpdate{page}();"));
        assert_eq!(ok(&mut c, &format!("optionVar -exists prefsUpdated{page};")), json!(true), "{page}");
    }
}

#[test]
fn a_page_puts_its_option_var_into_the_control() {
    let mut c = Core::new();
    ok(&mut c, "source updatePrefWndUI; window prefsFieldWin; textFieldGrp AdvancedName;");
    ok(&mut c, "optionVar -stringValue AdvancedName \"saved name\"; prefsUpdateAdvanced();");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text AdvancedName;"), json!("saved name"));
}

#[test]
fn safety_mode_and_the_renderer_menu_are_updated() {
    let mut c = Core::new();
    ok(&mut c, "source updatePrefWndUI; window prefSafeWin; checkBox SafeModeControl; textScrollList SfMdTextScrollMdlsList;");
    ok(&mut c, "safeModeEnableControls(\"SafeModeControl\", 0);");
    assert_eq!(ok(&mut c, "control -q -en SafeModeControl;"), json!(false));
    ok(&mut c, "sfmdGlobalOptUpdate(1); sfmdMELCmdsUpdate(); sfmdPlugUpdate();");
    assert_eq!(ok(&mut c, "optionVar -q SafeModeGlobalOpt;"), json!(1));
    ok(&mut c, "optionVar -stringValueAppend SafeModeImportModulesList \"os\"; sfmdPythonUpdate();");
    assert_eq!(ok(&mut c, "size(`textScrollList -q -allItems SfMdTextScrollMdlsList`);"), json!(1));

    ok(&mut c, "window prefRenderWin; menu viewportRendererMenu; updateViewportRendererMenu(\"Viewport 2.0\");");
    assert_eq!(ok(&mut c, "optionVar -q viewportRendererMenuCurrent;"), json!("Viewport 2.0"));
}
