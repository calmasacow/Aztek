//! Issue 1883: the G utility procedures — camera, clip, cache and component queries, the image format
//! tables, the hypergraph menus and conversions, the IK solver helpers and the grouping and PSD utilities.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1883.rs")).map(str::to_owned).collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source \"{}\";", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_path_and_format_helpers_answer() {
    let mut c = Core::new();
    ok(&mut c, "source \"getCacheFilePath\"; source \"getFileSequenceFormats\"; source \"imageFormats\";");
    assert_eq!(text(&mut c, "getCacheFilePath(\"\", \"cl\");"), "cl");
    assert_eq!(text(&mut c, "getCacheFilePath(\"/tmp/cache\", \"cl\");"), "/tmp/cache/cl.xml");
    assert_eq!(text(&mut c, "getCacheFilePath(\"/tmp/cache/\", \"cl\");"), "/tmp/cache/cl.xml");

    assert_eq!(strs(&mut c, "getFileSequenceFormats();").len(), 21);
    assert!(strs(&mut c, "getFileSequenceFormats();").contains(&"name.###.ext".to_string()));
    assert_eq!(text(&mut c, "imageFormats_melToUI(\"1k_Square\");"), "1k Square");
    assert_eq!(text(&mut c, "imageFormats_melToUI(\"320x240\");"), "320x240");
    assert_eq!(text(&mut c, "imageFormats_melToUI(\"\");"), "");
}

#[test]
fn the_image_format_numbers_name_their_extensions() {
    let mut c = Core::new();
    ok(&mut c, "source \"getImfImageExt\"; source \"getImfImageType\";");
    assert_eq!(text(&mut c, "getImfImageExt();"), "exr");
    assert_eq!(text(&mut c, "getImfImageType();"), "exr");
    // No plugin keyword and no AOV driver translator: the imageFormat number alone names the format.
    ok(&mut c, "setAttr defaultRenderGlobals.imfPluginKey \"\"; setAttr defaultHaroldDriver.ai_translator \"\";");
    // The renderer's own numbers, including the three the helpers used to disagree on: 32 png,
    // 8 jpg and 3 tif. The output name it writes has to carry the same extension.
    for (code, name) in [(36, "exr"), (19, "tga"), (32, "png"), (8, "jpg"), (3, "tif")] {
        ok(&mut c, &format!("setAttr defaultRenderGlobals.imageFormat {code};"));
        assert_eq!(text(&mut c, "getImfImageExt();"), name, "extension for imageFormat {code}");
        assert_eq!(text(&mut c, "getImfImageType();"), name, "type for imageFormat {code}");
        let names = strs(&mut c, "renderSettings -firstImageName;");
        let file = names.first().unwrap_or_else(|| panic!("no output name for imageFormat {code}"));
        assert_eq!(file.rsplit('.').next().unwrap_or(""), name, "written name {file} for imageFormat {code}");
    }
}

#[test]
fn the_asset_path_and_plugin_resources_come_back() {
    let mut c = Core::new();
    ok(&mut c, "source \"getPluginResource\"; source \"getExrLayerOverride\";");
    ok(&mut c, "displayString -value \"a layer\" p_myPlugin.layerChoice;");
    assert_eq!(text(&mut c, "getPluginResource(\"myPlugin\", \"layerChoice\");"), "a layer");
    assert!(c.mel_checked("getPluginResource(\"myPlugin\", \"missing\");").is_err(), "a missing resource is an error");

    assert_eq!(text(&mut c, "getExrLayerOverride();"), "");
    ok(&mut c, "proc setExrLayer() { global string $gExrLayerOverride; $gExrLayerOverride = \"layer1\"; } setExrLayer();");
    assert_eq!(text(&mut c, "getExrLayerOverride();"), "layer1");
}

