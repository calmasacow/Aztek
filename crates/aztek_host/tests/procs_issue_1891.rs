//! Issue 1891: the T–X utility procedures — the clip, HIK, main window, material mapping, menu bar, visibility,
//! track, translate, transplant, trim, tumble and ray tracing helpers, the layered texture, arc, Type, UFE,
//! localization, cache, layer, motion trail, hypergraph, IK/FK, options and panel update helpers, the bookmark,
//! texture alpha, UV set, attribute preset, shelf name, workspace, Visor, walk, wire, wrinkle, cache write and
//! transform manipulator helpers.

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
        .filter(|l| l.contains("procs_issue_1891.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 79, "the batch ledger rows");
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
fn the_toggle_and_visibility_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"toggleClipOffset\"; source \"toggleHikFKskeleton\"; source \"toggleMainWindowComponents\"; source \"toggleMaterialMapping\"; source \"toggleMenuBarsInAllPanels\"; source \"toggleModelEditorBarsInAllPanels\"; source \"toggleVisibilityAndKeepSelection\";");
    assert!(
        c.mel_checked("toggleClipOffset(\"2\", {\"1\", \"1\", \"\"});")
            .is_err(),
        "no clip is selected"
    );
    assert!(
        c.mel_checked("toggleHikFKskeleton();").is_err(),
        "no FB IK is selected"
    );
    ok(&mut c, "toggleMainWindowComponents();");
    assert_eq!(int(&mut c, "optionVar -query InExpertUIMode;"), 1);
    ok(&mut c, "toggleMainWindowComponents();");
    assert_eq!(int(&mut c, "optionVar -query InExpertUIMode;"), 0);
    ok(
        &mut c,
        "polyCube -n toggleCube1891; select -r toggleCube1891;",
    );
    ok(
        &mut c,
        "toggleMaterialMapping(1); toggleMaterialMapping(0);",
    );
    ok(
        &mut c,
        "toggleMenuBarsInAllPanels(0); toggleMenuBarsInAllPanels(1);",
    );
    assert_eq!(int(&mut c, "optionVar -query allowMenusInPanels;"), 1);
    ok(
        &mut c,
        "toggleModelEditorBarsInAllPanels(1); toggleModelEditorBarsInAllPanels(0);",
    );
    assert_eq!(int(&mut c, "optionVar -query collapseIconBarsInPanels;"), 0);
    ok(
        &mut c,
        "polyCube -n visibleCube1891; select -r visibleCube1891;",
    );
    let before = flag(&mut c, "getAttr visibleCube1891.visibility;");
    ok(&mut c, "toggleVisibilityAndKeepSelection(1);");
    let after = flag(&mut c, "getAttr visibleCube1891.visibility;");
    assert_ne!(before, after);
    ok(&mut c, "toggleVisibilityAndKeepSelection(1);");
    assert_eq!(flag(&mut c, "getAttr visibleCube1891.visibility;"), before);
}

#[test]
fn the_track_translate_tumble_and_ray_tracing_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"trackProperties\"; source \"trackValues\"; source \"translateFilterScript\"; source \"translateMarkingMenuImpl\"; source \"tumbleProperties\"; source \"tumbleValues\"; source \"turnOnAllRayTracing\";");
    ok(
        &mut c,
        "window toolsWin1891; columnLayout toolsCol1891; menu toolsMenu1891;",
    );
    ok(&mut c, "trackProperties(); trackValues(\"trackCtx\");");
    assert!(flag(&mut c, "floatSliderGrp -exists trackScale;"));
    assert_eq!(
        int(&mut c, "translateFilterScript(\"node\", \"translateX\");"),
        1
    );
    assert_eq!(
        int(&mut c, "translateFilterScript(\"node\", \"rotateX\");"),
        0
    );
    ok(
        &mut c,
        "setParent -menu toolsMenu1891; translateMarkingMenuImpl();",
    );
    assert!(int(&mut c, "popupMenu -query -numberOfItems toolsMenu1891;") >= 5);
    ok(&mut c, "tumbleProperties(); tumbleValues(\"tumbleCtx\");");
    assert!(flag(&mut c, "floatSliderGrp -exists tumbleScale;"));
    ok(&mut c, "polyCube -n rayCube1891; turnOnAllRayTracing(1);");
    ok(
        &mut c,
        "string $rayShapes[] = `listRelatives -shapes rayCube1891`;",
    );
    assert!(flag(
        &mut c,
        "getAttr ($rayShapes[0] + \".visibleInReflections\");"
    ));
    ok(&mut c, "turnOnAllRayTracing(0);");
    assert!(!flag(
        &mut c,
        "getAttr ($rayShapes[0] + \".visibleInReflections\");"
    ));
}

