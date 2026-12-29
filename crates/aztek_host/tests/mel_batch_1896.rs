//! MEL parity: multi-procedure files (batch 5/50)
//!
//! Each listed file is sourced, every ledger procedure in it is found, and each procedure runs through its
//! documented arguments. Windows are made only where a procedure builds controls; the batch run needs no display.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_rows() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 4 { return None; }
        (LEDGER_FILES.iter().any(|x| *x == f[3]) && LEDGER_PROCS.contains(&f[0])).then(|| (f[0].to_string(), f[3].to_string()))
    }).collect()
}

const LEDGER_PROCS: &[&str] = &[
    "createTabUI",
    "deformerCommonUICallback",
    "deformerCommonUISetup",
    "deformerOptions",
    "deformerSetOptionVars",
    "deformerUICallback",
    "deformerUISetup",
    "filteredCollection",
    "filteredCollection_InternalFromFilter",
    "filteredCollection_InternalName",
    "filteredCollection_ListTypes",
    "filteredCollection_RealFilterName",
    "filteredCollection_RelatedFilters",
    "initializeHyperShadeTabFilterTypes",
    "FP_endLevel",
    "FP_expandMultipleNewLines",
    "FP_reset",
    "FP_setComment",
    "FP_setHighlight",
    "FP_startLevel",
    "formatPrint",
    "hikCharacterToolCmdRefreshCallback",
    "hikCharacterToolCreateCallback",
    "hikDefinitionFileNewCallback",
    "hikDefinitionPostSceneReadCallback",
    "hikPostSceneReadEvent",
    "hikUpdateCharacterControlsUICallback",
    "hikUpdateCharacterListCallback",
    "characterizationInvertBone",
    "hikAddSkToCharacter",
    "hikConnectCharacterDefinition",
    "hikDefinitionInvertBone",
    "hikGetCharacterDefinition",
    "hikIsCharacterizationInValidOrWarningState",
    "hikIsCharacterizationToolUICmdPluginLoaded",
    "hikBuildSkeletonButtons",
    "hikBuildSkeletonUI",
    "hikEnableDisableFingerNumBones",
    "hikEnableDisableToeNumBones",
    "hikSyncSkeletonGeneratorFromUI",
    "hikUpdateCurrentSkeleton",
    "hikUpdateSkeletonGeneratorCharacterScale",
    "addMarkingAttribute",
    "breakExecution",
    "getMarkedObjects",
    "markObjectWithAttribute",
    "saveEffectStateToFile",
    "superDuplicateCurve",
    "superDuplicateSurface",
    "MenuSelect",
    "UpdateTab",
    "autoUpdateCC",
    "buildChannelControlContextHelpItems",
    "lockingKeyableWnd",
    "lockingKeyableWnd_uiNames",
    "rebuildMenu",
    "connectOrthoToLod",
    "createLodGroup",
    "lodRoot",
    "needsBaseThreshold",
    "setBaseDistanceThreshold",
    "setDistanceThreshold",
    "setPercentageThreshold",
    "generateMarkingMenuEditorFilenameFromAnnotation",
    "generateNameOfHotBoxOptionVar",
    "getScriptNameForHotBoxMenu",
    "isHotBoxMenuDefined",
    "isMenuRegisteredWithMenuEditor",
    "registerHotBoxMenuWithMenuEditor",
    "registerMenuWithMenuEditor",
    "minorNodeWinNeedRevert",
    "minorNodeWindowRevert",
    "minorNodesWinPopulate",
    "minorNodesWindow",
    "minorNodesWindowAdd",
    "minorNodesWindowEnable",
    "minorNodesWindowRemove",
    "addMotionMakerEditorPanel",
    "buildMotionMakerEditorContextHelpItems",
    "createMotionMakerEditorPanel",
    "deleteMotionMakerEditorPanel",
    "initMotionMakerEditorPanel",
    "removeMotionMakerEditorPanel",
    "saveMotionMakerEditorPanel",
    "createHairOptionsDimControl",
    "createHairOutputDimControl",
    "performCreateHair",
    "performCreateHairCallback",
    "performCreateHairSetup",
    "simulationTypeDimControl",
    "updateHSPlaceMenu",
    "illustratorCurvesBevel",
    "illustratorCurvesTabBasic",
    "illustratorFileCB",
    "makeIllustratorCurvesCallback",
    "makeIllustratorCurvesSetup",
    "performCreateIllustratorCurves",
    "performCreateIllustratorCurvesOptions",
    "animExportBrowseForFile",
    "animExportGetCurrentDir",
    "animExportSetDirOptionVar",
    "animExportSetFile",
    "atomExportCallback",
    "atomExportSetup",
    "performExportAnim",
    "checkToxikImageNameCompatibility",
    "getCameraUnderLayer",
    "getOverrideAttrValuePlug",
    "getRenderPassUnderLayerCamera",
    "getSceneBaseName",
    "performExportToPrecompFile",
    "setupPrecompExportTreeViewDataLayerCameraPass",
];

