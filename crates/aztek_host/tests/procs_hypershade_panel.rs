//! The Hypershade panel: its lifecycle, browser and create bar, tabs, menus, filters, viewers and shader ball settings.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn string(c: &mut Core, src: &str) -> String {
    let v = ok(c, src);
    v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())
}

fn setup(c: &mut Core) {
    ok(c, "source hyperShadePanel;");
    ok(c, "window hspWin;");
    ok(c, "menu hspCreate; menu hspEdit; menu hspDisplay; menu hspTabs; menu hspBookmarks; menu hspHelp;");
    ok(c, "menu hspPopup; menu hspDiskPopup; menu hspNodeMenu; menu hspGeneric;");
    ok(c, "textField hspFilterField; button -label \"Filter\" hspFilterButton;");
    ok(c, "textScrollList hspBrowserList; textScrollList hspPropertyList; scrollField hspSourceText;");
    ok(c, "createHyperShadePanel(\"hspTest\");");
}

#[test]
fn the_window_and_panel_labels_show_ubershade() {
    let mut c = Core::new();
    ok(&mut c, "source localizedPanelLabel;");
    assert_eq!(string(&mut c, "localizedPanelLabel(\"Hypershade\");"), "UberShade");
    assert_eq!(string(&mut c, "localizedPanelLabel(\"Hyper Shade Panel\");"), "UberShade");
    assert_eq!(string(&mut c, "localizedPanelLabel(\"UberShade\");"), "UberShade");
    assert_eq!(string(&mut c, "localizedPanelLabel(\"Hypershade/Persp\");"), "UberShade/Persp");
    assert_eq!(string(&mut c, "localizedPanelLabel(\"UberShade/Persp\");"), "UberShade/Persp");
    setup(&mut c);
    assert_eq!(string(&mut c, "window -q -title hspTest;"), "UberShade");
}

#[test]
fn panel_lifecycle_forms_tabs_and_state() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "window -exists hspTest;"), json!(true));
    assert_eq!(string(&mut c, "hyperShadePanelName();"), "hspTest");

    ok(&mut c, "hyperShadeStartConstruction(\"hspConstruction\");");
    assert_eq!(ok(&mut c, "hyperShadeIsInConstruction(\"hspConstruction\");"), json!(1));
    ok(&mut c, "hyperShadeEndConstruction(\"hspConstruction\", 0);");
    assert_eq!(ok(&mut c, "hyperShadeIsInConstruction(\"hspConstruction\");"), json!(0));

    ok(&mut c, "addHyperShadePanel(\"hspTest\"); hyperShadePanel(\"hspTest\"); initHyperShadePanel(\"hspTest\");");
    assert!(!string(&mut c, "saveStateHyperShadePanel(\"hspTest\");").is_empty());
    ok(&mut c, "saveHyperShadePaneSizes(\"hspTest\"); setHyperShadePaneSizes(\"hspTest\", \"hspTestWorkAreaForm\"); updateHyperShadePanelState();");

    assert_eq!(string(&mut c, "hyperShadeBinUIForm(\"hspTest\");"), "hspTestBinForm");
    assert_eq!(string(&mut c, "hyperShadeCreateAndOrganizeFormName();"), "hyperShadeCreateAndOrganizeForm");
    assert_eq!(string(&mut c, "hyperShadeCreateBarForm(\"hspTest\");"), "hspTestCreateBarForm");
    ok(&mut c, "hyperShadePanelRebuildCreateBarUI(\"hspTest\"); hyperShadePanelShapeDisplay();");

    ok(&mut c, "hyperShadePanelRefreshCreateNewTabWindow();");
    ok(&mut c, "hyperShadePanelCreateNewTabFinish(\"hspTest\", 1);");
    assert!(string(&mut c, "optionVar -q hyperShade_hspTest_tabs;").contains("Tab"));
    ok(&mut c, "textFieldGrp -label \"Rename\" hspTestRenameTabField; textFieldGrp -edit -text \"Renamed\" hspTestRenameTabField; hyperShadePanelRenameTabFinish(\"hspTest\");");
    assert!(string(&mut c, "optionVar -q hyperShade_hspTest_tabs;").contains("Renamed"));

    assert_eq!(ok(&mut c, "hyperShadePanelRefreshRootDirectoryBrowseField(\"/tmp\", \"folder\");"), json!(1));
    ok(&mut c, "hyperShadePanelRootDirectoryBrowse();");
    ok(&mut c, "hyperShadePanelDiskTabPopupMenu(\"hspTest\", \"hspTestNodeEditorEd\", \"hspDiskPopup\");");
    ok(&mut c, "hyperShadePanelSceneAndGraphTabPopupMenu(\"hspTest\", \"hspTestNodeEditorEd\", \"hspPopup\");");
    ok(&mut c, "activateCorrespondingTabLayout(\"diskBrowser\");");
    ok(&mut c, "hyperShadePanelSetActiveTabLayout(\"hspTest\", \"hspTestTabs\", 1);");
    assert!(!string(&mut c, "hyperShadePaneSceneTabsCurrentView(\"hspTestTabs\");").is_empty());

    ok(&mut c, "hideHypershadeWindow(\"hspTest\");");
    ok(&mut c, "onCloseHypershadeDockWindow(\"hspTest\");");
    ok(&mut c, "removeHyperShadePanel(\"hspOther\"); deleteHyperShadePanel(\"hspOther2\");");
    ok(&mut c, "closeHypershade();");
}

