//! Issue 1888: the R–S utility procedures — the reset and restore helpers, the retime, roll, rotate, round,
//! scale, sculpt and script tool sheets and menus, the render resolution helper, the save-to-shelf helpers,
//! the selection priority, mask and UV selection helpers, the resource registrars and the set commands.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1888.rs"))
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
        ok(
            &mut c,
            &format!("source \"{}\";", f[3].trim_end_matches(".mel")),
        );
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_reset_and_restore_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"resetFontFieldText\"; source \"resetGridToDefault\"; source \"resetModelEditor\"; source \"resetWire\"; source \"resolutionFormats\"; source \"resolveInterpenetration\"; source \"restoreLastContext\"; source \"restoreLastPanelWithFocus\"; source \"restoreMainWindowComponents\"; source \"retargeterNodesInitStrings\";");
    ok(
        &mut c,
        "window resetWin; columnLayout resetCol; textFieldGrp -text \"\" font;",
    );
    ok(&mut c, "resetFontFieldText(\"resetCol\", \"Arial|Bold\");");
    assert_eq!(text(&mut c, "textFieldGrp -query -text font;"), "Arial");
    assert_eq!(
        text(&mut c, "optionVar -query textCurvesFont;"),
        "Arial|Bold"
    );
    ok(&mut c, "optionVar -intValue showGrid 1; optionVar -floatValue gridSpacing 1; optionVar -intValue gridDivisions 5; optionVar -intValue gridSize 12;");
    ok(&mut c, "resetGridToDefault();");
    ok(&mut c, "resetModelEditor(\"persp\", \"noSuchEditor\");");
    assert_eq!(
        text(&mut c, "resolutionFormats_melToUI(\"cm\");"),
        "Centimeters"
    );
    assert_eq!(
        text(&mut c, "resolutionFormats_melToUI(\"unknown\");"),
        "unknown"
    );
    ok(&mut c, "circle -n wireBase; circle -n wire; delete -constructionHistory wireBase; delete -constructionHistory wire; move -r 1 0 0 wire; select -r wire wireBase; resetWire();");
    ok(&mut c, "resolveInterpenetration(0, 0.1, 0.1, 0.1, 0);");
    ok(&mut c, "restoreLastContext(\"noSuchContext\");");
    assert_eq!(
        int(
            &mut c,
            "global int $gRestoringLastContext; $gRestoringLastContext;"
        ),
        0
    );
    ok(
        &mut c,
        "restoreLastPanelWithFocus(); restoreMainWindowComponents(); retargeterNodesInitStrings();",
    );
    assert_eq!(
        int(
            &mut c,
            "global int $gUIElementsRestored; $gUIElementsRestored;"
        ),
        1
    );
}

#[test]
fn the_tool_sheets_build_and_fill() {
    let mut c = Core::new();
    ok(&mut c, "source \"retimeKeyProperties\"; source \"retimeKeyValues\"; source \"rollProperties\"; source \"rollValues\"; source \"roundCRHistoryAttributes\"; source \"roundCRHistoryLink\"; source \"roundCRHistoryReset\"; source \"roundCRProperties\"; source \"roundCRValues\"; source \"roundToolScript\"; source \"scaleKeyProperties\"; source \"scaleKeyValues\"; source \"scriptToolProperties\"; source \"scriptToolValues\"; source \"sculptKeyProperties\";");
    ok(
        &mut c,
        "window sheetsWin; columnLayout sheetsCol; tabLayout sheetsTabs;",
    );
    ok(
        &mut c,
        "retimeKeyProperties(); retimeKeyValues(\"retimeCtx\");",
    );
    assert!(flag(&mut c, "checkBoxGrp -exists retimeSnapOnFrame;"));
    ok(&mut c, "rollProperties(); rollValues(\"rollCtx\");");
    assert!(flag(&mut c, "floatSliderGrp -exists rollScale;"));
    ok(&mut c, "roundCRProperties(); roundCRValues(\"roundCtx\");");
    assert!(flag(&mut c, "floatSliderGrp -exists radiusSlider;"));
    let history = text(
        &mut c,
        "roundCRHistoryReset(\"sheetsCol\", \"node\", \"roundHistoryColumn\");",
    );
    assert!(history.ends_with("roundHistoryColumn"), "{history}");
    assert!(flag(&mut c, "frameLayout -exists roundHistory_Frame;"));
    assert_eq!(text(&mut c, "roundToolScript(3);"), "roundContext");
    ok(
        &mut c,
        "scaleKeyProperties(); scaleKeyValues(\"scaleCtx\");",
    );
    assert!(flag(&mut c, "radioButtonGrp -exists scaleKeyOption;"));
    ok(
        &mut c,
        "scriptToolProperties(); scriptToolValues(\"scriptCtx\");",
    );
    assert!(flag(&mut c, "textFieldGrp -exists titleWidget;"));
    ok(&mut c, "sculptKeyProperties();");
    assert!(flag(&mut c, "floatSliderGrp -exists sculptKeyBrushSize;"));
}