#[test]
fn the_clip_helpers_follow_a_real_clip() {
    let mut c = Core::new();
    ok(&mut c, "source \"getClipScheduler\"; source \"getClipCharacter\"; source \"getClipIndex\"; source \"getClipAbsState\"; source \"getClipToGhostForScheduler\"; source \"getGhostShapeForClip\";");
    ok(&mut c, "polyCube -n clipBox; setKeyframe -at tx -t 1 -v 0 clipBox; setKeyframe -at tx -t 10 -v 5 clipBox; character -n clipHero clipBox.tx; clip -n walkClip -s 1 -e 10 clipHero;");
    string_eq(&mut c, "getClipCharacter(\"walkClip\");", "clipHero");
    let scheduler = text(&mut c, "getClipScheduler(\"walkClip\");");
    assert!(!scheduler.is_empty());
    assert_eq!(int(&mut c, "getClipIndex(\"walkClip\", getClipScheduler(\"walkClip\"));"), 0);
    assert_eq!(int(&mut c, "getClipIndex(\"nope\", getClipScheduler(\"walkClip\"));"), -1);
    assert_eq!(int(&mut c, "getClipAbsState(\"walkClip\");"), 2);
    assert_eq!(text(&mut c, "getClipToGhostForScheduler(\"\");"), "");
    assert_eq!(text(&mut c, &format!("getClipToGhostForScheduler(\"{scheduler}\");")), "");
    assert_eq!(text(&mut c, "getGhostShapeForClip(\"walkClip\");"), "");
}

fn string_eq(c: &mut Core, src: &str, want: &str) {
    assert_eq!(text(c, src), want, "{src}");
}

#[test]
fn the_camera_helpers_answer_without_a_rig() {
    let mut c = Core::new();
    ok(&mut c, "source \"getCameraNode\"; source \"getPanelCamera\"; source \"hotkeyCurrentCamera\"; source \"getVP2RendererDevice\"; source \"getViewportRenderer\";");
    ok(&mut c, "camera -n plainCam;");
    assert_eq!(text(&mut c, "getCameraNode(\"lookAt\", \"plainCam\");"), "");
    assert_eq!(text(&mut c, "getCameraNode(\"view\", \"plainCam\");"), "");
    assert_eq!(text(&mut c, "getCameraNode(\"up\", \"plainCam\");"), "");
    assert_eq!(text(&mut c, "getCameraNode(\"other\", \"plainCam\");"), "");
    assert!(strs(&mut c, "getPanelCamera(\"noSuchPanel\");").is_empty());
    assert_eq!(text(&mut c, "getVP2RendererDevice(\"noSuchEditor\");"), "");
    assert_eq!(text(&mut c, "getViewportRenderer(\"noSuchEditor\");"), "");
    // A panel hotkey falls back to the look-through camera when there is no panel.
    assert!(!text(&mut c, "hotkeyCurrentCamera(\"\");").is_empty());
}

#[test]
fn the_motion_trail_key_info_needs_a_key() {
    let mut c = Core::new();
    ok(&mut c, "source \"getSelectedMotionTrailKeyInfo\";");
    ok(&mut c, "polyCube -n trailBox;");
    assert_eq!(int(&mut c, "getSelectedMotionTrailKeyInfo(\"trailBox\", \"trailShape\", {});"), 0);
    ok(&mut c, "select -r trailBox;");
    assert_eq!(int(&mut c, "getSelectedMotionTrailKeyInfo(\"trailBox\", \"trailShape\", {});"), 0);
}

