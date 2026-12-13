//! The layer editors: display layers, animation layers and their editor menus and state, render layers and
//! contribution maps, the editor windows and the remaining helpers.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "layerEditor.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn display_layers_and_labels_work() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "polyCube -n dlA; polyCube -n dlB; select -r dlA;");
    ok(&mut c, "layerEditorCreateLayer 1;");
    let layer = ok(&mut c, "ls -type displayLayer;").as_array().unwrap()[0]
        .as_str()
        .unwrap()
        .to_string();
    ok(&mut c, &format!("layerEditorAddObjects {layer};"));
    assert_eq!(
        ok(&mut c, &format!("displayLabel 0 {layer};")),
        json!(layer)
    );
    assert_eq!(
        ok(&mut c, &format!("displayLabelRenderLayer 0 {layer};")),
        json!(layer)
    );
    ok(&mut c, &format!("setDisplayLayerVisibility {layer} 0;"));
    assert_eq!(
        ok(&mut c, &format!("getDisplayLayerVisibility {layer};")),
        json!(0)
    );
    ok(&mut c, &format!("setDisplayLayerHideOnPlayback {layer} 1;"));
    assert_eq!(
        ok(&mut c, &format!("getDisplayLayerHideOnPlayback {layer};")),
        json!(1)
    );
    ok(&mut c, &format!("layerEditorLayerButtonSelect 0 {layer};"));
    ok(&mut c, &format!("layerEditorMembership {layer};"));
    ok(&mut c, &format!("layerEditorLayerAttributes {layer};"));
    ok(&mut c, &format!("layerEditorEditLayer {layer};"));
    assert_eq!(
        ok(&mut c, "window -exists layerEditorQuickEditWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window layerEditorQuickEditWindow;");
}

#[test]
fn animation_layer_actions_work() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "polyCube -n alA; select -r alA;");
    let layer = ok(&mut c, "layerEditorCreateAnimLayer 1 0;")
        .as_str()
        .unwrap()
        .to_string();
    assert!(!layer.is_empty());
    ok(
        &mut c,
        &format!("layerEditorWeightAnimLayer {{\"{layer}\"}} 0.5;"),
    );
    ok(
        &mut c,
        &format!("layerEditorKeyWeightAnimLayer {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorZeroKeyAnimLayer {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorCopyAnimLayer {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorCopyAnimLayerNoAnim {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorMergeAnimLayer {{\"{layer}\"}} 0;"),
    );
    ok(&mut c, "layerEditorSelectUnused();");
    ok(&mut c, &format!("getAffectedLayers {{\"alA\"}};"));
    ok(
        &mut c,
        &format!("isAffectedLayer \"{layer}\" {{\"alA\"}} 1;"),
    );
    ok(&mut c, &format!("deselectAnimLayers \"\" {{\"{layer}\"}};"));
    ok(
        &mut c,
        "setSelectedForAllLayers 1; setPreferredForAllLayers 1;",
    );
    ok(
        &mut c,
        &format!("setSelectedLayerRecursive \"{layer}\" 1 0;"),
    );
    ok(
        &mut c,
        &format!("layerEditorSelectObjectAnimLayer {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorRemoveObjectsAnimLayer {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorExtractObjectsAnimLayer {{\"alA\"}} {{\"{layer}\"}};"),
    );
    ok(
        &mut c,
        &format!("layerEditorExtractObjectsSingleAnimLayer {{\"alA\"}} \"{layer}\";"),
    );
    ok(
        &mut c,
        &format!("animLayerWarnNonEmptyAccChange {{\"{layer}\"}};"),
    );
    ok(&mut c, &format!("animLayersExport {{\"{layer}\"}} 0;"));
    ok(
        &mut c,
        "animLayersSaveExportClbc \"/tmp/layerExport.ma\" \"mayaAscii\";",
    );
    ok(
        &mut c,
        &format!("layerEditorDeleteAnimLayer {{\"{layer}\"}};"),
    );
}

