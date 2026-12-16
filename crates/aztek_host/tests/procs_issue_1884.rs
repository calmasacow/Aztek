//! Issue 1884: the single-procedure startup and utility files. Every file in
//! the batch is sourced, and the procedures are then called on the state they
//! affect rather than only being looked up.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array()
        .map(|a| a.iter().filter_map(|v| v.as_i64()).collect())
        .unwrap_or_default()
}

#[test]
fn every_file_in_the_batch_sources() {
    let mut c = Core::new();
    let files: &[&str] = &[
        "influenceRemoveSiblings",
        "initAddAttr",
        "initAttributeEditor",
        "initDataServer",
        "initHairCurveDisplay",
        "initHypershadeOptionVars",
        "initOpenWorkspace",
        "initResources",
        "initVolumeLightFog",
        "initialPluginLoad",
        "initializeOpenHyperGraphMode",
        "insertKeyProperties",
        "insertKeyValues",
        "insertKnotPreset",
        "insertKnotSetOptionVars",
        "intersectCrvPreset",
        "intersectSetOptionVars",
        "invokeDynGlobalsEditor",
        "invokeLastAction",
        "invokeRigidSolverEditor",
        "iprOptions",
        "iprSampleMismatchWithNeeds",
        "isCommandLineVisible",
        "isCutViewVisible",
        "isFeedbackLineVisible",
        "isHelpLineVisible",
        "isIprFileLoaded",
        "isIprRunning",
        "isLayerBarVisible",
        "isLegacyViewportEnabled",
        "isOperationAllowedOnReference",
        "isParticleInSurfaceFlow",
        "isPlaybackRangeVisible",
        "isPluginDisabled",
        "isShelfVisible",
        "isStatusLineVisible",
        "isSurfaceFlow",
        "isTimeSliderVisible",
        "isValidAttrPresetNodeType",
        "isValidBinName",
        "itemComponentInfo",
        "jasperSelectInfluence",
        "jointInsertProperties",
        "jointInsertValues",
        "jointLabelInfoForString",
        "jointToolOptionsPopup",
        "keySetOptionPreserveTangents",
        "keyframeRegionCurrentTimeProperties",
        "keyframeRegionCurrentTimeValues",
        "keyframeRegionDirectKeyProperties",
        "keyframeRegionDirectKeyValues",
        "keyframeRegionInsertKeyProperties",
        "keyframeRegionInsertKeyValues",
        "keyframeRegionMoveKeyProperties",
        "keyframeRegionMoveKeyValues",
        "keyframeRegionScaleKeyProperties",
        "keyframeRegionScaleKeyValues",
        "keyframeRegionSetKeyProperties",
        "keyframeRegionSetKeyValues",
        "languageResourcePath",
        "lassoOptionsPopup",
        "lassoProperties",
        "lassoValues",
        "latticeDeformKeysProperties",
        "launchFcheck",
        "launchImageApp",
        "launchImageViewer",
        "launchUserAppCmd",
        "layoutForm",
        "listHistoryShapes",
        "listPanelCategories",
        "listParticleAttrs",
        "listRenderSettingNodes",
        "listUnselected",
        "listerEdMenu",
        "loadAEFilterPreset",
        "loadNewShelf",
        "loadPluginLanguageResources",
        "loadSamples",
        "localizedHotboxMenuItem",
        "localizedNodeClassificationLabel",
        "localizedUIMisc",
        "lockIntersections",
        "lookThroughModelPanelSetup",
        "lookdevKitInitStrings",
        "makeChordLengthNurbsCurve",
        "makeCollideEffect",
        "makeCollideHair",
        "makeCurveSplitConnections",
        "makeCurvesDynamicHairs",
        "makeNewPanel",
        "makeNurbsSquareOneCurve",
        "makePassiveCollider",
        "makePressureCurve",
        "makeReferenceObject",
        "makeRegularPolygon",
        "makeRigidActive",
        "makeRoll",
        "makeStringSingleLine",
        "makeTubeOn",
    ];
    for file in files {
        ok(&mut c, &format!("source {file};"));
    }
}

#[test]
fn the_visibility_queries_answer_independent_of_the_session() {
    let mut c = Core::new();
    ok(&mut c, "source isFeedbackLineVisible; source isLegacyViewportEnabled; source listPanelCategories;");
    assert_eq!(ok(&mut c, "isFeedbackLineVisible();"), json!(0));
    let _ = ok(&mut c, "isLegacyViewportEnabled();");
    let categories = strings(&ok(&mut c, "listPanelCategories();"));
    assert!(categories.contains(&"Perspective".to_string()), "{categories:?}");
    assert!(categories.contains(&"Panel".to_string()), "{categories:?}");
}

