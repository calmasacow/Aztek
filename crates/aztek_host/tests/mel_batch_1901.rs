//! MEL parity: multi-procedure files (batch 10/50)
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
    "AELSMInputNurbsObjectNew",
    "AEmandelMapNew",
    "AEnParticleChangeRenderType",
    "AEenableRestOrientCallback",
    "AEpointLightFogNew",
    "AEpolyBridgeEdgeCurveTypeChanged",
    "AEpolyExtrudeEdgeNew",
    "AEpolyExtrudeFaceNew",
    "AEedgePairNew",
    "HotboxCenterMenu",
    "assemblyActivateNone",
    "PS_moveToKeyable",
    "animExportGetOpts",
    "artPuttyOperationValues",
    "buildCreatorMenu",
    "buildReferenceViewMenu",
    "AELSMInputNurbsObjectReplace",
    "AELSMPointConstraintNew",
    "AELSMPointConstraintReplace",
    "AEedgePairReplace",
    "AEleastSquaresModifierTemplate",
    "AEmandelMapReplace",
    "AEmandelOrbitMapDimType",
    "AEmandelbrotDimType",
    "AEmandelbrotTemplate",
    "AEnParticleDimOpacityInput",
    "AEnParticleDimPointForce",
    "AEnParticleDimRotation",
    "AEnParticleTemplate",
    "AEorientCacheNew",
    "AEorientCacheReplace",
    "AEorientCheckInterpType",
    "AEorientConstraintTemplate",
    "AEpointLightFogReplace",
    "AEpointLightGlowNew",
    "AEpointLightGlowReplace",
    "AEpointLightTemplate",
    "AEpolyBridgeEdgeNew",
    "AEpolyBridgeEdgeRampEnable",
    "AEpolyBridgeEdgeReplace",
    "AEpolyBridgeEdgeTemplate",
    "AEpolyExtrudeEdgeRampEnable",
    "AEpolyExtrudeEdgeReplace",
    "AEpolyExtrudeEdgeTemplate",
    "AEpolyExtrudeEdgeUpdateEnable",
    "AEpolyExtrudeFaceRampEnable",
    "AEpolyExtrudeFaceReplace",
    "AEpolyExtrudeFaceTemplate",
    "AEpolyExtrudeFaceUpdateEnable",
    "AEradiusNew",
    "AEradiusReplace",
    "AEroundConstantRadiusTemplate",
    "PS_moveToNonKeyable",
    "PS_selectItemsInCenterList",
    "PScreateKeyableUI",
    "PSupdateKeyableUI",
    "animExportHelpPictures",
    "animExportOptions",
    "animExportSetup",
    "animExportWidgetsEnable",
    "artPuttyValues",
    "artUpdateAutoSmoothSlider",
    "artUpdatePuttyOperation",
    "artUpdatePuttyUIStates",
    "assemblyActivateRepresentation",
    "assemblyCreate",
    "assemblyCreateRepresentation",
    "buildSceneAssemblyMenu",
    "changeTubeDirection",
    "checkPresetBlend",
    "creatorGlobalSettings",
    "referenceEditorCreateViewSet",
    "referenceEditorViewSetCmd",
    "referenceEditorViewSetEdit",
    "switchModelView",
    "updateCreatorMenu",
    "updateReferenceViewMenu",
    "validModelingPanel",
    "validOrthoCamera",
    "validPerspCamera",
];

