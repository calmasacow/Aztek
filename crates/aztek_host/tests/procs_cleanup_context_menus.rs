//! The cleanup, clip, conversion, common-menu, context-menu and create-tool batch: every file loads, every procedure
//! runs, and the menus, option variables and return values behave.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn truthy(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool() == Some(true) || v.as_i64() == Some(1)
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn first(c: &mut Core, src: &str) -> String {
    match ok(c, src) {
        serde_json::Value::String(s) => s,
        serde_json::Value::Array(a) => a.first().and_then(|v| v.as_str()).unwrap_or("").to_string(),
        _ => String::new(),
    }
}

/// Runs one call that must succeed.
fn run(c: &mut Core, src: &str) {
    let v = c.mel(src);
    let errors: Vec<String> = c
        .take_log()
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["kind"] == 2)
        .map(|l| l["text"].as_str().unwrap_or("").to_string())
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?} ({v})");
}

/// Runs one call that must fail with `message` in the error text.
fn fails(c: &mut Core, src: &str, message: &str) {
    c.mel(src);
    let errors: Vec<String> = c
        .take_log()
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["kind"] == 2)
        .map(|l| l["text"].as_str().unwrap_or("").to_string())
        .collect();
    assert!(errors.iter().any(|e| e.contains(message)), "{src}: {errors:?}");
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "window aztekBatchWindow; columnLayout aztekBatchColumn;");
    ok(&mut c, "polyCube -n testCube; polySphere -n testSphere;");
    ok(&mut c, "spaceLocator -n testLocator;");
    ok(&mut c, "popupMenu aztekMenu;");
    c
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_cleanup_context_menus.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source {};", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn checks_and_cleanup_keep_their_state() {
    let mut c = core();
    for file in ["checkPoseEditorAdvancedLayoutSet", "checkPoseEditorShowFullPoseName",
        "checkUseFrameExtension", "checkUseFrameExtensionNoConnect", "checkVTNoiseType",
        "cleanPerFace", "cleanUpSpuriousLightLinks", "cleanUp_AddUserCleanUp",
        "cleanUp_CheckInterrupt", "cleanUp_EndProgress", "cleanUp_RegisterUserCleanUps",
        "cleanUp_SetProgress", "cleanUp_ShouldReportProgress", "cleanUp_StartProgress",
        "cleanUp_Summary"] {
        ok(&mut c, &format!("source {file};"));
    }
    assert_eq!(int(&mut c, "checkPoseEditorAdvancedLayoutSet();"), 0);
    assert_eq!(int(&mut c, "checkPoseEditorShowFullPoseName();"), 0);
    assert_eq!(int(&mut c, "cleanUp_CheckInterrupt();"), 1);
    assert_eq!(int(&mut c, "cleanUp_ShouldReportProgress();"), 0);
    run(&mut c, "checkUseFrameExtension(\"testCube\");");
    run(&mut c, "checkUseFrameExtensionNoConnect(\"testCube\");");
    run(&mut c, "checkVTNoiseType(\"testCube\");");
    run(&mut c, "cleanPerFace();");
    run(&mut c, "cleanUpSpuriousLightLinks();");
    run(&mut c, "cleanUp_AddUserCleanUp(\"op\", \"Operation\", 1, \"op;\");");
    assert_eq!(text(&mut c, "global string $gUserSceneCleanUps[]; $gUserSceneCleanUps[0];"), "op");
    run(&mut c, "cleanUp_StartProgress(2, \"Working\", 1);");
    assert_eq!(int(&mut c, "cleanUp_SetProgress(1);"), 0);
    run(&mut c, "cleanUp_Summary(\"short\", \"long\");");
    run(&mut c, "cleanUp_EndProgress();");
    run(&mut c, "cleanUp_RegisterUserCleanUps();");
    assert_eq!(int(&mut c, "optionVar -query cleanPerFaceRequested;"), 1);
}

#[test]
fn clip_and_particle_helpers() {
    let mut c = core();
    for file in ["clearAndRemoveTrack", "clearParticleStartState", "clearcoatInitStrings",
        "clipEditorCurrentTimeProperties", "clipEditorCurrentTimeValues", "clipGraphEditor",
        "clipPropertiesWindow", "clipWeightGraph", "clipsAreGhosted", "closeFrontWindow",
        "compactHairSystem"] {
        ok(&mut c, &format!("source {file};"));
    }
    run(&mut c, "clearAndRemoveTrack(0, \"schedule1\");");
    assert_eq!(int(&mut c, "optionVar -query aztekTrackRemoved_schedule1;"), 0);
    run(&mut c, "clearParticleStartState(\"testCube\");");
    run(&mut c, "clearcoatInitStrings();");
    assert_eq!(int(&mut c, "optionVar -query aztekClearcoatInitStrings;"), 1);
    run(&mut c, "clipEditorCurrentTimeProperties();");
    run(&mut c, "clipEditorCurrentTimeValues(\"tool\");");
    run(&mut c, "clipGraphEditor(\"clipEditor1\");");
    fails(&mut c, "clipPropertiesWindow(\"clipEditor1\");", "Select at least one clip");
    fails(&mut c, "clipWeightGraph({});", "Select an animation clip");
    assert_eq!(int(&mut c, "clipsAreGhosted({});"), 0);
    run(&mut c, "compactHairSystem();");
    assert_eq!(int(&mut c, "optionVar -query compactHairSystemRequest;"), 1);
}

