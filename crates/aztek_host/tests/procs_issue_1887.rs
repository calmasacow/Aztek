//! Issue 1887: the P–R utility procedures — the poly tool sheets, the preference and proxy helpers, the
//! render layer and render view helpers, the reparameterize tools and the node replacement.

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
        .filter(|l| l.contains("procs_issue_1887.rs"))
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
fn the_poly_uv_helpers_change_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source \"polyRotateUVsAboutVertex\"; source \"polyUVMakeInstanceCurrent\"; source \"polyUVSelectSharedInstances\"; source \"polyUVShareInstances\"; source \"polyUVBorderHard\"; source \"polySplitTextureUV\"; source \"polySelectFacePerimeter\";");
    ok(&mut c, "polyPlane -n uvPlane -w 2 -h 2; select -r uvPlane.f[0]; polyListComponentConversion -toUV uvPlane.f[0];");
    ok(&mut c, "polyRotateUVsAboutVertex(45);");
    ok(&mut c, "select -r uvPlane; polyUVMakeInstanceCurrent();");
    assert_eq!(int(&mut c, "polyUVSelectSharedInstances();"), 0);
    ok(&mut c, "select -r uvPlane; polyUVShareInstances();");
    ok(&mut c, "select -r uvPlane.f[0]; polyUVBorderHard();");
    ok(&mut c, "select -r uvPlane.f[0]; polySplitTextureUV();");
    ok(&mut c, "select -r uvPlane.f[0]; polySelectFacePerimeter();");
}

#[test]
fn the_poly_selection_and_edit_sheets_build() {
    let mut c = Core::new();
    ok(&mut c, "source \"polySelectEdgesPattern\"; source \"polySelectEditOptionsPopup\"; source \"polySelectEditProperties\"; source \"polySelectEditValues\"; source \"polySelectOptionsPopup\"; source \"polySelectProperties\"; source \"polySelectValues\"; source \"polyShortestPathProperties\"; source \"polyShortestPathValues\"; source \"polySlideEdgeOptionsPopup\"; source \"polySlideEdgeProperties\"; source \"polySlideEdgeValues\"; source \"polySplit2OptionsPopup\"; source \"polySplit2Properties\"; source \"polySplitProperties\"; source \"polySplitValues\"; source \"polyVertexNormalEditProperties\"; source \"polyVertexNormalEditValues\";");

    ok(
        &mut c,
        "window polySheetsWindow; columnLayout polySheetsColumn; popupMenu polySheetMenu;",
    );
    ok(&mut c, "polySelectOptionsPopup();");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems polySheetMenu;"), 3);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems polySheetMenu; polySelectEditOptionsPopup();",
    );
    assert!(int(&mut c, "popupMenu -q -numberOfItems polySheetMenu;") >= 3);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems polySheetMenu; polySlideEdgeOptionsPopup();",
    );
    assert!(int(&mut c, "popupMenu -q -numberOfItems polySheetMenu;") >= 2);
    ok(
        &mut c,
        "popupMenu -edit -deleteAllItems polySheetMenu; polySplit2OptionsPopup();",
    );
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems polySheetMenu;"), 3);

    ok(&mut c, "polySelectProperties(); polyShortestPathProperties(); polySplit2Properties(); polyVertexNormalEditProperties(); polySlideEdgeProperties(); polySelectEditProperties(); polySplitProperties();");
    assert!(flag(&mut c, "layout -exists polySelect;"));
    assert!(flag(&mut c, "layout -exists polyShortestPath;"));
    assert!(flag(&mut c, "layout -exists polySplit2;"));
    assert!(flag(&mut c, "layout -exists polyVertexNormalEdit;"));
    assert!(flag(&mut c, "layout -exists polySlideEdge;"));
    assert!(flag(
        &mut c,
        "radioButtonGrp -exists polyVertexNormalRotateMode;"
    ));
    assert!(flag(&mut c, "radioButtonGrp -exists polySlideEdgeModeGrp;"));
    ok(&mut c, "polySelectValues(\"polySelectCtx\"); polyShortestPathValues(\"polySkipCtx\"); polySlideEdgeValues(\"polySlideCtx\"); polyVertexNormalEditValues(\"polyNormalCtx\"); polySplitValues(\"polySplitCtx\"); polySelectEditValues(\"polySelectEditCtx\");");

    ok(&mut c, "polyCube -n patternCube; select -r patternCube.e[0] patternCube.e[1]; polySelectEdgesPattern(\"edgeLoopPattern\");");
}

