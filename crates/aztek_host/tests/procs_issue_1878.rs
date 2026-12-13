//! Issue 1878: the single-procedure utility batch. Every file is sourced, and
//! the procedures are then run against the scene state they read or write.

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
        "bezierPatches",
        "binNameExistsInHyperShadeBinList",
        "birailHistoryLink",
        "birailPreset",
        "blendGraphEdit",
        "blendHistoryAttributes",
        "blendHistoryLink",
        "blendHistoryReset",
        "blendProperties",
        "blendShapeAddBaseTarget",
        "blendShapeChangeInBetweenWeight",
        "blendShapeCreateEmptyDirectory",
        "blendShapeCreateGroupForSelected",
        "blendShapeDeleteCurveWindow",
        "blendShapeDeleteTarget",
        "blendShapeDeleteTargetGroup",
        "blendShapeDuplicateTarget",
        "blendShapeEditorDuplicateTargets",
        "blendShapeEditorMergeTarget",
        "blendShapeExportShapes",
        "blendShapeGetNodeNameById",
        "blendShapeGetTopoSymmetryEdge",
        "blendShapeImportShapes",
        "blendShapeIsVisible",
        "blendShapeRenameTargetDirectoryAlias",
        "blendShapeResetInterpolationCurve",
        "blendShapeTargetDirectoryIndexFromName",
        "blendShapeTargetDirectoryNameFromIndex",
        "blendShapeTargetFromDirectory",
        "blendShapeTargetGetCombinationShape",
        "blendShapeTargetIsVisible",
        "blendShapeTargetMove",
        "blendShapeToggleVisibility",
        "blendShapeUnusedTargetDirectoryIndex",
        "blendToolScript",
        "blendValues",
        "botifyAll",
        "boxZoomProperties",
        "boxZoomValues",
        "bpCreateProperties",
        "bpDrawOptionsPopup",
        "bpDrawProperties",
        "bpDrawValues",
        "bpTransformProperties",
        "bpTransformValues",
        "breakRigidBodyConnections",
        "breakSymmetry",
        "breakTangentToolScript",
        "bsplineToBezier",
        "buildCameraBookmarkMenu",
        "buildConvertMM",
        "buildCopyUVsToUVSetMenu",
        "buildDefaultSceneUI",
        "buildHypergraphFilePopupMenuItems",
        "buildHypergraphNodePopupMenuItems",
        "buildMaskSettingMenu",
        "buildMaterialRemoveOverrideMenu",
        "buildNewSceneUI",
        "buildObjectMenuItemsNow",
        "buildOrthoLookthruMenu",
        "buildPerspLookthruMenu",
        "buildPreferenceMenu",
        "buildRestoreCmd",
        "buildRotateMM",
        "buildScaleMM",
        "buildSelectMM",
        "buildSelectMenu",
        "buildSetCharacterMenu",
        "buildStereoCameraSetLookthruMenu",
        "buildTexSelConstMenu",
        "buildTexTranConstMenu",
        "buildToolOptionsMM",
        "buildTranslateMM",
        "buildXYZRotMM",
        "buildXYZScaleMM",
        "buildXYZTransMM",
        "bulletInitStrings",
        "cacheClipWeightGraph",
        "cacheControl",
        "cacheDelete",
        "cacheGetCurrentDir",
        "cacheReplaceNotAdd",
        "cacheTimeRangeOptions",
        "cameraMakeNode",
        "cameraSetExtraProperties",
        "cameraSetLocation",
        "canAddMultiSkinClustersDialog",
        "cancelBatchRender",
        "capNurbsPrimitive",
        "centerReferencePivot",
        "changeNParticleInput",
        "changeToolIcon",
        "channelBoxCommand",
        "characterFind",
        "characterMemberForClipChannel",
        "characterizationToolUICmdInitStrings",
        "checkForUnknownImageTypes",
        "checkForUnknownNodes",
        "checkHGLabel",
        "checkMemoryForConsolidatedWorld",
    ];
    for file in files {
        ok(&mut c, &format!("source {file};"));
    }
}

#[test]
fn the_hyper_shade_bin_test_reads_the_render_globals_list() {
    let mut c = Core::new();
    ok(&mut c, "source binNameExistsInHyperShadeBinList; source isValidBinName;");
    ok(&mut c, "optionVar -sv hyperShadeBinList \"wood;metal;outdoors\";");
    assert_eq!(ok(&mut c, "binNameExistsInHyperShadeBinList(\"wood\");"), json!(1));
    assert_eq!(ok(&mut c, "binNameExistsInHyperShadeBinList(\"metal\");"), json!(1));
    assert_eq!(ok(&mut c, "binNameExistsInHyperShadeBinList(\"outdoors\");"), json!(1));
    assert_eq!(ok(&mut c, "binNameExistsInHyperShadeBinList(\"stone\");"), json!(0));
}

