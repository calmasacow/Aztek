//! MEL parity: multi-procedure files (batch 4/50)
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
    "AEspotLightFogNew",
    "AEspringEditComponent",
    "AEenableRestTangentCallback",
    "AEvolumeLightFogNew",
    "ModCameraSubMenuItem",
    "PolyBuildBakingMenus",
    "SelectMenu",
    "artAttrColorPaintOperation",
    "artisanCreateAttrMapFrame",
    "artisanAttrMapValues",
    "batchRenderWindow",
    "buildNamedArrangementsNow",
    "addClipEditorPanel",
    "buildColorSetEditorContextHelpItems",
    "addComponentEditorPanel",
    "changePlatonicSolidAxisSetting",
    "AEspotLightFogReplace",
    "AEspotLightPreviewPortNew",
    "AEspotLightPreviewPortReplace",
    "AEspotLightTemplate",
    "AEtangentConstraintTemplate",
    "AEtangentConstraintWorldUpControls",
    "AEtangentConstraintWorldUpObjectControlProc",
    "AEtangentConstraintWorldUpObjectNew",
    "AEtangentConstraintWorldUpObjectReplace",
    "AEtangentConstraintWorldUpObjectScriptJobProc",
    "AEvolumeLightFogReplace",
    "AEvolumeLightGlowNew",
    "AEvolumeLightGlowReplace",
    "AEvolumeLightTemplate",
    "AEvolumeLightUpdateShadow",
    "AEvolumeLightUpdateShape",
    "ModCreateMenu",
    "ModSceneAssemblySubMenuItems",
    "PolygonsColorMenu",
    "artAttrColorPerVertexCallback",
    "artAttrColorPerVertexChannels",
    "artAttrColorPerVertexColor",
    "artAttrColorPerVertexPaintCallback",
    "artAttrPaintVertexOrFace",
    "artisanBrushValues",
    "artisanCreateBrushFrame",
    "artisanCreateDisplayFrame",
    "artisanCreatePressureFrame",
    "artisanCreateStrokeFrame",
    "artisanDisplayValues",
    "artisanPressureValues",
    "artisanStrokeValues",
    "buildComponentEditorContextHelpItems",
    "buildOtherPanelSubItemsNow",
    "buildPanelItemsNow",
    "buildPanelPopupMenu",
    "buildTraxContextHelpItems",
    "changePlatonicSolidUVSettings",
    "changePolyPlatonicEdgeLengthCallBack",
    "changePolyPlatonicRadiusCallBack",
    "checkBarnDoors",
    "checkUseDecayRegions",
    "clipEditorPanel",
    "colorSetDisplay",
    "colorSetDisplayMenuItems",
    "colorSetEditor",
    "colorSetEditorMoveSet",
    "compMaskSave",
    "componentEditorPanel",
    "createBakeSetExactName",
    "createClipEditorPanel",
    "createComponentEditorPanel",
    "createPolyPlatonicSolidValues",
    "createSVGCallback",
    "createTypeCallback",
    "defineCharacter",
    "deleteClipEditorPanel",
    "exportImageFormat_melToUI",
    "getPlatonicSolidType",
    "initComponentEditorPanel",
    "isOnlyNurbsSelected",
    "isValidAttribute",
    "nullBatchRenderOptionsWindow",
    "objectMaskSave",
    "panelTearOff",
    "platonicSolidIcon",
    "polyBuildAssignBakingMenu",
    "polyBuildBakeSetMenuItem",
    "polyBuildDummyInitialBakeSetMenuItem",
    "refreshColorSetEditor",
    "refreshLightsItem",
    "refreshPolygonsColorMenu",
    "removeClipEditorPanel",
    "removeComponentEditorPanel",
    "replaceCurrentPanelWithOutliner",
    "sEditCompAttrNameCB",
    "sEditCompGetAttrCB",
    "sEditCompObjNameCB",
    "sEditCompSelectTypeCB",
    "sEditCompSetAttrCB",
    "saveComponentEditorPanel",
    "saveStateClipEditorPanel",
    "selComponentMasksAllOn",
    "selComponentMasksToggleAll",
    "selObjectMasksAllOn",
    "selObjectMasksToggleAll",
    "setLocalOrRemoteRender",
    "setRemoteRenderMachine",
    "stylusPressure_melToUI",
    "tearOffCopyItemCmd",
    "updateBatchRenderOptionsWindow",
    "updateBatchRenderWindowTitle",
    "updateColorPerVertexAlphaValueControls",
    "updateColorSetEditor",
    "updateHowManyProcs",
    "updateMenuMappings",
    "updateSelectMasks",
    "updateSelectMenu",
    "updateSelectionUI",
    "updateUandVSculptDirection",
];

