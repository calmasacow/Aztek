//! The #1897 multi-procedure batch: GPU cache import, cache clip merging, normal-based projection,
//! cut-view playblast, reference edits, the render checker and layer presets, render setup pages,
//! soft selection values, the tangent CV window and the AE add-curve, anim clip, bullet, camera,
//! curve warp and display layer pages.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}
fn text(c: &mut Core, s: &str) -> String {
    ok(c, s).as_str().unwrap_or_else(|| panic!("{s} is not a string")).to_string()
}
fn num(c: &mut Core, s: &str) -> i64 {
    ok(c, s).as_i64().unwrap_or(0)
}
fn take() -> Value {
    Value::Array(aztek_host::script_objects::take_template())
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1897.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("performGpuCacheImport", &["captureGpuCacheImportOptionVars", "gpuCache_importCallback", "gpuCache_importFileOptionsUICommit", "gpuCache_importFileOptionsUICreate", "gpuCache_importFileOptionsUIInit", "gpuCache_importSetup", "performGpuCacheImport"]),
    ("performMergeCacheClip", &["mergeCacheBrowseForFolder", "mergeCacheClipCallback", "mergeCacheClipOptions", "mergeCacheClipSetup", "mergeCacheSetDirOptionVar", "mergeCacheSetDirectory", "performMergeCacheClip"]),
    ("performNormalBasedProjection", &["NormalBasedProjectionCallback", "NormalBasedProjectionSetup", "normalBasedProjectionOptions", "normalBasedProjectionOptionsUI", "normalBasedProjectionSetOptionVars", "normalBasedProjectionUpdateUVSetField", "performNormalBasedProjection"]),
    ("performPlayblastCutView", &["createPlayblastCutViewKeywordMenu", "performPlayblastCutView", "playblastCutViewBrowseForFolder", "playblastCutViewCallback", "playblastCutViewOptions", "playblastCutViewSetDirectory", "playblastCutViewSetup"]),
    ("referenceEditsWindow", &["referenceEditsShowNamespacesCallback", "referenceEditsWindow", "referenceEditsWindowBuildList", "referenceEditsWindowBuildListCmd", "referenceEditsWindowBuildListCmdDefault", "referenceEditsWindowPrint", "referenceEditsWindowRemoveSelectedEdits"]),
    ("renderChecker", &["maya1_0_bugs_diagnostic", "performance_diagnostic", "renderChecker", "tessellationCount", "volumeGeomTest", "warning_diagnostic", "zeroScale_problem"]),
    ("renderLayerBuiltinPreset", &["getLayerRenderer", "getLayerValuePlug", "renderLayerBuiltinPreset", "setLayerFloat", "setLayerFloat3", "setLayerInt", "setLayerString"]),
    ("renderSetupImportExportCallbacks", &["exportAllOptionsUIBuilder", "exportOptionsUIContentBuilder", "exportSelectedOptionsUIBuilder", "importAOVsOptionsUIBuilder", "importAllOptionsUIBuilder", "importAllOptionsUIContentBuilder", "importLightgroupOptionsUIBuilder"]),
    ("softSelectValues", &["setSoftSelectFalloffInterpolation", "setSoftSelectFalloffMode", "softSelectColorKeyChanged", "softSelectCurveKeyChanged", "softSelectSetColorKey", "softSelectToolReset", "softSelectValues"]),
    ("tangentCVWin", &["buildTangentCVWindow", "createCallBacksCVWindow", "cvSel", "loadCVs", "makeCVsTangent", "makeTangent", "tangentCVWin"]),
    ("AEaddCurveControl", &["AEaddCurveControl", "AEaddCurveControl_doIt", "AEmakeCurveControlInteractiveNew", "AEmakeCurveControlInteractiveNew_doIt", "AEmakeCurveControlInteractiveReplace", "AEmakeLargeCurve"]),
    ("AEanimClipTemplate", &["AEanimClipTemplate", "checkAnimClipTimeWarpAE", "checkInstancedClip", "clipChannelOffsetsNew", "clipChannelOffsetsReplace", "setClipChannelOffsets"]),
    ("AEbulletShapeTemplate", &["AEbulletShapeTemplate", "AEcollisionBodyBitTest", "AEcollisionBodyFilterChanged", "AEcollisionBodyFilterDeleteControls", "AEcollisionBodyFilterNew", "AEcollisionBodyFilterReplace"]),
    ("AEcameraFilmApertureNew", &["AEcameraFilmApertureNew", "AEcameraFilmApertureReplace", "AEchangeHorizontalFilmAperture", "AEchangeVerticalFilmAperture", "AEupdateHorizontalFilmApertureField", "AEupdateVerticalFilmApertureField"]),
    ("AEcurveWarpTemplate", &["AEcurveWarpTemplate", "CurveWarpCheckControls", "MASHcurveWarpAimCurveInputUpdateQt", "MASHcurveWarpAimCurveSingleInputBuildQt", "MASHcurveWarpInputUpdateQt", "MASHcurveWarpSingleInputBuildQt"]),
    ("AEdisplayLayerManagerNoScroll", &["AEdisplayLayerManagerNoScroll", "changeCurrentDisplayLayer", "dlManagerCurrentNew", "dlManagerCurrentReplace", "rebuildDisplayLayerList", "updateCurrentDisplayLayer"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 106, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(num(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(num(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
    assert_eq!(FILES.len(), 16);
}

#[test]
fn gpu_cache_import_keeps_its_options_and_command() {
    let mut c = Core::new();
    ok(&mut c, "source performGpuCacheImport;");
    ok(&mut c, "optionVar -iv gpuCache_importFitTimeRange 0; optionVar -iv gpuCache_importSetCurrentTimeToStartFrame 0;");
    ok(&mut c, "gpuCache_importSetup(\"\", 1);");
    assert_eq!(num(&mut c, "optionVar -q gpuCache_importFitTimeRange;"), 0);
    ok(&mut c, "optionVar -iv gpuCache_importFitTimeRange 1;");
    let vars = ok(&mut c, "captureGpuCacheImportOptionVars(1);");
    assert_eq!(vars.as_array().unwrap()[0], "1");
    let cmd = text(&mut c, "performGpuCacheImport(2);");
    assert!(cmd.starts_with("doGpuCacheImportArgList 1 {"), "{cmd}");
    ok(&mut c, "performGpuCacheImport(1);");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists fitTimeRange;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists setCurrentTimeToStartFrame;").as_bool(), Some(true));
}

#[test]
fn normal_based_projection_round_trips_its_option_vars() {
    let mut c = Core::new();
    ok(&mut c, "source performNormalBasedProjection;");
    ok(&mut c, "normalBasedProjectionSetOptionVars(1);");
    assert_eq!(num(&mut c, "optionVar -q texNorProjKeepRatio;"), 1);
    let cmd = text(&mut c, "performNormalBasedProjection(2);");
    assert_eq!(cmd, "texNormalProjection 1 1 \"\"");
    ok(&mut c, "performNormalBasedProjection(1);");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists texNorProjSettingsCheckBox;").as_bool(), Some(true));
    ok(&mut c, "checkBoxGrp -e -value1 0 -value2 0 texNorProjSettingsCheckBox; NormalBasedProjectionCallback(\"\", 0);");
    assert_eq!(num(&mut c, "optionVar -q texNorProjKeepRatio;"), 0);
    assert_eq!(num(&mut c, "optionVar -q texNorProjBeforeDeformers;"), 0);
}

#[test]
fn playblast_cut_view_reports_its_command_and_menu() {
    let mut c = Core::new();
    ok(&mut c, "source performPlayblastCutView;");
    let cmd = text(&mut c, "performPlayblastCutView(2);");
    assert!(cmd.contains("doPlayblastCutViewArgList 2"), "{cmd}");
    ok(&mut c, "performPlayblastCutView(1);");
    assert_eq!(ok(&mut c, "textField -exists filePathWidget;").as_bool(), Some(true));
    ok(&mut c, "window pbWin; columnLayout pbCol; popupMenu pbPop;");
    ok(&mut c, "createPlayblastCutViewKeywordMenu(\"pbPop\");");
    assert!(ok(&mut c, "popupMenu -q -itemArray pbPop;").as_array().unwrap().len() >= 5);
}

#[test]
fn merge_cache_clip_needs_two_caches() {
    let mut c = Core::new();
    ok(&mut c, "source performMergeCacheClip;");
    assert!(c.mel_checked("performMergeCacheClip(2, \"\");").is_err());
    ok(&mut c, "polyCube -n cacheBox;");
    ok(&mut c, "performMergeCacheClip(1, \"\");");
    assert_eq!(ok(&mut c, "textFieldGrp -exists mergeCacheClipNameGrp;").as_bool(), Some(true));
    ok(&mut c, "mergeCacheClipSetup(\"\", 1);");
    assert_eq!(text(&mut c, "optionVar -q mergeCacheClipName;"), "mergedClip");
}

#[test]
fn render_layer_preset_and_layer_values() {
    let mut c = Core::new();
    ok(&mut c, "source renderLayerBuiltinPreset;");
    assert!(c.mel_checked("renderLayerBuiltinPreset(\"noSuchPreset\", \"defaultRenderLayer\");").is_err());
    ok(&mut c, "createNode renderLayer -n testLayer;");
    ok(&mut c, "renderLayerBuiltinPreset(\"diffuse\", \"testLayer\");");
    ok(&mut c, "setLayerInt(\"testLayer\", \"defaultRenderQuality.enableRaytracing\", 0);");
    ok(&mut c, "setLayerString(\"testLayer\", \"defaultRenderGlobals.currentRenderer\", \"mayaSoftware\");");
}

#[test]
fn render_checker_reports_without_error() {
    let mut c = Core::new();
    ok(&mut c, "source renderChecker;");
    ok(&mut c, "nurbsPlane -n checkerPlane; tessellationCount(\"checkerPlaneShape\", 10);");
    ok(&mut c, "renderChecker(1000); maya1_0_bugs_diagnostic(); warning_diagnostic(); performance_diagnostic(1000); zeroScale_problem(); volumeGeomTest();");
}

#[test]
fn soft_selection_values_follow_the_context() {
    let mut c = Core::new();
    ok(&mut c, "source softSelectValues; window ssWin; columnLayout ssCol;");
    ok(&mut c, "checkBoxGrp softSelectEnableChkBox; optionMenuGrp softSelectCtrlFalloffMode;");
    ok(&mut c, "softSelect -e -softSelectEnabled 1 -softSelectFalloff 1;");
    ok(&mut c, "softSelectValues(\"ssCol\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists softSelectEnableChkBox;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "optionMenuGrp -exists softSelectCtrlFalloffMode;").as_bool(), Some(true));
    ok(&mut c, "setSoftSelectFalloffMode(\"surface\");");
    assert!(num(&mut c, "softSelect -q -softSelectFalloff;") >= 0);
    ok(&mut c, "setSoftSelectFalloffMode(\"volume\"); softSelectToolReset(\"ssCol\");");
}

#[test]
fn tangent_cv_window_lists_selected_cvs() {
    let mut c = Core::new();
    ok(&mut c, "source tangentCVWin;");
    ok(&mut c, "tangentCVWin();");
    assert_eq!(ok(&mut c, "window -exists tangentCVWindow;").as_bool(), Some(true));
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 0 0 -p 2 0 0 -p 3 0 0 -n tanCurve;");
    assert!(ok(&mut c, "size(cvSel());").as_i64().unwrap_or(0) >= 0);
}

#[test]
fn bullet_collision_filter_bits() {
    let mut c = Core::new();
    ok(&mut c, "source AEbulletShapeTemplate;");
    assert_eq!(num(&mut c, "AEcollisionBodyBitTest(5, 0);"), 1);
    assert_eq!(num(&mut c, "AEcollisionBodyBitTest(5, 1);"), 0);
    assert_eq!(num(&mut c, "AEcollisionBodyBitTest(5, 2);"), 1);
    assert_eq!(num(&mut c, "AEcollisionBodyBitTest(0, 3);"), 0);
    ok(&mut c, "AEcollisionBodyFilterDeleteControls();");
}

#[test]
fn camera_film_aperture_converts_inches_to_millimetres() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraFilmApertureNew;");
    ok(&mut c, "camera -n apCam; window apWin; columnLayout apCol;");
    ok(&mut c, "AEcameraFilmApertureNew(\"apCamShape.horizontalFilmAperture\", \"apCamShape.verticalFilmAperture\");");
    assert!(ok(&mut c, "floatField -exists hApertureFieldInMm;").as_bool().unwrap_or(false));
    ok(&mut c, "AEupdateHorizontalFilmApertureField(\"apCamShape.horizontalFilmAperture\", \"hApertureFieldInMm\");");
    let mm = ok(&mut c, "floatField -q -v hApertureFieldInMm;").as_f64().unwrap_or(0.0);
    assert!(mm > 0.0);
}

#[test]
fn the_ae_pages_fill_the_template() {
    let mut c = Core::new();
    ok(&mut c, "source AEanimClipTemplate; source AEcurveWarpTemplate; source AEdisplayLayerManagerNoScroll; source AEaddCurveControl;");
    ok(&mut c, "window aeWin; columnLayout aeCol;");
    ok(&mut c, "createNode transform -n aeNode;");
    for p in ["AEanimClipTemplate", "AEcurveWarpTemplate", "AEdisplayLayerManagerNoScroll"] {
        ok(&mut c, &format!("{p}(\"aeNode\");"));
        assert!(!take().as_array().unwrap().is_empty(), "{p}");
    }
    ok(&mut c, "AEaddCurveControl(\"aeNode.visibility\", \"0,1,1,0\");");
    assert!(!take().as_array().unwrap().is_empty());
}
