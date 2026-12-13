//! Batch 1904: the UV optimize/bevel/untangle, pose, shape target, texture tool, project, paint, shelf, viewport and AE
//! option boxes.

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
        .filter(|l| l.contains("procs_issue_1904.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 78, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn poly_smart_bevel_and_optimize() {
    let mut c = Core::new();
    ok(&mut c, "source performPolySmartBevel;");
    ok(&mut c, "performPolySmartBevel(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Smart Bevel Options");
    ok(&mut c, "floatFieldGrp -edit -value1 0.4 smartBevelWidthField; intFieldGrp -edit -value1 2 smartBevelSegmentsField; performPolySmartBevelCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query polySmartBevelWidth;").as_f64(), Some(0.4));
    assert!(text(&mut c, "performPolySmartBevel(2);").starts_with("polySmartBevel -width 0.4 -segments 2"));

    ok(&mut c, "source performPolyOptimizeUV;");
    ok(&mut c, "performPolyOptimizeUV(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Optimize UVs Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 optimizeAlgorithmRadio; optimizeCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query OptimizeAlgorithm;").as_i64(), Some(2));
    assert!(text(&mut c, "performPolyOptimizeUV(2);").starts_with("u3dOptimize"));
}

#[test]
fn poly_untangle_and_map_border() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyUntangleUV;");
    ok(&mut c, "performPolyUntangleUV(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Untangle UVs Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 relaxAlgorithmRadio; intFieldGrp -edit -value1 7 relaxIterationsField; performPolyRelaxUVCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query polyRelaxAlgorithm;").as_i64(), Some(2));
    let cmd = text(&mut c, "performPolyUntangleUV(2);");
    assert!(cmd.starts_with("untangleUV -r harmonic") && cmd.contains("-mri 7"), "{cmd}");
    ok(&mut c, "performPolyMapBorderCallback(\"\", 0);");
}

#[test]
fn pose_update() {
    let mut c = Core::new();
    ok(&mut c, "source performPoseUpdate;");
    ok(&mut c, "performPoseUpdate(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Update Pose Options");
    ok(&mut c, "checkBoxGrp -edit -value1 0 poseUpdateRenameBox; poseUpdateCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query poseUpdateRenameOptVar;").as_i64(), Some(0));
    ok(&mut c, "optionVar -stringValue poseUpdatePoseName \"poseInterpolator1.0\";");
    assert_eq!(text(&mut c, "performPoseUpdate(2);"), "poseInterpolatorUpdatePose poseInterpolator1 0");
}

#[test]
fn shape_target_add() {
    let mut c = Core::new();
    ok(&mut c, "source performTargetShapeAdd; createNode blendShape -n bsAdd; select -r bsAdd;");
    assert_eq!(text(&mut c, "performTargetShapeAdd(2);"), "doBlendShapeAddTarget bsAdd 0 1 \"\" 1 0 {}");
    ok(&mut c, "performTargetShapeAdd(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Add Target Options");
    ok(&mut c, "radioButtonGrp -edit -select 3 seAddTgtTypeRadio; BlendShapeAddTargetCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query seAddTgtTgtType;").as_i64(), Some(3));

    ok(&mut c, "source performTargetShapeAddSelection;");
    assert!(text(&mut c, "performTargetShapeAddSelection(2);").starts_with("doBlendShapeAddSelectionAsTarget bsAdd 1"));
    ok(&mut c, "performTargetShapeAddSelection(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Add Selection as Target Options");
    ok(&mut c, "checkBoxGrp -edit -value1 0 seAddSelAsTgtCheckTopBox; BlendShapeAddSelectionAsTargetCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query seAddSelAsTgtCheckTop;").as_i64(), Some(0));
}

#[test]
fn texture_move_shell_and_image_range() {
    let mut c = Core::new();
    ok(&mut c, "source performTextureMoveShellOptions;");
    ok(&mut c, "performTextureMoveShellOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Move UV Shell Options");
    ok(&mut c, "checkBoxGrp -edit -value1 1 mvShellPreserveBorderBox; mvShellOptionsCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query texMoveUVShellPreserveBorder;").as_i64(), Some(1));

    ok(&mut c, "source performTextureViewImageRangeOptions;");
    ok(&mut c, "performTextureViewImageRangeOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Image Range Options");
    ok(&mut c, "floatFieldGrp -edit -value1 0 -value2 0 tvImageRangeMinField; floatFieldGrp -edit -value1 2 -value2 2 tvImageRangeMaxField; tvImageRangeCallback(\"\", 0);");
    assert!(text(&mut c, "performTextureViewImageRangeOptions(2);").contains("-imageTileRange 0 0 2 2"));
}