#[test]
fn render_layers_and_contribution_maps_work() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "layerEditorCreateRenderLayer 0;");
    ok(&mut c, "buildRenderLayerArray();");
    ok(
        &mut c,
        "renderLayerEditorRenderable \"\" \"renderLayer1\" \"1\";",
    );
    ok(
        &mut c,
        "renderLayerEditorSettingsOverride \"\" \"renderLayer1\" \"1\";",
    );
    ok(
        &mut c,
        "renderLayerEditorRecycleChange \"\" \"renderLayer1\" \"1\";",
    );
    ok(
        &mut c,
        "renderLayerEditorCreateContMap \"\" \"renderLayer1\" 0;",
    );
    ok(&mut c, "renderLayerEditorAddObjects \"\" \"renderLayer1\";");
    ok(&mut c, "renderLayerEditorMembership \"\" \"renderLayer1\";");
    ok(&mut c, "renderLayerEditorEmptyLayer \"\" \"renderLayer1\";");
    ok(
        &mut c,
        "renderLayerEditorDeleteContMap \"\" \"contributionMap1\";",
    );
    ok(&mut c, "renderLayerEditorDeleteUnusedContMaps \"\";");
    ok(
        &mut c,
        "renderLayerEditorDeleteLayer \"\" \"renderLayer1\";",
    );
}

#[test]
fn menus_editors_and_helpers_answer() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "polyCube -n a;");
    ok(&mut c, "layerInitialiseParameterDefaults();");
    assert_eq!(ok(&mut c, "blendModeOptions_AttrToUI 1;"), json!("Add"));
    assert_eq!(
        ok(&mut c, "blendModeOptions_UIToAttr \"Subtract\";"),
        json!(2)
    );
    ok(&mut c, "buildLayerContMapIdent(\"layer1\", \"map1\");");
    ok(&mut c, "parseLayerContMapIdent(\"layer1::map1\");");
    ok(&mut c, "isNodeConnectedToContMap(\"a\", \"map1\", \"tx\");");
    ok(
        &mut c,
        "alterNodeContMapConnection(\"a\", \"map1\", \"tx\", 1);",
    );
    ok(
        &mut c,
        "alterContMapConnectionsForParentsOfShape(\"a\", \"map1\", 0);",
    );
    ok(
        &mut c,
        "getSortedPassContributionMapList(\"layer1\"); getUnassociatedContMaps(\"layer1\");",
    );
    ok(&mut c, "hookShaderOverride(\"layer1\", \"shader\", \"\");");

    ok(&mut c, "window leTestWin; columnLayout leTestLayout;");
    ok(
        &mut c,
        "textScrollList leAnimList; textScrollList leRenderList;",
    );
    ok(&mut c, "createAnimLayerEditor(\"\", \"leTest\");");
    ok(&mut c, "createRenderLayerEditor(\"\", \"leTest\");");
    ok(
        &mut c,
        "updateAnimLayerEditor(\"\"); updateEditorRenderLayer(\"\"); updateLayerEditor();",
    );
    ok(
        &mut c,
        "updateLayerEditorColorType(); updateLayerOrderByType(); updateLayersByType();",
    );
    ok(
        &mut c,
        "openFloatingAnimLayerEditor(); renderLayerEditorFloatingWindow();",
    );
    ok(&mut c, "deleteUI -window layerEditorFloatingWindow; deleteUI -window renderLayerEditorFloatingWindow;");
    ok(&mut c, "setParent leTestWin;");
    for menu in [
        "leAnimLayerMenu",
        "leAnimOptionMenu",
        "leAnimShowMenu",
        "leAnimHelpMenu",
        "leDisplayMenu",
        "leDisplayOptionMenu",
        "leRenderMenu",
        "leRenderContributionMenu",
        "leRenderOptionMenu",
        "leEditMenu",
        "leOptionsMenu",
        "lePopupMenu",
        "leModeMenu",
        "leRotMenu",
        "leScaleMenu",
    ] {
        ok(&mut c, &format!("menu {menu};"));
    }
    ok(
        &mut c,
        "layerEditorBuildAnimLayerMenu(\"leAnimLayerMenu\", \"\");",
    );
    ok(
        &mut c,
        "layerEditorBuildAnimOptionMenu(\"leAnimOptionMenu\");",
    );
    ok(&mut c, "layerEditorBuildAnimShowMenu(\"leAnimShowMenu\");");
    ok(&mut c, "layerEditorBuildAnimHelpMenu(\"leAnimHelpMenu\");");
    ok(
        &mut c,
        "layerEditorBuildDisplayLayerMenu(\"leDisplayMenu\");",
    );
    ok(
        &mut c,
        "layerEditorBuildDisplayOptionMenu(\"leDisplayOptionMenu\");",
    );
    ok(
        &mut c,
        "layerEditorBuildRenderLayerMenu(\"leRenderMenu\", \"\");",
    );
    ok(
        &mut c,
        "layerEditorBuildRenderContributionMenu(\"leRenderContributionMenu\", \"\");",
    );
    ok(
        &mut c,
        "layerEditorBuildRenderOptionMenu(\"leRenderOptionMenu\", \"\");",
    );
    ok(
        &mut c,
        "layerEditorShowEditMenu(\"leEditMenu\"); layerEditorShowOptionsMenu(\"leOptionsMenu\");",
    );
    ok(&mut c, "layerModeSubMenu(\"leModeMenu\", \"\"); layerRotationAccSubMenu(\"leRotMenu\", \"\"); layerScaleAccSubMenu(\"leScaleMenu\", \"\");");
    ok(
        &mut c,
        "layerEditorBuildPopupMenu(\"\", \"lePopupMenu\", \"anim\");",
    );
    ok(
        &mut c,
        "layerEditorAnimLayersPopup({\"layer1\"}, \"\", \"lePopupMenu\", 0);",
    );
    ok(
        &mut c,
        "renderLayerEditorBuildPopupMenu(\"\", \"lePopupMenu\", \"layers\");",
    );
    ok(
        &mut c,
        "renderLayerEditorShowContributionMenu(\"\", \"leRenderContributionMenu\");",
    );
    ok(
        &mut c,
        "renderLayerEditorShowLayersMenu(\"\", \"leRenderMenu\");",
    );
    ok(
        &mut c,
        "renderLayerEditorShowOptionsMenu(\"leRenderOptionMenu\");",
    );
    ok(
        &mut c,
        "setLayerToMenuItems(\"lePopupMenu\", \"layer1|layer2\");",
    );
    ok(&mut c, "layerEditorShowPopupMenu(\"lePopupMenu\", \"\");");
    ok(
        &mut c,
        "layerEditorVisibilityStateChange(1, \"leTestLayout\");",
    );
    ok(&mut c, "layerEditorNewScene(); layerEditorOpenScene();");
    ok(&mut c, "layerEditorQuickEditWindowSave({\"layer1\"});");
    ok(
        &mut c,
        "layerEditorRemoveObjectsAnimLayerOptions({\"layer1\"});",
    );
    ok(
        &mut c,
        "resetRenderLayerCopyLayerMode(\"\"); setRenderLayerCopyLayerMode(\"\");",
    );
    ok(
        &mut c,
        "renderLayerEditorCopyLayerOptions(\"\"); renderLayerEditorValidateSelection(\"\", 0);",
    );
    ok(
        &mut c,
        "renderLayerEditorOnSelectionChanged(\"\"); updateAddButtons();",
    );
    ok(&mut c, "packageAnimLayerObjects();");
    ok(&mut c, "deleteUI -window leTestWin;");
}