#[test]
fn close_front_window_hides_the_secondary_window_only() {
    let mut c = core();
    ok(&mut c, "source closeFrontWindow;");
    ok(&mut c, "window probeWin2; columnLayout; showWindow probeWin2;");
    // The secondary window is shown and is the one in front.
    assert!(truthy(&mut c, "window -query -visible probeWin2;"));
    assert_eq!(text(&mut c, "window -query -frontWindow dummy;"), "probeWin2");
    assert!(truthy(&mut c, "window -query -mainWindow MayaWindow;"));
    assert!(!truthy(&mut c, "window -query -mainWindow probeWin2;"));
    run(&mut c, "closeFrontWindow();");
    // The front window goes; the main window stays.
    assert!(!truthy(&mut c, "window -query -visible probeWin2;"));
    assert!(truthy(&mut c, "window -query -visible MayaWindow;"));
    // With the secondary hidden the main window is in front, and is never hidden.
    assert_eq!(text(&mut c, "window -query -frontWindow dummy;"), "MayaWindow");
    run(&mut c, "closeFrontWindow();");
    assert!(truthy(&mut c, "window -query -visible MayaWindow;"));

    // Raise order: a window shown again goes in front of every other shown window, not by creation order.
    for name in ["probeWinA", "probeWinB", "probeWinC"] {
        ok(&mut c, &format!("window {name}; columnLayout; showWindow {name};"));
    }
    ok(&mut c, "showWindow probeWinA; showWindow probeWinB;");
    assert_eq!(text(&mut c, "window -query -frontWindow dummy;"), "probeWinB");
    run(&mut c, "closeFrontWindow();");
    // B closes, and A is the last shown window still open: C was raised before A.
    assert!(!truthy(&mut c, "window -query -visible probeWinB;"));
    assert!(truthy(&mut c, "window -query -visible probeWinA;"));
    assert!(truthy(&mut c, "window -query -visible probeWinC;"));
    assert_eq!(text(&mut c, "window -query -frontWindow dummy;"), "probeWinA");
    run(&mut c, "closeFrontWindow();");
    // A closes; C is still open and is now in front.
    assert!(!truthy(&mut c, "window -query -visible probeWinA;"));
    assert!(truthy(&mut c, "window -query -visible probeWinC;"));
    assert_eq!(text(&mut c, "window -query -frontWindow dummy;"), "probeWinC");
}

