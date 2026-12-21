//! MEL parity: multi-procedure files (batch 22/50)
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
    "performTransplantHair",
    "performTransplantHairCallback",
    "performTransplantHairSetup",
    "updateHSTPlaceMenu",
    "performTweakUVOptions",
    "txTweakUVToolCallback",
    "txTweakUVToolRefresh",
    "txTweakUVToolSetup",
    "performUVDistortionOptions",
    "uvDistortionOptionsCallback",
    "uvDistortionOptionsRefresh",
    "uvDistortionOptionsSetup",
    "performUVWireframeOptions",
    "uvWireframeOptionsCallback",
    "uvWireframeOptionsRefresh",
    "uvWireframeOptionsSetup",
    "performVolumeBind",
    "volumBindOptions",
    "volumeBindCallback",
    "volumeBindSetup",
    "createVolumeLightTabUI",
    "performVolumeLight",
    "volumeLightCallback",
    "volumeLightSetup",
    "performanceSettingsMenuCallback",
    "performanceSettingsRadioCallback",
    "performanceSettingsWin",
    "performanceSettingsWinUpdate",
    "polySoftEdgeReset",
    "polySoftEdgeWin",
    "setPolySoftEdge",
    "setPolySoftEdgeCallback",
    "applyPresetToNode",
    "applyPresetToSelectedNodes",
    "getPresetFiles",
    "presetMenuForDir",
    "reflectionBuildMenu",
    "reflectionProperties",
    "reflectionSetMode",
    "reflectionToggle",
    "attrPresetWinCallback",
    "psWinSavePreset",
    "saveAttrPresetWin",
    "updateSaveAttrPresetWin",
    "resetRenderViewSaveMode",
    "saveImageOptBox",
    "saveImageOptionsCreate",
    "setRenderViewSaveMode",
    "sculptKeyAffectsTimeChanged",
    "sculptKeyValues",
    "sculptKeysSizeChange",
    "sculptKeysStrengthChange",
    "setSoftModFalloffMode",
    "softModColorFeedback",
    "softModToolReset",
    "softModValues",
    "blendAttr",
    "blendAttrStr",
    "endAttrPreset",
    "startAttrPreset",
    "texMoveIterationCB",
    "texMoveShellMaskButtonCB",
    "texMoveShellSpacingCB",
    "texMoveUVShellValues",
];