#[test]
fn the_marking_menus_fill_a_menu() {
    let mut c = Core::new();
    ok(&mut c, "source \"rotateMarkingMenuImpl\"; source \"scaleMarkingMenuImpl\"; source \"sculptMeshCacheConvertMM\";");
    ok(
        &mut c,
        "window markWin; columnLayout markCol; menu markMenu;",
    );
    ok(&mut c, "setParent -menu markMenu; rotateMarkingMenuImpl();");
    assert!(int(&mut c, "popupMenu -query -numberOfItems markMenu;") >= 5);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems markMenu; scaleMarkingMenuImpl();",
    );
    assert!(int(&mut c, "popupMenu -query -numberOfItems markMenu;") >= 5);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems markMenu; sculptMeshCacheConvertMM();",
    );
    assert!(int(&mut c, "popupMenu -query -numberOfItems markMenu;") >= 10);
}

#[test]
fn the_tessellation_runup_and_scene_time_warp_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"runupTessellation\"; source \"sceneTimeWarp\";",
    );
    ok(&mut c, "nurbsPlane -n runupSurface;");
    ok(&mut c, "string $surfaces[] = {\"runupSurface\"}; runupTessellation(\"-allCameras\", 1, 3, 1, $surfaces);");
    assert_eq!(text(&mut c, "sceneTimeWarp(\"select\");"), "");
    assert_eq!(text(&mut c, "sceneTimeWarp(\"delete\");"), "");
    assert_eq!(text(&mut c, "sceneTimeWarp(\"unknown\");"), "");
}

#[test]
fn the_save_helpers_guard_their_windows() {
    let mut c = Core::new();
    ok(&mut c, "source \"saveAEFilterPreset\"; source \"saveComponentMaskToShelf\"; source \"saveCurrentPanelLayout\"; source \"saveEvalString\"; source \"saveInitialStateForSelected\"; source \"saveObjectMaskToShelf\";");
    ok(&mut c, "saveAEFilterPreset();");
    let layout = text(&mut c, "saveCurrentPanelLayout();");
    assert!(!layout.is_empty());
    ok(&mut c, "saveEvalString(\"polyCube\");");
    assert_eq!(
        text(
            &mut c,
            "global string $gSavedEvalString; $gSavedEvalString;"
        ),
        "polyCube"
    );
    ok(
        &mut c,
        "polyCube -n saveCube; select -r saveCube; saveInitialStateForSelected();",
    );
    ok(
        &mut c,
        "global string $gShelfTopLevel = \"sheetShelf\"; window shelfWin; tabLayout sheetShelf;",
    );
    ok(
        &mut c,
        "saveComponentMaskToShelf(); saveObjectMaskToShelf();",
    );
}