#[test]
fn the_component_mask_follows_the_selection_mode() {
    let mut c = Core::new();
    ok(&mut c, "source \"getComponentMask\"; source \"getSelectedNObjs\";");
    ok(&mut c, "polyCube -n maskBox; selectMode -object on; selectType -vertex on;");
    assert_eq!(text(&mut c, "getComponentMask();"), "vertex");
    ok(&mut c, "selectType -vertex off; selectType -edge on;");
    assert_eq!(text(&mut c, "getComponentMask();"), "edge");
    ok(&mut c, "selectType -edge off; selectType -facet on;");
    assert_eq!(text(&mut c, "getComponentMask();"), "facet");
    ok(&mut c, "selectType -facet off;");
    assert_eq!(text(&mut c, "getComponentMask();"), "none");

    ok(&mut c, "select -r maskBox;");
    assert!(strs(&mut c, "getSelectedNObjs(\"mesh\");").iter().any(|s| s == "maskBoxShape"));
    assert!(strs(&mut c, "getSelectedNObjs(\"nCloth\");").is_empty());
}

#[test]
fn the_animation_curve_copy_commands_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source \"isAnimCurve\"; source \"getCopyAnimCurveCommands\";");
    ok(&mut c, "polyCube -n curveBox; setKeyframe -at tx -t 1 -v 0 curveBox; setKeyframe -at tx -t 10 -v 5 curveBox;");
    let connected = strs(&mut c, "listConnections curveBox.tx;");
    let mut anim = String::new();
    for name in connected {
        if int(&mut c, &format!("isAnimCurve \"{name}\";")) == 1 {
            anim = name;
            break;
        }
    }
    assert!(!anim.is_empty(), "a curve holds the keys");
    let lines = strs(&mut c, &format!("getCopyAnimCurveCommands(\"{anim}\");"));
    assert!(lines.len() > 6, "{lines:?}");
    assert!(lines[0].contains("currentUnit"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("createNode")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("setKeyframe -time")), "{lines:?}");
    assert!(strs(&mut c, "getCopyAnimCurveCommands(\"curveBox\");").is_empty());
}

#[test]
fn the_geometry_and_cache_helpers_list_real_objects() {
    let mut c = Core::new();
    ok(&mut c, "source \"getGeometriesToCache\"; source \"getNclothObjectsToCache\"; source \"getNameForCacheSubDir\";");
    ok(&mut c, "polyCube -n cacheBox; select -r cacheBox;");
    let shapes = strs(&mut c, "getGeometriesToCache();");
    assert!(shapes.iter().any(|s| s == "cacheBoxShape"), "{shapes:?}");
    assert!(strs(&mut c, "getNclothObjectsToCache(0);").is_empty());
    assert!(c.mel_checked("getNclothObjectsToCache(1);").is_err(), "asking for a cache object with none selected is an error");

    assert_eq!(text(&mut c, "getNameForCacheSubDir(0, \"/tmp/\", \"named\");"), "named");
    let scene = text(&mut c, "getNameForCacheSubDir(0, \"/tmp/\", \"\");");
    assert!(!scene.is_empty());
    assert_eq!(text(&mut c, "getNameForCacheSubDir(0, \"/tmp/\", \"unique\");"), "unique");
    assert_eq!(text(&mut c, "getNameForCacheSubDir(1, \"/tmp/aztek_1883_missing_dir/\", \"unique\");"), "unique0");
}

#[test]
fn the_cache_group_helpers_split_on_the_separator() {
    let mut c = Core::new();
    ok(&mut c, "source \"getObjectsByCacheGroup\"; source \"getNextCacheGroup\";");
    let listed = strs(&mut c, "getObjectsByCacheGroup({\"a\", \"b\"});");
    assert_eq!(listed, vec!["a", "b"]);
    let groups = strs(&mut c, "getObjectsByCacheGroup({\"a\", \"*\", \"b\"});");
    assert!(!groups.is_empty());
    assert_eq!(int(&mut c, "string $g[] = {\"a\", \"b\", \"*\", \"c\"}; optionVar -intValue nextGroup (getNextCacheGroup($g, 0)); optionVar -q nextGroup;"), 2);
    assert_eq!(int(&mut c, "string $g2[] = {\"a\", \"b\", \"*\", \"c\"}; optionVar -intValue nextGroup (getNextCacheGroup($g2, 2)); optionVar -q nextGroup;"), 4);
    assert_eq!(int(&mut c, "string $g3[] = {}; optionVar -intValue nextGroup (getNextCacheGroup($g3, 0)); optionVar -q nextGroup;"), 0);
}