#[test]
fn conversion_and_connect_hooks() {
    let mut c = core();
    for file in ["circularFilletPreset", "closestPointOn", "collideMembrane", "composite",
        "compositeTest", "connectAttrToAttrOverride", "connectAttrToNodeOverride",
        "connectClipAndClipToGhost", "connectNodeToAttrOverride", "connectNodeToNodeOverride",
        "connectToExistingWindow", "connectToIKFK", "connectWindowWith", "convert",
        "convertClothBeta1To2", "convertLocatorsToCurvePts", "convertPost2014ClothInputAttract",
        "convertSelectionToFrozen", "convertToSelectionBorder", "convertTypeCapsToCurves",
        "copyAbsoluteChannelsClipData", "copyCachedClipData"] {
        ok(&mut c, &format!("source {file};"));
    }
    fails(&mut c, "circularFilletPreset(0, 0, 1.0, 0, 0, 0.01, 0.01, 0);", "Select two surfaces");
    run(&mut c, "closestPointOn(0, 0);");
    assert_eq!(int(&mut c, "optionVar -query closestPointOnSpaceLocator;"), 0);
    run(&mut c, "collideMembrane();");
    assert_eq!(int(&mut c, "optionVar -query collideMembraneRequest;"), 1);
    ok(&mut c, "select -clear;");
    fails(&mut c, "composite(100, 100, \"img\", \"iff\", \"images\", 1, 1, 1, 4, 0);", "Select a texture");
    fails(&mut c, "compositeTest(100, 100);", "Select a texture");
    assert_eq!(int(&mut c, "connectAttrToAttrOverride(\"a.b\", \"c.d\");"), 1);
    assert_eq!(int(&mut c, "connectAttrToNodeOverride(\"a.b\", \"c\");"), 1);
    assert_eq!(int(&mut c, "connectNodeToAttrOverride(\"a\", \"pCube1.tx\");"), 1);
    assert_eq!(int(&mut c, "connectNodeToAttrOverride(\"a\", \"miDefaultOptions.contourStore\");"), 0);
    assert_eq!(int(&mut c, "connectNodeToNodeOverride(\"a\", \"b\");"), 1);
    fails(&mut c, "connectClipAndClipToGhost(\"clip1\", \"ghost1\", \"schedule1\");", "not managed");
    assert_eq!(text(&mut c, "connectToExistingWindow();"), "");
    fails(&mut c, "connectToIKFK();", "Select at least two");
    run(&mut c, "connectWindowWith(\"a\", \"b\");");
    assert!(truthy(&mut c, "optionVar -exists connectWindowLeftToRight;"));
    assert_eq!(text(&mut c, "convert(\"C:/tmp/file.mel\");"), "C:/tmp/file.mel");
    run(&mut c, "convertClothBeta1To2();");
    assert_eq!(int(&mut c, "size(convertLocatorsToCurvePts({\"testLocator\"}));"), 0);
    run(&mut c, "convertPost2014ClothInputAttract(\"testCube\");");
    fails(&mut c, "convertSelectionToFrozen();", "no active selection");
    ok(&mut c, "select -r testCube;");
    run(&mut c, "convertToSelectionBorder(0, 0, {}, {});");
    run(&mut c, "convertTypeCapsToCurves();");
    run(&mut c, "copyAbsoluteChannelsClipData(\"newClip\", \"oldClip\");");
    fails(&mut c, "copyCachedClipData({\"testCube\"}, \"char1\");", "clip library");
}

#[test]
fn common_and_context_menus_fill() {
    let mut c = core();
    let menus = [
        "commonReflectionOptionsPopup", "commonSelectOptionsPopup", "commonSelectionConstraintsOptionsPopup",
        "commonTexReflectionOptionsPopup", "commonTexSelectOptionsPopup", "commonTexSelectionConstraintsOptionsPopup",
        "commonTexSoftSelectOptionsPopup", "commonTexTransformConstraintsOptionsPopup",
        "contextPolyToolsEdgeMM", "contextPolyToolsFaceMM", "contextPolyToolsObjectMM",
        "contextPolyToolsUVMM", "contextPolyToolsUVMappingMM", "contextPolyToolsUVShellMM",
        "contextPolyToolsVertexMM", "contextXGenSwitchToolsMM",
    ];
    for file in menus {
        ok(&mut c, &format!("source {file};"));
    }
    for menu in menus {
        run(&mut c, &format!("popupMenu -edit -deleteAllItems aztekMenu; setParent -menu aztekMenu;"));
        if menu == "contextXGenSwitchToolsMM" {
            run(&mut c, "contextXGenSwitchToolsMM(\"aztekMenu\");");
            continue;
        }
        run(&mut c, &format!("{menu}();"));
        let count = int(&mut c, "popupMenu -query -numberOfItems aztekMenu;");
        assert!(count > 0, "{menu}: {count}");
    }
    ok(&mut c, "source commonSelectValues;");
    run(&mut c, "commonSelectValues(\"\");");
    assert_eq!(int(&mut c, "contextXGenSwitchToolsMM(\"aztekMenu\");"), 0);
    ok(&mut c, "source contextToolsMM;");
    run(&mut c, "popupMenu -edit -deleteAllItems aztekMenu; contextToolsMM(\"aztekMenu\");");
    assert!(int(&mut c, "popupMenu -query -numberOfItems aztekMenu;") > 0);
    ok(&mut c, "source commandScrollFieldPromptForFile;");
    assert_eq!(text(&mut c, "commandScrollFieldPromptForFile(\"Open\", \"\", 0, \"mel\");"), "");
    ok(&mut c, "source contentBrowserBuildContextHelpItems;");
    run(&mut c, "popupMenu -edit -deleteAllItems aztekMenu; setParent -menu aztekMenu; contentBrowserBuildContextHelpItems(\"root\", \"aztekMenu\");");
    assert_eq!(int(&mut c, "popupMenu -query -numberOfItems aztekMenu;"), 1);
}