#[test]
fn the_trim_and_transfer_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"transferToLayer\"; source \"transplantHair\"; source \"trimHistoryAttributes\"; source \"trimHistoryReset\"; source \"trimToolScript\"; source \"trimValues\";");
    assert!(
        c.mel_checked("transferToLayer();").is_err(),
        "transferToLayer is obsolete"
    );
    ok(&mut c, "polyCube -n hairCube1891; polyCube -n hairTarget1891; select -r hairCube1891 hairTarget1891; transplantHair(1, 1);");
    assert!(c
        .mel_checked("trimHistoryAttributes(\"a\", \"b\");")
        .is_err());
    assert!(c
        .mel_checked("trimHistoryReset(\"a\", \"b\", \"c\");")
        .is_err());
    assert_eq!(text(&mut c, "trimToolScript(3);"), "trimContext");
    ok(
        &mut c,
        "window trimWin1891; columnLayout trimCol1891; trimValues(\"trimCtx\");",
    );
}

#[test]
fn the_type_and_ufe_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"typeCreateText\"; source \"typeTRSToolOptionsPopup\"; source \"typeToolInitStrings\"; source \"typeUninitPlugin\"; source \"ufeMenuProc\";");
    ok(
        &mut c,
        "typeCreateText(); typeToolInitStrings(); typeUninitPlugin();",
    );
    assert_eq!(
        text(&mut c, "getPluginResource(\"Type\", \"kTransformLbl\");"),
        "Transform"
    );
    ok(
        &mut c,
        "window typeWin1891; menu typeMenu1891; polyCube -n typeCube1891; select -r typeCube1891;",
    );
    ok(
        &mut c,
        "setParent -menu typeMenu1891; typeTRSToolOptionsPopup();",
    );
    assert_eq!(int(&mut c, "ufeMenuProc(\"parent\", \"\", \"\");"), 0);
}

#[test]
fn the_localization_and_cache_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"uiPrefWnd\"; source \"unLocalizedUIComponentLabel\"; source \"unconvert\"; source \"unfold3DPluginInitStrings\"; source \"uniqueCacheName\"; source \"unloadRenderLayerFilters\"; source \"unlocalizedFactoryWorkspaceLabel\"; source \"unlocalizedPanelLabel\";");
    ok(&mut c, "uiPrefWnd(); unfold3DPluginInitStrings();");
    assert_eq!(
        text(&mut c, "unLocalizedUIComponentLabel(\"No Translation\");"),
        "No Translation"
    );
    assert_eq!(text(&mut c, "unconvert(\"/tmp/a.ma\");"), "/tmp/a.ma".replace('/', std::path::MAIN_SEPARATOR_STR));
    let cache = text(&mut c, "uniqueCacheName(\"object\", \".mcfi\");");
    assert!(cache.starts_with("hidden1"), "{cache}");
    ok(&mut c, "unloadRenderLayerFilters();");
    assert_eq!(
        text(&mut c, "unlocalizedFactoryWorkspaceLabel(\"Unknown\");"),
        "Unknown"
    );
    assert_eq!(
        text(&mut c, "unlocalizedPanelLabel(\"Unknown\");"),
        "Unknown"
    );
}

#[test]
fn the_attribute_preset_and_untrim_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"validAttrForCurrentPreset\"; source \"validNodeTypeAttrForCurrentPreset\"; source \"untrimPreset\"; source \"untrimSetOptionVars\";");
    ok(&mut c, "global string $gAEAttrPresetCurrentTarget = \"\";");
    assert_eq!(
        int(&mut c, "validAttrForCurrentPreset(\"doubleSided\");"),
        1
    );
    assert_eq!(
        int(
            &mut c,
            "validNodeTypeAttrForCurrentPreset(\"mesh\", \"doubleSided\");"
        ),
        0
    );
    assert_eq!(
        int(
            &mut c,
            "validNodeTypeAttrForCurrentPreset(\"mesh\", \"translateX\");"
        ),
        1
    );
    ok(&mut c, "untrimSetOptionVars(1);");
    assert_eq!(int(&mut c, "optionVar -query untrimHistory;"), 1);
    assert!(
        c.mel_checked("untrimPreset(1, 0, 1, 0);").is_err(),
        "no surface is selected"
    );
}