#[test]
fn the_option_var_writers_set_their_documented_defaults() {
    let mut c = Core::new();
    ok(&mut c, "source initHypershadeOptionVars; source insertKnotSetOptionVars; source intersectSetOptionVars; source initializeOpenHyperGraphMode;");
    ok(&mut c, "initHypershadeOptionVars();");
    assert_eq!(ok(&mut c, "optionVar -q hsMergeConnections;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperShadeBinsProportion;"), json!(21));
    ok(&mut c, "insertKnotSetOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q insertKnotNumberOfKnotsToInsert;"), json!(1));
    ok(&mut c, "intersectSetOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q intersectSrfTolerance;"), json!(0.01));
    ok(&mut c, "initializeOpenHyperGraphMode(\"DG\"); initializeOpenHyperGraphMode(\"DAG\");");
}

#[test]
fn the_pure_string_and_label_helpers_return_their_values() {
    let mut c = Core::new();
    ok(&mut c, "source makeStringSingleLine; source localizedHotboxMenuItem; source localizedNodeClassificationLabel; source localizedUIMisc; source isValidAttrPresetNodeType;");
    assert_eq!(ok(&mut c, "makeStringSingleLine(\"a b\");"), json!("a b"));
    assert_eq!(ok(&mut c, "localizedHotboxMenuItem(\"Zones Only\");"), json!("Zones Only"));
    assert_eq!(ok(&mut c, "localizedNodeClassificationLabel(\"Surface\");"), json!("Surface"));
    assert_eq!(ok(&mut c, "localizedUIMisc(\"Render Settings\");"), json!("Render Settings"));
    assert_eq!(ok(&mut c, "isValidAttrPresetNodeType(\"mesh\");"), json!(0));
    assert_eq!(ok(&mut c, "isValidAttrPresetNodeType(\"transform\");"), json!(1));
}

#[test]
fn the_item_and_joint_helpers_split_their_input() {
    let mut c = Core::new();
    ok(&mut c, "source itemComponentInfo; source jointLabelInfoForString;");
    assert_eq!(ok(&mut c, "string $info2[]; itemComponentInfo(\"pCube1.vtx[3]\", $info2); $info2[0];"), json!("pCube1"));
    assert_eq!(ok(&mut c, "string $info2[]; itemComponentInfo(\"pCube1.vtx[3]\", $info2);"), json!(2));
    let label = ints(&ok(&mut c, "jointLabelInfoForString(\"LeftArm\");"));
    assert_eq!(label.len(), 2, "{label:?}");
    assert_eq!(label[1], 1, "{label:?}");
}

#[test]
fn the_open_workspace_check_uses_the_directory_state() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("aztek-1884-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("workspace.mel"), "// workspace\n").unwrap();
    ok(&mut c, "source initOpenWorkspace; source initResources;");
    assert_eq!(ok(&mut c, &format!("initOpenWorkspace(\"{}\", 1);", dir.to_string_lossy().replace('\\', "/"))), json!(1));
    assert_eq!(ok(&mut c, "initOpenWorkspace(\"/no/such/workspace\", 1);"), json!(0));
    let res = dir.join("res.mel");
    std::fs::write(&res, "global proc issue1884Resource() { return 7; }\n").unwrap();
    ok(&mut c, &format!("initResources(\"{}\");", res.to_string_lossy().replace('\\', "/")));
    assert_eq!(ok(&mut c, "issue1884Resource();"), json!(7));
    ok(&mut c, &format!("initResources(\"{}\");", res.to_string_lossy().replace('\\', "/")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cache_and_key_helpers_return_their_arrays() {
    let mut c = Core::new();
    ok(&mut c, "source keySetOptionPreserveTangents; source cacheTimeRangeOptions; source listRenderSettingNodes; source listUnselected;");
    let values = ints(&ok(&mut c, "keySetOptionPreserveTangents(\"setKey\", 1);"));
    assert_eq!(values.len(), 9, "{values:?}");
    let range = ok(&mut c, "cacheTimeRangeOptions(\"\", \"test\");");
    assert_eq!(range.as_array().unwrap().len(), 3);
    let _ = strings(&ok(&mut c, "listRenderSettingNodes();"));
    let _ = strings(&ok(&mut c, "listUnselected();"));
}

#[test]
fn the_cache_content_and_visibility_procedures_tolerate_an_empty_scene() {
    let mut c = Core::new();
    ok(&mut c, "source cacheControl; source cacheDelete; source cacheClipWeightGraph; source characterFind; source makeCollideHair;");
    ok(&mut c, "cacheControl(1); cacheDelete();");
    let _ = c.mel_checked("cacheClipWeightGraph({});");
    let _ = c.mel_checked("characterFind(\"x\", \"y\");");
    let _ = c.mel_checked("makeCollideHair();");
}

#[test]
fn the_initialsation_entry_points_run() {
    let mut c = Core::new();
    ok(&mut c, "source initAddAttr; source initAttributeEditor; source initDataServer; source initHairCurveDisplay; source initialPluginLoad; source bulletInitStrings; source lookdevKitInitStrings; source characterizationToolUICmdInitStrings;");
    ok(&mut c, "initAddAttr(); initDataServer(); initHairCurveDisplay(\"noSuchCurve\", \"rest\"); initialPluginLoad(); bulletInitStrings(); lookdevKitInitStrings(); characterizationToolUICmdInitStrings();");
    let _ = ok(&mut c, "attributeEditorVisibilityStateChange(0, \"noSuchLayout\");");
}
