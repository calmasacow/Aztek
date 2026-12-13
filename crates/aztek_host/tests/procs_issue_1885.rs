//! Issue 1885: the M–O utility procedures — the manipulator property sheets, the render and batch helpers,
//! the file options, the curve and surface tools, the modeling toolkit and the OBJ options.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn floats(c: &mut Core, src: &str) -> Vec<f64> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1885.rs")).map(str::to_owned).collect()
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
fn the_pivot_and_orientation_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source \"manipPivotReset\"; source \"matchPivotOrient\"; source \"newToOldRotateOrder\"; source \"oldToNewRotateOrder\";");
    ok(&mut c, "polyCube -n pivotA; polyCube -n pivotB; select -r pivotA; xform -translation 4 5 6;");
    ok(&mut c, "manipPivotReset(1, 1);");
    let translation = floats(&mut c, "xform -q -worldSpace -translation pivotA;");
    assert_eq!(translation.len(), 3);

    ok(&mut c, "xform -rotation 20 30 40 pivotB; select -r pivotA pivotB; matchPivotOrient();");
    let a = floats(&mut c, "xform -q -worldSpace -rotation pivotA;");
    let b = floats(&mut c, "xform -q -worldSpace -rotation pivotB;");
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() < 0.001, "{a:?} {b:?}");
    }

    for order in 0..6 {
        let old = int(&mut c, &format!("newToOldRotateOrder({order});"));
        assert_eq!(int(&mut c, &format!("oldToNewRotateOrder({old});")), order);
    }
    assert_eq!(int(&mut c, "newToOldRotateOrder(99);"), 7895418);
    assert_eq!(int(&mut c, "oldToNewRotateOrder(1);"), 0);
}

#[test]
fn the_manipulator_property_sheets_drive_their_widgets() {
    let mut c = Core::new();
    ok(&mut c, "source \"manipMoveValues\"; source \"manipRotateValues\"; source \"manipScaleValues\"; source \"manipMoveOptionsPopup\"; source \"manipRotateOptionsPopup\"; source \"manipScaleOptionsPopup\";");
    ok(&mut c, "window manipWindow; columnLayout manipColumn; textField axisOrientField; textField manipMoveSnapModeLabel; textField manipRotateSnapModeLabel; textField manipScaleSnapModeLabel; floatField manipMoveSnapValue; floatField manipRotateSnapValue; floatField manipScaleSnapValue; checkBoxGrp preserveChildCheckBx; checkBoxGrp preserveUVCheckBx; checkBoxGrp rotatePreserveChildCheckBx; checkBoxGrp scalePreserveChildCheckBx;");
    ok(&mut c, "manipMoveValues(\"moveCtx\"); manipRotateValues(\"rotateCtx\"); manipScaleValues(\"scaleCtx\");");
    assert_eq!(text(&mut c, "textField -q -text manipMoveSnapModeLabel;"), "Off");
    assert_eq!(text(&mut c, "textField -q -text manipRotateSnapModeLabel;"), "Off");
    assert_eq!(text(&mut c, "textField -q -text manipScaleSnapModeLabel;"), "Off");
    ok(&mut c, "menu manipMenu; setParent -menu manipMenu;");
    ok(&mut c, "manipMoveOptionsPopup(); manipRotateOptionsPopup(); manipScaleOptionsPopup();");
    assert!(int(&mut c, "popupMenu -query -numberOfItems manipMenu;") >= 3);
}

#[test]
fn the_modeling_toolkit_options_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"mtk_initToolOptions\"; source \"mtk_saveToolOptions\"; source \"modelingToolkitValues\"; source \"modelingToolkitPluginInitStrings\"; source \"modelingTookitActive\";");
    ok(&mut c, "mtk_initToolOptions(1, \"all\");");
    assert_eq!(int(&mut c, "optionVar -q quadDrawAutoWeld;"), 1);
    assert_eq!(int(&mut c, "optionVar -q quadDrawAutoWeldTolerance;"), 10);
    assert_eq!(int(&mut c, "optionVar -q multiCutSnapStep;"), 10);
    assert_eq!(int(&mut c, "optionVar -q connectToolSegments;"), 1);
    ok(&mut c, "optionVar -intValue quadDrawAutoWeld 0; mtk_saveToolOptions();");
    ok(&mut c, "window mtkWindow; columnLayout mtkColumn; columnLayout modelingToolkit; tabLayout MTKToolPropertiesTabs;");
    ok(&mut c, "modelingToolkitValues(\"modelingToolkit1\");");
    ok(&mut c, "modelingToolkitPluginInitStrings();");
    assert!(flag(&mut c, "displayString -exists \"p_modelingToolkit.kCancel\";"));
    assert_eq!(text(&mut c, "displayString -q -value \"p_modelingToolkit.kCancel\";"), "Cancel");
    assert_eq!(int(&mut c, "modelingTookitActive();"), 0);
}