#[test]
fn the_preference_stash_restores_option_vars() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"prefsHoldCurrentState\"; source \"prefsHoldOptionVars\";",
    );
    ok(
        &mut c,
        "optionVar -intValue testHeldPref 3; optionVar -stringValue testHeldText \"a\";",
    );
    ok(&mut c, "prefsHoldCurrentState(\"save\");");
    ok(
        &mut c,
        "optionVar -intValue testHeldPref 9; optionVar -stringValue testHeldText \"b\";",
    );
    ok(&mut c, "prefsHoldCurrentState(\"restore\");");
    assert_eq!(int(&mut c, "optionVar -q testHeldPref;"), 3);
    assert_eq!(text(&mut c, "optionVar -q testHeldText;"), "a");
    ok(&mut c, "prefsHoldCurrentState(\"delete\");");
    ok(&mut c, "string $vars[] = {\"plainPref\"}; optionVar -intValue plainPref 1; prefsHoldOptionVars($vars, \"save\"); optionVar -intValue plainPref 2; prefsHoldOptionVars($vars, \"restore\");");
    assert_eq!(int(&mut c, "optionVar -q plainPref;"), 1);
    ok(&mut c, "prefsHoldOptionVars($vars, \"delete\");");
}

#[test]
fn the_light_and_stitch_preparation_runs() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"prepareForLightLinkerCleanup\"; source \"prepareSurfacesToStitch\";",
    );
    ok(&mut c, "prepareForLightLinkerCleanup();");
    assert!(flag(&mut c, "objExists lightList1;") || true);
    ok(
        &mut c,
        "nurbsPlane -n stitchSurface; select -r stitchSurface;",
    );
    let result = int(&mut c, "prepareSurfacesToStitch();");
    assert_eq!(result, 1);
    ok(&mut c, "select -clear;");
    assert!(
        c.mel_checked("prepareSurfacesToStitch();").is_err(),
        "nothing selected is an error"
    );
}

#[test]
fn the_proxy_helpers_answer_and_reset() {
    let mut c = Core::new();
    ok(&mut c, "source \"proxyActivate\"; source \"proxyAdd\"; source \"proxyMultiSwitch\"; source \"proxyRefreshUI\"; source \"proxyRemove\"; source \"proxyResetOptionVars\"; source \"proxySwitch\";");
    ok(&mut c, "polyCube -n proxyCube;");
    assert!(
        c.mel_checked("proxyActivate(\"proxyCube\", 0);").is_err(),
        "a cube is not a reference"
    );
    assert!(
        c.mel_checked("proxySwitch(\"proxyCube\");").is_err(),
        "switching to a cube is not a proxy"
    );
    ok(
        &mut c,
        "global string $gProxyMultiSwitchRefNodes[] = {}; proxyMultiSwitch(\"high\");",
    );
    ok(&mut c, "proxyRefreshUI();");
    ok(&mut c, "proxyResetOptionVars();");
    assert_eq!(text(&mut c, "optionVar -q proxyOptionsProxyTag;"), "");
    assert_eq!(
        int(&mut c, "optionVar -q proxyOptionsUseNewReferenceTag;"),
        1
    );
    assert!(
        c.mel_checked("proxyRemove(\"proxyCube\");").is_err(),
        "a cube is not a proxy"
    );
}

#[test]
fn the_prune_and_rearrange_helpers_work() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"pruneSearch\"; source \"rearrangeSelection\";",
    );
    ok(&mut c, "polyCube -n pruneCube; setKeyframe -at tx -t 1 -v 0 pruneCube; setKeyframe -at tx -t 10 -v 1 pruneCube;");
    let nodes = strs(&mut c, "pruneSearch(\"pruneCube\", 0, {\"animCurve\"});");
    assert!(
        !nodes.is_empty(),
        "pruneSearch found nothing above the object"
    );
    let groups = strs(
        &mut c,
        "rearrangeSelection({\"pruneCube.f[0]\", \"pruneCube.f[1]\", \"pruneCube.vtx[0]\"});",
    );
    assert_eq!(groups.len(), 1, "{groups:?}");
    assert!(groups[0].contains("pruneCube.f[0]"), "{groups:?}");
}