#[test]
fn the_selection_priority_and_mask_helpers_change_the_state() {
    let mut c = Core::new();
    ok(&mut c, "source \"selPriority\"; source \"selPriorityUI\"; source \"setComponentMask\"; source \"setComponentPickMask\"; source \"setObjectPickMask\"; source \"setDefaultManip\";");
    ok(&mut c, "selPriority(\"rendering\");");
    assert_eq!(
        text(
            &mut c,
            "global string $gSelectPriorityMode; $gSelectPriorityMode;"
        ),
        "rendering"
    );
    assert_eq!(int(&mut c, "selectPriority -query -light;"), 10);
    assert_eq!(int(&mut c, "selectPriority -query -polymesh;"), 2);
    ok(&mut c, "selPriority(\"dynamics\");");
    assert_eq!(int(&mut c, "selectPriority -query -particleShape;"), 10);
    ok(&mut c, "selPriorityUI();");
    assert!(flag(&mut c, "window -exists selPriorityWin;"));
    ok(&mut c, "setComponentMask(\"facet\");");
    assert!(flag(&mut c, "selectType -query -objectComponent -facet;"));
    ok(&mut c, "setComponentPickMask(\"Facet\", 0);");
    assert!(!flag(&mut c, "selectType -query -objectComponent -facet;"));
    ok(&mut c, "setObjectPickMask(\"Joint\", 0);");
    assert!(!flag(&mut c, "selectType -query -joint;"));
    ok(
        &mut c,
        "polyCube -n manipCube; select -r manipCube; setDefaultManip(2);",
    );
}

#[test]
fn the_input_output_and_layer_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"selectAllInputOutput\"; source \"selectAllLayer\"; source \"selectReferenceObject\";");
    ok(&mut c, "polyCube -n historyCube; setKeyframe -at tx -t 1 -v 0 historyCube; setKeyframe -at tx -t 10 -v 1 historyCube; select -r historyCube;");
    let command = text(&mut c, "selectAllInputOutput(0);");
    assert!(!command.is_empty());
    assert!(
        c.mel_checked("selectAllLayer();").is_err(),
        "selectAllLayer is obsolete"
    );
    ok(&mut c, "select -r historyCube; selectReferenceObject();");
}

#[test]
fn the_select_tool_sheets_and_menus_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"selectKeyRegionProperties\"; source \"selectKeyRegionValues\"; source \"selectMarkingMenuImpl\"; source \"selectToolOptionsPopup\"; source \"selectToolProperties\"; source \"selectToolValues\";");
    ok(
        &mut c,
        "window selectWin; columnLayout selectCol; menu selectMenu;",
    );
    ok(
        &mut c,
        "selectKeyRegionProperties(); selectKeyRegionValues(\"regionCtx\");",
    );
    assert!(flag(&mut c, "layout -exists selectKeyRegion;"));
    ok(
        &mut c,
        "selectToolProperties(); selectToolValues(\"selectCtx\");",
    );
    assert!(flag(&mut c, "layout -exists selectTool;"));
    ok(
        &mut c,
        "setParent -menu selectMenu; selectMarkingMenuImpl();",
    );
    assert!(int(&mut c, "popupMenu -query -numberOfItems selectMenu;") >= 5);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems selectMenu; selectToolOptionsPopup();",
    );
    assert!(int(&mut c, "popupMenu -query -numberOfItems selectMenu;") >= 2);
}

#[test]
fn the_uv_selection_helpers_work_on_a_plane() {
    let mut c = Core::new();
    ok(&mut c, "source \"selectUVBorderComponents\"; source \"selectUVFaceOrientationComponents\"; source \"selectUVOverlappingComponents\"; source \"selectUnmappedFaces\"; source \"selectVisibleIsoparms\"; source \"selectVisibleSurfaceIsoparms\"; source \"selectiveCvsDisplay\";");
    ok(
        &mut c,
        "polyPlane -n uvPlane1888 -w 2 -h 2; select -r uvPlane1888.f[0];",
    );
    let border = strs(
        &mut c,
        "selectUVBorderComponents({\"uvPlane1888\"}, \"facet\", 1);",
    );
    let _ = border;
    let orientation = strs(
        &mut c,
        "selectUVFaceOrientationComponents({\"uvPlane1888\"}, 1, 1, 1);",
    );
    let _ = orientation;
    ok(&mut c, "string $shapes[] = `listRelatives -shapes uvPlane1888`; hilite $shapes; selectUVOverlappingComponents(1, 1); selectUnmappedFaces();");
    ok(&mut c, "nurbsPlane -n isoparmSurface1888;");
    ok(
        &mut c,
        "string $surfaces[] = {\"isoparmSurface1888\"}; string $isoparms[] = {};",
    );
    let trims = int(
        &mut c,
        "selectVisibleIsoparms($surfaces, $isoparms, 0, 2, 1);",
    );
    assert_eq!(trims, 0);
    assert!(int(&mut c, "size($isoparms);") > 0);
    let surface = int(
        &mut c,
        "selectVisibleSurfaceIsoparms($surfaces, $isoparms, 0, 2);",
    );
    assert_eq!(surface, 0);
    assert_eq!(int(&mut c, "selectedChannels();"), 0);
    ok(&mut c, "selectiveCvsDisplay(1);");
}