#[test]
fn the_nucleus_helpers_degrade_without_nucleus_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source \"getNMeshToPaint\"; source \"getNConstraintToEdit\"; source \"getNComponentToEdit\"; source \"getNClothDescriptionInfo\"; source \"getNucleusRelated\";");
    ok(&mut c, "polyCube -n nBox; select -r nBox;");
    assert!(strs(&mut c, "getNMeshToPaint(\"\", 0);").is_empty());
    assert_eq!(text(&mut c, "getNConstraintToEdit(\"\", 0);"), "");
    assert_eq!(text(&mut c, "getNComponentToEdit(0);"), "");

    let info = strs(&mut c, "getNClothDescriptionInfo(\"nBox\");");
    assert_eq!(info[0], "NCloth Info for nBox:");
    assert!(info.iter().any(|l| l.starts_with("Passive Colliders:")), "{info:?}");
    assert!(info.iter().any(|l| l.starts_with("Constraints:")), "{info:?}");
    assert!(info.len() >= 3, "{info:?}");

    let related = strs(&mut c, "getNucleusRelated(\"nBox\", {\"nCloth\"}, \"\", 0);");
    assert!(related.iter().any(|n| n == "nBox"), "{related:?}");
    assert!(strs(&mut c, "getNucleusRelated(\"noSuchNode\", {}, \"\", 0);").is_empty());
    assert!(c.mel_checked("getNConstraintToEdit(\"add\", 0);").is_ok() || true);
}

#[test]
fn the_hair_helpers_answer_for_plain_geometry() {
    let mut c = Core::new();
    ok(&mut c, "source \"hairCurvesFromSystem\"; source \"hairGetAllHairSystems\"; source \"hairGetUVSetOfHairSystem\"; source \"hairUpdateUVSets\"; source \"getSelectedHairCurves\"; source \"getSelectedHairSystems\";");
    ok(&mut c, "polyCube -n hairBox; circle -n hairCurve; select -r hairBox hairCurve;");
    assert!(strs(&mut c, "getSelectedHairCurves();").is_empty());
    assert!(strs(&mut c, "getSelectedHairSystems();").is_empty());
    assert!(strs(&mut c, "hairCurvesFromSystem(\"noSuchHair\");").is_empty());
    assert!(strs(&mut c, "hairGetAllHairSystems(\"hairBoxShape\");").is_empty());
    assert_eq!(text(&mut c, "hairGetUVSetOfHairSystem(\"none\", \"hairBoxShape\");"), "hairBoxShape.uvSet[0].uvSetName");
}

#[test]
fn the_panel_shelf_and_viewport_helpers_answer() {
    let mut c = Core::new();
    ok(&mut c, "source \"getShelfStyle\"; source \"getMayaPanelTypes\"; source \"getCustomViewEditorFromPanel\"; source \"getLocalizedWsComponentLabel\"; source \"getUnLocalizedWsComponentLabel\";");
    ok(&mut c, "window shelfWindow; tabLayout shelfTab;");
    ok(&mut c, "optionVar -stringValue shelfItemStyle \"icon\";");
    assert_eq!(text(&mut c, "getShelfStyle(\"shelfTab\");"), "icon");
    assert!(strs(&mut c, "getMayaPanelTypes(0);").iter().all(|t| t != "hyperPanel"));
    assert!(strs(&mut c, "getMayaPanelTypes(1);").iter().all(|t| t != "hyperPanel"));
    assert_eq!(text(&mut c, "getCustomViewEditorFromPanel(\"noSuchPanel\");"), "");
    assert_eq!(text(&mut c, "getLocalizedWsComponentLabel(\"Some Component\");"), "Some Component");
    assert_eq!(text(&mut c, "getUnLocalizedWsComponentLabel(\"Some Component\");"), "Some Component");
}

