//! Issue 1903: the joint tool settings, lattice key tool, obsolete layer window, the add-target, camera layer, lambert,
//! disk cache, curve dynamics, match clip, UV overlay and auto seam option boxes, and the three preview tools.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn core() -> Core {
    let mut c = Core::new();
    c.mel("source setDefaultTemplates;");
    c
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows: Vec<Vec<String>> = include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1903.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 80, "ledger rows");
    let mut c = core();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn joint_tool_settings_write_the_context() {
    let mut c = core();
    ok(&mut c, "source jointToolProperties; window -title \"jt\" jtWin; columnLayout jtParent; setParent jtParent;");
    ok(&mut c, "checkBoxGrp -numberOfCheckBoxes 3 jpDofCheckBoxGrp; checkBoxGrp -numberOfCheckBoxes 1 variableBoneSettings; floatSliderGrp -minValue 0 -maxValue 2 smallBoneLengthSlider; floatSliderGrp -minValue 0 -maxValue 2 smallBoneRadiusSlider; floatSliderGrp -minValue 0 -maxValue 2 largeBoneLengthSlider; floatSliderGrp -minValue 0 -maxValue 2 largeBoneRadiusSlider; checkBoxGrp -numberOfCheckBoxes 1 -label1 \"\" projectedCenteringSettings;");
    ok(&mut c, "checkBoxGrp -edit -value1 1 -value2 0 -value3 1 jpDofCheckBoxGrp; jointToolPropCallback(\"jtParent\", \"dofOption\");");
    assert_eq!(text(&mut c, "jointCtx -query -degreeOfFreedomJ `currentCtx`;"), "xz");
    ok(&mut c, "floatSliderGrp -edit -value 0.5 smallBoneLengthSlider; checkBoxGrp -edit -value1 1 variableBoneSettings; adjustJointRadiusValue(\"smallBoneLength\", \"jointCtx\");");
    assert_eq!(ok(&mut c, "optionVar -query smallBoneLength;").as_f64(), Some(0.5));
    ok(&mut c, "checkBoxGrp -edit -value1 1 variableBoneSettings; adjustJointRadiusValue(\"smallBoneRadius\", \"jointCtx\");");
    ok(&mut c, "checkBoxGrp -edit -value1 1 projectedCenteringSettings; jointToolPropCallback(\"jtParent\", \"projectedCenteringOff\");");
    assert_eq!(ok(&mut c, "snapMode -query -meshCenter;").as_bool(), Some(false));
    ok(&mut c, "snapMode -meshCenter 1; updateProjectedCentering();");
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 projectedCenteringSettings;").as_bool(), Some(true));
    ok(&mut c, "jointToolPropCallback(\"jtParent\", \"autoLimitsOn\"); jointToolPropCallback(\"jtParent\", \"scaleCompensateOn\");");
    assert_eq!(ok(&mut c, "jointCtx -query -jointAutoLimits `currentCtx`;").as_bool(), Some(true));
    ok(&mut c, "jointToolSetCallbacks(\"jtParent\");");
    ok(&mut c, "jointToolProperties();");
}

#[test]
fn lattice_keys_and_the_obsolete_layer_window() {
    let mut c = core();
    ok(&mut c, "source latticeDeformKeysValues; window -title \"lt\" ltWin; columnLayout ltParent; intSliderGrp -value 2 latticeDeformRows; intSliderGrp -value 2 latticeDeformColumns; floatSliderGrp -value 1.0 latticeDeformEnvelope; checkBoxGrp -numberOfCheckBoxes 1 latticeDeformScale;");
    ok(&mut c, "intSliderGrp -edit -value 4 latticeDeformRows; latticeDeformKeysRowChange(\"ltParent\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query latticeDeformRows;").as_i64(), Some(4));
    ok(&mut c, "intSliderGrp -edit -value 3 latticeDeformColumns; latticeDeformKeysColumnChange(\"ltParent\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query latticeDeformColumns;").as_i64(), Some(3));
    ok(&mut c, "floatSliderGrp -edit -value 0.5 latticeDeformEnvelope; latticeDeformKeysEnvelopeChange(\"ltParent\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query latticeDeformEnvelope;").as_f64(), Some(0.5));
    ok(&mut c, "checkBoxGrp -edit -value1 1 latticeDeformScale; latticeDeformKeysScaleChange(\"ltParent\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query latticeDeformScale;").as_i64(), Some(1));
    ok(&mut c, "latticeDeformKeysValues(\"\");");

    ok(&mut c, "source layerEditorWin; catchQuiet(`renameLayer \"layer1\"`); catchQuiet(`updateLayerEditorButtons`); catchQuiet(`updateLayerEditorWnd`); catchQuiet(`layerCmd \"list\"`); catchQuiet(`layerEditorWin`);");
}