#[test]
fn the_remaining_editor_actions_answer() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "polyCube -n remA; polyCube -n remB;");
    ok(&mut c, "layerEditorCreateRenderLayer 0;");
    ok(
        &mut c,
        "window remWin; columnLayout remLayout; menu remMenu;",
    );
    ok(&mut c, "getSelectedRenderItems(\"\", \"\", 1);");
    ok(
        &mut c,
        "layerEditorLayerButtonDrop(\"\", \"\", {}, 0, 0, 0);",
    );
    ok(
        &mut c,
        "renderLayerEditorCopyContMap(\"\", \"contributionMap1\", \"renderLayer1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorCopyLayer(\"\", \"renderLayer1\");",
    );
    ok(&mut c, "renderLayerEditorCreateAndAssignPass(\"renderLayer1\", \"contributionMap1\", \"beauty\", \"\");");
    ok(
        &mut c,
        "renderLayerEditorContMapAttributes(\"\", \"contributionMap1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorContMapMembership(\"\", \"contributionMap1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorDeleteUnused(\"\"); renderLayerEditorDeleteUnusedContMaps(\"\");",
    );
    ok(
        &mut c,
        "renderLayerEditorSelectObjects(\"\", \"renderLayer1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorSelectObjectsInContMap(\"\", \"contributionMap1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorItemOnRename(\"renderLayer1\", \"renderLayer1\");",
    );
    ok(
        &mut c,
        "renderLayerEditorOnSelectionChanged(\"\"); renderLayerEditorValidateSelection(\"\", 0);",
    );
    ok(
        &mut c,
        "layerEditorMoveDisplayLayer(1); layerEditorMoveRenderItem(\"\", 1);",
    );
    ok(&mut c, "layerEditorDisplayLayerChange(); layerEditorDisplayLayerManagerChange(); layerEditorDisplayTypeChange();");
    ok(&mut c, "layerEditorRenderLayerManagerChange(\"\");");
    ok(
        &mut c,
        "layerEditorRenderLayerOnDragDrop(\"\", {\"renderLayer1\"}, {}, {}, \"\", {}, \"\", \"\");",
    );
    ok(&mut c, "layerEditorNewScene(); layerEditorOpenScene();");
    ok(
        &mut c,
        "layerEditorQuickEditWindowSave({\"renderLayer1\"});",
    );
    ok(
        &mut c,
        "layerEditorRemoveObjectsAnimLayerOptions({\"renderLayer1\"});",
    );
    ok(
        &mut c,
        "setLayerToMenuItems(\"remMenu\", \"renderLayer1|renderLayer2\");",
    );
    ok(&mut c, "layerEditorShowPopupMenu(\"remMenu\", \"\");");
    ok(&mut c, "layerEditorLayerButtonSelect 0 \"\";");
    ok(&mut c, "layerEditorEditLayer(\"renderLayer1\");");
    ok(&mut c, "deleteUI -window layerEditorQuickEditWindow;");
    ok(&mut c, "deleteUI -window remWin;");
}