#[test]
fn the_model_output_preferences_are_set_and_queried() {
    let mut c = Core::new();
    ok(&mut c, "source \"modelWithToolsAll\"; source \"modelWithType\"; source \"modelNodeNameScheme\";");
    assert_eq!(int(&mut c, "modelWithToolsAll(1);"), 1);
    assert_eq!(int(&mut c, "modelWithToolsAll(-1);"), 1);
    ok(&mut c, "optionVar -intValue modelWithToolLoft 0;");
    assert_eq!(int(&mut c, "modelWithToolsAll(-1);"), -1);
    ok(&mut c, "modelWithToolsAll(0);");
    assert_eq!(int(&mut c, "modelWithToolsAll(-1);"), 0);

    assert_eq!(int(&mut c, "modelWithType(2);"), 2);
    assert_eq!(int(&mut c, "modelWithType(-1);"), 2);
    ok(&mut c, "optionVar -intValue bevelOutputPolygons 0;");
    assert_eq!(int(&mut c, "modelWithType(-1);"), -1);
    assert!(c.mel_checked("modelNodeNameScheme(1);").is_err(), "the retired naming scheme errors");
}

#[test]
fn the_curve_modifiers_move_control_vertices() {
    let mut c = Core::new();
    ok(&mut c, "source \"modifySelectedCurves\";");
    ok(&mut c, "circle -n modCurve -radius 4;");
    let shape = strs(&mut c, "listRelatives -shapes modCurve;")[0].clone();
    let mut before = Vec::new();
    for i in 0..8 {
        before.extend(floats(&mut c, &format!("getAttr {shape}.cv[{i}];")));
    }
    ok(&mut c, "select -r modCurve; modifySelectedCurves(\"smooth\", 2, 0);");
    let mut after = Vec::new();
    for i in 0..8 {
        after.extend(floats(&mut c, &format!("getAttr {shape}.cv[{i}];")));
    }
    assert_eq!(before.len(), after.len());
    assert!(before.iter().zip(after.iter()).any(|(a, b)| (a - b).abs() > 1e-9), "the smoothing moved no point");
    ok(&mut c, "modifySelectedCurves(\"curl\", 0.5, 0.2);");
    ok(&mut c, "modifySelectedCurves(\"straighten\", 1.0, 0);");
    ok(&mut c, "modifySelectedCurves(\"bend\", 0.5, 0.5);");
    ok(&mut c, "modifySelectedCurves(\"noSuchOperation\", 1.0, 1.0);");
    ok(&mut c, "modifySelectedCurves(\"curvature\", 1.0, 1.0);");
}

#[test]
fn the_curve_and_surface_tight_boxes_and_seams_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"nurbsCurveTightBox\"; source \"nurbsSurfaceTightBox\"; source \"moveNurbsCurveSeam\"; source \"moveNurbsSurfaceSeam\";");
    ok(&mut c, "circle -n boxCurve; select -r boxCurve; nurbsCurveTightBox(4);");
    ok(&mut c, "sphere -n boxSurface; select -r boxSurface; nurbsSurfaceTightBox(2);");
    ok(&mut c, "polyCube -n seamCube; select -r seamCube;");
    assert!(c.mel_checked("moveNurbsCurveSeam();").is_err(), "a cube is not one curve point");
    assert!(c.mel_checked("moveNurbsSurfaceSeam();").is_err(), "a cube is not one isoparm");
}

#[test]
fn the_nurbs_presets_and_toggles_answer() {
    let mut c = Core::new();
    ok(&mut c, "source \"nurbsPrimitiveCap\"; source \"nurbsToggleEditUVMode\"; source \"nurbsViewDirectionVector\"; source \"nurbsBooleanPreset\"; source \"nurbsConvertMM\";");
    assert_eq!(int(&mut c, "nurbsPrimitiveCap(0, 1, 0);"), 1);
    ok(&mut c, "cylinder -n capCylinder; select -r capCylinder; nurbsPrimitiveCap(1, 1, 0);");
    ok(&mut c, "sphere -n uvSurface; select -r uvSurface; nurbsToggleEditUVMode();");
    let direction = floats(&mut c, "nurbsViewDirectionVector(0);");
    assert_eq!(direction.len(), 3);
    assert!((direction.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 0.001, "{direction:?}");

    ok(&mut c, "sphere -n boolSurface; select -r boolSurface;");
    assert!(c.mel_checked("nurbsBooleanPreset(\"1\", {\"1\", \"1\", \"0\", \"0\"});").is_err(), "one surface is too few");

    ok(&mut c, "window nurbsMenuWindow; columnLayout nurbsMenuColumn; popupMenu nurbsConvertMenu;");
    ok(&mut c, "nurbsConvertMM(\"nurbsConvertMenu\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems nurbsConvertMenu;"), 5);
    ok(&mut c, "nurbsConvertMM(\"noSuchMenu\");");
}