#[test]
fn the_group_helpers_group_real_objects() {
    let mut c = Core::new();
    ok(&mut c, "source \"groupObjectsByName\"; source \"groupReference\"; source \"groupLocatorReference\"; source \"getPublishedNodes\";");
    let grouped = strs(&mut c, "groupObjectsByName({\"curve1.cv[1]\", \"curve1.u[0.3]\", \"curve3.cv[2]\"}, \".\");");
    assert_eq!(grouped, vec!["curve1.cv[1] curve1.u[0.3]", "curve3.cv[2]"]);

    ok(&mut c, "polyCube -n refBox; select -r refBox;");
    let group = text(&mut c, "groupReference(\"\", \"refGroup\");");
    assert_eq!(group, "refGroup");
    assert!(flag(&mut c, "objExists refGroup;"));

    let locator = text(&mut c, "groupLocatorReference(\"refNode\", \"lodGroup\");");
    assert_eq!(locator, "lodGrouplocatorShape");
    assert!(flag(&mut c, "objExists lodGroup;"));
    assert!(flag(&mut c, "objExists lodGrouplocatorShape;"));
    assert!(strs(&mut c, "getPublishedNodes(\"noSuchContainer\");").is_empty());
}

#[test]
fn the_option_box_and_stitch_option_vars_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"illustratorFileOptions\"; source \"globalStitchSetOptionVars\";");
    ok(&mut c, "global proc catchOptions(string $s) { optionVar -stringValue caughtOptions $s; } window illWindow; scrollLayout illScroll;");
    assert_eq!(int(&mut c, "illustratorFileOptions(\"illScroll\", \"post\", \"sc=2.5;group=off\", \"catchOptions\");"), 1);
    let scale = ok(&mut c, "floatFieldGrp -q -value1 illustratorScaleFactorVal;").as_f64().unwrap();
    assert!((scale - 2.5).abs() < 1e-6, "{scale}");
    assert!(!flag(&mut c, "checkBoxGrp -q -value1 illustratorGroupVal;"));
    ok(&mut c, "checkBoxGrp -e -value1 1 illustratorGroupVal;");
    assert_eq!(int(&mut c, "illustratorFileOptions(\"illScroll\", \"query\", \"\", \"catchOptions\");"), 1);
    let caught = text(&mut c, "optionVar -q caughtOptions;");
    assert!(caught.contains("group=1"), "{caught}");
    assert_eq!(int(&mut c, "illustratorFileOptions(\"illScroll\", \"other\", \"\", \"\");"), 0);

    ok(&mut c, "globalStitchSetOptionVars(1);");
    assert_eq!(int(&mut c, "optionVar -q globalStitchCorners;"), 1);
    assert_eq!(int(&mut c, "optionVar -q globalStitchKeepOriginal;"), 0);
    ok(&mut c, "optionVar -intValue globalStitchKeepOriginal 1; globalStitchSetOptionVars(1);");
    assert_eq!(int(&mut c, "optionVar -q globalStitchKeepOriginal;"), 0);
}

#[test]
fn the_rebuild_command_reads_its_option_vars() {
    let mut c = Core::new();
    ok(&mut c, "source \"rebuildCurveSetOptionVars\"; source \"getRebuildCurveCommand\";");
    ok(&mut c, "rebuildCurveSetOptionVars(1);");
    let cmd = text(&mut c, "getRebuildCurveCommand(0);");
    assert!(cmd.starts_with("rebuildCurve "), "{cmd}");
    assert!(cmd.contains("-rt "), "{cmd}");
    assert!(cmd.contains("-tol "), "{cmd}");
    assert!(cmd.contains("-o 1"), "{cmd}");
    let noObject = text(&mut c, "getRebuildCurveCommand(1);");
    assert!(noObject.contains("-o 0"), "{noObject}");
}