#[test]
fn menus_create_graph_and_filters_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "buildCreateSubMenu(\"Materials\", \"hyperShadePanelCreate \\\"material\\\"\");");
    ok(&mut c, "hyperShadePanelBuildCreateMenu(\"hspTest\", \"hspCreate\");");
    assert!(ok(&mut c, "menu -q -numberOfItems hspCreate;").as_i64().unwrap() >= 5);
    ok(&mut c, "hyperShadePanelBuildEditMenu(\"hspTest\", \"hspEdit\");");
    assert!(ok(&mut c, "menu -q -numberOfItems hspEdit;").as_i64().unwrap() >= 8);
    ok(&mut c, "hyperShadePanelBuildDisplayOptionsMenu(\"hspTest\", \"hspDisplay\");");
    assert!(ok(&mut c, "menu -q -numberOfItems hspDisplay;").as_i64().unwrap() >= 10);
    ok(&mut c, "hyperShadePanelBuildTabOptionsMenu(\"hspTest\", \"hspTabs\");");
    assert!(ok(&mut c, "menu -q -numberOfItems hspTabs;").as_i64().unwrap() >= 5);
    ok(&mut c, "hyperShadePanelBuildBookmarksMenu(\"hspTest\", \"hspBookmarks\"); hyperShadePanelBuildContextHelpItems(\"hspTest\", \"hspHelp\");");
    ok(&mut c, "hyperShadePanelRefreshMenu(\"hspTest\", \"hspCreate\"); hyperShadePanelRefreshMenu(\"hspTest\", \"hspGeneric\");");
    ok(&mut c, "hyperShadePanelMenuCommand(\"hspTest\", \"optionVar -intValue hspMenuRan 1\");");
    assert_eq!(ok(&mut c, "optionVar -q hspMenuRan;"), json!(1));

    let material = string(&mut c, "hyperShadePanelCreate(\"material\", \"lambert\");");
    assert!(!material.is_empty(), "no material");
    let texture = string(&mut c, "hyperShadePanelCreate(\"texture\", \"checker\");");
    assert!(!texture.is_empty(), "no texture");
    let utility = string(&mut c, "hyperShadePanelCreate(\"utility\", \"multiplyDivide\");");
    assert!(!utility.is_empty(), "no utility");
    ok(&mut c, "hyperShadePanelCreate(\"light\", \"pointLight\"); hyperShadePanelCreate(\"rendering\", \"renderGlobals\");");

    ok(&mut c, &format!("hyperShadePanelGraphNodeNetwork(\"hspTest\", \"hspTestNodeEditorEd\", \"{material}\");"));
    ok(&mut c, "hyperShadePanelGraphCommand(\"hspTest\", \"frameAll\"); hyperShadePanelGraphCommand(\"hspTest\", \"frameSelected\");");
    ok(&mut c, "hyperShadePanelGraphCommand(\"hspTest\", \"selectAll\"); hyperShadePanelGraphCommand(\"hspTest\", \"graphSelection\");");
    ok(&mut c, "hyperShadePanelGraphCommand(\"hspTest\", \"deleteSelected\");");
    ok(&mut c, "hyperShadePanelFrameAll(\"hspTest\"); hyperShadePanelFrameSelected(\"hspTest\");");
    assert_eq!(ok(&mut c, "hyperShadePanelKeyPressCmd(\"hspTestNodeEditorEd\", \"f\");"), json!(1));
    assert_eq!(ok(&mut c, "hyperShadePanelKeyPressCmd(\"hspTestNodeEditorEd\", \"a\");"), json!(1));
    assert_eq!(ok(&mut c, "hyperShadePanelKeyPressCmd(\"hspTestNodeEditorEd\", \"Escape\");"), json!(1));
    assert_eq!(ok(&mut c, "hyperShadePanelKeyPressCmd(\"hspTestNodeEditorEd\", \"x\");"), json!(0));
    ok(&mut c, "hyperShadePanelKeyReleaseCmd(\"hspTestNodeEditorEd\", \"f\");");

    ok(&mut c, "addFilter(\"hspTest\", \"Scene\", \"lambert\");");
    ok(&mut c, "showFilter(\"hspTest\", \"Scene\", \"lambert\");");
    ok(&mut c, "showCurrentFilterBoxAndButton(\"hspTest\", \"Scene\");");
    ok(&mut c, "dimCurrentFilterBoxAndButton();");
    ok(&mut c, "hypershadeNEToggleFilterUI(1); hypershadeNEToggleFilterUI(0);");
    ok(&mut c, "hypershadeBuildNEMenus(\"hspTestNodeEditorEd\"); hypershadeNodeEdTabChanged(\"hspTestNodeEditorEd\");");

    ok(&mut c, &format!("hyperShadePropertyPanelActiveNodeCallback(\"{material}\");"));
    ok(&mut c, "string $picked[] = hyperShadePropertyPanelSelectionCallback();");
    ok(&mut c, "hyperShadeRefreshActiveNode(); hyperShadeSelectionChangedCallback();");
    ok(&mut c, &format!("hyperShadeNodeNameChangedCallback(\"{material}\", \"oldName\");"));
    ok(&mut c, &format!("hyperShadeNodeDeletedCallback(\"{material}\");"));
    ok(&mut c, "hyperShadePanelLoadPluginCallback(\"hspTest\", \"hspPlugin\"); hyperShadePanelUnloadPluginCallback(\"hspTest\", \"hspPlugin\");");
}