#[test]
fn the_surface_offset_and_cap_helpers_guard_their_input() {
    let mut c = Core::new();
    ok(&mut c, "source \"offsetSurfaceUsingLoft\";");
    ok(&mut c, "polyCube -n offsetCube; select -r offsetCube;");
    ok(&mut c, "offsetSurfaceUsingLoft(1.0, 1);");
    ok(&mut c, "makeUniformEndKnotsSurface();");
    ok(&mut c, "source \"makeUniformEndKnotsSurface\";");
    assert_eq!(int(&mut c, "makeUniformEndKnotsSurface();"), 1, "no surface selected");
}

#[test]
fn the_file_option_boxes_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"mayaFileOptions\"; source \"objExportOptions\"; source \"objFileOptions\"; source \"illustratorFileOptions\";");
    ok(&mut c, "global proc catchFileOptions(string $s) { optionVar -stringValue fileOptions $s; } window fileOptionsWindow; scrollLayout fileOptionsScroll;");
    assert_eq!(int(&mut c, "mayaFileOptions(\"fileOptionsScroll\", \"post\", \"v=1\", \"catchFileOptions\");"), 1);
    ok(&mut c, "checkBoxGrp -edit -value1 0 mayaVerboseGrp;");
    assert_eq!(int(&mut c, "mayaFileOptions(\"fileOptionsScroll\", \"query\", \"\", \"catchFileOptions\");"), 1);
    assert_eq!(text(&mut c, "optionVar -q fileOptions;"), "v=0;");

    assert_eq!(int(&mut c, "objExportOptions(\"fileOptionsScroll\", \"post\", \"groups=0;normals=1\", \"catchFileOptions\");"), 1);
    assert_eq!(int(&mut c, "objExportOptions(\"fileOptionsScroll\", \"query\", \"\", \"catchFileOptions\");"), 1);
    let options = text(&mut c, "optionVar -q fileOptions;");
    assert!(options.contains("groups=0"), "{options}");
    assert!(options.contains("normals=1"), "{options}");

    assert_eq!(int(&mut c, "objFileOptions(\"fileOptionsScroll\", \"post\", \"mo=1;lo=1\", \"catchFileOptions\");"), 1);
    assert_eq!(int(&mut c, "objFileOptions(\"fileOptionsScroll\", \"query\", \"\", \"catchFileOptions\");"), 1);
    assert_eq!(text(&mut c, "optionVar -q fileOptions;"), "mo=1;lo=1");
    assert_eq!(int(&mut c, "objFileOptions(\"fileOptionsScroll\", \"other\", \"\", \"\");"), 0);
}

#[test]
fn the_mel_file_and_shelf_helpers_guard_their_dialogs() {
    let mut c = Core::new();
    ok(&mut c, "source \"melFileToOpen\"; source \"melFileToSave\"; source \"melFileToSource\"; source \"melCallbackAddRecentFile\"; source \"menuItemToShelf\";");
    assert_eq!(text(&mut c, "melFileToOpen();"), "");
    assert_eq!(text(&mut c, "melFileToSave();"), "");
    assert_eq!(text(&mut c, "melFileToSource();"), "");
    ok(&mut c, "melCallbackAddRecentFile(\"/tmp/script.mel\");");
    ok(&mut c, "menuItemToShelf(\"noSuchItem\");");
}

#[test]
fn the_characters_merge_into_one() {
    let mut c = Core::new();
    ok(&mut c, "source \"mergeCharacters\";");
    ok(&mut c, "polyCube -n mergeA; polyCube -n mergeB; character -n charA mergeA.tx; character -n charB mergeB.tx; select -r charA charB;");
    assert_eq!(text(&mut c, "mergeCharacters();"), "charB");
    assert!(!flag(&mut c, "objExists charA;"));
    ok(&mut c, "select -clear;");
    assert!(c.mel_checked("mergeCharacters();").is_err(), "one character cannot merge");
}