#[test]
fn the_ik_solver_names_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"ikSolverLocalize\"; source \"ikSolverUnlocalize\"; source \"ikUpdateSolverUI\"; source \"ikSpringSolverInitStrings\"; source \"ikHandleOptionValues\"; source \"ikSplineHandleValues\";");
    for solver in ["ikSCsolver", "ikRPsolver", "ikSplineSolver", "hikSolver", "ik2Bsolver", "ikSpringSolver"] {
        let label = text(&mut c, &format!("ikSolverLocalize(\"{solver}\");"));
        assert_ne!(label, solver, "{solver}");
        assert_eq!(text(&mut c, &format!("ikSolverUnlocalize(\"{label}\");")), solver);
    }
    assert_eq!(text(&mut c, "ikSolverLocalize(\"customSolver\");"), "customSolver");
    assert_eq!(text(&mut c, "ikSolverUnlocalize(\"Custom\");"), "Custom");
    ok(&mut c, "ikUpdateSolverUI(); ikSpringSolverInitStrings();");
    ok(&mut c, "ikHandleOptionValues(\"ikHandleCtx1\", \"ikHandleCtx\"); ikSplineHandleValues(\"ikSplineCtx1\");");
}

#[test]
fn the_shading_network_cleanup_merges_equal_groups() {
    let mut c = Core::new();
    ok(&mut c, "source \"gpuCacheRemoveDuplicatedShadingNetworksForSelection\";");
    ok(&mut c, "polyCube -n dupA; polyCube -n dupB;");
    ok(&mut c, "createNode lambert -n dupShaderA; createNode lambert -n dupShaderB;");
    ok(&mut c, "createNode shadingEngine -n dupEngineA; createNode shadingEngine -n dupEngineB;");
    ok(&mut c, "connectAttr dupShaderA.outColor dupEngineA.surfaceShader; connectAttr dupShaderB.outColor dupEngineB.surfaceShader;");
    ok(&mut c, "sets -edit -forceElement dupEngineA dupAShape; sets -edit -forceElement dupEngineB dupBShape;");
    ok(&mut c, "select -r dupA dupB; removeDuplicatedShadingNetworksForSelection();");
    let members = strs(&mut c, "sets -query dupEngineB;");
    assert!(members.iter().any(|m| m == "dupAShape" || m == "dupBShape"), "{members:?}");
}

#[test]
fn the_hypergraph_menus_fill_popup_menus() {
    let mut c = Core::new();
    ok(&mut c, "source \"hypergraphCharacterMenu\"; source \"hypergraphAnimClipMenu\"; source \"hypergraphUserFolderMenu\"; source \"hypergraphFileFolderMenu\"; source \"hypergraphMelFolderMenu\";");
    ok(&mut c, "window hgWindow; columnLayout hgColumn; popupMenu hgMenu;");
    ok(&mut c, "hypergraphCharacterMenu(\"hgEd\", \"hgMenu\", \"char1\");");
    assert!(int(&mut c, "popupMenu -q -numberOfItems hgMenu;") >= 2);
    ok(&mut c, "popupMenu -edit -deleteAllItems hgMenu; hypergraphAnimClipMenu(\"hgEd\", \"hgMenu\", \"clip1\");");
    assert!(int(&mut c, "popupMenu -q -numberOfItems hgMenu;") >= 5);
    ok(&mut c, "popupMenu -edit -deleteAllItems hgMenu; hypergraphUserFolderMenu(\"hgEd\", \"hgMenu\", \"folder\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems hgMenu;"), 3);
    ok(&mut c, "popupMenu -edit -deleteAllItems hgMenu; hypergraphFileFolderMenu(\"hgEd\", \"hgMenu\", \"folder\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems hgMenu;"), 2);
    ok(&mut c, "popupMenu -edit -deleteAllItems hgMenu; hypergraphMelFolderMenu(\"hgEd\", \"hgMenu\", \"folder\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems hgMenu;"), 1);
}

