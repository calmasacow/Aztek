//! Batch 1893: the switch template, Visor folders, 3D paint, XGen select, Viewport 2.0, dynamics values, falloff,
//! geometry paint, channels/layers, filters, shelf, colour, LOD, unfold, preferences and duplicate networks.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1893.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 120, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn switch_template_and_visor_folders() {
    let mut c = Core::new();
    ok(&mut c, "source AEswitchControlTemplate; source addVisorFolders;");
    ok(&mut c, "createNode transform -n swNode; AEswitchControlTemplate(\"swNode\", \"input\", \"inShape\", \"inSwitch\");");
    assert_eq!(text(&mut c, "switchPlug(\"swNode\", \"input\", \"0\", \"shape\");"), "swNode.input[0].shape");
    ok(&mut c, "global string $t[]; string $r[], $tr[]; addLast($t, \"a\"); downStreamNetwork(\"swNode\", $r, $tr); AEswitchRemoveCB(\"swNode.tx\", \"swNode.ty\"); AEswitchMapButtonCB(\"swNode\");");
    ok(&mut c, "addVisorFolders(\"visor1\"); getCharactersLoadedInTrax(); getLibraryPoses(); getLibraryClips(); getAllCharacterClips(); getAllCharacterPoses(); getCharacterClips(); getCharacterPoses();");
    assert_eq!(ok(&mut c, "optionVar -query visorFolderRoot;").as_str(), Some("visor1"));
}

#[test]
fn art3d_paint_and_xgen_select() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintProperties;");
    assert_eq!(text(&mut c, "alphaBlend_melToUI(\"Multiply\");"), "Multiply");
    assert_eq!(text(&mut c, "alphaBlend_uiToMel(\"Screen\");"), "Screen");
    assert_eq!(text(&mut c, "attributeToPaint_uiToMel(\"Color\");"), "color");
    assert_eq!(text(&mut c, "attributeToPaint_melToUI(\"color\");"), "Color");
    assert_eq!(text(&mut c, "artisanPressureValue_uiToMel(\"Radius\");"), "Radius");
    assert_eq!(text(&mut c, "artisanPressure_melToUI(\"Both\");"), "Both");
    ok(&mut c, "art3dPressureMappings(); art3dPaintProperties();");

    ok(&mut c, "source contextXGenSelectToolMM; xgmToggleSelectDeselect(); xgmToggleSelectSelectionHighlight(); xgmToggleSelectPreselectionHighlight(); xgmToggleSelectShowFrozen(); xgmSwitchSelectSelectionType \"smooth\"; xgmSelectShowSelectedOnly(); xgmToggleSelectFilterBackfaces();");
    assert_eq!(text(&mut c, "optionVar -query xgmSelectSelectionType;"), "smooth");
}

#[test]
fn viewport_dynamics_falloff() {
    let mut c = Core::new();
    ok(&mut c, "source createViewport20OptionsUI;");
    ok(&mut c, "createViewport20OptionsUI();");
    assert_eq!(ok(&mut c, "window -exists Viewport20OptionsWindow;").as_bool(), Some(true));
    ok(&mut c, "buildHardwareRenderingGlobalsPresetsMenu(); buildViewport20HelpMenu(); collapseHwFogTab(); loadHardwareRenderingGlobalsPresets(\"Default\"); setPreferredHardwareRenderingGlobalsPreset(\"Default\"); removePreferredHardwareRenderingGlobalsPresets(); hardwareRenderingGlobalsRevertToDefault();");

    ok(&mut c, "source dynParticleValues;");
    ok(&mut c, "window dynWin; columnLayout dynCol; dynParticleValues(\"dynParticleCtx1\");");
    ok(&mut c, "dynDimSketch(1); dynEnableGridPositions(1); dynDimGrid(\"dynParticleCtx1\", 1); dynSketchCB(\"dynParticleCtx1\", 1); dynGridCB(\"dynParticleCtx1\", 1);");
    ok(&mut c, "floatSliderGrp -edit -value 1 pGridLLX; floatSliderGrp -edit -value 2 pGridURX; dynParticleGridMinCB(\"dyn\", \"pGridLLX\", \"pGridURX\", \"Min\", \"Max\"); dynParticleGridMaxCB(\"dyn\", \"pGridLLX\", \"pGridURX\", \"Min\", \"Max\");");

    ok(&mut c, "source falloffUtility; initCurvePreset();");
    ok(&mut c, "makeLargeCurveWidget(\"art3dPaintCtx\", \"art3dPaintCtx1\", \"fLargeCurveWidget\");");
    ok(&mut c, "resetCurve(\"art3dPaintCtx\", \"art3dPaintCtx1\"); snapToGridChanged(1, \"fLargeCurveWidget\"); curveChanged(\"art3dPaintCtx\", \"art3dPaintCtx1\", \"0,1,0.5,1,0.5,0,1,0\");");
    assert!(ok(&mut c, "findCustomInsertSlot(\"art3dPaintCtx\");").as_i64().is_some());
    ok(&mut c, "customCurveOnClick(\"art3dPaintCtx\", \"art3dPaintCtx1\", \"0,1,0.5,1,0.5,0,1,0\", 0); updateCustomOptionVar(1, \"0,1,0.5,1,0.5,0,1,0\");");
}

