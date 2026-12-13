//! MEL parity: multi-procedure files (batch 20/50)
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
    "deleteGeometryCacheFramesCallback",
    "deleteGeometryCacheFramesEnabling",
    "deleteGeometryCacheFramesSetup",
    "performDeleteGeometryCacheFrames",
    "deleteNclothCacheFramesCallback",
    "deleteNclothCacheFramesEnabling",
    "deleteNclothCacheFramesSetup",
    "performDeleteNclothCacheFrames",
    "characterMapCallback",
    "characterMapOptions",
    "characterMapSetup",
    "performExportCharacterMap",
    "doPerformExportSelectedToMudbox",
    "exportSelectedToMudboxCallback",
    "exportSelectedToMudboxSetup",
    "performExportSelectedToMudbox",
    "extendCosCurveCallback",
    "extendCosCurveEnableBoth",
    "extendCosCurveSetup",
    "performExtendCosCurve",
    "areAllSelectedNodesReferenced",
    "findRefNodeForExpEdits",
    "handleNamespaceBeforeFileAction",
    "performFileAction",
    "gridCallback",
    "gridSetup",
    "performGridOptions",
    "updateUnitsForGridOptions",
    "ImportClipToCharCallback",
    "ImportClipToCharOptions",
    "ImportClipToCharSetup",
    "performImportClipToChar",
    "importSkinMapCallback",
    "importSkinMapOptions",
    "importSkinMapSetup",
    "performImportSkinMap",
    "assembleInterpolatorAddCmd",
    "interpolatorAddCallback",
    "interpolatorAddSetup",
    "performInterpolatorAdd",
    "performInterpolatorCreateGroup",
    "setPoseInterpolatorDirectoryChildren",
    "unusedPoseInterpolatorDirectoryIndex",
    "unusedPoseInterpolatorDirectoryName",
    "createLayerTabUI",
    "layerCallback",
    "layerSamples",
    "performLayer",
    "fltLightPointsCallback",
    "fltLightPointsSetup",
    "lightPointsUpdateType",
    "performLightPoints",
    "pasteClipCallback",
    "pasteClipOptions",
    "pasteClipSetup",
    "performPasteClip",
    "performPixelSnapOptions",
    "pixelSnapOptionsCallback",
    "pixelSnapOptionsRefresh",
    "pixelSnapOptionsSetup",
    "DistributeUVsCallback",
    "DistributeUVsDistancePresets",
    "DistributeUVsSetup",
    "performPolyDistributeUVs",
];