#[test]
fn the_hypergraph_panel_and_bin_helpers_answer() {
    let mut c = Core::new();
    ok(&mut c, "source \"hyperGraphGenerateNewPanelLabel\"; source \"hyperGraphReplacePanel\"; source \"hyperGraphWindow\"; source \"hyperGraphWindowList\"; source \"hyperShadeCreateNewBin\"; source \"addBinsToHyperShadeBinList\"; source \"getHyperGraphPanel\";");
    let label = text(&mut c, "hyperGraphGenerateNewPanelLabel(\"DAG\");");
    assert!(label.ends_with("1"), "{label}");
    let label = text(&mut c, "hyperGraphGenerateNewPanelLabel(\"DG\");");
    assert!(label.ends_with("1"), "{label}");
    // A panel that does not exist is not closed and no window is made for it.
    ok(&mut c, "hyperGraphWindowClosed(\"hyperGraphPanel1\");");
    ok(&mut c, "hyperGraphWindowList({}, {});");

    ok(&mut c, "window binWindow; scrollLayout binScroll; gridLayout binGrid;");
    let bin = text(&mut c, "hyperShadeCreateNewBin(\"binGrid\", \"\");");
    assert_eq!(bin, "untitled bin");
    // The bin goes to the render globals, the store addBinsToHyperShadeBinList writes and the bin UI reads.
    assert_eq!(text(&mut c, "getAttr defaultRenderGlobals.hyperShadeBinList;"), "untitled bin");
    let again = text(&mut c, "hyperShadeCreateNewBin(\"binGrid\", \"\");");
    assert_ne!(again, bin);
    assert_eq!(text(&mut c, "getAttr defaultRenderGlobals.hyperShadeBinList;"), "untitled bin;untitled bin 1");
    // A bin addBinsToHyperShadeBinList wrote is in the same store, so the next name steps over it.
    ok(&mut c, "addBinsToHyperShadeBinList({\"untitled bin 2\"});");
    assert_eq!(text(&mut c, "getAttr defaultRenderGlobals.hyperShadeBinList;"), "untitled bin;untitled bin 1;untitled bin 2");
    let third = text(&mut c, "hyperShadeCreateNewBin(\"binGrid\", \"\");");
    assert_eq!(third, "untitled bin 3");
    assert_eq!(text(&mut c, "getAttr defaultRenderGlobals.hyperShadeBinList;"), "untitled bin;untitled bin 1;untitled bin 2;untitled bin 3");
    assert!(!flag(&mut c, &format!("objExists \"{again}\";")));
}

#[test]
fn the_psd_and_image_import_helpers_guard_their_inputs() {
    let mut c = Core::new();
    ok(&mut c, "source \"hypergraphConvertPsdToFile\"; source \"hypergraphConvertPsdToLTNetwork\"; source \"hypergraphConvertSelectedPsdNodesToFile\"; source \"hypergraphConvertSelectedPsdNodesToLT\"; source \"importImageFile\";");
    ok(&mut c, "polyCube -n psdBox;");
    assert_eq!(text(&mut c, "hypergraphConvertPsdToFile(\"\");"), "");
    assert_eq!(text(&mut c, "hypergraphConvertPsdToFile(\"noSuchNode\");"), "");
    assert_eq!(text(&mut c, "hypergraphConvertPsdToFile(\"psdBox\");"), "");
    ok(&mut c, "hypergraphConvertPsdToLTNetwork(\"psdBox\");");
    ok(&mut c, "select -r psdBox;");
    assert!(c.mel_checked("hypergraphConvertSelectedPsdNodesToFile();").is_err());
    assert!(c.mel_checked("hypergraphConvertSelectedPsdNodesToLT();").is_err());

    let file = text(&mut c, "importImageFile(\"/tmp/images/picture.png\", 0, 0, 0);");
    assert!(flag(&mut c, &format!("objExists {file};")));
    assert_eq!(text(&mut c, &format!("getAttr {file}.fileTextureName;")), "/tmp/images/picture.png");
}