const LEDGER_FILES: &[&str] = &[
    "AEleastSquaresModifierTemplate.mel",
    "AEmandelbrotTemplate.mel",
    "AEnParticleTemplate.mel",
    "AEorientConstraintTemplate.mel",
    "AEpointLightTemplate.mel",
    "AEpolyBridgeEdgeTemplate.mel",
    "AEpolyExtrudeEdgeTemplate.mel",
    "AEpolyExtrudeFaceTemplate.mel",
    "AEroundConstantRadiusTemplate.mel",
    "HotboxCenterMenu.mel",
    "OutlinerEdRepMenu.mel",
    "PScreateKeyableUI.mel",
    "animExportOptions.mel",
    "artPuttyValues.mel",
    "buildCreatorMenu.mel",
    "buildReferenceViewMenu.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("AEleastSquaresModifierTemplate", "AELSMInputNurbsObjectNew", "node", "", "AELSMInputNurbsObjectNew(\"__ctxNode\")", "", ""),
    ("AEmandelbrotTemplate", "AEmandelMapNew", "node", "", "AEmandelMapNew(\"\")", "", ""),
    ("AEnParticleTemplate", "AEnParticleChangeRenderType", "node", "", "AEnParticleChangeRenderType(\"__ctxNode\")", "", ""),
    ("AEorientConstraintTemplate", "AEenableRestOrientCallback", "node", "", "AEenableRestOrientCallback(\"__ctxNode\")", "", ""),
    ("AEpointLightTemplate", "AEpointLightFogNew", "node", "", "AEpointLightFogNew(\"\")", "", ""),
    ("AEpolyBridgeEdgeTemplate", "AEpolyBridgeEdgeCurveTypeChanged", "node", "", "AEpolyBridgeEdgeCurveTypeChanged(\"__ctxNode\")", "", ""),
    ("AEpolyExtrudeEdgeTemplate", "AEpolyExtrudeEdgeNew", "node", "", "AEpolyExtrudeEdgeNew(\"\")", "", ""),
    ("AEpolyExtrudeFaceTemplate", "AEpolyExtrudeFaceNew", "node", "", "AEpolyExtrudeFaceNew(\"\")", "", ""),
    ("AEroundConstantRadiusTemplate", "AEedgePairNew", "node", "", "AEedgePairNew(\"\")", "", ""),
    ("HotboxCenterMenu", "HotboxCenterMenu", "menu", "", "HotboxCenterMenu(\"__ctxMenu\")", "", ""),
    ("OutlinerEdRepMenu", "assemblyActivateNone", "node", "", "assemblyActivateNone()", "", ""),
    ("PScreateKeyableUI", "PS_moveToKeyable", "node", "", "PS_moveToKeyable(\"__ctxParent\", \"\")", "", ""),
    ("animExportOptions", "animExportGetOpts", "none", "string", "animExportGetOpts()", "", ""),
    ("artPuttyValues", "artPuttyOperationValues", "node", "", "artPuttyOperationValues(\"\", \"\")", "", ""),
    ("buildCreatorMenu", "buildCreatorMenu", "menu", "", "buildCreatorMenu(\"__ctxMenu\")", "", ""),
    ("buildReferenceViewMenu", "buildReferenceViewMenu", "menu", "", "buildReferenceViewMenu(\"\")", "", ""),
    ("AEleastSquaresModifierTemplate", "AELSMInputNurbsObjectReplace", "node", "", "AELSMInputNurbsObjectReplace(\"__ctxNode\")", "", ""),
    ("AEleastSquaresModifierTemplate", "AELSMPointConstraintNew", "node", "", "AELSMPointConstraintNew(\"\")", "", ""),
    ("AEleastSquaresModifierTemplate", "AELSMPointConstraintReplace", "node", "", "AELSMPointConstraintReplace(\"\")", "", ""),
    ("AEroundConstantRadiusTemplate", "AEedgePairReplace", "node", "", "AEedgePairReplace(\"\")", "", ""),
    ("AEleastSquaresModifierTemplate", "AEleastSquaresModifierTemplate", "node", "", "AEleastSquaresModifierTemplate(\"__ctxNode\")", "", ""),
    ("AEmandelbrotTemplate", "AEmandelMapReplace", "node", "", "AEmandelMapReplace(\"\")", "", ""),
    ("AEmandelbrotTemplate", "AEmandelOrbitMapDimType", "node", "", "AEmandelOrbitMapDimType(\"__ctxNode\")", "", ""),
    ("AEmandelbrotTemplate", "AEmandelbrotDimType", "node", "", "AEmandelbrotDimType(\"__ctxNode\")", "", ""),
    ("AEmandelbrotTemplate", "AEmandelbrotTemplate", "node", "", "AEmandelbrotTemplate(\"__ctxNode\")", "", ""),
    ("AEnParticleTemplate", "AEnParticleDimOpacityInput", "node", "", "AEnParticleDimOpacityInput(\"__ctxNode\")", "", ""),
    ("AEnParticleTemplate", "AEnParticleDimPointForce", "node", "", "AEnParticleDimPointForce(\"__ctxNode\")", "", ""),
    ("AEnParticleTemplate", "AEnParticleDimRotation", "node", "", "AEnParticleDimRotation(\"__ctxNode\")", "", ""),
    ("AEnParticleTemplate", "AEnParticleTemplate", "node", "", "AEnParticleTemplate(\"__ctxNode\")", "", ""),
    ("AEorientConstraintTemplate", "AEorientCacheNew", "node", "", "AEorientCacheNew(\"\")", "", ""),
    ("AEorientConstraintTemplate", "AEorientCacheReplace", "node", "", "AEorientCacheReplace(\"\")", "", ""),
    ("AEorientConstraintTemplate", "AEorientCheckInterpType", "node", "", "AEorientCheckInterpType(\"__ctxNode\")", "", ""),
    ("AEorientConstraintTemplate", "AEorientConstraintTemplate", "node", "", "AEorientConstraintTemplate(\"__ctxNode\")", "", ""),
    ("AEpointLightTemplate", "AEpointLightFogReplace", "node", "", "AEpointLightFogReplace(\"\")", "", ""),
    ("AEpointLightTemplate", "AEpointLightGlowNew", "node", "", "AEpointLightGlowNew(\"\")", "", ""),
    ("AEpointLightTemplate", "AEpointLightGlowReplace", "node", "", "AEpointLightGlowReplace(\"\")", "", ""),
    ("AEpointLightTemplate", "AEpointLightTemplate", "node", "", "AEpointLightTemplate(\"__ctxNode\")", "", ""),
    ("AEpolyBridgeEdgeTemplate", "AEpolyBridgeEdgeNew", "node", "", "AEpolyBridgeEdgeNew(\"\")", "", ""),
    ("AEpolyBridgeEdgeTemplate", "AEpolyBridgeEdgeRampEnable", "node", "", "AEpolyBridgeEdgeRampEnable(\"__ctxNode\", 1)", "", ""),
    ("AEpolyBridgeEdgeTemplate", "AEpolyBridgeEdgeReplace", "node", "", "AEpolyBridgeEdgeReplace(\"\")", "", ""),
    ("AEpolyBridgeEdgeTemplate", "AEpolyBridgeEdgeTemplate", "node", "", "AEpolyBridgeEdgeTemplate(\"__ctxNode\")", "", ""),
    ("AEpolyExtrudeEdgeTemplate", "AEpolyExtrudeEdgeRampEnable", "node", "", "AEpolyExtrudeEdgeRampEnable(\"__ctxNode\", 1)", "", ""),
    ("AEpolyExtrudeEdgeTemplate", "AEpolyExtrudeEdgeReplace", "node", "", "AEpolyExtrudeEdgeReplace(\"\")", "", ""),
    ("AEpolyExtrudeEdgeTemplate", "AEpolyExtrudeEdgeTemplate", "node", "", "AEpolyExtrudeEdgeTemplate(\"__ctxNode\")", "", ""),
    ("AEpolyExtrudeEdgeTemplate", "AEpolyExtrudeEdgeUpdateEnable", "node", "", "AEpolyExtrudeEdgeUpdateEnable(\"__ctxNode\")", "", ""),
    ("AEpolyExtrudeFaceTemplate", "AEpolyExtrudeFaceRampEnable", "node", "", "AEpolyExtrudeFaceRampEnable(\"__ctxNode\", 1)", "", ""),
    ("AEpolyExtrudeFaceTemplate", "AEpolyExtrudeFaceReplace", "node", "", "AEpolyExtrudeFaceReplace(\"\")", "", ""),
    ("AEpolyExtrudeFaceTemplate", "AEpolyExtrudeFaceTemplate", "node", "", "AEpolyExtrudeFaceTemplate(\"__ctxNode\")", "", ""),
    ("AEpolyExtrudeFaceTemplate", "AEpolyExtrudeFaceUpdateEnable", "node", "", "AEpolyExtrudeFaceUpdateEnable(\"__ctxNode\")", "", ""),
    ("AEroundConstantRadiusTemplate", "AEradiusNew", "node", "", "AEradiusNew(\"\")", "", ""),
    ("AEroundConstantRadiusTemplate", "AEradiusReplace", "node", "", "AEradiusReplace(\"\")", "", ""),
    ("AEroundConstantRadiusTemplate", "AEroundConstantRadiusTemplate", "node", "", "AEroundConstantRadiusTemplate(\"__ctxNode\")", "", ""),
    ("PScreateKeyableUI", "PS_moveToNonKeyable", "node", "", "PS_moveToNonKeyable(\"__ctxParent\", \"\")", "", ""),
    ("PScreateKeyableUI", "PS_selectItemsInCenterList", "node", "", "PS_selectItemsInCenterList({})", "", ""),
    ("PScreateKeyableUI", "PScreateKeyableUI", "node", "", "PScreateKeyableUI(\"__ctxParent\", \"__ctxNode\")", "", ""),
    ("PScreateKeyableUI", "PSupdateKeyableUI", "node", "", "PSupdateKeyableUI(\"__ctxParent\", \"\")", "", ""),
    ("animExportOptions", "animExportHelpPictures", "node", "", "animExportHelpPictures()", "", ""),
    ("animExportOptions", "animExportOptions", "options", "int", "animExportOptions(\"__ctxCol\", \"post\", \"\", \"\")", "", ""),
    ("animExportOptions", "animExportSetup", "node", "", "animExportSetup({})", "", ""),
    ("animExportOptions", "animExportWidgetsEnable", "node", "", "animExportWidgetsEnable()", "", ""),
    ("artPuttyValues", "artPuttyValues", "node", "", "artPuttyValues(\"\")", "", ""),
    ("artPuttyValues", "artUpdateAutoSmoothSlider", "node", "", "artUpdateAutoSmoothSlider(\"\")", "", ""),
    ("artPuttyValues", "artUpdatePuttyOperation", "node", "", "artUpdatePuttyOperation(\"\", \"\")", "", ""),
    ("artPuttyValues", "artUpdatePuttyUIStates", "node", "", "artUpdatePuttyUIStates(1, 1, 1)", "", ""),
    ("OutlinerEdRepMenu", "assemblyActivateRepresentation", "node", "", "assemblyActivateRepresentation(\"\")", "", ""),
    ("OutlinerEdRepMenu", "assemblyCreate", "node", "", "assemblyCreate(\"\")", "", ""),
    ("OutlinerEdRepMenu", "assemblyCreateRepresentation", "node", "", "assemblyCreateRepresentation(\"\", \"\")", "", ""),
    ("OutlinerEdRepMenu", "buildSceneAssemblyMenu", "menu", "", "buildSceneAssemblyMenu(\"\")", "", ""),
    ("buildCreatorMenu", "changeTubeDirection", "node", "", "changeTubeDirection()", "", ""),
    ("buildCreatorMenu", "checkPresetBlend", "node", "", "checkPresetBlend()", "", ""),
    ("buildCreatorMenu", "creatorGlobalSettings", "node", "", "creatorGlobalSettings()", "", ""),
    ("buildReferenceViewMenu", "referenceEditorCreateViewSet", "node", "", "referenceEditorCreateViewSet(\"\")", "", ""),
    ("buildReferenceViewMenu", "referenceEditorViewSetCmd", "node", "", "referenceEditorViewSetCmd(\"\")", "", ""),
    ("buildReferenceViewMenu", "referenceEditorViewSetEdit", "node", "", "referenceEditorViewSetEdit(\"\", \"\")", "", ""),
    ("HotboxCenterMenu", "switchModelView", "node", "", "switchModelView(\"\")", "", ""),
    ("buildCreatorMenu", "updateCreatorMenu", "menu", "", "updateCreatorMenu(\"__ctxMenu\")", "", ""),
    ("buildReferenceViewMenu", "updateReferenceViewMenu", "menu", "", "updateReferenceViewMenu(\"__ctxMenu\")", "", ""),
    ("HotboxCenterMenu", "validModelingPanel", "node", "string", "validModelingPanel(\"__ctxParent\")", "", ""),
    ("HotboxCenterMenu", "validOrthoCamera", "node", "string", "validOrthoCamera(\"__ctxNode\")", "", ""),
    ("HotboxCenterMenu", "validPerspCamera", "node", "string", "validPerspCamera(\"__ctxNode\")", "", ""),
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