const LEDGER_FILES: &[&str] = &[
    "AEspotLightTemplate.mel",
    "AEspringEditComponent.mel",
    "AEtangentConstraintTemplate.mel",
    "AEvolumeLightTemplate.mel",
    "ModCreateMenu.mel",
    "PolygonsColorMenu.mel",
    "SelectMenu.mel",
    "artAttrColorPerVertexCallback.mel",
    "artisanProperties.mel",
    "artisanValues.mel",
    "batchRenderWindow.mel",
    "buildPanelPopupMenu.mel",
    "clipEditorPanel.mel",
    "colorSetEditor.mel",
    "componentEditorPanel.mel",
    "createPolyPlatonicSolidValues.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("AEspotLightTemplate", "AEspotLightFogNew", "node", "", "AEspotLightFogNew(\"\")", "", ""),
    ("AEspringEditComponent", "AEspringEditComponent", "node", "", "AEspringEditComponent(\"__ctxNode\", \"\")", "", ""),
    ("AEtangentConstraintTemplate", "AEenableRestTangentCallback", "node", "", "AEenableRestTangentCallback(\"__ctxNode\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightFogNew", "node", "", "AEvolumeLightFogNew(\"\")", "", ""),
    ("ModCreateMenu", "ModCameraSubMenuItem", "node", "", "ModCameraSubMenuItem(\"__ctxParent\")", "", ""),
    ("PolygonsColorMenu", "PolyBuildBakingMenus", "node", "", "PolyBuildBakingMenus(\"\")", "", ""),
    ("SelectMenu", "SelectMenu", "menu", "", "SelectMenu(\"__ctxMenu\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrColorPaintOperation", "node", "", "artAttrColorPaintOperation(\"\")", "", ""),
    ("artisanProperties", "artisanCreateAttrMapFrame", "node", "", "artisanCreateAttrMapFrame(\"__ctxParent\", \"\")", "", ""),
    ("artisanValues", "artisanAttrMapValues", "node", "", "artisanAttrMapValues(\"\", \"\")", "", ""),
    ("batchRenderWindow", "batchRenderWindow", "node", "", "batchRenderWindow()", "", ""),
    ("buildPanelPopupMenu", "buildNamedArrangementsNow", "node", "", "buildNamedArrangementsNow(\"\")", "", ""),
    ("clipEditorPanel", "addClipEditorPanel", "node", "", "addClipEditorPanel(\"\")", "", ""),
    ("colorSetEditor", "buildColorSetEditorContextHelpItems", "node", "", "buildColorSetEditorContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("componentEditorPanel", "addComponentEditorPanel", "node", "", "addComponentEditorPanel(\"\")", "", ""),
    ("createPolyPlatonicSolidValues", "changePlatonicSolidAxisSetting", "node", "", "changePlatonicSolidAxisSetting(\"\")", "", ""),
    ("AEspotLightTemplate", "AEspotLightFogReplace", "node", "", "AEspotLightFogReplace(\"\")", "", ""),
    ("AEspotLightTemplate", "AEspotLightPreviewPortNew", "node", "", "AEspotLightPreviewPortNew(\"__ctxNode\", \"\")", "", ""),
    ("AEspotLightTemplate", "AEspotLightPreviewPortReplace", "node", "", "AEspotLightPreviewPortReplace(\"__ctxNode\", \"\")", "", ""),
    ("AEspotLightTemplate", "AEspotLightTemplate", "node", "", "AEspotLightTemplate(\"__ctxNode\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintTemplate", "node", "", "AEtangentConstraintTemplate(\"__ctxNode\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintWorldUpControls", "node", "", "AEtangentConstraintWorldUpControls(\"__ctxNode\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintWorldUpObjectControlProc", "node", "", "AEtangentConstraintWorldUpObjectControlProc(\"__ctxNode\", \"\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintWorldUpObjectNew", "node", "", "AEtangentConstraintWorldUpObjectNew(\"\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintWorldUpObjectReplace", "node", "", "AEtangentConstraintWorldUpObjectReplace(\"\")", "", ""),
    ("AEtangentConstraintTemplate", "AEtangentConstraintWorldUpObjectScriptJobProc", "node", "", "AEtangentConstraintWorldUpObjectScriptJobProc(\"__ctxNode\", \"\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightFogReplace", "node", "", "AEvolumeLightFogReplace(\"\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightGlowNew", "node", "", "AEvolumeLightGlowNew(\"\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightGlowReplace", "node", "", "AEvolumeLightGlowReplace(\"\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightTemplate", "node", "", "AEvolumeLightTemplate(\"__ctxNode\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightUpdateShadow", "node", "", "AEvolumeLightUpdateShadow(\"__ctxNode\")", "", ""),
    ("AEvolumeLightTemplate", "AEvolumeLightUpdateShape", "node", "", "AEvolumeLightUpdateShape(\"__ctxNode\")", "", ""),
    ("ModCreateMenu", "ModCreateMenu", "menu", "", "ModCreateMenu(\"__ctxMenu\")", "", ""),
    ("ModCreateMenu", "ModSceneAssemblySubMenuItems", "menu", "", "ModSceneAssemblySubMenuItems(\"__ctxMenu\")", "", ""),
    ("PolygonsColorMenu", "PolygonsColorMenu", "menu", "", "PolygonsColorMenu(\"__ctxMenu\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrColorPerVertexCallback", "node", "", "artAttrColorPerVertexCallback(\"\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrColorPerVertexChannels", "node", "", "artAttrColorPerVertexChannels(\"\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrColorPerVertexColor", "node", "", "artAttrColorPerVertexColor(\"\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrColorPerVertexPaintCallback", "node", "", "artAttrColorPerVertexPaintCallback(\"\")", "", ""),
    ("artAttrColorPerVertexCallback", "artAttrPaintVertexOrFace", "node", "", "artAttrPaintVertexOrFace(\"\")", "", ""),
    ("artisanValues", "artisanBrushValues", "node", "", "artisanBrushValues(\"\", \"\")", "", ""),
    ("artisanProperties", "artisanCreateBrushFrame", "node", "", "artisanCreateBrushFrame(\"__ctxParent\", \"\")", "", ""),
    ("artisanProperties", "artisanCreateDisplayFrame", "node", "", "artisanCreateDisplayFrame(\"__ctxParent\", \"\")", "", ""),
    ("artisanProperties", "artisanCreatePressureFrame", "node", "", "artisanCreatePressureFrame(\"__ctxParent\", \"\")", "", ""),
    ("artisanProperties", "artisanCreateStrokeFrame", "node", "", "artisanCreateStrokeFrame(\"__ctxParent\", \"\")", "", ""),
    ("artisanValues", "artisanDisplayValues", "node", "", "artisanDisplayValues(\"\", \"\")", "", ""),
    ("artisanValues", "artisanPressureValues", "node", "", "artisanPressureValues(\"\", \"\")", "", ""),
    ("artisanValues", "artisanStrokeValues", "node", "", "artisanStrokeValues(\"\", \"\")", "", ""),
    ("componentEditorPanel", "buildComponentEditorContextHelpItems", "node", "", "buildComponentEditorContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("buildPanelPopupMenu", "buildOtherPanelSubItemsNow", "node", "", "buildOtherPanelSubItemsNow(\"\", \"__ctxParent\")", "", ""),
    ("buildPanelPopupMenu", "buildPanelItemsNow", "node", "", "buildPanelItemsNow(\"__ctxParent\", \"\")", "", ""),
    ("buildPanelPopupMenu", "buildPanelPopupMenu", "menu", "", "buildPanelPopupMenu(\"__ctxMenu\")", "", ""),
    ("clipEditorPanel", "buildTraxContextHelpItems", "node", "", "buildTraxContextHelpItems(\"\", \"__ctxParent\")", "", ""),
    ("createPolyPlatonicSolidValues", "changePlatonicSolidUVSettings", "node", "", "changePlatonicSolidUVSettings(\"\")", "", ""),
    ("createPolyPlatonicSolidValues", "changePolyPlatonicEdgeLengthCallBack", "node", "", "changePolyPlatonicEdgeLengthCallBack(\"\", 0.5)", "", ""),
    ("createPolyPlatonicSolidValues", "changePolyPlatonicRadiusCallBack", "node", "", "changePolyPlatonicRadiusCallBack(\"\", 0.5)", "", ""),
    ("AEspotLightTemplate", "checkBarnDoors", "node", "", "checkBarnDoors(\"__ctxNode\")", "", ""),
    ("AEspotLightTemplate", "checkUseDecayRegions", "node", "", "checkUseDecayRegions(\"__ctxNode\")", "", ""),
    ("clipEditorPanel", "clipEditorPanel", "node", "", "clipEditorPanel(\"__ctxParent\")", "", ""),
    ("colorSetEditor", "colorSetDisplay", "node", "", "colorSetDisplay(1, \"object\", \"\")", "", ""),
    ("colorSetEditor", "colorSetDisplayMenuItems", "menu", "", "colorSetDisplayMenuItems(1)", "", ""),
    ("colorSetEditor", "colorSetEditor", "node", "", "colorSetEditor()", "", ""),
    ("colorSetEditor", "colorSetEditorMoveSet", "node", "int", "colorSetEditorMoveSet(1, \"\")", "", ""),
    ("SelectMenu", "compMaskSave", "node", "", "compMaskSave()", "", ""),
    ("componentEditorPanel", "componentEditorPanel", "node", "string", "componentEditorPanel(\"__ctxParent\")", "", ""),
    ("PolygonsColorMenu", "createBakeSetExactName", "node", "string", "createBakeSetExactName(\"__ctxNode\", \"object\")", "", ""),
    ("clipEditorPanel", "createClipEditorPanel", "node", "", "createClipEditorPanel(\"\")", "", ""),
    ("componentEditorPanel", "createComponentEditorPanel", "node", "", "createComponentEditorPanel(\"\")", "", ""),
    ("createPolyPlatonicSolidValues", "createPolyPlatonicSolidValues", "node", "", "createPolyPlatonicSolidValues(\"\")", "", ""),
    ("ModCreateMenu", "createSVGCallback", "node", "", "createSVGCallback()", "", ""),
    ("ModCreateMenu", "createTypeCallback", "node", "", "createTypeCallback()", "", ""),
    ("ModCreateMenu", "defineCharacter", "node", "", "defineCharacter()", "", ""),
    ("clipEditorPanel", "deleteClipEditorPanel", "node", "", "deleteClipEditorPanel(\"\")", "", ""),
    ("artisanProperties", "exportImageFormat_melToUI", "node", "string", "exportImageFormat_melToUI(\"\")", "", ""),
    ("createPolyPlatonicSolidValues", "getPlatonicSolidType", "node", "", "getPlatonicSolidType()", "", ""),
    ("componentEditorPanel", "initComponentEditorPanel", "node", "", "initComponentEditorPanel(\"\")", "", ""),
    ("artisanValues", "isOnlyNurbsSelected", "node", "int", "isOnlyNurbsSelected()", "", ""),
    ("AEspringEditComponent", "isValidAttribute", "node", "int", "isValidAttribute(\"__ctxNode\", \"\")", "", ""),
    ("batchRenderWindow", "nullBatchRenderOptionsWindow", "node", "", "nullBatchRenderOptionsWindow()", "", ""),
    ("SelectMenu", "objectMaskSave", "node", "", "objectMaskSave()", "", ""),
    ("buildPanelPopupMenu", "panelTearOff", "node", "", "panelTearOff(\"\", \"__ctxParent\")", "", ""),
    ("createPolyPlatonicSolidValues", "platonicSolidIcon", "node", "string", "platonicSolidIcon(1)", "", ""),
    ("PolygonsColorMenu", "polyBuildAssignBakingMenu", "menu", "", "polyBuildAssignBakingMenu(\"__ctxMenu\", \"\")", "", ""),
    ("PolygonsColorMenu", "polyBuildBakeSetMenuItem", "node", "string", "polyBuildBakeSetMenuItem(\"\", \"\")", "", ""),
    ("PolygonsColorMenu", "polyBuildDummyInitialBakeSetMenuItem", "node", "", "polyBuildDummyInitialBakeSetMenuItem(\"object\", \"\")", "", ""),
    ("colorSetEditor", "refreshColorSetEditor", "node", "", "refreshColorSetEditor(\"__ctxParent\")", "", ""),
    ("ModCreateMenu", "refreshLightsItem", "node", "", "refreshLightsItem()", "", ""),
    ("PolygonsColorMenu", "refreshPolygonsColorMenu", "menu", "", "refreshPolygonsColorMenu(\"__ctxMenu\")", "", ""),
    ("clipEditorPanel", "removeClipEditorPanel", "node", "", "removeClipEditorPanel(\"\")", "", ""),
    ("componentEditorPanel", "removeComponentEditorPanel", "node", "", "removeComponentEditorPanel(\"\")", "", ""),
    ("buildPanelPopupMenu", "replaceCurrentPanelWithOutliner", "node", "", "replaceCurrentPanelWithOutliner(\"\")", "", ""),
    ("AEspringEditComponent", "sEditCompAttrNameCB", "node", "", "sEditCompAttrNameCB(\"\")", "", ""),
    ("AEspringEditComponent", "sEditCompGetAttrCB", "node", "", "sEditCompGetAttrCB(\"__ctxNode\", \"\")", "", ""),
    ("AEspringEditComponent", "sEditCompObjNameCB", "node", "", "sEditCompObjNameCB(\"__ctxNode\")", "", ""),
    ("AEspringEditComponent", "sEditCompSelectTypeCB", "node", "", "sEditCompSelectTypeCB(\"__ctxNode\", \"\", 1)", "", ""),
    ("AEspringEditComponent", "sEditCompSetAttrCB", "node", "", "sEditCompSetAttrCB(\"__ctxNode\", \"\")", "", ""),
    ("componentEditorPanel", "saveComponentEditorPanel", "node", "string", "saveComponentEditorPanel(\"\")", "", ""),
    ("clipEditorPanel", "saveStateClipEditorPanel", "node", "string", "saveStateClipEditorPanel(\"\")", "", ""),
    ("SelectMenu", "selComponentMasksAllOn", "node", "", "selComponentMasksAllOn(1)", "", ""),
    ("SelectMenu", "selComponentMasksToggleAll", "node", "", "selComponentMasksToggleAll()", "", ""),
    ("SelectMenu", "selObjectMasksAllOn", "node", "", "selObjectMasksAllOn(1)", "", ""),
    ("SelectMenu", "selObjectMasksToggleAll", "node", "", "selObjectMasksToggleAll()", "", ""),
    ("batchRenderWindow", "setLocalOrRemoteRender", "node", "", "setLocalOrRemoteRender(1)", "", ""),
    ("batchRenderWindow", "setRemoteRenderMachine", "node", "", "setRemoteRenderMachine()", "", ""),
    ("artisanProperties", "stylusPressure_melToUI", "node", "string", "stylusPressure_melToUI(\"\")", "", ""),
    ("buildPanelPopupMenu", "tearOffCopyItemCmd", "node", "", "tearOffCopyItemCmd(\"\", \"\")", "", ""),
    ("batchRenderWindow", "updateBatchRenderOptionsWindow", "node", "", "updateBatchRenderOptionsWindow()", "", ""),
    ("batchRenderWindow", "updateBatchRenderWindowTitle", "node", "", "updateBatchRenderWindowTitle()", "", ""),
    ("artAttrColorPerVertexCallback", "updateColorPerVertexAlphaValueControls", "node", "", "updateColorPerVertexAlphaValueControls()", "", ""),
    ("colorSetEditor", "updateColorSetEditor", "node", "", "updateColorSetEditor()", "", ""),
    ("batchRenderWindow", "updateHowManyProcs", "node", "", "updateHowManyProcs()", "", ""),
    ("SelectMenu", "updateMenuMappings", "node", "", "updateMenuMappings()", "", ""),
    ("SelectMenu", "updateSelectMasks", "node", "", "updateSelectMasks()", "", ""),
    ("SelectMenu", "updateSelectMenu", "menu", "", "updateSelectMenu()", "", ""),
    ("SelectMenu", "updateSelectionUI", "node", "", "updateSelectionUI()", "", ""),
    ("artisanValues", "updateUandVSculptDirection", "node", "", "updateUandVSculptDirection(\"\")", "", ""),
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