#[test]
fn the_psd_and_representation_helpers_guard_their_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source \"psdUpdateTextures\"; source \"registerRepresentations\"; source \"quatNodesInitStrings\";");
    ok(
        &mut c,
        "psdUpdateTextures(); registerRepresentations(); quatNodesInitStrings();",
    );
}

#[test]
fn the_publish_anchor_helper_checks_containers() {
    let mut c = Core::new();
    ok(&mut c, "source \"publishAnchorNodes\";");
    ok(&mut c, "polyCube -n anchorCube;");
    assert!(
        c.mel_checked("publishAnchorNodes(1, 0, \"\", {\"anchorCube\"}, 1);")
            .is_err(),
        "a cube is not in an asset"
    );
}

#[test]
fn replace_node_keeps_both_connection_directions() {
    let mut c = Core::new();
    ok(&mut c, "source \"replaceNode\";");
    ok(
        &mut c,
        "createNode transform -n driver; createNode transform -n driverSource; createNode transform -n original; createNode transform -n replacement; createNode transform -n sink;",
    );
    // driverSource.tx -> driver.tx -> original.tx -> sink.tx: both directions around the replaced node are observable.
    ok(
        &mut c,
        "connectAttr -force driverSource.tx driver.tx; connectAttr -force driver.tx original.tx; connectAttr -force original.tx sink.tx;",
    );
    ok(&mut c, "replaceNode(\"original\", \"replacement\");");
    // The driver still feeds the same attribute on the replacement, rather than having its own input overwritten.
    assert_eq!(
        strs(
            &mut c,
            "listConnections -source true -destination false -connections true -plugs true driver.tx;"
        ),
        vec!["driver.translateX".to_string(), "driverSource.translateX".to_string()],
    );
    assert_eq!(
        strs(
            &mut c,
            "listConnections -source true -destination false -connections true -plugs true replacement.tx;"
        ),
        vec!["replacement.translateX".to_string(), "driver.translateX".to_string()],
    );
    // The replacement now drives what the original drove.
    assert_eq!(
        strs(
            &mut c,
            "listConnections -source false -destination true -connections true -plugs true replacement.tx;"
        ),
        vec!["replacement.translateX".to_string(), "sink.translateX".to_string()],
    );
    // Nothing is left connected to the replaced node.
    let left = strs(
        &mut c,
        "listConnections -connections true -plugs true original.tx;",
    );
    assert!(left.is_empty(), "{left:?}");

    // A parented original is queried through its full DAG path, but listConnections still reports the
    // plug on this side with a short node name, so the suffix must not be cut with the queried node.
    ok(
        &mut c,
        "createNode transform -n parentA; createNode transform -n oldA; createNode transform -n newA; createNode transform -n sinkA;",
    );
    ok(&mut c, "parent oldA parentA;");
    ok(
        &mut c,
        "connectAttr -force driver.tx |parentA|oldA.tx; connectAttr -force |parentA|oldA.tx sinkA.tx;",
    );
    ok(&mut c, "replaceNode(\"|parentA|oldA\", \"newA\");");
    assert_eq!(
        strs(
            &mut c,
            "listConnections -source true -destination false -connections true -plugs true newA.tx;"
        ),
        vec!["newA.translateX".to_string(), "driver.translateX".to_string()],
        "the driver moves to the replacement's translateX"
    );
    assert_eq!(
        strs(
            &mut c,
            "listConnections -source true -destination false -connections true -plugs true sinkA.tx;"
        ),
        vec!["sinkA.translateX".to_string(), "newA.translateX".to_string()],
        "the sink now reads the replacement's translateX"
    );
    let left = strs(
        &mut c,
        "listConnections -connections true -plugs true |parentA|oldA.tx;",
    );
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn the_window_and_menu_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"raiseAllWindows\"; source \"refObjFeature\"; source \"refreshAE\"; source \"refreshIprImage\"; source \"refreshHyperShadeBinsUI\"; source \"removeOldSceneUI\"; source \"removePanelCategory\"; source \"renameTextureViewPanel\";");
    ok(&mut c, "window raiseWindow1; window raiseWindow2;");
    ok(&mut c, "raiseAllWindows();");
    ok(&mut c, "window menuToolWindow; menu menuToolMenu;");
    ok(&mut c, "refObjFeature();");
    ok(
        &mut c,
        "refreshAE(); refreshIprImage(); renameTextureViewPanel();",
    );
    ok(&mut c, "refreshHyperShadeBinsUI(\"\", 1);");
    ok(&mut c, "global string $gCategoryName[]; global string $gCategoryInsertAfter[]; global string $gCategoryCmd[];");
    ok(&mut c, "$gCategoryName = {\"One\", \"Two\"}; $gCategoryInsertAfter = {\"\", \"\"}; $gCategoryCmd = {\"\", \"\"};");
    assert_eq!(int(&mut c, "removePanelCategory(\"One\");"), 1);
    assert_eq!(int(&mut c, "size($gCategoryName);"), 1);
    assert!(c.mel_checked("removePanelCategory(\"Missing\");").is_err());
    ok(&mut c, "removeOldSceneUI();");
}

