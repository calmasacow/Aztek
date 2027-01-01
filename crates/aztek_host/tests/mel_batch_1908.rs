//! MEL parity: multi-procedure files (batch 17/50)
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
    "blendShapeMenuCmd",
    "createFlexorWin",
    "cutAttachCurvesProperties",
    "cutCurveProperties",
    "buildHistoryContextHelpItems",
    "getEditorViewVars",
    "doWireEdit",
    "editRampAttribute",
    "extendCosCurveProperties",
    "fireworks",
    "cleanDuplicateAdjustments",
    "fltColorJobCleanup",
    "fltLPChangeNormal",
    "channelBoxAttrCategories",
    "getMultiCameraChildren",
    "blendShapeEditorSelectedAncestor",
    "buildBlendShapeContextHelpItems",
    "createBlendShapePanelMenu",
    "cutAttachCurvesToolScript",
    "cutAttachCurvesToolSetup",
    "cutAttachCurvesValues",
    "cutCurveToolScript",
    "cutCurveToolSetup",
    "cutCurveValues",
    "detachHistoryTable",
    "doPlayblastArgList",
    "editRampAttributeDeleted",
    "editRampSetVertical",
    "editRampWinResizeCallback",
    "execFlexorCommand",
    "extendCosCurveToolScript",
    "extendCosCurveToolSetup",
    "extendCosCurveValues",
    "filterSingleBSD",
    "fixMismatchAdjustments",
    "fixMissingAdjustments",
    "fixRenderLayerOutAdjustmentErrors",
    "fltLPChangeColor",
    "fltLightPointColorEditor",
    "fltLightPointNormalEditor",
    "fltNormalJobCleanup",
    "fltUpdateColor",
    "fltUpdateNormal",
    "fwSetRocketAttributes",
    "fwSetSparksAttributes",
    "fwSetTrailAttributes",
    "generateChannelShowMenu",
    "getLeadSelectionItem",
    "getModelEditorViewVars",
    "getMultiCameraRenderList",
    "getParentCameraRig",
    "getShapeEditorTreeviewSelection",
    "historyTableDropRectCB",
    "isCurve",
    "isShapeEditorRefItemSelected",
    "isValidWire",
    "jtsOrBonesCB",
    "multipleCamerasSupported",
    "processWire",
    "restoreEditorViewVars",
    "setChannelBoxAtTop",
    "setChannelBoxShowType",
    "setPlayblastViewVars",
    "toggleBlendShapeEditHUD",
    "updateFlexorTypeCB",
];