#[test]
fn toggles_viewer_sources_and_lookdev() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "hyperShadeToggleGridButtons(1); hyperShadeToggleGridButtons(0);");
    ok(&mut c, "hyperShadeToggleLayoutButtons(1); hyperShadeToggleLayoutButtons(0);");
    ok(&mut c, "hyperShadeToggleLODButtons(1); hyperShadeToggleLODButtons(0);");
    ok(&mut c, "hyperShadeToggleRegraphButtons(1);");
    ok(&mut c, "hyperShadeToggleSceneTabFilter(1);");
    ok(&mut c, "hyperShadeToggleSwatchIcons(1); hyperShadeToggleSwatchIcons(0);");
    ok(&mut c, "hyperShadeToggleSwatchSizeIcons(1); hyperShadeToggleSwatchSizeIcons(0);");
    ok(&mut c, "hyperShadeToggleSwatchSortIcons(1); hyperShadeToggleSwatchSortIcons(0);");
    ok(&mut c, "hyperShadeToggleSwatchPauseButton(1); hyperShadeToggleSwatchPauseButton(0);");
    ok(&mut c, "hyperShadeToggleCM(1, \"\", \"\", \"\"); hyperShadeToggleCM(0, \"\", \"\", \"\");");
    ok(&mut c, "hyperShadeToggleMaterialViewerOptions(1, \"hspTestShaderBallRendererMenu\", \"hspTestShaderBallGeometryMenu\", \"\", \"\", \"hspTestPauseButton\");");
    ok(&mut c, "hyperShadeSetMergeConnectionsCallback(\"\", \"hspTest\"); hyperShadeSetOpaqueContainersCallback(\"\", \"hspTest\"); hyperShadeSetShowRelationshipsCallback(\"\", \"hspTest\");");
    ok(&mut c, "refreshPauseButtonCmd(1); toggleShaderBallPauseButton(); hyperShadePanelPauseButtonCommand(\"hspTest\");");
    ok(&mut c, "refreshHyperShadeAfterIconSizeChange(\"large\");");

    ok(&mut c, "hypershadeUpdateColorManagement(); hypershadeUpdateFragmentSourceName(); hypershadeUpdateFragmentSourceView();");
    let material = string(&mut c, "hyperShadePanelCreate(\"material\", \"phong\");");
    ok(&mut c, &format!("hypershadeUpdateShaderSourceView(\"{material}\");"));
    ok(&mut c, "hypershadeUpdateLookdevSelection({\"a\", \"b\"});");
    ok(&mut c, &format!("string $look[] = getLookdevNodes(\"{material}\"); string $types[] = lookdevNodeTypes({{\"mesh\", \"lambert\", \"pointLight\", \"shader\"}});"));
    assert_eq!(ok(&mut c, "size($types);"), json!(3));

    ok(&mut c, "EditTexture();");
    ok(&mut c, &format!("hyperShadeEditTexture(\"{material}\");"));

    assert_eq!(ok(&mut c, "size(shaderballGetEnvironments());"), json!(3));
    ok(&mut c, "shaderBallEnvironmentMenuUpdate(\"hspEnvironmentMenu\");");
    ok(&mut c, "textScrollList hspEnvList; textField hspEnvImage;");
    ok(&mut c, "shaderballEnvironmentUpdateEditor(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentSelectCB(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentNewCB(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentSetFileCB(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentSaveCB(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentDeleteCB(\"hspEnvList\", \"hspEnvImage\");");
    ok(&mut c, "shaderballEnvironmentShowEditor(\"hspEnvironmentMenu\");");
    ok(&mut c, "shaderballEnvironmentMenuChanged(\"hspEnvironmentMenu\");");
    ok(&mut c, "shaderballEnvironmentSaveCloseCB(\"hspEnvironmentMenu\"); shaderballEnvironmentCancelCB();");

    ok(&mut c, "window hspExtraWin; columnLayout hspExtraCol; optionMenu hspGeometryMenu; optionMenu hspRendererMenu;");
    assert!(!string(&mut c, "shaderballGeometryMenuChanged(\"hspGeometryMenu\");").is_empty());
    ok(&mut c, "shaderballGeometryUpdate(1);");
    assert!(!string(&mut c, "shaderballRendererMenuChanged(\"hspRendererMenu\");").is_empty());
    ok(&mut c, "shaderBallRendererMenuUpdate();");
}