#[test]
fn geometry_paint_and_channels_layers() {
    let mut c = Core::new();
    ok(&mut c, "source geometryPaint; polyPlane -n gpPlane; select -r gpPlane; artUserPaintCtx artUserPaintCtx1;");
    assert_eq!(ok(&mut c, "checkForValidGeometry();").as_i64(), Some(1));
    ok(&mut c, "geometryPaint(\"artUserPaintCtx1\");");
    assert!(text(&mut c, "initGeometryPaint(\"gpPlaneShape\");").starts_with("-id "));

    ok(&mut c, "source initChannelsLayers; window clWin; formLayout clForm; createChannelsLayers(\"clForm\");");
    ok(&mut c, "setChannelsLayersVisible(1); raiseChannelsLayers(); isChannelsLayersRaised(); showChannelsLayers(1); updateChannelsLayers(); channelsLayersPaneSizeChanged(\"clForm\"); channelsLayersPrefChange(1);");
    assert_eq!(ok(&mut c, "optionVar -query channelsLayersSeparate;").as_i64(), Some(1));
}

#[test]
fn filters_shelf_and_apply_color() {
    let mut c = Core::new();
    ok(&mut c, "source initDefaultFilters; initDefaultFilters();");
    assert_eq!(ok(&mut c, "optionVar -query defaultFiltersCreated;").as_i64(), Some(1));
    ok(&mut c, "polyCube -n filterCube; clusterSetsFilterScript(\"filterCube\"); jointClusterSetsFilterScript(\"filterCube\"); skinClusterSetsFilterScript(\"filterCube\"); latticeSetsFilterScript(\"filterCube\"); nonLinearSetsFilterScript(\"filterCube\"); otherDeformerSetsFilterScript(\"filterCube\"); deformerSetsFilterScript(\"filterCube\");");

    ok(&mut c, "source initShelf;");
    assert!(ok(&mut c, "getShelfInitialWidth();").as_i64().unwrap() > 0);
    ok(&mut c, "getShelfInitialHeight(); updateShelfInitialSize(\"\"); updateShelfInitialWidth(\"\"); updateShelfInitialHeight(\"\"); shelfInitCallback(\"\"); shelfVisibilityStateChange(1); createDefaultShelves();");
    assert_eq!(ok(&mut c, "optionVar -query shelvesCreated;").as_i64(), Some(1));

    ok(&mut c, "source performApplyColor; polyCube -n colorCube; select -r colorCube;");
    ok(&mut c, "performApplyColor(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Apply Color Options");
    ok(&mut c, "performApplyColorCallback(\"\", 0); toggleColorWidgets(); updatePolyColorSwatch(1); polyApplyColorMatchAlphaValues(1); grabAColor(); grabSelectedColor();");
    assert!(text(&mut c, "performApplyColor(2);").starts_with("polyColorPerVertex -r"));
}

#[test]
fn lod_unfold_preferences_and_duplicates() {
    let mut c = Core::new();
    ok(&mut c, "source performLODGenerateMeshes;");
    ok(&mut c, "performLODGenerateMeshes(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Generate LOD Meshes Options");
    ok(&mut c, "buildLODGenerateMeshesSettingsSection(); buildLODGenerateMeshesReductionSection(\"lodOptions\"); updateLODGenerateLevel(1, 1, \"lodOptions\"); updateLODGenerateMeshesNumLevels(1, \"lodOptions\"); performLODGenerateMeshesSetup(\"\", 0); performLODGenerateMeshesCallback(\"\", 0);");
    assert!(text(&mut c, "performLODGenerateMeshes(2);").contains("doPerformPolyReduceArgList"));

    ok(&mut c, "source performUnfold;");
    ok(&mut c, "performUnfold(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Unfold Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 unfoldAlgorithmRadio; unfoldAgorithmChange(); unfoldCallback(\"\", 0); unfoldOverallChg(\"\"); updateSolverWeightValue(\"\"); updateUnfoldMethod(\"\"); Unfold3DFixNonManifoldBeforeUnfoldDialog();");
    assert!(text(&mut c, "performUnfold(2);").starts_with("u3dUnfold"));

    // The Preferences procedures are the merged implementation: the native window's category request, the save
    // check, and the tab bookkeeping scripts call. The window itself is covered by preferences_wnd.rs.
    ok(&mut c, "source preferencesWnd; preferencesWnd(\"display\");");
    assert_eq!(ok(&mut c, "optionVar -query preferencesRequestedCategory;").as_str(), Some("display"));
    assert_eq!(ok(&mut c, "canSavePrefsChanges();").as_i64(), Some(1));
    ok(&mut c, "savePrefsChanges(); cancelPrefsChanges(); revertToSavedPrefs(); revertToFactoryPrefs(); disableTab(2); enableTab(2); switchPrefTabs(0);");
    assert_eq!(ok(&mut c, "global int $gDisabledTabs[]; size($gDisabledTabs);").as_i64(), Some(0));

    ok(&mut c, "source removeDuplicateNetworksUtils; polyCube -n filterCube;");
    assert_eq!(ok(&mut c, "isUniqueNode(\"filterCube\");").as_i64(), Some(1));
    ok(&mut c, "rootNetworkNodeTypes(); string $arr[] = {\"a\", \"b\"}; isStringInArray(\"a\", $arr); findAllNodesOfType(\"transform\", $arr);");
    assert_eq!(ok(&mut c, "calculateStringHash(\"abc\");").as_i64(), ok(&mut c, "calculateStringHash(\"abc\");").as_i64());
    ok(&mut c, "calculateNetworkHash(\"filterCube\", $arr); calculateShadingNetworkHash(\"filterCube\"); doRemoveDuplicateShadingNetworks($arr, $arr);");
}
