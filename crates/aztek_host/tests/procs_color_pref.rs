//! The Colour Settings window: tabs, every palette page, index updates, saved colours and the cut slider dialog.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn pages(c: &mut Core) {
    ok(c, "source colorPrefWnd; colorPrefWnd(); window colorPrefTestWin; columnLayout colorPrefTestParent;");
    let calls = [
        "createActiveAnimationColorsUI", "createActiveArtisanColorsUI", "createActiveComponentColorsUI",
        "createActiveDeformerColorsUI", "createActiveGeneralColorsUI", "createActiveManipulatorColorsUI",
        "createActiveObjectColorsUI", "createActiveSMPColorsUI",
        "createDormantAnimationColorsUI", "createDormantComponentColorsUI", "createDormantDeformerColorsUI",
        "createDormantGeneralColorsUI", "createDormantModelingColorsUI", "createDormantObjectColorsUI",
        "createDormantSMPColorsUI",
        "createGeneral3dViewsColorsUI", "createGeneralAnimationColorsUI", "createGeneralAnimationEditorColorsUI",
        "createGeneralCutSliderColorsUI", "createGeneralDopeSheetColorsUI", "createGeneralHypergraphColorsUI",
        "createGeneralNodeEditorColorsAttributeTypesUI", "createGeneralNodeEditorColorsNodeTypesUI",
        "createGeneralNodeEditorColorsUI", "createGeneralOutlinerColorsUI", "createGeneralRetimeToolColorsUI",
        "createGeneralScriptEditorColorsUI", "createGeneralTimeEditorColorsUI", "createGeneralTimeSliderColorsUI",
        "createGeneralUserDefinedColorsUI", "createHeadsUpDisplayColorsUI", "createIKFKBlendingColorsUI",
        "createMomaEditorColorsUI", "createRenderViewColorsUI", "createColorPrefFrame_general_cachedPlayback",
        "createColorPrefFrame_general_graphEditor"
    ];
    for call in calls {
        ok(c, &format!("{call}(\"colorPrefTestParent\");"));
    }
}

#[test]
fn the_window_tabs_and_pages_are_built() {
    let mut c = Core::new();
    pages(&mut c);
    assert_eq!(ok(&mut c, "window -exists colorPrefWin;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists colorPrefTabs;"), json!(true));
    ok(&mut c, "colorPrefOpenToFrame(\"active\");");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex colorPrefTabs;"), json!(2));
    ok(&mut c, "colorPrefOpenToFrame(\"dormant\");");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex colorPrefTabs;"), json!(3));
    ok(&mut c, "colorPrefOpenToFrame(\"user\");");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex colorPrefTabs;"), json!(4));
}

#[test]
fn colours_and_saved_values_are_updated() {
    let mut c = Core::new();
    pages(&mut c);
    ok(&mut c, "optionVar -fv colorPrefR 0.1; optionVar -fv colorPrefG 0.2; optionVar -fv colorPrefB 0.3;");
    ok(&mut c, "updateColorIndexColor(\"background\");");
    let rgb = ok(&mut c, "colorIndex -q 1;");
    assert!((rgb.as_array().unwrap()[0].as_f64().unwrap() - 0.1).abs() < 1e-6);
    ok(&mut c, "updateActiveIndexColor(\"selected\"); updateDormantIndexColor(\"dormant\");");
    ok(&mut c, "colorIndex -active 3 0.5 0.5 0.5; colorIndex -dormant 5 0.4 0.4 0.4;");
    ok(&mut c, "colorPrefSaveOptionVars();");
    assert_eq!(ok(&mut c, "size(`optionVar -q colorPrefSavedColors`);"), json!(31));
    ok(&mut c, "colorPrefResetToDefaultOptionVars(); colorPrefResetToSavedOptionVars();");

    ok(&mut c, "window colorFieldsWin; floatFieldGrp colorPrefRField; floatFieldGrp colorPrefGField; floatFieldGrp colorPrefBField;");
    ok(&mut c, "floatFieldGrp -e -value 0.2 colorPrefRField; floatFieldGrp -e -value 0.3 colorPrefGField; floatFieldGrp -e -value 0.4 colorPrefBField;");
    ok(&mut c, "updateRGBColor(\"background\");");
    assert_eq!(ok(&mut c, "optionVar -q colorPrefG;"), json!(0.3));
    ok(&mut c, "updateOPACITYColor(\"selected\"); updateRGBOptionVar(\"background\"); updateColorPrefUI(); colorPrefUpdateGeneral(\"colorPrefTestParent\");");
    ok(&mut c, "colorIndexSliderGrp colorPrefTestIndex -min 1 -max 31 -value 7; changeColorIndex(\"colorPrefTestIndex\");");
    assert_eq!(ok(&mut c, "optionVar -q colorPrefLastIndex;"), json!(7));
}

#[test]
fn the_cut_slider_dialog_opens() {
    let mut c = Core::new();
    pages(&mut c);
    ok(&mut c, "cutSliderPipelineStepsDialog(\"selected\");");
    assert_eq!(ok(&mut c, "window -exists colorPrefCutSliderDialog;"), json!(true));
    ok(&mut c, "cutSliderPipelineStepsDialogUI();");
    assert_eq!(ok(&mut c, "window -exists colorPrefCutSliderDialog;"), json!(true));
}
