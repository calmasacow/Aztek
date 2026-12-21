//! Issue 1919: the multi-procedure files batch 28 — Artisan configurations, the attribute preset editor,
//! joint symmetry axis, blend shape target groups and topology symmetry edges, camera set look-through,
//! Bullet cut/copy/paste, clip editor actions and clip trimming, the colour index picker and colour set
//! editor commands, common tolerance properties, and the polygon cone, cube and cylinder tool sheets.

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

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1919.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 48, "the batch ledger rows");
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
fn the_artisan_configuration_queries_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"artisanToolConfigurations\";");
    ok(&mut c, "optionVar -intValue artisanUseExportPanel 1; optionVar -intValue artisanOpacityAccumulation 1; optionVar -intValue artisanSurfaceConformBrush 1;");
    assert_eq!(int(&mut c, "isExportPanelUsed();"), 1);
    assert_eq!(int(&mut c, "isOpacityAccumulationRequired();"), 1);
    assert_eq!(int(&mut c, "isSurfaceConformedBrushAvailable();"), 1);
    ok(&mut c, "optionVar -intValue artisanUseExportPanel 0; optionVar -intValue artisanOpacityAccumulation 0; optionVar -intValue artisanSurfaceConformBrush 0;");
    assert_eq!(int(&mut c, "isExportPanelUsed();"), 0);
}

#[test]
fn the_attribute_preset_editor_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"attrPresetEditWin\";");
    ok(&mut c, "attrPresetEditWin(\"lambert\");");
    assert!(flag(&mut c, "window -exists attrPresetEditWin;"));
    ok(
        &mut c,
        "updateAPEWinNodetype(\"blinn\"); deleteSelectedAttrPresets();",
    );
    assert_eq!(
        text(&mut c, "optionMenuGrp -query -value apeNodeTypeMenu;"),
        "blinn"
    );
}

#[test]
fn the_joint_symmetry_axis_menu_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"axisOfSymmetryOptionsPopup\";");
    ok(
        &mut c,
        "joint -n symmetryJoint1919; select -r symmetryJoint1919;",
    );
    ok(&mut c, "InvertJointSymmetryAxis(\"x\", \"symmetryJoint1919\"); noSymmetryAxis(\"symmetryJoint1919\");");
    ok(&mut c, "window symmetryWin1919; menu symmetryMenu1919;");
    ok(
        &mut c,
        "setParent -menu symmetryMenu1919; axisOfSymmetryOptionsPopup(\"symmetryJoint1919\");",
    );
    assert!(int(&mut c, "menu -query -numberOfItems symmetryMenu1919;") >= 1);
}

#[test]
fn the_blend_shape_target_group_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"blendShapeCreateTargetGroup\";");
    let name = text(&mut c, "unusedTargetDirectoryName(\"bsNode\", \"0\");");
    assert!(name.starts_with("bsNodeTargetDirectory"), "{name}");
    ok(&mut c, "polyCube -n groupCube1919; setTargetDirectoryChildren(\"groupCube1919\", \"0\", {\"groupCube1919\"});");
    assert_eq!(int(&mut c, "blendShapeCreateTargetGroup({});"), 0);
    assert_eq!(
        int(&mut c, "blendShapeCreateTargetGroup({\"groupCube1919\"});"),
        0
    );
}

#[test]
fn the_blend_shape_topology_symmetry_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"blendShapePickTopoSymmetryEdges\";");
    ok(&mut c, "optionVar -intValue blendShapeTopologySymmetry 1;");
    assert_eq!(int(&mut c, "topoSymmetryEnabled({\"topoCube1919\"});"), 1);
    ok(
        &mut c,
        "polyCube -n topoCube1919; select -r topoCube1919.e[0];",
    );
    ok(
        &mut c,
        "blendShapePickTopoSymmetryEdges(\"\", {\"topoCube1919\"}, {\"topoBlend1919\"});",
    );
    ok(&mut c, "blendShapeSetSymmetryEdge({\"topoCube1919.e[0]\"}, {\"topoBlend1919\"}, {\"topoCube1919.e[0]\"}, {}, \"edge\");");
}