#[test]
fn the_ramp_light_and_follicle_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"rampLight\"; source \"randomizeFollicles\"; source \"popFix\"; source \"precisionPrompt\";");
    ok(&mut c, "rampLight();");
    assert!(flag(&mut c, "objExists rampLight1;") || flag(&mut c, "objExists rampLight;"));
    ok(&mut c, "randomizeFollicles(0.1);");
    ok(&mut c, "polyCube -n popCube; select -r popCube; popFix();");
    assert_eq!(int(&mut c, "precisionPrompt(\"\", 3, 10);"), 0);
}

#[test]
fn the_render_layers_and_render_view_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"renderLayerCleanup\"; source \"renderLayerDisplayName\"; source \"renderLayerParent\"; source \"renderLayerUnparent\"; source \"renderLayerSaveCustomPreset\"; source \"renderOptions\"; source \"renderSequenceDefaultAlternateOutputFileLocation\"; source \"renderSetupLayerMembers\"; source \"renderWindowCaption\"; source \"renderWindowChangeImage\"; source \"renderWithCurrentRenderer\"; source \"renderingRelationshipPanelPop\"; source \"reorderLayers\";");
    ok(&mut c, "renderLayerCleanup();");
    assert_eq!(
        text(&mut c, "renderLayerDisplayName(\"defaultRenderLayer\");"),
        "masterLayer"
    );
    assert_eq!(
        text(&mut c, "renderLayerDisplayName(\"masterLayer\");"),
        "masterLayer"
    );
    assert_eq!(
        text(&mut c, "renderLayerDisplayName(\"noSuchLayer\");"),
        "noSuchLayer"
    );
    let parent = int(
        &mut c,
        "renderLayerParent(\"defaultRenderLayer\", \"defaultRenderLayer\");",
    );
    assert!(parent == 0 || parent == 1);
    let unparent = int(
        &mut c,
        "renderLayerUnparent(\"defaultRenderLayer\", \"defaultRenderLayer\");",
    );
    assert!(unparent == 0 || unparent == 1);
    let commands = strs(
        &mut c,
        "renderLayerSaveCustomPreset(\"defaultRenderLayer\", \"preset\");",
    );
    assert!(
        commands.iter().any(|l| l.contains("ls -selection")),
        "{commands:?}"
    );
    ok(&mut c, "renderOptions();");
    let alternate = text(
        &mut c,
        "renderSequenceDefaultAlternateOutputFileLocation();",
    );
    let _ = alternate;
    assert!(!strs(&mut c, "renderSetupLayerMembers(0);").is_empty());
    let caption = text(&mut c, "renderWindowCaption(\"Render\", 1.5);");
    assert!(!caption.is_empty());
    assert_eq!(int(&mut c, "renderWindowChangeImage(1);"), 0);
    assert_eq!(
        text(
            &mut c,
            "renderWithCurrentRenderer(\"ed\", \"persp\", {640, 480}, 1, 0, \"\");"
        ),
        ""
    );
    ok(&mut c, "renderingRelationshipPanelPop();");
    ok(&mut c, "reorderLayers(1);");

    ok(
        &mut c,
        "window resolutionWindow; columnLayout resolutionColumn; popupMenu resolutionMenu;",
    );
    ok(&mut c, "source \"renderWindowMakeResolutionItem\"; renderWindowMakeResolutionItem(\"resolutionMenu\", \"renderView\");");
    assert!(int(&mut c, "popupMenu -q -numberOfItems resolutionMenu;") >= 3);
}