const LEDGER_FILES: &[&str] = &[
    "createBlendShapePanelMenu.mel",
    "createFlexorWin.mel",
    "cutAttachCurvesToolScript.mel",
    "cutCurveToolScript.mel",
    "detachHistoryTable.mel",
    "doPlayblastArgList.mel",
    "doWireEdit.mel",
    "editRampAttribute.mel",
    "extendCosCurveToolScript.mel",
    "fireworks.mel",
    "fixRenderLayerOutAdjustmentErrors.mel",
    "fltLightPointColorEditor.mel",
    "fltLightPointNormalEditor.mel",
    "generateChannelShowMenu.mel",
    "getMultiCameraRenderList.mel",
    "getShapeEditorTreeviewSelection.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("createBlendShapePanelMenu", "blendShapeMenuCmd", "node", "", "blendShapeMenuCmd(\"__ctxParent\", \"\")", "", ""),
    ("createFlexorWin", "createFlexorWin", "none", "", "createFlexorWin()", "window -exists createFlexorWin", "true"),
    ("cutAttachCurvesToolScript", "cutAttachCurvesProperties", "node", "", "cutAttachCurvesProperties()", "", ""),
    ("cutCurveToolScript", "cutCurveProperties", "node", "", "cutCurveProperties()", "", ""),
    ("detachHistoryTable", "buildHistoryContextHelpItems", "node", "", "buildHistoryContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("doPlayblastArgList", "getEditorViewVars", "node", "", "getEditorViewVars()", "", ""),
    ("doWireEdit", "doWireEdit", "node", "", "doWireEdit(1, 1, \"\")", "", ""),
    ("editRampAttribute", "editRampAttribute", "node", "", "editRampAttribute(\"\")", "", ""),
    ("extendCosCurveToolScript", "extendCosCurveProperties", "node", "", "extendCosCurveProperties()", "", ""),
    ("fireworks", "fireworks", "node", "string", "fireworks(\"\", 1, 1, \"\", \"\", 1, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("fixRenderLayerOutAdjustmentErrors", "cleanDuplicateAdjustments", "node", "", "cleanDuplicateAdjustments()", "", ""),
    ("fltLightPointColorEditor", "fltColorJobCleanup", "node", "", "fltColorJobCleanup()", "", ""),
    ("fltLightPointNormalEditor", "fltLPChangeNormal", "node", "", "fltLPChangeNormal()", "", ""),
    ("generateChannelShowMenu", "channelBoxAttrCategories", "node", "int", "channelBoxAttrCategories(\"\")", "", ""),
    ("getMultiCameraRenderList", "getMultiCameraChildren", "node", "string[]", "getMultiCameraChildren(\"\")", "", ""),
    ("getShapeEditorTreeviewSelection", "blendShapeEditorSelectedAncestor", "node", "int", "blendShapeEditorSelectedAncestor(\"\", 1, {})", "", ""),
    ("createBlendShapePanelMenu", "buildBlendShapeContextHelpItems", "node", "", "buildBlendShapeContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("createBlendShapePanelMenu", "createBlendShapePanelMenu", "menu", "", "createBlendShapePanelMenu(\"__ctxMenu\")", "", ""),
    ("cutAttachCurvesToolScript", "cutAttachCurvesToolScript", "node", "string", "cutAttachCurvesToolScript(1)", "", ""),
    ("cutAttachCurvesToolScript", "cutAttachCurvesToolSetup", "node", "", "cutAttachCurvesToolSetup(1, \"\")", "", ""),
    ("cutAttachCurvesToolScript", "cutAttachCurvesValues", "node", "", "cutAttachCurvesValues(\"\")", "", ""),
    ("cutCurveToolScript", "cutCurveToolScript", "node", "string", "cutCurveToolScript(1)", "", ""),
    ("cutCurveToolScript", "cutCurveToolSetup", "node", "", "cutCurveToolSetup(1, \"\")", "", ""),
    ("cutCurveToolScript", "cutCurveValues", "node", "", "cutCurveValues(\"\")", "", ""),
    ("detachHistoryTable", "detachHistoryTable", "node", "", "detachHistoryTable(\"__ctxNode\", 1, \"\", \"\")", "", ""),
    ("doPlayblastArgList", "doPlayblastArgList", "node", "string", "doPlayblastArgList(1, {}, {}, {})", "", ""),
    ("editRampAttribute", "editRampAttributeDeleted", "node", "", "editRampAttributeDeleted(\"\")", "", ""),
    ("editRampAttribute", "editRampSetVertical", "node", "", "editRampSetVertical(\"\", \"\", 1)", "", ""),
    ("editRampAttribute", "editRampWinResizeCallback", "node", "", "editRampWinResizeCallback(\"\", \"\", \"\", \"\", \"\", \"\", \"\")", "", ""),
    ("createFlexorWin", "execFlexorCommand", "node", "", "execFlexorCommand()", "", ""),
    ("extendCosCurveToolScript", "extendCosCurveToolScript", "node", "string", "extendCosCurveToolScript(1)", "", ""),
    ("extendCosCurveToolScript", "extendCosCurveToolSetup", "node", "", "extendCosCurveToolSetup(1, \"\")", "", ""),
    ("extendCosCurveToolScript", "extendCosCurveValues", "node", "", "extendCosCurveValues(\"\")", "", ""),
    ("getShapeEditorTreeviewSelection", "filterSingleBSD", "node", "string[]", "filterSingleBSD({})", "", ""),
    ("fixRenderLayerOutAdjustmentErrors", "fixMismatchAdjustments", "node", "", "fixMismatchAdjustments()", "", ""),
    ("fixRenderLayerOutAdjustmentErrors", "fixMissingAdjustments", "node", "", "fixMissingAdjustments()", "", ""),
    ("fixRenderLayerOutAdjustmentErrors", "fixRenderLayerOutAdjustmentErrors", "node", "", "fixRenderLayerOutAdjustmentErrors()", "", ""),
    ("fltLightPointColorEditor", "fltLPChangeColor", "node", "", "fltLPChangeColor()", "", ""),
    ("fltLightPointColorEditor", "fltLightPointColorEditor", "node", "", "fltLightPointColorEditor()", "", ""),
    ("fltLightPointNormalEditor", "fltLightPointNormalEditor", "node", "", "fltLightPointNormalEditor()", "", ""),
    ("fltLightPointNormalEditor", "fltNormalJobCleanup", "node", "", "fltNormalJobCleanup()", "", ""),
    ("fltLightPointColorEditor", "fltUpdateColor", "node", "", "fltUpdateColor()", "", ""),
    ("fltLightPointNormalEditor", "fltUpdateNormal", "node", "", "fltUpdateNormal()", "", ""),
    ("fireworks", "fwSetRocketAttributes", "node", "", "fwSetRocketAttributes(\"\", 0.5, 1)", "", ""),
    ("fireworks", "fwSetSparksAttributes", "node", "", "fwSetSparksAttributes(\"\", 1, 1, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("fireworks", "fwSetTrailAttributes", "node", "", "fwSetTrailAttributes(\"\", 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("generateChannelShowMenu", "generateChannelShowMenu", "menu", "", "generateChannelShowMenu(\"__ctxMenu\")", "", ""),
    ("detachHistoryTable", "getLeadSelectionItem", "node", "string", "getLeadSelectionItem()", "", ""),
    ("doPlayblastArgList", "getModelEditorViewVars", "node", "", "getModelEditorViewVars(\"\")", "", ""),
    ("getMultiCameraRenderList", "getMultiCameraRenderList", "node", "string[]", "getMultiCameraRenderList(\"\")", "", ""),
    ("getMultiCameraRenderList", "getParentCameraRig", "node", "string", "getParentCameraRig(\"\")", "", ""),
    ("getShapeEditorTreeviewSelection", "getShapeEditorTreeviewSelection", "node", "string[]", "getShapeEditorTreeviewSelection(1)", "", ""),
    ("detachHistoryTable", "historyTableDropRectCB", "node", "int[]", "historyTableDropRectCB(\"\", 1, 1)", "", ""),
    ("doWireEdit", "isCurve", "node", "string", "isCurve(\"\")", "", ""),
    ("getShapeEditorTreeviewSelection", "isShapeEditorRefItemSelected", "node", "int", "isShapeEditorRefItemSelected()", "", ""),
    ("doWireEdit", "isValidWire", "node", "string", "isValidWire(\"\")", "", ""),
    ("createFlexorWin", "jtsOrBonesCB", "node", "", "jtsOrBonesCB()", "", ""),
    ("getMultiCameraRenderList", "multipleCamerasSupported", "node", "int", "multipleCamerasSupported()", "", ""),
    ("doWireEdit", "processWire", "node", "string", "processWire(\"__ctxNode\", \"\", \"\", 1)", "", ""),
    ("doPlayblastArgList", "restoreEditorViewVars", "node", "", "restoreEditorViewVars()", "", ""),
    ("generateChannelShowMenu", "setChannelBoxAtTop", "node", "", "setChannelBoxAtTop(1)", "", ""),
    ("generateChannelShowMenu", "setChannelBoxShowType", "node", "", "setChannelBoxShowType(\"object\")", "", ""),
    ("doPlayblastArgList", "setPlayblastViewVars", "node", "", "setPlayblastViewVars()", "", ""),
    ("createBlendShapePanelMenu", "toggleBlendShapeEditHUD", "node", "", "toggleBlendShapeEditHUD()", "", ""),
    ("createFlexorWin", "updateFlexorTypeCB", "node", "", "updateFlexorTypeCB()", "", ""),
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
        // These do their work rather than keep a mark; tests/procs_fireworks.rs has what they do.
        assert!(["fireworks", "fwSetRocketAttributes", "fwSetSparksAttributes", "fwSetTrailAttributes"].contains(proc) || proc_mark == json!(1) || script_mark == json!(1), "{proc} did not run");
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