#[test]
fn pose_editor_new_connection() {
    let mut c = Core::new();
    ok(&mut c, "source poseEditorNewConnectionWindow; createNode blendShape -n bsConn;");
    ok(&mut c, "poseEditorNewConnectionWindow(\"poseInterpolator1.pose[0]\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Add Pose Shape Connection");
    ok(&mut c, "textFieldGrp -edit -text \"bsConn.weight[0]\" pencConnDestFieldGrp; PoseEditorNewConnectionCallback(\"\", 0);");
    assert_eq!(text(&mut c, "poseEditorNewConnection_command();"), "connectAttr poseInterpolator1.pose[0] bsConn.weight[0]");
}

#[test]
fn set_project_helpers() {
    let mut c = Core::new();
    ok(&mut c, "source setProject;");
    assert_eq!(ok(&mut c, "sp_workspaceExists(\"/tmp\");").as_i64(), Some(0));
    ok(&mut c, "setProject(\"/tmp/aztek_project_missing_dir\");");
    let ws = ok(&mut c, "workspace -query -rd;");
    assert!(ws.is_string(), "{ws}");
}

#[test]
fn sphere_paint_tools() {
    let mut c = Core::new();
    ok(&mut c, "source spherePaint; polySphere -n spGeo;");
    let info = text(&mut c, "initSpherePaint(\"spGeoShape\");");
    assert!(info.starts_with("-id "), "{info}");
    ok(&mut c, "setSpherePaintValue(0, 3, 2.0, 1.0, 2.0, 3.0);");
    assert_eq!(ok(&mut c, "getSpherePaintValue(0, 3);").as_f64(), Some(2.0));
    ok(&mut c, "finishSpherePaint(0);");
    assert_eq!(ok(&mut c, "getSpherePaintValue(0, 3);").as_f64(), Some(0.0));

    ok(&mut c, "source sphereArrayPaint; polySphere -n spArr;");
    let info = text(&mut c, "initSphereArrayPaint(\"spArrShape\");");
    assert!(info.starts_with("-id "), "{info}");
    ok(&mut c, "int $idx[] = {5}; float $vals[] = {1.5}; float $xyz[] = {0, 0, 0}; setSphereArrayPaintValue(0, 1, $idx, $vals, $xyz);");
    assert_eq!(ok(&mut c, "getSphereArrayPaintValue(0, 5);").as_f64(), Some(1.5));
    ok(&mut c, "finishSphereArrayPaint(0);");
}

#[test]
fn texture_window_shelf_and_viewport_presets() {
    let mut c = Core::new();
    ok(&mut c, "source textureWindowShelf; window shelfWin; shelfLayout shelfBar;");
    ok(&mut c, "textureWindowShelf(\"shelfBar\");");
    assert_eq!(ok(&mut c, "shelfLayout -exists textureCustomShelf;").as_bool(), Some(true));
    ok(&mut c, "addUVShelfSeparator(\"textureCustomShelf\");");
    let _ = ok(&mut c, "getShelfDir();");

    ok(&mut c, "source viewportShowMenuPresets;");
    ok(&mut c, "updateViewportFilterMenuStates(\"\", \"\");");
    ok(&mut c, "resetCurrentViewportFilter(\"\", \"\", \"\", \"\"); rebuildViewportFilterMenu(\"\", \"\", \"\", \"\"); deleteCurrentViewportFilter(\"\", \"\", \"\", \"\");");
}

#[test]
fn ae_hik_and_alembic_templates() {
    let mut c = Core::new();
    ok(&mut c, "source AEHIKCharacterNodeTemplate; source AEalembicNodeTemplate; createNode transform -n aeNode;");
    ok(&mut c, "AEHIKCharacterNodeTemplate(\"aeNode\");");
    ok(&mut c, "addAttr -longName abc_File -dataType string aeNode; AEAlembicNodeTemplate(\"aeNode\");");
    ok(&mut c, "HIKCharacterNodeAddControl(\"Hips\"); HIKCharacterNodeAddInvertedAttributeControls(\"aeNode\"); HIKCharacterNodeSuppressControl(\"Hips\");");
}