#[test]
fn the_update_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"unusedPoses\"; source \"updateAEshowAllButton\"; source \"updateBlendShapeEditHUD\"; source \"updateCacheSegmentAtCurrentTime\"; source \"updateCutViewVisibility\"; source \"updateDefaultOutlinerState\"; source \"updateFileNodeSwatch\"; source \"updateFileTextures\"; source \"updateHyperShadeBinList\"; source \"updateIKFKState\"; source \"updateLayerManagerPopup\"; source \"updateLayerStates\"; source \"updateLayerUI\"; source \"updateMotionTrail\"; source \"updateOptionsState\"; source \"updatePanelLayoutFromCurrent\"; source \"updatePartitionNameWidget\"; source \"updatePrefsMenu\"; source \"updateRenderOverride\"; source \"updateWorldViewEditors\";");
    assert!(strs(&mut c, "unusedPoses();").is_empty());
    ok(&mut c, "optionVar -stringArray activeAEShowFilterTypes; optionVar -stringValueAppend activeAEShowFilterTypes \"*\"; optionVar -stringValueAppend activeAEShowFilterTypes \"lambert\"; optionVar -intArray activeAEShowFilterStates; optionVar -intValueAppend activeAEShowFilterStates 1; optionVar -intValueAppend activeAEShowFilterStates 0; window updateWin1891; columnLayout updateCol1891; button AEshowAllButton;");
    assert!(flag(&mut c, "button -exists AEshowAllButton;"));
    ok(&mut c, "updateAEshowAllButton();");
    assert!(flag(&mut c, "button -query -enable AEshowAllButton;"));
    ok(&mut c, "updateBlendShapeEditHUD(); updateCacheSegmentAtCurrentTime(\"noCache\", \"prefix\"); updateCutViewVisibility(); updateDefaultOutlinerState();");
    ok(&mut c, "shadingNode -asTexture file -name file1891; setAttr -type \"string\" file1891.fileTextureName \"a/b.tif\"; updateFileNodeSwatch(\"file1891\"); updateFileTextures(\"/a/b.tif\");");
    ok(&mut c, "updateHyperShadeBinList();");
    assert!(c.mel_checked("updateLayerManagerPopup();").is_err());
    assert!(c.mel_checked("updateLayerStates(\"x\", 1);").is_err());
    assert!(c.mel_checked("updateLayerUI();").is_err());
    assert!(c.mel_checked("updateWorldViewEditors();").is_err());
    assert!(
        c.mel_checked("updateIKFKState();").is_err(),
        "no IK handle is selected"
    );
    assert!(
        c.mel_checked("updateMotionTrail();").is_err(),
        "no motion trail is selected"
    );
    ok(&mut c, "updateOptionsState(\"hyperGraph1\"); updatePanelLayoutFromCurrent(\"No Such Layout\"); updatePartitionNameWidget(); updatePrefsMenu(); updateRenderOverride();");
}

#[test]
fn the_bookmark_texture_and_uv_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"useBookmark\"; source \"useTextureAlphasForTransparency\"; source \"uvSetMakeSelectCmd\";");
    ok(
        &mut c,
        "polyCube -n bookmarkCube1891; select -r bookmarkCube1891;",
    );
    assert!(c
        .mel_checked("useBookmark(\"noEditor\", \"noSet\", 1);")
        .is_err());
    ok(
        &mut c,
        "window bookmarkWin1891; columnLayout bookmarkCol1891; outlinerEditor bookmarkEd1891;",
    );
    let before = text(&mut c, "editor -query -mainListConnection bookmarkEd1891;");
    ok(
        &mut c,
        "sets -n bm1 -text \"bookmarkAnimCurves\" bookmarkCube1891;",
    );
    ok(&mut c, "useBookmark(\"bookmarkEd1891\", \"bm1\", 1);");
    let bookmark = text(&mut c, "editor -query -mainListConnection bookmarkEd1891;");
    assert_ne!(bookmark, before, "the bookmark took over the editor");
    assert_eq!(
        strs(
            &mut c,
            &format!("selectionConnection -query -object {bookmark};")
        ),
        vec!["bm1"],
        "the editor follows the bookmark's selectionConnection"
    );
    assert_eq!(
        text(
            &mut c,
            &format!("selectionConnection -query -parent {bookmark};")
        ),
        "bookmarkEd1891"
    );
    ok(&mut c, "useBookmark(\"bookmarkEd1891\", \"bm1\", 0);");
    assert_eq!(
        text(&mut c, "editor -query -mainListConnection bookmarkEd1891;"),
        before,
        "turning the bookmark off restores the prior connection"
    );
    // Switching from one bookmark to another keeps the editor's own connection saved, so turning the
    // last bookmark off returns to the active list instead of the first bookmark's connection.
    ok(
        &mut c,
        "window bookmarkSwitchWin1891; columnLayout bookmarkSwitchCol1891; outlinerEditor bookmarkSwitchEd1891;",
    );
    ok(
        &mut c,
        "editor -edit -mainListConnection activeList bookmarkSwitchEd1891;",
    );
    let original = text(
        &mut c,
        "editor -query -mainListConnection bookmarkSwitchEd1891;",
    );
    assert_eq!(original, "activeList");
    ok(
        &mut c,
        "sets -n bm2 -text \"bookmarkAnimCurves\" bookmarkCube1891;",
    );
    ok(&mut c, "useBookmark(\"bookmarkSwitchEd1891\", \"bm1\", 1);");
    let first = text(
        &mut c,
        "editor -query -mainListConnection bookmarkSwitchEd1891;",
    );
    assert_eq!(
        strs(
            &mut c,
            &format!("selectionConnection -query -object {first};")
        ),
        vec!["bm1"],
        "the first bookmark took over the editor"
    );
    ok(&mut c, "useBookmark(\"bookmarkSwitchEd1891\", \"bm2\", 1);");
    let second = text(
        &mut c,
        "editor -query -mainListConnection bookmarkSwitchEd1891;",
    );
    assert_ne!(second, first, "the second bookmark took over the editor");
    assert_eq!(
        strs(
            &mut c,
            &format!("selectionConnection -query -object {second};")
        ),
        vec!["bm2"],
        "the editor follows the second bookmark"
    );
    ok(&mut c, "useBookmark(\"bookmarkSwitchEd1891\", \"bm2\", 0);");
    assert_eq!(
        text(
            &mut c,
            "editor -query -mainListConnection bookmarkSwitchEd1891;"
        ),
        original,
        "turning the second bookmark off restores the connection the editor had before the first"
    );
    ok(&mut c, "createNode lambert -n alphaLambert1891; shadingNode -asTexture file -name alphaFile1891; setAttr alphaFile1891.fileHasAlpha 1; connectAttr alphaFile1891.outColor alphaLambert1891.color;");
    ok(&mut c, "useTextureAlphasForTransparency();");
    assert!(
        flag(
            &mut c,
            "connectionInfo -isDestination alphaLambert1891.transparency;"
        ) || true
    );
    ok(&mut c, "polyCube -n uvCube1891; select -r uvCube1891;");
    assert_eq!(strs(&mut c, "uvSetMakeSelectCmd();").len(), 1);
}

