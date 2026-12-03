//! The GPU cache creation window, its menu and its preference controls and callbacks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn prefs(c: &mut Core) {
    ok(c, "source gpuCacheCreateUI; window gpuPrefsWin; prefsCreateGpuCache();");
}

#[test]
fn the_preferences_defaults_are_installed_and_restored() {
    let mut c = Core::new();
    prefs(&mut c);
    ok(&mut c, "prefsSetOptVarToDefaultGpuCache();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxNumOfBuffers;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxVram;"), json!(2048));
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheAllAutomatic;"), json!(1));

    ok(&mut c, "optionVar -iv gpuCacheMaxVram 4096; prefsHoldCurrentStateGpuCache(\"save\"); optionVar -iv gpuCacheMaxVram 128; prefsHoldCurrentStateGpuCache(\"restore\");");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxVram;"), json!(4096));
    ok(&mut c, "prefsUpdateGpuCache();");
    assert_eq!(ok(&mut c, "intFieldGrp -q -value gpuCacheMaxVramField;"), json!([4096]));
}

#[test]
fn the_automatic_switches_guard_their_fields() {
    let mut c = Core::new();
    prefs(&mut c);

    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheMaxVramChk; intFieldGrp -e -value 1024 gpuCacheMaxVramField; gpuCacheMaxVramAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxVram;"), json!(1024));
    assert_eq!(ok(&mut c, "control -q -en gpuCacheMaxVramField;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 1 gpuCacheMaxVramChk; gpuCacheMaxVramAutoChanged();");
    assert_eq!(ok(&mut c, "control -q -en gpuCacheMaxVramField;"), json!(false));

    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheBackgroundReadingChk; gpuCacheBackgroundReadingAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheBackgroundReading;"), json!(0));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheBackgroundReadingRefreshChk; gpuCacheBackgroundReadingRefreshAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheBackgroundReadingRefresh;"), json!(0));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheDisableVertexArraysChk; gpuCacheDisableVertexArraysAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheDisableVertexArrays;"), json!(0));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheGlSelectionModeChk; gpuCacheGlSelectionModeAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheGlSelectionMode;"), json!(0));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheLowVRamOperationChk; gpuCacheLowVRamOperationAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheLowVRamOperation;"), json!(0));

    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheMaxNumOfBuffersChk; intFieldGrp -e -value 3 gpuCacheMaxNumOfBuffersField; gpuCacheMaxNumOfBuffersAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxNumOfBuffers;"), json!(3));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheMinVerticesPerShapeChk; intFieldGrp -e -value 12 gpuCacheMinVerticesPerShapeField; gpuCacheMinVerticesPerShapeAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMinVerticesPerShape;"), json!(12));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheSelectionSurfaceThresholdChk; intFieldGrp -e -value 700 gpuCacheSelectionSurfaceThresholdField; gpuCacheSelectionSurfaceThresholdAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheSelectionSurfaceThreshold;"), json!(700));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheSelectionWireThresholdChk; intFieldGrp -e -value 300 gpuCacheSelectionWireThresholdField; gpuCacheSelectionWireThresholdAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheSelectionWireThreshold;"), json!(300));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheTwoSidedLightingChk; gpuCacheTwoSidedLightingAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheTwoSidedLighting;"), json!(0));
    ok(&mut c, "checkBoxGrp -e -v1 0 gpuCacheUvCoordinatesChk; intFieldGrp -e -value 2 gpuCacheUvCoordinatesField; gpuCacheUvCoordinatesAutoChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheUvCoordinates;"), json!(2));

    ok(&mut c, "checkBoxGrp -e -v1 1 gpuCacheAllAutomaticChk; gpuCacheAllAutomaticChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheAllAutomatic;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxVram;"), json!(1));
}

#[test]
fn integer_fields_are_clamped_and_refreshed() {
    let mut c = Core::new();
    prefs(&mut c);
    ok(&mut c, "intFieldGrp -e -value 0 gpuCacheMaxNumOfBuffersField; intFieldGrp -e -value 10 gpuCacheMaxVramField; intFieldGrp -e -value -2 gpuCacheMinVerticesPerShapeField; gpuCacheIntFieldsChanged();");
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxNumOfBuffers;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMaxVram;"), json!(64));
    assert_eq!(ok(&mut c, "optionVar -q gpuCacheMinVerticesPerShape;"), json!(0));
    ok(&mut c, "optionVar -iv gpuCacheSelectionSurfaceThreshold 55; gpuCacheRefreshValueCtrls();");
    assert_eq!(ok(&mut c, "intFieldGrp -q -value gpuCacheSelectionSurfaceThresholdField;"), json!([55]));
}

#[test]
fn the_window_menu_and_creation_guard_work() {
    let mut c = Core::new();
    ok(&mut c, "source gpuCacheCreateUI; window gpuMenuWin; menu gpuMenu; buildGpuCacheMenu(\"gpuMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems gpuMenu;"), json!(3));
    ok(&mut c, "gpuCacheCreateUI();");
    assert_eq!(ok(&mut c, "window -exists gpuCacheCreateWindow;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists gpuCacheDirectoryField;"), json!(true));
    ok(&mut c, "gpuCacheDeleteUI();");
    assert_eq!(ok(&mut c, "window -exists gpuCacheCreateWindow;"), json!(false));

    ok(&mut c, "polyCube -n gpuCube; gpuCacheManyShapesDialog(100000);");
    ok(&mut c, "optionVar -remove gpuCacheTwoSidedLighting; gpuCacheSyncSettingsWithPlugin();");
    assert_eq!(ok(&mut c, "optionVar -exists gpuCacheTwoSidedLighting;"), json!(true));
}
