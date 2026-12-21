//! The #1886 single-procedure batch: paint, panes, cache actions, cameras, pose helpers, nucleus display,
//! UV projection/nudge/grid, polygon option menus and the merge/mirror tool pages.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}
fn text(c: &mut Core, s: &str) -> String {
    ok(c, s).as_str().unwrap_or_else(|| panic!("{s} is not a string")).to_string()
}
fn done(c: &mut Core, s: &str) -> i64 {
    ok(c, s).as_i64().unwrap_or(0)
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1886.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("paintAttrOnObjectCleanup", &["paintAttrOnObjectCleanup"]),
    ("paintGrid", &["paintGrid"]),
    ("paintHairTexture", &["paintHairTexture"]),
    ("paintHairTool", &["paintHairTool"]),
    ("paintNClothTexture", &["paintNClothTexture"]),
    ("paintRandom", &["paintRandom"]),
    ("panZoomProperties", &["panZoomProperties"]),
    ("panZoomValues", &["panZoomValues"]),
    ("panePop", &["panePop"]),
    ("panePopAt", &["panePopAt"]),
    ("particleToPoly", &["particleToPoly"]),
    ("performAppendCache", &["performAppendCache"]),
    ("performBestPlaneTexturing", &["performBestPlaneTexturing"]),
    ("performBlendGiven", &["performBlendGiven"]),
    ("performCalcKernelFalloff", &["performCalcKernelFalloff"]),
    ("performCameraAim", &["performCameraAim"]),
    ("performCameraAimUp", &["performCameraAimUp"]),
    ("performCameraOnly", &["performCameraOnly"]),
    ("performClose", &["performClose"]),
    ("performCreateClipGhost", &["performCreateClipGhost"]),
    ("performDeleteHairPB", &["performDeleteHairPB"]),
    ("performDeleteLod", &["performDeleteLod"]),
    ("performDetachSkin", &["detachSkinValuesChangedCallback"]),
    ("performDisplacementToPoly", &["performDisplacementToPoly"]),
    ("performDuplicatePoseShape", &["performDuplicatePoseShape"]),
    ("performDynamicsConnect", &["performDynamicsConnect"]),
    ("performExportSelection", &["performExportSelection"]),
    ("performFileImportAction", &["performFileSilentImportAction"]),
    ("performFileReferenceAction", &["performFileReferenceAction"]),
    ("performInterpolatorAttributes", &["performInterpolatorAttributes"]),
    ("performInterpolatorSelectDrivers", &["performInterpolatorSelectDrivers"]),
    ("performMakeCollideNCloth", &["performMakeCollideNCloth"]),
    ("performNeutralPosesAdd", &["performNeutralPosesAdd"]),
    ("performNucleusDisplayDynamicConstraintNodes", &["performNucleusDisplayDynamicConstraintNodes"]),
    ("performNucleusDisplayMaterialNodes", &["performNucleusDisplayMaterialNodes"]),
    ("performNucleusDisplayNComponentNodes", &["performNucleusDisplayNComponentNodes"]),
    ("performNucleusDisplayOtherNodes", &["performNucleusDisplayOtherNodes"]),
    ("performNucleusDisplayTextureNodes", &["performNucleusDisplayTextureNodes"]),
    ("performNucleusDisplayTransformNodes", &["performNucleusDisplayTransformNodes"]),
    ("performPolyAutoProj", &["polyAutoSpacingPresets"]),
    ("performPolyCollapseComponents", &["performPolyCollapseComponents"]),
    ("performPolyNudgeUVs", &["performPolyNudgeUVs"]),
    ("performPolyReorderVertex", &["performPolyReorderVertex"]),
    ("performPolyShellSeparate", &["performPolyShellSeparate"]),
    ("performPolySoftEdge", &["performPolySoftEdgeMethodToggle"]),
    ("performPoseDelete", &["performPoseDelete"]),
    ("performRemoveDynamicConstraint", &["performRemoveDynamicConstraint"]),
    ("performRemoveNCloth", &["performRemoveNCloth"]),
    ("performReplaceCacheFrames", &["performReplaceCacheFrames"]),
    ("performSetBlendshapeTargetWtKeys", &["performSetBlendshapeTargetWtKeys"]),
    ("performSetDynStartState", &["performSetDynStartState"]),
    ("performSetHierarchyRoot", &["performSetHierarchyRoot"]),
    ("performSetNClothStartState", &["performSetNClothStartState"]),
    ("performSetOffsetObject", &["performSetOffsetObject"]),
    ("performSetupLodDistance", &["performSetupLodDistance"]),
    ("performSetupLodPercentage", &["performSetupLodPercentage"]),
    ("performShowHideClipGhost", &["performShowHideClipGhost"]),
    ("performTransferVertexOrder", &["performTransferVertexOrder"]),
    ("performUpdatePoseShape", &["performUpdatePoseShape"]),
    ("performWrap", &["performWrap"]),
    ("pivotKey", &["pivotKey"]),
    ("pivotKeyCur", &["pivotKeyCur"]),
    ("pluginLanguageResourcePath", &["pluginLanguageResourcePath"]),
    ("pluginResourceUtil", &["pluginResourceUtil"]),
    ("polyAppendOptionsPopup", &["polyAppendOptionsPopup"]),
    ("polyAppendProperties", &["polyAppendProperties"]),
    ("polyBevel3OptionsPopup", &["polyBevel3OptionsPopup"]),
    ("polyBoolOpOptionsPopup", &["polyBoolOpOptionsPopup"]),
    ("polyBridgeEdgeOptionsPopup", &["polyBridgeEdgeOptionsPopup"]),
    ("polyBridgeEdgeProperties", &["polyBridgeEdgeProperties"]),
    ("polyBridgeEdgeValues", &["polyBridgeEdgeValues"]),
    ("polyBridgeFaces", &["polyBridgeFaces"]),
    ("polyColorSelectSharedInstances", &["polyColorSelectSharedInstances"]),
    ("polyColorShareInstances", &["polyColorShareInstances"]),
    ("polyConvertMM", &["polyConvertMM"]),
    ("polyCreaseCallback", &["polyCreaseCallback"]),
    ("polyCreaseOptionsPopup", &["polyCreaseOptionsPopup"]),
    ("polyCreaseProperties", &["polyCreaseProperties"]),
    ("polyCreaseValues", &["polyCreaseValues"]),
    ("polyCreateAppendOptionsPopup", &["polyCreateAppendOptionsPopup"]),
    ("polyCreateFacetOptionsPopup", &["polyCreateFacetOptionsPopup"]),
    ("polyCreateFacetProperties", &["polyCreateFacetProperties"]),
    ("polyCutOptionsPopup", &["polyCutOptionsPopup"]),
    ("polyCutProperties", &["polyCutProperties"]),
    ("polyCutUVProperties", &["polyCutUVProperties"]),
    ("polyCutValues", &["polyCutValues"]),
    ("polyEditFacetProperties", &["polyEditFacetProperties"]),
    ("polyExtrudeEdgeOptionsPopup", &["polyExtrudeEdgeOptionsPopup"]),
    ("polyExtrudeFaceOptionsPopup", &["polyExtrudeFaceOptionsPopup"]),
    ("polyGridUV", &["polyGridUV"]),
    ("polyLaunchPaintReduceTool", &["polyLaunchPaintReduceTool"]),
    ("polyMergeEdgeOptionsPopup", &["polyMergeEdgeOptionsPopup"]),
    ("polyMergeEdgeProperties", &["polyMergeEdgeProperties"]),
    ("polyMergeEdgeValues", &["polyMergeEdgeValues"]),
    ("polyMergeFacetProperties", &["polyMergeFacetProperties"]),
    ("polyMergeFacetValues", &["polyMergeFacetValues"]),
    ("polyMergeProperties", &["polyMergeProperties"]),
    ("polyMirrorCut", &["polyMirrorCut"]),
    ("polyMirrorOptionsPopup", &["polyMirrorOptionsPopup"]),
    ("polyReFormSetTool", &["polyReFormSetTool"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 103, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(done(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedure() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(done(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
    assert_eq!(FILES.len(), 100);
}

#[test]
fn nucleus_display_toggles_flip_their_option_vars() {
    let mut c = Core::new();
    for (proc, var) in [
        ("performNucleusDisplayDynamicConstraintNodes", "nucleusShowDynamicConstraintNodes"),
        ("performNucleusDisplayMaterialNodes", "nucleusShowMaterialNodes"),
        ("performNucleusDisplayNComponentNodes", "nucleusShowNComponentNodes"),
        ("performNucleusDisplayOtherNodes", "nucleusShowOtherNodes"),
        ("performNucleusDisplayTextureNodes", "nucleusShowTextureNodes"),
        ("performNucleusDisplayTransformNodes", "nucleusShowTransformNodes"),
    ] {
        ok(&mut c, &format!("source {proc}; optionVar -iv {var} 0;"));
        ok(&mut c, &format!("{proc}();"));
        assert_eq!(done(&mut c, &format!("optionVar -q {var};")), 1, "{proc} on");
        ok(&mut c, &format!("{proc}();"));
        assert_eq!(done(&mut c, &format!("optionVar -q {var};")), 0, "{proc} off");
    }
}

#[test]
fn detach_skin_callback_enables_matching_controls() {
    let mut c = Core::new();
    ok(&mut c, "source performDetachSkin; window dsWin; columnLayout dsCol;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 3 detachSkinHistory; checkBoxGrp -numberOfCheckBoxes 1 detachSkinRemoveColors;");
    ok(&mut c, "radioButtonGrp -e -select 2 detachSkinHistory;");
    ok(&mut c, "detachSkinValuesChangedCallback();");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable detachSkinRemoveColors;").as_bool(), Some(false));
    ok(&mut c, "radioButtonGrp -e -select 1 detachSkinHistory; detachSkinValuesChangedCallback();");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable detachSkinRemoveColors;").as_bool(), Some(true));
    ok(&mut c, "detachSkinSetup(\"\", 1);");
    assert_eq!(done(&mut c, "radioButtonGrp -q -select detachSkinHistory;"), 1);
    ok(&mut c, "radioButtonGrp -e -select 3 detachSkinHistory; checkBoxGrp -e -value1 0 detachSkinRemoveColors; detachSkinCallback(\"\", 0);");
    assert_eq!(done(&mut c, "optionVar -q detachSkinHistory;"), 3);
    assert_eq!(done(&mut c, "optionVar -q detachSkinRemoveColors;"), 0);
    ok(&mut c, "detachSkinOptions();");
    assert_eq!(ok(&mut c, "radioButtonGrp -exists detachSkinHistory;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists detachSkinRemoveColors;").as_bool(), Some(true));
}

#[test]
fn delete_lod_leaves_a_plain_visibility_driver_alone() {
    let mut c = Core::new();
    ok(&mut c, "source performDeleteLod; polyCube -n driver; createNode transform -n target;");
    ok(&mut c, "connectAttr driver.visibility target.lodVisibility; select -r target;");
    let err = c.mel_checked("performDeleteLod();").unwrap_err();
    assert!(err.contains("no LOD group"), "{err}");
    assert_eq!(ok(&mut c, "objExists driver;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "nodeType driver;").as_str(), Some("transform"));
    assert_eq!(ok(&mut c, "connectionInfo -sfd target.lodVisibility;").as_str(), Some("driver.visibility"));
    let kids = ok(&mut c, "listRelatives -children driver;");
    let names: Vec<&str> = kids.as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(names.contains(&"driverShape"), "the cube shape stays under its driver: {names:?}");
}

#[test]
fn delete_lod_removes_a_real_group_and_keeps_its_children() {
    let mut c = Core::new();
    ok(&mut c, "source performDeleteLod; createNode lodGroup -n lod1; polySphere -n level0; polySphere -n level1;");
    ok(&mut c, "parent level0 level1 lod1; createNode transform -n target; connectAttr lod1.lv target.lodVisibility; select -r target;");
    let removed = ok(&mut c, "performDeleteLod();");
    let names: Vec<&str> = removed.as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(names, ["lod1"]);
    assert_eq!(ok(&mut c, "objExists lod1;").as_bool(), Some(false));
    for level in ["level0", "level1"] {
        assert_eq!(ok(&mut c, &format!("objExists {level};")).as_bool(), Some(true), "{level}");
        assert_eq!(ok(&mut c, &format!("listRelatives -p {level};")).as_array().unwrap().len(), 0, "{level} is reparented to the world");
        assert_eq!(ok(&mut c, &format!("getAttr {level}.lodVisibility;")).as_bool(), Some(true), "{level} is visible");
    }
}

#[test]
fn delete_lod_probes_the_selected_level_before_its_children() {
    let mut c = Core::new();
    ok(&mut c, "source performDeleteLod; createNode lodGroup -n lod1; polySphere -n level0; polySphere -n level1;");
    ok(&mut c, "parent level1 level0; parent level0 lod1; connectAttr lod1.lodVisibility level0.lodVisibility; select -r level0;");
    assert_eq!(ok(&mut c, "connectionInfo -sfd level0.lodVisibility;").as_str(), Some("lod1.lodVisibility"));
    let removed = ok(&mut c, "performDeleteLod();");
    let names: Vec<&str> = removed.as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(names, ["lod1"]);
    assert_eq!(ok(&mut c, "objExists lod1;").as_bool(), Some(false));
    for level in ["level0", "level1"] {
        assert_eq!(ok(&mut c, &format!("objExists {level};")).as_bool(), Some(true), "{level} survives");
        assert_eq!(ok(&mut c, &format!("getAttr {level}.lodVisibility;")).as_bool(), Some(true), "{level} is visible");
    }
    assert_eq!(ok(&mut c, "listRelatives -p level0;").as_array().unwrap().len(), 0, "level0 is reparented to the world");
}

#[test]
fn soft_edge_method_toggle_follows_the_radio_button() {
    let mut c = Core::new();
    ok(&mut c, "source performPolySoftEdge; window seWin; columnLayout seCol;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 polySoftEdgeAngleRadio; floatSliderGrp polySoftEdgeAngleSlider;");
    ok(&mut c, "radioButtonGrp -e -select 2 polySoftEdgeAngleRadio; performPolySoftEdgeMethodToggle();");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polySoftEdgeAngleSlider;").as_bool(), Some(false));
    ok(&mut c, "radioButtonGrp -e -select 1 polySoftEdgeAngleRadio; performPolySoftEdgeMethodToggle();");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polySoftEdgeAngleSlider;").as_bool(), Some(true));
}

#[test]
fn automatic_mapping_spacing_presets_set_the_percentage() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyAutoProj; window apWin; columnLayout apCol;");
    ok(&mut c, "optionMenuGrp polyAutoProjegPresets; menuItem; menuItem; menuItem; menuItem; menuItem; menuItem; menuItem;");
    ok(&mut c, "optionMenuGrp -e -select 3 polyAutoProjegPresets;");
    ok(&mut c, "optionVar -fv polyAutoProjPercentageSpace 0.0; polyAutoSpacingPresets();");
    assert!((ok(&mut c, "optionVar -q polyAutoProjPercentageSpace;").as_f64().unwrap() - 0.2).abs() < 1e-6);
}

#[test]
fn collapse_and_delete_actions_return_their_commands() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyCollapseComponents; source performDeleteHairPB;");
    assert_eq!(text(&mut c, "performPolyCollapseComponents(1, \"e\");"), "performPolyCollapseComponents 0 \"e\"");
    assert_eq!(text(&mut c, "performPolyCollapseComponents(0, \"f\");"), "polyCollapseFacet");
    assert_eq!(text(&mut c, "performDeleteHairPB(1);"), "doDeleteHairPB");
}

#[test]
fn pivot_key_moves_and_keys_the_rotate_pivot() {
    let mut c = Core::new();
    ok(&mut c, "source pivotKey; polyCube -n pivotBox; select -r pivotBox; pivotKey(1.5, 2.5, 3.5);");
    assert!((ok(&mut c, "getAttr pivotBox.rotatePivotX;").as_f64().unwrap() - 1.5).abs() < 1e-6);
    assert!((ok(&mut c, "getAttr pivotBox.rotatePivotY;").as_f64().unwrap() - 2.5).abs() < 1e-6);
    assert!((ok(&mut c, "getAttr pivotBox.rotatePivotZ;").as_f64().unwrap() - 3.5).abs() < 1e-6);
}

#[test]
fn polygon_option_menus_list_their_choices() {
    let mut c = Core::new();
    ok(&mut c, "source polyBoolOpOptionsPopup; source polyMirrorOptionsPopup;");
    ok(&mut c, "createNode transform -n boolNode; addAttr -longName operation -attributeType long boolNode;");
    ok(&mut c, "createNode transform -n mirrorNode; addAttr -longName axis -attributeType long mirrorNode; addAttr -longName axisDirection -attributeType long mirrorNode; addAttr -longName mergeMode -attributeType long mirrorNode;");
    ok(&mut c, "window mmWin; popupMenu mmPop; popupMenu -e -deleteAllItems mmPop; setParent -menu mmPop; polyBoolOpOptionsPopup(\"boolNode\");");
    let items = ok(&mut c, "popupMenu -q -itemArray mmPop;");
    let names: Vec<String> = items.as_array().unwrap().iter()
        .map(|v| ok(&mut c, &format!("menuItem -q -label {};", v.as_str().unwrap_or(""))))
        .map(|v| v.as_str().unwrap_or("").to_string()).collect();
    assert!(names.contains(&"Union".to_string()) && names.contains(&"Difference".to_string()));
    ok(&mut c, "popupMenu -e -deleteAllItems mmPop; setParent -menu mmPop; polyMirrorOptionsPopup(\"mirrorNode\");");
    let items = ok(&mut c, "popupMenu -q -itemArray mmPop;");
    let names: Vec<String> = items.as_array().unwrap().iter()
        .map(|v| ok(&mut c, &format!("menuItem -q -label {};", v.as_str().unwrap_or(""))))
        .map(|v| v.as_str().unwrap_or("").to_string()).collect();
    assert!(names.contains(&"Direction".to_string()) && names.contains(&"Merge Mode".to_string()));
}

#[test]
fn pan_zoom_page_builds_under_the_tool_settings_window() {
    let mut c = Core::new();
    ok(&mut c, "source panZoomProperties; source panZoomValues; window pzWin; columnLayout pzCol;");
    ok(&mut c, "toolPropertyWindow -e -location \"pzWin|pzCol\";");
    ok(&mut c, "panZoomProperties();");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists zoomScale;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "radioButtonGrp -exists panZoomMode;").as_bool(), Some(true));
    ok(&mut c, "panZoomValues(\"panZoomCtx\");");
}

#[test]
fn nudge_uvs_keeps_its_settings_and_accepts_every_direction() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyNudgeUVs;");
    for dir in ["up", "down", "left", "right", "upLeft", "upRight", "downLeft", "downRight"] {
        ok(&mut c, &format!("performPolyNudgeUVs(\"{dir}\");"));
    }
    assert!((ok(&mut c, "optionVar -q polyNudgeUVFactor;").as_f64().unwrap() - 0.1).abs() < 1e-6);
    ok(&mut c, "optionVar -iv polyNudgeUVAbsolute 1; performPolyNudgeUVs(\"up\");");
    assert_eq!(done(&mut c, "optionVar -q polyNudgeUVAbsolute;"), 1);
}

#[test]
fn resource_path_is_empty_without_localization() {
    let mut c = Core::new();
    ok(&mut c, "source pluginLanguageResourcePath;");
    assert_eq!(text(&mut c, "pluginLanguageResourcePath(\"strings.res.mel\");"), "");
}
