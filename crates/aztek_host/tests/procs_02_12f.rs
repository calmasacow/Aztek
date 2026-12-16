//! The Preferences window's global procedures: up axis, units, the page builders, their callbacks and the small
//! helpers, as createPrefWndUI.mel defines them.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source createPrefWndUI;");
    ok(c, "source loadAnimMenuLibrary;");
    ok(c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefParityWindow`;");
    ok(c, "global string $gMainWindow; $gMainWindow = \"prefParityWindow\";");
    ok(c, "global string $gCommandWindow; $gCommandWindow = \"prefParityWindow\";");
    ok(c, "global string $gPlayBackSlider; $gPlayBackSlider = \"timeControl1\";");
    ok(c, "global string $gChannelBoxName; $gChannelBoxName = \"mainChannelBox\";");
    ok(c, "global string $gHelpLanguage; $gHelpLanguage = \"en_US\";");
    ok(c, "global string $gAvailableLanguages[]; $gAvailableLanguages = {\"en_US:English\"};");
    ok(c, "global string $gMayaVersionYear; $gMayaVersionYear = \"2026\";");
    ok(c, "global string $gSelItems[]; $gSelItems = {\"handle\", \"joint\", \"light\", \"camera\", \"polymesh\"};");
    ok(c, "global int $gCustomSelPriority[]; $gCustomSelPriority = {1, 1, 1, 1, 1};");
}

fn check_names(c: &mut Core) {
    let names = [
        "prefWndToggleShowPlaneHandles", "prefWndToggleShowPivotManipHandle", "prefApplyWorkingMode", "setUpAxis",
        "toggleMenuBarsInPanels", "setShowEditorInMainWindow", "prefExprEdTextEditor", "linearUnits_uiToMel",
        "getCadenceLineWorkingUnitInFPS", "prefWndUnitsChanged", "UpdatePlaybackAndAnimationRanges",
        "RoundCurrentTimeAndPlaybackAnimationRanges", "prefWndTimeUnitsChanged", "dynPrefSetRunup",
        "prefWndAnimOptionChanged", "updatePlaybackLoopingRadioButton", "prefWndUpdateFrameRateList",
        "prefWndUpdateTimeDisplayMenu", "prefSelChildHighlightModeChanged", "prefSelectPriorListChanged",
        "prefSelectPriorValChanged", "prefSelectPriorModeChanged", "prefsChangeOutputType",
        "printDpiSettingChangeWarning", "prefWndIntScaleChanged", "defaultVertexNormalMethodChanged_CB",
        "defaultSmoothDrawTypeChanged_CB", "globalSmoothDrawTypeChanged_CB", "prefsChangeToolType",
        "prefsChangeNodeNameScheme", "prefPolyChangeMaterial", "prefPolyMaterialBlend", "prefPolyUpdateCulling",
        "prefPolyChangeCulling", "prefAnimDefaultTangentWeightChanged", "prefAnimTangentsChanged",
        "prefAutoKeyCharacterChanged", "prefWndHelpLanguageChanged", "prefWndHelpLocationModeUpdate",
        "prefWndHelpLocationValueUpdate", "prefWndHelpLocationBrowserCallBack", "prefWndHelpLocationBrowser",
        "prefWndViewCubePositionChanged", "prefWndViewCubeSizeChanged", "prefWndViewOpacityChanged",
        "prefInteractionModeChanged", "saveInteractionModePrefChanges", "prefsCreateAppearance",
        "prefsCreateElements", "disablePrefsUILanguageForEnv", "enableLanguageItem",
        "internationalizedLanguageLabel", "prefsSwitchUILanguageMode", "prefUILanguageChanged",
        "prefsCreateWindows", "getDefaultLocalHelpLocationFromTextFile", "prefsCreateDisplay",
        "updateVP2RenderingEngine", "textureMakePowerOfTwo", "prefSetSwatchGenSize",
        "prefSetMaterialLoadingMode", "updateCadenceLineWorkingUnit", "prefAnimEdCadenceLineChanged",
        "prefGraphEdValueLineDisplayChanged", "prefGraphEdValueLineIntervalChanged",
        "prefGraphEdValueMinLinesChanged", "prefTimeEditorGranularityChanged",
        "prefTimeEditorSnapToleranceChanged", "prefTimeEditorMinimumClipWidthChanged",
        "prefTimeEditorInputAudioRateChanged", "updateMaxTextureResolution", "prefsCreateNURBS",
        "prefsCreatePolys", "prefsCreateSubdivs", "prefsCreateFonts", "prefBPGlobalPressureCurveKeyChanged",
        "prefSetBPGlobalPressureCurveInterpolation", "prefsCreateBluePencil", "prefsCreateManips",
        "prefsCreateSettings", "changeQuadDrawOM", "changeQuadDrawPresetOM", "prefsCreateAnim",
        "prefsCreateModeling", "prefsCreateNodeEditorSync", "prefsCreateNodeEditor",
        "prefsCreateHypershadeSync", "prefsCreateHypershade", "prefEvaluationModeChanged",
        "changeUseComponentTagsPrefsCallback", "weightsColorChanged", "weightsColorRampChanged",
        "weightsColorRampKeyChanged", "weightsColorSetRampKey", "weightsColorPreset", "prefsCreateKeys",
        "prefsCreateFileReferences", "prefsCreateSearch", "prefsCreateSelect", "prefsCreateSnap",
        "prefsCreateSound", "onColorMgtEnabledCheckBoxChange", "onColorMgtConfigFileEnableCheckBoxChange",
        "onColorMgtOCIORulesEnabledCheckBoxChange", "onColorMgtConfigFilePathTextFieldChange",
        "onColorMgtUserTransformPathTextFieldChange", "onColorMgtConfigPathBrowse",
        "onColorMgtUserTransformPathBrowse", "onColorMgtTransformOptionMenuChange",
        "onColorMgtRenderingSpaceOptionMenuChange", "onColorMgtPrefsViewOptionMenuChange",
        "onColorMgtPrefsDisplayOptionMenuChange", "onColorMgtPrefsViewTransformOptionMenuChange",
        "colorMgtRemoveTransform", "onColorMgtRemoveTransform", "enableColorMgtPrefsWidgets",
        "onColorMgtEnabledChanged", "onColorMgtChanged", "onColorMgtConfigFileEnabledChanged",
        "onColorMgtConfigFilePathChanged", "onColorMgtRenderingSpaceChanged",
        "onColorMgtPrefsViewTransformChanged", "onColorMgtUserPrefsChanged",
        "prefColorMgtPolicyLocationBrowser", "onColorMgtExportPolicy", "onColorMgtPolicyFileTextFieldChanged",
        "createColorUserTransformSettings", "changeFloatingPointRenderTargetFormatCM",
        "floatingPointRenderTargetFormatChangedCM", "onFloatingPointRenderTargetEnabledCheckboxChangeCM",
        "onFloatingPointRenderTargetAttributeChangeCM", "updateFloatingPointRenderTargetCM",
        "prefsCreateColorManagement", "prefsCreateKin", "prefsCreateAssets", "prefsCreateCamera",
        "prefsCreateViewCube", "prefsCreateSteeringWheel", "prefsCreateDyn", "setTimeChangeUndoConsolidation",
        "prefsCreateAdvanced", "onPreferredRendererChange", "prefsCreateRendering",
        "updatePreferredRendererSel", "updateRenderLayerSystem", "renderLayerSystem_PreferenceFromLabel",
        "renderLayerSystem_LabelFromPreference", "prefSetProjectVars", "prefSetProjectDir",
        "prefBrowseForFolder", "prefsCreateFileIO", "prefsCreateModules", "prefsCreateOpenMaya",
        "validFontMenuOptionItem", "onTrustCenterPathAddButton", "onTrustCenterPathRemoveButton",
        "onTrustCenterCmdAddButton", "onTrustCenterCmdRemoveButton", "prefsCreateSafeModeMELSecPrefs",
        "prefsCreateSafeModePythonSecPrefs", "prefsCreateSafeModePlugSecPrefs", "prefsCreateTrustCenter",
        "prefsCreateSaveActions", "prefSetCmdPath", "prefBrowseCmdPath", "prefsExternalApplications",
        "updateLineWidth", "renderingEngine_LabelFromPreference", "renderingEngine_PreferenceFromLabel",
        "getPreferredRenderingEngineAndOverrideFlag", "getPreferredRenderingEngine",
        "fixOldVp2RenderingEnginePreference",
    ];
    assert_eq!(names.len(), 172);
    for name in names {
        let what = ok(c, &format!("whatIs {name};"));
        let text = what.as_str().unwrap_or("");
        assert!(text.starts_with("Procedure found in: "), "whatIs {name} gave {what}");
    }
}

fn build_pages(c: &mut Core) {
    let builders = [
        "prefsCreateAppearance", "prefsCreateElements", "prefsSwitchUILanguageMode", "prefsCreateWindows",
        "prefsCreateDisplay", "prefsCreateNURBS", "prefsCreatePolys", "prefsCreateSubdivs", "prefsCreateFonts",
        "prefsCreateBluePencil", "prefsCreateManips", "prefsCreateSettings", "prefsCreateAnim",
        "prefsCreateModeling", "prefsCreateNodeEditor", "prefsCreateHypershade", "prefsCreateKeys",
        "prefsCreateFileReferences", "prefsCreateSearch", "prefsCreateSelect", "prefsCreateSnap",
        "prefsCreateSound", "prefsCreateColorManagement", "prefsCreateKin", "prefsCreateAssets",
        "prefsCreateCamera", "prefsCreateViewCube", "prefsCreateSteeringWheel", "prefsCreateDyn",
        "prefsCreateAdvanced", "prefsCreateRendering", "prefsCreateFileIO", "prefsCreateModules",
        "prefsCreateOpenMaya", "prefsCreateSafeModeMELSecPrefs", "prefsCreateSafeModePythonSecPrefs",
        "prefsCreateSafeModePlugSecPrefs", "prefsCreateTrustCenter", "prefsCreateSaveActions",
        "prefsExternalApplications",
    ];
    let mut errors = Vec::new();
    for name in builders {
        if let Err(e) = c.mel_checked(&format!("{name};")) {
            errors.push(format!("{name}: {e}"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

fn run_batch_script(_c: &mut Core) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/create_pref_wnd_ui.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    let status = aztek_host::batch_run(&args);
    assert_eq!(status, 0);
}


fn run_callbacks(c: &mut Core) {
    ok(c, "source createPrefWndUI;");
    for name in [
        "prefsCreateAppearance", "prefsCreateElements", "prefsCreateWindows", "prefsCreateDisplay",
        "prefsCreateNURBS", "prefsCreatePolys", "prefsCreateSubdivs", "prefsCreateFonts", "prefsCreateBluePencil",
        "prefsCreateManips", "prefsCreateSettings", "prefsCreateAnim", "prefsCreateModeling",
        "prefsCreateNodeEditor", "prefsCreateHypershade", "prefsCreateKeys", "prefsCreateSelect",
        "prefsCreateColorManagement", "prefsCreateKin", "prefsCreateAssets", "prefsCreateCamera",
        "prefsCreateViewCube", "prefsCreateSteeringWheel", "prefsCreateDyn", "prefsCreateAdvanced",
        "prefsCreateRendering", "prefsCreateFileIO", "prefsCreateModules", "prefsCreateOpenMaya",
        "prefsCreateSafeModeMELSecPrefs", "prefsCreateSafeModePythonSecPrefs", "prefsCreateSafeModePlugSecPrefs",
        "prefsCreateTrustCenter", "prefsCreateSaveActions", "prefsExternalApplications",
    ] {
        ok(c, &format!("{name};"));
    }

    for call in [
        "prefWndToggleShowPlaneHandles 1;", "prefWndToggleShowPlaneHandles 0;",
        "prefWndToggleShowPivotManipHandle 1;", "prefWndToggleShowPivotManipHandle 0;",
        "prefApplyWorkingMode;", "toggleMenuBarsInPanels 1;", "toggleMenuBarsInPanels 0;",
        "setShowEditorInMainWindow 1;", "setShowEditorInMainWindow 0;",
        "prefExprEdTextEditor 1;", "prefExprEdTextEditor 0;",
        "prefWndUnitsChanged \"linear\";", "prefWndUnitsChanged \"angular\";",
        "UpdatePlaybackAndAnimationRanges;", "RoundCurrentTimeAndPlaybackAnimationRanges;",
        "prefWndTimeUnitsChanged \"timeSliderTimeOpts\";", "dynPrefSetRunup 1;", "dynPrefSetRunup 0;",
        "prefWndAnimOptionChanged 1;", "prefWndAnimOptionChanged 0;", "updatePlaybackLoopingRadioButton;",
        "prefWndUpdateFrameRateList \"timeSliderTimeOpts\";", "prefWndUpdateTimeDisplayMenu;",
        "prefSelChildHighlightModeChanged;", "prefSelectPriorListChanged;", "prefSelectPriorValChanged;",
        "prefSelectPriorModeChanged;", "prefsChangeOutputType 1;", "printDpiSettingChangeWarning;",
        "prefWndIntScaleChanged;", "defaultVertexNormalMethodChanged_CB;", "defaultSmoothDrawTypeChanged_CB;",
        "globalSmoothDrawTypeChanged_CB;", "prefsChangeToolType 1;", "prefsChangeNodeNameScheme 1;",
        "prefPolyChangeMaterial;", "prefPolyMaterialBlend;", "prefPolyUpdateCulling;", "prefPolyChangeCulling;",
        "prefAnimDefaultTangentWeightChanged;", "prefAnimTangentsChanged 0;", "prefAnimTangentsChanged 1;",
        "prefAutoKeyCharacterChanged;", "prefWndHelpLanguageChanged;", "prefWndHelpLocationModeUpdate;",
        "prefWndHelpLocationValueUpdate;", "prefWndHelpLocationBrowserCallBack \"/tmp\" \"\";",
        "prefWndViewCubePositionChanged;", "prefWndViewCubeSizeChanged;", "prefWndViewOpacityChanged;",
        "prefInteractionModeChanged;", "saveInteractionModePrefChanges;",
        "disablePrefsUILanguageForEnv;", "enableLanguageItem \"en_US\";", "internationalizedLanguageLabel \"en_US\";",
        "prefUILanguageChanged;", "getDefaultLocalHelpLocationFromTextFile;",
        "updateVP2RenderingEngine;", "prefSetSwatchGenSize;", "prefSetMaterialLoadingMode;",
        "updateCadenceLineWorkingUnit;", "prefAnimEdCadenceLineChanged;", "prefGraphEdValueLineDisplayChanged;",
        "prefGraphEdValueLineIntervalChanged 2.0;", "prefGraphEdValueMinLinesChanged 2.0;",
        "prefTimeEditorGranularityChanged 10;", "prefTimeEditorSnapToleranceChanged 5;",
        "prefTimeEditorMinimumClipWidthChanged 8;", "prefTimeEditorInputAudioRateChanged;",
        "updateMaxTextureResolution 1000;", "prefBPGlobalPressureCurveKeyChanged;",
        "prefSetBPGlobalPressureCurveInterpolation;", "changeQuadDrawOM;", "changeQuadDrawPresetOM;",
        "prefEvaluationModeChanged;", "changeUseComponentTagsPrefsCallback;",
        "weightsColorChanged \"weightsColorOutOfRange\" \"orc\";", "weightsColorRampChanged;",
        "weightsColorRampKeyChanged;", "weightsColorSetRampKey;", "weightsColorPreset 1;",
        "prefSetProjectVars 0;", "prefSetProjectVars 1;", "prefSetProjectVars 2;", "prefSetProjectVars 3;",
        "prefSetProjectDir 0 \"/tmp\" \"\";", "validFontMenuOptionItem \"OpenGL\" \"vp2RenderingEngineMenu\";",
        "onTrustCenterPathRemoveButton;", "onTrustCenterCmdRemoveButton \"TrustCenterCommandsList\" \"TrustCenterTextScrollCmdsList\";",
        "prefSetCmdPath \"viewimage\";", "updateLineWidth 2.0;",
        "renderingEngine_LabelFromPreference \"OpenGL\";", "renderingEngine_LabelFromPreference \"OpenGLCoreProfile\";",
        "renderingEngine_PreferenceFromLabel \"OpenGL Core Profile\";",
        "getPreferredRenderingEngineAndOverrideFlag;", "getPreferredRenderingEngine;",
        "fixOldVp2RenderingEnginePreference;", "onPreferredRendererChange;", "updatePreferredRendererSel;",
        "updateRenderLayerSystem;", "renderLayerSystem_PreferenceFromLabel \"Render Setup\";",
        "renderLayerSystem_LabelFromPreference 1;",
        "onColorMgtEnabledCheckBoxChange;",
        "onColorMgtOCIORulesEnabledCheckBoxChange;", "onColorMgtConfigFilePathTextFieldChange;",
        "onColorMgtConfigPathBrowse;",
        "onColorMgtUserTransformPathBrowse;", "onColorMgtRenderingSpaceOptionMenuChange;",
        "onColorMgtPrefsViewOptionMenuChange;", "onColorMgtPrefsDisplayOptionMenuChange;",
        "onColorMgtPrefsViewTransformOptionMenuChange;", "colorMgtRemoveTransform \"Test\" \"renderingSpace\";",
        "onColorMgtRemoveTransform \"renderingSpaceName\" \"renderingSpace\";", "enableColorMgtPrefsWidgets;",
        "onColorMgtEnabledChanged;", "onColorMgtChanged;", "onColorMgtConfigFileEnabledChanged;",
        "onColorMgtConfigFilePathChanged;", "onColorMgtRenderingSpaceChanged;",
        "onColorMgtPrefsViewTransformChanged;", "onColorMgtUserPrefsChanged;",
        "prefColorMgtPolicyLocationBrowser;", "onColorMgtExportPolicy;", "onColorMgtPolicyFileTextFieldChanged;",
        "createColorUserTransformSettings \"renderingSpaceName\" \"rendering space\";",
        "changeFloatingPointRenderTargetFormatCM;", "floatingPointRenderTargetFormatChangedCM;",
        "onFloatingPointRenderTargetEnabledCheckboxChangeCM;", "onFloatingPointRenderTargetAttributeChangeCM;",
        "updateFloatingPointRenderTargetCM 1;",
        "prefWndHelpLocationBrowser;", "prefBrowseForFolder 1;", "prefBrowseCmdPath \"viewimage\";",
        "onTrustCenterPathAddButton;",
        "onTrustCenterCmdAddButton \"TrustCenterCommandsList\" \"TrustCenterTextScrollCmdsList\";",
    ] {
        ok(c, call);
    }
    // OCIO v2 hides this field. Supply it explicitly to exercise the legacy callback.
    ok(c, r#"if (!`textField -exists colorManagementUserTransformPathTextField`) textField colorManagementUserTransformPathTextField;"#);
    ok(c, r#"textField -edit -text "transforms" colorManagementUserTransformPathTextField;"#);
    ok(c, "onColorMgtUserTransformPathTextFieldChange;");
    assert_eq!(ok(c, "optionVar -query prefCMUserTransformPath;"), json!("transforms"));

    // The colour management callbacks also update the option variables.
    assert_eq!(ok(c, "optionVar -query prefCMEnabled;"), json!(1));
    for enabled in [1, 0] {
        ok(c, &format!("checkBoxGrp -edit -value1 {enabled} colorManagementEnableConfigurationFileCheckBox;"));
        ok(c, "onColorMgtConfigFileEnableCheckBoxChange;");
        assert_eq!(ok(c, "optionVar -query prefCMConfigFileEnabled;"), json!(enabled));
    }
    assert_eq!(ok(c, "optionVar -query animEdCadenceLineType;"), json!(3));
    assert_eq!(ok(c, "optionVar -query timeEditorGranularity;"), json!(10));
}

fn check_units(c: &mut Core) {
    ok(c, "upAxis -axis z;");
    ok(c, "setUpAxis \"y\";");
    assert_eq!(ok(c, "upAxis -query -axis;"), json!("y"));
    ok(c, "setUpAxis \"z\";");
    assert_eq!(ok(c, "upAxis -query -axis;"), json!("z"));
    ok(c, "setUpAxis \"sideways\";");
    assert_eq!(ok(c, "upAxis -query -axis;"), json!("z"));

    assert_eq!(ok(c, "linearUnits_uiToMel(\"Millimeter\");"), json!("millimeter"));
    assert_eq!(ok(c, "linearUnits_uiToMel(\"inch\");"), json!("inch"));
    assert_eq!(ok(c, "textureMakePowerOfTwo(500);"), json!(512));
    assert_eq!(ok(c, "textureMakePowerOfTwo(700);"), json!(512));
    assert_eq!(ok(c, "textureMakePowerOfTwo(800);"), json!(1024));

    ok(c, "currentUnit -time film;");
    assert!((ok(c, "getCadenceLineWorkingUnitInFPS();").as_f64().unwrap() - 24.0).abs() < 1e-9);
    ok(c, "currentUnit -time ntsc;");
    assert!((ok(c, "getCadenceLineWorkingUnitInFPS();").as_f64().unwrap() - 30.0).abs() < 1e-9);
}

#[test]
fn create_pref_wnd_ui_procedures() {
    let mut c = Core::new();
    setup(&mut c);
    check_units(&mut c);
    check_names(&mut c);
    build_pages(&mut c);
    run_callbacks(&mut c);
    run_batch_script(&mut c);
}