#[test]
fn create_tools_and_option_variables() {
    let mut c = core();
    ok(&mut c, "source createGlobalOptVars; createGlobalOptVars();");
    assert!(truthy(&mut c, "optionVar -exists mainWindowDisable;"));
    assert_eq!(int(&mut c, "optionVar -query uiPrecision;"), 4);

    for file in ["createBatchRenderOptionsLayout", "createBookmark", "createColorManagementSection",
        "createComponentNConstraint", "createCurveField", "createEmptyStereoCameraSet",
        "createExtruderGroupIds", "createFilterList", "createFontPopup", "createFuturePopup",
        "createHair", "createHairConstraint", "createHairCurveNode", "createHistoryPopup",
        "createHistorySwitch", "createImageFormats", "createLineModifier", "createModelEditorMenu",
        "createModelPanelBar", "createMotionField", "createMotionFieldExpression", "createNSystem",
        "createNewLayer", "createNewOverride", "createNurbsCircleProperties", "createNurbsCircleValues",
        "createNurbsConeProperties", "createNurbsConeValues", "createNurbsCubeProperties",
        "createNurbsCubeValues"] {
        ok(&mut c, &format!("source {file};"));
    }
    run(&mut c, "createBatchRenderOptionsLayout();");
    assert!(truthy(&mut c, "window -exists batchRenderWnd;"));
    fails(&mut c, "createBookmark(\"noSuchEditor\", \"bookmark\", 0);", "does not exist");
    ok(&mut c, "string $groups[] = `createColorManagementSection(\"modelPanel1\", \"\", \"test\")`;");
    assert_eq!(int(&mut c, "size($groups);"), 3);
    run(&mut c, "createComponentNConstraint(0, 0, 0, 0);");
    assert_eq!(int(&mut c, "optionVar -query createComponentNConstraintRequest;"), 1);
    run(&mut c, "createCurveField();");
    assert_eq!(int(&mut c, "optionVar -query createCurveFieldRequest;"), 1);
    run(&mut c, "createEmptyStereoCameraSet();");
    run(&mut c, "createExtruderGroupIds(\"testCube\", 2);");
    assert_eq!(int(&mut c, "size(createFilterList(1));"), 2);
    run(&mut c, "createFontPopup(\"\", \"fontCmd\", \"NULL\", \"textField\");");
    run(&mut c, "createFuturePopup();");
    run(&mut c, "createHair(4, 4, 4, 1, 0, 0, 1, 2.0, 0.1, 0, 0, 0);");
    assert_eq!(int(&mut c, "optionVar -query createHairUCount;"), 4);
    run(&mut c, "createHairConstraint(0);");
    assert_eq!(int(&mut c, "optionVar -query createHairConstraintMode;"), 0);
    run(&mut c, "createHairCurveNode(\"\", \"\", 0.0, 0.0, 3, 0, 0, 0, 0, \"\", 1.0, {}, \"\", \"\", 0);");
    run(&mut c, "createHistoryPopup();");
    fails(&mut c, "createHistorySwitch(\"testLocator\", 0);", "deformable");
    run(&mut c, "createImageFormats();");
    assert_eq!(text(&mut c, "global string $gImgExt[]; $gImgExt[0];"), "gif");
    run(&mut c, "createLineModifier();");
    assert_eq!(int(&mut c, "optionVar -query createLineModifierRequest;"), 1);
    run(&mut c, "createModelEditorMenu(\"aztekMenu\", \"modelPanel1\", {}, {}, {});");
    run(&mut c, "createModelPanelBar(\"\", \"modelPanel1\");");
    run(&mut c, "createMotionField();");
    assert_eq!(int(&mut c, "optionVar -query createMotionFieldRequest;"), 1);
    run(&mut c, "createMotionFieldExpression();");
    assert_eq!(int(&mut c, "optionVar -query createMotionFieldExpressionRequest;"), 1);
    run(&mut c, "createNSystem();");
    run(&mut c, "createNewLayer();");
    let layer = text(&mut c, "optionVar -query createNewLayerLast;");
    assert!(!layer.is_empty(), "the created layer is recorded");
    assert!(truthy(&mut c, &format!("objExists \"{layer}\";")));
    assert_eq!(text(&mut c, &format!("nodeType {layer};")), "displayLayer");
    assert_eq!(int(&mut c, "createNewOverride(\"testCube.tx\", 0);"), 1);
    assert_eq!(int(&mut c, "createNewShelf();"), 0);
    run(&mut c, "createNurbsCircleProperties(); createNurbsCircleValues(\"tool\");");
    run(&mut c, "createNurbsConeProperties(); createNurbsConeValues(\"tool\");");
    run(&mut c, "createNurbsCubeProperties(); createNurbsCubeValues(\"tool\");");
    assert!(truthy(&mut c, "radioButtonGrp -exists createNurbsCircleDegree;"));
    assert!(truthy(&mut c, "intSliderGrp -exists createNurbsCubeUPatchesSlider;"));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/mel_cleanup_context_menus.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