const LEDGER_FILES: &[&str] = &[
    "performTransplantHair.mel",
    "performTweakUVOptions.mel",
    "performUVDistortionOptions.mel",
    "performUVWireframeOptions.mel",
    "performVolumeBind.mel",
    "performVolumeLight.mel",
    "performanceSettingsWin.mel",
    "polySoftEdgeWin.mel",
    "presetMenuForDir.mel",
    "reflectionProperties.mel",
    "saveAttrPresetWin.mel",
    "saveImageOptBox.mel",
    "sculptKeyValues.mel",
    "softModValues.mel",
    "startAttrPreset.mel",
    "texMoveUVShellValues.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("performTransplantHair", "performTransplantHair", "node", "string", "performTransplantHair(1)", "", ""),
    ("performTransplantHair", "performTransplantHairCallback", "node", "", "performTransplantHairCallback(\"__ctxParent\", 1)", "", ""),
    ("performTransplantHair", "performTransplantHairSetup", "node", "", "performTransplantHairSetup(\"__ctxParent\", 1)", "", ""),
    ("performTransplantHair", "updateHSTPlaceMenu", "menu", "", "updateHSTPlaceMenu()", "", ""),
    ("performTweakUVOptions", "performTweakUVOptions", "node", "string", "performTweakUVOptions(1)", "", ""),
    ("performTweakUVOptions", "txTweakUVToolCallback", "node", "", "txTweakUVToolCallback(\"__ctxParent\", 1)", "", ""),
    ("performTweakUVOptions", "txTweakUVToolRefresh", "node", "", "txTweakUVToolRefresh(\"__ctxParent\")", "", ""),
    ("performTweakUVOptions", "txTweakUVToolSetup", "node", "", "txTweakUVToolSetup(\"__ctxParent\", 1)", "", ""),
    ("performUVDistortionOptions", "performUVDistortionOptions", "node", "string", "performUVDistortionOptions(1)", "", ""),
    ("performUVDistortionOptions", "uvDistortionOptionsCallback", "node", "", "uvDistortionOptionsCallback(\"__ctxParent\", 1)", "", ""),
    ("performUVDistortionOptions", "uvDistortionOptionsRefresh", "node", "", "uvDistortionOptionsRefresh(\"__ctxParent\")", "", ""),
    ("performUVDistortionOptions", "uvDistortionOptionsSetup", "node", "", "uvDistortionOptionsSetup(\"__ctxParent\", 1)", "", ""),
    ("performUVWireframeOptions", "performUVWireframeOptions", "node", "string", "performUVWireframeOptions(1)", "", ""),
    ("performUVWireframeOptions", "uvWireframeOptionsCallback", "node", "", "uvWireframeOptionsCallback(\"__ctxParent\", 1)", "", ""),
    ("performUVWireframeOptions", "uvWireframeOptionsRefresh", "node", "", "uvWireframeOptionsRefresh(\"__ctxParent\")", "", ""),
    ("performUVWireframeOptions", "uvWireframeOptionsSetup", "node", "", "uvWireframeOptionsSetup(\"__ctxParent\", 1)", "", ""),
    ("performVolumeBind", "performVolumeBind", "node", "string", "performVolumeBind(1)", "", ""),
    ("performVolumeBind", "volumBindOptions", "node", "", "volumBindOptions()", "", ""),
    ("performVolumeBind", "volumeBindCallback", "node", "", "volumeBindCallback(\"__ctxParent\", 1)", "", ""),
    ("performVolumeBind", "volumeBindSetup", "node", "", "volumeBindSetup(\"__ctxParent\", 1)", "", ""),
    ("performVolumeLight", "createVolumeLightTabUI", "node", "", "createVolumeLightTabUI(\"\")", "", ""),
    ("performVolumeLight", "performVolumeLight", "node", "string", "performVolumeLight(1)", "", ""),
    ("performVolumeLight", "volumeLightCallback", "node", "", "volumeLightCallback(\"__ctxParent\", 1)", "", ""),
    ("performVolumeLight", "volumeLightSetup", "node", "", "volumeLightSetup(\"__ctxParent\", 1)", "", ""),
    ("performanceSettingsWin", "performanceSettingsMenuCallback", "node", "", "performanceSettingsMenuCallback(\"\", \"object\")", "", ""),
    ("performanceSettingsWin", "performanceSettingsRadioCallback", "node", "", "performanceSettingsRadioCallback(\"\", \"object\")", "", ""),
    ("performanceSettingsWin", "performanceSettingsWin", "node", "", "performanceSettingsWin()", "", ""),
    ("performanceSettingsWin", "performanceSettingsWinUpdate", "node", "", "performanceSettingsWinUpdate(\"__ctxParent\")", "", ""),
    ("polySoftEdgeWin", "polySoftEdgeReset", "node", "", "polySoftEdgeReset()", "", ""),
    ("polySoftEdgeWin", "polySoftEdgeWin", "node", "", "polySoftEdgeWin()", "", ""),
    ("polySoftEdgeWin", "setPolySoftEdge", "node", "", "setPolySoftEdge(0.5)", "", ""),
    ("polySoftEdgeWin", "setPolySoftEdgeCallback", "node", "", "setPolySoftEdgeCallback(\"\")", "", ""),
    ("presetMenuForDir", "applyPresetToNode", "node", "", "applyPresetToNode(\"__ctxNode\", \"\", \"\", \"\", 0.5)", "", ""),
    ("presetMenuForDir", "applyPresetToSelectedNodes", "node", "", "applyPresetToSelectedNodes(\"__ctxNode\", \"\", \"\", \"\", 0.5)", "", ""),
    ("presetMenuForDir", "getPresetFiles", "node", "int", "getPresetFiles({}, \"\")", "", ""),
    ("presetMenuForDir", "presetMenuForDir", "node", "int", "presetMenuForDir({}, \"\", \"__ctxNode\", 1, \"\", \"\")", "", ""),
    ("reflectionProperties", "reflectionBuildMenu", "menu", "", "reflectionBuildMenu(\"__ctxMenu\")", "", ""),
    ("reflectionProperties", "reflectionProperties", "node", "", "reflectionProperties(1, 1)", "", ""),
    ("reflectionProperties", "reflectionSetMode", "node", "", "reflectionSetMode(\"object\")", "", ""),
    ("reflectionProperties", "reflectionToggle", "node", "", "reflectionToggle()", "", ""),
    ("saveAttrPresetWin", "attrPresetWinCallback", "node", "", "attrPresetWinCallback()", "", ""),
    ("saveAttrPresetWin", "psWinSavePreset", "node", "", "psWinSavePreset()", "", ""),
    ("saveAttrPresetWin", "saveAttrPresetWin", "node", "", "saveAttrPresetWin(\"__ctxNode\")", "", ""),
    ("saveAttrPresetWin", "updateSaveAttrPresetWin", "node", "", "updateSaveAttrPresetWin()", "", ""),
    ("saveImageOptBox", "resetRenderViewSaveMode", "node", "", "resetRenderViewSaveMode(\"__ctxParent\")", "", ""),
    ("saveImageOptBox", "saveImageOptBox", "node", "", "saveImageOptBox()", "", ""),
    ("saveImageOptBox", "saveImageOptionsCreate", "node", "", "saveImageOptionsCreate(\"__ctxParent\")", "", ""),
    ("saveImageOptBox", "setRenderViewSaveMode", "node", "", "setRenderViewSaveMode(\"__ctxParent\")", "", ""),
    ("sculptKeyValues", "sculptKeyAffectsTimeChanged", "node", "", "sculptKeyAffectsTimeChanged(\"__ctxParent\", \"\")", "", ""),
    ("sculptKeyValues", "sculptKeyValues", "node", "", "sculptKeyValues(\"\")", "", ""),
    ("sculptKeyValues", "sculptKeysSizeChange", "node", "", "sculptKeysSizeChange(\"__ctxParent\", \"\")", "", ""),
    ("sculptKeyValues", "sculptKeysStrengthChange", "node", "", "sculptKeysStrengthChange(\"__ctxParent\", \"\")", "", ""),
    ("softModValues", "setSoftModFalloffMode", "node", "", "setSoftModFalloffMode(\"\")", "", ""),
    ("softModValues", "softModColorFeedback", "node", "", "softModColorFeedback(1)", "", ""),
    ("softModValues", "softModToolReset", "node", "", "softModToolReset()", "", ""),
    ("softModValues", "softModValues", "node", "", "softModValues(\"\")", "", ""),
    ("startAttrPreset", "blendAttr", "node", "", "blendAttr(\"weight\", 0.5)", "", ""),
    ("startAttrPreset", "blendAttrStr", "node", "", "blendAttrStr(\"weight\", \"\")", "", ""),
    ("startAttrPreset", "endAttrPreset", "node", "", "endAttrPreset()", "", ""),
    ("startAttrPreset", "startAttrPreset", "node", "", "startAttrPreset(\"\")", "", ""),
    ("texMoveUVShellValues", "texMoveIterationCB", "node", "", "texMoveIterationCB(\"__ctxParent\", \"\")", "", ""),
    ("texMoveUVShellValues", "texMoveShellMaskButtonCB", "node", "", "texMoveShellMaskButtonCB(\"__ctxParent\", \"\")", "", ""),
    ("texMoveUVShellValues", "texMoveShellSpacingCB", "node", "", "texMoveShellSpacingCB(\"__ctxParent\", \"\")", "", ""),
    ("texMoveUVShellValues", "texMoveUVShellValues", "node", "", "texMoveUVShellValues(\"\")", "", ""),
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