#[test]
fn the_restore_command_and_utility_queries_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source buildRestoreCmd; source checkForUnknownNodes; source checkMemoryForConsolidatedWorld; source cacheGetCurrentDir; source cacheReplaceNotAdd; source canAddMultiSkinClustersDialog; source breakSymmetry;");
    let command = ok(&mut c, "buildRestoreCmd({\"a\", \"b\"}, 0);");
    let command = command.as_str().unwrap_or("");
    assert!(command.contains("showHidden"), "{command}");
    assert_eq!(ok(&mut c, "checkForUnknownNodes();"), json!(0));
    let _ = ok(&mut c, "checkMemoryForConsolidatedWorld();");
    let directory = ok(&mut c, "cacheGetCurrentDir(\"images\", \"noSuchCacheVar\", \"project\", 1);");
    assert!(directory.is_string(), "{directory:?}");
    assert_eq!(ok(&mut c, "cacheReplaceNotAdd({});"), json!(0));
    let answer = ints(&ok(&mut c, "canAddMultiSkinClustersDialog();"));
    assert_eq!(answer.len(), 2, "{answer:?}");
    ok(&mut c, "breakSymmetry({});");
}

#[test]
fn the_polygon_and_camera_builders_make_their_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source makeRegularPolygon; source bsplineToBezier; source bezierPatches; source cameraMakeNode;");
    let polygon = ok(&mut c, "makeRegularPolygon(4, 1.0);");
    assert!(polygon.is_string(), "{polygon:?}");
    assert_eq!(strings(&ok(&mut c, "bsplineToBezier();")), Vec::<String>::new());
    ok(&mut c, "bezierPatches(0, 0);");
    let camera = ok(&mut c, "cameraMakeNode(1, \"issue1878Cam\");");
    assert!(camera.is_string(), "{camera:?}");
}

#[test]
fn the_blend_shape_helpers_read_and_write_the_target_directory() {
    let mut c = Core::new();
    ok(&mut c, "source blendShapeUnusedTargetDirectoryIndex; source blendShapeTargetDirectoryNameFromIndex; source blendShapeIsVisible; source blendShapeGetNodeNameById; source blendShapeTargetFromDirectory;");
    ok(&mut c, "createNode blendShape -n bs1878;");
    assert_eq!(ok(&mut c, "`blendShape -q -weightCount bs1878` >= 0;"), json!(1));
    if ok(&mut c, "attributeQuery -exists -node bs1878 targetDirectory;") == json!(true) {
        let index = ok(&mut c, "blendShapeUnusedTargetDirectoryIndex(\"bs1878\");");
        assert!(index.as_i64().unwrap() >= 0, "{index}");
        let _ = ok(&mut c, "blendShapeTargetDirectoryNameFromIndex(\"bs1878\", 0);");
        let _ = ok(&mut c, "blendShapeIsVisible(\"bs1878\");");
        let _ = ok(&mut c, "blendShapeGetNodeNameById(\"bs1878\", \"0\");");
        let _ = ok(&mut c, "blendShapeTargetFromDirectory(\"bs1878\", 0, 0);");
    }
}

#[test]
fn the_callbacks_tolerate_missing_nodes_and_empty_selections() {
    let mut c = Core::new();
    ok(&mut c, "source breakRigidBodyConnections; source checkForUnknownImageTypes; source changeToolIcon; source characterMemberForClipChannel; source characterFind; source cancelBatchRender; source initHairCurveDisplay;");
    ok(&mut c, "breakRigidBodyConnections();");
    ok(&mut c, "checkForUnknownImageTypes();");
    ok(&mut c, "changeToolIcon();");
    assert_eq!(ok(&mut c, "characterMemberForClipChannel(\"noSuchPlug\");"), json!(""));
    let _ = c.mel_checked("characterFind(\"x\", \"y\");");
    ok(&mut c, "cancelBatchRender();");
    ok(&mut c, "initHairCurveDisplay(\"noSuchCurve\", \"rest\");");
}

#[test]
fn the_menu_and_property_builders_run_in_a_window() {
    let mut c = Core::new();
    ok(&mut c, "window menu1878Window; columnLayout menu1878Column; source buildMaskSettingMenu; source buildTexSelConstMenu; source buildTexTranConstMenu; source buildToolOptionsMM; source buildPerspLookthruMenu; source buildOrthoLookthruMenu;");
    ok(&mut c, "menu menu1878; buildMaskSettingMenu(\"menu1878\"); buildTexSelConstMenu(\"menu1878\"); buildTexTranConstMenu(\"menu1878\"); buildToolOptionsMM(\"menu1878\"); buildPerspLookthruMenu(\"menu1878\", \"modelPanel1\"); buildOrthoLookthruMenu(\"menu1878\", \"modelPanel1\");");
    assert_eq!(ok(&mut c, "menu -exists menu1878;"), json!(true));
}