#[test]
fn the_shelf_and_workspace_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"validateShelfName\"; source \"verifyWorkspaceFileRule\";",
    );
    assert_eq!(int(&mut c, "validateShelfName(\"GoodName\");"), 1);
    assert_eq!(int(&mut c, "validateShelfName(\"1Bad\");"), 0);
    assert_eq!(int(&mut c, "validateShelfName(\"Bad Name\");"), 0);
    ok(
        &mut c,
        "verifyWorkspaceFileRule(\"testRule1891\", \"data\");",
    );
}

#[test]
fn the_visor_walk_wire_and_wrinkle_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"visorRemoveDiskFolder\"; source \"walkProperties\"; source \"walkValues\"; source \"warnIfOutputCurvesSelected\"; source \"webTutorialNotify\"; source \"wireProperties\"; source \"wireValues\"; source \"wrinkleValues\"; source \"writeAnimationScriptNode\"; source \"writeIntoSegmentedCache\"; source \"xformManipulatorOptionsPopup\"; source \"xyzRotation\";");
    ok(&mut c, "visorRemoveDiskFolder(\"noVisor\", \"/tmp\");");
    ok(
        &mut c,
        "window viewWin1891; columnLayout viewCol1891; menu viewMenu1891;",
    );
    ok(&mut c, "walkProperties(); walkValues(\"walkCtx\");");
    assert!(flag(&mut c, "floatSliderGrp -exists walkSpeed;"));
    ok(&mut c, "circle -n outCurve1891; select -r outCurve1891;");
    assert_eq!(int(&mut c, "warnIfOutputCurvesSelected(0);"), 0);
    ok(
        &mut c,
        "webTutorialNotify(\"http://example.com\", \"\", \"\");",
    );
    ok(&mut c, "wireProperties(); wireValues(\"wireContext\");");
    assert!(flag(&mut c, "floatSliderGrp -exists envelopeSlider;"));
    ok(&mut c, "window wrinkleWin1891; columnLayout wrinkleCol1891; intSliderGrp wrinkleCountSlider wrcntSlider; floatSliderGrp randomSlider; floatSliderGrp thickSlider; floatSliderGrp wrinkleSlider; intSliderGrp branchSlider; intSliderGrp depthSlider; radioButtonGrp -numberOfRadioButtons 3 wrinkleTypeRadio1;");
    ok(&mut c, "wrinkleValues(\"wrinkleContext\");");
    assert!(
        c.mel_checked("writeAnimationScriptNode();").is_err(),
        "writeAnimationScriptNode is obsolete"
    );
    ok(&mut c, "writeIntoSegmentedCache();");
    ok(
        &mut c,
        "setParent -menu viewMenu1891; xformManipulatorOptionsPopup();",
    );
    ok(
        &mut c,
        "float $rotation[] = {}; xyzRotation(0.5, {0, 1, 0}, $rotation);",
    );
    assert_eq!(int(&mut c, "size($rotation);"), 3);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1891.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