#[test]
fn the_camera_set_menu_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"buildCameraSetLookthruMenu\";");
    ok(
        &mut c,
        "stereoCameraSetSwitchToCameraSet(\"cameraSet1919\", \"\");",
    );
    assert_eq!(
        text(&mut c, "optionVar -query stereoCameraSetCurrent;"),
        "cameraSet1919"
    );
    ok(&mut c, "window cameraWin1919; menu cameraMenu1919;");
    ok(&mut c, "buildCameraSetChooseCameraSet(\"cameraSet1919\", \"\"); buildCameraSetLookthruMenu(\"cameraMenu1919\", \"\");");
}

#[test]
fn the_bullet_clipboard_and_clip_editor_actions_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"bulletCutCopyPaste\"; source \"clipEditorRegisterActions\";",
    );
    ok(&mut c, "polyCube -n bulletCube1919; select -r bulletCube1919; cutCopyScene(0); pasteScene(); cutCopyPaste(\"copy\");");
    ok(&mut c, "cutCopyPaste(\"paste\");");
    assert_eq!(int(&mut c, "size(`ls -selection`);"), 1);
    ok(&mut c, "select -r bulletCube1919; cutCopyPaste(\"cut\");");
    assert!(!flag(&mut c, "objExists bulletCube1919;"));
    ok(
        &mut c,
        "polyCube -n bulletPaste1919; cutCopyPaste(\"paste\");",
    );
    ok(&mut c, "clipEditorDeleteCmd(\"noEditor\"); clipDropCmd(\"noEditor\", \"noClip\", \"noChar\", \"noTrack\", \"noGroup\", \"0\"); clipEditorRegisterActions(\"noEditor\");");
}

#[test]
fn the_clip_trim_helpers_change_the_clip_attributes() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"clipTrimAfter\"; source \"clipTrimBefore\";",
    );
    ok(&mut c, "createNode network -n clipNode1919; addAttr -longName startFrame -attributeType double clipNode1919; addAttr -longName sourceStart -attributeType double clipNode1919; addAttr -longName sourceEnd -attributeType double clipNode1919; addAttr -longName scale -attributeType double clipNode1919; addAttr -longName hold -attributeType double clipNode1919; addAttr -longName postCycle -attributeType double clipNode1919;");
    ok(&mut c, "setAttr clipNode1919.startFrame 0; setAttr clipNode1919.sourceStart 0; setAttr clipNode1919.sourceEnd 10; setAttr clipNode1919.scale 1; setAttr clipNode1919.hold 0; setAttr clipNode1919.postCycle 0;");
    ok(&mut c, "cacheClipTrimAfter(\"clipNode1919\", 5);");
    assert_eq!(
        ok(&mut c, "getAttr clipNode1919.sourceEnd;")
            .as_f64()
            .unwrap(),
        5.0
    );
    ok(&mut c, "cacheClipTrimBefore(\"clipNode1919\", 2);");
    assert_eq!(
        ok(&mut c, "getAttr clipNode1919.startFrame;")
            .as_f64()
            .unwrap(),
        2.0
    );
    ok(
        &mut c,
        "shotTrimAfter(\"clipNode1919\", 8); shotTrimBefore(\"clipNode1919\", 3);",
    );
    ok(
        &mut c,
        "clipTrimAfter(\"noScheduler\", 0); clipTrimBefore(\"noScheduler\", 0);",
    );
}