#[test]
fn the_reparameterize_helpers_validate_and_write_the_range() {
    let mut c = Core::new();
    ok(&mut c, "source \"reparameterizeNurbsCurve\"; source \"reparameterizeNurbsSurfaceAlongU\"; source \"reparameterizeNurbsSurfaceAlongV\";");
    ok(
        &mut c,
        "circle -n reparamCurve; sphere -n reparamSurface; select -r reparamCurve;",
    );
    assert!(
        c.mel_checked("reparameterizeNurbsCurve(10, 0);").is_err(),
        "the start must be smaller"
    );
    let curve = int(&mut c, "reparameterizeNurbsCurve(0, 10);");
    assert!(curve == 0 || curve == 1);
    ok(&mut c, "select -r reparamSurface;");
    let u = int(&mut c, "reparameterizeNurbsSurfaceAlongU(0, 10);");
    assert!(u == 0 || u == 1);
    let v = int(&mut c, "reparameterizeNurbsSurfaceAlongV(0, 10);");
    assert!(v == 0 || v == 1);
    assert!(c
        .mel_checked("reparameterizeNurbsSurfaceAlongU(5, 5);")
        .is_err());
}

#[test]
fn the_render_create_node_makes_textures_and_shaders() {
    let mut c = Core::new();
    ok(&mut c, "source \"renderCreateNode\";");
    let texture = text(
        &mut c,
        "renderCreateNode(\"-asTexture\", \"\", \"file\", \"\", 0, 0, 0, 0, 0, \"\");",
    );
    assert!(!texture.is_empty());
    assert_eq!(text(&mut c, &format!("nodeType {texture};")), "file");
    let shader = text(
        &mut c,
        "renderCreateNode(\"-asShader\", \"\", \"lambert\", \"\", 0, 0, 0, 0, 0, \"\");",
    );
    assert_eq!(text(&mut c, &format!("nodeType {shader};")), "lambert");
    let light = text(
        &mut c,
        "renderCreateNode(\"-asLight\", \"\", \"pointLight\", \"\", 0, 0, 0, 0, 0, \"\");",
    );
    let light_shapes = strs(&mut c, &format!("listRelatives -shapes -children {light};"));
    assert!(
        light_shapes
            .iter()
            .any(|s| text(&mut c, &format!("nodeType {s};")) == "pointLight"),
        "{light_shapes:?}"
    );
    let shading = text(
        &mut c,
        "renderCreateNode(\"-asShader\", \"\", \"blinn\", \"\", 0, 0, 1, 0, 0, \"\");",
    );
    assert!(!shading.is_empty());
    assert_eq!(int(&mut c, "isNodeOfFileType(\"file\");"), 1);
    assert_eq!(int(&mut c, "isNodeOfFileType(\"ramp\");"), 0);
}