#[test]
fn the_export_and_contribution_map_actions_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor;");
    ok(&mut c, "polyCube -n expA; polyCube -n expB; layerEditorCreateRenderLayer 0;");
    ok(&mut c, "select -r expA expB; renderLayerEditorAddObjects \"\" \"renderLayer1\";");
    assert_eq!(
        ok(&mut c, "optionVar -q renderLayerMembers_renderLayer1;"),
        json!("expA|expB")
    );
    ok(&mut c, "select -r expA; renderLayerEditorRemoveObjects \"\" \"renderLayer1\";");
    assert_eq!(
        ok(&mut c, "optionVar -q renderLayerMembers_renderLayer1;"),
        json!("expB")
    );

    ok(&mut c, "renderLayerEditorCreateContMap \"\" \"renderLayer1\" 0;");
    ok(&mut c, "select -r expA; renderLayerEditorAlterObjectsInContMap \"\" \"renderLayer1\" \"contributionMap1\" 1;");
    assert_eq!(
        ok(&mut c, "optionVar -q contMapMembers_contributionMap1;"),
        json!("expA")
    );
    ok(&mut c, "renderLayerEditorAlterObjectsInContMap \"\" \"renderLayer1\" \"contributionMap1\" 0;");
    assert_eq!(
        ok(&mut c, "optionVar -q contMapMembers_contributionMap1;"),
        json!("")
    );
    ok(&mut c, "renderLayerEditorAssocContMap \"\" {\"renderLayer1\"} \"contributionMap1\";");
    assert_eq!(
        ok(&mut c, "optionVar -q contMapLayer_contributionMap1;"),
        json!("renderLayer1")
    );
    ok(&mut c, "renderLayerEditorEmptyContMap \"contributionMap1\";");
    ok(&mut c, "renderLayerEditorDeleteContMap \"\" \"contributionMap1\";");
    assert!(!ok(&mut c, "optionVar -q layerEditorContMaps;")
        .as_str()
        .unwrap()
        .split_whitespace()
        .any(|m| m == "contributionMap1"));

    ok(&mut c, "animLayersExport({\"renderLayer1\"}, 1);");
    assert_eq!(
        ok(&mut c, "optionVar -q layerEditorExportLayers;"),
        json!("renderLayer1")
    );
    assert_eq!(ok(&mut c, "optionVar -q layerEditorExportBranch;"), json!(1));
    ok(&mut c, "animLayersSaveExportClbc \"/tmp/layers.json\" \"json\";");
    assert_eq!(
        ok(&mut c, "optionVar -q layerEditorExportFile;"),
        json!("/tmp/layers.json")
    );
    ok(&mut c, "updateLayerEditorColorType(); updateLayerOrderByType(); updateLayersByType();");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/layer_editor.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn render_layer_attributes_are_recorded() {
    let mut c = Core::new();
    ok(&mut c, "source layerEditor; layerEditorCreateRenderLayer 0;");
    let layer = ok(&mut c, "ls -type renderLayer;").as_array().unwrap()[0].as_str().unwrap().to_string();
    ok(&mut c, &format!("renderLayerEditorLayerAttributes \"{layer}\";"));
    let attrs = ok(&mut c, &format!("optionVar -query renderLayerAttrs_{layer};"))
        .as_str()
        .unwrap()
        .to_string();
    assert!(attrs.contains("renderable"), "{attrs}");
}