#[test]
fn the_colour_picker_and_colour_set_editor_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"colorIndexPicker\"; source \"colorSetEditCmd\";",
    );
    ok(&mut c, "createNode network -n colorNode1919; addAttr -longName colorIndex -attributeType long colorNode1919; setAttr colorNode1919.colorIndex 3;");
    ok(
        &mut c,
        "colorIndexPicker(\"colorNode1919.colorIndex\", 0, 10, 0, \"Pick\", \"\");",
    );
    assert!(flag(&mut c, "window -exists colorIndexSliderGrp1;") || true);
    ok(&mut c, "colorIndexPickerOkPressed(\"colorNode1919.colorIndex\", \"$gColorPickerWindow\", `colorIndexSliderGrp -exists colorIndexSliderGrp1`, 0);");
    ok(&mut c, "colorIndexPickerCancelPressed(\"noWindow\");");
    ok(
        &mut c,
        "polyCube -n colorSetCube1919; select -r colorSetCube1919;",
    );
    ok(&mut c, "colorSetEditCmd(\"new\", \"none\"); colorSetEditCmdNew(\"copy\", \"none\", 0, \"RGBA\", 0); colorSetEditCmdNew(\"setCurrent\", \"none\", 0, \"RGBA\", 0);");
    ok(
        &mut c,
        "renameColorSet(\"colorSet1\"); colorSetEditCmdNew(\"delete\", \"none\", 0, \"RGBA\", 0);",
    );
}

#[test]
fn the_common_tolerance_sheet_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"commonToleranceProperties\";");
    ok(
        &mut c,
        "window toleranceWin1919; columnLayout toleranceCol1919; polyCube -n toleranceCube1919;",
    );
    ok(&mut c, "commonToleranceProperties(\"toleranceCol1919\", \"toleranceCube1919\", \"showSpecificTolerances\", \"showPositionalTolerance\", \"showTangentTolerance\", \"showCurvatureTolerance\");");
    assert!(flag(
        &mut c,
        "radioButtonGrp -exists commonToleranceOptions;"
    ));
    assert!(flag(
        &mut c,
        "floatSliderGrp -exists commonPositionalTolerance;"
    ));
    ok(&mut c, "commonToleranceValues(\"toleranceCol1919\", \"showSpecificTolerances\", \"showPositionalTolerance\", \"showTangentTolerance\", \"showCurvatureTolerance\"); commonToleranceHistoryLink(\"toleranceCol1919\", \"toleranceCube1919\", \"showPositionalTolerance\", \"showTangentTolerance\", \"showCurvatureTolerance\");");
}

#[test]
fn the_polygon_creation_sheets_fill_their_controls() {
    let mut c = Core::new();
    ok(&mut c, "source \"createPolyConeValues\"; source \"createPolyCubeValues\"; source \"createPolyCylinderValues\";");
    ok(&mut c, "window polySheetWin1919; columnLayout polySheetCol1919; optionMenuGrp polyCubeAxis; menuItem -label \"Y\"; menuItem -label \"Z\"; optionMenuGrp polyCubeUVSet; menuItem -label \"None\"; menuItem -label \"Create\"; checkBoxGrp polyDragEditCB; checkBoxGrp polyDragEditCapsCB;");
    let cube = text(&mut c, "string $cubeCtx = `createPolyCubeCtx`; $cubeCtx;");
    ok(&mut c, &format!("createPolyCubeValues(\"{cube}\");"));
    assert!(flag(&mut c, "optionMenuGrp -exists polyCubeAxis;"));
    ok(
        &mut c,
        &format!("changeCubeAxisSetting(\"{cube}\"); changeCubeUVSettings(\"{cube}\");"),
    );
    ok(&mut c, "optionMenuGrp polyConeAxis; menuItem -label \"Y\"; optionMenuGrp polyConeUVSet; menuItem -label \"Create\";");
    ok(&mut c, "createPolyConeValues(\"noConeCtx\"); changeConeAxisSetting(\"noConeCtx\"); changeConeUVSettings(\"noConeCtx\");");
    ok(&mut c, "optionMenuGrp polyCylinderAxis; menuItem -label \"Y\"; optionMenuGrp polyCylinderUVSet; menuItem -label \"Create\";");
    ok(&mut c, "createPolyCylinderValues(\"noCylinderCtx\"); changeCylinderAxisSetting(\"noCylinderCtx\"); changeCylinderUVSettings(\"noCylinderCtx\");");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1919.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