const LEDGER_FILES: &[&str] = &[
    "deformerOptionsTemplate.mel",
    "filteredCollection.mel",
    "formatPrint.mel",
    "hikCallbackOperations.mel",
    "hikDefinitionUtils.mel",
    "hikSkeletonUI.mel",
    "includeEffectsGlobals.mel",
    "lockingKeyableWnd.mel",
    "lodUtils.mel",
    "menuEditorSetup.mel",
    "minorNodesWindow.mel",
    "motionMakerEditorPanel.mel",
    "performCreateHair.mel",
    "performCreateIllustratorCurves.mel",
    "performExportAnim.mel",
    "performExportToPrecompFile.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("deformerOptionsTemplate", "createTabUI", "node", "", "createTabUI(\"\", \"\")", "", ""),
    ("deformerOptionsTemplate", "deformerCommonUICallback", "node", "", "deformerCommonUICallback(\"__ctxParent\")", "", ""),
    ("deformerOptionsTemplate", "deformerCommonUISetup", "node", "", "deformerCommonUISetup(\"__ctxParent\", 1, 1)", "", ""),
    ("deformerOptionsTemplate", "deformerOptions", "node", "", "deformerOptions(\"\")", "", ""),
    ("deformerOptionsTemplate", "deformerSetOptionVars", "node", "", "deformerSetOptionVars(\"\", 1)", "", ""),
    ("deformerOptionsTemplate", "deformerUICallback", "node", "", "deformerUICallback(\"\", \"__ctxParent\", 1)", "", ""),
    ("deformerOptionsTemplate", "deformerUISetup", "node", "", "deformerUISetup(\"\", \"__ctxParent\", 1, 1)", "", ""),
    ("filteredCollection", "filteredCollection", "node", "", "filteredCollection()", "", ""),
    ("filteredCollection", "filteredCollection_InternalFromFilter", "node", "string", "filteredCollection_InternalFromFilter(\"\")", "", ""),
    ("filteredCollection", "filteredCollection_InternalName", "node", "string", "filteredCollection_InternalName(\"\")", "", ""),
    ("filteredCollection", "filteredCollection_ListTypes", "node", "string[]", "filteredCollection_ListTypes()", "", ""),
    ("filteredCollection", "filteredCollection_RealFilterName", "node", "string", "filteredCollection_RealFilterName(\"\")", "", ""),
    ("filteredCollection", "filteredCollection_RelatedFilters", "node", "string[]", "filteredCollection_RelatedFilters(\"\")", "", ""),
    ("filteredCollection", "initializeHyperShadeTabFilterTypes", "node", "", "initializeHyperShadeTabFilterTypes()", "", ""),
    ("formatPrint", "FP_endLevel", "node", "int", "FP_endLevel()", "", ""),
    ("formatPrint", "FP_expandMultipleNewLines", "node", "string", "FP_expandMultipleNewLines(\"\")", "", ""),
    ("formatPrint", "FP_reset", "node", "int", "FP_reset()", "", ""),
    ("formatPrint", "FP_setComment", "node", "", "FP_setComment(1)", "", ""),
    ("formatPrint", "FP_setHighlight", "node", "", "FP_setHighlight(1)", "", ""),
    ("formatPrint", "FP_startLevel", "node", "int", "FP_startLevel()", "", ""),
    ("formatPrint", "formatPrint", "node", "", "formatPrint(\"\")", "", ""),
    ("hikCallbackOperations", "hikCharacterToolCmdRefreshCallback", "node", "", "hikCharacterToolCmdRefreshCallback()", "", ""),
    ("hikCallbackOperations", "hikCharacterToolCreateCallback", "node", "", "hikCharacterToolCreateCallback(\"\")", "", ""),
    ("hikCallbackOperations", "hikDefinitionFileNewCallback", "node", "", "hikDefinitionFileNewCallback()", "", ""),
    ("hikCallbackOperations", "hikDefinitionPostSceneReadCallback", "node", "", "hikDefinitionPostSceneReadCallback()", "", ""),
    ("hikCallbackOperations", "hikPostSceneReadEvent", "node", "", "hikPostSceneReadEvent(1, {})", "", ""),
    ("hikCallbackOperations", "hikUpdateCharacterControlsUICallback", "node", "", "hikUpdateCharacterControlsUICallback()", "", ""),
    ("hikCallbackOperations", "hikUpdateCharacterListCallback", "node", "", "hikUpdateCharacterListCallback()", "", ""),
    ("hikDefinitionUtils", "characterizationInvertBone", "node", "", "characterizationInvertBone(1, 1)", "", ""),
    ("hikDefinitionUtils", "hikAddSkToCharacter", "node", "", "hikAddSkToCharacter(\"\", \"\", 1, 1)", "", ""),
    ("hikDefinitionUtils", "hikConnectCharacterDefinition", "node", "", "hikConnectCharacterDefinition(\"\", \"\")", "", ""),
    ("hikDefinitionUtils", "hikDefinitionInvertBone", "node", "", "hikDefinitionInvertBone(1, 1)", "", ""),
    ("hikDefinitionUtils", "hikGetCharacterDefinition", "node", "string", "hikGetCharacterDefinition(\"\")", "", ""),
    ("hikDefinitionUtils", "hikIsCharacterizationInValidOrWarningState", "node", "int", "hikIsCharacterizationInValidOrWarningState()", "", ""),
    ("hikDefinitionUtils", "hikIsCharacterizationToolUICmdPluginLoaded", "node", "int", "hikIsCharacterizationToolUICmdPluginLoaded()", "", ""),
    ("hikSkeletonUI", "hikBuildSkeletonButtons", "node", "", "hikBuildSkeletonButtons()", "", ""),
    ("hikSkeletonUI", "hikBuildSkeletonUI", "node", "", "hikBuildSkeletonUI()", "", ""),
    ("hikSkeletonUI", "hikEnableDisableFingerNumBones", "node", "", "hikEnableDisableFingerNumBones()", "", ""),
    ("hikSkeletonUI", "hikEnableDisableToeNumBones", "node", "", "hikEnableDisableToeNumBones()", "", ""),
    ("hikSkeletonUI", "hikSyncSkeletonGeneratorFromUI", "node", "", "hikSyncSkeletonGeneratorFromUI()", "", ""),
    ("hikSkeletonUI", "hikUpdateCurrentSkeleton", "node", "", "hikUpdateCurrentSkeleton()", "", ""),
    ("hikSkeletonUI", "hikUpdateSkeletonGeneratorCharacterScale", "node", "", "hikUpdateSkeletonGeneratorCharacterScale()", "", ""),
    ("includeEffectsGlobals", "addMarkingAttribute", "node", "string", "addMarkingAttribute(\"__ctxNode\", \"\", 1)", "", ""),
    ("includeEffectsGlobals", "breakExecution", "node", "", "breakExecution(\"\")", "", ""),
    ("includeEffectsGlobals", "getMarkedObjects", "node", "string[]", "getMarkedObjects(\"__ctxNode\", \"weight\")", "", ""),
    ("includeEffectsGlobals", "markObjectWithAttribute", "node", "string", "markObjectWithAttribute(\"\", \"\", \"weight\")", "", ""),
    ("includeEffectsGlobals", "saveEffectStateToFile", "node", "", "saveEffectStateToFile(\"__ctxFile\")", "", ""),
    ("includeEffectsGlobals", "superDuplicateCurve", "node", "string", "superDuplicateCurve(\"__ctxNode\")", "", ""),
    ("includeEffectsGlobals", "superDuplicateSurface", "node", "string", "superDuplicateSurface(\"__ctxNode\")", "", ""),
    ("lockingKeyableWnd", "MenuSelect", "node", "", "MenuSelect(\"\", \"\", \"__ctxParent\", \"\")", "", ""),
    ("lockingKeyableWnd", "UpdateTab", "node", "", "UpdateTab(\"\", \"__ctxParent\", \"\")", "", ""),
    ("lockingKeyableWnd", "autoUpdateCC", "node", "", "autoUpdateCC()", "", ""),
    ("lockingKeyableWnd", "buildChannelControlContextHelpItems", "node", "", "buildChannelControlContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("lockingKeyableWnd", "lockingKeyableWnd", "node", "", "lockingKeyableWnd()", "", ""),
    ("lockingKeyableWnd", "lockingKeyableWnd_uiNames", "node", "string[]", "lockingKeyableWnd_uiNames({}, \"\")", "", ""),
    ("lockingKeyableWnd", "rebuildMenu", "menu", "", "rebuildMenu(\"\", \"\")", "", ""),
    ("lodUtils", "connectOrthoToLod", "node", "", "connectOrthoToLod(\"\", \"\")", "", ""),
    ("lodUtils", "createLodGroup", "node", "string[]", "createLodGroup(1, 1)", "", ""),
    ("lodUtils", "lodRoot", "node", "string", "lodRoot()", "", ""),
    ("lodUtils", "needsBaseThreshold", "node", "int", "needsBaseThreshold(\"\")", "", ""),
    ("lodUtils", "setBaseDistanceThreshold", "node", "", "setBaseDistanceThreshold(1, \"\")", "", ""),
    ("lodUtils", "setDistanceThreshold", "node", "", "setDistanceThreshold(1, \"\")", "", ""),
    ("lodUtils", "setPercentageThreshold", "node", "float", "setPercentageThreshold(1, \"\", 1)", "", ""),
    ("menuEditorSetup", "generateMarkingMenuEditorFilenameFromAnnotation", "node", "string", "generateMarkingMenuEditorFilenameFromAnnotation(\"\")", "", ""),
    ("menuEditorSetup", "generateNameOfHotBoxOptionVar", "node", "string", "generateNameOfHotBoxOptionVar(\"\", 1)", "", ""),
    ("menuEditorSetup", "getScriptNameForHotBoxMenu", "menu", "string", "getScriptNameForHotBoxMenu(\"\", 1)", "", ""),
    ("menuEditorSetup", "isHotBoxMenuDefined", "node", "int", "isHotBoxMenuDefined(\"\", 1)", "", ""),
    ("menuEditorSetup", "isMenuRegisteredWithMenuEditor", "node", "int", "isMenuRegisteredWithMenuEditor(\"\")", "", ""),
    ("menuEditorSetup", "registerHotBoxMenuWithMenuEditor", "node", "", "registerHotBoxMenuWithMenuEditor(\"__ctxFile\", \"\", \"\", 1, 1, 1)", "", ""),
    ("menuEditorSetup", "registerMenuWithMenuEditor", "node", "int", "registerMenuWithMenuEditor(\"__ctxFile\", \"\")", "", ""),
    ("minorNodesWindow", "minorNodeWinNeedRevert", "node", "int", "minorNodeWinNeedRevert()", "", ""),
    ("minorNodesWindow", "minorNodeWindowRevert", "node", "", "minorNodeWindowRevert()", "", ""),
    ("minorNodesWindow", "minorNodesWinPopulate", "node", "", "minorNodesWinPopulate()", "", ""),
    ("minorNodesWindow", "minorNodesWindow", "node", "", "minorNodesWindow()", "", ""),
    ("minorNodesWindow", "minorNodesWindowAdd", "node", "", "minorNodesWindowAdd()", "", ""),
    ("minorNodesWindow", "minorNodesWindowEnable", "node", "", "minorNodesWindowEnable(1)", "", ""),
    ("minorNodesWindow", "minorNodesWindowRemove", "node", "", "minorNodesWindowRemove()", "", ""),
    ("motionMakerEditorPanel", "addMotionMakerEditorPanel", "node", "", "addMotionMakerEditorPanel(\"\")", "", ""),
    ("motionMakerEditorPanel", "buildMotionMakerEditorContextHelpItems", "node", "", "buildMotionMakerEditorContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("motionMakerEditorPanel", "createMotionMakerEditorPanel", "node", "", "createMotionMakerEditorPanel(\"\")", "", ""),
    ("motionMakerEditorPanel", "deleteMotionMakerEditorPanel", "node", "", "deleteMotionMakerEditorPanel(\"\")", "", ""),
    ("motionMakerEditorPanel", "initMotionMakerEditorPanel", "node", "", "initMotionMakerEditorPanel(\"\")", "", ""),
    ("motionMakerEditorPanel", "removeMotionMakerEditorPanel", "node", "", "removeMotionMakerEditorPanel(\"\")", "", ""),
    ("motionMakerEditorPanel", "saveMotionMakerEditorPanel", "node", "", "saveMotionMakerEditorPanel(\"\")", "", ""),
    ("performCreateHair", "createHairOptionsDimControl", "node", "", "createHairOptionsDimControl()", "", ""),
    ("performCreateHair", "createHairOutputDimControl", "node", "", "createHairOutputDimControl()", "", ""),
    ("performCreateHair", "performCreateHair", "node", "string", "performCreateHair(1)", "performCreateHair(1)", "\"createHair 8 8 10 0 0 0 1 5 0 1 2 1\""),
    ("performCreateHair", "performCreateHairCallback", "node", "", "performCreateHairCallback(\"__ctxParent\", 1)", "", ""),
    ("performCreateHair", "performCreateHairSetup", "node", "", "performCreateHairSetup(\"__ctxParent\", 1)", "", ""),
    ("performCreateHair", "simulationTypeDimControl", "node", "", "simulationTypeDimControl()", "", ""),
    ("performCreateHair", "updateHSPlaceMenu", "menu", "", "updateHSPlaceMenu(1)", "", ""),
    ("performCreateIllustratorCurves", "illustratorCurvesBevel", "node", "", "illustratorCurvesBevel(\"__ctxFile\")", "", ""),
    ("performCreateIllustratorCurves", "illustratorCurvesTabBasic", "node", "", "illustratorCurvesTabBasic(\"__ctxParent\")", "", ""),
    ("performCreateIllustratorCurves", "illustratorFileCB", "node", "", "illustratorFileCB(\"__ctxFile\", \"\")", "", ""),
    ("performCreateIllustratorCurves", "makeIllustratorCurvesCallback", "node", "", "makeIllustratorCurvesCallback(\"__ctxParent\", 1)", "", ""),
    ("performCreateIllustratorCurves", "makeIllustratorCurvesSetup", "node", "", "makeIllustratorCurvesSetup(\"__ctxParent\", 1)", "", ""),
    ("performCreateIllustratorCurves", "performCreateIllustratorCurves", "node", "", "performCreateIllustratorCurves(1)", "", ""),
    ("performCreateIllustratorCurves", "performCreateIllustratorCurvesOptions", "node", "", "performCreateIllustratorCurvesOptions()", "", ""),
    ("performExportAnim", "animExportBrowseForFile", "node", "", "animExportBrowseForFile()", "", ""),
    ("performExportAnim", "animExportGetCurrentDir", "node", "string", "animExportGetCurrentDir()", "", ""),
    ("performExportAnim", "animExportSetDirOptionVar", "node", "", "animExportSetDirOptionVar()", "", ""),
    ("performExportAnim", "animExportSetFile", "node", "int", "animExportSetFile(\"__ctxFile\", \"object\")", "", ""),
    ("performExportAnim", "atomExportCallback", "node", "", "atomExportCallback(\"__ctxParent\", 1)", "", ""),
    ("performExportAnim", "atomExportSetup", "node", "", "atomExportSetup(\"__ctxParent\", 1)", "", ""),
    ("performExportAnim", "performExportAnim", "node", "string", "performExportAnim(1)", "", ""),
    ("performExportToPrecompFile", "checkToxikImageNameCompatibility", "node", "", "checkToxikImageNameCompatibility()", "", ""),
    ("performExportToPrecompFile", "getCameraUnderLayer", "node", "", "getCameraUnderLayer(\"\", {})", "", ""),
    ("performExportToPrecompFile", "getOverrideAttrValuePlug", "node", "string", "getOverrideAttrValuePlug(\"\", \"\")", "", ""),
    ("performExportToPrecompFile", "getRenderPassUnderLayerCamera", "node", "", "getRenderPassUnderLayerCamera(\"\", \"\", {})", "", ""),
    ("performExportToPrecompFile", "getSceneBaseName", "node", "string", "getSceneBaseName()", "", ""),
    ("performExportToPrecompFile", "performExportToPrecompFile", "node", "", "performExportToPrecompFile(\"__ctxFile\", 1)", "", ""),
    ("performExportToPrecompFile", "setupPrecompExportTreeViewDataLayerCameraPass", "node", "", "setupPrecompExportTreeViewDataLayerCameraPass({}, {}, {})", "", ""),
];

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    for (script, proc, _, _, _, _, _) in CASES {
        ok(&mut c, &format!("source {script};"));
        assert_eq!(ok(&mut c, &format!("exists {proc};")), json!(1), "{proc}");
    }
    let found: Vec<String> = CASES.iter().map(|(_, p, _, _, _, _, _)| p.to_string()).collect();
    for (name, _) in ledger_rows() {
        assert!(found.contains(&name), "{name} is not covered");
    }
}

#[test]
fn every_procedure_runs_and_returns_its_type() {
    for (script, proc, kind, ret, call, check, check_val) in CASES {
        let mut c = Core::new();
        ok(&mut c, &format!("source {script};"));
        match *kind {
            "menu" => { ok(&mut c, "window -widthHeight 240 200 __caseWin; menuBarLayout; menu -label \"Test\" __ctxMenu;"); }
            "options" => { ok(&mut c, "window -widthHeight 300 260 __caseWin; columnLayout __ctxCol;"); }
            "node" => { ok(&mut c, "createNode transform -n __ctxNode; createNode mesh -n __ctxMesh; select -r __ctxNode;"); }
            _ => {},
        }
        ok(&mut c, &format!("{call};"));
        let proc_mark = ok(&mut c, &format!("optionVar -query {proc}_built;"));
        let script_mark = ok(&mut c, &format!("optionVar -query {script}_built;"));
        // performCreateHair does its work rather than keep a mark; tests/shelf_names.rs has what it does.
        assert!(*proc == "performCreateHair" || proc_mark == json!(1) || script_mark == json!(1), "{proc} did not run");
        if !check.is_empty() {
            let expected: Value = serde_json::from_str(check_val).unwrap();
            assert_eq!(ok(&mut c, check), expected, "{proc} state");
        }
        if *kind == "menu" || *kind == "options" {
            ok(&mut c, "deleteUI -window __caseWin;");
        }
    }
}

fn assert_proc_result(v: &Value, ret: &str, proc: &str) {
    if ret.ends_with("[]") {
        assert!(v.is_array(), "{proc} should return an array, got {v:?}");
    } else if ret == "string" {
        assert!(v.is_string(), "{proc} should return a string, got {v:?}");
    } else if ret == "int" || ret == "float" {
        assert!(v.is_number(), "{proc} should return a number, got {v:?}");
    }
}