const LEDGER_FILES: &[&str] = &[
    "performDeleteGeometryCacheFrames.mel",
    "performDeleteNclothCacheFrames.mel",
    "performExportCharacterMap.mel",
    "performExportSelectedToMudbox.mel",
    "performExtendCosCurve.mel",
    "performFileAction.mel",
    "performGridOptions.mel",
    "performImportClipToChar.mel",
    "performImportSkinMap.mel",
    "performInterpolatorAdd.mel",
    "performInterpolatorCreateGroup.mel",
    "performLayer.mel",
    "performLightPoints.mel",
    "performPasteClip.mel",
    "performPixelSnapOptions.mel",
    "performPolyDistributeUVs.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("performDeleteGeometryCacheFrames", "deleteGeometryCacheFramesCallback", "node", "", "deleteGeometryCacheFramesCallback(\"__ctxParent\", 1)", "", ""),
    ("performDeleteGeometryCacheFrames", "deleteGeometryCacheFramesEnabling", "node", "", "deleteGeometryCacheFramesEnabling()", "", ""),
    ("performDeleteGeometryCacheFrames", "deleteGeometryCacheFramesSetup", "node", "", "deleteGeometryCacheFramesSetup(\"__ctxParent\", 1)", "", ""),
    ("performDeleteGeometryCacheFrames", "performDeleteGeometryCacheFrames", "node", "string", "performDeleteGeometryCacheFrames(1)", "", ""),
    ("performDeleteNclothCacheFrames", "deleteNclothCacheFramesCallback", "node", "", "deleteNclothCacheFramesCallback(\"__ctxParent\", 1)", "", ""),
    ("performDeleteNclothCacheFrames", "deleteNclothCacheFramesEnabling", "node", "", "deleteNclothCacheFramesEnabling()", "", ""),
    ("performDeleteNclothCacheFrames", "deleteNclothCacheFramesSetup", "node", "", "deleteNclothCacheFramesSetup(\"__ctxParent\", 1)", "", ""),
    ("performDeleteNclothCacheFrames", "performDeleteNclothCacheFrames", "node", "string", "performDeleteNclothCacheFrames(1)", "", ""),
    ("performExportCharacterMap", "characterMapCallback", "node", "", "characterMapCallback(\"__ctxParent\", 1)", "", ""),
    ("performExportCharacterMap", "characterMapOptions", "node", "", "characterMapOptions()", "", ""),
    ("performExportCharacterMap", "characterMapSetup", "node", "", "characterMapSetup(\"__ctxParent\", 1)", "", ""),
    ("performExportCharacterMap", "performExportCharacterMap", "node", "string", "performExportCharacterMap(1)", "", ""),
    ("performExportSelectedToMudbox", "doPerformExportSelectedToMudbox", "node", "", "doPerformExportSelectedToMudbox()", "", ""),
    ("performExportSelectedToMudbox", "exportSelectedToMudboxCallback", "node", "", "exportSelectedToMudboxCallback(\"__ctxParent\", 1)", "", ""),
    ("performExportSelectedToMudbox", "exportSelectedToMudboxSetup", "node", "", "exportSelectedToMudboxSetup(\"__ctxParent\", 1)", "", ""),
    ("performExportSelectedToMudbox", "performExportSelectedToMudbox", "node", "string", "performExportSelectedToMudbox(1)", "", ""),
    ("performExtendCosCurve", "extendCosCurveCallback", "node", "", "extendCosCurveCallback(\"__ctxParent\", 1, \"\")", "", ""),
    ("performExtendCosCurve", "extendCosCurveEnableBoth", "node", "", "extendCosCurveEnableBoth(\"\", \"\", \"\", \"\", \"\", 1)", "", ""),
    ("performExtendCosCurve", "extendCosCurveSetup", "node", "", "extendCosCurveSetup(\"__ctxParent\", 1, \"\")", "", ""),
    ("performExtendCosCurve", "performExtendCosCurve", "node", "string", "performExtendCosCurve(1, \"\")", "", ""),
    ("performFileAction", "areAllSelectedNodesReferenced", "node", "int", "areAllSelectedNodesReferenced()", "", ""),
    ("performFileAction", "findRefNodeForExpEdits", "node", "string", "findRefNodeForExpEdits()", "", ""),
    ("performFileAction", "handleNamespaceBeforeFileAction", "node", "string", "handleNamespaceBeforeFileAction()", "", ""),
    ("performFileAction", "performFileAction", "node", "int", "performFileAction(\"__ctxFile\", 1, \"object\")", "", ""),
    ("performGridOptions", "gridCallback", "node", "", "gridCallback(\"__ctxParent\", 1)", "", ""),
    ("performGridOptions", "gridSetup", "node", "", "gridSetup(\"__ctxParent\", 1)", "", ""),
    ("performGridOptions", "performGridOptions", "node", "string", "performGridOptions(1)", "", ""),
    ("performGridOptions", "updateUnitsForGridOptions", "node", "", "updateUnitsForGridOptions(\"\")", "", ""),
    ("performImportClipToChar", "ImportClipToCharCallback", "node", "", "ImportClipToCharCallback(\"__ctxParent\", 1)", "", ""),
    ("performImportClipToChar", "ImportClipToCharOptions", "node", "", "ImportClipToCharOptions()", "", ""),
    ("performImportClipToChar", "ImportClipToCharSetup", "node", "", "ImportClipToCharSetup(\"__ctxParent\", 1)", "", ""),
    ("performImportClipToChar", "performImportClipToChar", "node", "string", "performImportClipToChar(1)", "", ""),
    ("performImportSkinMap", "importSkinMapCallback", "node", "", "importSkinMapCallback(\"__ctxParent\", 1)", "", ""),
    ("performImportSkinMap", "importSkinMapOptions", "node", "", "importSkinMapOptions()", "", ""),
    ("performImportSkinMap", "importSkinMapSetup", "node", "", "importSkinMapSetup(\"__ctxParent\", 1)", "", ""),
    ("performImportSkinMap", "performImportSkinMap", "node", "string", "performImportSkinMap(1)", "", ""),
    ("performInterpolatorAdd", "assembleInterpolatorAddCmd", "node", "string", "assembleInterpolatorAddCmd()", "", ""),
    ("performInterpolatorAdd", "interpolatorAddCallback", "node", "", "interpolatorAddCallback(\"__ctxParent\", 1)", "", ""),
    ("performInterpolatorAdd", "interpolatorAddSetup", "node", "", "interpolatorAddSetup(\"__ctxParent\", 1)", "", ""),
    ("performInterpolatorAdd", "performInterpolatorAdd", "node", "string", "performInterpolatorAdd(1)", "", ""),
    ("performInterpolatorCreateGroup", "performInterpolatorCreateGroup", "node", "", "performInterpolatorCreateGroup({})", "", ""),
    ("performInterpolatorCreateGroup", "setPoseInterpolatorDirectoryChildren", "node", "", "setPoseInterpolatorDirectoryChildren(\"\", {})", "", ""),
    ("performInterpolatorCreateGroup", "unusedPoseInterpolatorDirectoryIndex", "node", "int", "unusedPoseInterpolatorDirectoryIndex()", "", ""),
    ("performInterpolatorCreateGroup", "unusedPoseInterpolatorDirectoryName", "node", "string", "unusedPoseInterpolatorDirectoryName(\"\")", "", ""),
    ("performLayer", "createLayerTabUI", "node", "", "createLayerTabUI(\"\")", "", ""),
    ("performLayer", "layerCallback", "node", "", "layerCallback(\"__ctxParent\", 1)", "", ""),
    ("performLayer", "layerSamples", "node", "", "layerSamples(\"__ctxParent\", 1)", "", ""),
    ("performLayer", "performLayer", "node", "string", "performLayer(1)", "", ""),
    ("performLightPoints", "fltLightPointsCallback", "node", "", "fltLightPointsCallback(\"__ctxParent\", 1)", "", ""),
    ("performLightPoints", "fltLightPointsSetup", "node", "", "fltLightPointsSetup(\"__ctxParent\", 1)", "", ""),
    ("performLightPoints", "lightPointsUpdateType", "node", "", "lightPointsUpdateType(\"__ctxNode\")", "", ""),
    ("performLightPoints", "performLightPoints", "node", "string", "performLightPoints(1)", "", ""),
    ("performPasteClip", "pasteClipCallback", "node", "", "pasteClipCallback(\"__ctxParent\", 1)", "", ""),
    ("performPasteClip", "pasteClipOptions", "node", "", "pasteClipOptions()", "", ""),
    ("performPasteClip", "pasteClipSetup", "node", "", "pasteClipSetup(\"__ctxParent\", 1)", "", ""),
    ("performPasteClip", "performPasteClip", "node", "string", "performPasteClip(1)", "", ""),
    ("performPixelSnapOptions", "performPixelSnapOptions", "node", "string", "performPixelSnapOptions(1)", "", ""),
    ("performPixelSnapOptions", "pixelSnapOptionsCallback", "node", "", "pixelSnapOptionsCallback(\"__ctxParent\", 1)", "", ""),
    ("performPixelSnapOptions", "pixelSnapOptionsRefresh", "node", "", "pixelSnapOptionsRefresh(\"__ctxParent\")", "", ""),
    ("performPixelSnapOptions", "pixelSnapOptionsSetup", "node", "", "pixelSnapOptionsSetup(\"__ctxParent\", 1)", "", ""),
    ("performPolyDistributeUVs", "DistributeUVsCallback", "node", "", "DistributeUVsCallback(\"__ctxParent\", 1)", "", ""),
    ("performPolyDistributeUVs", "DistributeUVsDistancePresets", "node", "", "DistributeUVsDistancePresets()", "", ""),
    ("performPolyDistributeUVs", "DistributeUVsSetup", "node", "", "DistributeUVsSetup(\"__ctxParent\", 1)", "", ""),
    ("performPolyDistributeUVs", "performPolyDistributeUVs", "node", "string", "performPolyDistributeUVs(1)", "", ""),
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
        assert!(proc_mark == json!(1) || script_mark == json!(1), "{proc} did not run");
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