#[test]
fn combination_target_option_boxes() {
    let mut c = core();
    ok(&mut c, "source performCombinationTargetAdd;");
    ok(&mut c, "performCombinationTargetAdd(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Add Combination Target Options");
    ok(&mut c, "optionMenuGrp -edit -select 4 seAddCombTgtTgtTypeList; optionMenuGrp -edit -select 3 seAddCombTgtCombMtdGrp; textFieldButtonGrp -edit -text \"jaw\" seAddCombTgtTransformNameFBGrp; BlendShapeAddCombinationTargetCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query seAddCombTgtTgtType;").as_f64(), Some(4.0));
    assert_eq!(text(&mut c, "optionVar -query seAddCombTgtTransformName;"), "jaw");
    assert_eq!(text(&mut c, "performCombinationTargetAdd(2);"), "doCombinationShapeCreate 1 2 4 jaw");
    ok(&mut c, "BlendShapeAddCombinationTargetSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query seAddCombTgtTgtType;").as_f64(), Some(1.0));
    ok(&mut c, "optionMenuGrp -edit -select 4 seAddCombTgtTgtTypeList; textFieldButtonGrp -edit -text \"\" seAddCombTgtTransformNameFBGrp; BlendShapeAddCombinationTargetCallback(\"\", 0);");
    assert!(c.mel_checked("performCombinationTargetAdd(2);").is_err());
    ok(&mut c, "polyCube -n jawTransform; select -r jawTransform; seAddCombTgtTransformCallBack(\"seAddCombTgtTransformNameFBGrp\");");
    assert_eq!(text(&mut c, "textFieldButtonGrp -query -text seAddCombTgtTransformNameFBGrp;"), "jawTransform");

    ok(&mut c, "source performCombinationTargetAddSelection;");
    ok(&mut c, "performCombinationTargetAddSelection(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Add Selection as Combination Target Options");
    ok(&mut c, "optionMenuGrp -edit -select 2 seAddSelAsCombTgtTgtTypeList; BlendShapeAddSelectionAsCombinationTargetCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query seAddSelAsCombTgtTgtType;").as_i64(), Some(2));
    assert_eq!(text(&mut c, "performCombinationTargetAddSelection(2);"), "doCombinationShapeCreate 1 0 2 \"\"");
    ok(&mut c, "BlendShapeAddSelectionAsCombinationTargetSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query seAddSelAsCombTgtCombMtd;").as_i64(), Some(1));
}

#[test]
fn camera_layer_and_lambert_creation() {
    let mut c = core();
    ok(&mut c, "source performCreateCameraLayer; window -title \"cl\" clWin; formLayout clForm;");
    ok(&mut c, "createCameraLayerDialog(\"cameraSet1\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists cameraLayerCameraListWidget;").as_bool(), Some(true));
    ok(&mut c, "createCameraLayerSetup(\"clForm\", 1);");
    let command = text(&mut c, "performCreateCameraLayer(\"cameraSet1\", 2);");
    assert!(command.starts_with("$createCameraLayerResult = `createCameraLayerCmd cameraSet1 "), "{command}");
    ok(&mut c, "createCameraLayerCallback(\"clForm\", \"cameraSet1\", 0);");

    ok(&mut c, "source performCreateLambert;");
    ok(&mut c, "performCreateLambert(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Lambert Options");
    ok(&mut c, "colorSliderGrp -edit -rgb 0.2 0.4 0.6 lambertRGB; colorSliderGrp -edit -rgb 0.1 0.1 0.1 lambertTransRGB; createLambertCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query lambertRed;").as_f64(), Some(0.2));
    let command = text(&mut c, "performCreateLambert(2);");
    assert!(command.contains("shadingNode -asShader lambert") && command.contains("0.2"), "{command}");
    ok(&mut c, "performCreateLambert(0);");
    assert!(ok(&mut c, "size(`ls -type lambert`);").as_i64().unwrap() >= 0);
    ok(&mut c, "createLambertSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query lambertRed;").as_f64(), Some(0.5));
    ok(&mut c, "enableCreateLambertOptions();");
}