#[test]
fn the_node_and_format_names_are_made_and_parsed() {
    let mut c = Core::new();
    ok(&mut c, "source \"nodeTypeNiceName\"; source \"multiframeFormat\"; source \"optionsPopupFile\"; source \"materialTemplatesEnabled\";");
    assert_eq!(text(&mut c, "nodeTypeNiceName(\"pointLight\");"), "Point Light");
    ok(&mut c, "displayString -value \"Bump Map\" n_bump2d.niceName;");
    assert_eq!(text(&mut c, "nodeTypeNiceName(\"bump2d\");"), "Bump Map");
    assert_eq!(int(&mut c, "multiframeFormat(\"qt\");"), 1);
    assert_eq!(int(&mut c, "multiframeFormat(\"iff\");"), 0);
    ok(&mut c, "polyCube -n optionNode;");
    assert_eq!(text(&mut c, "optionsPopupFile(\"optionNode\");"), "");
    assert_eq!(text(&mut c, "optionsPopupFile(\"noSuchNode\");"), "");
    assert_eq!(int(&mut c, "materialTemplatesEnabled();"), 0);
}

#[test]
fn the_browser_and_plugin_string_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source \"np_resetBrowserPrefs\"; source \"np_getPrimaryProjectFileRules\"; source \"np_getSecondaryProjectFileRules\"; source \"np_getTranslatorIgnoreList\"; source \"np_getTranslatorDataFileRules\"; source \"np_getCustomDataFileRules\"; source \"np_getDefaultFileRuleWidgets\"; source \"matrixNodesInitStrings\"; source \"meshCompareInitStrings\"; source \"meshReorderInitStrings\"; source \"mlDeformerInitStrings\"; source \"motionMakerInitStrings\"; source \"mayaHIKInitStrings\"; source \"melProfilerInitStrings\"; source \"nearestPointOnMeshInitStrings\";");
    ok(&mut c, "optionVar -stringValue browserLocationScenes \"/tmp\"; optionVar -stringValue browserLocationImages \"/tmp/i\"; optionVar -stringValue otherPref \"kept\";");
    ok(&mut c, "np_resetBrowserPrefs();");
    assert!(!flag(&mut c, "optionVar -exists browserLocationScenes;"));
    assert!(!flag(&mut c, "optionVar -exists browserLocationImages;"));
    assert!(flag(&mut c, "optionVar -exists otherPref;"));

    let primary = strs(&mut c, "np_getPrimaryProjectFileRules(1);");
    assert_eq!(primary.len() % 3, 0);
    assert!(primary.iter().any(|v| v == "scene"));
    let secondary = strs(&mut c, "np_getSecondaryProjectFileRules(1);");
    assert_eq!(secondary.len() % 3, 0);
    assert!(secondary.iter().any(|v| v == "offlineEdit"));
    assert!(strs(&mut c, "np_getTranslatorIgnoreList();").iter().any(|v| v == "mel"));
    let translators = strs(&mut c, "np_getTranslatorDataFileRules(1);");
    assert_eq!(translators.len() % 2, 0);
    assert_eq!(strs(&mut c, "np_getCustomDataFileRules();").len() % 2, 0);
    assert_eq!(strs(&mut c, "np_getDefaultFileRuleWidgets();").len() % 2, 0);
    ok(&mut c, "matrixNodesInitStrings(); meshCompareInitStrings(); meshReorderInitStrings(); mlDeformerInitStrings(); motionMakerInitStrings(); mayaHIKInitStrings(); melProfilerInitStrings(); nearestPointOnMeshInitStrings();");
}

#[test]
fn the_render_helpers_guard_their_subsystems() {
    let mut c = Core::new();
    ok(&mut c, "source \"mayaBatchRender\"; source \"mayaBatchRenderProcedure\"; source \"mayaPreviewRender\"; source \"mayaRenderDiagnostics\"; source \"mayaRenderSequence\"; source \"mayaWantAnimInContext\"; source \"mayaClockDemo\";");
    ok(&mut c, "mayaBatchRender();");
    ok(&mut c, "polyCube -n renderBox;");
    ok(&mut c, "mayaBatchRenderProcedure(1, \"\", \"\", \"\", \"\");");
    ok(&mut c, "mayaPreviewRender(0, \"renderView1\", \"persp\", {640, 480}, 1, 0, \"\");");
    ok(&mut c, "mayaRenderDiagnostics();");
    let _ = c.mel_checked("mayaRenderSequence(640, 480, \"\", \"\");");
    assert_eq!(int(&mut c, "mayaWantAnimInContext();"), 0);
    assert!(c.mel_checked("mayaClockDemo();").is_err(), "there is no data server");
}