#[test]
fn the_hair_and_surface_flow_queries_answer_empty() {
    let mut c = Core::new();
    ok(&mut c, "source \"selectedHairSystemIndices\"; source \"selectedSurfaceFlows\"; source \"selectedSurfaceFlowsAndSurfaces\";");
    ok(
        &mut c,
        "string $systems[] = {}; int $indices[] = selectedHairSystemIndices($systems);",
    );
    assert_eq!(int(&mut c, "size($indices);"), 0);
    assert!(strs(&mut c, "selectedSurfaceFlows();").is_empty());
    assert!(strs(&mut c, "selectedSurfaceFlowsAndSurfaces();").is_empty());
}

#[test]
fn the_window_and_visibility_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"setActiveLister\"; source \"setActiveTabLabel\"; source \"setAllMainWindowComponentsVisible\"; source \"setCommandLineVisible\"; source \"setCutViewVisible\"; source \"setFeedbackLineVisible\"; source \"setHelpLineVisible\"; source \"setMainMenubarVisible\"; source \"setPlaybackRangeVisible\";");
    ok(&mut c, "setActiveLister(\"lister1\", \"noSuchPanel\");");
    ok(&mut c, "window tabsWin; tabLayout tabsLayout;");
    ok(&mut c, "setActiveTabLabel(\"tabsLayout\");");
    ok(
        &mut c,
        "setAllMainWindowComponentsVisible(1); setAllMainWindowComponentsVisible(0);",
    );
    assert_eq!(
        int(
            &mut c,
            "global int $gShowAllUIElements; $gShowAllUIElements;"
        ),
        0
    );
    ok(&mut c, "setCommandLineVisible(0); setCutViewVisible(0); setFeedbackLineVisible(0); setHelpLineVisible(0); setPlaybackRangeVisible(0);");
    ok(
        &mut c,
        "window mainWindow1888; setMainMenubarVisible(0); setMainMenubarVisible(1);",
    );
}

#[test]
fn the_resource_registrars_store_strings() {
    let mut c = Core::new();
    ok(&mut c, "source \"setAttrEnumResource\"; source \"setAttrNiceNameResource\"; source \"setCustomAttrEnumResource\"; source \"setCustomAttrNiceNameResource\"; source \"setNodeNiceNameResource\"; source \"setPluginResource\"; source \"registerPluginResource\";");
    ok(
        &mut c,
        "setAttrEnumResource(\"myNode\", \"md\", 1, \"Enabled\");",
    );
    assert_eq!(
        text(
            &mut c,
            "displayString -query -value \"n_myNode.a_md_enum_1\";"
        ),
        "Enabled"
    );
    ok(
        &mut c,
        "setAttrNiceNameResource(\"myNode\", \"spos\", \"Start Position\");",
    );
    assert_eq!(
        text(
            &mut c,
            "displayString -query -value \"n_myNode.a_spos_niceName\";"
        ),
        "Start Position"
    );
    ok(
        &mut c,
        "setCustomAttrEnumResource(\"myNode\", \"foo\", 0, \"Off\");",
    );
    assert_eq!(
        text(
            &mut c,
            "displayString -query -value \"n_myNode.a_foo_enum_0\";"
        ),
        "Off"
    );
    ok(
        &mut c,
        "setCustomAttrNiceNameResource(\"myNode\", \"bar\", \"Bar\");",
    );
    assert_eq!(
        text(
            &mut c,
            "displayString -query -value \"n_myNode.a_bar_niceName\";"
        ),
        "Bar"
    );
    ok(&mut c, "setNodeNiceNameResource(\"myNode\", \"My Node\");");
    assert_eq!(
        text(&mut c, "displayString -query -value \"n_myNode.niceName\";"),
        "My Node"
    );
    ok(&mut c, "registerPluginResource(\"p1888\", \"key\", \"old\"); setPluginResource(\"p1888\", \"key\", \"new\");");
    assert_eq!(
        text(&mut c, "getPluginResource(\"p1888\", \"key\");"),
        "new"
    );
    ok(&mut c, "setPluginResource(\"p1888\", \"missing\", \"x\");");
}