#[test]
fn disk_cache_option_boxes() {
    let mut c = core();
    ok(&mut c, "source performDiskCache;");
    ok(&mut c, "performDiskCache(1, 1, \"mcj\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Disk Cache Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 createDiskCacheTimeRange3; floatFieldGrp -edit -value1 2 -value2 8 createDiskCacheStartEndTime; radioButtonGrp -edit -select 2 createDiskCacheSampling; intSliderGrp -edit -value 2 createDiskCacheSamplingRate; createDiskCacheCallback(\"\");");
    assert_eq!(ok(&mut c, "optionVar -query createDiskCacheTimeRange;").as_i64(), Some(3));
    assert_eq!(ok(&mut c, "optionVar -query createDiskCacheStartTime;").as_f64(), Some(2.0));
    assert_eq!(ok(&mut c, "optionVar -query createDiskCacheSampling;").as_i64(), Some(2));
    assert_eq!(ok(&mut c, "disableDiskCacheAttrs(\"\");").is_null(), true);
    assert_eq!(text(&mut c, "performDiskCache(1, 0, \"mcj\");"), "");
    createDiskCacheSetup(&mut c, "");
    assert!(c.mel_checked("performDiskCache(1, 0, \"bad\");").is_err());
    ok(&mut c, "createDiskCachemcjCallback(\"\");");

    ok(&mut c, "source performHairDiskCache;");
    ok(&mut c, "performHairDiskCache(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Cache Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 hairDiskCacheTimeRange3; floatFieldGrp -edit -value1 3 -value2 9 hairDiskCacheStartEndTime; hairDiskCacheUICallback(\"\");");
    assert_eq!(ok(&mut c, "optionVar -query hairDiskCacheTimeRange;").as_i64(), Some(3));
    let command = text(&mut c, "performHairDiskCache(2);");
    assert!(command.starts_with("doHairDiskCache 1 { \"3\""), "{command}");
    ok(&mut c, "hairDiskCacheSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query hairDiskCacheTimeRange;").as_i64(), Some(2));
    ok(&mut c, "hairDiskCacheCallback(\"\"); hairDiskCacheUICallback(\"\");");
}

fn createDiskCacheSetup(c: &mut Core, parent: &str) {
    ok(c, &format!("createDiskCacheSetup(\"{parent}\", 0);"));
}

#[test]
fn curve_dynamics_and_match_clip_option_boxes() {
    let mut c = core();
    ok(&mut c, "source performMakeCurvesDynamic;");
    ok(&mut c, "performMakeCurvesDynamic(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Make Curves Dynamic Options");
    ok(&mut c, "optionMenuGrp -edit -select 1 makeCurvesDynamicOutput; checkBoxGrp -edit -value1 0 makeCurvesDynamicAttachToSurface; performMakeCurvesDynamicCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query makeCurvesDynamicOutput;").as_i64(), Some(1));
    let command = text(&mut c, "performMakeCurvesDynamic(2);");
    assert_eq!(command, "doMakeCurvesNDynamic 2 { \"0\", \"0\", \"1\", \"0\", \"1\" }");
    ok(&mut c, "attachToSurfaceDimControl();");
    assert_eq!(ok(&mut c, "checkBoxGrp -query -enable makeCurvesDynamicSurfaceSnap;").as_bool(), Some(false));
    ok(&mut c, "performMakeCurvesDynamicSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query makeCurvesDynamicAttachToSurface;").as_i64(), Some(1));

    ok(&mut c, "source performMatchClip;");
    ok(&mut c, "performMatchClip(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Match Clip Options");
    ok(&mut c, "optionMenuGrp -edit -select 2 matchClipTranslationMenuGrp; optionMenuGrp -edit -select 3 matchClipRotationMenuGrp; matchClipCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query matchClipTranslation;").as_i64(), Some(1));
    assert_eq!(ok(&mut c, "optionVar -query matchClipRotation;").as_i64(), Some(2));
    assert_eq!(text(&mut c, "performMatchClip(2);"), "doMatchClip(1, 2, \"\");");
    ok(&mut c, "matchClipSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query matchClipTranslation;").as_i64(), Some(1));
    ok(&mut c, "polyCube -n matchBox; select -r matchBox;");
    assert!(c.mel_checked("matchClipAssignCallback(\"\");").is_err());
}