#[test]
fn detached_windows_open() {
    let mut c = Core::new();
    setup(&mut c);
    let calls = [
        "hypershadeOpenBinsWindow(\"hspTest\", 1)",
        "hypershadeOpenBrowserWindow(\"hspTest\", 1)",
        "hypershadeOpenCreateWindow(\"hspTest\", 1)",
        "hypershadeOpenFragmentSourceWindow(\"hspTest\", 1)",
        "hypershadeOpenGraphEditorWindow(\"hspTest\", 1)",
        "hypershadeOpenMaterialViewerWindow(\"hspTest\", 1)",
        "hypershadeOpenModelEditorWindow(\"hspTest\", 1)",
        "hypershadeOpenOutlinerWindow(\"hspTest\", 1)",
        "hypershadeOpenPropertyEditorWindow(\"hspTest\", 1)",
        "hypershadeOpenRenderViewWindow(\"hspTest\", 1)",
        "hypershadeOpenShaderSourceWindow(\"hspTest\", 1)",
        "hypershadeOpenSpreadSheetWindow(\"hspTest\", 1)",
        "hypershadeOpenUVEditorWindow(\"hspTest\", 1)",
    ];
    for call in calls {
        ok(&mut c, &format!("{call};"));
    }
    assert_eq!(ok(&mut c, "optionVar -q hyperShadeOpenedBins;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperShadeOpenedShaderSource;"), json!(1));
    assert_eq!(ok(&mut c, "window -exists hspTestShaderSourceWindow;"), json!(true));
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hyper_shade_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