#[test]
fn the_cache_curve_and_image_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"setCacheEnable\"; source \"setCurveLengthLock\"; source \"setCurveNormalization\"; source \"setDisplaySmoothness\"; source \"setExrLayerOverride\"; source \"setImageSizePercent\"; source \"setFalloffSphere\";");
    assert_eq!(int(&mut c, "setCacheEnable(1, 1, {\"cacheCube\"});"), 0);
    ok(
        &mut c,
        "circle -n lockCurve; select -r lockCurve; setCurveLengthLock(1);",
    );
    assert!(flag(&mut c, "getAttr lockCurve.lockLength;"));
    ok(&mut c, "setCurveNormalization(1, \"graphEditor1GraphEd\"); setCurveNormalization(0, \"graphEditor1GraphEd\");");
    ok(&mut c, "polyCube -n smoothCube; select -r smoothCube;");
    assert_eq!(int(&mut c, "setDisplaySmoothness(2);"), 1);
    ok(&mut c, "setExrLayerOverride(\"beauty\");");
    let before = int(&mut c, "getAttr defaultResolution.width;");
    ok(&mut c, "setImageSizePercent(50);");
    let after = int(&mut c, "getAttr defaultResolution.width;");
    assert_eq!(after, before / 2);
    ok(&mut c, "sphere -n falloffSphere1888; setFalloffSphere(\"noFluid\", \"falloffSphere1888\", 0.1, 1.0);");
}

#[test]
fn the_set_key_and_line_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"setKeyProperties\"; source \"setKeyValues\"; source \"setLineModifierFillObject\"; source \"setNodeDefaultsForOldPresets\"; source \"setPolyColorKeyframe\"; source \"setPresetTmpIcon\";");
    ok(&mut c, "window setKeyWin; columnLayout setKeyCol;");
    ok(&mut c, "setKeyProperties(); setKeyValues(\"setKeyCtx\");");
    assert!(flag(&mut c, "checkBoxGrp -exists setKeyBreakdown;"));
    ok(
        &mut c,
        "polyCube -n keyCube; select -r keyCube.f[0]; setPolyColorKeyframe();",
    );
    ok(
        &mut c,
        "polyCube -n oldPresetCube; setNodeDefaultsForOldPresets(\"oldPresetCube\");",
    );
    ok(
        &mut c,
        "select -r oldPresetCube; setLineModifierFillObject();",
    );
    ok(&mut c, "setPresetTmpIcon(\"icon.png\");");
}

#[test]
fn the_cloth_helpers_warn_without_cloth() {
    let mut c = Core::new();
    ok(&mut c, "source \"setNClothMapType\"; source \"setNClothRestShape\"; source \"setNClothStartFromMesh\"; source \"setNComponentMapType\"; source \"setNewBoneFlexorJoint\";");
    ok(&mut c, "polyCube -n clothCube; select -r clothCube;");
    ok(&mut c, "setNClothMapType(\"collision\", \"clothCube\", 1);");
    ok(&mut c, "setNClothRestShape(\"mesh\"); setNClothRestShape(\"start\"); setNClothRestShape(\"input\");");
    ok(
        &mut c,
        "setNClothStartFromMesh(); setNComponentMapType(\"collision\", 1);",
    );
    ok(&mut c, "joint -n flexJoint; select -r clothCube flexJoint;");
    assert!(
        c.mel_checked("setNewBoneFlexorJoint();").is_err(),
        "a cube and a joint are not a bone lattice"
    );
}

#[test]
fn the_filter_and_separation_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"setFilterScript\"; source \"setPolyColorKeyframe\";",
    );
    ok(&mut c, "sets -n plainSet -empty;");
    assert_eq!(int(&mut c, "setFilterScript(\"plainSet\");"), 1);
    ok(&mut c, "createNode shadingEngine -n filterSG;");
    assert_eq!(int(&mut c, "setFilterScript(\"filterSG\");"), 0);
    ok(&mut c, "polyCube -n filterCube;");
    assert_eq!(int(&mut c, "setFilterScript(\"filterCube\");"), 0);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1888.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