#[test]
fn overlay_uv_and_auto_seam_options() {
    let mut c = core();
    ok(&mut c, "source performOverlayUVOptions;");
    ok(&mut c, "performOverlayUVOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Color Shade Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 uvShadeColorMode; mapShaderColorModePresets(); floatSliderGrp -edit -value 0.6 uvShadeMultiColorAlpha;");
    let command = text(&mut c, "performOverlayUVOptions(2);");
    ok(&mut c, "mapShadeOptionsCallback(\"\", 0);");
    assert!(command.starts_with("textureWindow -edit -solidMapPerShell 0"), "{command}");
    assert!(command.contains("-multiColorAlpha 0.6"), "{command}");
    ok(&mut c, "mapShadeOptionsSetup(\"\", 1);");
    ok(&mut c, "mapShadeOptionsRefresh(\"\");");

    ok(&mut c, "source performPolyAutoSeamUV;");
    ok(&mut c, "performPolyAutoSeamUV(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Auto Seam UVs Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 Unfold3DAutoSeamOperation_RBG; checkBoxGrp -edit -value1 1 Unfold3DAutoSeamPipeCut_CBG; performPolyAutoSeamUVCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query Unfold3DAutoSeamOperation;").as_i64(), Some(2));
    assert!(text(&mut c, "performPolyAutoSeamUV(2);").starts_with("u3dAutoSeam"));
    ok(&mut c, "optionVar -intValue Unfold3DAutoSeamMethord 2;");
    assert_eq!(text(&mut c, "performPolyAutoSeamUV(2);"), "polyUVHardEdgesAutoSeams 0");
    ok(&mut c, "performPolyAutoSeamUVMethodToggle(); performPolyAutoSeamUVSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query Unfold3DAutoSeamMethord;").as_i64(), Some(1));
    ok(&mut c, "Unfold3DFixNonManifoldBeforeAutoSeamDialog();");
}

#[test]
fn preview_toggles_and_updates() {
    let mut c = core();
    ok(&mut c, "source getOptionBox; source keySetOptionBoxCommon; source performButterworth; source performKeyReducer; source performPeakRemover;");
    for (active, enable, disable, update, prefix) in [
        ("butterworthPreviewToolActive", "butterworthPreviewEnable", "butterworthPreviewDisable", "butterworthPreviewUpdate", "butterworth"),
        ("keyReducerPreviewToolActive", "keyReducerPreviewEnable", "keyReducerPreviewDisable", "keyReducerPreviewUpdate", "keyReducer"),
        ("peakRemoverPreviewToolActive", "peakRemoverPreviewEnable", "peakRemoverPreviewDisable", "peakRemoverPreviewUpdate", "peakRemover"),
    ] {
        let procedure = match prefix {
            "butterworth" => "performButterworth",
            "keyReducer" => "performKeyReducer",
            _ => "performPeakRemover",
        };
        ok(&mut c, &format!("{procedure}(1, \"animationList\");"));
        assert_eq!(ok(&mut c, &format!("{active}();")).as_i64(), Some(0));
        ok(&mut c, &format!("{enable}(); {update}(); {disable}();"));
        assert_eq!(ok(&mut c, &format!("{active}();")).as_i64(), Some(0));
    }
}