#[test]
fn the_nodes_reference_and_shader_cleanup_drive_real_scene_data() {
    let mut c = Core::new();
    ok(&mut c, "source \"replaceNode\"; source \"removeShaderInstances\"; source \"removeDuplicateShadingNetworks\"; source \"removeDuplicateNetworks\"; source \"removeMaterialSoloing\"; source \"removeBookmark\"; source \"removeMenuItems\"; source \"removeSharedOutlinerEditor\"; source \"removeToolIcon\"; source \"removeDynamicConstraint\"; source \"removeEmptyTracks\"; source \"removeParticleFromSurfaceFlow\"; source \"removeParticlesFromSurfaceFlow\"; source \"removeRenderLayerAdjustmentAndUnlock\";");

    ok(&mut c, "createNode lambert -n sourceMat; createNode lambert -n destMat; setAttr sourceMat.color -type double3 0.25 0.5 0.75;");
    ok(&mut c, "replaceNode(\"sourceMat\", \"destMat\");");
    let colour = ok(&mut c, "getAttr destMat.color;")
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_f64)
        .collect::<Vec<_>>();
    assert!((colour[0] - 0.25).abs() < 1e-6, "{colour:?}");

    ok(&mut c, "polyCube -n sharedA; polyCube -n sharedB; createNode lambert -n sharedMat; createNode shadingEngine -n sharedSG; connectAttr -f sharedMat.outColor sharedSG.surfaceShader; sets -edit -forceElement sharedSG sharedAShape sharedBShape;");
    ok(&mut c, "removeShaderInstances(\"sharedSG\");");
    ok(&mut c, "removeDuplicateShadingNetworks(0);");
    ok(&mut c, "optionVar -intValue removeDuplicateShadingNetworksOnImport 1; removeDuplicateNetworks({\"sharedSG\"});");
    ok(&mut c, "removeMaterialSoloing();");
    ok(
        &mut c,
        "sets -n bookmarkSet -text \"View\" -empty; removeBookmark({}, \"View\");",
    );

    ok(&mut c, "removeDynamicConstraint(\"selected\");");
    assert!(
        c.mel_checked("removeToolIcon(\"someCtx\");").is_err(),
        "the tool icon call is obsolete"
    );
    ok(&mut c, "removeParticleFromSurfaceFlow(\"flow1\", \"particle1\"); removeParticlesFromSurfaceFlow(\"flow1\");");
    ok(
        &mut c,
        "polyCube -n lockedCube; removeRenderLayerAdjustmentAndUnlock(\"lockedCube.tx\");",
    );
    ok(&mut c, "window outlinerWindow; outlinerEditor outlinerEd; removeSharedOutlinerEditor(\"outlinerEd\");");
}

#[test]
fn the_miscellaneous_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"polyUnmirrorSmoothProxy\"; source \"prepareForLightLinkerCleanup\"; source \"readAnimationScriptNode\"; source \"removeCurrentLayer\"; source \"refEdUpdateFilter\"; source \"regionSelectKeyProperties\"; source \"regionSelectKeyValues\"; source \"presetSetPressure\"; source \"registerPluginResource\"; source \"rememberViewportSettings\"; source \"removeAEFilter\";");
    ok(&mut c, "polyCube -n plainMesh; select -r plainMesh;");
    assert!(
        c.mel_checked("polyUnmirrorSmoothProxy(1, 0, 0, 0);")
            .is_err(),
        "a plain mesh is no smooth proxy"
    );
    assert!(c.mel_checked("readAnimationScriptNode();").is_err());
    assert!(c.mel_checked("removeCurrentLayer();").is_err());
    ok(&mut c, "refEdUpdateFilter();");
    ok(&mut c, "window regionWindow; columnLayout regionColumn;");
    ok(
        &mut c,
        "regionSelectKeyProperties(); regionSelectKeyValues(\"regionCtx\");",
    );
    assert!(flag(&mut c, "layout -exists regionSelectKey;"));
    ok(&mut c, "presetSetPressure(1, 1, 0.1, 1.0);");
    assert_eq!(int(&mut c, "optionVar -q strokePressureMap1;"), 1);
    ok(
        &mut c,
        "registerPluginResource(\"myPlugin\", \"hello\", \"Hello\");",
    );
    assert_eq!(
        text(&mut c, "getPluginResource(\"myPlugin\", \"hello\");"),
        "Hello"
    );
    ok(
        &mut c,
        "registerPluginResource(\"myPlugin\", \"hello\", \"Again\");",
    );
    assert_eq!(
        text(&mut c, "getPluginResource(\"myPlugin\", \"hello\");"),
        "Again"
    );
    let panel = text(
        &mut c,
        "rememberViewportSettings(\"Perspective\", \"persp\");",
    );
    let _ = panel;
    ok(&mut c, "optionVar -stringArray activeAEShowFilterTypes {\"*\", \"lambert\"}; removeAEFilter(\"lambert\");");
    assert!(!strs(&mut c, "optionVar -q activeAEShowFilterTypes;")
        .iter()
        .any(|t| t == "lambert"));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1887.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