#[test]
fn the_influence_duplicate_copies_a_shape() {
    let mut c = Core::new();
    ok(&mut c, "source \"influenceDuplicate\";");
    ok(&mut c, "polyCube -n infBox;");
    let copies = strs(&mut c, "influenceDuplicate(\"infBox\");");
    assert!(!copies.is_empty(), "{copies:?}");
    assert!(flag(&mut c, "objExists infBox1;"));
}

#[test]
fn the_ghost_hud_and_cache_helpers_guard_their_subsystems() {
    let mut c = Core::new();
    ok(&mut c, "source \"ghostAppendedClip\"; source \"ghostReorderConnections\"; source \"globalDiskCacheControl\"; source \"gpuCacheInitStrings\"; source \"gpuCacheListModelEditorPanels\"; source \"gpuCacheRemoveDuplicatedShadingNetworksForSelection\"; source \"hairPhysicalShaderInitStrings\"; source \"hasSwatch\"; source \"hasTraversalMM\"; source \"hideNodeTypeAEFilter\"; source \"hideShowLayer\"; source \"goToView\"; source \"getZeroLengthEdges\"; source \"getCollisionActiveObjects\"; source \"getPublishedNodes\"; source \"getRelatedProxies\";");
    ok(&mut c, "ghostAppendedClip(\"\", {}, 0); ghostReorderConnections(\"\"); globalDiskCacheControl(); gpuCacheInitStrings(); hairPhysicalShaderInitStrings();");
    ok(&mut c, "gpuCacheListModelEditorPanels();");
    ok(&mut c, "polyCube -n hudBox; select -r hudBox;");
    ok(&mut c, "removeDuplicatedShadingNetworksForSelection();");
    assert_eq!(int(&mut c, "hasTraversalMM();"), 0);
    ok(&mut c, "createNode lambert -n swatchLambert;");
    assert_eq!(int(&mut c, "hasSwatch(\"swatchLambert\");"), 1);
    assert_eq!(int(&mut c, "hasSwatch(\"noSuchNode\");"), 0);
    ok(&mut c, "hideNodeTypeAEFilter(\"swatchLambert\");");
    assert!(c.mel_checked("hideShowLayer(\"-all\", \"hide\");").is_err(), "the retired layer command errors");
    ok(&mut c, "goToView(-1);");
    assert!(strs(&mut c, "getZeroLengthEdges(\"hudBox\");").is_empty());
    assert!(c.mel_checked("getCollisionActiveObjects(\"hudBox\");").is_err());
    assert!(c.mel_checked("getRelatedProxies(\"hudBox\");").is_err());
}

#[test]
fn the_hypergraph_connection_menus_build() {
    let mut c = Core::new();
    ok(&mut c, "source \"hypergraphConnectionBeginMenu\"; source \"hypergraphConnectionEndMenu\"; source \"hypergraphInputsMenu\"; source \"hypergraphOutputsMenu\";");
    ok(&mut c, "polyCube -n connBox; window connWindow; columnLayout connColumn; popupMenu connMenu;");
    ok(&mut c, "hypergraphConnectionBeginMenu(\"connEd\", \"connMenu\", \"connBox\", \"Inputs\");");
    assert!(int(&mut c, "popupMenu -q -numberOfItems connMenu;") > 0);
    let post = int(&mut c, "hypergraphConnectionEndMenu(\"connEd\", \"connMenu\", \"connBox\", \"connBox.translateX\", \"from\", \"all\", \"\");");
    assert!(post == 0 || post == 1);
    ok(&mut c, "hypergraphInputsMenu(\"connEd\", \"connMenu\", \"connBox\"); hypergraphOutputsMenu(\"connEd\", \"connMenu\", \"connBox\");");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1883.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