#[test]
fn the_mesh_helper_imports_and_object_commands_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"meshHeight\"; source \"meshRemapToolProperties\"; source \"meshRemapToolValues\"; source \"meshReorderToolProperties\"; source \"meshReorderToolValues\"; source \"objectMoveCommand\"; source \"objectColorPalette\"; source \"objectMaterialDiagnostics\"; source \"openEvaluationToolkit\"; source \"openQuickRigUI\"; source \"openFlightDeleteUI\"; source \"obsoleteProc\"; source \"orbitProperties\"; source \"orbitValues\";");
    ok(&mut c, "polyCube -n helperBox;");
    let height = ok(&mut c, "meshHeight(\"helperBoxShape\", 0.0, 0.0);").as_f64().unwrap_or(0.0);
    let _ = height;
    ok(&mut c, "window meshToolsWindow; columnLayout meshToolsColumn; columnLayout meshRemapTool; columnLayout meshReorderTool;");
    ok(&mut c, "meshRemapToolProperties(); meshRemapToolValues(\"meshRemap\"); meshReorderToolProperties(); meshReorderToolValues(\"meshReorder\");");
    ok(&mut c, "polyCube -n moveBox; select -r moveBox; xform -translation 5 5 5; objectMoveCommand();");
    let at = floats(&mut c, "xform -q -worldSpace -translation moveBox;");
    assert_eq!(at, vec![0.0, 0.0, 0.0]);
    ok(&mut c, "objectColorPalette();");
    ok(&mut c, "objectMaterialDiagnostics();");
    ok(&mut c, "openEvaluationToolkit(); openQuickRigUI(); openFlightDeleteUI();");
    assert!(c.mel_checked("obsoleteProc(\"oldProc\", \"oldProc.mel\");").is_err(), "an obsolete procedure errors");

    ok(&mut c, "window orbitWindow; columnLayout orbitColumn; columnLayout orbit; floatSliderGrp orbitScale; radioButtonGrp -numberOfRadioButtons 2 localOrbit;");
    ok(&mut c, "orbitProperties(); orbitValues(\"orbitCtx\");");
    assert_eq!(int(&mut c, "radioButtonGrp -q -select localOrbit;"), 1);
}

#[test]
fn the_normalizers_and_numeric_entry_work() {
    let mut c = Core::new();
    ok(&mut c, "source \"normalizeCurve\"; source \"normalizeCurves\"; source \"numericalInput\"; source \"illustratorFileOptions\"; source \"gridLayoutRowDragAndDrop\";");
    ok(&mut c, "polyCube -n normBox; setKeyframe -at tx -t 1 -v 0 normBox; setKeyframe -at tx -t 10 -v 20 normBox;");
    let curves = strs(&mut c, "listConnections normBox.tx;");
    let curve = curves[0].clone();
    ok(&mut c, &format!("normalizeCurve(\"{curve}\");"));
    let values = floats(&mut c, &format!("keyframe -query -valueChange {curve};"));
    let max = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    assert!((max - 1.0).abs() < 0.001, "{values:?}");
    ok(&mut c, &format!("select -r normBox; normalizeCurves(\"\");"));

    assert_eq!(int(&mut c, "numericalInput(\"\");"), 0);
    ok(&mut c, "select -r normBox;");
    assert_eq!(int(&mut c, "numericalInput(\"1 2 3\");"), 0, "there is no manipulator to drive");

    ok(&mut c, "window gridWindow; columnLayout gridColumn; gridLayout dragGrid numberOfColumns 1; button dragA; button dragB; button dragC;");
    ok(&mut c, "gridLayoutRowDragAndDrop(\"dragGrid\", \"|gridWindow|gridColumn|dragGrid|dragA\", \"|gridWindow|gridColumn|dragGrid|dragC\");");
}

#[test]
fn the_manip_pivot_and_stitch_options_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"manipMoveOptionsPopup\"; source \"manipRotateOptionsPopup\"; source \"manipScaleOptionsPopup\"; source \"globalStitchSetOptionVars\";");
    ok(&mut c, "globalStitchSetOptionVars(1); optionVar -intValue globalStitchCorners 0; globalStitchSetOptionVars(1);");
    assert_eq!(int(&mut c, "optionVar -q globalStitchCorners;"), 1);
    ok(&mut c, "globalStitchSetOptionVars(0);");
    assert_eq!(int(&mut c, "optionVar -q globalStitchCorners;"), 1);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1885.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
